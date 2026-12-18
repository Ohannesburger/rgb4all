use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::{header, StatusCode},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use rgb_core::{DeviceSnapshot, DeviceState, Effect, LhmSnapshot, Profile, RgbColor, RgbEngine};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLE_CSS: &str = include_str!("../web/style.css");
const APP_JS: &str = include_str!("../web/app.js");
const FAVICON_PNG: &[u8] = include_bytes!("../web/favicon.png");
const LOGO_ICON_PNG: &[u8] = include_bytes!("../web/logo-icon.png");
const LOGO_FULL_PNG: &[u8] = include_bytes!("../web/logo-full.png");

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<RgbEngine>,
    pub config_path: PathBuf,
}

#[derive(Serialize)]
struct StatusResponse {
    app: &'static str,
    version: &'static str,
    author: &'static str,
    contact: &'static str,
    master_power: bool,
    active_profile: Option<String>,
    lhm: LhmSnapshot,
    profiles: Vec<Profile>,
    devices: Vec<DeviceSnapshot>,
}

#[derive(Deserialize)]
struct PowerReq {
    on: bool,
}

#[derive(Deserialize)]
struct AllColorReq {
    r: u8,
    g: u8,
    b: u8,
    brightness: Option<u8>,
}

#[derive(Deserialize)]
struct AllEffectReq {
    effect: Effect,
    brightness: Option<u8>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(get_index))
        .route("/style.css", get(get_css))
        .route("/app.js", get(get_js))
        .route("/favicon.png", get(get_favicon))
        .route("/logo-icon.png", get(get_logo_icon))
        .route("/logo-full.png", get(get_logo_full))
        .route("/api/status", get(get_status))
        .route("/api/devices", get(get_devices))
        .route("/api/power", post(post_power))
        .route("/api/all/color", post(post_all_color))
        .route("/api/all/effect", post(post_all_effect))
        .route("/api/devices/:id/state", post(post_device_state))
        .route("/api/profiles", get(get_profiles).post(post_upsert_profile))
        .route("/api/profiles/:name/apply", post(post_apply_profile))
        .route("/ws", get(ws_handler))
        .with_state(state)
}

async fn get_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn get_css() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], STYLE_CSS)
}

async fn get_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
}

async fn get_favicon() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        FAVICON_PNG,
    )
}

async fn get_logo_icon() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_ICON_PNG,
    )
}

async fn get_logo_full() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_FULL_PNG,
    )
}

fn build_status(engine: &RgbEngine) -> StatusResponse {
    StatusResponse {
        app: "rgb4all",
        version: "v0.1",
        author: "Berkan Ozkan",
        contact: "berkanozkan@ymail.com",
        master_power: engine.master_power(),
        active_profile: engine.active_profile(),
        lhm: engine.lhm(),
        profiles: engine.profiles(),
        devices: engine.snapshots(),
    }
}

async fn get_status(State(st): State<AppState>) -> Json<StatusResponse> {
    Json(build_status(&st.engine))
}

async fn get_devices(State(st): State<AppState>) -> Json<Vec<DeviceSnapshot>> {
    Json(st.engine.snapshots())
}

async fn post_power(
    State(st): State<AppState>,
    Json(req): Json<PowerReq>,
) -> Json<StatusResponse> {
    st.engine.set_master_power(req.on);
    Json(build_status(&st.engine))
}

async fn post_all_color(
    State(st): State<AppState>,
    Json(req): Json<AllColorReq>,
) -> Json<StatusResponse> {
    st.engine.set_all(
        Effect::Static {
            color: RgbColor::new(req.r, req.g, req.b),
        },
        req.brightness,
    );
    Json(build_status(&st.engine))
}

async fn post_all_effect(
    State(st): State<AppState>,
    Json(req): Json<AllEffectReq>,
) -> Json<StatusResponse> {
    st.engine.set_all(req.effect, req.brightness);
    Json(build_status(&st.engine))
}

async fn post_device_state(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<DeviceState>,
) -> Result<Json<StatusResponse>, StatusCode> {
    if st.engine.set_device_state(&id, body) {
        Ok(Json(build_status(&st.engine)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn get_profiles(State(st): State<AppState>) -> Json<Vec<Profile>> {
    Json(st.engine.profiles())
}

async fn post_upsert_profile(
    State(st): State<AppState>,
    Json(profile): Json<Profile>,
) -> Json<Vec<Profile>> {
    st.engine.upsert_profile(profile);
    let _ = st.engine.save_config(&st.config_path);
    Json(st.engine.profiles())
}

async fn post_apply_profile(
    State(st): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<StatusResponse>, StatusCode> {
    if st.engine.apply_profile(&name) {
        Ok(Json(build_status(&st.engine)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(st): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, st))
}

async fn handle_ws(mut socket: WebSocket, st: AppState) {
    use tokio::sync::broadcast::error::RecvError;

    let mut rx = st.engine.subscribe();
    loop {
        tokio::select! {
            evt_res = rx.recv() => {
                match evt_res {
                    Ok(evt) => {
                        if let Ok(txt) = serde_json::to_string(&evt) {
                            if socket.send(Message::Text(txt)).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
