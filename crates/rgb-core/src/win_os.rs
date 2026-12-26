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
                    focus_existing_rgb4all_window();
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

#[cfg(windows)]
fn focus_existing_rgb4all_window() {
    use windows_sys::Win32::Foundation::{CloseHandle, HWND};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow,
        ShowWindow, SW_RESTORE,
    };

    unsafe extern "system" fn enum_cb(hwnd: HWND, _lparam: isize) -> i32 {
        if IsWindowVisible(hwnd) == 0 {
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
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
                return 0;
            }
        }
        1
    }

    unsafe {
        EnumWindows(Some(enum_cb), 0);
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
                                if should_kill {
                                    if TerminateProcess(h, 0) != 0 {
                                        let _ = WaitForSingleObject(h, 3000);
                                        killed += 1;
                                    }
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
            fn GlobalLock(hmem: *mut c_void) -> *const u16;
            fn GlobalUnlock(hmem: *mut c_void) -> i32;
        }

        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT);
            let out = if !h.is_null() {
                let ptr = GlobalLock(h);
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
            fn GlobalLock(hmem: *mut c_void) -> *mut u16;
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
            let ptr = GlobalLock(h);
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

        let filter: Vec<u16> = OsStr::new("JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0")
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
        let _ = title;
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

/// Read system physical RAM utilization (0.0..=100.0) using Win32 `GlobalMemoryStatusEx`.
pub fn read_ram_usage_pct() -> Option<f32> {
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
        if ok != 0 {
            return Some(status.dw_memory_load.min(100) as f32);
        }
        None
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

/// Read NVIDIA GPU power draw (Watts) and GPU utilization (%) via dynamic `nvml.dll`.
/// Returns `(power_w, utilization_pct)`.
pub fn read_nvml_power_and_load() -> (Option<f32>, Option<f32>) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::sync::OnceLock;

        #[repr(C)]
        struct NvmlUtilization {
            gpu: u32,
            memory: u32,
        }
        type FnInit = unsafe extern "C" fn() -> i32;
        type FnGetHandle = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
        type FnGetPower = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
        type FnGetUtil = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;

        struct NvmlApi {
            get_handle: FnGetHandle,
            get_power: FnGetPower,
            get_util: FnGetUtil,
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
            let h = LoadLibraryA(b"nvml.dll\0".as_ptr() as *const i8);
            if h.is_null() {
                return None;
            }
            let init_p = GetProcAddress(h, b"nvmlInit_v2\0".as_ptr() as *const i8);
            let handle_p = GetProcAddress(h, b"nvmlDeviceGetHandleByIndex_v2\0".as_ptr() as *const i8);
            let power_p = GetProcAddress(h, b"nvmlDeviceGetPowerUsage\0".as_ptr() as *const i8);
            let util_p = GetProcAddress(h, b"nvmlDeviceGetUtilizationRates\0".as_ptr() as *const i8);
            if init_p.is_null() || handle_p.is_null() || power_p.is_null() || util_p.is_null() {
                return None;
            }
            let init_fn: FnInit = std::mem::transmute(init_p);
            if init_fn() != 0 {
                return None;
            }
            Some(NvmlApi {
                get_handle: std::mem::transmute(handle_p),
                get_power: std::mem::transmute(power_p),
                get_util: std::mem::transmute(util_p),
            })
        });
        let Some(api) = api.as_ref() else {
            return (None, None);
        };
        unsafe {
            let mut dev: *mut c_void = std::ptr::null_mut();
            if (api.get_handle)(0, &mut dev) != 0 || dev.is_null() {
                return (None, None);
            }
            let mut mw: u32 = 0;
            let power_w = if (api.get_power)(dev, &mut mw) == 0 && mw > 0 {
                Some(mw as f32 / 1000.0)
            } else {
                None
            };
            let mut util = NvmlUtilization { gpu: 0, memory: 0 };
            let load_pct = if (api.get_util)(dev, &mut util) == 0 {
                Some(util.gpu.min(100) as f32)
            } else {
                None
            };
            (power_w, load_pct)
        }
    }
    #[cfg(not(windows))]
    {
        (None, None)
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
}
