use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WindowBounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}

fn window_bounds_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|base| std::path::PathBuf::from(base).join("rgb4all").join("window_bounds.json"))
}

fn load_window_bounds() -> Option<WindowBounds> {
    let p = window_bounds_path()?;
    let raw = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_window_bounds(b: &WindowBounds) {
    if let Some(p) = window_bounds_path() {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(b) {
            let _ = std::fs::write(p, raw);
        }
    }
}

pub type AutostartHook = Arc<dyn Fn(bool) -> Result<bool, String> + Send + Sync>;
pub type UiModeHook = Arc<dyn Fn(&str) + Send + Sync>;
pub type ConnectionHook = Arc<dyn Fn(&str, Option<&str>) -> Result<(), String> + Send + Sync>;
pub type PickFileHook =
    Arc<dyn Fn(&str, &[String]) -> Result<Option<PickedFileDto>, String> + Send + Sync>;
pub type ProbeSetupHook = Arc<dyn Fn() -> SetupStatusDto + Send + Sync>;
pub type SimpleActionHook = Arc<dyn Fn() -> Result<String, String> + Send + Sync>;
pub type AdminToggleHook = Arc<dyn Fn(bool) -> Result<bool, String> + Send + Sync>;
pub type RelaunchAdminHook = Arc<dyn Fn(Option<&str>) -> Result<(), String> + Send + Sync>;
pub type RunInstallHook = Arc<dyn Fn(InstallPlanDto) -> Result<InstallReportDto, String> + Send + Sync>;
pub type RunUninstallHook = Arc<dyn Fn(UninstallPlanDto) -> Result<String, String> + Send + Sync>;
pub type GetGroupsHook = Arc<dyn Fn() -> Vec<serde_json::Value> + Send + Sync>;
pub type SaveGroupsHook = Arc<dyn Fn(Vec<serde_json::Value>) -> Result<Vec<serde_json::Value>, String> + Send + Sync>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PickedFileDto {
    pub path: String,
    pub content: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SetupStatusDto {
    pub target_dir: String,
    pub installed: bool,
    pub startup_task_enabled: bool,
    pub uninstall_registered: bool,
    pub is_elevated: bool,
    pub run_as_admin_compat: bool,
    pub pawnio_found: bool,
    pub nvapi_found: bool,
    pub lhm_found: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallPlanDto {
    pub target_dir: String,
    pub enable_startup: bool,
    pub create_start_menu: bool,
    pub create_desktop_shortcut: bool,
    pub stop_conflicts: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UninstallPlanDto {
    pub target_dir: String,
    pub keep_config: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallReportDto {
    pub ok: bool,
    pub summary: String,
    pub logs: Vec<String>,
}

#[derive(Clone)]
pub struct TauriLaunchConfig {
    pub version: String,
    pub launch_mode: String,
    pub daemon_url: String,
    pub api_token: Option<String>,
    pub autostart: bool,
    pub tray_icon_style: String,
    pub on_set_autostart: Option<AutostartHook>,
    pub on_set_ui_mode: Option<UiModeHook>,
    pub on_update_connection: Option<ConnectionHook>,
    pub on_pick_file: Option<PickFileHook>,
    pub on_probe_setup: Option<ProbeSetupHook>,
    pub on_stop_conflicts: Option<SimpleActionHook>,
    pub on_set_run_as_admin: Option<AdminToggleHook>,
    pub on_relaunch_as_admin: Option<RelaunchAdminHook>,
    pub on_run_install: Option<RunInstallHook>,
    pub on_run_uninstall: Option<RunUninstallHook>,
    pub on_start_daemon: Option<SimpleActionHook>,
    pub on_get_device_groups: Option<GetGroupsHook>,
    pub on_save_device_groups: Option<SaveGroupsHook>,
}

#[derive(Clone, Serialize)]
pub struct BootstrapInfo {
    pub version: String,
    pub launch_mode: String,
    pub daemon_url: String,
    pub autostart: bool,
    pub tray_icon_style: String,
}

struct TauriState {
    client: reqwest::Client,
    daemon_url: Mutex<String>,
    api_token: Mutex<Option<String>>,
    bootstrap: Mutex<BootstrapInfo>,
    on_set_autostart: Option<AutostartHook>,
    on_set_ui_mode: Option<UiModeHook>,
    on_update_connection: Option<ConnectionHook>,
    on_pick_file: Option<PickFileHook>,
    on_probe_setup: Option<ProbeSetupHook>,
    on_stop_conflicts: Option<SimpleActionHook>,
    on_set_run_as_admin: Option<AdminToggleHook>,
    on_relaunch_as_admin: Option<RelaunchAdminHook>,
    on_run_install: Option<RunInstallHook>,
    on_run_uninstall: Option<RunUninstallHook>,
    on_start_daemon: Option<SimpleActionHook>,
    on_get_device_groups: Option<GetGroupsHook>,
    on_save_device_groups: Option<SaveGroupsHook>,
}

fn current_conn(state: &State<'_, TauriState>) -> (String, Option<String>) {
    let url = state
        .daemon_url
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "http://127.0.0.1:7878".to_string());
    let tok = state.api_token.lock().map(|g| g.clone()).unwrap_or(None);
    (url, tok)
}

#[tauri::command]
async fn daemon_request(
    state: State<'_, TauriState>,
    method: String,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let (daemon_url, api_token) = current_conn(&state);
    let base = daemon_url.trim_end_matches('/');
    let url = format!("{base}{path}");
    let req_method = match method.to_uppercase().as_str() {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        "DELETE" => reqwest::Method::DELETE,
        other => return Err(format!("Unsupported HTTP method: {other}")),
    };

    let mut req = state.client.request(req_method, &url);
    if path.starts_with("/api/hardware/report")
        || path.starts_with("/api/update/apply")
        || path.starts_with("/api/plugins/fan/test")
    {
        req = req.timeout(std::time::Duration::from_secs(90));
    }
    if let Some(ref tok) = api_token {
        if !tok.is_empty() {
            req = req.bearer_auth(tok);
        }
    }
    if let Some(b) = body {
        req = req.json(&b);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Daemon request failed: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("HTTP {status}: {text}"));
    }
    if text.trim().is_empty() {
        return Ok(serde_json::json!({ "ok": true }));
    }
    serde_json::from_str(&text).map_err(|e| format!("Invalid JSON response: {e}"))
}

#[tauri::command]
fn get_ui_bootstrap(state: State<'_, TauriState>) -> BootstrapInfo {
    state
        .bootstrap
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| BootstrapInfo {
            version: env!("CARGO_PKG_VERSION").into(),
            launch_mode: "normal".into(),
            daemon_url: "http://127.0.0.1:7878".into(),
            autostart: false,
            tray_icon_style: "mono_white".into(),
        })
}

#[tauri::command]
fn set_daemon_connection(
    state: State<'_, TauriState>,
    daemon_url: String,
    api_token: Option<String>,
) -> Result<BootstrapInfo, String> {
    let trimmed = daemon_url.trim().trim_end_matches('/').to_string();
    let normalized = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed
    } else if trimmed.is_empty() {
        "http://127.0.0.1:7878".to_string()
    } else {
        format!("http://{trimmed}")
    };
    let clean_token = api_token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());

    if let Some(ref hook) = state.on_update_connection {
        hook(&normalized, clean_token.as_deref())?;
    }
    if let Ok(mut g) = state.daemon_url.lock() {
        *g = normalized.clone();
    }
    if let Ok(mut g) = state.api_token.lock() {
        *g = clean_token;
    }
    if let Ok(mut g) = state.bootstrap.lock() {
        g.daemon_url = normalized;
        return Ok(g.clone());
    }
    Ok(get_ui_bootstrap(state))
}

#[tauri::command]
fn pick_file(
    state: State<'_, TauriState>,
    title: String,
    extensions: Vec<String>,
) -> Result<Option<PickedFileDto>, String> {
    if let Some(ref hook) = state.on_pick_file {
        return hook(&title, &extensions);
    }
    Ok(None)
}

#[tauri::command]
fn probe_setup_status(state: State<'_, TauriState>) -> Result<SetupStatusDto, String> {
    if let Some(ref hook) = state.on_probe_setup {
        return Ok(hook());
    }
    Ok(SetupStatusDto::default())
}

#[tauri::command]
fn stop_vendor_conflicts(state: State<'_, TauriState>) -> Result<String, String> {
    if let Some(ref hook) = state.on_stop_conflicts {
        return hook();
    }
    Ok("No conflict handler registered.".into())
}

#[tauri::command]
fn set_run_as_admin(state: State<'_, TauriState>, enabled: bool) -> Result<bool, String> {
    if let Some(ref hook) = state.on_set_run_as_admin {
        return hook(enabled);
    }
    Ok(enabled)
}

#[tauri::command]
fn relaunch_as_admin(
    state: State<'_, TauriState>,
    launch_arg: Option<String>,
) -> Result<(), String> {
    if let Some(ref hook) = state.on_relaunch_as_admin {
        return hook(launch_arg.as_deref());
    }
    Err("Elevation handler unavailable.".into())
}

#[tauri::command]
async fn run_install(
    state: State<'_, TauriState>,
    plan: InstallPlanDto,
) -> Result<InstallReportDto, String> {
    let Some(hook) = state.on_run_install.clone() else {
        return Err("Installer handler unavailable.".into());
    };
    tauri::async_runtime::spawn_blocking(move || hook(plan))
        .await
        .map_err(|e| format!("Install task failed: {e}"))?
}

#[tauri::command]
async fn run_uninstall(
    state: State<'_, TauriState>,
    plan: UninstallPlanDto,
) -> Result<String, String> {
    let Some(hook) = state.on_run_uninstall.clone() else {
        return Err("Uninstaller handler unavailable.".into());
    };
    tauri::async_runtime::spawn_blocking(move || hook(plan))
        .await
        .map_err(|e| format!("Uninstall task failed: {e}"))?
}

#[tauri::command]
fn start_local_daemon(state: State<'_, TauriState>) -> Result<String, String> {
    if let Some(ref hook) = state.on_start_daemon {
        return hook();
    }
    Err("Daemon launcher unavailable.".into())
}

#[tauri::command]
fn get_device_groups(state: State<'_, TauriState>) -> Vec<serde_json::Value> {
    if let Some(ref hook) = state.on_get_device_groups {
        return hook();
    }
    Vec::new()
}

#[tauri::command]
fn save_device_groups(
    state: State<'_, TauriState>,
    groups: Vec<serde_json::Value>,
) -> Result<Vec<serde_json::Value>, String> {
    if let Some(ref hook) = state.on_save_device_groups {
        return hook(groups);
    }
    Ok(groups)
}

#[tauri::command]
fn set_autostart(state: State<'_, TauriState>, enabled: bool) -> Result<bool, String> {
    let final_val = if let Some(ref hook) = state.on_set_autostart {
        hook(enabled)?
    } else {
        enabled
    };
    if let Ok(mut g) = state.bootstrap.lock() {
        g.autostart = final_val;
    }
    Ok(final_val)
}

#[tauri::command]
async fn set_tray_icon_style(
    state: State<'_, TauriState>,
    style: String,
) -> Result<String, String> {
    let normalized = match style.to_lowercase().as_str() {
        "mono_cyan" | "cyan" => "mono_cyan",
        "color_mascot" | "color" => "color_mascot",
        _ => "mono_white",
    }
    .to_string();

    let (daemon_url, api_token) = current_conn(&state);
    let url = format!("{}/api/automation", daemon_url.trim_end_matches('/'));
    let mut req = state
        .client
        .post(&url)
        .json(&serde_json::json!({ "tray_icon_style": normalized }));
    if let Some(ref tok) = api_token {
        if !tok.is_empty() {
            req = req.bearer_auth(tok);
        }
    }
    let _ = req.send().await;

    if let Ok(mut g) = state.bootstrap.lock() {
        g.tray_icon_style = normalized.clone();
    }
    Ok(normalized)
}

#[tauri::command]
async fn set_ui_mode(state: State<'_, TauriState>, mode: String) -> Result<String, String> {
    let norm = match mode.to_lowercase().as_str() {
        "modern" => "modern",
        "web" => "web",
        _ => "windows",
    };
    if let Some(ref hook) = state.on_set_ui_mode {
        hook(norm);
    }
    let (daemon_url, api_token) = current_conn(&state);
    let url = format!("{}/api/automation", daemon_url.trim_end_matches('/'));
    let mut req = state
        .client
        .post(&url)
        .json(&serde_json::json!({ "preferred_ui": norm }));
    if let Some(ref tok) = api_token {
        if !tok.is_empty() {
            req = req.bearer_auth(tok);
        }
    }
    let _ = req.send().await;
    Ok(norm.to_string())
}

fn stamp_export_filename_local(filename: &str) -> String {
    let safe_name = std::path::Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("rgb4all-export.json");
    let raw_pc = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "PC".to_string());
    let cleaned: String = raw_pc
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let pc = {
        let t = cleaned.trim_matches('-');
        if t.is_empty() { "PC".to_string() } else { t.chars().take(24).collect() }
    };
    let ts = {
        #[cfg(windows)]
        {
            #[repr(C)]
            struct SystemTimeWin {
                w_year: u16,
                w_month: u16,
                w_day_of_week: u16,
                w_day: u16,
                w_hour: u16,
                w_minute: u16,
                w_second: u16,
                w_milliseconds: u16,
            }
            #[link(name = "kernel32")]
            extern "system" {
                fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
            }
            let mut st = SystemTimeWin {
                w_year: 2026,
                w_month: 1,
                w_day_of_week: 0,
                w_day: 1,
                w_hour: 0,
                w_minute: 0,
                w_second: 0,
                w_milliseconds: 0,
            };
            unsafe {
                GetLocalTime(&mut st);
            }
            format!(
                "{:04}-{:02}-{:02}_{:02}-{:02}",
                st.w_year, st.w_month, st.w_day, st.w_hour, st.w_minute
            )
        }
        #[cfg(not(windows))]
        {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("{secs}")
        }
    };
    match safe_name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
            format!("{stem}_{pc}_{ts}.{ext}")
        }
        _ => format!("{safe_name}_{pc}_{ts}"),
    }
}

#[tauri::command]
fn save_download_file(filename: String, content: String) -> Result<String, String> {
    let stamped_name = stamp_export_filename_local(&filename);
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
    let out = base_dir.join(&stamped_name);
    std::fs::write(&out, content).map_err(|e| format!("Write failed ({}): {e}", out.display()))?;
    Ok(out.display().to_string())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Only http/https URLs are allowed".into());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn window_minimize(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_toggle_maximize(window: tauri::Window) -> Result<bool, String> {
    let is_max = window.is_maximized().map_err(|e| e.to_string())?;
    if is_max {
        window.unmaximize().map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        window.maximize().map_err(|e| e.to_string())?;
        Ok(true)
    }
}

#[tauri::command]
fn window_close(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_start_dragging(window: tauri::Window) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
async fn restart_ui(state: State<'_, TauriState>, mode: String) -> Result<(), String> {
    let norm = match mode.to_lowercase().as_str() {
        "modern" => "modern",
        "web" => "web",
        _ => "windows",
    };
    if let Some(ref hook) = state.on_set_ui_mode {
        hook(norm);
    }
    let (daemon_url, api_token) = current_conn(&state);
    let url = format!("{}/api/automation", daemon_url.trim_end_matches('/'));
    let mut req = state
        .client
        .post(&url)
        .json(&serde_json::json!({ "preferred_ui": norm }));
    if let Some(ref tok) = api_token {
        if !tok.is_empty() {
            req = req.bearer_auth(tok);
        }
    }
    let _ = req.send().await;

    if norm == "web" {
        let _ = open_external_url(daemon_url);
        std::process::exit(0);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = std::process::Command::new(exe);
    if norm == "modern" {
        cmd.arg("--modern-ui");
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    std::process::exit(0);
}

pub fn run_tauri_ui(cfg: TauriLaunchConfig) -> Result<(), String> {
    // Prevent Chromium/WebView2 from hijacking keyboard media keys (Play/Pause/Next/Prev)
    let cur_args = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
    if !cur_args.contains("HardwareMediaKeyHandling") {
        let next = if cur_args.trim().is_empty() {
            "--disable-features=HardwareMediaKeyHandling".to_string()
        } else {
            format!("{cur_args} --disable-features=HardwareMediaKeyHandling")
        };
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", next);
    }
    #[cfg(windows)]
    {
        if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
            if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
                let wv_dir = std::path::PathBuf::from(local_app_data)
                    .join("rgb4all")
                    .join("WebView2");
                let _ = std::fs::create_dir_all(&wv_dir);
                std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", wv_dir);
            }
        }
    }

    let state = TauriState {
        client: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| e.to_string())?,
        daemon_url: Mutex::new(cfg.daemon_url.clone()),
        api_token: Mutex::new(cfg.api_token.clone()),
        bootstrap: Mutex::new(BootstrapInfo {
            version: cfg.version,
            launch_mode: cfg.launch_mode,
            daemon_url: cfg.daemon_url,
            autostart: cfg.autostart,
            tray_icon_style: cfg.tray_icon_style,
        }),
        on_set_autostart: cfg.on_set_autostart,
        on_set_ui_mode: cfg.on_set_ui_mode,
        on_update_connection: cfg.on_update_connection,
        on_pick_file: cfg.on_pick_file,
        on_probe_setup: cfg.on_probe_setup,
        on_stop_conflicts: cfg.on_stop_conflicts,
        on_set_run_as_admin: cfg.on_set_run_as_admin,
        on_relaunch_as_admin: cfg.on_relaunch_as_admin,
        on_run_install: cfg.on_run_install,
        on_run_uninstall: cfg.on_run_uninstall,
        on_start_daemon: cfg.on_start_daemon,
        on_get_device_groups: cfg.on_get_device_groups,
        on_save_device_groups: cfg.on_save_device_groups,
    };

    tauri::Builder::default()
        .manage(state)
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                if let Some(b) = load_window_bounds() {
                    if b.width >= 640 && b.height >= 480 {
                        let _ = win.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                            width: b.width,
                            height: b.height,
                        }));
                    }
                    let _ = win.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                        x: b.x,
                        y: b.y,
                    }));
                    if b.maximized {
                        let _ = win.maximize();
                    }
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(
                event,
                tauri::WindowEvent::Moved(_)
                    | tauri::WindowEvent::Resized(_)
                    | tauri::WindowEvent::CloseRequested { .. }
            ) {
                let maximized = window.is_maximized().unwrap_or(false);
                if !maximized {
                    if let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) {
                        if size.width >= 640 && size.height >= 480 && pos.x > -10000 && pos.y > -10000 {
                            save_window_bounds(&WindowBounds {
                                x: pos.x,
                                y: pos.y,
                                width: size.width,
                                height: size.height,
                                maximized: false,
                            });
                        }
                    }
                } else if let Some(mut prev) = load_window_bounds() {
                    prev.maximized = true;
                    save_window_bounds(&prev);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            daemon_request,
            get_ui_bootstrap,
            set_daemon_connection,
            pick_file,
            probe_setup_status,
            stop_vendor_conflicts,
            set_run_as_admin,
            relaunch_as_admin,
            run_install,
            run_uninstall,
            start_local_daemon,
            get_device_groups,
            save_device_groups,
            set_autostart,
            set_tray_icon_style,
            set_ui_mode,
            save_download_file,
            open_external_url,
            window_minimize,
            window_toggle_maximize,
            window_close,
            window_start_dragging,
            restart_ui,
        ])
        .run(tauri::generate_context!())
        .map_err(|e| format!("Tauri UI error: {e}"))
}
