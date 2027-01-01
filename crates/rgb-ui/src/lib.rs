pub mod api;
pub mod app;
pub mod battery_page;
pub mod fan_page;
pub mod ha_page;
pub mod i18n;
pub mod installer;
pub mod rig_preview;
pub mod theme;
pub mod uninstaller_ui;

pub use app::{LaunchMode, RgbUiApp, UI_VERSION};
pub use uninstaller_ui::run_uninstaller_ui;

use crate::theme::load_app_icon_data;
use eframe::egui;

pub fn parse_launch_mode(args: &[String]) -> (LaunchMode, bool, bool) {
    let launch_daemon = args.iter().any(|a| a == "--launch-daemon");
    if args.iter().any(|a| a == "--uninstall-silent") {
        return (LaunchMode::OpenUninstall, true, launch_daemon);
    }
    if args.iter().any(|a| a == "--uninstall") {
        return (LaunchMode::OpenUninstall, false, launch_daemon);
    }
    if let Some(pos) = args.iter().position(|a| a == "--setup-done" || a == "--updated") {
        let ver = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| UI_VERSION.to_string());
        return (LaunchMode::SetupComplete(ver), false, launch_daemon);
    }
    if args
        .iter()
        .any(|a| a == "--setup" || a == "setup" || a == "--settings" || a == "settings")
    {
        return (LaunchMode::OpenSetup, false, launch_daemon);
    }
    (LaunchMode::Normal, false, launch_daemon)
}

pub fn run_desktop_ui(mode: LaunchMode) -> eframe::Result<()> {
    // Strict single-instance across ALL UI launch modes
    if !rgb_core::win_os::acquire_single_ui_lock_or_focus() {
        return Ok(());
    }

    #[cfg(windows)]
    {
        let ui_cfg = crate::api::UiSettings::load();
        let force_modern = std::env::args().any(|a| a == "--modern-ui");
        if (ui_cfg.preferred_ui == rgb_core::UiMode::Modern || force_modern)
            && matches!(
                mode,
                LaunchMode::Normal | LaunchMode::OpenSetup | LaunchMode::SetupComplete(_)
            )
        {
            let target_dir = crate::installer::detect_active_install_dir();
            let setup_status = crate::installer::probe_setup_status(&target_dir);
            let install_dir = setup_status.target_dir.clone();
            let persisted_tray = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("state.json")))
                .and_then(|sp| std::fs::read_to_string(sp).ok())
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
                .and_then(|v| v.get("tray_icon_style").and_then(|s| s.as_str()).map(String::from))
                .unwrap_or_else(|| "mono_white".to_string());
            let probe_dir = install_dir.clone();
            let cfg = rgb_ui_tauri::TauriLaunchConfig {
                version: UI_VERSION.to_string(),
                launch_mode: match &mode {
                    LaunchMode::OpenSetup => "setup".to_string(),
                    LaunchMode::SetupComplete(ver) => format!("updated:{ver}"),
                    _ => "normal".to_string(),
                },
                daemon_url: ui_cfg.daemon_url,
                api_token: ui_cfg.api_token,
                autostart: setup_status.startup_task_enabled,
                tray_icon_style: persisted_tray,
                on_set_autostart: Some(std::sync::Arc::new(move |enable| {
                    crate::installer::set_startup_task(&install_dir, enable)
                        .map(|_| enable)
                        .map_err(|e| e.to_string())
                })),
                on_set_ui_mode: Some(std::sync::Arc::new(|mode_str| {
                    let mut cfg = crate::api::UiSettings::load();
                    cfg.preferred_ui = match mode_str {
                        "modern" => rgb_core::UiMode::Modern,
                        "web" => rgb_core::UiMode::Web,
                        _ => rgb_core::UiMode::Windows,
                    };
                    cfg.save();
                })),
                on_update_connection: Some(std::sync::Arc::new(|url, token| {
                    let mut cfg = crate::api::UiSettings::load();
                    cfg.daemon_url = url.to_string();
                    cfg.api_token = token.map(|t| t.to_string());
                    cfg.save();
                    Ok(())
                })),
                on_pick_file: Some(std::sync::Arc::new(|title, exts| {
                    let wants_exe = exts.iter().any(|e| e.eq_ignore_ascii_case("exe"));
                    let picked = if wants_exe {
                        rgb_core::win_os::browse_for_exe_file(title)
                    } else {
                        rgb_core::win_os::browse_for_json_file(title)
                    };
                    if let Some(path) = picked {
                        let content = if wants_exe {
                            None
                        } else {
                            std::fs::read_to_string(&path).ok()
                        };
                        Ok(Some(rgb_ui_tauri::PickedFileDto {
                            path: path.display().to_string(),
                            content,
                        }))
                    } else {
                        Ok(None)
                    }
                })),
                on_probe_setup: Some(std::sync::Arc::new(move || {
                    let st = crate::installer::probe_setup_status(&probe_dir);
                    let lhm_found = ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)", "LOCALAPPDATA"]
                        .iter()
                        .filter_map(|k| std::env::var(k).ok())
                        .map(|b| std::path::PathBuf::from(b).join("LibreHardwareMonitor"))
                        .chain(std::iter::once(std::path::PathBuf::from(r"C:\Program Files\LibreHardwareMonitor")))
                        .any(|d| d.join("LibreHardwareMonitor.exe").is_file() || d.join("LibreHardwareMonitorLib.dll").is_file());
                    rgb_ui_tauri::SetupStatusDto {
                        target_dir: st.target_dir.display().to_string(),
                        installed: st.daemon_installed && (st.ui_installed || st.uninstall_reg_present),
                        startup_task_enabled: st.startup_task_enabled,
                        uninstall_registered: st.uninstall_reg_present,
                        is_elevated: st.is_elevated,
                        run_as_admin_compat: rgb_core::win_os::get_run_as_admin_compat(),
                        pawnio_found: st.pawnio_dll,
                        nvapi_found: st.nvapi_dll,
                        lhm_found,
                    }
                })),
                on_stop_conflicts: Some(std::sync::Arc::new(|| {
                    crate::installer::stop_conflicting_vendor_apps();
                    Ok("Stopped conflicting vendor lighting services.".to_string())
                })),
                on_set_run_as_admin: Some(std::sync::Arc::new(|enabled| {
                    rgb_core::win_os::set_run_as_admin_compat(enabled)
                        .map(|_| enabled)
                        .map_err(|e| e.to_string())
                })),
                on_relaunch_as_admin: Some(std::sync::Arc::new(|arg| {
                    if crate::installer::relaunch_as_admin(arg.unwrap_or("--modern-ui")) {
                        std::process::exit(0);
                    }
                    Err("Failed to relaunch with administrator privileges.".to_string())
                })),
                on_run_install: Some(std::sync::Arc::new(|dto| {
                    let plan = crate::installer::InstallPlan {
                        target_dir: std::path::PathBuf::from(&dto.target_dir),
                        enable_startup: dto.enable_startup,
                        create_start_menu: dto.create_start_menu,
                        create_desktop_shortcut: dto.create_desktop_shortcut,
                        fix_conflicts: dto.stop_conflicts,
                        launch_daemon_after: true,
                    };
                    crate::installer::perform_install(&plan)
                        .map(|rep| rgb_ui_tauri::InstallReportDto {
                            ok: true,
                            summary: rep.summary,
                            logs: rep.steps.into_iter().map(|(_, s)| s).collect(),
                        })
                        .map_err(|e| e.to_string())
                })),
                on_run_uninstall: Some(std::sync::Arc::new(|dto| {
                    let plan = crate::installer::UninstallPlan {
                        target_dir: std::path::PathBuf::from(&dto.target_dir),
                        keep_user_config: dto.keep_config,
                    };
                    crate::installer::perform_uninstall(&plan).map_err(|e| e.to_string())
                })),
                on_start_daemon: Some(std::sync::Arc::new(|| {
                    crate::api::spawn_local_daemon()
                        .map(|_| "Background service started.".to_string())
                        .map_err(|e| e.to_string())
                })),
                on_get_device_groups: Some(std::sync::Arc::new(|| {
                    crate::api::UiSettings::load()
                        .device_groups
                        .into_iter()
                        .filter_map(|g| serde_json::to_value(g).ok())
                        .collect()
                })),
                on_save_device_groups: Some(std::sync::Arc::new(|raw_groups| {
                    let mut cfg = crate::api::UiSettings::load();
                    let parsed: Vec<crate::api::RgbDeviceGroup> = raw_groups
                        .iter()
                        .filter_map(|v| serde_json::from_value(v.clone()).ok())
                        .collect();
                    cfg.device_groups = parsed.clone();
                    cfg.save();
                    Ok(parsed
                        .into_iter()
                        .filter_map(|g| serde_json::to_value(g).ok())
                        .collect())
                })),
            };
            match rgb_ui_tauri::run_tauri_ui(cfg) {
                Ok(()) => return Ok(()),
                Err(err) => {
                    eprintln!(
                        "Modern UI (WebView2) unavailable ({err}); falling back to Classic UI"
                    );
                }
            }
        }
    }

    let window_title = format!("rgb4all {UI_VERSION}");
    let is_splash = matches!(mode, LaunchMode::SetupComplete(_));
    let mut viewport = if is_splash {
        egui::ViewportBuilder::default()
            .with_title(window_title)
            .with_decorations(false)
            .with_inner_size([460.0, 300.0])
            .with_min_inner_size([420.0, 260.0])
            .with_resizable(false)
    } else {
        egui::ViewportBuilder::default()
            .with_title(window_title)
            .with_decorations(false)
            .with_inner_size([1240.0, 860.0])
            .with_min_inner_size([720.0, 560.0])
    };

    if let Some(icon) = load_app_icon_data() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "rgb4all",
        options,
        Box::new(move |cc| Ok(Box::new(RgbUiApp::new(cc, mode)))),
    )
}

pub fn run_from_args(raw_args: &[String]) -> eframe::Result<()> {
    if rgb_core::win_os::run_cleanup_if_requested(raw_args) {
        return Ok(());
    }

    let args = if raw_args.len() > 1 {
        &raw_args[1..]
    } else {
        &[]
    };
    let (mode, silent_uninstall, _launch_daemon) = parse_launch_mode(args);
    if matches!(mode, LaunchMode::OpenUninstall) {
        return run_uninstaller_ui(silent_uninstall);
    }

    // Auto-start the local background daemon when launching the unified desktop UI if enabled and offline
    let ui_cfg = crate::api::UiSettings::load();
    let listening = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], 7878)),
        std::time::Duration::from_millis(160),
    )
    .is_ok();
    if ui_cfg.auto_start_on_launch && !listening {
        let _ = crate::api::spawn_local_daemon();
    }

    run_desktop_ui(mode)
}
