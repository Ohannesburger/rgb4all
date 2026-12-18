use rgb_core::RgbEngine;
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

const TRAY_ICON_RGBA: &[u8] = include_bytes!("../assets/tray_64.rgba");

#[cfg(windows)]
pub fn run_tray_loop(engine: Arc<RgbEngine>, panel_url: String) {
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PostQuitMessage, TranslateMessage, MSG,
    };

    let icon = match Icon::from_rgba(TRAY_ICON_RGBA.to_vec(), 64, 64) {
        Ok(i) => i,
        Err(e) => {
            tracing::warn!("Failed to build tray icon: {}", e);
            return;
        }
    };

    let menu = Menu::new();
    let item_header = MenuItem::new("rgb4all v0.1 — Berkan Ozkan", false, None);
    let item_open = MenuItem::new("Open Control Panel / Paneli Aç", true, None);
    let item_blackout = MenuItem::new("Blackout (All Off / Tümünü Kapat)", true, None);
    let item_work = MenuItem::new("Profile: Work", true, None);
    let item_gaming = MenuItem::new("Profile: Gaming", true, None);
    let item_cinema = MenuItem::new("Profile: Cinema", true, None);
    let item_ai = MenuItem::new("Profile: AI Load", true, None);
    let item_night = MenuItem::new("Profile: Night", true, None);
    let item_contact = MenuItem::new("Contact: berkanozkan@ymail.com", true, None);
    let item_quit = MenuItem::new("Quit / Çıkış", true, None);

    let _ = menu.append_items(&[
        &item_header,
        &PredefinedMenuItem::separator(),
        &item_open,
        &item_blackout,
        &PredefinedMenuItem::separator(),
        &item_work,
        &item_gaming,
        &item_cinema,
        &item_ai,
        &item_night,
        &PredefinedMenuItem::separator(),
        &item_contact,
        &item_quit,
    ]);

    let _tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("rgb4all v0.1 — Written by Berkan Ozkan (Click to open panel)")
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
                    open_url_silent(&url_for_click);
                }
                _ => {}
            }
        }
    });

    let id_open = item_open.id().clone();
    let id_blackout = item_blackout.id().clone();
    let id_work = item_work.id().clone();
    let id_gaming = item_gaming.id().clone();
    let id_cinema = item_cinema.id().clone();
    let id_ai = item_ai.id().clone();
    let id_night = item_night.id().clone();
    let id_contact = item_contact.id().clone();
    let id_quit = item_quit.id().clone();

    let menu_rx = MenuEvent::receiver();
    std::thread::spawn(move || {
        while let Ok(evt) = menu_rx.recv() {
            if evt.id == id_open {
                open_url_silent(&panel_url);
            } else if evt.id == id_blackout {
                engine.set_master_power(false);
            } else if evt.id == id_work {
                engine.apply_profile("Work");
            } else if evt.id == id_gaming {
                engine.apply_profile("Gaming");
            } else if evt.id == id_cinema {
                engine.apply_profile("Cinema");
            } else if evt.id == id_ai {
                engine.apply_profile("AI Load");
            } else if evt.id == id_night {
                engine.apply_profile("Night");
            } else if evt.id == id_contact {
                open_url_silent("mailto:berkanozkan@ymail.com?subject=rgb4all%20v0.1");
            } else if evt.id == id_quit {
                unsafe { PostQuitMessage(0) };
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
}

#[cfg(not(windows))]
pub fn run_tray_loop(_engine: Arc<RgbEngine>, _panel_url: String) {}
