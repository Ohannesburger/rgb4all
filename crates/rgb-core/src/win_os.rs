use anyhow::Result;
use std::path::{Path, PathBuf};

/// Wait for a specific process ID to terminate using Win32 `OpenProcess(SYNCHRONIZE)` + `WaitForSingleObject`.
pub fn wait_for_pid_exit(pid: u32, timeout_ms: u32) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

        const SYNCHRONIZE: u32 = 0x0010_0000;
        if pid == 0 || pid == std::process::id() {
            return;
        }
        unsafe {
            let h = OpenProcess(SYNCHRONIZE, 0, pid);
            if !h.is_null() {
                let _ = WaitForSingleObject(h, timeout_ms);
                CloseHandle(h);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(350));
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, timeout_ms);
    }
}

/// Handle global `--wait-pid <PID>` and optional deferred `--cleanup-dir <path>` / `--cleanup-file <path>` flags.
/// Returns `true` if a cleanup action ran and the caller should exit immediately.
pub fn run_cleanup_if_requested(args: &[String]) -> bool {
    let mut wait_pid: Option<u32> = None;
    let mut cleanup_dir: Option<PathBuf> = None;
    let mut cleanup_file: Option<PathBuf> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--wait-pid" => {
                if let Some(v) = args.get(i + 1) {
                    wait_pid = v.parse::<u32>().ok();
                    i += 1;
                }
            }
            "--cleanup-dir" => {
                if let Some(v) = args.get(i + 1) {
                    cleanup_dir = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            "--cleanup-file" => {
                if let Some(v) = args.get(i + 1) {
                    cleanup_file = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(pid) = wait_pid {
        let timeout = if cleanup_dir.is_some() || cleanup_file.is_some() {
            60_000
        } else {
            10_000
        };
        wait_for_pid_exit(pid, timeout);
    }

    if let Some(dir) = cleanup_dir {
        for _ in 0..25 {
            if !dir.exists() || std::fs::remove_dir_all(&dir).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        return true;
    }

    if let Some(file) = cleanup_file {
        for _ in 0..25 {
            if !file.exists() || std::fs::remove_file(&file).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        return true;
    }

    false
}

/// Returns `true` if any other `rgb4all.exe` or `rgb4all-ui.exe` process is currently running.
pub fn is_rgb4all_running() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };

        let my_pid = std::process::id();
        let mut found = false;
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap.is_null() {
                return false;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let pid = entry.th32ProcessID;
                    if pid != my_pid && pid != 0 {
                        let end = entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len());
                        let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                        if name.eq_ignore_ascii_case("rgb4all.exe")
                            || name.eq_ignore_ascii_case("rgb4all-ui.exe")
                        {
                            found = true;
                            break;
                        }
                    }
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        found
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Enforce strict single-instance for the desktop UI across all launch modes.
/// If another UI instance already holds the lock, restores and focuses its window.
pub fn acquire_single_ui_lock_or_focus() -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::null;
        use std::sync::atomic::{AtomicPtr, Ordering};
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;

        static UI_MUTEX: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

        let mutex_name: Vec<u16> = OsStr::new("Local\\rgb4all_ui_single_instance_mutex")
            .encode_wide()
            .chain(Some(0))
            .collect();
        unsafe {
            let handle = CreateMutexW(null(), 0, mutex_name.as_ptr());
            if !handle.is_null() {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    let _ = focus_existing_rgb4all_window();
                    return false;
                }
                UI_MUTEX.store(handle, Ordering::SeqCst);
            }
        }
        true
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Restore and focus an existing `rgb4all` desktop UI window (including minimized frameless Tauri windows).
pub fn focus_existing_rgb4all_window() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, HWND};
        use windows_sys::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, BringWindowToTop, EnumWindows, GetWindowTextW,
            GetWindowThreadProcessId, IsIconic, PostMessageW, SetForegroundWindow, ShowWindow,
            SC_RESTORE, SW_RESTORE, SW_SHOW, WM_SYSCOMMAND,
        };

        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: isize) -> i32 {
            let mut title_buf = [0u16; 256];
            let tlen = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
            if tlen <= 0 {
                return 1;
            }
            let title = String::from_utf16_lossy(&title_buf[..tlen as usize]).to_ascii_lowercase();
            if title != "rgb4all" && !title.starts_with("rgb4all v") {
                return 1;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let my_pid = std::process::id();
            if pid == 0 || pid == my_pid {
                return 1;
            }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return 1;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(h);
            if ok != 0 {
                let path = String::from_utf16_lossy(&buf[..len as usize]);
                let file = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if file == "rgb4all.exe" || file == "rgb4all-ui.exe" {
                    AllowSetForegroundWindow(pid);
                    if IsIconic(hwnd) != 0 {
                        PostMessageW(hwnd, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
                        ShowWindow(hwnd, SW_RESTORE);
                    } else {
                        ShowWindow(hwnd, SW_SHOW);
                    }
                    BringWindowToTop(hwnd);
                    SetForegroundWindow(hwnd);
                    if lparam != 0 {
                        *(lparam as *mut bool) = true;
                    }
                    return 0;
                }
            }
            1
        }

        let mut found = false;
        unsafe {
            EnumWindows(Some(enum_cb), &mut found as *mut bool as isize);
        }
        found
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Check whether `dir` is writable by the current process (e.g., to decide if UAC elevation is needed).
pub fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".rgb4all-write-test-{}", std::process::id()));
    match std::fs::write(&probe, b"ok") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Gracefully close all other `rgb4all.exe` / `rgb4all-ui.exe` windows via `WM_CLOSE`,
/// then terminate any lingering UI/helper processes (never terminates the calling process).
pub fn close_all_rgb4all_ui_and_helpers() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, HWND};
        use windows_sys::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
        };

        unsafe extern "system" fn enum_cb(hwnd: HWND, _lparam: isize) -> i32 {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let my_pid = std::process::id();
            if pid == 0 || pid == my_pid {
                return 1;
            }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return 1;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(h);
            if ok != 0 {
                let path = String::from_utf16_lossy(&buf[..len as usize]);
                let file = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if file == "rgb4all.exe" || file == "rgb4all-ui.exe" {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
            }
            1
        }

        unsafe {
            EnumWindows(Some(enum_cb), 0);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        let _ = terminate_rgb4all_processes(None, true);
    }
}

/// Sweep stale temporary uninstaller/cleanup executables and schedule `cur_temp_exe`
/// for deletion on next Windows reboot via `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`.
pub fn schedule_delete_on_reboot_or_temp_sweep(cur_temp_exe: &Path) {
    let temp_dir = std::env::temp_dir();
    if let Ok(entries) = std::fs::read_dir(&temp_dir) {
        let cur_name = cur_temp_exe
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                if (name.starts_with("rgb4all-uninstaller-") || name.starts_with("rgb4all-cleanup-"))
                    && name.ends_with(".exe")
                    && !name.eq_ignore_ascii_case(cur_name)
                {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::null;
        use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_DELAY_UNTIL_REBOOT};
        let w: Vec<u16> = cur_temp_exe.as_os_str().encode_wide().chain(Some(0)).collect();
        unsafe {
            let _ = MoveFileExW(w.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }
}

/// If rgb4all was installed via MSI (`HKLM\...\Uninstall\{GUID}`), silently unregister it with `msiexec /x`.
pub fn uninstall_msi_product_if_registered() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        for root in [
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            let Ok(out) = std::process::Command::new("reg")
                .args(["query", root, "/s", "/f", "rgb4all", "/v", "DisplayName", "/d"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            else {
                continue;
            };
            let txt = String::from_utf8_lossy(&out.stdout);
            let mut current_key: Option<String> = None;
            for line in txt.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("HKEY_") {
                    current_key = Some(trimmed.to_string());
                } else if let Some(ref key) = current_key {
                    let is_exact_rgb4all = trimmed.contains("DisplayName")
                        && trimmed
                            .rsplit_once("REG_SZ")
                            .is_some_and(|(_, v)| v.trim().eq_ignore_ascii_case("rgb4all"));
                    if is_exact_rgb4all {
                        if let Some(sub) = key.rsplit('\\').next() {
                            if sub.starts_with('{') && sub.ends_with('}') {
                                let _ = std::process::Command::new("msiexec.exe")
                                    .args(["/x", sub, "/qn", "/norestart"])
                                    .creation_flags(CREATE_NO_WINDOW)
                                    .output();
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Terminate running `rgb4all.exe` (and optionally `rgb4all-ui.exe`) processes via Win32 ToolHelp.
/// Never terminates the calling process.
pub fn terminate_rgb4all_processes(only_in_dir: Option<&Path>, include_ui: bool) -> usize {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows_sys::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        };

        let my_pid = std::process::id();
        let target_norm = only_in_dir.map(|d| {
            std::fs::canonicalize(d)
                .unwrap_or_else(|_| d.to_path_buf())
                .display()
                .to_string()
                .trim_start_matches(r"\\?\")
                .trim_end_matches('\\')
                .to_ascii_lowercase()
        });

        let mut killed = 0usize;
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap.is_null() {
                return 0;
            }

            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let pid = entry.th32ProcessID;
                    if pid != my_pid && pid != 0 {
                        let end = entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len());
                        let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                        let matches_name = name.eq_ignore_ascii_case("rgb4all.exe")
                            || (include_ui && name.eq_ignore_ascii_case("rgb4all-ui.exe"));

                        if matches_name {
                            let h = OpenProcess(
                                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                                0,
                                pid,
                            );
                            if !h.is_null() {
                                let mut should_kill = true;
                                if let Some(ref prefix) = target_norm {
                                    let mut buf = [0u16; 1024];
                                    let mut len = buf.len() as u32;
                                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len)
                                        != 0
                                    {
                                        let proc_path = String::from_utf16_lossy(&buf[..len as usize])
                                            .trim_start_matches(r"\\?\")
                                            .to_ascii_lowercase();
                                        let prefix_sep = format!("{prefix}\\");
                                        should_kill = proc_path.starts_with(&prefix_sep)
                                            || proc_path == *prefix;
                                    } else {
                                        should_kill = false;
                                    }
                                }
                                if should_kill && TerminateProcess(h, 0) != 0 {
                                    let _ = WaitForSingleObject(h, 3000);
                                    killed += 1;
                                }
                                CloseHandle(h);
                            }
                        }
                    }

                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        killed
    }
    #[cfg(not(windows))]
    {
        let _ = (only_in_dir, include_ui);
        0
    }
}

/// Spawn a detached temp copy of the current executable to remove `target` after this process exits.
/// Eliminates `cmd.exe /C ping ... & rmdir` heuristics.
pub fn spawn_deferred_cleanup(target: &Path, is_dir: bool) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let cur = std::env::current_exe()?;
        let pid = std::process::id();
        let helper = std::env::temp_dir().join(format!("rgb4all-cleanup-{pid}.exe"));
        std::fs::copy(&cur, &helper)?;

        let flag = if is_dir {
            "--cleanup-dir"
        } else {
            "--cleanup-file"
        };
        std::process::Command::new(&helper)
            .args([
                "--wait-pid",
                &pid.to_string(),
                flag,
                &target.display().to_string(),
            ])
            .creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (target, is_dir);
        Ok(())
    }
}

/// Create a Windows `.lnk` shortcut directly via COM `IShellLinkW` + `IPersistFile` (zero PowerShell).
pub fn create_shell_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    args: &str,
    work_dir: &Path,
    icon_exe: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        use anyhow::bail;
        use std::ffi::{c_void, OsStr};
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        struct Guid {
            data1: u32,
            data2: u16,
            data3: u16,
            data4: [u8; 8],
        }

        const CLSID_SHELL_LINK: Guid = Guid {
            data1: 0x0002_1401,
            data2: 0x0000,
            data3: 0x0000,
            data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
        };
        const IID_ISHELL_LINK_W: Guid = Guid {
            data1: 0x0002_14F9,
            data2: 0x0000,
            data3: 0x0000,
            data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
        };
        const IID_IPERSIST_FILE: Guid = Guid {
            data1: 0x0000_010B,
            data2: 0x0000,
            data3: 0x0000,
            data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
        };

        const COINIT_APARTMENTTHREADED: u32 = 0x2;
        const CLSCTX_INPROC_SERVER: u32 = 0x1;
        const S_OK: i32 = 0;
        const S_FALSE: i32 = 1;
        const RPC_E_CHANGED_MODE: i32 = -2147417850; // 0x80010106

        #[repr(C)]
        struct IShellLinkWVtbl {
            query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
            add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            get_path: *const c_void,
            get_id_list: *const c_void,
            set_id_list: *const c_void,
            get_description: *const c_void,
            set_description: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
            get_working_directory: *const c_void,
            set_working_directory: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
            get_arguments: *const c_void,
            set_arguments: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
            get_hotkey: *const c_void,
            set_hotkey: *const c_void,
            get_show_cmd: *const c_void,
            set_show_cmd: *const c_void,
            get_icon_location: *const c_void,
            set_icon_location: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32,
            set_relative_path: *const c_void,
            resolve: *const c_void,
            set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
        }

        #[repr(C)]
        struct IPersistFileVtbl {
            query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
            add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            get_class_id: *const c_void,
            is_dirty: *const c_void,
            load: *const c_void,
            save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32,
            save_completed: *const c_void,
            get_cur_file: *const c_void,
        }

        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(pv_reserved: *const c_void, dw_co_init: u32) -> i32;
            fn CoCreateInstance(
                rclsid: *const Guid,
                p_unk_outer: *mut c_void,
                dw_cls_context: u32,
                riid: *const Guid,
                ppv: *mut *mut c_void,
            ) -> i32;
            fn CoUninitialize();
        }

        if let Some(parent) = lnk_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let wide = |s: &OsStr| -> Vec<u16> { s.encode_wide().chain(Some(0)).collect() };
        let lnk_w = wide(lnk_path.as_os_str());
        let exe_w = wide(target_exe.as_os_str());
        let args_w = wide(OsStr::new(args));
        let work_w = wide(work_dir.as_os_str());
        let icon_w = wide(icon_exe.as_os_str());

        unsafe {
            let co_hr = CoInitializeEx(null(), COINIT_APARTMENTTHREADED);
            let should_uninit = co_hr == S_OK || co_hr == S_FALSE;
            if co_hr < 0 && co_hr != RPC_E_CHANGED_MODE {
                bail!("CoInitializeEx failed: 0x{:08X}", co_hr as u32);
            }

            let mut link_ptr: *mut c_void = null_mut();
            let hr = CoCreateInstance(
                &CLSID_SHELL_LINK,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ISHELL_LINK_W,
                &mut link_ptr,
            );
            if hr < 0 || link_ptr.is_null() {
                if should_uninit {
                    CoUninitialize();
                }
                bail!("CoCreateInstance(ShellLink) failed: 0x{:08X}", hr as u32);
            }

            let vtbl = *(link_ptr as *const *const IShellLinkWVtbl);
            let _ = ((*vtbl).set_path)(link_ptr, exe_w.as_ptr());
            let _ = ((*vtbl).set_arguments)(link_ptr, args_w.as_ptr());
            let _ = ((*vtbl).set_working_directory)(link_ptr, work_w.as_ptr());
            let _ = ((*vtbl).set_icon_location)(link_ptr, icon_w.as_ptr(), 0);

            let mut pf_ptr: *mut c_void = null_mut();
            let qi_hr = ((*vtbl).query_interface)(link_ptr, &IID_IPERSIST_FILE, &mut pf_ptr);
            let save_hr = if qi_hr >= 0 && !pf_ptr.is_null() {
                let pf_vtbl = *(pf_ptr as *const *const IPersistFileVtbl);
                let shr = ((*pf_vtbl).save)(pf_ptr, lnk_w.as_ptr(), 1);
                ((*pf_vtbl).release)(pf_ptr);
                shr
            } else {
                qi_hr
            };

            ((*vtbl).release)(link_ptr);
            if should_uninit {
                CoUninitialize();
            }

            if save_hr < 0 {
                bail!("IPersistFile::Save failed: 0x{:08X}", save_hr as u32);
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (lnk_path, target_exe, args, work_dir, icon_exe);
        Ok(())
    }
}

/// Open a native Windows folder selection dialog (`SHBrowseForFolderW`).
pub fn browse_for_folder(title: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::ffi::{c_void, OsStr};
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        struct BrowseInfoW {
            hwnd_owner: *mut c_void,
            pidl_root: *const c_void,
            psz_display_name: *mut u16,
            lpsz_title: *const u16,
            ul_flags: u32,
            lpfn: *const c_void,
            lparam: isize,
            i_image: i32,
        }

        const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
        const BIF_NEWDIALOGSTYLE: u32 = 0x0040;
        const COINIT_APARTMENTTHREADED: u32 = 0x2;

        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(pv_reserved: *const c_void, dw_co_init: u32) -> i32;
            fn CoTaskMemFree(pv: *const c_void);
            fn CoUninitialize();
        }
        #[link(name = "shell32")]
        extern "system" {
            fn SHBrowseForFolderW(lpbi: *mut BrowseInfoW) -> *mut c_void;
            fn SHGetPathFromIDListW(pidl: *const c_void, psz_path: *mut u16) -> i32;
        }

        let title_w: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
        let mut display_buf = [0u16; 260];
        let mut path_buf = [0u16; 1024];

        unsafe {
            let co_hr = CoInitializeEx(null(), COINIT_APARTMENTTHREADED);
            let should_uninit = co_hr == 0 || co_hr == 1;

            let mut bi = BrowseInfoW {
                hwnd_owner: null_mut(),
                pidl_root: null(),
                psz_display_name: display_buf.as_mut_ptr(),
                lpsz_title: title_w.as_ptr(),
                ul_flags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
                lpfn: null(),
                lparam: 0,
                i_image: 0,
            };

            let pidl = SHBrowseForFolderW(&mut bi);
            let result = if !pidl.is_null() {
                let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
                CoTaskMemFree(pidl);
                if ok != 0 {
                    let end = path_buf
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(path_buf.len());
                    if end > 0 {
                        Some(PathBuf::from(String::from_utf16_lossy(&path_buf[..end])))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            if should_uninit {
                CoUninitialize();
            }
            result
        }
    }
    #[cfg(not(windows))]
    {
        let _ = title;
        None
    }
}

/// Read UTF-8 text from the Windows clipboard (`CF_UNICODETEXT`), normalizing `\r\n` to `\n`.
pub fn read_clipboard_text() -> Option<String> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        const CF_UNICODETEXT: u32 = 13;

        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd_new_owner: *mut c_void) -> i32;
            fn CloseClipboard() -> i32;
            fn GetClipboardData(format: u32) -> *mut c_void;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalLock(hmem: *mut c_void) -> *mut c_void;
            fn GlobalUnlock(hmem: *mut c_void) -> i32;
        }

        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT);
            let out = if !h.is_null() {
                let ptr = GlobalLock(h) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    while *ptr.add(len) != 0 && len < 4 * 1024 * 1024 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(ptr, len);
                    let txt = String::from_utf16_lossy(slice).replace("\r\n", "\n");
                    GlobalUnlock(h);
                    Some(txt)
                } else {
                    None
                }
            } else {
                None
            };
            CloseClipboard();
            out
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Write UTF-16 text to the Windows clipboard (used for global Ctrl+C / Ctrl+X across all panels).
pub fn write_clipboard_text(text: &str) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        const CF_UNICODETEXT: u32 = 13;
        const GMEM_MOVEABLE: u32 = 0x0002;

        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd_new_owner: *mut c_void) -> i32;
            fn EmptyClipboard() -> i32;
            fn SetClipboardData(format: u32, hmem: *mut c_void) -> *mut c_void;
            fn CloseClipboard() -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
            fn GlobalLock(hmem: *mut c_void) -> *mut c_void;
            fn GlobalUnlock(hmem: *mut c_void) -> i32;
            fn GlobalFree(hmem: *mut c_void) -> *mut c_void;
        }

        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = wide.len() * std::mem::size_of::<u16>();
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return false;
            }
            let _ = EmptyClipboard();
            let h = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if h.is_null() {
                CloseClipboard();
                return false;
            }
            let ptr = GlobalLock(h) as *mut u16;
            if ptr.is_null() {
                GlobalFree(h);
                CloseClipboard();
                return false;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            GlobalUnlock(h);
            let ok = !SetClipboardData(CF_UNICODETEXT, h).is_null();
            if !ok {
                GlobalFree(h);
            }
            CloseClipboard();
            ok
        }
    }
    #[cfg(not(windows))]
    {
        let _ = text;
        false
    }
}

/// Open a native Windows file dialog (`GetOpenFileNameW`) filtered to `.json` files.
pub fn browse_for_json_file(title: &str) -> Option<PathBuf> {
    browse_for_file(title, "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0")
}

/// Open a native Windows file dialog (`GetOpenFileNameW`) filtered to `.exe` executables.
pub fn browse_for_exe_file(title: &str) -> Option<PathBuf> {
    browse_for_file(title, "Executables (*.exe)\0*.exe\0All Files (*.*)\0*.*\0\0")
}

fn browse_for_file(title: &str, filter_spec: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::ffi::{c_void, OsStr};
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        struct OpenFileNameW {
            l_struct_size: u32,
            hwnd_owner: *mut c_void,
            h_instance: *mut c_void,
            lpstr_filter: *const u16,
            lpstr_custom_filter: *mut u16,
            n_max_cust_filter: u32,
            n_filter_index: u32,
            lpstr_file: *mut u16,
            n_max_file: u32,
            lpstr_file_title: *mut u16,
            n_max_file_title: u32,
            lpstr_initial_dir: *const u16,
            lpstr_title: *const u16,
            flags: u32,
            n_file_offset: u16,
            n_file_extension: u16,
            lpstr_def_ext: *const u16,
            l_cust_data: isize,
            lpfn_hook: *const c_void,
            lp_template_name: *const u16,
            pv_reserved: *mut c_void,
            dw_reserved: u32,
            flags_ex: u32,
        }

        #[link(name = "comdlg32")]
        extern "system" {
            fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
        }

        const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
        const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
        const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
        const OFN_EXPLORER: u32 = 0x0008_0000;

        let filter: Vec<u16> = OsStr::new(filter_spec)
            .encode_wide()
            .collect();
        let title_w: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
        let mut file_buf = vec![0u16; 1024];

        unsafe {
            let mut ofn = OpenFileNameW {
                l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
                hwnd_owner: null_mut(),
                h_instance: null_mut(),
                lpstr_filter: filter.as_ptr(),
                lpstr_custom_filter: null_mut(),
                n_max_cust_filter: 0,
                n_filter_index: 1,
                lpstr_file: file_buf.as_mut_ptr(),
                n_max_file: file_buf.len() as u32,
                lpstr_file_title: null_mut(),
                n_max_file_title: 0,
                lpstr_initial_dir: null(),
                lpstr_title: title_w.as_ptr(),
                flags: OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
                n_file_offset: 0,
                n_file_extension: 0,
                lpstr_def_ext: null(),
                l_cust_data: 0,
                lpfn_hook: null(),
                lp_template_name: null(),
                pv_reserved: null_mut(),
                dw_reserved: 0,
                flags_ex: 0,
            };
            if GetOpenFileNameW(&mut ofn) != 0 {
                let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
                if end > 0 {
                    return Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])));
                }
            }
            None
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (title, filter_spec);
        None
    }
}

/// Update `DisplayVersion` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rgb4all` if present.
pub fn update_uninstall_display_version(version_tag: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rgb4all";

        let ver = version_tag.trim().trim_start_matches(['v', 'V']);
        if ver.is_empty() {
            return;
        }
        let exists = std::process::Command::new("reg")
            .args(["query", KEY])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if exists {
            let _ = std::process::Command::new("reg")
                .args(["add", KEY, "/v", "DisplayVersion", "/t", "REG_SZ", "/d", ver, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    }
    #[cfg(not(windows))]
    {
        let _ = version_tag;
    }
}

/// Read system physical RAM details `(used_gb, total_gb, used_pct)` using Win32 `GlobalMemoryStatusEx`.
pub fn read_ram_details() -> Option<(f32, f32, f32)> {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct MemoryStatusEx {
            dw_length: u32,
            dw_memory_load: u32,
            ull_total_phys: u64,
            ull_avail_phys: u64,
            ull_total_page_file: u64,
            ull_avail_page_file: u64,
            ull_total_virtual: u64,
            ull_avail_virtual: u64,
            ull_avail_extended_virtual: u64,
        }
        extern "system" {
            fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
        }
        let mut status = MemoryStatusEx {
            dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
            dw_memory_load: 0,
            ull_total_phys: 0,
            ull_avail_phys: 0,
            ull_total_page_file: 0,
            ull_avail_page_file: 0,
            ull_total_virtual: 0,
            ull_avail_virtual: 0,
            ull_avail_extended_virtual: 0,
        };
        let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
        if ok != 0 && status.ull_total_phys > 0 {
            let total_gb = status.ull_total_phys as f64 / (1024.0 * 1024.0 * 1024.0);
            let avail_gb = status.ull_avail_phys as f64 / (1024.0 * 1024.0 * 1024.0);
            let used_gb = (total_gb - avail_gb).max(0.0);
            return Some((
                used_gb as f32,
                total_gb as f32,
                status.dw_memory_load.min(100) as f32,
            ));
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read system physical RAM utilization (0.0..=100.0) using Win32 `GlobalMemoryStatusEx`.
pub fn read_ram_usage_pct() -> Option<f32> {
    read_ram_details().map(|(_, _, pct)| pct)
}

/// Read system drive (`C:\`) disk usage `(used_gb, total_gb, used_pct)` via `GetDiskFreeSpaceExW`.
pub fn read_system_disk_usage() -> Option<(f32, f32, f32)> {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetDiskFreeSpaceExW(
                lp_directory_name: *const u16,
                lp_free_bytes_available_to_caller: *mut u64,
                lp_total_number_of_bytes: *mut u64,
                lp_total_number_of_free_bytes: *mut u64,
            ) -> i32;
        }
        let path_w: [u16; 4] = [b'C' as u16, b':' as u16, b'\\' as u16, 0];
        let mut avail = 0u64;
        let mut total = 0u64;
        let mut free = 0u64;
        let ok = unsafe { GetDiskFreeSpaceExW(path_w.as_ptr(), &mut avail, &mut total, &mut free) };
        if ok != 0 && total > 0 {
            let total_gb = total as f64 / (1024.0 * 1024.0 * 1024.0);
            let free_gb = free as f64 / (1024.0 * 1024.0 * 1024.0);
            let used_gb = (total_gb - free_gb).max(0.0);
            let used_pct = ((used_gb / total_gb) * 100.0).clamp(0.0, 100.0);
            return Some((used_gb as f32, total_gb as f32, used_pct as f32));
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read live system network throughput `(download_kbps, upload_kbps)` via `GetIfTable2` (zero drivers).
pub fn read_system_network_kbps() -> Option<(f32, f32)> {
    #[cfg(windows)]
    {
        use std::sync::{Mutex, OnceLock};
        use std::time::Instant;
        use windows_sys::Win32::NetworkManagement::IpHelper::{
            FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
        };

        static PREV: OnceLock<Mutex<Option<(Instant, u64, u64)>>> = OnceLock::new();

        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let rc = unsafe { GetIfTable2(&mut table_ptr) };
        if rc != 0 || table_ptr.is_null() {
            return None;
        }
        let mut rx_total = 0u64;
        let mut tx_total = 0u64;
        unsafe {
            let count = (*table_ptr).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table_ptr).Table.as_ptr(), count);
            for row in rows {
                // Skip software loopback (24) and tunnel (131); keep operational interfaces (IfOperStatusUp = 1)
                if row.Type == 24 || row.Type == 131 || row.OperStatus != 1 {
                    continue;
                }
                rx_total = rx_total.saturating_add(row.InOctets);
                tx_total = tx_total.saturating_add(row.OutOctets);
            }
            FreeMibTable(table_ptr as *const std::ffi::c_void);
        }

        let now = Instant::now();
        let mutex = PREV.get_or_init(|| Mutex::new(None));
        let mut guard = mutex.lock().ok()?;
        let out = if let Some((prev_t, prev_rx, prev_tx)) = *guard {
            let dt = now.duration_since(prev_t).as_secs_f64();
            if dt > 0.05 && rx_total >= prev_rx && tx_total >= prev_tx {
                let dl_kbps = ((rx_total - prev_rx) as f64 / 1024.0) / dt;
                let ul_kbps = ((tx_total - prev_tx) as f64 / 1024.0) / dt;
                Some((dl_kbps as f32, ul_kbps as f32))
            } else {
                Some((0.0, 0.0))
            }
        } else {
            Some((0.0, 0.0))
        };
        *guard = Some((now, rx_total, tx_total));
        out
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read NVMe/SSD temperature (°C) from `\\.\PhysicalDrive0` via `IOCTL_STORAGE_QUERY_PROPERTY` (zero LHM).
pub fn read_system_disk_temp_c() -> Option<f32> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::Storage::FileSystem::{
            CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        };
        use windows_sys::Win32::System::Ioctl::{
            PropertyStandardQuery, StorageDeviceTemperatureProperty, IOCTL_STORAGE_QUERY_PROPERTY,
            STORAGE_PROPERTY_QUERY, STORAGE_TEMPERATURE_DATA_DESCRIPTOR,
        };
        use windows_sys::Win32::System::IO::DeviceIoControl;

        for idx in 0..4 {
            let path = format!(r"\\.\PhysicalDrive{idx}");
            let wide: Vec<u16> = std::ffi::OsStr::new(&path)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let handle = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                continue;
            }
            let query = STORAGE_PROPERTY_QUERY {
                PropertyId: StorageDeviceTemperatureProperty,
                QueryType: PropertyStandardQuery,
                AdditionalParameters: [0],
            };
            let mut desc: STORAGE_TEMPERATURE_DATA_DESCRIPTOR = unsafe { std::mem::zeroed() };
            let mut bytes = 0u32;
            let ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_STORAGE_QUERY_PROPERTY,
                    &query as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<STORAGE_PROPERTY_QUERY>() as u32,
                    &mut desc as *mut _ as *mut std::ffi::c_void,
                    std::mem::size_of::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>() as u32,
                    &mut bytes,
                    std::ptr::null_mut(),
                )
            };
            unsafe {
                CloseHandle(handle);
            }
            if ok != 0 && desc.InfoCount > 0 {
                let temp = desc.TemperatureInfo[0].Temperature as f32;
                if temp > 0.0 && temp < 120.0 {
                    return Some(temp);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Detect x86/x86_64 CPU instruction set extensions safely via Rust runtime feature detection.
fn collect_cpu_isa_features() -> serde_json::Value {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        serde_json::json!({
            "sse2": std::arch::is_x86_feature_detected!("sse2"),
            "sse3": std::arch::is_x86_feature_detected!("sse3"),
            "ssse3": std::arch::is_x86_feature_detected!("ssse3"),
            "sse4_1": std::arch::is_x86_feature_detected!("sse4.1"),
            "sse4_2": std::arch::is_x86_feature_detected!("sse4.2"),
            "aes": std::arch::is_x86_feature_detected!("aes"),
            "avx": std::arch::is_x86_feature_detected!("avx"),
            "avx2": std::arch::is_x86_feature_detected!("avx2"),
            "avx512f": std::arch::is_x86_feature_detected!("avx512f"),
            "avx512vnni": std::arch::is_x86_feature_detected!("avx512vnni"),
            "sha": std::arch::is_x86_feature_detected!("sha"),
            "bmi1": std::arch::is_x86_feature_detected!("bmi1"),
            "bmi2": std::arch::is_x86_feature_detected!("bmi2"),
            "f16c": std::arch::is_x86_feature_detected!("f16c"),
            "fma": std::arch::is_x86_feature_detected!("fma"),
            "cmpxchg16b": std::arch::is_x86_feature_detected!("cmpxchg16b"),
        })
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        serde_json::json!({})
    }
}

/// Collect anonymized OS, Steam Survey-style hardware inventory, security, display, audio,
/// storage summary, installed drivers, and installed apps for `User Hardware Report.json` (Zero-PII).
pub fn collect_extended_system_report() -> serde_json::Value {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let tmp_json = std::env::temp_dir().join(format!("rgb4all-ext-diag-{}.json", std::process::id()));
        let tmp_str = tmp_json.display().to_string().replace('\'', "''");
        let ps_script = format!(
            r#"
$ErrorActionPreference = 'SilentlyContinue'
$osObj = $null
try {{
  $o = Get-CimInstance Win32_OperatingSystem | Select-Object -First 1
  if ($o) {{ $osObj = @{{ caption = [string]$o.Caption; version = [string]$o.Version; build = [string]$o.BuildNumber; arch = [string]$o.OSArchitecture }} }}
}} catch {{}}

$hwObj = @{{}}
$secObj = @{{ form_factor = 'Unknown'; touch_input = $false; ntfs = $false; secure_boot = 'Unsupported'; tpm_version = 'Unavailable' }}
$cpuFeat = @{{}}
$dispObj = @{{ gpus = @(); monitor_count = 0; primary_resolution = ''; desktop_resolution = ''; primary_display_size_cm = '' }}
$audioList = @()
$storageObj = @{{ total_space_mb = 0; largest_free_mb = 0; ssd_count = 0; hdd_count = 0; removable_count = 0 }}
$uiLocale = @{{ name = ''; display_name = '' }}

try {{
  $cs = Get-CimInstance Win32_ComputerSystem | Select-Object -First 1
  if ($cs) {{ $hwObj.system = @{{ manufacturer = [string]$cs.Manufacturer; model = [string]$cs.Model; total_ram_bytes = [uint64]$cs.TotalPhysicalMemory }} }}
  $b = Get-CimInstance Win32_BIOS | Select-Object -First 1
  if ($b) {{ $hwObj.bios = @{{ manufacturer = [string]$b.Manufacturer; version = [string]$b.SMBIOSBIOSVersion }} }}
  $c = Get-CimInstance Win32_Processor | Select-Object -First 1
  if ($c) {{
    $hwObj.cpu = @{{ name = [string]$c.Name; cores = [int]$c.NumberOfCores; threads = [int]$c.NumberOfLogicalProcessors; max_mhz = [int]$c.MaxClockSpeed }}
    $cpuFeat = @{{
      vendor = [string]$c.Manufacturer
      brand = ([string]$c.Name).Trim()
      family = [int]$c.Family
      model_level = [int]$c.Level
      stepping = [int]$c.Revision
      base_mhz = [int]$c.MaxClockSpeed
      physical_cores = [int]$c.NumberOfCores
      logical_cores = [int]$c.NumberOfLogicalProcessors
      hyper_threading = ([int]$c.NumberOfLogicalProcessors -gt [int]$c.NumberOfCores)
    }}
  }}
  $hwObj.gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {{ @{{ name = [string]$_.Name; driver_version = [string]$_.DriverVersion; vram_bytes = [uint64]$_.AdapterRAM }} }})
  $hwObj.memory_modules = @(Get-CimInstance Win32_PhysicalMemory | ForEach-Object {{ @{{ manufacturer = [string]$_.Manufacturer; part_number = ([string]$_.PartNumber).Trim(); capacity_bytes = [uint64]$_.Capacity; speed_mhz = [int]$_.Speed }} }})
  $hwObj.disks = @(Get-CimInstance Win32_DiskDrive | ForEach-Object {{ @{{ model = [string]$_.Model; media_type = [string]$_.MediaType; size_bytes = [uint64]$_.Size; firmware = [string]$_.FirmwareRevision }} }})
  $hwObj.network_adapters = @(Get-CimInstance Win32_NetworkAdapter | Where-Object {{ $_.PhysicalAdapter -eq $true }} | ForEach-Object {{ @{{ name = [string]$_.Name; adapter_type = [string]$_.AdapterType }} }})
}} catch {{}}

try {{
  $enc = Get-CimInstance Win32_SystemEnclosure | Select-Object -First 1
  if ($enc -and $enc.ChassisTypes) {{
    $ct = [int]($enc.ChassisTypes | Select-Object -First 1)
    if ($ct -in 8,9,10,14,31,32) {{ $secObj.form_factor = 'Laptop' }}
    elseif ($ct -in 30) {{ $secObj.form_factor = 'Tablet' }}
    elseif ($ct -in 3,4,5,6,7,15,16,35,36) {{ $secObj.form_factor = 'Desktop' }}
  }}
  $vol = Get-Volume -DriveLetter C -ErrorAction SilentlyContinue
  if ($vol) {{ $secObj.ntfs = ([string]$vol.FileSystem -eq 'NTFS') }}
  $sb = $null
  try {{ $sb = Confirm-SecureBootUEFI -ErrorAction Stop; $secObj.secure_boot = if ($sb) {{ 'Enabled' }} else {{ 'Disabled' }} }} catch {{ $secObj.secure_boot = 'Unsupported' }}
  $tpm = Get-CimInstance -Namespace root\cimv2\Security\MicrosoftTpm -ClassName Win32_Tpm -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($tpm -and $tpm.SpecVersion) {{ $secObj.tpm_version = ([string]$tpm.SpecVersion).Split(',')[0].Trim() }}
  $touch = @(Get-PnpDevice -Class HIDClass -Status OK -ErrorAction SilentlyContinue | Where-Object {{ $_.FriendlyName -match 'touch screen|touchscreen|digitizer' }})
  $secObj.touch_input = ($touch.Count -gt 0)
}} catch {{}}

try {{
  Add-Type -AssemblyName System.Windows.Forms -ErrorAction SilentlyContinue
  $vs = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $screens = [System.Windows.Forms.Screen]::AllScreens
  if ($screens) {{ $dispObj.monitor_count = [int]$screens.Length }}
  if ($vs) {{ $dispObj.desktop_resolution = ('{{0}} x {{1}}' -f $vs.Width, $vs.Height) }}
  $ps = [System.Windows.Forms.Screen]::PrimaryScreen
  if ($ps) {{ $dispObj.primary_resolution = ('{{0}} x {{1}}' -f $ps.Bounds.Width, $ps.Bounds.Height) }}
}} catch {{}}

try {{
  $mon = Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorBasicDisplayParams -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($mon -and $mon.MaxHorizontalImageSize -gt 0 -and $mon.MaxVerticalImageSize -gt 0) {{
    $dispObj.primary_display_size_cm = ('{{0}} x {{1}} cm' -f $mon.MaxHorizontalImageSize, $mon.MaxVerticalImageSize)
  }}
}} catch {{}}

try {{
  $gpuList = @()
  foreach ($g in (Get-CimInstance Win32_VideoController)) {{
    $pnp = [string]$g.PNPDeviceID
    $vid = ''; $did = ''; $rev = ''
    if ($pnp -match 'VEN_([0-9A-Fa-f]{{4}})') {{ $vid = '0x' + $Matches[1].ToLower() }}
    if ($pnp -match 'DEV_([0-9A-Fa-f]{{4}})') {{ $did = '0x' + $Matches[1].ToLower() }}
    if ($pnp -match 'REV_([0-9A-Fa-f]{{2}})') {{ $rev = '0x' + $Matches[1].ToLower() }}
    $dd = ''
    if ($g.DriverDate) {{ try {{ $dd = ([datetime]$g.DriverDate).ToString('yyyy-MM-dd') }} catch {{}} }}
    $vramMb = [int]([math]::Round(([double]$g.AdapterRAM) / 1MB))
    if ($g.CurrentHorizontalResolution -and $g.CurrentVerticalResolution -and -not $dispObj.primary_resolution) {{
      $dispObj.primary_resolution = ('{{0}} x {{1}}' -f $g.CurrentHorizontalResolution, $g.CurrentVerticalResolution)
    }}
    $gpuList += @{{
      name = [string]$g.Name
      vendor_id = $vid
      device_id = $did
      revision = $rev
      driver_version = [string]$g.DriverVersion
      driver_date = $dd
      vram_mb = $vramMb
      refresh_rate_hz = [int]$g.CurrentRefreshRate
      color_depth_bpp = [int]$g.CurrentBitsPerPixel
    }}
  }}
  $dispObj.gpus = $gpuList
}} catch {{}}

try {{
  $eps = @(Get-PnpDevice -Class AudioEndpoint -Status OK -ErrorAction SilentlyContinue | ForEach-Object {{ [string]$_.FriendlyName }} | Sort-Object -Unique)
  $snds = @(Get-CimInstance Win32_SoundDevice | Where-Object {{ $_.Status -eq 'OK' }} | ForEach-Object {{ [string]$_.Name }} | Sort-Object -Unique)
  $audioList = @{{ endpoints = $eps; sound_devices = $snds }}
}} catch {{}}

try {{
  $fixed = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' -ErrorAction SilentlyContinue)
  $totalMb = 0; $maxFreeMb = 0
  foreach ($d in $fixed) {{
    $totalMb += [int64]([math]::Round(([double]$d.Size) / 1MB))
    $fr = [int64]([math]::Round(([double]$d.FreeSpace) / 1MB))
    if ($fr -gt $maxFreeMb) {{ $maxFreeMb = $fr }}
  }}
  $rem = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=2' -ErrorAction SilentlyContinue)
  $ssd = 0; $hdd = 0
  $pds = @(Get-PhysicalDisk -ErrorAction SilentlyContinue)
  foreach ($pd in $pds) {{
    if ([string]$pd.MediaType -eq 'SSD') {{ $ssd++ }}
    elseif ([string]$pd.MediaType -eq 'HDD') {{ $hdd++ }}
  }}
  $storageObj = @{{
    total_space_mb = $totalMb
    largest_free_mb = $maxFreeMb
    ssd_count = $ssd
    hdd_count = $hdd
    removable_count = $rem.Count
  }}
}} catch {{}}

try {{
  $ci = [System.Globalization.CultureInfo]::CurrentUICulture
  $uiLocale = @{{ name = [string]$ci.Name; display_name = [string]$ci.DisplayName }}
}} catch {{}}

$drvList = @()
try {{
  $drvList = @(Get-CimInstance Win32_PnPSignedDriver | Where-Object {{ $_.DeviceName }} | Sort-Object DeviceName -Unique | Select-Object -First 250 | ForEach-Object {{ @{{ device = [string]$_.DeviceName; version = [string]$_.DriverVersion; provider = [string]$_.DriverProviderName }} }})
}} catch {{}}
$appList = @()
try {{
  $appList = @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*') | ForEach-Object {{ Get-ItemProperty $_ }} | Where-Object {{ $_.DisplayName }} | Sort-Object DisplayName -Unique | ForEach-Object {{ @{{ name = [string]$_.DisplayName; version = [string]$_.DisplayVersion; publisher = [string]$_.Publisher }} }}
}} catch {{}}
$root = @{{
  os_details = $osObj
  hardware_inventory = $hwObj
  computer_security = $secObj
  cpu_features = $cpuFeat
  display_and_gpu = $dispObj
  audio_devices = $audioList
  storage_summary = $storageObj
  ui_locale = $uiLocale
  installed_drivers = $drvList
  installed_applications = $appList
}}
$json = $root | ConvertTo-Json -Depth 6 -Compress
[System.IO.File]::WriteAllText('{tmp_str}', $json, (New-Object System.Text.UTF8Encoding($false)))
"#
        );
        let _ = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &ps_script])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        let isa = collect_cpu_isa_features();
        if let Ok(raw) = std::fs::read_to_string(&tmp_json) {
            let _ = std::fs::remove_file(&tmp_json);
            let cleaned = raw
                .trim_start_matches('\u{feff}')
                .replace("C:\\Users", "[REDACTED_USER_DIR]")
                .replace("C:\\\\Users", "[REDACTED_USER_DIR]");
            if let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&cleaned) {
                if let Some(obj) = val.as_object_mut() {
                    let cpu_entry = obj
                        .entry("cpu_features")
                        .or_insert_with(|| serde_json::json!({}));
                    if let Some(cpu_obj) = cpu_entry.as_object_mut() {
                        cpu_obj.insert("isa".to_string(), isa);
                    }
                }
                return val;
            }
        }
        let _ = std::fs::remove_file(&tmp_json);
        serde_json::json!({ "cpu_features": { "isa": isa } })
    }
    #[cfg(not(windows))]
    {
        serde_json::json!({ "cpu_features": { "isa": collect_cpu_isa_features() } })
    }
}

/// Read Windows system uptime in seconds via `GetTickCount64`.
pub fn read_uptime_sec() -> Option<u64> {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetTickCount64() -> u64;
        }
        Some(unsafe { GetTickCount64() } / 1000)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read current CPU clock speed (MHz) via `powrprof.dll!CallNtPowerInformation(ProcessorInformation)`.
pub fn read_cpu_clock_mhz() -> Option<f32> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::sync::OnceLock;

        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct ProcessorPowerInformation {
            number: u32,
            max_mhz: u32,
            current_mhz: u32,
            mhz_limit: u32,
            max_idle_state: u32,
            current_idle_state: u32,
        }
        type FnCallNtPower =
            unsafe extern "system" fn(u32, *const c_void, u32, *mut c_void, u32) -> i32;
        extern "system" {
            fn LoadLibraryA(lp_lib_file_name: *const i8) -> *mut c_void;
            fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const i8) -> *mut c_void;
        }
        struct PowrApi(FnCallNtPower);
        unsafe impl Send for PowrApi {}
        unsafe impl Sync for PowrApi {}

        static API: OnceLock<Option<PowrApi>> = OnceLock::new();
        let api = API.get_or_init(|| unsafe {
            let h = LoadLibraryA(c"powrprof.dll".as_ptr());
            if h.is_null() {
                return None;
            }
            let p = GetProcAddress(h, c"CallNtPowerInformation".as_ptr());
            if p.is_null() {
                return None;
            }
            Some(PowrApi(std::mem::transmute::<*mut c_void, FnCallNtPower>(p)))
        });
        let call = api.as_ref()?.0;
        let count = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(16)
            .clamp(1, 256);
        let mut buf = vec![ProcessorPowerInformation::default(); count];
        let bytes = (buf.len() * std::mem::size_of::<ProcessorPowerInformation>()) as u32;
        let rc = unsafe {
            call(
                11, // ProcessorInformation
                std::ptr::null(),
                0,
                buf.as_mut_ptr().cast(),
                bytes,
            )
        };
        if rc != 0 {
            return None;
        }
        let max_mhz = buf.iter().map(|p| p.current_mhz).max().unwrap_or(0);
        (max_mhz > 0).then_some(max_mhz as f32)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read aggregate CPU utilization (0.0..=100.0) using Win32 `GetSystemTimes` delta ticks.
pub fn read_cpu_load_pct() -> Option<f32> {
    #[cfg(windows)]
    {
        use std::sync::{Mutex, OnceLock};
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct FileTime {
            low: u32,
            high: u32,
        }
        impl FileTime {
            fn as_u64(self) -> u64 {
                ((self.high as u64) << 32) | (self.low as u64)
            }
        }
        extern "system" {
            fn GetSystemTimes(
                idle_time: *mut FileTime,
                kernel_time: *mut FileTime,
                user_time: *mut FileTime,
            ) -> i32;
        }
        static PREV: OnceLock<Mutex<Option<(u64, u64, u64)>>> = OnceLock::new();
        let mut idle = FileTime { low: 0, high: 0 };
        let mut kernel = FileTime { low: 0, high: 0 };
        let mut user = FileTime { low: 0, high: 0 };
        if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
            return None;
        }
        let cur = (idle.as_u64(), kernel.as_u64(), user.as_u64());
        let cell = PREV.get_or_init(|| Mutex::new(None));
        let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        let prev = *guard;
        *guard = Some(cur);
        let (p_idle, p_kernel, p_user) = prev?;
        let d_idle = cur.0.saturating_sub(p_idle);
        let d_kernel = cur.1.saturating_sub(p_kernel);
        let d_user = cur.2.saturating_sub(p_user);
        let total = d_kernel.saturating_add(d_user);
        if total == 0 {
            return None;
        }
        let busy = total.saturating_sub(d_idle);
        Some(((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[derive(Debug, Clone, Default)]
pub struct NvmlMetrics {
    pub name: Option<String>,
    pub power_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub load_pct: Option<f32>,
    pub temp_c: Option<f32>,
    pub clock_mhz: Option<f32>,
    pub mem_clock_mhz: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub fan_pct: Option<f32>,
}

/// Read NVIDIA GPU telemetry via dynamic `nvml.dll`.
pub fn read_nvml_metrics() -> NvmlMetrics {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::sync::OnceLock;

        #[repr(C)]
        struct NvmlUtilization {
            gpu: u32,
            memory: u32,
        }
        #[repr(C)]
        struct NvmlMemory {
            total: u64,
            free: u64,
            used: u64,
        }
        type FnInit = unsafe extern "C" fn() -> i32;
        type FnGetHandle = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
        type FnGetName = unsafe extern "C" fn(*mut c_void, *mut i8, u32) -> i32;
        type FnGetPower = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
        type FnGetUtil = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
        type FnGetTemp = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
        type FnGetClock = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
        type FnGetMem = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> i32;

        struct NvmlApi {
            get_handle: FnGetHandle,
            get_name: Option<FnGetName>,
            get_power: FnGetPower,
            get_power_limit: Option<FnGetPower>,
            get_util: FnGetUtil,
            get_temp: Option<FnGetTemp>,
            get_clock: Option<FnGetClock>,
            get_mem: Option<FnGetMem>,
            get_fan: Option<FnGetPower>,
        }
        // Function pointers from loaded nvml.dll are process-lifetime and thread-safe.
        unsafe impl Send for NvmlApi {}
        unsafe impl Sync for NvmlApi {}

        extern "system" {
            fn LoadLibraryA(lp_lib_file_name: *const i8) -> *mut c_void;
            fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const i8) -> *mut c_void;
        }

        static API: OnceLock<Option<NvmlApi>> = OnceLock::new();
        let api = API.get_or_init(|| unsafe {
            let h = LoadLibraryA(c"nvml.dll".as_ptr());
            if h.is_null() {
                return None;
            }
            let init_p = GetProcAddress(h, c"nvmlInit_v2".as_ptr());
            let handle_p = GetProcAddress(h, c"nvmlDeviceGetHandleByIndex_v2".as_ptr());
            let power_p = GetProcAddress(h, c"nvmlDeviceGetPowerUsage".as_ptr());
            let util_p = GetProcAddress(h, c"nvmlDeviceGetUtilizationRates".as_ptr());
            if init_p.is_null() || handle_p.is_null() || power_p.is_null() || util_p.is_null() {
                return None;
            }
            let init_fn: FnInit = std::mem::transmute::<*mut c_void, FnInit>(init_p);
            if init_fn() != 0 {
                return None;
            }
            let opt = |sym: *mut c_void| (!sym.is_null()).then_some(sym);
            Some(NvmlApi {
                get_handle: std::mem::transmute::<*mut c_void, FnGetHandle>(handle_p),
                get_name: opt(GetProcAddress(h, c"nvmlDeviceGetName".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetName>(p)),
                get_power: std::mem::transmute::<*mut c_void, FnGetPower>(power_p),
                get_power_limit: opt(GetProcAddress(h, c"nvmlDeviceGetEnforcedPowerLimit".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetPower>(p)),
                get_util: std::mem::transmute::<*mut c_void, FnGetUtil>(util_p),
                get_temp: opt(GetProcAddress(h, c"nvmlDeviceGetTemperature".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetTemp>(p)),
                get_clock: opt(GetProcAddress(h, c"nvmlDeviceGetClockInfo".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetClock>(p)),
                get_mem: opt(GetProcAddress(h, c"nvmlDeviceGetMemoryInfo".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetMem>(p)),
                get_fan: opt(GetProcAddress(h, c"nvmlDeviceGetFanSpeed".as_ptr()))
                    .map(|p| std::mem::transmute::<*mut c_void, FnGetPower>(p)),
            })
        });
        let Some(api) = api.as_ref() else {
            return NvmlMetrics::default();
        };
        unsafe {
            let mut dev: *mut c_void = std::ptr::null_mut();
            if (api.get_handle)(0, &mut dev) != 0 || dev.is_null() {
                return NvmlMetrics::default();
            }
            let name = api.get_name.and_then(|f| {
                let mut buf = [0u8; 96];
                if f(dev, buf.as_mut_ptr().cast(), buf.len() as u32) == 0 {
                    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                    let s = String::from_utf8_lossy(&buf[..len]).trim().to_string();
                    (!s.is_empty()).then_some(s)
                } else {
                    None
                }
            });
            let mut mw: u32 = 0;
            let power_w = ((api.get_power)(dev, &mut mw) == 0 && mw > 0)
                .then_some(mw as f32 / 1000.0);
            let power_limit_w = api.get_power_limit.and_then(|f| {
                let mut lmw: u32 = 0;
                (f(dev, &mut lmw) == 0 && lmw > 0).then_some(lmw as f32 / 1000.0)
            });
            let mut util = NvmlUtilization { gpu: 0, memory: 0 };
            let load_pct = ((api.get_util)(dev, &mut util) == 0)
                .then_some(util.gpu.min(100) as f32);
            let temp_c = api.get_temp.and_then(|f| {
                let mut t: u32 = 0;
                (f(dev, 0, &mut t) == 0 && t > 0).then_some(t as f32)
            });
            let clock_mhz = api.get_clock.and_then(|f| {
                let mut c: u32 = 0;
                (f(dev, 0, &mut c) == 0 && c > 0).then_some(c as f32)
            });
            let mem_clock_mhz = api.get_clock.and_then(|f| {
                let mut c: u32 = 0;
                (f(dev, 2, &mut c) == 0 && c > 0).then_some(c as f32)
            });
            let (vram_used_gb, vram_total_gb) = api
                .get_mem
                .and_then(|f| {
                    let mut m = NvmlMemory { total: 0, free: 0, used: 0 };
                    (f(dev, &mut m) == 0 && m.total > 0).then_some((
                        Some((m.used as f64 / (1024.0 * 1024.0 * 1024.0)) as f32),
                        Some((m.total as f64 / (1024.0 * 1024.0 * 1024.0)) as f32),
                    ))
                })
                .unwrap_or((None, None));
            let fan_pct = api.get_fan.and_then(|f| {
                let mut s: u32 = 0;
                (f(dev, &mut s) == 0).then_some(s.min(100) as f32)
            });
            NvmlMetrics {
                name,
                power_w,
                power_limit_w,
                load_pct,
                temp_c,
                clock_mhz,
                mem_clock_mhz,
                vram_used_gb,
                vram_total_gb,
                fan_pct,
            }
        }
    }
    #[cfg(not(windows))]
    {
        NvmlMetrics::default()
    }
}

/// Read NVIDIA GPU power draw (Watts) and GPU utilization (%) via dynamic `nvml.dll`.
/// Returns `(power_w, utilization_pct)`.
pub fn read_nvml_power_and_load() -> (Option<f32>, Option<f32>) {
    let m = read_nvml_metrics();
    (m.power_w, m.load_pct)
}

/// Prefix used for Windows DPAPI-encrypted secret strings stored on disk.
pub const DPAPI_PREFIX: &str = "dpapi:";

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn b64_val(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some((b - b'A') as u32),
        b'a'..=b'z' => Some((b - b'a' + 26) as u32),
        b'0'..=b'9' => Some((b - b'0' + 52) as u32),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    for chunk in bytes.as_chunks::<4>().0 {
        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        let c = if chunk[2] == b'=' { None } else { Some(b64_val(chunk[2])?) };
        let d = if chunk[3] == b'=' { None } else { Some(b64_val(chunk[3])?) };
        let n = (a << 18) | (b << 12) | (c.unwrap_or(0) << 6) | d.unwrap_or(0);
        out.push(((n >> 16) & 0xff) as u8);
        if c.is_some() {
            out.push(((n >> 8) & 0xff) as u8);
        }
        if d.is_some() {
            out.push((n & 0xff) as u8);
        }
    }
    Some(out)
}

/// Encrypt a secret string using Windows DPAPI (`CryptProtectData`, CurrentUser scope).
/// Returns `"dpapi:<base64>"` on Windows; passes through unchanged on non-Windows or empty strings.
pub fn dpapi_protect_str(plain: &str) -> String {
    if plain.is_empty() || plain.starts_with(DPAPI_PREFIX) {
        return plain.to_string();
    }
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        struct DataBlob {
            cb_data: u32,
            pb_data: *mut u8,
        }
        const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

        #[link(name = "crypt32")]
        extern "system" {
            fn CryptProtectData(
                p_data_in: *const DataBlob,
                sz_data_descr: *const u16,
                p_optional_entropy: *const DataBlob,
                pv_reserved: *mut c_void,
                p_prompt_struct: *mut c_void,
                dw_flags: u32,
                p_data_out: *mut DataBlob,
            ) -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
        }

        let input_bytes = plain.as_bytes();
        let data_in = DataBlob {
            cb_data: input_bytes.len() as u32,
            pb_data: input_bytes.as_ptr() as *mut u8,
        };
        let mut data_out = DataBlob {
            cb_data: 0,
            pb_data: null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &data_in,
                null(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut data_out,
            )
        };
        if ok != 0 && !data_out.pb_data.is_null() {
            let enc = unsafe {
                let slice = std::slice::from_raw_parts(data_out.pb_data, data_out.cb_data as usize);
                let s = format!("{}{}", DPAPI_PREFIX, b64_encode(slice));
                let _ = LocalFree(data_out.pb_data as *mut c_void);
                s
            };
            return enc;
        }
    }
    plain.to_string()
}

/// Decrypt a string previously encrypted with [`dpapi_protect_str`].
/// If it does not start with `"dpapi:"`, returns it as-is (for seamless plaintext migration).
pub fn dpapi_unprotect_str(stored: &str) -> String {
    let Some(b64) = stored.strip_prefix(DPAPI_PREFIX) else {
        return stored.to_string();
    };
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        struct DataBlob {
            cb_data: u32,
            pb_data: *mut u8,
        }
        const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

        #[link(name = "crypt32")]
        extern "system" {
            fn CryptUnprotectData(
                p_data_in: *const DataBlob,
                ppsz_data_descr: *mut *mut u16,
                p_optional_entropy: *const DataBlob,
                pv_reserved: *mut c_void,
                p_prompt_struct: *mut c_void,
                dw_flags: u32,
                p_data_out: *mut DataBlob,
            ) -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
        }

        let Some(cipher) = b64_decode(b64) else {
            return String::new();
        };
        let data_in = DataBlob {
            cb_data: cipher.len() as u32,
            pb_data: cipher.as_ptr() as *mut u8,
        };
        let mut data_out = DataBlob {
            cb_data: 0,
            pb_data: null_mut(),
        };
        let ok = unsafe {
            CryptUnprotectData(
                &data_in,
                null_mut(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut data_out,
            )
        };
        if ok != 0 && !data_out.pb_data.is_null() {
            let dec = unsafe {
                let slice = std::slice::from_raw_parts(data_out.pb_data, data_out.cb_data as usize);
                let s = String::from_utf8_lossy(slice).into_owned();
                let _ = LocalFree(data_out.pb_data as *mut c_void);
                s
            };
            return dec;
        }
        String::new()
    }
    #[cfg(not(windows))]
    {
        let _ = b64;
        String::new()
    }
}

/// Check whether Windows AppCompat `RUNASADMIN` flag is set for the current executable.
pub fn get_run_as_admin_compat() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const KEY: &str = r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let exe_s = exe.to_string_lossy();
        let out = std::process::Command::new("reg")
            .args(["query", KEY, "/v", exe_s.as_ref()])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(o) = out {
            let stdout = String::from_utf8_lossy(&o.stdout);
            return stdout.to_ascii_uppercase().contains("RUNASADMIN");
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Set or clear the Windows AppCompat `RUNASADMIN` flag for the current executable in HKCU.
pub fn set_run_as_admin_compat(enabled: bool) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const KEY: &str = r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

        let exe = std::env::current_exe()?;
        let exe_s = exe.to_string_lossy();
        if enabled {
            let status = std::process::Command::new("reg")
                .args([
                    "add",
                    KEY,
                    "/v",
                    exe_s.as_ref(),
                    "/t",
                    "REG_SZ",
                    "/d",
                    "~ RUNASADMIN",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status()?;
            if !status.success() {
                anyhow::bail!("Failed to set RUNASADMIN AppCompat layer");
            }
        } else {
            let _ = std::process::Command::new("reg")
                .args(["delete", KEY, "/v", exe_s.as_ref(), "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Trigger a UAC-elevated relaunch of the current executable (`ShellExecuteW` with `"runas"`).
pub fn relaunch_elevated() -> Result<()> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};

        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }
        const SW_SHOWNORMAL: i32 = 1;

        let exe = std::env::current_exe()?;
        let verb: Vec<u16> = "runas\0".encode_utf16().collect();
        let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let params_str = args
            .iter()
            .map(|a| {
                if a.contains(' ') {
                    format!("\"{a}\"")
                } else {
                    a.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let params: Vec<u16> = params_str.encode_utf16().chain(Some(0)).collect();

        let rc = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                if params_str.is_empty() {
                    null()
                } else {
                    params.as_ptr()
                },
                null(),
                SW_SHOWNORMAL,
            )
        };
        if rc <= 32 {
            anyhow::bail!("UAC relaunch cancelled or failed (code {rc})");
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Elevated relaunch is only supported on Windows")
    }
}

/// Returns true if `vk` requires `KEYEVENTF_EXTENDEDKEY` in Win32 `SendInput`.
#[cfg(windows)]
fn is_extended_vk(vk: u16) -> bool {
    matches!(
        vk,
        0x21..=0x28 // PgUp, PgDn, End, Home, Left, Up, Right, Down
            | 0x2D..=0x2E // Insert, Delete
            | 0x5B..=0x5C // LWin, RWin
            | 0xA3 | 0xA5 // RCtrl, RAlt
            | 0xAD..=0xB3 // Volume Mute/Down/Up, Media Next/Prev/Stop/PlayPause
    )
}

#[cfg(windows)]
mod win_send_input {
    use std::mem::size_of;

    pub const INPUT_MOUSE: u32 = 0;
    pub const INPUT_KEYBOARD: u32 = 1;
    pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
    pub const KEYEVENTF_KEYUP: u32 = 0x0002;
    pub const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
    pub const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
    pub const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
    pub const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
    pub const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
    pub const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
    pub const MOUSEEVENTF_XDOWN: u32 = 0x0080;
    pub const MOUSEEVENTF_XUP: u32 = 0x0100;
    pub const MOUSEEVENTF_WHEEL: u32 = 0x0800;
    pub const MOUSEEVENTF_HWHEEL: u32 = 0x1000;
    pub const XBUTTON1: u32 = 0x0001;
    pub const XBUTTON2: u32 = 0x0002;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct KeybdInput {
        pub w_vk: u16,
        pub w_scan: u16,
        pub dw_flags: u32,
        pub time: u32,
        pub dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct MouseInput {
        pub dx: i32,
        pub dy: i32,
        pub mouse_data: u32,
        pub dw_flags: u32,
        pub time: u32,
        pub dw_extra_info: usize,
    }

    #[repr(C)]
    pub union InputUnion {
        pub ki: KeybdInput,
        pub mi: MouseInput,
    }

    #[repr(C)]
    pub struct Input {
        pub input_type: u32,
        pub u: InputUnion,
    }

    #[link(name = "user32")]
    extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
    }

    pub fn send(inp: &Input) -> bool {
        unsafe { SendInput(1, inp, size_of::<Input>() as i32) == 1 }
    }
}

/// Send a single keyboard down/up event via Win32 `SendInput`.
pub fn send_key_event(vk: u16, is_down: bool) -> bool {
    #[cfg(windows)]
    {
        let mut flags = if is_down { 0 } else { win_send_input::KEYEVENTF_KEYUP };
        if is_extended_vk(vk) {
            flags |= win_send_input::KEYEVENTF_EXTENDEDKEY;
        }
        let inp = win_send_input::Input {
            input_type: win_send_input::INPUT_KEYBOARD,
            u: win_send_input::InputUnion {
                ki: win_send_input::KeybdInput {
                    w_vk: vk,
                    w_scan: 0,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        };
        win_send_input::send(&inp)
    }
    #[cfg(not(windows))]
    {
        let _ = (vk, is_down);
        false
    }
}

/// Send a vertical or horizontal mouse wheel event via Win32 `SendInput` (standard notch = `120`).
pub fn send_mouse_wheel(delta: i32, horizontal: bool) -> bool {
    #[cfg(windows)]
    {
        let inp = win_send_input::Input {
            input_type: win_send_input::INPUT_MOUSE,
            u: win_send_input::InputUnion {
                mi: win_send_input::MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: delta as u32,
                    dw_flags: if horizontal {
                        win_send_input::MOUSEEVENTF_HWHEEL
                    } else {
                        win_send_input::MOUSEEVENTF_WHEEL
                    },
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        };
        win_send_input::send(&inp)
    }
    #[cfg(not(windows))]
    {
        let _ = (delta, horizontal);
        false
    }
}

/// Send a full mouse button click (down + up) via Win32 `SendInput`.
pub fn send_mouse_button(btn: crate::MouseButtonKind) -> bool {
    #[cfg(windows)]
    {
        let (down_flag, up_flag, xdata) = match btn {
            crate::MouseButtonKind::Left => (
                win_send_input::MOUSEEVENTF_LEFTDOWN,
                win_send_input::MOUSEEVENTF_LEFTUP,
                0,
            ),
            crate::MouseButtonKind::Right => (
                win_send_input::MOUSEEVENTF_RIGHTDOWN,
                win_send_input::MOUSEEVENTF_RIGHTUP,
                0,
            ),
            crate::MouseButtonKind::Middle => (
                win_send_input::MOUSEEVENTF_MIDDLEDOWN,
                win_send_input::MOUSEEVENTF_MIDDLEUP,
                0,
            ),
            crate::MouseButtonKind::Back => (
                win_send_input::MOUSEEVENTF_XDOWN,
                win_send_input::MOUSEEVENTF_XUP,
                win_send_input::XBUTTON1,
            ),
            crate::MouseButtonKind::Forward => (
                win_send_input::MOUSEEVENTF_XDOWN,
                win_send_input::MOUSEEVENTF_XUP,
                win_send_input::XBUTTON2,
            ),
        };
        let mk = |flags: u32| win_send_input::Input {
            input_type: win_send_input::INPUT_MOUSE,
            u: win_send_input::InputUnion {
                mi: win_send_input::MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: xdata,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        };
        win_send_input::send(&mk(down_flag)) && win_send_input::send(&mk(up_flag))
    }
    #[cfg(not(windows))]
    {
        let _ = btn;
        false
    }
}

/// Read the Windows mouse wheel scroll sensitivity (lines per notch, `SPI_GETWHEELSCROLLLINES`).
pub fn get_mouse_wheel_scroll_lines() -> u32 {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(ui_action: u32, ui_param: u32, pv_param: *mut c_void, f_win_ini: u32) -> i32;
        }
        const SPI_GETWHEELSCROLLLINES: u32 = 0x0068;
        let mut lines: u32 = 3;
        let ok = unsafe {
            SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, (&mut lines as *mut u32).cast(), 0)
        };
        if ok != 0 {
            lines
        } else {
            3
        }
    }
    #[cfg(not(windows))]
    {
        3
    }
}

/// Set the Windows mouse wheel scroll sensitivity (lines per notch, `SPI_SETWHEELSCROLLLINES`).
pub fn set_mouse_wheel_scroll_lines(lines: u32) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(ui_action: u32, ui_param: u32, pv_param: *mut c_void, f_win_ini: u32) -> i32;
        }
        const SPI_SETWHEELSCROLLLINES: u32 = 0x0069;
        const SPIF_UPDATEINIFILE: u32 = 0x01;
        const SPIF_SENDCHANGE: u32 = 0x02;
        let clamped = lines.clamp(1, 20);
        unsafe {
            SystemParametersInfoW(
                SPI_SETWHEELSCROLLLINES,
                clamped,
                std::ptr::null_mut(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            ) != 0
        }
    }
    #[cfg(not(windows))]
    {
        let _ = lines;
        false
    }
}

/// Send a modifier chord (e.g., `&[VK_CONTROL]`, `b'C' as u16`) via Win32 `SendInput`.
pub fn send_key_chord(modifiers: &[u16], vk: u16) -> bool {
    let mut ok = true;
    for &m in modifiers {
        ok &= send_key_event(m, true);
    }
    ok &= send_key_event(vk, true);
    ok &= send_key_event(vk, false);
    for &m in modifiers.iter().rev() {
        ok &= send_key_event(m, false);
    }
    ok
}

/// Lock the Windows desktop session (`Win+L`).
pub fn lock_workstation() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn LockWorkStation() -> i32;
        }
        unsafe { LockWorkStation() != 0 }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Cycle the default Windows audio output (render) endpoint via CoreAudio COM + `IPolicyConfig`.
/// Returns the ID of the newly selected default endpoint.
pub fn cycle_default_audio_output() -> Result<String> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::ptr::{null, null_mut};

        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Guid {
            data1: u32,
            data2: u16,
            data3: u16,
            data4: [u8; 8],
        }

        const CLSID_MM_DEVICE_ENUMERATOR: Guid = Guid {
            data1: 0xBCDE_0395,
            data2: 0xE52F,
            data3: 0x467C,
            data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
        };
        const IID_IMM_DEVICE_ENUMERATOR: Guid = Guid {
            data1: 0xA956_64D2,
            data2: 0x9614,
            data3: 0x4F35,
            data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
        };
        const CLSID_POLICY_CONFIG: Guid = Guid {
            data1: 0x870A_F99C,
            data2: 0x171D,
            data3: 0x4F9E,
            data4: [0xAF, 0x0D, 0xE6, 0x3D, 0xF4, 0x0C, 0x2B, 0xC9],
        };
        const IID_IPOLICY_CONFIG: Guid = Guid {
            data1: 0xF867_9F50,
            data2: 0x850A,
            data3: 0x41CF,
            data4: [0x9C, 0x72, 0x43, 0x0F, 0x29, 0x02, 0x90, 0xC8],
        };

        const CLSCTX_ALL: u32 = 23;
        const COINIT_APARTMENTTHREADED: u32 = 0x2;
        const E_RENDER: u32 = 0;
        const E_CONSOLE: u32 = 0;
        const DEVICE_STATE_ACTIVE: u32 = 1;

        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(pv_reserved: *const c_void, dw_co_init: u32) -> i32;
            fn CoUninitialize();
            fn CoCreateInstance(
                rclsid: *const Guid,
                p_unk_outer: *mut c_void,
                dw_cls_context: u32,
                riid: *const Guid,
                ppv: *mut *mut c_void,
            ) -> i32;
            fn CoTaskMemFree(pv: *const c_void);
        }

        unsafe fn vtbl_fn(obj: *mut c_void, idx: usize) -> *const c_void {
            let vtbl = *(obj as *const *const *const c_void);
            *vtbl.add(idx)
        }
        unsafe fn release_com(obj: *mut c_void) {
            if !obj.is_null() {
                let f: extern "system" fn(*mut c_void) -> u32 =
                    std::mem::transmute::<*const c_void, _>(vtbl_fn(obj, 2));
                let _ = f(obj);
            }
        }
        unsafe fn read_pwstr_and_free(pwstr: *mut u16) -> String {
            if pwstr.is_null() {
                return String::new();
            }
            let mut len = 0usize;
            while *pwstr.add(len) != 0 && len < 1024 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(pwstr, len));
            CoTaskMemFree(pwstr as *const c_void);
            s
        }

        unsafe {
            let hr_init = CoInitializeEx(null(), COINIT_APARTMENTTHREADED);
            let need_uninit = hr_init == 0 || hr_init == 1;

            let mut enumerator: *mut c_void = null_mut();
            let hr = CoCreateInstance(
                &CLSID_MM_DEVICE_ENUMERATOR,
                null_mut(),
                CLSCTX_ALL,
                &IID_IMM_DEVICE_ENUMERATOR,
                &mut enumerator,
            );
            if hr < 0 || enumerator.is_null() {
                if need_uninit {
                    CoUninitialize();
                }
                anyhow::bail!("IMMDeviceEnumerator creation failed (0x{:08X})", hr as u32);
            }

            // GetDefaultAudioEndpoint (vtbl slot 4)
            let get_default: extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
                std::mem::transmute::<*const c_void, _>(vtbl_fn(enumerator, 4));
            let mut cur_dev: *mut c_void = null_mut();
            let mut cur_id = String::new();
            if get_default(enumerator, E_RENDER, E_CONSOLE, &mut cur_dev) >= 0 && !cur_dev.is_null()
            {
                let get_id: extern "system" fn(*mut c_void, *mut *mut u16) -> i32 =
                    std::mem::transmute::<*const c_void, _>(vtbl_fn(cur_dev, 5));
                let mut pw: *mut u16 = null_mut();
                if get_id(cur_dev, &mut pw) >= 0 {
                    cur_id = read_pwstr_and_free(pw);
                }
                release_com(cur_dev);
            }

            // EnumAudioEndpoints (vtbl slot 3)
            let enum_ep: extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
                std::mem::transmute::<*const c_void, _>(vtbl_fn(enumerator, 3));
            let mut col: *mut c_void = null_mut();
            let mut ids: Vec<String> = Vec::new();
            if enum_ep(enumerator, E_RENDER, DEVICE_STATE_ACTIVE, &mut col) >= 0 && !col.is_null() {
                let get_count: extern "system" fn(*mut c_void, *mut u32) -> i32 =
                    std::mem::transmute::<*const c_void, _>(vtbl_fn(col, 3));
                let item_fn: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                    std::mem::transmute::<*const c_void, _>(vtbl_fn(col, 4));
                let mut count = 0u32;
                if get_count(col, &mut count) >= 0 {
                    for i in 0..count {
                        let mut dev: *mut c_void = null_mut();
                        if item_fn(col, i, &mut dev) >= 0 && !dev.is_null() {
                            let get_id: extern "system" fn(*mut c_void, *mut *mut u16) -> i32 =
                                std::mem::transmute::<*const c_void, _>(vtbl_fn(dev, 5));
                            let mut pw: *mut u16 = null_mut();
                            if get_id(dev, &mut pw) >= 0 {
                                let s = read_pwstr_and_free(pw);
                                if !s.is_empty() {
                                    ids.push(s);
                                }
                            }
                            release_com(dev);
                        }
                    }
                }
                release_com(col);
            }
            release_com(enumerator);

            if ids.len() < 2 {
                if need_uninit {
                    CoUninitialize();
                }
                anyhow::bail!("Need at least 2 active audio output devices to cycle");
            }
            let cur_pos = ids.iter().position(|id| id == &cur_id).unwrap_or(0);
            let next_id = ids[(cur_pos + 1) % ids.len()].clone();

            let mut policy: *mut c_void = null_mut();
            let hr_pol = CoCreateInstance(
                &CLSID_POLICY_CONFIG,
                null_mut(),
                CLSCTX_ALL,
                &IID_IPOLICY_CONFIG,
                &mut policy,
            );
            if hr_pol < 0 || policy.is_null() {
                if need_uninit {
                    CoUninitialize();
                }
                anyhow::bail!("IPolicyConfig creation failed (0x{:08X})", hr_pol as u32);
            }

            // IPolicyConfig::SetDefaultEndpoint is vtbl slot 13
            let set_def: extern "system" fn(*mut c_void, *const u16, u32) -> i32 =
                std::mem::transmute::<*const c_void, _>(vtbl_fn(policy, 13));
            let next_w: Vec<u16> = next_id.encode_utf16().chain(Some(0)).collect();
            for role in [0u32, 1u32, 2u32] {
                let _ = set_def(policy, next_w.as_ptr(), role);
            }
            release_com(policy);
            let _ = null::<u16>();

            if need_uninit {
                CoUninitialize();
            }
            Ok(next_id)
        }
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Audio output switching is only supported on Windows")
    }
}

/// Returns true when the foreground Windows window covers its entire monitor (fullscreen app/game).
pub fn is_foreground_fullscreen() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetClassNameW, GetForegroundWindow, GetWindowRect,
        };

        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return false;
            }
            let mut cls_buf = [0u16; 64];
            let cls_len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
            if cls_len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
                if matches!(cls.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
                    return false;
                }
            }
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut rc) == 0 {
                return false;
            }
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if hmon.is_null() {
                return false;
            }
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) == 0 {
                return false;
            }
            let mon = mi.rcMonitor;
            rc.left <= mon.left
                && rc.top <= mon.top
                && rc.right >= mon.right
                && rc.bottom >= mon.bottom
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Read default Windows render (speakers/headset) and capture (microphone) volume/mute via Core Audio COM.
pub fn read_system_audio_state() -> crate::SystemAudioState {
    apply_system_audio_patch(&crate::SystemAudioPatch::default())
}

/// Apply optional volume/mute changes to Windows default render/capture endpoints and return updated state.
pub fn apply_system_audio_patch(patch: &crate::SystemAudioPatch) -> crate::SystemAudioState {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::ptr::null_mut;

        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Guid {
            data1: u32,
            data2: u16,
            data3: u16,
            data4: [u8; 8],
        }

        const CLSID_MMDEVICE_ENUMERATOR: Guid = Guid {
            data1: 0xBCDE_0395,
            data2: 0xE52F,
            data3: 0x467C,
            data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
        };
        const IID_IMMDEVICE_ENUMERATOR: Guid = Guid {
            data1: 0xA956_64D2,
            data2: 0x9614,
            data3: 0x4F35,
            data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
        };
        const IID_IAUDIO_ENDPOINT_VOLUME: Guid = Guid {
            data1: 0x5CDF_2C82,
            data2: 0x841E,
            data3: 0x4546,
            data4: [0x97, 0x22, 0x0C, 0xF7, 0x40, 0x78, 0x22, 0x9A],
        };
        const CLSID_POLICY_CONFIG: Guid = Guid {
            data1: 0x870A_F99C,
            data2: 0x171D,
            data3: 0x4F9E,
            data4: [0xAF, 0x0D, 0xE6, 0x3D, 0xF4, 0x0C, 0x2B, 0xC9],
        };
        const IID_IPOLICY_CONFIG: Guid = Guid {
            data1: 0xF867_9F50,
            data2: 0x850A,
            data3: 0x41CF,
            data4: [0x9C, 0x72, 0x43, 0x0F, 0x29, 0x02, 0x90, 0xC8],
        };

        #[repr(C)]
        #[derive(Clone, Copy)]
        struct PropertyKey {
            fmtid: Guid,
            pid: u32,
        }
        const PKEY_DEVICE_FRIENDLY_NAME: PropertyKey = PropertyKey {
            fmtid: Guid {
                data1: 0xA45C_254E,
                data2: 0xDF1C,
                data3: 0x4EFD,
                data4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
            },
            pid: 14,
        };
        const PKEY_AUDIO_ENGINE_DEVICE_FORMAT: PropertyKey = PropertyKey {
            fmtid: Guid {
                data1: 0xF19F_064D,
                data2: 0x082C,
                data3: 0x4E27,
                data4: [0xBC, 0x73, 0x68, 0x82, 0xA1, 0xBB, 0x8E, 0x4C],
            },
            pid: 0,
        };

        #[repr(C)]
        struct PropVariant {
            vt: u16,
            r1: u16,
            r2: u16,
            r3: u16,
            data: [u64; 2],
        }
        impl Default for PropVariant {
            fn default() -> Self {
                Self {
                    vt: 0,
                    r1: 0,
                    r2: 0,
                    r3: 0,
                    data: [0, 0],
                }
            }
        }

        #[repr(C, packed)]
        #[derive(Clone, Copy)]
        struct WaveFormatExtensible {
            w_format_tag: u16,
            n_channels: u16,
            n_samples_per_sec: u32,
            n_avg_bytes_per_sec: u32,
            n_block_align: u16,
            w_bits_per_sample: u16,
            cb_size: u16,
            w_valid_bits_per_sample: u16,
            dw_channel_mask: u32,
            sub_format: Guid,
        }

        type CoInitExFn = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        type CoCreateInstFn =
            unsafe extern "system" fn(*const Guid, *mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
        type CoTaskMemFreeFn = unsafe extern "system" fn(*const c_void);
        type PropVariantClearFn = unsafe extern "system" fn(*mut PropVariant) -> i32;
        type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
        type EnumEndpointsFn =
            unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32;
        type GetDefaultEndpointFn =
            unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32;
        type GetCountFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
        type ItemFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        type ActivateFn =
            unsafe extern "system" fn(*mut c_void, *const Guid, u32, *mut c_void, *mut *mut c_void) -> i32;
        type OpenPropStoreFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        type GetIdFn = unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32;
        type PropGetValueFn =
            unsafe extern "system" fn(*mut c_void, *const PropertyKey, *mut PropVariant) -> i32;
        type SetMasterScalarFn =
            unsafe extern "system" fn(*mut c_void, f32, *const Guid) -> i32;
        type GetMasterScalarFn = unsafe extern "system" fn(*mut c_void, *mut f32) -> i32;
        type SetMuteFn = unsafe extern "system" fn(*mut c_void, i32, *const Guid) -> i32;
        type GetMuteFn = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
        type SetDefaultEndpointFn = unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32;
        type GetMixFormatFn =
            unsafe extern "system" fn(*mut c_void, *const u16, *mut *mut c_void) -> i32;
        type SetDeviceFormatFn = unsafe extern "system" fn(
            *mut c_void,
            *const u16,
            *const WaveFormatExtensible,
            *const c_void,
        ) -> i32;

        extern "system" {
            fn LoadLibraryA(lp_lib_file_name: *const i8) -> *mut c_void;
            fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const i8) -> *mut c_void;
        }

        fn fmt_label(ch: u16, bits: u16, rate: u32) -> String {
            let quality = match rate {
                16000 => " (Tape Recorder)",
                22050 => " (AM Radio)",
                32000 => " (FM Radio)",
                44100 => " (CD Quality)",
                48000 => " (DVD Quality)",
                96000 => " (Studio Quality)",
                _ => "",
            };
            format!("{ch}ch, {bits} bit, {rate} Hz{quality}")
        }

        fn default_formats_for_flow(is_capture: bool, current: Option<&crate::AudioFormatSpec>) -> Vec<crate::AudioFormatSpec> {
            let presets: &[(u16, u16, u32)] = if is_capture {
                &[
                    (1, 16, 16000),
                    (1, 16, 44100),
                    (1, 16, 48000),
                    (2, 16, 44100),
                    (2, 16, 48000),
                    (1, 24, 48000),
                ]
            } else {
                &[
                    (2, 16, 44100),
                    (2, 16, 48000),
                    (2, 24, 44100),
                    (2, 24, 48000),
                    (2, 24, 96000),
                ]
            };
            let mut out: Vec<crate::AudioFormatSpec> = presets
                .iter()
                .map(|&(ch, bits, rate)| crate::AudioFormatSpec {
                    channels: ch,
                    bits_per_sample: bits,
                    sample_rate_hz: rate,
                    label: fmt_label(ch, bits, rate),
                })
                .collect();
            if let Some(cur) = current {
                if !out.iter().any(|f| {
                    f.channels == cur.channels
                        && f.bits_per_sample == cur.bits_per_sample
                        && f.sample_rate_hz == cur.sample_rate_hz
                }) {
                    out.insert(0, cur.clone());
                }
            }
            out
        }

        let mut state = crate::SystemAudioState {
            backend: "Windows Core Audio".to_string(),
            ..Default::default()
        };

        unsafe {
            let ole32 = LoadLibraryA(c"ole32.dll".as_ptr().cast());
            if ole32.is_null() {
                state.backend = "Unavailable".to_string();
                return state;
            }
            let p_init = GetProcAddress(ole32, c"CoInitializeEx".as_ptr().cast());
            let p_create = GetProcAddress(ole32, c"CoCreateInstance".as_ptr().cast());
            let p_free = GetProcAddress(ole32, c"CoTaskMemFree".as_ptr().cast());
            let p_pv_clear = GetProcAddress(ole32, c"PropVariantClear".as_ptr().cast());
            if p_init.is_null() || p_create.is_null() {
                state.backend = "Unavailable".to_string();
                return state;
            }
            let co_init = std::mem::transmute::<*mut c_void, CoInitExFn>(p_init);
            let co_create = std::mem::transmute::<*mut c_void, CoCreateInstFn>(p_create);
            let co_free = (!p_free.is_null()).then(|| std::mem::transmute::<*mut c_void, CoTaskMemFreeFn>(p_free));
            let pv_clear = (!p_pv_clear.is_null()).then(|| std::mem::transmute::<*mut c_void, PropVariantClearFn>(p_pv_clear));
            let _ = co_init(null_mut(), 0x2); // COINIT_APARTMENTTHREADED

            let mut enum_ptr: *mut c_void = null_mut();
            let hr = co_create(
                &CLSID_MMDEVICE_ENUMERATOR,
                null_mut(),
                1 | 4 | 16, // CLSCTX_ALL
                &IID_IMMDEVICE_ENUMERATOR,
                &mut enum_ptr,
            );
            if hr < 0 || enum_ptr.is_null() {
                return state;
            }

            let enum_vtbl = *(enum_ptr as *const *const *mut c_void);
            let enum_release = std::mem::transmute::<*mut c_void, ReleaseFn>(*enum_vtbl.add(2));
            let enum_eps = std::mem::transmute::<*mut c_void, EnumEndpointsFn>(*enum_vtbl.add(3));
            let get_default =
                std::mem::transmute::<*mut c_void, GetDefaultEndpointFn>(*enum_vtbl.add(4));

            let read_pwstr = |pw: *mut u16| -> String {
                if pw.is_null() {
                    return String::new();
                }
                let mut len = 0usize;
                while *pw.add(len) != 0 && len < 1024 {
                    len += 1;
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(pw, len))
            };

            let get_default_id = |flow: u32| -> String {
                let mut d: *mut c_void = null_mut();
                if get_default(enum_ptr, flow, 0, &mut d) < 0 || d.is_null() {
                    return String::new();
                }
                let d_vtbl = *(d as *const *const *mut c_void);
                let d_rel = std::mem::transmute::<*mut c_void, ReleaseFn>(*d_vtbl.add(2));
                let d_id = std::mem::transmute::<*mut c_void, GetIdFn>(*d_vtbl.add(5));
                let mut pw: *mut u16 = null_mut();
                let mut out = String::new();
                if d_id(d, &mut pw) >= 0 && !pw.is_null() {
                    out = read_pwstr(pw);
                    if let Some(f) = co_free {
                        f(pw.cast());
                    }
                }
                d_rel(d);
                out
            };

            // Apply requested default endpoint / format changes via IPolicyConfig before reading back
            let mut def_out_id = get_default_id(0);
            let mut def_in_id = get_default_id(1);
            let need_policy = patch.default_output_id.is_some()
                || patch.default_input_id.is_some()
                || patch.output_format.is_some()
                || patch.input_format.is_some();
            if need_policy {
                let mut pol: *mut c_void = null_mut();
                if co_create(&CLSID_POLICY_CONFIG, null_mut(), 1 | 4 | 16, &IID_IPOLICY_CONFIG, &mut pol) >= 0
                    && !pol.is_null()
                {
                    let pol_vtbl = *(pol as *const *const *mut c_void);
                    let pol_rel = std::mem::transmute::<*mut c_void, ReleaseFn>(*pol_vtbl.add(2));
                    // IPolicyConfig vtbl: 3=GetMixFormat, 6=SetDeviceFormat, 13=SetDefaultEndpoint
                    let get_mix = std::mem::transmute::<*mut c_void, GetMixFormatFn>(*pol_vtbl.add(3));
                    let set_fmt = std::mem::transmute::<*mut c_void, SetDeviceFormatFn>(*pol_vtbl.add(6));
                    let set_def = std::mem::transmute::<*mut c_void, SetDefaultEndpointFn>(*pol_vtbl.add(13));

                    if let Some(ref oid) = patch.default_output_id {
                        let w: Vec<u16> = oid.encode_utf16().chain(Some(0)).collect();
                        for role in [0u32, 1u32, 2u32] {
                            let _ = set_def(pol, w.as_ptr(), role);
                        }
                        def_out_id = oid.clone();
                    }
                    if let Some(ref iid) = patch.default_input_id {
                        let w: Vec<u16> = iid.encode_utf16().chain(Some(0)).collect();
                        for role in [0u32, 1u32, 2u32] {
                            let _ = set_def(pol, w.as_ptr(), role);
                        }
                        def_in_id = iid.clone();
                    }
                    let apply_fmt = |target_id: &str, spec: &crate::AudioFormatSpec| {
                        if target_id.is_empty() || spec.channels == 0 || spec.bits_per_sample == 0 || spec.sample_rate_hz == 0 {
                            return;
                        }
                        let ch = spec.channels;
                        let bits = spec.bits_per_sample;
                        let rate = spec.sample_rate_hz;
                        let align = ch.saturating_mul(bits / 8);
                        let wf = WaveFormatExtensible {
                            w_format_tag: 0xFFFE,
                            n_channels: ch,
                            n_samples_per_sec: rate,
                            n_avg_bytes_per_sec: rate.saturating_mul(align as u32),
                            n_block_align: align,
                            w_bits_per_sample: bits,
                            cb_size: 22,
                            w_valid_bits_per_sample: bits,
                            dw_channel_mask: if ch == 1 { 4 } else { 3 },
                            sub_format: Guid {
                                data1: 0x0000_0001,
                                data2: 0x0000,
                                data3: 0x0010,
                                data4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
                            },
                        };
                        let w: Vec<u16> = target_id.encode_utf16().chain(Some(0)).collect();
                        let mut mix_ptr: *mut c_void = null_mut();
                        let mix_hr = get_mix(pol, w.as_ptr(), &mut mix_ptr);
                        let mix_arg: *const c_void = if mix_hr >= 0 && !mix_ptr.is_null() {
                            // Update mix format sample rate & avg bytes/sec to match requested rate
                            let raw_mix = mix_ptr as *mut u8;
                            let mix_align = u16::from_le_bytes([*raw_mix.add(12), *raw_mix.add(13)]);
                            let rate_bytes = rate.to_le_bytes();
                            std::ptr::copy_nonoverlapping(rate_bytes.as_ptr(), raw_mix.add(4), 4);
                            let avg_bytes = rate.saturating_mul(mix_align as u32).to_le_bytes();
                            std::ptr::copy_nonoverlapping(avg_bytes.as_ptr(), raw_mix.add(8), 4);
                            mix_ptr as *const c_void
                        } else {
                            (&wf as *const WaveFormatExtensible).cast()
                        };
                        let fmt_hr = set_fmt(pol, w.as_ptr(), &wf, mix_arg);
                        if fmt_hr < 0 {
                            tracing::warn!(
                                "IPolicyConfig::SetDeviceFormat failed (0x{:08X}) for {}ch/{}bit/{}Hz",
                                fmt_hr as u32,
                                ch,
                                bits,
                                rate
                            );
                        }
                        if !mix_ptr.is_null() {
                            if let Some(f) = co_free {
                                f(mix_ptr.cast());
                            }
                        }
                    };
                    if let Some(ref ofmt) = patch.output_format {
                        apply_fmt(&def_out_id, ofmt);
                    }
                    if let Some(ref ifmt) = patch.input_format {
                        apply_fmt(&def_in_id, ifmt);
                    }
                    pol_rel(pol);
                }
            }

            let list_flow = |flow: u32, default_id: &str| -> Vec<crate::AudioEndpointInfo> {
                let mut col: *mut c_void = null_mut();
                if enum_eps(enum_ptr, flow, 1, &mut col) < 0 || col.is_null() {
                    return Vec::new();
                }
                let col_vtbl = *(col as *const *const *mut c_void);
                let col_rel = std::mem::transmute::<*mut c_void, ReleaseFn>(*col_vtbl.add(2));
                let get_cnt = std::mem::transmute::<*mut c_void, GetCountFn>(*col_vtbl.add(3));
                let item_fn = std::mem::transmute::<*mut c_void, ItemFn>(*col_vtbl.add(4));
                let mut cnt = 0u32;
                let mut eps = Vec::new();
                if get_cnt(col, &mut cnt) >= 0 {
                    for i in 0..cnt {
                        let mut dev: *mut c_void = null_mut();
                        if item_fn(col, i, &mut dev) < 0 || dev.is_null() {
                            continue;
                        }
                        let dev_vtbl = *(dev as *const *const *mut c_void);
                        let dev_rel = std::mem::transmute::<*mut c_void, ReleaseFn>(*dev_vtbl.add(2));
                        let open_ps = std::mem::transmute::<*mut c_void, OpenPropStoreFn>(*dev_vtbl.add(4));
                        let get_id = std::mem::transmute::<*mut c_void, GetIdFn>(*dev_vtbl.add(5));

                        let mut pw: *mut u16 = null_mut();
                        let mut id = String::new();
                        if get_id(dev, &mut pw) >= 0 && !pw.is_null() {
                            id = read_pwstr(pw);
                            if let Some(f) = co_free {
                                f(pw.cast());
                            }
                        }

                        let mut name = id.clone();
                        let mut format: Option<crate::AudioFormatSpec> = None;
                        let mut ps: *mut c_void = null_mut();
                        if open_ps(dev, 0, &mut ps) >= 0 && !ps.is_null() {
                            let ps_vtbl = *(ps as *const *const *mut c_void);
                            let ps_rel = std::mem::transmute::<*mut c_void, ReleaseFn>(*ps_vtbl.add(2));
                            let ps_get = std::mem::transmute::<*mut c_void, PropGetValueFn>(*ps_vtbl.add(5));

                            let mut pv_name = PropVariant::default();
                            if ps_get(ps, &PKEY_DEVICE_FRIENDLY_NAME, &mut pv_name) >= 0 && pv_name.vt == 31 {
                                let p = pv_name.data[0] as *mut u16;
                                let s = read_pwstr(p);
                                if !s.is_empty() {
                                    name = s;
                                }
                            }
                            if let Some(cl) = pv_clear {
                                let _ = cl(&mut pv_name);
                            }

                            let mut pv_fmt = PropVariant::default();
                            if ps_get(ps, &PKEY_AUDIO_ENGINE_DEVICE_FORMAT, &mut pv_fmt) >= 0 && pv_fmt.vt == 65 {
                                let sz = (pv_fmt.data[0] & 0xFFFF_FFFF) as usize;
                                let ptr = pv_fmt.data[1] as *const u8;
                                if sz >= 16 && !ptr.is_null() {
                                    let bytes = std::slice::from_raw_parts(ptr, 16);
                                    let ch = u16::from_le_bytes([bytes[2], bytes[3]]);
                                    let rate = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
                                    let bits = u16::from_le_bytes([bytes[14], bytes[15]]);
                                    if ch > 0 && rate > 0 && bits > 0 {
                                        format = Some(crate::AudioFormatSpec {
                                            channels: ch,
                                            bits_per_sample: bits,
                                            sample_rate_hz: rate,
                                            label: fmt_label(ch, bits, rate),
                                        });
                                    }
                                }
                            }
                            if let Some(cl) = pv_clear {
                                let _ = cl(&mut pv_fmt);
                            }
                            ps_rel(ps);
                        }
                        dev_rel(dev);
                        if !id.is_empty() {
                            let available_formats = default_formats_for_flow(flow == 1, format.as_ref());
                            eps.push(crate::AudioEndpointInfo {
                                is_default: id == default_id,
                                id,
                                name,
                                format,
                                available_formats,
                            });
                        }
                    }
                }
                col_rel(col);
                eps
            };

            state.output_endpoints = list_flow(0, &def_out_id);
            state.input_endpoints = list_flow(1, &def_in_id);

            let handle_flow = |data_flow: u32,
                               set_vol: Option<u8>,
                               set_mute: Option<bool>|
             -> (Option<u8>, Option<bool>) {
                let mut dev_ptr: *mut c_void = null_mut();
                if get_default(enum_ptr, data_flow, 0, &mut dev_ptr) < 0 || dev_ptr.is_null() {
                    return (None, None);
                }
                let dev_vtbl = *(dev_ptr as *const *const *mut c_void);
                let dev_release = std::mem::transmute::<*mut c_void, ReleaseFn>(*dev_vtbl.add(2));
                let activate = std::mem::transmute::<*mut c_void, ActivateFn>(*dev_vtbl.add(3));

                let mut ep_ptr: *mut c_void = null_mut();
                let act_hr = activate(
                    dev_ptr,
                    &IID_IAUDIO_ENDPOINT_VOLUME,
                    1 | 4 | 16,
                    null_mut(),
                    &mut ep_ptr,
                );
                dev_release(dev_ptr);
                if act_hr < 0 || ep_ptr.is_null() {
                    return (None, None);
                }

                let ep_vtbl = *(ep_ptr as *const *const *mut c_void);
                let ep_release = std::mem::transmute::<*mut c_void, ReleaseFn>(*ep_vtbl.add(2));
                let set_scalar =
                    std::mem::transmute::<*mut c_void, SetMasterScalarFn>(*ep_vtbl.add(7));
                let get_scalar =
                    std::mem::transmute::<*mut c_void, GetMasterScalarFn>(*ep_vtbl.add(9));
                let set_mute_fn = std::mem::transmute::<*mut c_void, SetMuteFn>(*ep_vtbl.add(14));
                let get_mute_fn = std::mem::transmute::<*mut c_void, GetMuteFn>(*ep_vtbl.add(15));

                if let Some(v) = set_vol {
                    let _ = set_scalar(ep_ptr, (v.min(100) as f32) / 100.0, std::ptr::null());
                }
                if let Some(m) = set_mute {
                    let _ = set_mute_fn(ep_ptr, if m { 1 } else { 0 }, std::ptr::null());
                }

                let mut scalar: f32 = 0.0;
                let vol_out = if get_scalar(ep_ptr, &mut scalar) >= 0 {
                    Some((scalar * 100.0).round().clamp(0.0, 100.0) as u8)
                } else {
                    None
                };
                let mut muted_raw: i32 = 0;
                let mute_out = if get_mute_fn(ep_ptr, &mut muted_raw) >= 0 {
                    Some(muted_raw != 0)
                } else {
                    None
                };

                ep_release(ep_ptr);
                (vol_out, mute_out)
            };

            let (sys_vol, sys_mute) = handle_flow(0, patch.system_volume, patch.system_muted);
            let (mic_vol, mic_mute) = handle_flow(1, patch.mic_level, patch.mic_muted);
            state.system_volume = sys_vol;
            state.system_muted = sys_mute;
            state.mic_level = mic_vol;
            state.mic_muted = mic_mute;

            enum_release(enum_ptr);
        }
        state
    }
    #[cfg(not(windows))]
    {
        let _ = patch;
        crate::SystemAudioState::default()
    }
}

/// Play a short pleasant chime on the current default Windows output device (`winmm!PlaySoundW`).
pub fn play_audio_test_tone() -> Result<()> {
    #[cfg(windows)]
    {
        #[link(name = "winmm")]
        extern "system" {
            fn PlaySoundW(psz_sound: *const u8, hmod: *mut std::ffi::c_void, fdw_sound: u32) -> i32;
        }
        const SND_SYNC: u32 = 0x0000;
        const SND_NODEFAULT: u32 = 0x0002;
        const SND_MEMORY: u32 = 0x0004;

        let sample_rate = 44100u32;
        let total_samples = (sample_rate / 2) as usize; // 0.50s
        let data_len = (total_samples * 2) as u32;
        let riff_len = 36u32.saturating_add(data_len);
        let mut wav = Vec::with_capacity(44 + data_len as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&riff_len.to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes()); // block align
        wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        for i in 0..total_samples {
            let t = i as f32 / sample_rate as f32;
            let freq = if t < 0.22 { 523.25 } else { 659.25 }; // C5 -> E5 chime
            let seg_t = if t < 0.22 { t } else { t - 0.22 };
            let env = (seg_t / 0.015).min(1.0) * ((-seg_t * 8.0).exp());
            let v = (2.0 * std::f32::consts::PI * freq * t).sin() * env * 0.28;
            wav.extend_from_slice(&((v * 32767.0) as i16).to_le_bytes());
        }
        let ok = unsafe {
            PlaySoundW(
                wav.as_ptr(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_SYNC | SND_NODEFAULT,
            )
        };
        if ok == 0 {
            anyhow::bail!("PlaySoundW failed");
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Audio test tone is only supported on Windows")
    }
}

pub fn detect_equalizer_apo_dir() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(std::path::PathBuf::from(pf).join("EqualizerAPO").join("config"));
    }
    candidates.push(std::path::PathBuf::from(r"C:\Program Files\EqualizerAPO\config"));
    candidates.into_iter().find(|p| p.is_dir())
}

pub fn read_equalizer_apo_status(state_dir: &Path) -> crate::EqualizerApoStatus {
    let prof_path = state_dir.join("eq_apo_profile.json");
    let profile: crate::EqualizerApoProfile = std::fs::read_to_string(&prof_path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let dir = detect_equalizer_apo_dir();
    crate::EqualizerApoStatus {
        installed: dir.is_some(),
        config_path: dir.map(|d| d.join("rgb4all_eq.txt").display().to_string()),
        profile,
        last_error: None,
    }
}

pub fn apply_equalizer_apo_profile(
    state_dir: &Path,
    profile: &crate::EqualizerApoProfile,
) -> crate::EqualizerApoStatus {
    let prof_path = state_dir.join("eq_apo_profile.json");
    if let Ok(raw) = serde_json::to_string_pretty(profile) {
        let _ = std::fs::write(&prof_path, raw);
    }

    let Some(apo_dir) = detect_equalizer_apo_dir() else {
        return crate::EqualizerApoStatus {
            installed: false,
            config_path: None,
            profile: profile.clone(),
            last_error: None,
        };
    };

    let eq_file = apo_dir.join("rgb4all_eq.txt");
    let mut lines = vec![
        "# Managed by rgb4all".to_string(),
        "Device: all".to_string(),
        "Channel: all".to_string(),
    ];
    if profile.enabled {
        if profile.voice_eq_enabled {
            lines.push("Stage: capture".to_string());
            lines.push(format!("Preamp: {:.1} dB", profile.voice_preamp_db.clamp(-20.0, 20.0)));
            if profile.voice_hpf_hz >= 20.0 {
                lines.push(format!(
                    "Filter: ON HP Fc {:.0} Hz Q 0.707",
                    profile.voice_hpf_hz.clamp(20.0, 2000.0)
                ));
            }
            if profile.voice_lpf_hz >= 500.0 {
                lines.push(format!(
                    "Filter: ON LP Fc {:.0} Hz Q 0.707",
                    profile.voice_lpf_hz.clamp(500.0, 20000.0)
                ));
            }
            let low_hz = profile.voice_low_hz.clamp(60.0, 500.0);
            let mid_hz = profile.voice_mid_hz.clamp(200.0, 2500.0);
            let high_hz = profile.voice_high_hz.clamp(1500.0, 10000.0);
            // Use Low-Shelf (LSC) and High-Shelf (HSC) so Blue VO!CE tonal shifts are unmistakably audible.
            lines.push(format!(
                "Filter: ON LSC Fc {low_hz:.0} Hz Gain {:.1} dB",
                profile.voice_low_db.clamp(-15.0, 15.0)
            ));
            lines.push(format!(
                "Filter: ON PK Fc {mid_hz:.0} Hz Gain {:.1} dB Q 1.0",
                profile.voice_mid_db.clamp(-15.0, 15.0)
            ));
            lines.push(format!(
                "Filter: ON HSC Fc {high_hz:.0} Hz Gain {:.1} dB",
                profile.voice_high_db.clamp(-15.0, 15.0)
            ));
        }
        if profile.headphone_eq_enabled || profile.surround_enabled {
            lines.push("Stage: post-mix".to_string());
            if profile.headphone_eq_enabled {
                let mut max_boost = profile.bass_db.max(profile.treble_db).max(0.0);
                for &b in &profile.bands_5 {
                    if b > max_boost {
                        max_boost = b;
                    }
                }
                if max_boost > 0.5 {
                    lines.push(format!("Preamp: -{:.1} dB", (max_boost * 0.75).min(9.0)));
                }
                lines.push(format!(
                    "Filter: ON LSC Fc 105 Hz Gain {:.1} dB",
                    profile.bass_db.clamp(-12.0, 12.0)
                ));
                lines.push(format!(
                    "Filter: ON HSC Fc 7500 Hz Gain {:.1} dB",
                    profile.treble_db.clamp(-12.0, 12.0)
                ));
                lines.push(format!(
                    "GraphicEQ: 64 {:.1}; 250 {:.1}; 1000 {:.1}; 4000 {:.1}; 16000 {:.1}",
                    profile.bands_5[0].clamp(-12.0, 12.0),
                    profile.bands_5[1].clamp(-12.0, 12.0),
                    profile.bands_5[2].clamp(-12.0, 12.0),
                    profile.bands_5[3].clamp(-12.0, 12.0),
                    profile.bands_5[4].clamp(-12.0, 12.0),
                ));
            }
            if profile.surround_enabled {
                let cross = profile
                    .surround_crossfeed
                    .unwrap_or(match profile.super_stereo.as_str() {
                        "wide" => -0.28,
                        "front" => 0.14,
                        "traditional" => 0.08,
                        _ => match profile.surround_mode.as_str() {
                            "entertainment" => -0.18,
                            "sports" => -0.10,
                            _ => -0.22,
                        },
                    })
                    .clamp(-0.35, 0.25);
                // Equalizer APO Copy syntax only accepts '+' (negative coefficients use '+-').
                if cross >= 0.0 {
                    lines.push(format!("Copy: L=L+{cross:.2}*R R=R+{cross:.2}*L"));
                } else {
                    let neg = -cross;
                    lines.push(format!("Copy: L=L+-{neg:.2}*R R=R+-{neg:.2}*L"));
                }
            }
        }
    } else {
        lines.push("# Bypassed".to_string());
    }

    let mut last_error = None;
    if let Err(e) = std::fs::write(&eq_file, lines.join("\r\n") + "\r\n") {
        last_error = Some(e.to_string());
    } else {
        let main_cfg = apo_dir.join("config.txt");
        let existing = std::fs::read_to_string(&main_cfg).unwrap_or_default();
        let sync_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let mut kept: Vec<&str> = existing
            .lines()
            .filter(|l| !l.trim_start().starts_with("# rgb4all-sync:"))
            .collect();
        if !kept.iter().any(|l| l.trim() == "Include: rgb4all_eq.txt") {
            kept.push("Include: rgb4all_eq.txt");
        }
        let sync_tag = format!("# rgb4all-sync: {sync_ms}");
        kept.push(&sync_tag);
        let _ = std::fs::write(&main_cfg, kept.join("\r\n") + "\r\n");
    }

    crate::EqualizerApoStatus {
        installed: true,
        config_path: Some(eq_file.display().to_string()),
        profile: profile.clone(),
        last_error,
    }
}

pub fn launch_equalizer_apo_device_selector() -> anyhow::Result<String> {
    #[cfg(windows)]
    {
        let mut bases = Vec::new();
        if let Ok(pf) = std::env::var("ProgramFiles") {
            bases.push(std::path::PathBuf::from(pf).join("EqualizerAPO"));
        }
        bases.push(std::path::PathBuf::from(r"C:\Program Files\EqualizerAPO"));
        for base in bases {
            for exe in ["DeviceSelector.exe", "Configurator.exe"] {
                let p = base.join(exe);
                if p.is_file() {
                    let mut cmd = std::process::Command::new(&p);
                    cmd.current_dir(&base);
                    let plat = base.join("platforms");
                    if plat.is_dir() {
                        cmd.env("QT_QPA_PLATFORM_PLUGIN_PATH", &plat);
                    }
                    cmd.spawn()?;
                    return Ok(p.display().to_string());
                }
            }
        }
        anyhow::bail!("Equalizer APO DeviceSelector.exe not found");
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Windows only")
    }
}

mod mic_recorder {
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex, OnceLock,
    };

    type MicWavResult = anyhow::Result<(Vec<u8>, String)>;

    struct ActiveMicSession {
        stop_flag: Arc<AtomicBool>,
        done_rx: mpsc::Receiver<MicWavResult>,
    }

    static SESSION: OnceLock<Mutex<Option<ActiveMicSession>>> = OnceLock::new();

    #[cfg(windows)]
    fn build_wav_bytes(pcm: &[u8], sample_rate: u32, channels: u16, bits: u16) -> Vec<u8> {
        let byte_rate = sample_rate * (channels as u32) * ((bits / 8) as u32);
        let block_align = channels * (bits / 8);
        let data_len = pcm.len() as u32;
        let riff_len = 36u32.saturating_add(data_len);
        let mut out = Vec::with_capacity(44 + pcm.len());
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_len.to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(pcm);
        out
    }

    pub fn start(device_hint: Option<String>) -> anyhow::Result<String> {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Media::Audio::{
                waveInAddBuffer, waveInClose, waveInGetDevCapsW, waveInGetNumDevs, waveInOpen,
                waveInPrepareHeader, waveInReset, waveInStart, waveInStop, waveInUnprepareHeader,
                HWAVEIN, WAVEFORMATEX, WAVEHDR, WAVEINCAPSW, WAVE_FORMAT_PCM, WAVE_MAPPER,
            };

            let mtx = SESSION.get_or_init(|| Mutex::new(None));
            let mut guard = mtx.lock().map_err(|_| anyhow::anyhow!("Mic lock poisoned"))?;
            if let Some(prev) = guard.take() {
                prev.stop_flag.store(true, Ordering::SeqCst);
                let _ = prev.done_rx.recv_timeout(std::time::Duration::from_secs(2));
            }

            // Locate best matching capture endpoint (e.g. Logitech PRO X / G733) or fall back to WAVE_MAPPER
            let mut chosen_id: u32 = WAVE_MAPPER;
            let mut chosen_name = "Windows Default Microphone".to_string();
            unsafe {
                let count = waveInGetNumDevs();
                let hint_low = device_hint
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                for idx in 0..count {
                    let mut caps: WAVEINCAPSW = std::mem::zeroed();
                    let rc = waveInGetDevCapsW(
                        idx as usize,
                        &mut caps,
                        std::mem::size_of::<WAVEINCAPSW>() as u32,
                    );
                    if rc == 0 {
                        let pname = caps.szPname;
                        let nul = pname.iter().position(|&c| c == 0).unwrap_or(pname.len());
                        let name = String::from_utf16_lossy(&pname[..nul]);
                        let low = name.to_ascii_lowercase();
                        let matches_hint = (!hint_low.is_empty()
                            && (low.contains("pro x")
                                || low.contains("g733")
                                || low.contains("logitech")
                                || hint_low.split_whitespace().any(|w| w.len() >= 4 && low.contains(w))))
                            || low.contains("pro x")
                            || low.contains("logitech");
                        if matches_hint {
                            chosen_id = idx;
                            chosen_name = name;
                            break;
                        }
                    }
                }
            }

            let stop_flag = Arc::new(AtomicBool::new(false));
            let stop_clone = Arc::clone(&stop_flag);
            let (ready_tx, ready_rx) = mpsc::channel::<anyhow::Result<String>>();
            let (done_tx, done_rx) = mpsc::channel::<MicWavResult>();
            let dev_label = chosen_name.clone();

            std::thread::spawn(move || unsafe {
                let sample_rate = 48_000u32;
                let channels = 1u16;
                let bits = 16u16;
                let block_align = channels * (bits / 8);
                let wfx = WAVEFORMATEX {
                    wFormatTag: WAVE_FORMAT_PCM as u16,
                    nChannels: channels,
                    nSamplesPerSec: sample_rate,
                    nAvgBytesPerSec: sample_rate * (block_align as u32),
                    nBlockAlign: block_align,
                    wBitsPerSample: bits,
                    cbSize: 0,
                };
                let mut hwi: HWAVEIN = std::ptr::null_mut();
                let mut rc = waveInOpen(&mut hwi, chosen_id, &wfx, 0, 0, 0);
                if rc != 0 && chosen_id != WAVE_MAPPER {
                    rc = waveInOpen(&mut hwi, WAVE_MAPPER, &wfx, 0, 0, 0);
                }
                if rc != 0 {
                    let _ = ready_tx.send(Err(anyhow::anyhow!("waveInOpen failed (MMRESULT={rc})")));
                    return;
                }

                // Allocate 45 seconds of 48kHz 16-bit mono PCM (~4.32 MB)
                let max_bytes = (sample_rate as usize) * 2 * 45;
                let mut pcm_buf = vec![0u8; max_bytes];
                let mut hdr: WAVEHDR = std::mem::zeroed();
                hdr.lpData = pcm_buf.as_mut_ptr();
                hdr.dwBufferLength = max_bytes as u32;

                let hdr_size = std::mem::size_of::<WAVEHDR>() as u32;
                if waveInPrepareHeader(hwi, &mut hdr, hdr_size) != 0
                    || waveInAddBuffer(hwi, &mut hdr, hdr_size) != 0
                    || waveInStart(hwi) != 0
                {
                    let _ = waveInClose(hwi);
                    let _ = ready_tx.send(Err(anyhow::anyhow!("waveInStart failed")));
                    return;
                }

                let _ = ready_tx.send(Ok(dev_label.clone()));

                let started = std::time::Instant::now();
                while !stop_clone.load(Ordering::SeqCst) && started.elapsed().as_secs() < 44 {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }

                let _ = waveInStop(hwi);
                let _ = waveInReset(hwi);
                let recorded = (hdr.dwBytesRecorded as usize).min(pcm_buf.len());
                let _ = waveInUnprepareHeader(hwi, &mut hdr, hdr_size);
                let _ = waveInClose(hwi);

                let wav = build_wav_bytes(&pcm_buf[..recorded], sample_rate, channels, bits);
                let _ = done_tx.send(Ok((wav, dev_label)));
            });

            let opened_label = ready_rx
                .recv_timeout(std::time::Duration::from_secs(3))
                .map_err(|_| anyhow::anyhow!("Timed out opening Windows audio capture device"))??;
            *guard = Some(ActiveMicSession { stop_flag, done_rx });
            Ok(opened_label)
        }
        #[cfg(not(windows))]
        {
            let _ = device_hint;
            anyhow::bail!("Native WAV recording is Windows-only")
        }
    }

    pub fn stop() -> anyhow::Result<(Vec<u8>, String)> {
        let mtx = SESSION.get_or_init(|| Mutex::new(None));
        let mut guard = mtx.lock().map_err(|_| anyhow::anyhow!("Mic lock poisoned"))?;
        let Some(sess) = guard.take() else {
            anyhow::bail!("No active microphone recording session");
        };
        sess.stop_flag.store(true, Ordering::SeqCst);
        sess.done_rx
            .recv_timeout(std::time::Duration::from_secs(4))
            .map_err(|_| anyhow::anyhow!("Timed out finalizing WAV recording"))?
    }
}

pub fn start_native_mic_recording(device_hint: Option<String>) -> anyhow::Result<String> {
    mic_recorder::start(device_hint)
}

pub fn stop_native_mic_recording() -> anyhow::Result<(Vec<u8>, String)> {
    mic_recorder::stop()
}

pub fn local_computer_slug() -> String {
    let raw = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "PC".to_string());
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "PC".to_string()
    } else {
        trimmed.chars().take(24).collect()
    }
}

pub fn local_datetime_stamp() -> String {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTimeWin {
            w_year: u16,
            w_month: u16,
            w_day_of_week: u16,
            w_day: u16,
            w_hour: u16,
            w_minute: u16,
            w_second: u16,
            w_milliseconds: u16,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
        }
        let mut st = SystemTimeWin {
            w_year: 2026,
            w_month: 1,
            w_day_of_week: 0,
            w_day: 1,
            w_hour: 0,
            w_minute: 0,
            w_second: 0,
            w_milliseconds: 0,
        };
        unsafe {
            GetLocalTime(&mut st);
        }
        format!(
            "{:04}-{:02}-{:02}_{:02}-{:02}",
            st.w_year, st.w_month, st.w_day, st.w_hour, st.w_minute
        )
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let days = (secs / 86_400) as i64;
        let sod = secs % 86_400;
        let hour = sod / 3_600;
        let min = (sod % 3_600) / 60;
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = if m <= 2 { y + 1 } else { y };
        format!("{year:04}-{m:02}-{d:02}_{hour:02}-{min:02}")
    }
}

/// Append `_<COMPUTERNAME>_YYYY-MM-DD_HH-MM` before the file extension for exported files.
pub fn stamp_export_filename(base_name: &str) -> String {
    let file_only = std::path::Path::new(base_name)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("rgb4all-export.json");
    let pc = local_computer_slug();
    let ts = local_datetime_stamp();
    match file_only.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
            format!("{stem}_{pc}_{ts}.{ext}")
        }
        _ => format!("{file_only}_{pc}_{ts}"),
    }
}

/// Returns elapsed duration since last OS keyboard/mouse input (`GetLastInputInfo` + `GetTickCount64`).
/// Returns `None` on non-Windows hosts or if the Win32 call fails.
pub fn system_idle_duration() -> Option<std::time::Duration> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

        #[link(name = "kernel32")]
        extern "system" {
            fn GetTickCount64() -> u64;
        }

        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let ok = unsafe { GetLastInputInfo(&mut lii) };
        if ok == 0 {
            return None;
        }
        let now_ms = unsafe { GetTickCount64() } as u32;
        let idle_ms = now_ms.wrapping_sub(lii.dwTime);
        Some(std::time::Duration::from_millis(u64::from(idle_ms)))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Validate an external URL strictly (`http://` or `https://` only, no control or whitespace chars).
pub fn validate_external_url(url: &str) -> std::result::Result<&str, String> {
    if url.chars().any(|c| c.is_control()) {
        return Err("URL contains control characters".to_string());
    }
    let trimmed = url.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| "Only http/https URLs are allowed".to_string())?;
    if rest.is_empty() {
        return Err("URL host is missing".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return Err("URL contains whitespace".to_string());
    }
    Ok(trimmed)
}

/// Open a validated `http://` or `https://` URL without invoking a command shell.
pub fn open_external_url(url: &str) -> std::result::Result<(), String> {
    let valid = validate_external_url(url)?;
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};

        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }
        const SW_SHOWNORMAL: i32 = 1;

        let op: Vec<u16> = std::ffi::OsStr::new("open")
            .encode_wide()
            .chain(Some(0))
            .collect();
        let target: Vec<u16> = std::ffi::OsStr::new(valid)
            .encode_wide()
            .chain(Some(0))
            .collect();
        let rc = unsafe {
            ShellExecuteW(
                null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        if rc <= 32 {
            return Err(format!("ShellExecuteW failed (code {rc})"));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        #[cfg(target_os = "macos")]
        let launcher = "open";
        #[cfg(not(target_os = "macos"))]
        let launcher = "xdg-open";
        std::process::Command::new(launcher)
            .arg(valid)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorWorkRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    pub primary: bool,
}

/// Enumerate display monitor work areas (physical pixels + effective DPI), sorted primary-first.
pub fn enumerate_monitor_work_rects() -> Vec<MonitorWorkRect> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{LPARAM, RECT};
        use windows_sys::Win32::Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
        };

        const MONITORINFOF_PRIMARY: u32 = 1;
        type GetDpiForMonitorFn =
            unsafe extern "system" fn(HMONITOR, i32, *mut u32, *mut u32) -> i32;

        struct EnumCtx {
            monitors: Vec<MonitorWorkRect>,
            get_dpi: Option<GetDpiForMonitorFn>,
        }

        unsafe extern "system" fn enum_cb(
            hmon: HMONITOR,
            _hdc: HDC,
            _rc: *mut RECT,
            lparam: LPARAM,
        ) -> i32 {
            if lparam == 0 {
                return 1;
            }
            let ctx = &mut *(lparam as *mut EnumCtx);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                let width = (mi.rcWork.right - mi.rcWork.left).max(0) as u32;
                let height = (mi.rcWork.bottom - mi.rcWork.top).max(0) as u32;
                if width > 0 && height > 0 {
                    let mut dpi = 96u32;
                    if let Some(get_dpi) = ctx.get_dpi {
                        let mut dx = 0u32;
                        let mut dy = 0u32;
                        if get_dpi(hmon, 0, &mut dx, &mut dy) == 0 && dx > 0 {
                            dpi = dx;
                        }
                    }
                    ctx.monitors.push(MonitorWorkRect {
                        x: mi.rcWork.left,
                        y: mi.rcWork.top,
                        width,
                        height,
                        dpi,
                        primary: (mi.dwFlags & MONITORINFOF_PRIMARY) != 0,
                    });
                }
            }
            1
        }

        let shcore_lib = unsafe { libloading::Library::new("shcore.dll") }.ok();
        let get_dpi: Option<GetDpiForMonitorFn> = shcore_lib.as_ref().and_then(|lib| unsafe {
            lib.get::<GetDpiForMonitorFn>(b"GetDpiForMonitor\0")
                .ok()
                .map(|sym| *sym)
        });

        let mut ctx = EnumCtx {
            monitors: Vec::new(),
            get_dpi,
        };
        unsafe {
            let _ = EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                Some(enum_cb),
                &mut ctx as *mut EnumCtx as LPARAM,
            );
        }
        drop(shcore_lib);
        ctx.monitors.sort_by_key(|m| !m.primary);
        ctx.monitors
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_flag_parser_ignores_normal_args() {
        let args = vec!["rgb4all.exe".into(), "serve".into()];
        assert!(!run_cleanup_if_requested(&args));
    }

    #[test]
    fn cleanup_file_removes_temp_file() {
        let p = std::env::temp_dir().join(format!("rgb4all-cleanup-test-{}.tmp", std::process::id()));
        std::fs::write(&p, b"temp").unwrap();
        let args = vec![
            "rgb4all.exe".into(),
            "--cleanup-file".into(),
            p.display().to_string(),
        ];
        assert!(run_cleanup_if_requested(&args));
        assert!(!p.exists());
    }

    #[test]
    fn export_filename_stamps_computer_and_datetime() {
        let out = stamp_export_filename("User Hardware Report.json");
        assert!(out.starts_with("User Hardware Report_"));
        assert!(out.ends_with(".json"));
        let wav = stamp_export_filename("rgb4all-mic-Broadcaster_1.wav");
        assert!(wav.starts_with("rgb4all-mic-Broadcaster_1_"));
        assert!(wav.ends_with(".wav"));
    }

    #[test]
    fn validate_external_url_allows_clean_http_https_and_rejects_injection() {
        assert_eq!(
            validate_external_url("https://github.com/Ohannesburger/rgb4all"),
            Ok("https://github.com/Ohannesburger/rgb4all")
        );
        assert_eq!(
            validate_external_url("  http://127.0.0.1:7878/  "),
            Ok("http://127.0.0.1:7878/")
        );
        assert!(validate_external_url("file:///C:/Windows/win.ini").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("https://example.com & calc.exe").is_err());
        assert!(validate_external_url("https://example.com\ncalc.exe").is_err());
        assert!(validate_external_url("https://example.com\r\n").is_err());
        assert!(validate_external_url("https://example.com\0").is_err());
        assert!(validate_external_url("https://").is_err());
        assert!(open_external_url("javascript:alert(1)").is_err());
        assert!(open_external_url("https://example.com & calc.exe").is_err());
    }

    #[test]
    fn b64_encode_is_public_and_roundtrips() {
        assert_eq!(b64_encode(b"rgb4all"), "cmdiNGFsbA==");
        assert_eq!(b64_decode("cmdiNGFsbA==").as_deref(), Some(b"rgb4all".as_slice()));
    }
}
