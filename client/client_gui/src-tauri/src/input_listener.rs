use std::future::Future;
use std::pin::Pin;
use webrtc::data_channel::RTCDataChannel;
use serde_json::Value;
use serde_json::json;
use std::sync::{Arc, Mutex};
use webrtc::data_channel::data_channel_message::DataChannelMessage;

use enigo::{Enigo, MouseControllable, KeyboardControllable, Key, MouseButton};




pub async fn create_dc_listener(data_channel: Arc<RTCDataChannel>) {
    let dc = Arc::clone(&data_channel);

    let screen_width = 2560.0;
    let screen_height = 1440.0;

    let handler: Box<dyn FnMut(DataChannelMessage) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync> = Box::new(move |msg: DataChannelMessage| {
            let dc_new = Arc::clone(&dc);

            Box::pin(async move {
                if let Ok(text) = std::str::from_utf8(&msg.data) {
                    match serde_json::from_str::<Value>(text) {
                        Ok(json) => {
                            match json["type"].as_str() {
                                Some("mouse-click") => {
                                    let x = json["x"]
                                        .as_str()
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let y = json["y"]
                                        .as_str()
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0);

                                    let x_new = (x * screen_width / 100.0) as i32;
                                    let y_new = (y * screen_height / 100.0) as i32;


                                    tokio::task::spawn_blocking(move || {
                                        let mut enigo = Enigo::new();
                                        enigo.mouse_move_to(x_new, y_new);
                                        enigo.mouse_click(MouseButton::Left);
                                        println!("[Streamer] Mouse Click at {}%, {}%", x, y);
                                    });

                                },
                                Some("key-press") => {
                                    let key = json["key"].as_str().unwrap_or("?").to_string();
                                    let ctrl = json["ctrl"].as_bool().unwrap_or(false);
                                    let shift = json["shift"].as_bool().unwrap_or(false);
                                    let alt = json["alt"].as_bool().unwrap_or(false);

                                    let enigo_key = match key.as_str() {
                                        "Backspace" => Some(Key::Backspace),
                                        "Enter" => Some(Key::Return),
                                        "Tab" => Some(Key::Tab),
                                        "Escape" => Some(Key::Escape),
                                        "ArrowLeft" => Some(Key::LeftArrow),
                                        "ArrowUp" => Some(Key::UpArrow),
                                        "ArrowRight" => Some(Key::RightArrow),
                                        "ArrowDown" => Some(Key::DownArrow),
                                        "Delete" => Some(Key::Delete),
                                        " " | "Space" => Some(Key::Space),
                                        _ => {
                                            if key.len() == 1 {
                                                let c = key.chars().next().unwrap();
                                                Some(Key::Layout(c))
                                            } else {
                                                None
                                            }
                                        },
                                    };

                                    if let Some(enigo_key) = enigo_key {
                                        tokio::task::spawn_blocking(move || {
                                            let mut enigo = Enigo::new();

                                            if ctrl {
                                                println!("[Streamer] Warning: Ctrl modifier not implemented");
                                            }

                                            enigo.key_click(enigo_key);
                                            println!("[Streamer] Key pressed: '{}', Ctrl={}, Shift={}, Alt={}", key, ctrl, shift, alt);
                                        });
                                    } else {
                                        println!("[Streamer] Unknown key {}", key);
                                    }

                                },
                                Some("request-access") => {
                                    println!("[Streamer] Received request for access");

                                    let grant = true;
                                    let response = json!({"type": if grant { "access-granted" } else { "access-denied" } });
                                    let _ = dc_new.send_text(response.to_string()).await;
                                    println!("[Streamer] Sent access {}.", if grant { "granted" } else { "denied" });
                                }
                                _ => {
                                    println!("[Streamer] Unknown message: {}", json);
                                }
                            }
                        }
                        Err(e) => {
                            println!("[Streamer] Failed to parse message: {}, error: {:?}", text , e);
                        }
                    }
                }
            })
        });
        data_channel.on_message(handler);
}