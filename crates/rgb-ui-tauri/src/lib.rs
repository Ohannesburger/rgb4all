use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::State;

pub type AutostartHook = Arc<dyn Fn(bool) -> Result<bool, String> + Send + Sync>;

#[derive(Clone)]
pub struct TauriLaunchConfig {
    pub version: String,
    pub launch_mode: String,
    pub daemon_url: String,
    pub api_token: Option<String>,
    pub autostart: bool,
    pub tray_icon_style: String,
    pub on_set_autostart: Option<AutostartHook>,
    pub on_set_ui_mode: Option<Arc<dyn Fn(&str) + Send + Sync>>,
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
    daemon_url: String,
    api_token: Option<String>,
    bootstrap: Mutex<BootstrapInfo>,
    on_set_autostart: Option<AutostartHook>,
    on_set_ui_mode: Option<Arc<dyn Fn(&str) + Send + Sync>>,
}

#[tauri::command]
async fn daemon_request(
    state: State<'_, TauriState>,
    method: String,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let base = state.daemon_url.trim_end_matches('/');
    let url = format!("{base}{path}");
    let req_method = match method.to_uppercase().as_str() {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        "DELETE" => reqwest::Method::DELETE,
        other => return Err(format!("Unsupported HTTP method: {other}")),
    };

    let mut req = state.client.request(req_method, &url);
    if let Some(ref tok) = state.api_token {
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
            version: "0.8.4-beta.2".into(),
            launch_mode: "normal".into(),
            daemon_url: "http://127.0.0.1:7878".into(),
            autostart: false,
            tray_icon_style: "mono_white".into(),
        })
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

    let url = format!("{}/api/automation", state.daemon_url.trim_end_matches('/'));
    let mut req = state
        .client
        .post(&url)
        .json(&serde_json::json!({ "tray_icon_style": normalized }));
    if let Some(ref tok) = state.api_token {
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
    let url = format!("{}/api/automation", state.daemon_url.trim_end_matches('/'));
    let mut req = state
        .client
        .post(&url)
        .json(&serde_json::json!({ "preferred_ui": norm }));
    if let Some(ref tok) = state.api_token {
        if !tok.is_empty() {
            req = req.bearer_auth(tok);
        }
    }
    let _ = req.send().await;
    Ok(norm.to_string())
}

#[tauri::command]
fn save_download_file(filename: String, content: String) -> Result<String, String> {
    let safe_name = std::path::Path::new(&filename)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("rgb4all-export.json");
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
    let out = base_dir.join(safe_name);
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

pub fn run_tauri_ui(cfg: TauriLaunchConfig) -> Result<(), String> {
    let state = TauriState {
        client: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())?,
        daemon_url: cfg.daemon_url.clone(),
        api_token: cfg.api_token.clone(),
        bootstrap: Mutex::new(BootstrapInfo {
            version: cfg.version,
            launch_mode: cfg.launch_mode,
            daemon_url: cfg.daemon_url,
            autostart: cfg.autostart,
            tray_icon_style: cfg.tray_icon_style,
        }),
        on_set_autostart: cfg.on_set_autostart,
        on_set_ui_mode: cfg.on_set_ui_mode,
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            daemon_request,
            get_ui_bootstrap,
            set_autostart,
            set_tray_icon_style,
            set_ui_mode,
            save_download_file,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .map_err(|e| format!("Tauri UI error: {e}"))
}
