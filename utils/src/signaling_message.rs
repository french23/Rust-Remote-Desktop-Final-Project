use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignalingMessage {
    message_type: String,
    sdp: Option<String>,
    candidate: Option<String>,
    streamer_id : String,
}

impl SignalingMessage {
    pub fn new(message_type: String, sdp: Option<String>, candidate: Option<String>, streamer_id: String) -> Self {
        Self { message_type, sdp, candidate, streamer_id }
    }

    pub fn message_type(&self) -> &str {
        &self.message_type
    }

    pub fn sdp(&self) -> &Option<String> {
        &self.sdp
    }

    pub fn candidate(&self) -> &Option<String> {
        &self.candidate
    }

    pub fn streamer_id(&self) -> String {
        self.streamer_id.to_string()
    }

    pub fn set_message_type(&mut self, message_type: String) {
        self.message_type = message_type;
    }

    pub fn set_sdp(&mut self, sdp: Option<String>) {
        self.sdp = sdp;
    }

    pub fn set_candidate(&mut self, candidate: Option<String>) {
        self.candidate = candidate;
    }

    pub fn set_streamer_id(&mut self, streamer_id: String) {
        self.streamer_id = streamer_id;
    }
}