use std::io::ErrorKind::WouldBlock;
use std::sync::Arc;
use std::time::Duration;
use bytes::Bytes;
use serde::Deserialize;
use reqwest::Client;
use tokio_tungstenite::connect_async;
use tungstenite::protocol::Message;
use futures_util::{SinkExt, StreamExt, TryFutureExt};
use tokio::sync::{mpsc::{channel, Receiver}, oneshot};
use webrtc::ice_transport::ice_candidate::RTCIceCandidate;
use webrtc::media::Sample;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;

use crate::webrtc_connection::{WebRtcConnection, IceCandidate};
use crate::thread_command::ThreadCommand;
use crate::vp8_encoder::Vp8Encoder;
use crate::input_listener::create_dc_listener;
use scrap::{Capturer, Display};
use tauri::command;
use tungstenite::Utf8Bytes;
use utils::signaling_message::SignalingMessage;

const MPSC_BUFFER_SIZE: usize = 15;
type EncodedFrame = Vec<u8>;

#[command]
pub async fn start_screen_streaming(streamer_code: String, id: usize) -> Result<(), String> {
    let server_host = "18.191.66.67:8080";
    let http_url = format!("http://{}", server_host);
    let ws_url   = format!("ws://{}/ws/", server_host);

    let web_con = WebRtcConnection::new(&http_url).await
        .map_err(|e| format!("Failed to create webrtc connection: {}", e))?;
    let http_client = Client::new();

    // ICE candidate handler
    let pc = Arc::clone(web_con.peer_connection());
    let client_clone = http_client.clone();
    let streamer_clone = streamer_code.clone();
    pc.on_ice_candidate(Box::new(move |candidate: Option<RTCIceCandidate>| {
        let client = client_clone.clone();
        let streamer = streamer_clone.clone();
        let http_url = http_url.clone();
        Box::pin(async move {
            if let Some(c) = candidate {
                if let Ok(init) = c.to_json() {
                    let ice = IceCandidate {
                        candidate: init.candidate,
                        sdp_mid: init.sdp_mid,
                        sdp_mline_index: init.sdp_mline_index,
                    };
                    let _ = client
                        .post(&format!("{}/ice/{}", &http_url, streamer))
                        .json(&ice)
                        .send()
                        .await;
                }
            }
        })
    }));

    let dc = pc.create_data_channel("input", None)
        .await
        .map_err(|e| format!("Failed to create data channel: {}", e))?;

    dc.on_open(Box::new(|| {
        println!("[Streamer] DataChannel Opened");
        Box::pin(async {})
    }));

    dc.on_message(Box::new({
        let dc_clone = dc.clone();
        move |msg| {
            println!("[Streamer] Received from viewer: {:?}", msg.data);

            let data_bytes = msg.data.to_vec();
            let dc_clone_two= dc_clone.clone();

            Box::pin(async move{
                if let Ok(text) = String::from_utf8(data_bytes) {
                    let reply = format!("Echo: {}", text);
                    if let Err(e) = dc_clone_two.send_text(reply).await {
                        eprintln!("[Streamer] Send error: {}", e);
                    }
                }
            })
        }
    }));
    tokio::spawn(create_dc_listener(dc.clone()));

    //
    // ─── PREPARE CAPTURE & BROADCAST THREADS ──────────────────────────────────────
    //
    let (cmd_tx, cmd_rx) = channel::<ThreadCommand>(MPSC_BUFFER_SIZE);
    let (frame_tx, frame_rx) = channel::<EncodedFrame>(30);
    let (ready_tx, ready_rx) = oneshot::channel();

    // spawn the capture thread (will wait for StartStreaming, then signal readiness)
    spawn_capturer_thread(cmd_rx, frame_tx, ready_tx);
    // spawn the broadcaster that takes encoded frames → RTP → WebRTC
    spawn_broadcaster_task(Arc::clone(&web_con.video_track()), frame_rx);

    // *immediately* tell the capturer to start
    cmd_tx.send(ThreadCommand {
        command: Some("StartStreaming".into()),
        new_connection: None,
    })
        .await
        .map_err(|e| format!("Failed to send StartStreaming command: {}", e))?;

    // WAIT until the encoder thread has started encoding frames
    ready_rx.await
        .map_err(|_| "Encoder thread never signaled readiness!".to_string())?;

    println!("Encoder ready — now creating SDP offer");

    //
    // ─── CREATE & SEND OFFER ─────────────────────────────────────────────────────
    //
    let offer = web_con.create_offer().await
        .map_err(|e| format!("Failed to create offer: {}", e))?;
    let (mut ws_stream, _) = connect_async(&ws_url).await
        .map_err(|e| format!("Failed to connect to signaling server: {}", e))?;
    println!("Connected to signaling server");

    let offer_msg = SignalingMessage::new("offer".into(), Some(offer.sdp), None, streamer_code.clone());
    let json_offer = serde_json::to_string(&offer_msg)
        .map_err(|e| format!("Failed to serialize offer message: {}", e))?;
    ws_stream.send(Message::Text(Utf8Bytes::from(json_offer))).await
        .map_err(|e| format!("Failed to send offer message: {}", e))?;

    //
    // ─── WAIT FOR ANSWER & ICE ───────────────────────────────────────────────────
    //
    while let Some(ws_msg) = ws_stream.next().await {
        let ws_msg = ws_msg.map_err(|err| format!("WebSocket error: {:?}", err))?;
        if let Message::Text(text) = ws_msg {
            if let Ok(msg) = serde_json::from_str::<SignalingMessage>(&text) {
                if msg.message_type() == "answer" {
                    if let Some(sdp_str) = msg.sdp() {
                        let remote_desc = RTCSessionDescription::answer(sdp_str.to_string())
                            .map_err(|e| format!("RTC answer error: {}", e))?;
                        web_con.peer_connection()
                            .set_remote_description(remote_desc).await
                            .map_err(|e| format!("Failed to set remote description: {}", e))?;
                        web_con.add_viewer_ice_candidates(&streamer_code).await
                            .map_err(|e| format!("Failed to add ICE candidates: {}", e))?;
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}

/// Spawn a blocking thread that waits for "StartStreaming", then sets up
/// the capturer+encoder loop. Signals readiness _once_ before the first frame.
fn spawn_capturer_thread(
    cmd_rx: Receiver<ThreadCommand>,
    frame_tx: tokio::sync::mpsc::Sender<EncodedFrame>,
    ready_tx: oneshot::Sender<()>,
) {
    let cmd_rx_blocking = Arc::new(tokio::sync::Mutex::new(cmd_rx));
    tokio::task::spawn_blocking({
        let cmd_rx_blocking = Arc::clone(&cmd_rx_blocking);
        move || {
            // 1) Wait for the StartStreaming command
            let rt = tokio::runtime::Handle::current();
            rt.block_on(async {
                while let Some(cmd) = cmd_rx_blocking.lock().await.recv().await {
                    if cmd.command.as_deref() == Some("StartStreaming") {
                        println!("📢 Capturer thread: got StartStreaming");
                        break;
                    }
                }
            });

            // 2) Initialize capturer and encoder
            let display = Display::primary().expect("Failed to get display");
            let mut capturer = Capturer::new(display).expect("Failed to start capturer");
            let width  = capturer.width();
            let height = capturer.height();
            let mut encoder = Vp8Encoder::new(width as i32, height as i32, (30, 1))
                .expect("Failed to init encoder");

            // 3) Only signal readiness after the first encoded frame
            let mut first_frame = true;
            let mut maybe_ready = Some(ready_tx);

            loop {
                match capturer.frame() {
                    Ok(frame) => {
                        if let Ok(encoded) = encoder.encode_frame(&frame, frame.len() / height) {
                            if first_frame {
                                println!("✅ Capturer thread: first frame encoded — signaling ready");
                                if let Some(tx) = maybe_ready.take() {
                                    let _ = tx.send(());
                                }
                                first_frame = false;
                            }
                            // Send every encoded frame to the broadcaster
                            if frame_tx.blocking_send(encoded).is_err() {
                                break;
                            }
                        }
                    }
                    Err(ref e) if e.kind() == WouldBlock => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(e) => eprintln!("Capture error: {}", e),
                }
            }
        }
    });
}
fn spawn_broadcaster_task(
    video_track: Arc<TrackLocalStaticSample>,
    mut frame_rx: Receiver<EncodedFrame>,
) {
    tokio::spawn(async move {
        while let Some(encoded_frame) = frame_rx.recv().await {
            let sample = Sample {
                data: Bytes::from(encoded_frame),
                duration: Duration::from_millis(33),
                ..Default::default()
            };
            if let Err(e) = video_track.write_sample(&sample).await {
                eprintln!("Failed to write sample: {}", e);
            }
        }
    });
}