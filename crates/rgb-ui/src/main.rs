#![cfg_attr(windows, windows_subsystem = "windows")]

mod api;
mod app;
mod i18n;
mod installer;
mod rig_preview;
mod theme;

use crate::app::{LaunchMode, RgbUiApp, UI_VERSION};
use crate::installer::{default_install_dir, perform_uninstall, UninstallPlan};
use crate::theme::load_app_icon_data;
use eframe::egui;

fn parse_launch_mode() -> (LaunchMode, bool) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--uninstall-silent") {
        return (LaunchMode::OpenUninstall, true);
    }
    if args.iter().any(|a| a == "--uninstall") {
        return (LaunchMode::OpenUninstall, false);
    }
    if args.iter().any(|a| a == "--setup" || a == "setup" || a == "--settings" || a == "settings") {
        return (LaunchMode::OpenSetup, false);
    }
    (LaunchMode::Normal, false)
}

#[cfg(windows)]
fn acquire_ui_single_instance_or_focus(window_title: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null;
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let mutex_name: Vec<u16> = OsStr::new("Local\\rgb4all_ui_single_instance_mutex")
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let handle = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let title_w: Vec<u16> = OsStr::new(window_title)
                .encode_wide()
                .chain(Some(0))
                .collect();
            let hwnd = FindWindowW(null(), title_w.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            return false;
        }
    }
    true
}

#[cfg(not(windows))]
fn acquire_ui_single_instance_or_focus(_window_title: &str) -> bool {
    true
}

fn main() -> eframe::Result<()> {
    let (mode, silent_uninstall) = parse_launch_mode();
    if silent_uninstall {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .filter(|d| d.join("rgb4all.exe").is_file() || d.join("rgb4all-ui.exe").is_file())
            .unwrap_or_else(|| default_install_dir(false));
        let _ = perform_uninstall(&UninstallPlan {
            target_dir: dir,
            keep_user_config: false,
        });
        return Ok(());
    }

    let window_title = format!("rgb4all {UI_VERSION} — Native RGB Controller");
    if matches!(mode, LaunchMode::Normal) && !acquire_ui_single_instance_or_focus(&window_title) {
        return Ok(());
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(window_title)
        .with_inner_size([1220.0, 860.0])
        .with_min_inner_size([680.0, 560.0]);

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
