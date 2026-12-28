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
                tray_icon_style: "mono_white".to_string(),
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
            };
            if let Err(err) = rgb_ui_tauri::run_tauri_ui(cfg) {
                return Err(eframe::Error::AppCreation(Box::new(std::io::Error::other(err))));
            }
            return Ok(());
        }
    }

    let window_title = format!("rgb4all {UI_VERSION}");
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(window_title)
        .with_decorations(false)
        .with_inner_size([1240.0, 860.0])
        .with_min_inner_size([720.0, 560.0]);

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
