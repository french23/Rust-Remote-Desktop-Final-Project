use actix::{Actor, AsyncContext, StreamHandler, Handler, Message, ActorContext};
use actix_web_actors::ws;
use std::time::{Duration, Instant};

use crate::signaling_message::SignalingMessage;
use crate::store::{SDP_STORE, CONNECTIONS};

// -------- message the REST endpoint will send to us ----------
#[derive(Message)]
#[rtype(result = "()")]
pub struct TextMessage(pub String);
// -------------------------------------------------------------

pub struct WebSocketSession {
    hb: Instant,
    // filled once we see the offer
    streamer_id: Option<String>,
}

impl WebSocketSession {
    pub fn new() -> Self {
        Self { hb: Instant::now(), streamer_id: None }
    }

    fn hb(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(Duration::from_secs(30), |act, ctx| {
            if Instant::now().duration_since(act.hb) > Duration::from_secs(10) {
                ctx.stop();
            }
            ctx.ping(b"");
        });
    }
}

impl Actor for WebSocketSession {
    type Context = ws::WebsocketContext<Self>;
    fn started(&mut self, ctx: &mut Self::Context) { 
     //    self.hb(ctx);
    }
    fn stopped(&mut self, _ctx: &mut Self::Context) {
        if let Some(id) = &self.streamer_id {
            println!("WebSocket for {id} disconnected, removing from CONNECTIONS");
            CONNECTIONS.lock().unwrap().remove(id);
        }
    }
}

// Accept messages from REST side
impl Handler<TextMessage> for WebSocketSession {
    type Result = ();
    fn handle(&mut self, msg: TextMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}

// Handle incoming WS frames
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WebSocketSession {
    fn handle(&mut self, item: Result<ws::Message, ws::ProtocolError>,
              ctx: &mut Self::Context)
    {
        match item {
            Ok(frame) => {
                // Log every incoming frame, along with the streamer_id if known
                let id = self.streamer_id.as_deref().unwrap_or("(unknown)");
                println!("WS frame for {}: {:?}", id, frame);

                match frame {
                    ws::Message::Text(text) => {
                        if let Ok(offer) = serde_json::from_str::<SignalingMessage>(&text) {
                            // ---- first OFFER arrives here ----
                            let id = offer.streamer_id().to_owned();

                            // store offer
                            SDP_STORE.lock().unwrap().insert(id.clone(), offer);

                            // remember addr for later answers
                            CONNECTIONS.lock().unwrap().insert(id.clone(), ctx.address());
                            println!("Inserted connection for streamer_id: {}", id);
                            self.streamer_id = Some(id.clone());

                            ctx.text("SDP offer stored");
                        }
                    }

                    ws::Message::Ping(payload) => {
                        println!("Received Ping for {}; sending Pong", id);
                        self.hb = Instant::now();
                        ctx.pong(&payload);
                    }

                    ws::Message::Pong(_) => {
                        println!("Received Pong for {}", id);
                        self.hb = Instant::now();
                    }

                    ws::Message::Close(reason) => {
                        println!("Received Close for {}: {:?}; stopping actor", id, reason);
                        ctx.stop();
                    }

                    other => {
                        println!("Received other frame for {}: {:?}", id, other);
                    }
                }
            }

            Err(e) => {
                eprintln!("WebSocket protocol error: {:?}", e);
                ctx.stop();
            }
        }
    }
}
