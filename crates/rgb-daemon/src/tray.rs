use rgb_core::{RgbEngine, UiMode};
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(windows)]
fn open_url_silent(url: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
    unsafe {
        ShellExecuteW(
            null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL as i32,
        );
    }
}

#[cfg(windows)]
fn find_windows_ui_exe() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cur) = std::env::current_exe() {
        if let Some(dir) = cur.parent() {
            candidates.push(dir.join("rgb4all-ui.exe"));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("rgb4all").join("rgb4all-ui.exe"));
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(pf).join("rgb4all").join("rgb4all-ui.exe"));
    }
    candidates.push(PathBuf::from("rgb4all-ui.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(windows)]
fn open_windows_ui_or_fallback(panel_url: &str) {
    if let Some(exe) = find_windows_ui_exe() {
        let mut cmd = std::process::Command::new(&exe);
        if let Some(parent) = exe.parent() {
            cmd.current_dir(parent);
        }
        if cmd.spawn().is_ok() {
            return;
        }
    }
    open_url_silent(panel_url);
}

#[cfg(windows)]
fn open_preferred_ui(engine: &RgbEngine, panel_url: &str) {
    match engine.preferred_ui() {
        UiMode::Windows => open_windows_ui_or_fallback(panel_url),
        UiMode::Web => open_url_silent(panel_url),
    }
}

const TRAY_ICON_RGBA: &[u8] = include_bytes!("../assets/tray_64.rgba");

#[cfg(windows)]
pub fn run_tray_loop(engine: Arc<RgbEngine>, panel_url: String) {
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PostThreadMessageW, TranslateMessage, MSG, WM_QUIT,
    };

    let main_tid = unsafe { GetCurrentThreadId() };

    let icon = match Icon::from_rgba(TRAY_ICON_RGBA.to_vec(), 64, 64) {
        Ok(i) => i,
        Err(e) => {
            tracing::warn!("Failed to build tray icon: {}", e);
            return;
        }
    };

    let menu = Menu::new();
    let item_header = MenuItem::new(concat!("rgb4all v", env!("CARGO_PKG_VERSION")), false, None);
    let item_win_ui = MenuItem::new("Windows UI (Desktop / Masaüstü)", true, None);
    let item_web_ui = MenuItem::new("Web UI (Browser / Tarayıcı)", true, None);
    let item_blackout = MenuItem::new("Blackout (All Off / Tümünü Kapat)", true, None);

    let _ = menu.append_items(&[
        &item_header,
        &PredefinedMenuItem::separator(),
        &item_win_ui,
        &item_web_ui,
        &PredefinedMenuItem::separator(),
        &item_blackout,
        &PredefinedMenuItem::separator(),
    ]);

    // Populate all configured profiles + user scenarios dynamically
    let mut profile_items: Vec<(tray_icon::menu::MenuId, String)> = Vec::new();
    for p in engine.profiles() {
        let label = format!("Profile: {}", p.name);
        let item = MenuItem::new(&label, true, None);
        profile_items.push((item.id().clone(), p.name));
        let _ = menu.append(&item);
    }

    let item_quit = MenuItem::new("Quit / Çıkış", true, None);
    let _ = menu.append_items(&[&PredefinedMenuItem::separator(), &item_quit]);

    let tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(concat!(
            "rgb4all v",
            env!("CARGO_PKG_VERSION"),
            " (Click to open preferred UI)"
        ))
        .with_icon(icon)
        .build()
    {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("TrayIconBuilder failed: {}", e);
            return;
        }
    };

    let url_for_click = panel_url.clone();
    let engine_for_click = Arc::clone(&engine);
    let tray_rx = TrayIconEvent::receiver();
    std::thread::spawn(move || {
        while let Ok(evt) = tray_rx.recv() {
            match evt {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
                | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => {
                    open_preferred_ui(&engine_for_click, &url_for_click);
                }
                _ => {}
            }
        }
    });

    let id_win_ui = item_win_ui.id().clone();
    let id_web_ui = item_web_ui.id().clone();
    let id_blackout = item_blackout.id().clone();
    let id_quit = item_quit.id().clone();

    let menu_rx = MenuEvent::receiver();
    std::thread::spawn(move || {
        while let Ok(evt) = menu_rx.recv() {
            if evt.id == id_win_ui {
                open_windows_ui_or_fallback(&panel_url);
            } else if evt.id == id_web_ui {
                open_url_silent(&panel_url);
            } else if evt.id == id_blackout {
                engine.set_master_power(false);
            } else if let Some((_, name)) = profile_items.iter().find(|(id, _)| *id == evt.id) {
                engine.apply_profile(name);
            } else if evt.id == id_quit {
                tracing::info!("Quit requested from system tray");
                unsafe {
                    PostThreadMessageW(main_tid, WM_QUIT, 0, 0);
                }
                break;
            }
        }
    });

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    drop(tray);
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn run_tray_loop(_engine: Arc<RgbEngine>, _panel_url: String) {}
