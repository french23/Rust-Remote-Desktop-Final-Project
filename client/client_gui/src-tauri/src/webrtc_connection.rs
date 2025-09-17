use std::error::Error;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use reqwest::Client;

use webrtc::api::{APIBuilder, API};
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::MediaEngine;
use webrtc::ice_transport::ice_candidate::RTCIceCandidateInit;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecCapability;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;

#[derive(Serialize,Deserialize)]
pub(crate) struct IceCandidate {
    pub candidate: String,
    #[serde(rename = "sdpMid")]
    pub sdp_mid: Option<String>,
    #[serde(rename = "sdpMLineIndex")]
    pub sdp_mline_index: Option<u16>,
}

#[derive(Clone)]
pub struct WebRtcConnection {
    video_track: Arc<TrackLocalStaticSample>,
    peer_connection: Arc<RTCPeerConnection>,
    http_client: Client,
    server_url: String,
}

impl WebRtcConnection {
    pub async fn new(server_url: &str) -> Result<Self, Box<dyn Error>> {
        // HTTP client for signaling
        let http_client = Client::new();

        // Media engine
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs()?;

        // Interceptor registry
        let registry = register_default_interceptors(Registry::new(), &mut media_engine)?;

        // Build API
        let api = APIBuilder::new()
            .with_media_engine(media_engine)
            .with_interceptor_registry(registry)
            .build();

        // ICE servers
        let config = RTCConfiguration {
            ice_servers: vec![
                RTCIceServer {
                    urls: vec!["stun:ws-turn2.xirsys.com".to_string()],
                    ..Default::default()
                },
                RTCIceServer {
                    urls: vec![
                        "turn:ws-turn2.xirsys.com:80?transport=udp".to_string(),
                        "turn:ws-turn2.xirsys.com:3478?transport=udp".to_string(),
                        "turn:ws-turn2.xirsys.com:80?transport=tcp".to_string(),
                        "turn:ws-turn2.xirsys.com:3478?transport=tcp".to_string(),
                        "turns:ws-turn2.xirsys.com:443?transport=tcp".to_string(),
                        "turns:ws-turn2.xirsys.com:5349?transport=tcp".to_string(),
                    ],
                    username: "alth5k7uF89aup9rc8JrhOokJ-YFPlLv3NVNcnLESDc3auo8HIPwwzx-tsSnQINfAAAAAGgiYpNmcmVuY2gyMw==".to_string(),
                    credential: "d22ac318-2f74-11f0-a7e5-0242ac140004".to_string(),
                    ..Default::default()
                }
            ],
            ..Default::default()
        };

        // PeerConnection
        let peer_connection = Arc::new(api.new_peer_connection(config).await?);

        // Video track
        let video_track = Arc::new(TrackLocalStaticSample::new(
            RTCRtpCodecCapability {
                mime_type: "video/VP8".to_owned(),
                ..Default::default()
            },
            "video_track_id".to_string(),
            "video_stream_id".to_string(),
        ));
        peer_connection.add_track(video_track.clone()).await?;

        Ok(Self {
            video_track,
            peer_connection,
            http_client,
            server_url: server_url.to_string(),
        })
    }

    /// Create an SDP offer and set it locally
    pub async fn create_offer(&self) -> Result<RTCSessionDescription, Box<dyn Error>> {
        let offer = self.peer_connection.create_offer(None).await?;
        self.peer_connection.set_local_description(offer.clone()).await?;
        Ok(offer)
    }

    /// Set remote SDP (e.g., viewer's answer)
    pub async fn set_remote_description(
        &self,
        answer: RTCSessionDescription,
    ) -> Result<(), Box<dyn Error>> {
        self.peer_connection.set_remote_description(answer).await?;
        Ok(())
    }

    /// Fetch viewer ICE candidates from signaling server and add them
    pub async fn add_viewer_ice_candidates(
        &self,
        streamer_id: &str,
    ) -> Result<(), Box<dyn Error>> {
        // GET /ice/{streamer_id}
        let url = format!("{}/ice/{}", self.server_url, streamer_id);
        let resp = self.http_client.get(&url).send().await?;
        let ice_list: Vec<IceCandidate> = resp.json().await?;

        for ice in ice_list {
            let init = RTCIceCandidateInit {
                candidate: ice.candidate,
                sdp_mid: ice.sdp_mid,
                sdp_mline_index: ice.sdp_mline_index,
                ..Default::default()
            };
            self.peer_connection.add_ice_candidate(init).await?;
        }
        Ok(())
    }

    /// Accessors
    pub fn video_track(&self) -> &Arc<TrackLocalStaticSample> {
        &self.video_track
    }

    pub fn peer_connection(&self) -> &Arc<RTCPeerConnection> {
        &self.peer_connection
    }
}
