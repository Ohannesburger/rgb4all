use crate::automation::{detect_vendor_conflicts, AutomationManager};
use crate::plugins::{PluginManager, PluginsSummary};
use plugin_battery::{BatteryDashboardSnapshot, BatteryPluginConfigPatch};
use plugin_fan::{FanDashboardSnapshot, FanPluginConfigPatch, FanPreset};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        DefaultBodyLimit, Path, Query, Request, State,
    },
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use rgb_core::{
    AppConfig, BoxedDevice, DeviceSnapshot, DeviceState, Effect, HistoryEntry, LhmSnapshot,
    PcTelemetrySnapshot, ProcessRule, Profile, RgbColor, RgbEngine, TrayIconStyle, UiMode,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLE_CSS: &str = include_str!("../web/style.css");
const APP_JS: &str = include_str!("../web/app.js");
const OLA_JS: &[u8] = include_bytes!("../web/vendor/ola.min.js");
const MOTION_JS: &[u8] = include_bytes!("../web/vendor/motion.min.js");
const TWO_JS: &[u8] = include_bytes!("../web/vendor/two.min.js");
const FAVICON_PNG: &[u8] = include_bytes!("../web/favicon.png");
const LOGO_ICON_PNG: &[u8] = include_bytes!("../web/logo-icon.png");
const LOGO_FULL_PNG: &[u8] = include_bytes!("../web/logo-full.png");

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<RgbEngine>,
    pub config_path: PathBuf,
    pub discover_fn: Arc<dyn Fn() -> Vec<BoxedDevice> + Send + Sync>,
    pub automation: Arc<AutomationManager>,
    pub plugins: Arc<PluginManager>,
    pub actions: Arc<crate::actions::ButtonActionManager>,
    pub openrgb_sdk: Arc<crate::openrgb_sdk::OpenRgbSdkManager>,
    pub lan_enabled: bool,
    pub api_token: Option<String>,
    pub no_tray: bool,
}

#[derive(Serialize)]
struct StatusResponse {
    app: &'static str,
    version: &'static str,
    master_power: bool,
    active_profile: Option<String>,
    lhm: LhmSnapshot,
    profiles: Vec<Profile>,
    devices: Vec<DeviceSnapshot>,
    history: Vec<HistoryEntry>,
    conflicts: Vec<String>,
    process_auto_switch_enabled: bool,
    global_hotkeys_enabled: bool,
    lock_screen_blackout_enabled: bool,
    fullscreen_polling_boost: bool,
    desktop_polling_hz: u16,
    fullscreen_polling_hz: u16,
    openrgb_sdk_enabled: bool,
    openrgb_sdk_clients: Vec<String>,
    hardware_offload: bool,
    process_rules: Vec<ProcessRule>,
    hotkeys: Vec<rgb_core::types::HotkeyBinding>,
    language: Option<String>,
    preferred_ui: UiMode,
    tray_icon_style: TrayIconStyle,
    corsair_safe_mode: bool,
    amd_safe_mode: bool,
    lan_enabled: bool,
    auth_required: bool,
    plugins: PluginsSummary,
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

#[derive(Deserialize)]
struct AutomationReq {
    process_auto_switch_enabled: Option<bool>,
    global_hotkeys_enabled: Option<bool>,
    lock_screen_blackout_enabled: Option<bool>,
    fullscreen_polling_boost: Option<bool>,
    desktop_polling_hz: Option<u16>,
    fullscreen_polling_hz: Option<u16>,
    openrgb_sdk_enabled: Option<bool>,
    hardware_offload: Option<bool>,
    language: Option<String>,
    preferred_ui: Option<UiMode>,
    tray_icon_style: Option<TrayIconStyle>,
    process_rules: Option<Vec<ProcessRule>>,
    hotkeys: Option<Vec<rgb_core::types::HotkeyBinding>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ImportProfilesReq {
    List(Vec<Profile>),
    Wrapped { profiles: Vec<Profile> },
}

const MAX_PROFILES_COUNT: usize = 64;
const MAX_PROFILE_NAME_LEN: usize = 64;
const MAX_PROFILE_BODY_BYTES: usize = 512 * 1024;

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut diff = ab.len() ^ bb.len();
    let max_len = ab.len().max(bb.len());
    for i in 0..max_len {
        let x = ab.get(i).copied().unwrap_or(0);
        let y = bb.get(i).copied().unwrap_or(0);
        diff |= (x ^ y) as usize;
    }
    diff == 0
}

fn query_token_allowed_path(path: &str) -> bool {
    path == "/ws" || path == "/api/profiles/export" || path == "/api/audio/mic-test/sample.wav"
}

fn parse_authority(raw: &str) -> Option<(String, Option<u16>)> {
    let s = raw.trim();
    if s.is_empty()
        || s.contains('@')
        || s.contains('/')
        || s.contains('\\')
        || s.contains(char::is_whitespace)
    {
        return None;
    }
    if let Some(after_open) = s.strip_prefix('[') {
        let (ipv6, rest) = after_open.split_once(']')?;
        if ipv6.is_empty() {
            return None;
        }
        let port = if rest.is_empty() {
            None
        } else {
            let p = rest.strip_prefix(':')?;
            Some(p.parse::<u16>().ok()?)
        };
        return Some((format!("[{}]", ipv6.to_ascii_lowercase()), port));
    }
    if let Some((host, port_str)) = s.split_once(':') {
        if host.is_empty() || port_str.contains(':') {
            return None;
        }
        let port = port_str.parse::<u16>().ok()?;
        Some((host.to_ascii_lowercase(), Some(port)))
    } else {
        Some((s.to_ascii_lowercase(), None))
    }
}

fn is_loopback_authority(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

pub(crate) fn is_allowed_host_and_origin(
    lan_enabled: bool,
    host_hdr: Option<&str>,
    origin_hdr: Option<&str>,
) -> bool {
    let parsed_host = match host_hdr {
        Some(h) => {
            let Some(auth) = parse_authority(h) else {
                return false;
            };
            if !lan_enabled && !is_loopback_authority(&auth.0) {
                return false;
            }
            Some(auth)
        }
        None => None,
    };

    if let Some(origin) = origin_hdr {
        let origin = origin.trim();
        if origin.eq_ignore_ascii_case("tauri://localhost") {
            return true;
        }
        let rest = if origin.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://")) {
            &origin[7..]
        } else if origin.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) {
            &origin[8..]
        } else {
            return false;
        };
        let Some(origin_auth) = parse_authority(rest) else {
            return false;
        };
        if is_loopback_authority(&origin_auth.0)
            || (origin_auth.0 == "tauri.localhost" && origin_auth.1.is_none())
        {
            return true;
        }
        if lan_enabled {
            if let Some(host_auth) = parsed_host {
                return origin_auth == host_auth;
            }
        }
        return false;
    }

    true
}

async fn origin_and_host_guard_middleware(
    State(st): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let host_hdr = match req.headers().get(header::HOST) {
        Some(v) => match v.to_str() {
            Ok(s) => Some(s),
            Err(_) => {
                return (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({ "error": "forbidden host" })),
                )
                    .into_response();
            }
        },
        None => None,
    };
    let origin_hdr = match req.headers().get(header::ORIGIN) {
        Some(v) => match v.to_str() {
            Ok(s) => Some(s),
            Err(_) => {
                return (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({ "error": "forbidden origin" })),
                )
                    .into_response();
            }
        },
        None => None,
    };

    if !is_allowed_host_and_origin(st.lan_enabled, host_hdr, origin_hdr) {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "forbidden origin or host" })),
        )
            .into_response();
    }
    next.run(req).await
}

async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self' ws: wss:; frame-ancestors 'none'",
        ),
    );
    resp
}

async fn auth_middleware(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let Some(ref expected) = st.api_token else {
        return next.run(req).await;
    };

    let bearer = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(str::trim);

    let header_tok = req
        .headers()
        .get("x-api-token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim);

    let query_tok = if query_token_allowed_path(req.uri().path()) {
        req.uri().query().and_then(|q| {
            q.split('&').find_map(|pair| {
                let (k, v) = pair.split_once('=')?;
                if k == "token" {
                    Some(v)
                } else {
                    None
                }
            })
        })
    } else {
        None
    };

    let ok = bearer.is_some_and(|t| constant_time_eq(t, expected))
        || header_tok.is_some_and(|t| constant_time_eq(t, expected))
        || query_tok.is_some_and(|t| constant_time_eq(t, expected));

    if ok {
        next.run(req).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "unauthorized" })),
        )
            .into_response()
    }
}

pub fn build_router(state: AppState) -> Router {
    let profile_mut = Router::new()
        .route("/api/profiles", post(post_upsert_profile))
        .route("/api/profiles/import", post(post_import_profiles))
        .layer(DefaultBodyLimit::max(MAX_PROFILE_BODY_BYTES));

    let protected = Router::new()
        .route("/api/status", get(get_status))
        .route("/api/devices", get(get_devices))
        .route("/api/devices/refresh", post(post_refresh_devices))
        .route("/api/drivers/smbus", post(post_drivers_smbus))
        .route("/api/power", post(post_power))
        .route("/api/all/color", post(post_all_color))
        .route("/api/all/effect", post(post_all_effect))
        .route("/api/devices/:id/state", post(post_device_state))
        .route("/api/devices/:id/mouse-tuning", get(get_mouse_tuning).post(post_mouse_tuning))
        .route("/api/devices/:id/thumbwheel", get(get_thumbwheel).post(post_thumbwheel))
        .route("/api/devices/:id/button-actions", get(get_button_actions).post(post_button_action))
        .route("/api/audio/system", get(get_system_audio).post(post_system_audio))
        .route("/api/audio/test", post(post_audio_test))
        .route("/api/mouse/scroll-lines", get(get_scroll_lines).post(post_scroll_lines))
        .route("/api/audio/eq-apo", get(get_eq_apo).post(post_eq_apo))
        .route("/api/audio/eq-apo/configurator", post(post_eq_apo_configurator))
        .route("/api/automation", post(post_automation))
        .route("/api/profiles", get(get_profiles))
        .route("/api/profiles/export", get(get_export_profiles))
        .route("/api/profiles/:name", delete(delete_profile))
        .route("/api/profiles/:name/apply", post(post_apply_profile))
        .route("/api/update/check", get(get_update_check))
        .route("/api/update/apply", post(post_update_apply))
        .route("/api/update/status", get(get_update_status))
        .route("/api/service/stop", post(post_service_stop))
        .route("/api/plugins/battery", get(get_battery_plugin))
        .route("/api/plugins/battery/install", post(post_battery_install))
        .route("/api/plugins/battery/uninstall", post(post_battery_uninstall))
        .route("/api/plugins/battery/config", post(post_battery_config))
        .route("/api/plugins/battery/refresh", post(post_battery_refresh))
        .route("/api/plugins/fan", get(get_fan_plugin))
        .route("/api/plugins/fan/install", post(post_fan_install))
        .route("/api/plugins/fan/uninstall", post(post_fan_uninstall))
        .route("/api/plugins/fan/config", post(post_fan_config))
        .route("/api/plugins/fan/import-fancontrol", post(post_fan_import))
        .route("/api/plugins/fan/preset", post(post_fan_preset))
        .route("/api/plugins/fan/export", get(get_fan_export))
        .route("/api/plugins/fan/reset-auto", post(post_fan_reset_auto))
        .route("/api/plugins/fan/test", post(post_fan_test))
        .route("/api/plugins/ha", get(get_ha_plugin))
        .route("/api/plugins/ha/install", post(post_ha_install))
        .route("/api/plugins/ha/uninstall", post(post_ha_uninstall))
        .route("/api/plugins/ha/config", post(post_ha_config))
        .route("/api/plugins/ha/refresh", post(post_ha_refresh))
        .route("/api/plugins/ha/entity/control", post(post_ha_entity_control))
        .route("/api/hardware/report", post(post_hardware_report))
        .route("/api/audio/mic-test/start", post(post_mic_test_start))
        .route("/api/audio/mic-test/stop", post(post_mic_test_stop))
        .route("/api/audio/mic-test/sample.wav", get(get_mic_test_sample_wav))
        .route("/api/audio/mic-test/download", post(post_mic_test_download))
        .route("/api/telemetry", get(get_telemetry))
        .route("/api/catalog", get(get_catalog))
        .route("/api/import/external", post(post_import_external))
        .route("/api/settings/export", get(get_settings_export))
        .route("/api/settings/export-file", post(post_settings_export_file))
        .route("/api/settings/import", post(post_settings_import))
        .route("/ws", get(ws_handler))
        .merge(profile_mut)
        .route_layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            origin_and_host_guard_middleware,
        ));

    Router::new()
        .route("/", get(get_index))
        .route("/style.css", get(get_css))
        .route("/app.js", get(get_js))
        .route("/vendor/ola.min.js", get(get_ola_js))
        .route("/vendor/motion.min.js", get(get_motion_js))
        .route("/vendor/two.min.js", get(get_two_js))
        .route("/favicon.png", get(get_favicon))
        .route("/logo-icon.png", get(get_logo_icon))
        .route("/logo-full.png", get(get_logo_full))
        .merge(protected)
        .layer(middleware::from_fn(security_headers_middleware))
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

async fn get_ola_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        OLA_JS,
    )
}

async fn get_motion_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        MOTION_JS,
    )
}

async fn get_two_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        TWO_JS,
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

fn build_status(st: &AppState) -> StatusResponse {
    let engine = &st.engine;
    let (corsair_safe_mode, amd_safe_mode) = engine.smbus_safe_modes();
    StatusResponse {
        app: "rgb4all",
        version: concat!("v", env!("CARGO_PKG_VERSION")),
        master_power: engine.master_power(),
        active_profile: engine.active_profile(),
        lhm: engine.lhm(),
        profiles: engine.profiles(),
        devices: engine.snapshots(),
        history: engine.recent_history(5),
        conflicts: engine.conflicts(),
        process_auto_switch_enabled: engine.process_auto_switch_enabled(),
        global_hotkeys_enabled: engine.global_hotkeys_enabled(),
        lock_screen_blackout_enabled: engine.lock_screen_blackout_enabled(),
        fullscreen_polling_boost: engine.fullscreen_polling_boost_enabled(),
        desktop_polling_hz: engine.desktop_polling_hz(),
        fullscreen_polling_hz: engine.fullscreen_polling_hz(),
        openrgb_sdk_enabled: engine.openrgb_sdk_enabled(),
        openrgb_sdk_clients: st.openrgb_sdk.connected_clients(),
        hardware_offload: engine.hardware_offload_enabled(),
        process_rules: engine.process_rules(),
        hotkeys: engine.hotkeys(),
        language: engine.language(),
        preferred_ui: engine.preferred_ui(),
        tray_icon_style: engine.tray_icon_style(),
        corsair_safe_mode,
        amd_safe_mode,
        lan_enabled: st.lan_enabled,
        auth_required: st.api_token.is_some(),
        plugins: st.plugins.summary(),
    }
}

async fn get_status(State(st): State<AppState>) -> Json<StatusResponse> {
    Json(build_status(&st))
}

async fn get_telemetry(State(st): State<AppState>) -> Json<PcTelemetrySnapshot> {
    Json(st.plugins.pc_telemetry())
}

async fn get_devices(State(st): State<AppState>) -> Json<Vec<DeviceSnapshot>> {
    Json(st.engine.snapshots())
}

#[derive(Deserialize)]
struct SmbusSafeModeReq {
    corsair_safe_mode: Option<bool>,
    amd_safe_mode: Option<bool>,
}

async fn post_drivers_smbus(
    State(st): State<AppState>,
    Json(req): Json<SmbusSafeModeReq>,
) -> Result<Json<StatusResponse>, StatusCode> {
    let mut cfg = AppConfig::load_or_default(&st.config_path);
    if let Some(v) = req.corsair_safe_mode {
        cfg.drivers.corsair.safe_mode = v;
    }
    if let Some(v) = req.amd_safe_mode {
        cfg.drivers.amd.safe_mode = v;
    }
    let _ = st
        .engine
        .set_smbus_safe_modes(req.corsair_safe_mode, req.amd_safe_mode);
    let _ = cfg.save(&st.config_path);
    let discover_fn = Arc::clone(&st.discover_fn);
    let new_devices = tokio::task::spawn_blocking(move || (discover_fn)())
        .await
        .unwrap_or_default();
    st.engine.replace_devices(new_devices);
    let acts = Arc::clone(&st.actions);
    let eng_acts = Arc::clone(&st.engine);
    let _ = tokio::task::spawn_blocking(move || acts.apply_saved_to_devices(&eng_acts)).await;
    Ok(Json(build_status(&st)))
}

async fn post_refresh_devices(State(st): State<AppState>) -> Json<StatusResponse> {
    let discover_fn = Arc::clone(&st.discover_fn);
    let new_devices = tokio::task::spawn_blocking(move || (discover_fn)())
        .await
        .unwrap_or_default();
    st.engine.replace_devices(new_devices);
    let acts = Arc::clone(&st.actions);
    let eng_acts = Arc::clone(&st.engine);
    let _ = tokio::task::spawn_blocking(move || acts.apply_saved_to_devices(&eng_acts)).await;
    let conflicts = tokio::task::spawn_blocking(detect_vendor_conflicts)
        .await
        .unwrap_or_default();
    st.engine.set_conflicts(conflicts);
    Json(build_status(&st))
}

async fn post_power(
    State(st): State<AppState>,
    Json(req): Json<PowerReq>,
) -> Json<StatusResponse> {
    st.engine.set_master_power(req.on);
    Json(build_status(&st))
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
    Json(build_status(&st))
}

async fn post_all_effect(
    State(st): State<AppState>,
    Json(req): Json<AllEffectReq>,
) -> Json<StatusResponse> {
    st.engine.set_all(req.effect, req.brightness);
    Json(build_status(&st))
}

async fn post_device_state(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<DeviceState>,
) -> Result<Json<StatusResponse>, StatusCode> {
    if st.engine.set_device_state(&id, body) {
        Ok(Json(build_status(&st)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

#[derive(Deserialize, Default)]
struct MouseTuningQuery {
    #[serde(default)]
    force: bool,
}

async fn get_mouse_tuning(
    State(st): State<AppState>,
    Path(id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<MouseTuningQuery>,
) -> Result<Json<rgb_core::MouseTuningInfo>, StatusCode> {
    let eng = Arc::clone(&st.engine);
    let force = q.force;
    let res = tokio::task::spawn_blocking(move || eng.get_mouse_tuning_with_force(&id, force))
        .await
        .ok()
        .flatten();
    res.map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn post_mouse_tuning(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<rgb_core::MouseTuningPatch>,
) -> Result<Json<rgb_core::MouseTuningInfo>, StatusCode> {
    let inv_sync = req.thumbwheel_inverted;
    let dev_id = id.clone();
    let eng = Arc::clone(&st.engine);
    let res = tokio::task::spawn_blocking(move || eng.set_mouse_tuning_patch(&id, &req))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    if let Some(inv) = inv_sync {
        st.actions.sync_thumbwheel_inverted(&dev_id, inv);
    }
    res.map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn get_thumbwheel(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> Json<rgb_core::ThumbWheelConfig> {
    Json(st.actions.get_thumbwheel(&id))
}

async fn post_thumbwheel(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(cfg): Json<rgb_core::ThumbWheelConfig>,
) -> Result<Json<rgb_core::ThumbWheelConfig>, StatusCode> {
    let mgr = Arc::clone(&st.actions);
    let eng = Arc::clone(&st.engine);
    let res = tokio::task::spawn_blocking(move || mgr.set_thumbwheel(&eng, &id, cfg))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(res))
}

async fn get_system_audio() -> Json<rgb_core::SystemAudioState> {
    let state = tokio::task::spawn_blocking(rgb_core::win_os::read_system_audio_state)
        .await
        .unwrap_or_default();
    Json(state)
}

async fn post_system_audio(
    Json(patch): Json<rgb_core::SystemAudioPatch>,
) -> Json<rgb_core::SystemAudioState> {
    let state = tokio::task::spawn_blocking(move || {
        rgb_core::win_os::apply_system_audio_patch(&patch)
    })
    .await
    .unwrap_or_default();
    Json(state)
}

async fn post_audio_test() -> Result<Json<serde_json::Value>, StatusCode> {
    tokio::task::spawn_blocking(rgb_core::win_os::play_audio_test_tone)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize, Serialize)]
struct ScrollLinesDto {
    lines: u32,
}

async fn get_scroll_lines() -> Json<ScrollLinesDto> {
    let lines = tokio::task::spawn_blocking(rgb_core::win_os::get_mouse_wheel_scroll_lines)
        .await
        .unwrap_or(3);
    Json(ScrollLinesDto { lines })
}

async fn post_scroll_lines(Json(req): Json<ScrollLinesDto>) -> Json<ScrollLinesDto> {
    let lines = req.lines.clamp(1, 20);
    let _ = tokio::task::spawn_blocking(move || rgb_core::win_os::set_mouse_wheel_scroll_lines(lines)).await;
    Json(ScrollLinesDto { lines })
}

async fn get_eq_apo(State(st): State<AppState>) -> Json<rgb_core::EqualizerApoStatus> {
    let dir = st
        .config_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    let res = tokio::task::spawn_blocking(move || rgb_core::win_os::read_equalizer_apo_status(&dir))
        .await
        .unwrap_or_default();
    Json(res)
}

async fn post_eq_apo(
    State(st): State<AppState>,
    Json(profile): Json<rgb_core::EqualizerApoProfile>,
) -> Json<rgb_core::EqualizerApoStatus> {
    let dir = st
        .config_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    let res = tokio::task::spawn_blocking(move || {
        rgb_core::win_os::apply_equalizer_apo_profile(&dir, &profile)
    })
    .await
    .unwrap_or_default();
    Json(res)
}

async fn post_eq_apo_configurator() -> Result<Json<serde_json::Value>, StatusCode> {
    tokio::task::spawn_blocking(rgb_core::win_os::launch_equalizer_apo_device_selector)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|p| Json(serde_json::json!({ "ok": true, "path": p })))
        .map_err(|_| StatusCode::NOT_FOUND)
}

#[derive(Deserialize, Default)]
struct LayerQuery {
    #[serde(default)]
    layer: u8,
}

async fn get_button_actions(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<LayerQuery>,
) -> Json<std::collections::HashMap<u16, rgb_core::ButtonAction>> {
    Json(st.actions.get_device_actions(&id, q.layer))
}

#[derive(Deserialize)]
struct SetButtonActionReq {
    cid: u16,
    #[serde(default)]
    layer: u8,
    action: rgb_core::ButtonAction,
}

async fn post_button_action(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<SetButtonActionReq>,
) -> Result<Json<std::collections::HashMap<u16, rgb_core::ButtonAction>>, StatusCode> {
    let acts = Arc::clone(&st.actions);
    let eng = Arc::clone(&st.engine);
    let res = tokio::task::spawn_blocking(move || {
        acts.set_action(&eng, &id, req.cid, req.layer, req.action)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(res))
}

async fn post_automation(
    State(st): State<AppState>,
    Json(req): Json<AutomationReq>,
) -> Json<StatusResponse> {
    st.engine.update_automation(
        req.process_auto_switch_enabled,
        req.global_hotkeys_enabled,
        req.lock_screen_blackout_enabled,
        req.hardware_offload,
        req.language,
    );
    if req.fullscreen_polling_boost.is_some()
        || req.desktop_polling_hz.is_some()
        || req.fullscreen_polling_hz.is_some()
    {
        st.engine.set_fullscreen_polling_config(
            req.fullscreen_polling_boost,
            req.desktop_polling_hz,
            req.fullscreen_polling_hz,
        );
    }
    if let Some(sdk_on) = req.openrgb_sdk_enabled {
        st.engine.set_openrgb_sdk_enabled(sdk_on);
        st.openrgb_sdk.sync(&st.engine);
    }
    if let Some(mode) = req.preferred_ui {
        st.engine.set_preferred_ui(mode);
    }
    if let Some(style) = req.tray_icon_style {
        st.engine.set_tray_icon_style(style);
    }
    if let Some(rules) = req.process_rules {
        st.engine.set_process_rules(rules);
    }
    if let Some(hk) = req.hotkeys {
        st.engine.set_hotkeys(hk);
        st.automation.reload_hotkeys(&st.engine);
    }
    st.automation.sync(&st.engine);
    Json(build_status(&st))
}

async fn get_catalog() -> Json<rgb_core::catalog::DeviceCatalog> {
    Json(rgb_core::catalog::load_catalog())
}

#[derive(Deserialize)]
struct ExternalImportReq {
    #[serde(default)]
    format: Option<String>,
    content: String,
}

#[derive(Serialize)]
struct ExternalImportResp {
    imported_profiles: usize,
    imported_macros: usize,
    warnings: Vec<String>,
}

fn parse_external_import(format_hint: Option<&str>, content: &str) -> (Vec<Profile>, usize, Vec<String>) {
    let trimmed = content.trim_start_matches('\u{feff}').trim();
    let is_xml = format_hint
        .map(|f| f.eq_ignore_ascii_case("xml") || f.eq_ignore_ascii_case("synapse-xml"))
        .unwrap_or_else(|| trimmed.starts_with('<'));
    let mut profiles = Vec::new();
    let mut macro_count = 0usize;
    let mut warnings = Vec::new();

    if is_xml {
        // Basic Razer Synapse XML macro & lighting cue detection
        let key_events = trimmed.matches("<KeyEvent").count();
        let delays = trimmed.matches("<Delay").count();
        if key_events > 0 {
            macro_count += 1;
            if delays > 0 {
                warnings.push(format!("Detected Synapse XML macro ({key_events} key events, {delays} delays)."));
            }
        } else {
            warnings.push("No <KeyEvent> nodes found in XML input.".into());
        }
        return (profiles, macro_count, warnings);
    }

    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        warnings.push("Input is not valid JSON or Synapse XML.".into());
        return (profiles, macro_count, warnings);
    };

    // Extract generic/rgb4all/G HUB/iCUE color profiles
    if let Some(arr) = val.as_array() {
        for item in arr {
            if let Some(p) = extract_profile_from_json(item) {
                profiles.push(p);
            }
        }
    } else if let Some(obj) = val.as_object() {
        if let Some(arr) = obj.get("profiles").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(p) = extract_profile_from_json(item) {
                    profiles.push(p);
                }
            }
        } else if let Some(p) = extract_profile_from_json(&val) {
            profiles.push(p);
        }
        if let Some(arr) = obj.get("macros").and_then(|v| v.as_array()) {
            macro_count += arr.len();
        }
    }

    if profiles.is_empty() && macro_count == 0 {
        warnings.push("No compatible profiles or macros detected in JSON.".into());
    }
    (profiles, macro_count, warnings)
}

fn extract_profile_from_json(v: &serde_json::Value) -> Option<Profile> {
    if let Ok(p) = serde_json::from_value::<Profile>(v.clone()) {
        return Some(p);
    }
    let obj = v.as_object()?;
    let name = obj
        .get("name")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let color = if let Some(hex) = obj.get("color").and_then(|x| x.as_str()) {
        let h = hex.trim_start_matches('#');
        if h.len() == 6 {
            let r = u8::from_str_radix(&h[0..2], 16).ok()?;
            let g = u8::from_str_radix(&h[2..4], 16).ok()?;
            let b = u8::from_str_radix(&h[4..6], 16).ok()?;
            RgbColor::new(r, g, b)
        } else {
            return None;
        }
    } else if let Some(c) = obj.get("color").and_then(|x| x.as_object()) {
        RgbColor::new(
            c.get("r")?.as_u64()? as u8,
            c.get("g")?.as_u64()? as u8,
            c.get("b")?.as_u64()? as u8,
        )
    } else {
        RgbColor::new(
            obj.get("r")?.as_u64()? as u8,
            obj.get("g")?.as_u64()? as u8,
            obj.get("b")?.as_u64()? as u8,
        )
    };
    let brightness = obj
        .get("brightness")
        .and_then(|x| x.as_u64())
        .unwrap_or(100)
        .min(100) as u8;
    Some(Profile {
        name: name.chars().take(MAX_PROFILE_NAME_LEN).collect(),
        brightness,
        effect: Effect::Static { color },
        overrides: std::collections::HashMap::new(),
    })
}

async fn post_import_external(
    State(st): State<AppState>,
    Json(req): Json<ExternalImportReq>,
) -> Json<ExternalImportResp> {
    let (profiles, macros, warnings) =
        parse_external_import(req.format.as_deref(), &req.content);
    let imported_profiles = profiles.len();
    for p in profiles {
        st.engine.upsert_profile(p);
    }
    if imported_profiles > 0 {
        st.engine.record_history(
            "profile",
            format!("Imported {imported_profiles} external profile(s)"),
            format!("{imported_profiles} harici profil içe aktarıldı"),
        );
    }
    Json(ExternalImportResp {
        imported_profiles,
        imported_macros: macros,
        warnings,
    })
}

async fn get_profiles(State(st): State<AppState>) -> Json<Vec<Profile>> {
    Json(st.engine.profiles())
}

async fn get_export_profiles(State(st): State<AppState>) -> impl IntoResponse {
    let payload = serde_json::to_string_pretty(&st.engine.profiles()).unwrap_or_else(|_| "[]".into());
    let disp = format!(
        "attachment; filename=\"{}\"",
        rgb_core::win_os::stamp_export_filename("rgb4all-profiles.json")
    );
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, disp),
        ],
        payload,
    )
}

async fn post_import_profiles(
    State(st): State<AppState>,
    Json(req): Json<ImportProfilesReq>,
) -> Json<StatusResponse> {
    let list: Vec<Profile> = match req {
        ImportProfilesReq::List(v) => v,
        ImportProfilesReq::Wrapped { profiles } => profiles,
    }
    .into_iter()
    .filter(|p| {
        let len = p.name.trim().chars().count();
        (1..=MAX_PROFILE_NAME_LEN).contains(&len)
    })
    .take(MAX_PROFILES_COUNT)
    .collect();
    if st.engine.import_profiles(list) > 0 {
        let _ = st.engine.save_config(&st.config_path);
    }
    Json(build_status(&st))
}

async fn post_upsert_profile(
    State(st): State<AppState>,
    Json(profile): Json<Profile>,
) -> Result<Json<Vec<Profile>>, StatusCode> {
    let name_len = profile.name.trim().chars().count();
    if !(1..=MAX_PROFILE_NAME_LEN).contains(&name_len) {
        return Err(StatusCode::BAD_REQUEST);
    }
    st.engine.upsert_profile(profile);
    let _ = st.engine.save_config(&st.config_path);
    Ok(Json(st.engine.profiles()))
}

async fn delete_profile(
    State(st): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<StatusResponse>, StatusCode> {
    if st.engine.delete_profile(&name) {
        let _ = st.engine.save_config(&st.config_path);
        Ok(Json(build_status(&st)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn post_apply_profile(
    State(st): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<StatusResponse>, StatusCode> {
    if st.engine.apply_profile(&name) {
        Ok(Json(build_status(&st)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

#[derive(Deserialize, Default)]
struct UpdateCheckQuery {
    include_beta: Option<bool>,
}

#[derive(Deserialize, Default)]
struct UpdateApplyReq {
    include_beta: Option<bool>,
    force_stable: Option<bool>,
}

async fn get_update_check(
    axum::extract::Query(q): axum::extract::Query<UpdateCheckQuery>,
) -> Result<Json<crate::updater::UpdateCheckResult>, (StatusCode, Json<serde_json::Value>)> {
    match crate::updater::check_release(q.include_beta.unwrap_or(false)).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => Err((
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )),
    }
}

async fn get_update_status() -> Json<serde_json::Value> {
    let (pct, status) = crate::updater::current_update_progress();
    Json(serde_json::json!({ "pct": pct, "status": status }))
}

async fn post_service_stop() -> Json<serde_json::Value> {
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        std::process::exit(0);
    });
    Json(serde_json::json!({ "ok": true }))
}

async fn post_update_apply(
    State(st): State<AppState>,
    body: Option<Json<UpdateApplyReq>>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let req = body.map(|b| b.0).unwrap_or_default();
    let include_beta = req.include_beta.unwrap_or(false);
    let force_stable = req.force_stable.unwrap_or(false);
    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            ));
        }
    };
    let install_dir = cur_exe.parent().unwrap_or_else(|| std::path::Path::new("."));
    let new_ver = if cfg!(windows) && !rgb_core::win_os::is_dir_writable(install_dir) {
        let info = match crate::updater::check_release(include_beta && !force_stable).await {
            Ok(v) => v,
            Err(e) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": e.to_string() })),
                ));
            }
        };
        if !info.update_available && !(force_stable && info.is_beta_ahead_of_stable) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": format!(
                        "Already running latest version {} (remote: {})",
                        info.current_version, info.latest_version
                    )
                })),
            ));
        }
        if let Err(e) = crate::updater::spawn_elevated_update_apply(
            &cur_exe,
            std::process::id(),
            include_beta,
            force_stable,
        ) {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "error": e.to_string() })),
            ));
        }
        info.latest_version
    } else {
        let prog = crate::updater::UpdateProgressWindow::show("Downloading update package...");
        prog.set_progress(40, "Downloading & verifying SHA-256 checksum...");
        let bundle = match crate::updater::download_and_verify_bundle(include_beta, force_stable).await {
            Ok(v) => v,
            Err(e) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": e.to_string() })),
                ));
            }
        };
        prog.set_progress(80, &format!("Installing {}...", bundle.version));
        if let Err(e) = crate::updater::apply_verified_bundle(&cur_exe, &bundle) {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            ));
        }
        prog.set_progress(100, "Restarting rgb4all...");
        let no_tray = st.no_tray;
        if let Err(e) =
            crate::updater::schedule_clean_restart(&cur_exe, no_tray, Some(&bundle.version))
        {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            ));
        }
        bundle.version
    };
    st.engine.record_history(
        "system",
        format!("Updated to {new_ver}, restarting..."),
        format!("{new_ver} sürümüne güncellendi, yeniden başlatılıyor..."),
    );
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        std::process::exit(0);
    });
    Ok(Json(serde_json::json!({
        "ok": true,
        "updated_to": new_ver,
        "restarting": true
    })))
}

async fn ws_handler(ws: WebSocketUpgrade, State(st): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, st))
}

#[derive(Deserialize)]
struct FanImportReq {
    json: String,
}

async fn get_battery_plugin(State(st): State<AppState>) -> Json<BatteryDashboardSnapshot> {
    Json(st.plugins.battery_snapshot())
}

async fn post_battery_install(State(st): State<AppState>) -> Json<BatteryDashboardSnapshot> {
    Json(st.plugins.install_battery().await)
}

async fn post_battery_uninstall(State(st): State<AppState>) -> Json<BatteryDashboardSnapshot> {
    Json(st.plugins.uninstall_battery())
}

async fn post_battery_config(
    State(st): State<AppState>,
    Json(patch): Json<BatteryPluginConfigPatch>,
) -> Json<BatteryDashboardSnapshot> {
    Json(st.plugins.update_battery_config(patch))
}

async fn post_battery_refresh(State(st): State<AppState>) -> Json<BatteryDashboardSnapshot> {
    Json(st.plugins.refresh_battery().await)
}

async fn get_fan_plugin(State(st): State<AppState>) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.fan_snapshot())
}

async fn post_fan_install(State(st): State<AppState>) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.install_fan().await)
}

async fn post_fan_uninstall(State(st): State<AppState>) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.uninstall_fan())
}

async fn post_fan_config(
    State(st): State<AppState>,
    Json(patch): Json<FanPluginConfigPatch>,
) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.update_fan_config(patch))
}

async fn post_fan_import(
    State(st): State<AppState>,
    Json(req): Json<FanImportReq>,
) -> Result<Json<FanDashboardSnapshot>, StatusCode> {
    st.plugins
        .import_fancontrol(&req.json)
        .map(Json)
        .map_err(|_| StatusCode::BAD_REQUEST)
}

async fn get_fan_export(State(st): State<AppState>) -> impl IntoResponse {
    let snap = st.plugins.fan_snapshot();
    let payload = serde_json::to_string_pretty(&snap.config).unwrap_or_else(|_| "{}".into());
    let disp = format!(
        "attachment; filename=\"{}\"",
        rgb_core::win_os::stamp_export_filename("rgb4all-fan-config.json")
    );
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, disp),
        ],
        payload,
    )
}

#[derive(Deserialize)]
struct FanPresetReq {
    preset: FanPreset,
}

async fn post_fan_preset(
    State(st): State<AppState>,
    Json(req): Json<FanPresetReq>,
) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.apply_fan_preset(req.preset))
}

#[derive(Deserialize)]
struct FanTestReq {
    mode: String,
    control_id: Option<String>,
    pct: Option<f32>,
    duration_sec: Option<u64>,
    #[serde(default)]
    include_pumps: bool,
}

async fn post_fan_test(
    State(st): State<AppState>,
    Json(req): Json<FanTestReq>,
) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.set_fan_test(
        &req.mode,
        req.control_id,
        req.pct,
        req.duration_sec,
        req.include_pumps,
    ))
}

async fn post_fan_reset_auto(State(st): State<AppState>) -> Json<FanDashboardSnapshot> {
    Json(st.plugins.reset_fan_auto())
}

#[derive(Deserialize)]
struct HaControlReq {
    entity_id: String,
    domain: String,
    turn_on: bool,
    rgb_color: Option<[u8; 3]>,
    brightness: Option<u8>,
    #[serde(default)]
    effect: Option<String>,
}

async fn get_ha_plugin(State(st): State<AppState>) -> Json<plugin_ha::HaDashboardSnapshot> {
    Json(st.plugins.ha_snapshot())
}

async fn post_ha_install(State(st): State<AppState>) -> Json<plugin_ha::HaDashboardSnapshot> {
    Json(st.plugins.install_ha().await)
}

async fn post_ha_uninstall(State(st): State<AppState>) -> Json<plugin_ha::HaDashboardSnapshot> {
    Json(st.plugins.uninstall_ha())
}

async fn post_ha_config(
    State(st): State<AppState>,
    Json(patch): Json<plugin_ha::HaPluginConfigPatch>,
) -> Json<plugin_ha::HaDashboardSnapshot> {
    Json(st.plugins.update_ha_config(patch).await)
}

async fn post_ha_refresh(State(st): State<AppState>) -> Json<plugin_ha::HaDashboardSnapshot> {
    Json(st.plugins.refresh_ha_entities().await)
}

async fn post_ha_entity_control(
    State(st): State<AppState>,
    Json(req): Json<HaControlReq>,
) -> Result<Json<plugin_ha::HaDashboardSnapshot>, StatusCode> {
    let res = st
        .plugins
        .control_ha_entity(
            &req.entity_id,
            &req.domain,
            req.turn_on,
            req.rgb_color,
            req.brightness,
            req.effect.as_deref(),
        )
        .await;
    if res.is_ok() {
        let plugins_bg = Arc::clone(&st.plugins);
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            let _ = plugins_bg.refresh_ha_entities().await;
        });
    }
    res.map(Json).map_err(|_| StatusCode::BAD_GATEWAY)
}

static LAST_MIC_WAV: std::sync::OnceLock<std::sync::Mutex<Option<Vec<u8>>>> =
    std::sync::OnceLock::new();

#[derive(Deserialize, Default)]
struct MicTestStartReq {
    device_hint: Option<String>,
}

#[derive(Deserialize, Default)]
struct MicTestDownloadReq {
    filename: Option<String>,
}

async fn post_mic_test_start(
    body: Option<Json<MicTestStartReq>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let hint = body.and_then(|b| b.0.device_hint);
    match tokio::task::spawn_blocking(move || rgb_core::win_os::start_native_mic_recording(hint)).await {
        Ok(Ok(device)) => Ok(Json(serde_json::json!({ "ok": true, "device": device }))),
        Ok(Err(e)) => Err((StatusCode::BAD_REQUEST, e.to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn post_mic_test_stop() -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    match tokio::task::spawn_blocking(rgb_core::win_os::stop_native_mic_recording).await {
        Ok(Ok((wav, device))) => {
            let bytes = wav.len();
            let data_url = format!("data:audio/wav;base64,{}", rgb_core::win_os::b64_encode(&wav));
            if let Ok(mut g) = LAST_MIC_WAV.get_or_init(|| std::sync::Mutex::new(None)).lock() {
                *g = Some(wav);
            }
            Ok(Json(serde_json::json!({
                "ok": true,
                "device": device,
                "bytes": bytes,
                "wav_data_url": data_url
            })))
        }
        Ok(Err(e)) => Err((StatusCode::BAD_REQUEST, e.to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn get_mic_test_sample_wav() -> Result<Response, StatusCode> {
    let bytes = LAST_MIC_WAV
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .ok_or(StatusCode::NOT_FOUND)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "audio/wav")
        .header(header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn post_mic_test_download(
    body: Option<Json<MicTestDownloadReq>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let bytes = LAST_MIC_WAV
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .ok_or_else(|| (StatusCode::NOT_FOUND, "No recorded sample available".to_string()))?;
    let raw_name = body
        .and_then(|b| b.0.filename)
        .unwrap_or_else(|| "rgb4all-mic-sample.wav".to_string());
    let safe_name = std::path::Path::new(&raw_name)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("rgb4all-mic-sample.wav");
    let final_name = if safe_name.to_ascii_lowercase().ends_with(".wav") {
        rgb_core::win_os::stamp_export_filename(safe_name)
    } else {
        rgb_core::win_os::stamp_export_filename(&format!("{safe_name}.wav"))
    };
    let base_dir = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .map(|home| {
            let dl = home.join("Downloads");
            if dl.is_dir() {
                dl
            } else {
                let desk = home.join("Desktop");
                if desk.is_dir() { desk } else { home }
            }
        })
        .unwrap_or_else(std::env::temp_dir);
    let out = base_dir.join(final_name);
    std::fs::write(&out, &bytes).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true, "path": out.display().to_string() })))
}

async fn post_hardware_report(
    State(st): State<AppState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let cfg = st.engine.config();
    match tokio::task::spawn_blocking(move || crate::write_user_hardware_report(&cfg)).await {
        Ok(Ok(path)) => Ok(Json(serde_json::json!({
            "ok": true,
            "path": path.display().to_string(),
        }))),
        Ok(Err(e)) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

fn build_all_settings_bundle(st: &AppState) -> serde_json::Value {
    let base_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let config_toml = std::fs::read_to_string(base_dir.join("config.toml")).ok();
    let state_json: Option<serde_json::Value> = std::fs::read_to_string(base_dir.join("state.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let fan_json: Option<serde_json::Value> =
        std::fs::read_to_string(base_dir.join("plugins").join("fan.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
    let battery_json: Option<serde_json::Value> =
        std::fs::read_to_string(base_dir.join("plugins").join("battery.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
    let ha_snap = st.plugins.ha_snapshot(); // already redacted!

    serde_json::json!({
        "schema": "rgb4all-settings-backup-v1",
        "version": env!("CARGO_PKG_VERSION"),
        "exported_at_epoch_sec": plugin_ha::now_epoch_sec(),
        "secrets_redacted": true,
        "config_toml": config_toml,
        "state_json": state_json,
        "plugins": {
            "fan": fan_json,
            "battery": battery_json,
            "ha": ha_snap.config,
        }
    })
}

async fn get_settings_export(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(build_all_settings_bundle(&st))
}

async fn post_settings_export_file(
    State(st): State<AppState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let bundle = build_all_settings_bundle(&st);
    let base_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let out_path = base_dir.join(rgb_core::win_os::stamp_export_filename("rgb4all-settings-backup.json"));
    let raw = serde_json::to_string_pretty(&bundle)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    std::fs::write(&out_path, raw)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "path": out_path.display().to_string(),
    })))
}

fn write_file_atomic(path: &std::path::Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => path.with_file_name(format!("{name}.tmp")),
        None => path.with_extension("tmp"),
    };
    std::fs::write(&tmp, contents)?;
    if let Err(rename_err) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(rename_err);
    }
    Ok(())
}

#[derive(Default)]
struct ValidatedSettingsBundle {
    config_toml: Option<String>,
    state_json: Option<String>,
    fan_json: Option<String>,
    battery_json: Option<String>,
    ha_patch: Option<plugin_ha::HaPluginConfigPatch>,
}

fn validate_settings_import_bundle(
    bundle: &serde_json::Value,
) -> Result<ValidatedSettingsBundle, (StatusCode, String)> {
    if !bundle.is_object() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Settings import payload must be a JSON object".to_string(),
        ));
    }
    let mut out = ValidatedSettingsBundle::default();

    if let Some(cfg_val) = bundle.get("config_toml").filter(|v| !v.is_null()) {
        let cfg_str = cfg_val.as_str().ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "config_toml must be a TOML string".to_string(),
            )
        })?;
        if !cfg_str.trim().is_empty() {
            rgb_core::AppConfig::from_toml_str(cfg_str).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    format!("Invalid config.toml: {e}"),
                )
            })?;
            out.config_toml = Some(cfg_str.to_string());
        }
    }

    if let Some(state_val) = bundle.get("state_json").filter(|v| !v.is_null()) {
        let parsed: rgb_core::PersistedState = serde_json::from_value(state_val.clone())
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid state.json: {e}")))?;
        let s = serde_json::to_string_pretty(&parsed)
            .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
        out.state_json = Some(s);
    }

    if let Some(plugins) = bundle.get("plugins").filter(|v| !v.is_null()) {
        if !plugins.is_object() {
            return Err((
                StatusCode::BAD_REQUEST,
                "plugins section must be a JSON object".to_string(),
            ));
        }
        if let Some(fan_val) = plugins.get("fan").filter(|v| !v.is_null()) {
            let parsed: plugin_fan::FanPluginConfig = serde_json::from_value(fan_val.clone())
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid fan.json: {e}")))?;
            let s = serde_json::to_string_pretty(&parsed)
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            out.fan_json = Some(s);
        }
        if let Some(bat_val) = plugins.get("battery").filter(|v| !v.is_null()) {
            let bat_state = if bat_val.as_object().is_some_and(|o| {
                o.contains_key("config")
                    || o.contains_key("devices")
                    || o.contains_key("last_poll_epoch_sec")
            }) {
                serde_json::from_value::<plugin_battery::BatteryPluginState>(bat_val.clone())
                    .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid battery.json: {e}")))?
            } else {
                let cfg = serde_json::from_value::<plugin_battery::BatteryPluginConfig>(
                    bat_val.clone(),
                )
                .map_err(|e| {
                    (
                        StatusCode::BAD_REQUEST,
                        format!("Invalid battery.json config: {e}"),
                    )
                })?;
                plugin_battery::BatteryPluginState {
                    config: cfg,
                    ..Default::default()
                }
            };
            let s = serde_json::to_string_pretty(&bat_state)
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            out.battery_json = Some(s);
        }
        if let Some(ha_val) = plugins.get("ha").filter(|v| !v.is_null()) {
            let patch = serde_json::from_value::<plugin_ha::HaPluginConfigPatch>(ha_val.clone())
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid ha.json: {e}")))?;
            out.ha_patch = Some(patch);
        }
    }

    Ok(out)
}

async fn post_settings_import(
    State(st): State<AppState>,
    Json(bundle): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let validated = validate_settings_import_bundle(&bundle)?;
    let base_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let plugins_dir = base_dir.join("plugins");
    let _ = std::fs::create_dir_all(&plugins_dir);
    let mut restored = Vec::<&str>::new();

    if let Some(cfg_str) = validated.config_toml {
        write_file_atomic(&base_dir.join("config.toml"), &cfg_str)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        restored.push("config.toml");
    }
    if let Some(state_str) = validated.state_json {
        write_file_atomic(&base_dir.join("state.json"), &state_str)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        restored.push("state.json");
    }
    if let Some(fan_str) = validated.fan_json {
        write_file_atomic(&plugins_dir.join("fan.json"), &fan_str)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        restored.push("plugins/fan.json");
    }
    if let Some(bat_str) = validated.battery_json {
        write_file_atomic(&plugins_dir.join("battery.json"), &bat_str)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        restored.push("plugins/battery.json");
    }
    if let Some(patch) = validated.ha_patch {
        // HaPluginConfigPatch ignores empty ha_token / mqtt_pass, preserving local secrets.
        let _ = st.plugins.update_ha_config(patch).await;
        restored.push("plugins/ha.json");
    }
    st.engine.record_history(
        "system",
        format!("Imported settings backup ({})", restored.join(", ")),
        format!("Ayar yedeği içe aktarıldı ({})", restored.join(", ")),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "restored": restored,
    })))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_external_json_and_synapse_xml() {
        let json = r##"{"profiles":[{"name":"Synapse Neon","color":"#00FFAA","brightness":85}],"macros":[{"name":"Quick"}]}"##;
        let (profs, macros, warns) = parse_external_import(Some("json"), json);
        assert_eq!(profs.len(), 1);
        assert_eq!(profs[0].name, "Synapse Neon");
        assert_eq!(macros, 1);
        assert!(warns.is_empty());

        let xml = r#"<Macro><KeyEvent><Makecode>30</Makecode></KeyEvent><Delay>25</Delay></Macro>"#;
        let (profs2, macros2, warns2) = parse_external_import(None, xml);
        assert!(profs2.is_empty());
        assert_eq!(macros2, 1);
        assert!(!warns2.is_empty());
    }

    #[test]
    fn constant_time_eq_handles_lengths_and_content() {
        assert!(constant_time_eq("secret-token-123", "secret-token-123"));
        assert!(!constant_time_eq("secret-token-123", "secret-token-124"));
        assert!(!constant_time_eq("short", "much-longer-token"));
        assert!(constant_time_eq("", ""));
    }

    #[test]
    fn query_token_restricted_to_ws_and_export() {
        assert!(query_token_allowed_path("/ws"));
        assert!(query_token_allowed_path("/api/profiles/export"));
        assert!(!query_token_allowed_path("/api/update/apply"));
        assert!(!query_token_allowed_path("/api/all/effect"));
        assert!(!query_token_allowed_path("/api/status"));
    }

    #[test]
    fn origin_and_host_guard_blocks_dns_rebinding_and_csrf() {
        // Loopback Host & Origin allowed
        assert!(is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), None));
        assert!(is_allowed_host_and_origin(false, Some("localhost:7878"), Some("http://localhost:7878")));
        assert!(is_allowed_host_and_origin(false, Some("[::1]:7878"), Some("http://[::1]:7878")));
        assert!(is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("tauri://localhost")));
        assert!(is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("http://tauri.localhost")));
        assert!(is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("https://tauri.localhost")));

        // DNS rebinding Host rejected when LAN disabled
        assert!(!is_allowed_host_and_origin(false, Some("evil.example:7878"), None));
        assert!(!is_allowed_host_and_origin(false, Some("localhost.evil.com:7878"), None));
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1@evil.com"), None));

        // Cross-origin CSRF / CSWSH rejected
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("https://evil.example")));
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("null")));
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("http://127.0.0.1.evil.com")));
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("éééé")));

        // LAN mode allows matching Host/Origin, still blocks mismatched Origin
        assert!(is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), Some("http://192.168.1.50:7878")));
        assert!(is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), Some("http://tauri.localhost")));
        assert!(is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), Some("tauri://localhost")));
        assert!(is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), None));
        assert!(!is_allowed_host_and_origin(false, Some("192.168.1.50:7878"), None));
        assert!(!is_allowed_host_and_origin(false, Some("127.0.0.1:7878"), Some("http://tauri.localhost:8080")));
        assert!(!is_allowed_host_and_origin(true, None, Some("https://evil.example")));
        assert!(!is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), Some("https://evil.example")));
        assert!(!is_allowed_host_and_origin(true, Some("192.168.1.50:7878"), Some("http://192.168.1.50:3000")));
    }

    #[test]
    fn settings_import_validation_rejects_bad_payloads_and_writes_atomically() {
        let valid = serde_json::json!({
            "config_toml": "[server]\nlan_enabled = false\nfps = 60\n",
            "state_json": { "master_power": true, "devices": {} },
            "plugins": {
                "fan": { "installed": true, "active_control": false },
                "battery": { "installed": true, "poll_interval_sec": 60 }
            }
        });
        assert!(validate_settings_import_bundle(&valid).is_ok());

        let bad_toml = serde_json::json!({ "config_toml": "broken = [toml" });
        assert_eq!(
            validate_settings_import_bundle(&bad_toml).err().map(|e| e.0),
            Some(StatusCode::BAD_REQUEST)
        );

        let bad_state = serde_json::json!({ "state_json": { "master_power": "not_bool" } });
        assert_eq!(
            validate_settings_import_bundle(&bad_state).err().map(|e| e.0),
            Some(StatusCode::BAD_REQUEST)
        );

        let bad_fan = serde_json::json!({ "plugins": { "fan": { "poll_interval_ms": "fast" } } });
        assert_eq!(
            validate_settings_import_bundle(&bad_fan).err().map(|e| e.0),
            Some(StatusCode::BAD_REQUEST)
        );

        let bad_bat = serde_json::json!({ "plugins": { "battery": { "poll_interval_sec": "never" } } });
        assert_eq!(
            validate_settings_import_bundle(&bad_bat).err().map(|e| e.0),
            Some(StatusCode::BAD_REQUEST)
        );

        let dir = std::env::temp_dir().join(format!("rgb4all-atomic-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let target = dir.join("config.toml");
        write_file_atomic(&target, "fps = 60\n").unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "fps = 60\n");
        assert!(!dir.join("config.toml.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
