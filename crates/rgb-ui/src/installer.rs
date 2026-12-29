use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const UNINSTALL_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rgb4all";
pub const STARTUP_RUN_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
pub const STARTUP_RUN_VALUE: &str = "rgb4all";

#[derive(Debug, Clone, Default)]
pub struct SetupStatus {
    pub target_dir: PathBuf,
    pub is_elevated: bool,
    pub daemon_installed: bool,
    pub ui_installed: bool,
    pub startup_task_enabled: bool,
    pub start_menu_shortcut: bool,
    pub desktop_shortcut: bool,
    pub uninstall_reg_present: bool,
    pub pawnio_dll: bool,
    pub pawnio_intel: bool,
    pub pawnio_amd: bool,
    pub nvapi_dll: bool,
    pub source_daemon_exe: Option<PathBuf>,
    pub source_ui_exe: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub target_dir: PathBuf,
    pub enable_startup: bool,
    pub create_start_menu: bool,
    pub create_desktop_shortcut: bool,
    pub fix_conflicts: bool,
    pub launch_daemon_after: bool,
}

impl Default for InstallPlan {
    fn default() -> Self {
        Self {
            target_dir: detect_active_install_dir(),
            enable_startup: true,
            create_start_menu: true,
            create_desktop_shortcut: true,
            fix_conflicts: false,
            launch_daemon_after: true,
        }
    }
}

pub fn detect_active_install_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let low = dir.display().to_string().to_ascii_lowercase();
            let looks_installed = dir.join("uninstall.exe").is_file()
                || dir.join("config.example.toml").is_file()
                || dir.join("config.toml").is_file()
                || low.contains("program files")
                || low.ends_with("\\rgb4all");
            if looks_installed {
                return dir.to_path_buf();
            }
        }
    }
    default_install_dir(false)
}

#[derive(Debug, Clone)]
pub struct UninstallPlan {
    pub target_dir: PathBuf,
    pub keep_user_config: bool,
}

#[derive(Debug, Clone)]
pub struct InstallReport {
    pub summary: String,
    pub target_dir: PathBuf,
    pub log_path: PathBuf,
    pub steps: Vec<(bool, String)>,
}

pub fn load_install_log(dir: &Path) -> Vec<(bool, String)> {
    let log_path = dir.join("install.log");
    let Ok(txt) = std::fs::read_to_string(&log_path) else {
        return Vec::new();
    };
    txt.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let low = l.to_ascii_lowercase();
            let ok = low.contains("verified")
                || low.contains("installed ")
                || low.contains("started ")
                || low.contains("shortcut")
                || low.contains("registered");
            (ok, l.to_string())
        })
        .collect()
}

pub fn open_install_log(dir: &Path) {
    let log_path = dir.join("install.log");
    let target = if log_path.is_file() {
        log_path
    } else {
        dir.to_path_buf()
    };
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let t: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
        unsafe {
            ShellExecuteW(
                null_mut(),
                op.as_ptr(),
                t.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&target).spawn();
    }
}

pub fn default_install_dir(system_wide: bool) -> PathBuf {
    if system_wide {
        if let Ok(pf) = std::env::var("ProgramFiles") {
            return PathBuf::from(pf).join("rgb4all");
        }
        return PathBuf::from(r"C:\Program Files\rgb4all");
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("rgb4all");
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join("AppData").join("Local").join("rgb4all");
    }
    PathBuf::from("rgb4all-install")
}

fn configure_hidden_cmd(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn start_menu_dir() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(|appdata| {
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("rgb4all")
    })
}

fn legacy_start_menu_lnk() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(|appdata| {
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("rgb4all.lnk")
    })
}

fn desktop_lnk() -> Option<PathBuf> {
    std::env::var("USERPROFILE")
        .ok()
        .map(|home| PathBuf::from(home).join("Desktop").join("rgb4all.lnk"))
}

pub fn locate_source_binaries(target_dir: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
    let daemon_name = if cfg!(windows) { "rgb4all.exe" } else { "rgb4all" };
    let ui_name = if cfg!(windows) {
        "rgb4all-ui.exe"
    } else {
        "rgb4all-ui"
    };

    let cur_exe = std::env::current_exe().ok().filter(|p| p.is_file());
    let cur_dir = cur_exe.as_ref().and_then(|p| p.parent().map(Path::to_path_buf));
    let cur_is_separate_ui = cur_exe
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(ui_name));

    let ui_src = if cur_is_separate_ui {
        cur_exe.clone()
    } else {
        cur_dir
            .as_ref()
            .map(|d| d.join(ui_name))
            .filter(|p| p.is_file())
    };

    let mut daemon_candidates = Vec::new();
    if !cur_is_separate_ui {
        if let Some(ref exe) = cur_exe {
            daemon_candidates.push(exe.clone());
        }
    }
    if let Some(ref d) = cur_dir {
        daemon_candidates.push(d.join(daemon_name));
    }
    daemon_candidates.push(PathBuf::from(daemon_name));
    daemon_candidates.push(target_dir.join(daemon_name));

    let daemon_src = daemon_candidates.into_iter().find(|p| p.is_file());
    (daemon_src, ui_src)
}

pub fn probe_setup_status(target_dir: &Path) -> SetupStatus {
    let daemon_name = if cfg!(windows) { "rgb4all.exe" } else { "rgb4all" };
    let ui_name = if cfg!(windows) {
        "rgb4all-ui.exe"
    } else {
        "rgb4all-ui"
    };

    let daemon_installed = target_dir.join(daemon_name).is_file();
    let ui_installed = target_dir.join(ui_name).is_file();

    let startup_task_enabled = query_startup_task_exists();
    let uninstall_reg_present = query_uninstall_registry_exists();

    let start_menu_shortcut = start_menu_dir()
        .map(|d| d.join("rgb4all.lnk").is_file())
        .unwrap_or(false)
        || legacy_start_menu_lnk().map(|p| p.is_file()).unwrap_or(false);
    let desktop_shortcut = desktop_lnk().map(|p| p.is_file()).unwrap_or(false);

    let mut pawn_dirs = vec![target_dir.to_path_buf(), PathBuf::from(".")];
    if let Ok(cur) = std::env::current_exe() {
        if let Some(p) = cur.parent() {
            pawn_dirs.push(p.to_path_buf());
            if let Some(gp) = p.parent() {
                pawn_dirs.push(gp.join("pawnio_modules"));
                if let Some(ggp) = gp.parent() {
                    pawn_dirs.push(ggp.join("pawnio_modules"));
                    if let Some(root) = ggp.parent() {
                        pawn_dirs.push(root.join("pawnio_modules"));
                    }
                }
            }
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        pawn_dirs.push(PathBuf::from(&pf).join("PawnIO"));
        pawn_dirs.push(PathBuf::from(pf).join("PawnIO").join("modules"));
    }
    pawn_dirs.push(PathBuf::from(r"C:\Program Files\PawnIO"));

    let has_mod = |f: &str| pawn_dirs.iter().any(|d| d.join(f).is_file());
    let nvapi_dll = std::env::var("SystemRoot")
        .map(|w| PathBuf::from(w).join("System32").join("nvapi64.dll").is_file())
        .unwrap_or_else(|_| Path::new(r"C:\Windows\System32\nvapi64.dll").is_file());

    let (source_daemon_exe, source_ui_exe) = locate_source_binaries(target_dir);

    SetupStatus {
        target_dir: target_dir.to_path_buf(),
        is_elevated: is_process_elevated(),
        daemon_installed,
        ui_installed,
        startup_task_enabled,
        start_menu_shortcut,
        desktop_shortcut,
        uninstall_reg_present,
        pawnio_dll: has_mod("PawnIOLib.dll"),
        pawnio_intel: has_mod("SmbusI801.bin"),
        pawnio_amd: has_mod("SmbusPIIX4.bin"),
        nvapi_dll,
        source_daemon_exe,
        source_ui_exe,
    }
}

pub fn is_process_elevated() -> bool {
    #[cfg(windows)]
    {
        use std::ptr::null_mut;
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        use windows_sys::Win32::Security::{
            GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        unsafe {
            let mut token: HANDLE = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                (&mut elevation as *mut TOKEN_ELEVATION).cast(),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            );
            CloseHandle(token);
            ok != 0 && elevation.TokenIsElevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn relaunch_as_admin(arg: &str) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
        let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
        let params: Vec<u16> = OsStr::new(arg).encode_wide().chain(Some(0)).collect();
        let dir_w: Option<Vec<u16>> = exe
            .parent()
            .map(|p| p.as_os_str().encode_wide().chain(Some(0)).collect());
        let dir_ptr = dir_w.as_ref().map_or(null(), |v| v.as_ptr());

        let res = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                dir_ptr,
                SW_SHOWNORMAL,
            )
        };
        (res as isize) > 32
    }
    #[cfg(not(windows))]
    {
        let _ = arg;
        false
    }
}

fn query_startup_task_exists() -> bool {
    #[cfg(windows)]
    {
        let mut reg_cmd = Command::new("reg");
        let reg_ok = configure_hidden_cmd(&mut reg_cmd)
            .args(["query", STARTUP_RUN_REG_KEY, "/v", STARTUP_RUN_VALUE])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if reg_ok {
            return true;
        }

        let mut cmd = Command::new("schtasks");
        configure_hidden_cmd(&mut cmd).args(["/Query", "/TN", "rgb4all"]);
        cmd.output().map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn query_uninstall_registry_exists() -> bool {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("reg");
        configure_hidden_cmd(&mut cmd).args(["query", UNINSTALL_REG_KEY]);
        cmd.output().map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn set_startup_task(target_dir: &Path, enable: bool) -> Result<()> {
    #[cfg(not(windows))]
    {
        let _ = (target_dir, enable);
        Ok(())
    }
    #[cfg(windows)]
    {
        if !enable {
            let mut reg_del = Command::new("reg");
            let _ = configure_hidden_cmd(&mut reg_del)
                .args(["delete", STARTUP_RUN_REG_KEY, "/v", STARTUP_RUN_VALUE, "/f"])
                .output();
            let mut cmd = Command::new("schtasks");
            let _ = configure_hidden_cmd(&mut cmd)
                .args(["/Delete", "/TN", "rgb4all", "/F"])
                .output();
            return Ok(());
        }

        let daemon_exe = if target_dir.join("rgb4all.exe").is_file() {
            target_dir.join("rgb4all.exe")
        } else if let Some(cur) = std::env::current_exe().ok().filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("rgb4all.exe"))
        }) {
            cur
        } else if let Some(found) = locate_source_binaries(target_dir).0.filter(|p| p.is_file()) {
            found
        } else {
            bail!("rgb4all.exe not found in {}", target_dir.display());
        };
        let tr_cmd = format!("\"{}\" serve", daemon_exe.display());

        if is_process_elevated() {
            let mut hi = Command::new("schtasks");
            let out_hi = configure_hidden_cmd(&mut hi)
                .args([
                    "/Create", "/TN", "rgb4all", "/TR", &tr_cmd, "/SC", "ONLOGON", "/RL", "HIGHEST",
                    "/F",
                ])
                .output()?;
            if out_hi.status.success() {
                let mut reg_del = Command::new("reg");
                let _ = configure_hidden_cmd(&mut reg_del)
                    .args(["delete", STARTUP_RUN_REG_KEY, "/v", STARTUP_RUN_VALUE, "/f"])
                    .output();
                return Ok(());
            }
        }

        let mut reg_add = Command::new("reg");
        let out_reg = configure_hidden_cmd(&mut reg_add)
            .args([
                "add",
                STARTUP_RUN_REG_KEY,
                "/v",
                STARTUP_RUN_VALUE,
                "/t",
                "REG_SZ",
                "/d",
                &tr_cmd,
                "/f",
            ])
            .output()?;
        if out_reg.status.success() {
            let mut sch_del = Command::new("schtasks");
            let _ = configure_hidden_cmd(&mut sch_del)
                .args(["/Delete", "/TN", "rgb4all", "/F"])
                .output();
            return Ok(());
        }
        bail!(
            "startup registration failed: {}",
            String::from_utf8_lossy(&out_reg.stderr).trim()
        );
    }
}

pub fn perform_install(plan: &InstallPlan) -> Result<InstallReport> {
    let target = &plan.target_dir;
    let mut steps: Vec<(bool, String)> = Vec::new();
    std::fs::create_dir_all(target)
        .with_context(|| format!("Failed to create directory {}", target.display()))?;
    steps.push((false, format!("Target folder: {}", target.display())));

    let (daemon_src, ui_src) = locate_source_binaries(target);
    let ui_name = if cfg!(windows) {
        "rgb4all-ui.exe"
    } else {
        "rgb4all-ui"
    };
    let daemon_name = if cfg!(windows) { "rgb4all.exe" } else { "rgb4all" };

    // Only stop processes running inside `target` so portable live instances elsewhere stay untouched
    let stopped = rgb_core::win_os::terminate_rgb4all_processes(Some(target), true);
    if stopped > 0 {
        steps.push((false, format!("Stopped {stopped} running rgb4all process(es) in target folder.")));
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    let dst_ui = target.join(ui_name);
    if let Some(ref src) = ui_src {
        if !same_path(src, &dst_ui) {
            std::fs::copy(src, &dst_ui)
                .with_context(|| format!("Failed to copy {} to {}", src.display(), dst_ui.display()))?;
            steps.push((true, format!("Installed {}", dst_ui.display())));
        } else {
            steps.push((true, format!("Verified {}", dst_ui.display())));
        }
    }

    let dst_daemon = target.join(daemon_name);
    let mut daemon_copied = dst_daemon.is_file();
    if let Some(ref src) = daemon_src {
        if !same_path(src, &dst_daemon) {
            std::fs::copy(src, &dst_daemon).with_context(|| {
                format!("Failed to copy {} to {}", src.display(), dst_daemon.display())
            })?;
            steps.push((true, format!("Installed {}", dst_daemon.display())));
        } else {
            steps.push((true, format!("Verified {}", dst_daemon.display())));
        }
        daemon_copied = true;
    }

    // Copy config.example.toml / config.toml (preserving user's existing config.toml)
    if let Some(src_dir) = ui_src
        .as_ref()
        .and_then(|p| p.parent())
        .or_else(|| daemon_src.as_ref().and_then(|p| p.parent()))
    {
        let cfg_ex = src_dir.join("config.example.toml");
        if cfg_ex.is_file() && !same_path(&cfg_ex, &target.join("config.example.toml")) {
            let _ = std::fs::copy(&cfg_ex, target.join("config.example.toml"));
        }
        let cfg_dst = target.join("config.toml");
        if !cfg_dst.is_file() {
            let cfg_src = src_dir.join("config.toml");
            if cfg_src.is_file() {
                let _ = std::fs::copy(&cfg_src, &cfg_dst);
                steps.push((false, "Copied config.toml".into()));
            } else if cfg_ex.is_file() {
                let _ = std::fs::copy(&cfg_ex, &cfg_dst);
                steps.push((false, "Created default config.toml from config.example.toml".into()));
            }
        } else {
            steps.push((false, "Kept existing config.toml & state.json".into()));
        }
        let mut extra_search_dirs = vec![src_dir.to_path_buf()];
        if let Some(gp) = src_dir.parent() {
            extra_search_dirs.push(gp.join("pawnio_modules"));
            if let Some(ggp) = gp.parent() {
                extra_search_dirs.push(ggp.join("pawnio_modules"));
                if let Some(root) = ggp.parent() {
                    extra_search_dirs.push(root.join("pawnio_modules"));
                }
            }
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            extra_search_dirs.push(PathBuf::from(pf).join("PawnIO"));
        }
        for extra in ["SmbusI801.bin", "SmbusPIIX4.bin", "PawnIOLib.dll"] {
            let d = target.join(extra);
            if !d.exists() {
                if let Some(found) = extra_search_dirs
                    .iter()
                    .map(|dir| dir.join(extra))
                    .find(|p| p.is_file())
                {
                    let _ = std::fs::copy(&found, &d);
                    steps.push((true, format!("Copied SMBus module {extra}")));
                }
            }
        }
    }

    if plan.fix_conflicts {
        stop_conflicting_vendor_apps();
        steps.push((false, "Stopped conflicting vendor RGB suites.".into()));
    }

    #[cfg(windows)]
    {
        let primary_exe = if dst_ui.is_file() { &dst_ui } else { &dst_daemon };
        if plan.create_start_menu {
            if let Some(sm_dir) = start_menu_dir() {
                let _ = std::fs::create_dir_all(&sm_dir);
                let main_lnk = sm_dir.join("rgb4all.lnk");
                if create_windows_shortcut(
                    &main_lnk,
                    primary_exe,
                    "",
                    target,
                )
                .is_ok()
                {
                    steps.push((true, format!("Start Menu shortcut: {}", main_lnk.display())));
                }
                if dst_daemon.is_file() {
                    let _ = create_windows_shortcut(
                        &sm_dir.join("rgb4all Service.lnk"),
                        &dst_daemon,
                        "serve",
                        target,
                    );
                }
                let uninst_exe = target.join("uninstall.exe");
                let (uninst_target, uninst_args) = if uninst_exe.is_file() {
                    (uninst_exe.as_path(), "")
                } else {
                    (primary_exe.as_path(), "--uninstall")
                };
                let _ = create_windows_shortcut(
                    &sm_dir.join("Uninstall rgb4all.lnk"),
                    uninst_target,
                    uninst_args,
                    target,
                );
            }
        }
        if plan.create_desktop_shortcut {
            if let Some(desk) = desktop_lnk() {
                if create_windows_shortcut(
                    &desk,
                    primary_exe,
                    "",
                    target,
                )
                .is_ok()
                {
                    steps.push((true, format!("Desktop shortcut: {}", desk.display())));
                }
            }
        }

        register_uninstall_entry(target, primary_exe, true)?;
        steps.push((true, format!("Registered in Settings > Apps: {UNINSTALL_REG_KEY}")));
    }

    if daemon_copied {
        set_startup_task(target, plan.enable_startup)?;
        steps.push((
            true,
            if plan.enable_startup {
                "Windows logon startup task registered.".into()
            } else {
                "Windows logon startup task disabled.".into()
            },
        ));
    }

    if plan.launch_daemon_after && dst_daemon.is_file() && !is_local_daemon_listening() {
        let mut cmd = Command::new(&dst_daemon);
        cmd.arg("serve").current_dir(target);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);
        }
        if let Ok(child) = cmd.spawn() {
            steps.push((true, format!("rgb4all daemon started (process id {}).", child.id())));
        }
    }

    let log_path = target.join("install.log");
    let log_text = steps
        .iter()
        .map(|(_, line)| line.as_str())
        .collect::<Vec<_>>()
        .join("\r\n")
        + "\r\n";
    let _ = std::fs::write(&log_path, log_text);

    Ok(InstallReport {
        summary: format!("Installed to {}", target.display()),
        target_dir: target.clone(),
        log_path,
        steps,
    })
}

pub fn perform_uninstall(plan: &UninstallPlan) -> Result<String> {
    let target = &plan.target_dir;
    let _ = set_startup_task(target, false);

    #[cfg(windows)]
    {
        if let Some(sm_dir) = start_menu_dir() {
            let _ = std::fs::remove_dir_all(&sm_dir);
        }
        if let Some(legacy) = legacy_start_menu_lnk() {
            let _ = std::fs::remove_file(&legacy);
        }
        if let Some(desk) = desktop_lnk() {
            let _ = std::fs::remove_file(&desk);
        }
        remove_uninstall_entry();
    }

    stop_processes_in_dir(target);

    if !target.exists() {
        return Ok(format!("Cleaned shortcuts & registry ({} already removed)", target.display()));
    }

    let cur_exe = std::env::current_exe().ok();
    let running_inside_target = cur_exe
        .as_ref()
        .is_some_and(|p| same_or_child_of(p, target));

    if plan.keep_user_config {
        // Delete executables, docs & logs while keeping config.toml & state.json
        for name in [
            "rgb4all.exe",
            "rgb4all.exe.bak",
            "rgb4all-ui.exe",
            "rgb4all-ui.exe.bak",
            "rgb4all-ui.exe.old",
            "uninstall.exe",
            "uninstall.exe.bak",
            "rgb4all.log",
            "rgb4all.log.old",
            "rgb4all-ui.json",
            "install.log",
            "config.example.toml",
            "README.md",
            "README.tr.md",
            "CHANGELOG.md",
            "LICENSE",
            "THIRD_PARTY_NOTICES.md",
            "SECURITY.md",
            "ha-integration-example.yaml",
        ] {
            let _ = std::fs::remove_file(target.join(name));
        }
        if running_inside_target {
            if let Some(ref cur) = cur_exe {
                schedule_deferred_file_delete(cur);
            }
        }
        return Ok(format!(
            "Uninstalled binaries from {} (config.toml & state.json preserved)",
            target.display()
        ));
    }

    if running_inside_target {
        schedule_deferred_dir_delete(target);
        return Ok(format!(
            "Scheduled removal of {} on window close",
            target.display()
        ));
    }

    std::fs::remove_dir_all(target)
        .with_context(|| format!("Failed to remove {}", target.display()))?;
    Ok(format!("Completely removed {}", target.display()))
}

#[cfg(windows)]
fn register_uninstall_entry(target_dir: &Path, primary_exe: &Path, has_gui_ui: bool) -> Result<()> {
    let dir_s = target_dir.display().to_string();
    let icon_s = format!("{},0", primary_exe.display());
    let uninstall_cmd = if has_gui_ui {
        format!("\"{}\" --uninstall", primary_exe.display())
    } else {
        format!("\"{}\" setup --uninstall --dir \"{}\"", primary_exe.display(), dir_s)
    };
    let quiet_cmd = if has_gui_ui {
        format!("\"{}\" --uninstall-silent", primary_exe.display())
    } else {
        format!("\"{}\" setup --uninstall --dir \"{}\"", primary_exe.display(), dir_s)
    };

    let str_values = [
        ("DisplayName", "rgb4all — Multi-Vendor RGB Controller"),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", "Berkan Ozkan"),
        ("DisplayIcon", &icon_s),
        ("InstallLocation", &dir_s),
        ("UninstallString", &uninstall_cmd),
        ("QuietUninstallString", &quiet_cmd),
        ("URLInfoAbout", "https://github.com/Ohannesburger/rgb4all"),
    ];

    for (name, val) in str_values {
        let mut cmd = Command::new("reg");
        let out = configure_hidden_cmd(&mut cmd)
            .args([
                "add",
                UNINSTALL_REG_KEY,
                "/v",
                name,
                "/t",
                "REG_SZ",
                "/d",
                val,
                "/f",
            ])
            .output()?;
        if !out.status.success() {
            bail!("Failed to write Uninstall registry key {name}");
        }
    }

    for (name, dword) in [("NoModify", "1"), ("NoRepair", "1"), ("EstimatedSize", "10240")] {
        let mut cmd = Command::new("reg");
        let _ = configure_hidden_cmd(&mut cmd)
            .args([
                "add",
                UNINSTALL_REG_KEY,
                "/v",
                name,
                "/t",
                "REG_DWORD",
                "/d",
                dword,
                "/f",
            ])
            .output();
    }
    Ok(())
}

#[cfg(windows)]
fn remove_uninstall_entry() {
    let mut cmd = Command::new("reg");
    let _ = configure_hidden_cmd(&mut cmd)
        .args(["delete", UNINSTALL_REG_KEY, "/f"])
        .output();
}

#[cfg(windows)]
fn create_windows_shortcut(lnk_path: &Path, target_exe: &Path, args: &str, work_dir: &Path) -> Result<()> {
    rgb_core::win_os::create_shell_shortcut(lnk_path, target_exe, args, work_dir, target_exe)
}

fn stop_processes_in_dir(target_dir: &Path) {
    let killed = rgb_core::win_os::terminate_rgb4all_processes(Some(target_dir), true);
    if killed > 0 {
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

pub fn stop_conflicting_vendor_apps() {
    #[cfg(windows)]
    {
        let services = [
            "LGHUBUpdaterService",
            "CorsairService",
            "CorsairLLAService",
            "Razer Synapse Service",
            "RzActionSvc",
            "MSI_Central_Service",
            "Mystic_Light_Service",
        ];
        for svc in services {
            let mut cmd = Command::new("sc");
            let _ = configure_hidden_cmd(&mut cmd).args(["stop", svc]).output();
        }
        let procs = [
            "lghub.exe",
            "lghub_agent.exe",
            "lghub_updater.exe",
            "iCUE.exe",
            "Corsair.Service.exe",
            "NZXT CAM.exe",
            "cam_helper.exe",
            "iGameCenter.exe",
            "iGame.exe",
            "Razer Synapse 3.exe",
            "RazerAppEngine.exe",
            "SteelSeriesGG.exe",
            "SteelSeriesEngine.exe",
            "MSI.CentralServer.exe",
            "LEDKeeper2.exe",
            "MysticLight2.exe",
        ];
        for p in procs {
            let mut cmd = Command::new("taskkill");
            let _ = configure_hidden_cmd(&mut cmd).args(["/F", "/IM", p]).output();
        }
        // Disable Windows 11 Dynamic Lighting so LampArray does not contend with rgb4all.
        for (val_name, val_data) in [
            ("AmbientLightingEnabled", "0"),
            ("ControlledByThirdParty", "0"),
            ("UseSystemAmbientLighting", "0"),
        ] {
            let mut cmd = Command::new("reg");
            let _ = configure_hidden_cmd(&mut cmd)
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Lighting",
                    "/v",
                    val_name,
                    "/t",
                    "REG_DWORD",
                    "/d",
                    val_data,
                    "/f",
                ])
                .output();
        }
        // If Windows still reports Dynamic Lighting active, open its Settings page for immediate user confirmation.
        let mut q = Command::new("reg");
        if let Ok(out) = configure_hidden_cmd(&mut q)
            .args([
                "query",
                r"HKCU\Software\Microsoft\Lighting",
                "/v",
                "AmbientLightingEnabled",
            ])
            .output()
        {
            let txt = String::from_utf8_lossy(&out.stdout);
            if txt.lines().any(|l| l.contains("AmbientLightingEnabled") && l.trim_end().ends_with("0x1")) {
                let mut open = Command::new("cmd");
                let _ = configure_hidden_cmd(&mut open)
                    .args(["/c", "start", "ms-settings:personalization-lighting"])
                    .spawn();
            }
        }
    }
}

fn is_local_daemon_listening() -> bool {
    std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], 7878)),
        std::time::Duration::from_millis(250),
    )
    .is_ok()
}

fn schedule_deferred_dir_delete(dir: &Path) {
    let _ = rgb_core::win_os::spawn_deferred_cleanup(dir, true);
}

fn schedule_deferred_file_delete(file: &Path) {
    let _ = rgb_core::win_os::spawn_deferred_cleanup(file, false);
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a
            .display()
            .to_string()
            .eq_ignore_ascii_case(&b.display().to_string()),
    }
}

fn same_or_child_of(child: &Path, parent: &Path) -> bool {
    let c = std::fs::canonicalize(child).unwrap_or_else(|_| child.to_path_buf());
    let p = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
    c.display()
        .to_string()
        .to_ascii_lowercase()
        .starts_with(&p.display().to_string().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_install_plan_enables_user_shortcuts_and_startup() {
        let plan = InstallPlan::default();
        assert!(plan.enable_startup);
        assert!(plan.create_start_menu);
        assert!(plan.create_desktop_shortcut);
        assert!(!plan.fix_conflicts);
        assert!(plan.target_dir.to_string_lossy().contains("rgb4all"));
    }

    #[test]
    fn system_wide_dir_points_to_program_files_rgb4all() {
        let sys = default_install_dir(true);
        assert!(sys.to_string_lossy().contains("rgb4all"));
    }
}
