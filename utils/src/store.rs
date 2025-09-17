use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use actix::Addr;
use crate::signaling_message::SignalingMessage;
use crate::ws_session::WebSocketSession;

pub static SDP_STORE: Lazy<Mutex<HashMap<String, SignalingMessage>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});
/// streamer_id   ->  Addr<WebSocketSession>  (the live WS actor)
pub static CONNECTIONS: Lazy<Mutex<HashMap<String, Addr<WebSocketSession>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
pub fn get_signaling_message(streamer_id: &str) -> Option<SignalingMessage> {
    let map = SDP_STORE.lock().unwrap();
    map.get(streamer_id).cloned()
}
