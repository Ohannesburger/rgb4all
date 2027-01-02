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
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassicWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassicStartupPlan {
    pub position: Option<[f32; 2]>,
    pub inner_size: [f32; 2],
    pub maximized: bool,
}

pub fn classic_window_bounds_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|base| {
            std::path::PathBuf::from(base)
                .join("rgb4all")
                .join("classic_window_bounds.json")
        })
}

pub fn load_classic_window_bounds() -> Option<ClassicWindowBounds> {
    let p = classic_window_bounds_path()?;
    let raw = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_classic_window_bounds(b: &ClassicWindowBounds) {
    if let Some(p) = classic_window_bounds_path() {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(b) {
            let _ = std::fs::write(p, raw);
        }
    }
}

fn monitor_scale(m: &rgb_core::win_os::MonitorWorkRect) -> f32 {
    let dpi = if m.dpi == 0 { 96 } else { m.dpi };
    (dpi as f32 / 96.0).max(0.5)
}

pub fn resolve_classic_startup_bounds(
    saved: Option<&ClassicWindowBounds>,
    monitors: &[rgb_core::win_os::MonitorWorkRect],
    default_w: f32,
    default_h: f32,
) -> ClassicStartupPlan {
    if let Some(b) = saved {
        let finite = b.x.is_finite()
            && b.y.is_finite()
            && b.width.is_finite()
            && b.height.is_finite();
        if finite && b.width >= 640.0 && b.height >= 480.0 {
            let visible = if monitors.is_empty() {
                b.x > -10000.0 && b.y > -10000.0
            } else {
                monitors.iter().any(|m| {
                    let scale = monitor_scale(m);
                    let bx1 = b.x * scale;
                    let by1 = b.y * scale;
                    let bx2 = bx1 + b.width * scale;
                    let by2 = by1 + b.height * scale;
                    let mx1 = m.x as f32;
                    let my1 = m.y as f32;
                    let mx2 = mx1 + m.width as f32;
                    let my2 = my1 + m.height as f32;
                    let ix = (bx2.min(mx2) - bx1.max(mx1)).max(0.0);
                    let iy = (by2.min(my2) - by1.max(my1)).max(0.0);
                    ix >= 120.0 && iy >= 60.0
                })
            };
            if visible {
                return ClassicStartupPlan {
                    position: Some([b.x, b.y]),
                    inner_size: [b.width, b.height],
                    maximized: b.maximized,
                };
            }
        }
    }

    if let Some(primary) = monitors.first() {
        let scale = monitor_scale(primary);
        let mon_w_log = (primary.width as f32 / scale).max(640.0);
        let mon_h_log = (primary.height as f32 / scale).max(480.0);
        let w = default_w.clamp(640.0, mon_w_log);
        let h = default_h.clamp(480.0, mon_h_log);
        let x = (primary.x as f32 / scale) + ((mon_w_log - w) * 0.5).max(0.0);
        let y = (primary.y as f32 / scale) + ((mon_h_log - h) * 0.5).max(0.0);
        ClassicStartupPlan {
            position: Some([x, y]),
            inner_size: [w, h],
            maximized: false,
        }
    } else {
        ClassicStartupPlan {
            position: None,
            inner_size: [default_w.max(640.0), default_h.max(480.0)],
            maximized: false,
        }
    }
}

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
        let monitors = rgb_core::win_os::enumerate_monitor_work_rects();
        let saved = load_classic_window_bounds();
        let plan = resolve_classic_startup_bounds(saved.as_ref(), &monitors, 1240.0, 860.0);
        let mut vb = egui::ViewportBuilder::default()
            .with_title(window_title)
            .with_decorations(false)
            .with_inner_size(plan.inner_size)
            .with_min_inner_size([720.0, 560.0]);
        if let Some(pos) = plan.position {
            vb = vb.with_position(pos);
        }
        if plan.maximized {
            vb = vb.with_maximized(true);
        }
        vb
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

#[cfg(test)]
mod tests {
    use super::*;
    use rgb_core::win_os::MonitorWorkRect;

    #[test]
    fn resolve_classic_startup_bounds_restores_valid_hidpi_bounds() {
        let monitors = vec![
            MonitorWorkRect {
                x: 0,
                y: 0,
                width: 3840,
                height: 2100,
                dpi: 144, // 1.5x
                primary: true,
            },
            MonitorWorkRect {
                x: 3840,
                y: 0,
                width: 1920,
                height: 1040,
                dpi: 96, // 1.0x
                primary: false,
            },
        ];
        let saved = ClassicWindowBounds {
            x: 3920.0,
            y: 80.0,
            width: 1200.0,
            height: 800.0,
            maximized: true,
        };
        let plan = resolve_classic_startup_bounds(Some(&saved), &monitors, 1240.0, 860.0);
        let pos = plan.position.expect("expected restored position");
        assert!((pos[0] - 3920.0).abs() < 0.01 && (pos[1] - 80.0).abs() < 0.01);
        assert!((plan.inner_size[0] - 1200.0).abs() < 0.01);
        assert!((plan.inner_size[1] - 800.0).abs() < 0.01);
        assert!(plan.maximized);
    }

    #[test]
    fn resolve_classic_startup_bounds_centers_on_primary_when_offscreen() {
        let monitors = vec![MonitorWorkRect {
            x: 0,
            y: 0,
            width: 2880,
            height: 1620,
            dpi: 144, // 1.5x -> logical 1920x1080
            primary: true,
        }];
        let saved = ClassicWindowBounds {
            x: 2400.0,
            y: 120.0,
            width: 1240.0,
            height: 860.0,
            maximized: true,
        };
        let plan = resolve_classic_startup_bounds(Some(&saved), &monitors, 1240.0, 860.0);
        let pos = plan.position.expect("expected centered position");
        assert!((pos[0] - 340.0).abs() < 0.01 && (pos[1] - 110.0).abs() < 0.01);
        assert!((plan.inner_size[0] - 1240.0).abs() < 0.01);
        assert!((plan.inner_size[1] - 860.0).abs() < 0.01);
        assert!(!plan.maximized);
    }

    #[test]
    fn resolve_classic_startup_bounds_handles_empty_monitors() {
        let plan = resolve_classic_startup_bounds(None, &[], 1240.0, 860.0);
        assert!(plan.position.is_none());
        assert!((plan.inner_size[0] - 1240.0).abs() < 0.01);
        assert!((plan.inner_size[1] - 860.0).abs() < 0.01);
        assert!(!plan.maximized);

        let offscreen = ClassicWindowBounds {
            x: -32000.0,
            y: -32000.0,
            width: 1240.0,
            height: 860.0,
            maximized: false,
        };
        let plan2 = resolve_classic_startup_bounds(Some(&offscreen), &[], 1240.0, 860.0);
        assert!(plan2.position.is_none());
        assert!(!plan2.maximized);
    }

    #[test]
    fn classic_window_bounds_json_roundtrip_and_dpi_edge_cases() {
        let orig = ClassicWindowBounds {
            x: 120.5,
            y: 64.0,
            width: 1240.0,
            height: 860.0,
            maximized: false,
        };
        let raw = serde_json::to_string(&orig).expect("serialize ClassicWindowBounds");
        let back: ClassicWindowBounds =
            serde_json::from_str(&raw).expect("deserialize ClassicWindowBounds");
        assert_eq!(orig, back);

        // dpi == 0 falls back to 96 DPI (1.0x scale)
        let monitors = vec![MonitorWorkRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
            dpi: 0,
            primary: true,
        }];
        let nan_bounds = ClassicWindowBounds {
            x: f32::NAN,
            y: 0.0,
            width: 1240.0,
            height: 860.0,
            maximized: true,
        };
        let plan = resolve_classic_startup_bounds(Some(&nan_bounds), &monitors, 1240.0, 860.0);
        let pos = plan.position.expect("centered fallback");
        assert!((pos[0] - 340.0).abs() < 0.01);
        assert!((pos[1] - 90.0).abs() < 0.01);
        assert!(!plan.maximized);

        // Logical intersection below 120x60 physical pixels is rejected
        let tiny_overlap = ClassicWindowBounds {
            x: 1810.0,
            y: 980.0,
            width: 800.0,
            height: 600.0,
            maximized: false,
        };
        let plan_overlap =
            resolve_classic_startup_bounds(Some(&tiny_overlap), &monitors, 1240.0, 860.0);
        let pos_overlap = plan_overlap.position.expect("centered fallback");
        assert!((pos_overlap[0] - 340.0).abs() < 0.01);
    }
}
