#![cfg_attr(windows, windows_subsystem = "windows")]

mod actions;
mod automation;
mod openrgb_sdk;
mod plugins;
mod qmk_via;
mod server;
mod setup;
mod tray;
mod updater;

use anyhow::Result;
use rgb_core::{AppConfig, BoxedDevice, RgbEngine};
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[cfg(windows)]
fn attach_parent_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

const APP_NAME: &str = "rgb4all";
const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;

#[cfg(windows)]
fn acquire_single_daemon_instance() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    static DAEMON_MUTEX: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

    let name: Vec<u16> = OsStr::new("Local\\rgb4all_single_instance_mutex")
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        if !handle.is_null() {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return false;
            }
            DAEMON_MUTEX.store(handle, Ordering::SeqCst);
        }
    }
    true
}

#[cfg(not(windows))]
fn acquire_single_daemon_instance() -> bool {
    true
}

fn init_logging(is_serve: bool) {
    if is_serve {
        let log_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rgb4all.log")))
            .unwrap_or_else(|| PathBuf::from("rgb4all.log"));
        if let Ok(meta) = std::fs::metadata(&log_path) {
            if meta.len() > MAX_LOG_BYTES {
                let backup = log_path.with_extension("log.old");
                let _ = std::fs::remove_file(&backup);
                let _ = std::fs::rename(&log_path, &backup);
            }
        }
        if let Ok(file) = OpenOptions::new().create(true).write(true).truncate(true).open(&log_path) {
            let _ = tracing_subscriber::fmt()
                .with_env_filter(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| "info".into()),
                )
                .with_ansi(false)
                .with_writer(Mutex::new(file))
                .try_init();
            return;
        }
    }

    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .try_init();
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if rgb_core::win_os::run_cleanup_if_requested(&args) {
        return Ok(());
    }

    // Unified single-exe dispatch:
    //   rgb4all.exe                                -> launches native Desktop UI (auto-starts daemon)
    //   rgb4all.exe --ui / --settings / --setup / --setup-done <ver> -> launches native Desktop UI
    //   rgb4all.exe --uninstall / --uninstall-silent -> launches dedicated Uninstaller UI
    //   rgb4all.exe serve [--no-tray]              -> runs background daemon + system tray
    let mut show_updated_ver: Option<String> = None;
    let mut positional: Vec<&str> = Vec::new();
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--wait-pid" => {
                i += 1;
            }
            "--show-updated" => {
                if let Some(v) = args.get(i + 1) {
                    show_updated_ver = Some(v.clone());
                    i += 1;
                }
            }
            s => positional.push(s),
        }
        i += 1;
    }

    let wants_ui = positional.is_empty()
        || args.iter().any(|a| {
            matches!(
                a.as_str(),
                "--ui"
                    | "--modern-ui"
                    | "--classic-ui"
                    | "--settings"
                    | "--setup"
                    | "--setup-done"
                    | "--updated"
                    | "--launch-daemon"
                    | "--uninstall"
                    | "--uninstall-silent"
            )
        });
    if wants_ui && !positional.iter().any(|p| *p == "serve" || *p == "scan" || *p == "diag" || *p == "setup" || *p == "update" || *p == "g915-diag" || *p == "version") {
        let _ = rgb_ui::run_from_args(&args);
        return Ok(());
    }

    let cmd = positional.first().copied().unwrap_or("serve");
    let has_probe = args.iter().any(|a| a == "--probe");
    let no_tray = args.iter().any(|a| a == "--no-tray");

    if matches!(cmd, "--version" | "-V" | "version" | "--help" | "-h" | "help") {
        attach_parent_console();
        println!("{APP_NAME} {APP_VERSION} ({})", env!("CARGO_PKG_VERSION"));
        println!("Usage: rgb4all [serve [--no-tray] | scan [--probe] | diag [--export] | setup [--wizard|--install|--uninstall|--startup-on|--startup-off|--fix-conflicts] | update [--check|--apply] | g915-diag | version]");
        return Ok(());
    }
    if matches!(cmd, "scan" | "diag" | "g915-diag" | "setup" | "update") {
        attach_parent_console();
    }
    if cmd == "setup" {
        return setup::run_setup_cli(&args[2..]);
    }
    if cmd == "update" {
        return updater::run_update_cli(&args[2..]);
    }
    if cmd == "g915-diag" {
        let hid = rgb_hid::enumerate_hid_devices();
        for line in driver_logitech::diagnose_g915(&hid, rgb_core::RgbColor::new(0xEE, 0xFF, 0x00)) {
            println!("{line}");
        }
        return Ok(());
    }
    init_logging(cmd == "serve");

    let cfg_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("config.toml")))
        .filter(|p| p.exists())
        .unwrap_or_else(|| PathBuf::from("config.toml"));
    let cfg = AppConfig::load_or_default(&cfg_path);

    let has_export = args.iter().any(|a| a == "--export");
    match cmd {
        "scan" => cmd_scan(has_probe, &cfg),
        "diag" => cmd_diag(has_export, &cfg),
        "serve" => cmd_serve(cfg, cfg_path, no_tray, show_updated_ver),
        other => {
            attach_parent_console();
            eprintln!(
                "{APP_NAME} {APP_VERSION}\nUnknown command: {}. Use 'scan [--probe]', 'serve [--no-tray]', or 'version'.",
                other
            );
            std::process::exit(1);
        }
    }
}

fn discover_all(cfg: &AppConfig) -> Vec<BoxedDevice> {
    let hid_devices = rgb_hid::enumerate_hid_devices();
    let mut all: Vec<BoxedDevice> = Vec::new();

    if cfg.drivers.logitech.enabled {
        all.extend(driver_logitech::discover(&hid_devices));
    }
    if cfg.drivers.nzxt.enabled {
        all.extend(driver_nzxt::discover(&hid_devices));
    }
    if cfg.drivers.colorful.enabled {
        all.extend(driver_colorful::discover(&hid_devices, &cfg.drivers.colorful));
    }
    if cfg.drivers.corsair.enabled {
        all.extend(driver_corsair::discover(&cfg.drivers.corsair));
    }
    if cfg.drivers.amd.enabled {
        all.extend(driver_amd::discover(&cfg.drivers.amd));
    }
    if cfg.drivers.msi.enabled {
        all.extend(driver_msi::discover(&hid_devices));
    }
    if cfg.drivers.razer.enabled {
        all.extend(driver_razer::discover(&hid_devices));
    }
    if cfg.drivers.steelseries.enabled {
        all.extend(driver_steelseries::discover(&hid_devices));
    }
    all.extend(qmk_via::discover(&hid_devices));
    all
}

fn cmd_scan(probe: bool, cfg: &AppConfig) -> Result<()> {
    let devs = rgb_hid::enumerate_hid_devices();
    println!("=== HID DEVICES ({}) ===", devs.len());
    for d in &devs {
        if matches!(d.vid, 0x046D | 0x1E71 | 0x2F4C | 0x1B1C | 0x1462 | 0x1532 | 0x1038) {
            println!(
                "VID={:04X} PID={:04X} UsagePage=0x{:04X} Usage=0x{:04X} In={} Out={} Feat={} Prod={:?} Mfg={:?}",
                d.vid,
                d.pid,
                d.usage_page,
                d.usage,
                d.input_report_len,
                d.output_report_len,
                d.feature_report_len,
                d.product_string,
                d.manufacturer_string,
            );
        }
    }

    if probe {
        println!("\n=== DISCOVERED RGB CONTROLLERS ===");
        let rgb_devs = discover_all(cfg);
        for d in &rgb_devs {
            let info = d.info();
            println!(
                "- [{}] {} ({:?}) | connected={} | note={}",
                info.id,
                info.name,
                info.brand,
                info.connected,
                info.note.as_deref().unwrap_or("-")
            );
        }
    }
    Ok(())
}

pub(crate) fn build_diag_report(cfg: &AppConfig) -> serde_json::Value {
    let devs = rgb_hid::enumerate_hid_devices();
    let hid_summary: Vec<serde_json::Value> = devs
        .iter()
        .filter(|d| matches!(d.vid, 0x046D | 0x1E71 | 0x2F4C | 0x1B1C | 0x1462 | 0x1532 | 0x1038 | 0x0B05 | 0x048D))
        .map(|d| {
            serde_json::json!({
                "vid": format!("0x{:04X}", d.vid),
                "pid": format!("0x{:04X}", d.pid),
                "usage_page": format!("0x{:04X}", d.usage_page),
                "usage": format!("0x{:04X}", d.usage),
                "in_len": d.input_report_len,
                "out_len": d.output_report_len,
                "feat_len": d.feature_report_len,
                "product": d.product_string,
            })
        })
        .collect();

    let rgb_devs = discover_all(cfg);
    let discovered: Vec<serde_json::Value> = rgb_devs
        .iter()
        .map(|d| {
            let info = d.info();
            serde_json::json!({
                "id": info.id,
                "name": info.name,
                "brand": format!("{:?}", info.brand),
                "kind": format!("{:?}", info.kind),
                "zones": info.zones.len(),
                "connected": info.connected,
                "note": info.note,
            })
        })
        .collect();

    let pawnio = setup::check_pawnio_status();
    let nvapi_available = setup::check_nvapi_available();
    let conflicts = automation::detect_vendor_conflicts();
    let sys_ext = rgb_core::win_os::collect_extended_system_report();

    // Strictly anonymized Steam Survey-style hardware report (v3): no IP, MAC/hash, hostname, username, serial/hash, or paths.
    serde_json::json!({
        "schema_version": "3",
        "app": APP_NAME,
        "version": APP_VERSION,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "os_details": sys_ext.get("os_details").cloned().unwrap_or(serde_json::Value::Null),
        "computer_security": sys_ext.get("computer_security").cloned().unwrap_or(serde_json::Value::Null),
        "cpu_features": sys_ext.get("cpu_features").cloned().unwrap_or(serde_json::Value::Null),
        "display_and_gpu": sys_ext.get("display_and_gpu").cloned().unwrap_or(serde_json::Value::Null),
        "audio_devices": sys_ext.get("audio_devices").cloned().unwrap_or(serde_json::Value::Null),
        "storage_summary": sys_ext.get("storage_summary").cloned().unwrap_or(serde_json::Value::Null),
        "ui_locale": sys_ext.get("ui_locale").cloned().unwrap_or(serde_json::Value::Null),
        "hardware_inventory": sys_ext.get("hardware_inventory").cloned().unwrap_or(serde_json::Value::Null),
        "installed_drivers": sys_ext.get("installed_drivers").cloned().unwrap_or(serde_json::Value::Null),
        "installed_applications": sys_ext.get("installed_applications").cloned().unwrap_or(serde_json::Value::Null),
        "pawnio": pawnio,
        "nvapi_available": nvapi_available,
        "vendor_conflicts": conflicts,
        "driver_config_summary": {
            "hardware_offload": cfg.hardware_offload,
            "logitech_enabled": cfg.drivers.logitech.enabled,
            "nzxt_enabled": cfg.drivers.nzxt.enabled,
            "colorful_enabled": cfg.drivers.colorful.enabled,
            "corsair_enabled": cfg.drivers.corsair.enabled,
            "corsair_safe_mode": cfg.drivers.corsair.safe_mode,
            "amd_enabled": cfg.drivers.amd.enabled,
            "amd_safe_mode": cfg.drivers.amd.safe_mode,
            "msi_enabled": cfg.drivers.msi.enabled,
            "razer_enabled": cfg.drivers.razer.enabled,
            "steelseries_enabled": cfg.drivers.steelseries.enabled,
        },
        "hid_interfaces": hid_summary,
        "discovered_controllers": discovered,
    })
}

pub(crate) fn write_user_hardware_report(cfg: &AppConfig) -> Result<PathBuf> {
    let report = build_diag_report(cfg);
    let pretty = serde_json::to_string_pretty(&report)?;
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let report_name = rgb_core::win_os::stamp_export_filename("User Hardware Report.json");
    let primary = exe_dir.join(&report_name);
    if std::fs::write(&primary, &pretty).is_ok() {
        return Ok(primary);
    }
    let fallback_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rgb4all");
    let _ = std::fs::create_dir_all(&fallback_dir);
    let fallback = fallback_dir.join(&report_name);
    std::fs::write(&fallback, &pretty)?;
    Ok(fallback)
}

fn cmd_diag(export: bool, cfg: &AppConfig) -> Result<()> {
    let report = build_diag_report(cfg);
    let pretty = serde_json::to_string_pretty(&report)?;
    if export {
        let out_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rgb4all-diag.json")))
            .unwrap_or_else(|| PathBuf::from("rgb4all-diag.json"));
        std::fs::write(&out_path, &pretty)?;
        println!("Anonymized hardware diagnostic report (v2) written to: rgb4all-diag.json");
    } else {
        println!("{pretty}");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    #[test]
    fn diag_report_is_v3_and_zero_pii() {
        let cfg = AppConfig::default();
        let report = build_diag_report(&cfg);
        assert_eq!(report["schema_version"], "3");
        assert!(report["pawnio"].is_object());
        assert!(report["cpu_features"].is_object());
        assert!(report["driver_config_summary"]["hardware_offload"].as_bool().unwrap());
        let raw = serde_json::to_string(&report).unwrap();
        assert!(!raw.contains("C:\\Users"));
        assert!(!raw.contains("/home/"));
        assert!(!raw.contains("mac_hash"));
        assert!(!raw.contains("disk_serial"));
    }
}

fn cmd_serve(
    cfg: AppConfig,
    cfg_path: PathBuf,
    no_tray: bool,
    show_updated_ver: Option<String>,
) -> Result<()> {
    let bind_addr = cfg.server.effective_bind();
    if cfg.server.lan_refused_without_token() {
        tracing::warn!(
            "lan_enabled=true ignored because api_token is empty; falling back to loopback {}",
            bind_addr
        );
    }
    let lan_enabled = cfg.server.lan_enabled && cfg.server.active_token().is_some();
    let api_token = cfg.server.active_token();
    if !acquire_single_daemon_instance() {
        return Ok(());
    }
    let devices = discover_all(&cfg);
    tracing::info!("Discovered {} RGB device(s)", devices.len());
    for d in &devices {
        let info = d.info();
        tracing::info!("  * {} ({}) - {}", info.name, info.id, info.note.as_deref().unwrap_or(""));
    }

    let state_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("state.json")))
        .unwrap_or_else(|| PathBuf::from("state.json"));
    let cfg_path_for_discover = cfg_path.clone();
    let discover_fn: Arc<dyn Fn() -> Vec<BoxedDevice> + Send + Sync> = Arc::new(move || {
        let latest_cfg = AppConfig::load_or_default(&cfg_path_for_discover);
        discover_all(&latest_cfg)
    });

    let engine = RgbEngine::new(devices, cfg, Some(state_path));
    let conflicts = automation::detect_vendor_conflicts();
    if !conflicts.is_empty() {
        tracing::warn!("Detected potentially conflicting RGB suite(s): {:?}", conflicts);
    }
    engine.set_conflicts(conflicts);

    let auto_mgr = automation::AutomationManager::new();
    // Starts zero threads when both process_auto_switch_enabled and global_hotkeys_enabled are false (default).
    auto_mgr.sync(&engine);

    let plugins = plugins::PluginManager::new(Arc::clone(&engine));

    if no_tray {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(run_async_server(
            engine,
            cfg_path,
            bind_addr,
            discover_fn,
            auto_mgr,
            plugins,
            lan_enabled,
            api_token,
            true,
            show_updated_ver,
        ))?;
    } else {
        let engine_srv = Arc::clone(&engine);
        let cfg_srv = cfg_path.clone();
        let bind_srv = bind_addr.clone();
        let disc_srv = Arc::clone(&discover_fn);
        let auto_srv = Arc::clone(&auto_mgr);
        let plugins_srv = Arc::clone(&plugins);
        let tok_srv = api_token.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
            if let Err(e) = rt.block_on(run_async_server(
                engine_srv,
                cfg_srv,
                bind_srv,
                disc_srv,
                auto_srv,
                plugins_srv,
                lan_enabled,
                tok_srv,
                false,
                show_updated_ver,
            )) {
                tracing::error!("Server error: {}", e);
            }
        });

        let panel_url = format!("http://{}", bind_addr.replace("0.0.0.0", "127.0.0.1"));
        tray::run_tray_loop(engine, plugins, panel_url);
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn run_async_server(
    engine: Arc<RgbEngine>,
    config_path: PathBuf,
    bind_addr: String,
    discover_fn: Arc<dyn Fn() -> Vec<BoxedDevice> + Send + Sync>,
    automation: Arc<automation::AutomationManager>,
    plugins: Arc<plugins::PluginManager>,
    lan_enabled: bool,
    api_token: Option<String>,
    no_tray: bool,
    show_updated_ver: Option<String>,
) -> Result<()> {
    let loop_engine = Arc::clone(&engine);
    tokio::spawn(async move {
        loop_engine.run_loop().await;
    });
    let tel_engine = Arc::clone(&engine);
    tokio::spawn(async move {
        tel_engine.run_telemetry_loop().await;
    });
    plugins.start_installed_workers();
    let actions = actions::ButtonActionManager::load_default();
    actions.start_worker(Arc::clone(&engine));
    let openrgb_sdk = openrgb_sdk::OpenRgbSdkManager::new();
    openrgb_sdk.sync(&engine);

    let app = server::build_router(server::AppState {
        engine,
        config_path,
        discover_fn,
        automation,
        plugins,
        actions,
        openrgb_sdk,
        lan_enabled,
        api_token,
        no_tray,
    });

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!(
        "{} {} — panel listening on http://{}",
        APP_NAME,
        APP_VERSION,
        bind_addr
    );
    if let Some(ver) = show_updated_ver {
        // When upgrading from v0.5.x/v0.6.0 via auto-updater, clean up legacy separate rgb4all-ui.exe
        cleanup_legacy_ui_binary_and_shortcuts();
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(&exe);
            cmd.args(["--setup-done", &ver]);
            if let Some(parent) = exe.parent() {
                cmd.current_dir(parent);
            }
            let _ = cmd.spawn();
        }
    } else {
        cleanup_legacy_ui_binary_and_shortcuts();
    }
    axum::serve(listener, app).await?;
    Ok(())
}

fn cleanup_legacy_ui_binary_and_shortcuts() {
    #[cfg(windows)]
    {
        let Ok(cur) = std::env::current_exe() else { return };
        let Some(exe_dir) = cur.parent() else { return };
        let legacy_ui = exe_dir.join("rgb4all-ui.exe");
        let legacy_bak = exe_dir.join("rgb4all-ui.exe.bak");
        let legacy_old = exe_dir.join("rgb4all-ui.exe.old");
        let _ = std::fs::remove_file(&legacy_old);
        if legacy_ui.exists() || legacy_bak.exists() {
            let _ = rgb_core::win_os::terminate_rgb4all_processes(Some(exe_dir), true);
            if std::fs::remove_file(&legacy_ui).is_err() && legacy_ui.exists() {
                let _ = std::fs::rename(&legacy_ui, &legacy_old);
            }
            let _ = std::fs::remove_file(&legacy_bak);

            // Rewrite legacy desktop & start menu shortcuts to point to the unified rgb4all.exe
            let mut shortcuts = Vec::new();
            if let Ok(home) = std::env::var("USERPROFILE") {
                shortcuts.push(PathBuf::from(home).join("Desktop").join("rgb4all.lnk"));
            }
            shortcuts.push(PathBuf::from(r"C:\Users\Public\Desktop\rgb4all.lnk"));
            if let Ok(appdata) = std::env::var("APPDATA") {
                shortcuts.push(
                    PathBuf::from(appdata)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Start Menu")
                        .join("Programs")
                        .join("rgb4all")
                        .join("rgb4all.lnk"),
                );
            }
            if let Ok(pd) = std::env::var("ProgramData") {
                shortcuts.push(
                    PathBuf::from(pd)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Start Menu")
                        .join("Programs")
                        .join("rgb4all")
                        .join("rgb4all.lnk"),
                );
            }
            for lnk in shortcuts {
                if lnk.is_file() {
                    let _ = rgb_core::win_os::create_shell_shortcut(&lnk, &cur, "", exe_dir, &cur);
                }
            }
        }
    }
}
