use rgb_core::{RgbEngine, UiMode};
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
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(windows)]
fn open_windows_ui_with_arg(panel_url: &str, arg: Option<&str>) {
    if rgb_core::win_os::focus_existing_rgb4all_window() {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cmd = std::process::Command::new(&exe);
        cmd.arg(arg.unwrap_or("--ui"));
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
fn open_windows_ui_or_fallback(panel_url: &str) {
    open_windows_ui_with_arg(panel_url, None);
}

#[cfg(windows)]
fn show_msg_box(title: &str, body: &str, flags: u32) -> i32 {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW;

    let t: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let b: Vec<u16> = OsStr::new(body).encode_wide().chain(Some(0)).collect();
    unsafe { MessageBoxW(null_mut(), b.as_ptr(), t.as_ptr(), flags) }
}

#[cfg(windows)]
fn run_tray_update_check(engine: Arc<RgbEngine>, main_tid: u32, busy: Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        PostThreadMessageW, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK,
        MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, WM_QUIT,
    };

    let is_tr = engine.language().as_deref() == Some("tr");
    let title = if is_tr {
        "rgb4all - Güncellemeleri Kontrol Et"
    } else {
        "rgb4all - Check for updates"
    };

    let res = (|| -> anyhow::Result<crate::updater::UpdateCheckResult> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        rt.block_on(crate::updater::check_latest_release())
    })();

    let info = match res {
        Ok(i) => i,
        Err(e) => {
            let msg = if is_tr {
                format!("Güncellemeler kontrol edilemedi:\n\n{e}")
            } else {
                format!("Could not check for updates:\n\n{e}")
            };
            show_msg_box(title, &msg, MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST);
            busy.store(false, Ordering::SeqCst);
            return;
        }
    };

    if !info.update_available {
        let msg = if is_tr {
            format!(
                "En güncel sürümü kullanıyorsunuz: {} (GitHub: {}).",
                info.current_version, info.latest_version
            )
        } else {
            format!(
                "You are already using the latest version: {} (GitHub: {}).",
                info.current_version, info.latest_version
            )
        };
        show_msg_box(title, &msg, MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST);
        busy.store(false, Ordering::SeqCst);
        return;
    }

    let prompt = if is_tr {
        format!(
            "Yeni bir güncelleme mevcut:\n\n    {}  ->  {}\n\nŞimdi güncellemek ister misiniz?\n\nPaket GitHub'dan indirilir, SHA-256 sağlama toplamı ile doğrulanır ve kurulur; ayarlarınız ve otomatik başlangıç korunur.",
            info.current_version, info.latest_version
        )
    } else {
        format!(
            "A new update is available:\n\n    {}  ->  {}\n\nDo you want to update now?\n\nThe release is downloaded from GitHub, checked against its SHA-256 checksum and installed; it keeps your settings and autostart.",
            info.current_version, info.latest_version
        )
    };

    let choice = show_msg_box(
        title,
        &prompt,
        MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST,
    );
    if choice != IDYES {
        busy.store(false, Ordering::SeqCst);
        return;
    }

    let apply_res = (|| -> anyhow::Result<String> {
        let cur_exe = std::env::current_exe()?;
        let install_dir = cur_exe.parent().unwrap_or_else(|| std::path::Path::new("."));
        if !rgb_core::win_os::is_dir_writable(install_dir) {
            crate::updater::spawn_elevated_update_apply(&cur_exe, std::process::id(), false, false)?;
            return Ok(info.latest_version.clone());
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let bundle = rt.block_on(crate::updater::download_and_verify_latest_bundle())?;
        crate::updater::apply_verified_bundle(&cur_exe, &bundle)?;
        crate::updater::schedule_clean_restart(&cur_exe, false, Some(&bundle.version))?;
        Ok(bundle.version)
    })();

    match apply_res {
        Ok(new_ver) => {
            tracing::info!("Tray update applied ({new_ver}), restarting cleanly");
            unsafe {
                PostThreadMessageW(main_tid, WM_QUIT, 0, 0);
            }
        }
        Err(e) => {
            let msg = if is_tr {
                format!("Güncelleme uygulanamadı:\n\n{e}")
            } else {
                format!("Update failed:\n\n{e}")
            };
            show_msg_box(title, &msg, MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST);
            busy.store(false, Ordering::SeqCst);
        }
    }
}

#[cfg(windows)]
fn open_preferred_ui(engine: &RgbEngine, panel_url: &str) {
    match engine.preferred_ui() {
        UiMode::Windows => open_windows_ui_or_fallback(panel_url),
        UiMode::Modern => open_windows_ui_with_arg(panel_url, Some("--modern-ui")),
        UiMode::Web => open_url_silent(panel_url),
    }
}

const TRAY_WHITE_RGBA: &[u8] = include_bytes!("../assets/tray_white_64.rgba");
const TRAY_CYAN_RGBA: &[u8] = include_bytes!("../assets/tray_cyan_64.rgba");
const TRAY_COLOR_RGBA: &[u8] = include_bytes!("../assets/tray_color_64.rgba");

#[cfg(windows)]
fn build_tray_icon(style: rgb_core::TrayIconStyle) -> std::result::Result<tray_icon::Icon, String> {
    let bytes = match style {
        rgb_core::TrayIconStyle::MonoWhite => TRAY_WHITE_RGBA,
        rgb_core::TrayIconStyle::MonoCyan => TRAY_CYAN_RGBA,
        rgb_core::TrayIconStyle::ColorMascot => TRAY_COLOR_RGBA,
    };
    tray_icon::Icon::from_rgba(bytes.to_vec(), 64, 64).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn run_tray_loop(
    engine: Arc<RgbEngine>,
    plugins: Arc<crate::plugins::PluginManager>,
    panel_url: String,
) {
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PostThreadMessageW, SetTimer, TranslateMessage, MSG,
        WM_QUIT, WM_TIMER,
    };

    let main_tid = unsafe { GetCurrentThreadId() };

    let mut active_style = engine.tray_icon_style();
    let icon = match build_tray_icon(active_style) {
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

    // Populate top quick profiles dynamically (capped at MAX_QUICK_PROFILES)
    let mut profile_items: Vec<(tray_icon::menu::MenuId, String)> = Vec::new();
    for p in engine
        .profiles()
        .into_iter()
        .take(rgb_core::MAX_QUICK_PROFILES)
    {
        let label = format!("Profile: {}", p.name);
        let item = MenuItem::new(&label, true, None);
        profile_items.push((item.id().clone(), p.name));
        let _ = menu.append(&item);
    }

    let item_settings = MenuItem::new("Settings & Setup... / Ayarlar & Kurulum", true, None);
    let item_check_update = MenuItem::new("Check for updates... / Güncellemeleri Kontrol Et", true, None);
    let item_quit = MenuItem::new("Quit / Çıkış", true, None);
    let _ = menu.append_items(&[
        &PredefinedMenuItem::separator(),
        &item_settings,
        &item_check_update,
        &PredefinedMenuItem::separator(),
        &item_quit,
    ]);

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
        let mut last_click: Option<std::time::Instant> = None;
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
                    let now = std::time::Instant::now();
                    if last_click.is_some_and(|t| now.duration_since(t) < std::time::Duration::from_millis(350)) {
                        continue;
                    }
                    last_click = Some(now);
                    open_preferred_ui(&engine_for_click, &url_for_click);
                }
                _ => {}
            }
        }
    });

    let id_win_ui = item_win_ui.id().clone();
    let id_web_ui = item_web_ui.id().clone();
    let id_blackout = item_blackout.id().clone();
    let id_settings = item_settings.id().clone();
    let id_check_update = item_check_update.id().clone();
    let id_quit = item_quit.id().clone();
    let update_busy = Arc::new(std::sync::atomic::AtomicBool::new(false));

    let engine_for_timer = Arc::clone(&engine);
    let plugins_for_quit = Arc::clone(&plugins);
    let menu_rx = MenuEvent::receiver();
    std::thread::spawn(move || {
        while let Ok(evt) = menu_rx.recv() {
            if evt.id == id_win_ui {
                open_windows_ui_or_fallback(&panel_url);
            } else if evt.id == id_web_ui {
                open_url_silent(&panel_url);
            } else if evt.id == id_settings {
                open_windows_ui_with_arg(&panel_url, Some("--settings"));
            } else if evt.id == id_check_update {
                if !update_busy.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    let eng = Arc::clone(&engine);
                    let busy = Arc::clone(&update_busy);
                    std::thread::spawn(move || run_tray_update_check(eng, main_tid, busy));
                }
            } else if evt.id == id_blackout {
                engine.set_master_power(false);
            } else if let Some((_, name)) = profile_items.iter().find(|(id, _)| *id == evt.id) {
                engine.apply_profile(name);
            } else if evt.id == id_quit {
                tracing::info!("Quit requested from system tray — restoring fans and stopping daemon");
                plugins_for_quit.shutdown_failsafe();
                rgb_core::win_os::close_all_rgb4all_ui_and_helpers();
                unsafe {
                    PostThreadMessageW(main_tid, WM_QUIT, 0, 0);
                }
                break;
            }
        }
    });

    let mut tick_count: u32 = 0;
    unsafe {
        SetTimer(std::ptr::null_mut(), 1, 2_000, None);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_TIMER {
                let desired_style = engine_for_timer.tray_icon_style();
                if desired_style != active_style {
                    if let Ok(new_icon) = build_tray_icon(desired_style) {
                        let _ = tray.set_icon(Some(new_icon));
                        active_style = desired_style;
                    }
                }
                tick_count = tick_count.wrapping_add(1);
                if tick_count % 15 == 1 {
                    let default_tip = concat!(
                        "rgb4all v",
                        env!("CARGO_PKG_VERSION"),
                        " (Click to open preferred UI)"
                    );
                    let tip = if let Some(bat) = plugins.tray_battery_summary() {
                        format!("rgb4all v{} — {bat}", env!("CARGO_PKG_VERSION"))
                    } else {
                        default_tip.to_string()
                    };
                    let _ = tray.set_tooltip(Some(&tip));
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    drop(tray);
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn run_tray_loop(
    _engine: Arc<RgbEngine>,
    _plugins: Arc<crate::plugins::PluginManager>,
    _panel_url: String,
) {}
