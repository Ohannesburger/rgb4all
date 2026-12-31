use rgb_core::RgbEngine;
use std::sync::Arc;

#[cfg(windows)]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Condvar, Mutex,
};

/// Scan running processes once (on demand) for vendor RGB suites that may contend for HID/SMBus control.
#[cfg(windows)]
pub fn detect_vendor_conflicts() -> Vec<String> {
    let procs = list_process_names_lower();
    let checks: &[(&str, &[&str])] = &[
        ("Logitech G HUB", &["lghub.exe", "lghub_agent.exe"]),
        ("Corsair iCUE", &["icue.exe", "icue.exe"]),
        ("NZXT CAM", &["nzxt cam.exe"]),
        ("Colorful iGameCenter", &["igamecenter.exe", "igame.exe"]),
        (
            "Razer Synapse",
            &["razer synapse 3.exe", "razer synapse service.exe", "razerappengine.exe"],
        ),
        ("SteelSeries GG", &["steelseriesgg.exe", "steelseriesggclient.exe"]),
        ("MSI Center", &["msi.centralserver.exe", "ledkeeper2.exe", "mysticlight2.exe"]),
    ];

    let mut found = Vec::new();
    for (label, exes) in checks {
        if exes.iter().any(|exe| procs.iter().any(|p| p == exe)) {
            found.push((*label).to_string());
        }
    }
    if is_windows_dynamic_lighting_enabled() {
        found.push("Windows Dynamic Lighting".to_string());
    }
    found
}

#[cfg(windows)]
fn is_windows_dynamic_lighting_enabled() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(out) = std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Lighting",
            "/v",
            "AmbientLightingEnabled",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().any(|line| {
        line.contains("AmbientLightingEnabled") && line.trim_end().ends_with("0x1")
    })
}

#[cfg(not(windows))]
pub fn detect_vendor_conflicts() -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
fn list_process_names_lower() -> Vec<String> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                if !name.is_empty() {
                    out.push(name);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

#[cfg(windows)]
struct WatcherHandle {
    stop: Arc<AtomicBool>,
    wake: Arc<(Mutex<bool>, Condvar)>,
    join: std::thread::JoinHandle<()>,
}

#[cfg(windows)]
struct MsgThreadHandle {
    tid: u32,
    stop: Arc<AtomicBool>,
    join: std::thread::JoinHandle<()>,
}

#[cfg(windows)]
struct Inner {
    watcher: Option<WatcherHandle>,
    hotkeys: Option<MsgThreadHandle>,
    power_lock: Option<MsgThreadHandle>,
}

/// Manages optional low-CPU background features.
/// When toggles are OFF (the default), literally zero automation threads exist.
#[cfg(windows)]
pub struct AutomationManager {
    inner: Mutex<Inner>,
}

#[cfg(windows)]
impl AutomationManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Inner {
                watcher: None,
                hotkeys: None,
                power_lock: None,
            }),
        })
    }

    pub fn sync(&self, engine: &Arc<RgbEngine>) {
        let want_watcher =
            engine.process_auto_switch_enabled() || engine.fullscreen_polling_boost_enabled();
        let want_hotkeys = engine.global_hotkeys_enabled();
        let want_lock = engine.lock_screen_blackout_enabled();

        let mut g = self.inner.lock().unwrap();

        // 1) Process Auto-Switch watcher
        if want_watcher && g.watcher.is_none() {
            let stop = Arc::new(AtomicBool::new(false));
            let wake = Arc::new((Mutex::new(false), Condvar::new()));
            let stop_t = Arc::clone(&stop);
            let wake_t = Arc::clone(&wake);
            let eng = Arc::clone(engine);
            let join = std::thread::Builder::new()
                .name("rgb4all-proc-watch".into())
                .spawn(move || run_process_watcher(eng, stop_t, wake_t));
            if let Ok(j) = join {
                tracing::info!("Process auto-switch watcher started");
                g.watcher = Some(WatcherHandle {
                    stop,
                    wake,
                    join: j,
                });
            }
        } else if !want_watcher {
            if let Some(h) = g.watcher.take() {
                h.stop.store(true, Ordering::SeqCst);
                let (lk, cv) = &*h.wake;
                *lk.lock().unwrap() = true;
                cv.notify_all();
                let _ = h.join.join();
                tracing::info!("Process auto-switch watcher stopped");
            }
        }

        // 2) Global Hotkeys listener
        if want_hotkeys && g.hotkeys.is_none() {
            g.hotkeys = spawn_hotkey_thread(Arc::clone(engine));
        } else if !want_hotkeys {
            if let Some(h) = g.hotkeys.take() {
                stop_msg_thread(h, "Global hotkeys listener stopped");
            }
        }

        // 3) Sleep / Lock-Screen (Win+L) auto-blackout & restore
        if want_lock && g.power_lock.is_none() {
            g.power_lock = spawn_power_lock_thread(Arc::clone(engine));
        } else if !want_lock {
            if let Some(h) = g.power_lock.take() {
                stop_msg_thread(h, "Lock/sleep blackout listener stopped");
            }
        }
    }

    pub fn reload_hotkeys(&self, engine: &Arc<RgbEngine>) {
        let mut g = self.inner.lock().unwrap();
        if let Some(h) = g.hotkeys.take() {
            #[cfg(windows)]
            stop_msg_thread(h, "Global hotkeys listener reloading");
            #[cfg(not(windows))]
            drop(h);
        }
        if engine.global_hotkeys_enabled() {
            #[cfg(windows)]
            {
                g.hotkeys = spawn_hotkey_thread(Arc::clone(engine));
            }
        }
    }
}

#[cfg(windows)]
fn stop_msg_thread(h: MsgThreadHandle, msg: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
    h.stop.store(true, Ordering::SeqCst);
    unsafe {
        let _ = PostThreadMessageW(h.tid, WM_QUIT, 0, 0);
    }
    let _ = h.join.join();
    tracing::info!("{msg}");
}

#[cfg(windows)]
fn run_process_watcher(
    engine: Arc<RgbEngine>,
    stop: Arc<AtomicBool>,
    wake: Arc<(Mutex<bool>, Condvar)>,
) {
    use std::time::Duration;

    let mut active_match: Option<(String, String)> = None;
    let mut previous_profile: Option<String> = None;
    let mut was_fullscreen: Option<bool> = None;

    while !stop.load(Ordering::SeqCst) {
        if engine.process_auto_switch_enabled() {
            let rules = engine.process_rules();
            if !rules.is_empty() {
            let procs = list_process_names_lower();
            let hit = rules.iter().find(|r| {
                let target = r.process.to_lowercase();
                procs.iter().any(|p| p == &target)
            });

            match (hit, &active_match) {
                (Some(rule), None) => {
                    previous_profile = engine.active_profile();
                    let en = format!("Auto-switch: {}", rule.process);
                    let tr = format!("Otomatik geçiş: {}", rule.process);
                    if engine.apply_profile_with_source(&rule.profile, Some(&en), Some(&tr)) {
                        active_match = Some((rule.process.clone(), rule.profile.clone()));
                    }
                }
                (Some(rule), Some((cur_proc, _))) if !cur_proc.eq_ignore_ascii_case(&rule.process) => {
                    let en = format!("Auto-switch: {}", rule.process);
                    let tr = format!("Otomatik geçiş: {}", rule.process);
                    if engine.apply_profile_with_source(&rule.profile, Some(&en), Some(&tr)) {
                        active_match = Some((rule.process.clone(), rule.profile.clone()));
                    }
                }
                (None, Some((old_proc, _))) => {
                    let old_name = old_proc.clone();
                    active_match = None;
                    if let Some(prev) = previous_profile.take() {
                        let en = format!("Process exited: {old_name}");
                        let tr = format!("Uygulama kapandı: {old_name}");
                        engine.apply_profile_with_source(&prev, Some(&en), Some(&tr));
                    }
                }
                _ => {}
            }
            }
        }

        if engine.fullscreen_polling_boost_enabled() {
            let is_fs = rgb_core::win_os::is_foreground_fullscreen();
            if was_fullscreen != Some(is_fs) {
                was_fullscreen = Some(is_fs);
                let target_hz = if is_fs {
                    engine.fullscreen_polling_hz()
                } else {
                    engine.desktop_polling_hz()
                };
                let eng_poll = Arc::clone(&engine);
                let n = eng_poll.apply_polling_rate_to_all(target_hz);
                if n > 0 {
                    engine.record_history(
                        "automation",
                        format!("Polling rate -> {target_hz} Hz ({} device(s))", n),
                        format!("Polling hızı -> {target_hz} Hz ({n} cihaz)"),
                    );
                }
            }
        } else if was_fullscreen == Some(true) {
            was_fullscreen = Some(false);
            let desktop_hz = engine.desktop_polling_hz();
            let _ = engine.apply_polling_rate_to_all(desktop_hz);
        }

        let (lk, cv) = &*wake;
        let guard = lk.lock().unwrap();
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let _ = cv.wait_timeout(guard, Duration::from_secs(3));
    }
}

#[cfg(windows)]
fn parse_hotkey_mods(mods_str: &str) -> u32 {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
    };
    let mut flags = MOD_NOREPEAT;
    for part in mods_str.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => flags |= MOD_CONTROL,
            "alt" => flags |= MOD_ALT,
            "shift" => flags |= MOD_SHIFT,
            "win" | "super" => flags |= MOD_WIN,
            _ => {}
        }
    }
    if flags == MOD_NOREPEAT {
        flags |= MOD_CONTROL | MOD_ALT | MOD_SHIFT;
    }
    flags
}

#[cfg(windows)]
fn parse_hotkey_vk(key_str: &str) -> Option<u32> {
    let k = key_str.trim().to_ascii_uppercase();
    if k.len() == 1 {
        let b = k.as_bytes()[0];
        if b.is_ascii_digit() || b.is_ascii_uppercase() {
            return Some(b as u32);
        }
    }
    if let Some(num) = k.strip_prefix('F').and_then(|s| s.parse::<u32>().ok()) {
        if (1..=12).contains(&num) {
            return Some(0x70 + (num - 1));
        }
    }
    None
}

#[cfg(windows)]
fn spawn_hotkey_thread(engine: Arc<RgbEngine>) -> Option<MsgThreadHandle> {
    use std::sync::mpsc;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    let stop = Arc::new(AtomicBool::new(false));
    let stop_t = Arc::clone(&stop);
    let (tx, rx) = mpsc::sync_channel::<u32>(1);
    let configured = engine.hotkeys();

    let join = std::thread::Builder::new()
        .name("rgb4all-hotkeys".into())
        .spawn(move || {
            let tid = unsafe { GetCurrentThreadId() };
            let _ = tx.send(tid);

            let mut bindings: Vec<(i32, String, String)> = Vec::new();
            let mut registered = Vec::new();
            for (idx, hb) in configured.iter().enumerate() {
                let Some(vk) = parse_hotkey_vk(&hb.key) else {
                    tracing::warn!("Unsupported hotkey key '{}' for '{}'", hb.key, hb.action);
                    continue;
                };
                let mods = parse_hotkey_mods(&hb.mods);
                let id = (idx as i32) + 1;
                let chord = format!("{}+{}", hb.mods, hb.key);
                let ok = unsafe { RegisterHotKey(std::ptr::null_mut(), id, mods, vk) };
                if ok != 0 {
                    registered.push(id);
                    bindings.push((id, chord, hb.action.clone()));
                } else {
                    tracing::warn!("RegisterHotKey failed for {} ({})", chord, hb.action);
                }
            }
            tracing::info!("Global hotkeys listener started ({} chord(s) registered)", registered.len());

            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                while !stop_t.load(Ordering::SeqCst)
                    && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0
                {
                    if msg.message == WM_HOTKEY {
                        let id = msg.wParam as i32;
                        if let Some((_, chord, action)) = bindings.iter().find(|b| b.0 == id) {
                            if action == "TOGGLE_POWER" {
                                let next = !engine.master_power();
                                let en = if next {
                                    format!("Power ON (hotkey {chord})")
                                } else {
                                    format!("Power OFF (hotkey {chord})")
                                };
                                let tr = if next {
                                    format!("Güç açıldı (kısayol {chord})")
                                } else {
                                    format!("Güç kapatıldı (kısayol {chord})")
                                };
                                engine.set_master_power_with_note(next, Some(&en), Some(&tr));
                            } else {
                                let en = format!("hotkey {chord}");
                                let tr = format!("kısayol {chord}");
                                engine.apply_profile_with_source(action, Some(&en), Some(&tr));
                            }
                        }
                    }
                }
                for id in registered {
                    let _ = UnregisterHotKey(std::ptr::null_mut(), id);
                }
            }
        })
        .ok()?;

    let tid = rx.recv().ok()?;
    Some(MsgThreadHandle { tid, stop, join })
}

#[cfg(windows)]
static LOCK_ENGINE: Mutex<Option<Arc<RgbEngine>>> = Mutex::new(None);
#[cfg(windows)]
static WAS_POWER_ON: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
unsafe extern "system" fn power_lock_wndproc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, WM_POWERBROADCAST,
        WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
    };
    const PBT_APMRESUMESUSPEND: u32 = 7;

    if msg == WM_WTSSESSION_CHANGE {
        let evt = wparam as u32;
        if let Some(eng) = LOCK_ENGINE.lock().ok().and_then(|g| g.clone()) {
            if evt == WTS_SESSION_LOCK {
                let on = eng.master_power();
                WAS_POWER_ON.store(on, Ordering::SeqCst);
                if on {
                    eng.set_master_power_with_note(
                        false,
                        Some("Screen locked (Win+L) — auto blackout"),
                        Some("Ekran kilitlendi (Win+L) — otomatik karartıldı"),
                    );
                }
            } else if evt == WTS_SESSION_UNLOCK && WAS_POWER_ON.swap(false, Ordering::SeqCst) {
                eng.set_master_power_with_note(
                    true,
                    Some("Screen unlocked — RGB restored"),
                    Some("Ekran kilidi açıldı — RGB geri yüklendi"),
                );
            }
        }
        return 0;
    }

    if msg == WM_POWERBROADCAST {
        let evt = wparam as u32;
        if let Some(eng) = LOCK_ENGINE.lock().ok().and_then(|g| g.clone()) {
            if evt == PBT_APMSUSPEND {
                let on = eng.master_power();
                WAS_POWER_ON.store(on, Ordering::SeqCst);
                if on {
                    eng.set_master_power_with_note(
                        false,
                        Some("System sleep — auto blackout"),
                        Some("Sistem uykuya geçti — otomatik karartıldı"),
                    );
                }
            } else if (evt == PBT_APMRESUMEAUTOMATIC || evt == PBT_APMRESUMESUSPEND)
                && WAS_POWER_ON.swap(false, Ordering::SeqCst)
            {
                eng.set_master_power_with_note(
                    true,
                    Some("System resumed — RGB restored"),
                    Some("Sistem uyandı — RGB geri yüklendi"),
                );
            }
        }
        return 1;
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(windows)]
fn spawn_power_lock_thread(engine: Arc<RgbEngine>) -> Option<MsgThreadHandle> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::mpsc;
    use windows_sys::Win32::System::RemoteDesktop::{
        WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, HWND_MESSAGE, MSG, WNDCLASSW,
    };
    const NOTIFY_FOR_THIS_SESSION: u32 = 0;

    *LOCK_ENGINE.lock().unwrap() = Some(engine);
    let stop = Arc::new(AtomicBool::new(false));
    let stop_t = Arc::clone(&stop);
    let (tx, rx) = mpsc::sync_channel::<u32>(1);

    let join = std::thread::Builder::new()
        .name("rgb4all-power-lock".into())
        .spawn(move || {
            let tid = unsafe { GetCurrentThreadId() };
            let _ = tx.send(tid);

            let class_name: Vec<u16> = OsStr::new("rgb4all_power_lock_cls")
                .encode_wide()
                .chain(Some(0))
                .collect();
            unsafe {
                let mut wc: WNDCLASSW = std::mem::zeroed();
                wc.lpfnWndProc = Some(power_lock_wndproc);
                wc.lpszClassName = class_name.as_ptr();
                let _ = RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    tracing::warn!("Failed to create power/lock listener window");
                    return;
                }
                let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
                tracing::info!("Lock/sleep blackout listener started");

                let mut msg: MSG = std::mem::zeroed();
                while !stop_t.load(Ordering::SeqCst)
                    && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0
                {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                let _ = WTSUnRegisterSessionNotification(hwnd);
                let _ = DestroyWindow(hwnd);
                *LOCK_ENGINE.lock().unwrap() = None;
            }
        })
        .ok()?;

    let tid = rx.recv().ok()?;
    Some(MsgThreadHandle { tid, stop, join })
}

#[cfg(not(windows))]
pub struct AutomationManager;

#[cfg(not(windows))]
impl AutomationManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self)
    }

    pub fn sync(&self, _engine: &Arc<RgbEngine>) {}

    pub fn reload_hotkeys(&self, _engine: &Arc<RgbEngine>) {}
}
