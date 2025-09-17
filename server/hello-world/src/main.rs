use actix::{Actor, AsyncContext, StreamHandler};
use actix_cors::Cors;
use actix_web::{middleware, web, App, Error, HttpRequest, HttpResponse, HttpServer, Responder};
use actix_web_actors::ws;
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use utils::signaling_message::SignalingMessage;
use utils::store::get_signaling_message;
use utils::store::{CONNECTIONS, SDP_STORE};
use utils::ws_session::{TextMessage, WebSocketSession};

// -----------------------------------------------------------------------------
//  Global ICE‑candidate buffer
// -----------------------------------------------------------------------------
lazy_static! {
    static ref ICE_STORE: Mutex<HashMap<String, Vec<IceCandidate>>> =
        Mutex::new(HashMap::new());
}

#[derive(Serialize, Deserialize, Clone)]
pub struct IceCandidate {
    pub candidate: String,
    #[serde(rename = "sdpMid")]
    pub sdp_mid: Option<String>,
    #[serde(rename = "sdpMLineIndex")]
    pub sdp_mline_index: Option<u32>,
}

// -----------------------------------------------------------------------------
//  HTTP handlers
// -----------------------------------------------------------------------------

// ---- POST /sdp/{streamer_id}  ----------------------------------------------
async fn post_sdp_answer(
    path: web::Path<String>,
    body: web::Json<SignalingMessage>,
) -> impl Responder {
    let id = path.into_inner();
    let ans = body.into_inner();
    log::debug!("← POST /sdp/{} : forwarding answer", id);

    if let Some(addr) = CONNECTIONS.lock().unwrap().get(&id) {
        if let Ok(serialised) = serde_json::to_string(&ans) {
            addr.do_send(TextMessage(serialised));
            return HttpResponse::Ok().body("Answer forwarded");
        }
        return HttpResponse::BadRequest().body("Could not serialise answer");
    }
    HttpResponse::NotFound().body("streamer not connected")
}

// ---- POST /ice/{streamer_id}  ----------------------------------------------
async fn post_ice_candidate(
    path: web::Path<String>,
    body: web::Json<IceCandidate>,
) -> impl Responder {
    let streamer_id = path.into_inner();
    let ice = body.into_inner();

    let mut store = ICE_STORE.lock().unwrap();
    let bucket = store.entry(streamer_id.clone()).or_default();
    bucket.push(ice.clone());

    log::debug!(
        "← POST /ice/{} : stored ICE (mid={:?}, idx={:?}) total={}",
        streamer_id,
        ice.sdp_mid,
        ice.sdp_mline_index,
        bucket.len()
    );
    HttpResponse::Ok().body("ICE candidate stored")
}

// ---- GET /sdp/{streamer_id}  -----------------------------------------------
async fn get_sdp_offer(path: web::Path<String>) -> impl Responder {
    let streamer_id = path.into_inner();
    log::debug!("→ GET  /sdp/{}", streamer_id);

    match get_signaling_message(&streamer_id) {
        Some(msg) => HttpResponse::Ok().json(msg),
        None => HttpResponse::NotFound()
            .body(format!("No SDP offer found for streamer_id: {}", streamer_id)),
    }
}

// ---- GET /ice/{streamer_id} -------------------------------------------------
// Do NOT remove entries — clone them so late ICE candidates are not lost.
async fn get_ice_candidates(path: web::Path<String>) -> impl Responder {
    let streamer_id = path.into_inner();
    let candidates = {
        let store = ICE_STORE.lock().unwrap();
        store.get(&streamer_id).cloned().unwrap_or_default()
    };
    log::debug!(
        "→ GET  /ice/{} : delivered {} candidates",
        streamer_id,
        candidates.len()
    );
    HttpResponse::Ok().json(candidates)
}

// -----------------------------------------------------------------------------
//  Web‑Socket upgrade & index route
// -----------------------------------------------------------------------------
async fn ws_index(req: HttpRequest, stream: web::Payload) -> Result<HttpResponse, Error> {
    ws::start(WebSocketSession::new(), &req, stream)
}

async fn index(_req: HttpRequest) -> &'static str {
    "Hello world, peter says hi!"
}

// -----------------------------------------------------------------------------
//  Main — custom log format with timestamp (ms‑precision) + access‑log format
// -----------------------------------------------------------------------------
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format(|buf, record| {
            writeln!(
                buf,
                "[{} {} {}] {}",
                buf.timestamp_millis(),
                record.level(),
                record.target(),
                record.args()
            )
        })
        .init();

    log::info!("starting HTTP server at http://0.0.0.0:8080");

    HttpServer::new(|| {
        let cors = Cors::default()
            .allowed_origin("http://localhost:3000")
            .allowed_origin("http://18.191.66.67:3000")
            .allowed_methods(vec!["GET", "POST"])
            .allowed_headers(vec![actix_web::http::header::CONTENT_TYPE])
            .supports_credentials();

        App::new()
            // timestamped access log
            .wrap(middleware::Logger::new(
                r#"[%t %a] "%r" %s %b "%{Referer}i" "%{User-Agent}i" %Dµs"#,
            ))
            .wrap(cors)
            .route("/", web::get().to(index))
            .route("/ws/", web::get().to(ws_index))
            .route("/sdp/{streamer_id}", web::post().to(post_sdp_answer))
            .route("/sdp/{streamer_id}", web::get().to(get_sdp_offer))
            .route("/ice/{streamer_id}", web::post().to(post_ice_candidate))
            .route("/ice/{streamer_id}", web::get().to(get_ice_candidates))
    })
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}
