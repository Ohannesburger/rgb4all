use anyhow::{bail, Result};
use serde::Serialize;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct PawnioDiagStatus {
    pub dll_installed: bool,
    pub intel_i801_module: bool,
    pub amd_piix4_module: bool,
}

fn candidate_pawnio_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.to_path_buf());
        }
    }
    dirs.push(PathBuf::from("."));
    if let Ok(pf) = std::env::var("ProgramFiles") {
        dirs.push(PathBuf::from(pf).join("PawnIO"));
    }
    dirs.push(PathBuf::from(r"C:\Program Files\PawnIO"));
    dirs
}

pub fn check_pawnio_status() -> PawnioDiagStatus {
    let dirs = candidate_pawnio_dirs();
    let has = |name: &str| dirs.iter().any(|d| d.join(name).is_file());
    PawnioDiagStatus {
        dll_installed: has("PawnIOLib.dll"),
        intel_i801_module: has("SmbusI801.bin"),
        amd_piix4_module: has("SmbusPIIX4.bin"),
    }
}

pub fn check_nvapi_available() -> bool {
    #[cfg(windows)]
    {
        if let Ok(win_dir) = std::env::var("SystemRoot") {
            let sys32 = PathBuf::from(win_dir).join("System32").join("nvapi64.dll");
            if sys32.is_file() {
                return true;
            }
        }
        Path::new(r"C:\Windows\System32\nvapi64.dll").is_file()
    }
    #[cfg(not(windows))]
    {
        false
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

#[derive(Debug, Default)]
pub struct SetupOptions {
    pub install: bool,
    pub uninstall: bool,
    pub startup_on: bool,
    pub startup_off: bool,
    pub fix_conflicts: bool,
    pub wizard: bool,
    pub gui: bool,
    pub system_wide: bool,
    pub custom_dir: Option<PathBuf>,
}

impl SetupOptions {
    pub fn parse(args: &[String]) -> Self {
        let mut opts = Self::default();
        let mut i = 0usize;
        while i < args.len() {
            match args[i].as_str() {
                "--install" => opts.install = true,
                "--uninstall" => opts.uninstall = true,
                "--startup-on" => opts.startup_on = true,
                "--startup-off" => opts.startup_off = true,
                "--fix-conflicts" => opts.fix_conflicts = true,
                "--wizard" => opts.wizard = true,
                "--gui" => opts.gui = true,
                "--system" | "--program-files" => opts.system_wide = true,
                "--dir" => {
                    if let Some(next) = args.get(i + 1) {
                        opts.custom_dir = Some(PathBuf::from(next));
                        i += 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        if !opts.install
            && !opts.uninstall
            && !opts.startup_on
            && !opts.startup_off
            && !opts.fix_conflicts
            && !opts.gui
        {
            opts.wizard = true;
        }
        opts
    }

    pub fn target_dir(&self) -> PathBuf {
        self.custom_dir
            .clone()
            .unwrap_or_else(|| default_install_dir(self.system_wide))
    }
}

pub fn run_setup_cli(args: &[String]) -> Result<()> {
    let opts = SetupOptions::parse(args);
    if opts.gui {
        if try_launch_gui_setup(opts.uninstall) {
            return Ok(());
        }
    }
    if opts.wizard {
        return run_wizard(&opts);
    }
    if opts.uninstall {
        let dir = opts.target_dir();
        return uninstall_from(&dir);
    }
    let dir = opts.target_dir();
    if opts.install {
        install_to(&dir)?;
    }
    if opts.fix_conflicts {
        fix_vendor_conflicts();
    }
    if opts.startup_on {
        let exe = if opts.install {
            dir.join("rgb4all.exe")
        } else {
            resolve_installed_or_current_exe(&dir)
        };
        enable_startup_task(&exe)?;
    }
    if opts.startup_off {
        disable_startup_task()?;
    }
    Ok(())
}

fn resolve_installed_or_current_exe(install_dir: &Path) -> PathBuf {
    let installed = install_dir.join("rgb4all.exe");
    if installed.is_file() {
        installed
    } else {
        std::env::current_exe().unwrap_or_else(|_| PathBuf::from("rgb4all.exe"))
    }
}

fn prompt_line(question: &str, default: &str) -> String {
    print!("{question} [{default}]: ");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    if io::stdin().read_line(&mut buf).is_ok() {
        let trimmed = buf.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    default.to_string()
}

fn prompt_yn(question: &str, default_yes: bool) -> bool {
    let hint = if default_yes { "Y/n" } else { "y/N" };
    let ans = prompt_line(question, hint);
    if ans.eq_ignore_ascii_case(hint) {
        return default_yes;
    }
    matches!(ans.to_lowercase().as_str(), "y" | "yes" | "e" | "evet")
}

fn run_wizard(opts: &SetupOptions) -> Result<()> {
    println!("====================================================");
    println!("  rgb4all Setup Wizard / Kurulum Sihirbazi");
    println!("====================================================");

    let pawn = check_pawnio_status();
    println!(
        "\n[1/4] PawnIO SMBus Check:\n  - PawnIOLib.dll : {}\n  - SmbusI801.bin (Intel): {}\n  - SmbusPIIX4.bin (AMD) : {}",
        if pawn.dll_installed { "OK" } else { "Not found (optional for RAM RGB: https://pawnio.eu)" },
        if pawn.intel_i801_module { "OK" } else { "Missing" },
        if pawn.amd_piix4_module { "OK" } else { "Missing" },
    );

    let conflicts = crate::automation::detect_vendor_conflicts();
    println!("\n[2/4] Conflicting RGB Suites:");
    if conflicts.is_empty() {
        println!("  - None detected (clean environment).");
    } else {
        println!("  - Detected: {}", conflicts.join(", "));
        if prompt_yn("  Stop conflicting RGB processes/services now?", false) {
            fix_vendor_conflicts();
        }
    }

    let local_dir = default_install_dir(false);
    let sys_dir = default_install_dir(true);
    let default_dir = opts.custom_dir.clone().unwrap_or(local_dir);
    println!("\n[3/4] Installation Target:");
    println!("  - User (no admin required): {}", default_dir.display());
    println!("  - System (admin required) : {}", sys_dir.display());
    let chosen = prompt_line("  Install path (or 'skip')", &default_dir.display().to_string());
    let mut installed_exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("rgb4all.exe"));
    if !chosen.eq_ignore_ascii_case("skip") {
        let target = PathBuf::from(chosen.trim());
        install_to(&target)?;
        installed_exe = target.join("rgb4all.exe");
    }

    println!("\n[4/4] Windows Startup:");
    if prompt_yn("  Enable automatic startup on Windows logon (Scheduled Task)?", true) {
        enable_startup_task(&installed_exe)?;
    }

    if prompt_yn("\nLaunch rgb4all daemon now?", true) {
        launch_detached(&installed_exe)?;
        println!("Launched: {}", installed_exe.display());
    }
    println!("\nSetup complete!");
    Ok(())
}

pub fn install_to(target_dir: &Path) -> Result<()> {
    #[cfg(not(windows))]
    {
        std::fs::create_dir_all(target_dir)?;
        let cur = std::env::current_exe()?;
        let dst = target_dir.join("rgb4all");
        if cur != dst {
            std::fs::copy(&cur, &dst)?;
        }
        println!("Installed to {}", target_dir.display());
        Ok(())
    }
    #[cfg(windows)]
    {
        let cur = std::env::current_exe()?;
        let src_dir = cur.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(target_dir)?;
        let dst_exe = target_dir.join("rgb4all.exe");

        // Stop any running instance in target_dir before copying
        stop_running_rgb4all();
        std::thread::sleep(std::time::Duration::from_millis(350));

        if cur != dst_exe {
            std::fs::copy(&cur, &dst_exe)?;
        }

        // Also copy companion native desktop UI (rgb4all-ui.exe) when present beside rgb4all.exe
        let ui_src = src_dir.join("rgb4all-ui.exe");
        let dst_ui = target_dir.join("rgb4all-ui.exe");
        if ui_src.is_file() && ui_src != dst_ui {
            let _ = std::fs::copy(&ui_src, &dst_ui);
        }

        // Copy config.example.toml and preserve existing config.toml
        let cfg_ex_src = src_dir.join("config.example.toml");
        if cfg_ex_src.is_file() {
            let _ = std::fs::copy(&cfg_ex_src, target_dir.join("config.example.toml"));
        }
        let cfg_dst = target_dir.join("config.toml");
        if !cfg_dst.is_file() {
            let cfg_src = src_dir.join("config.toml");
            if cfg_src.is_file() {
                let _ = std::fs::copy(&cfg_src, &cfg_dst);
            } else if cfg_ex_src.is_file() {
                let _ = std::fs::copy(&cfg_ex_src, &cfg_dst);
            }
        }

        // Copy optional PawnIO local modules if user already placed them beside source exe
        for extra in ["SmbusI801.bin", "SmbusPIIX4.bin", "PawnIOLib.dll"] {
            let p = src_dir.join(extra);
            let d = target_dir.join(extra);
            if p.is_file() && p != d && !d.exists() {
                let _ = std::fs::copy(&p, &d);
            }
        }

        let _ = create_start_menu_shortcut(&dst_exe);
        let _ = register_windows_uninstaller(target_dir, &dst_exe, dst_ui.is_file());
        println!("Installed rgb4all to: {}", dst_exe.display());

        let pawn = check_pawnio_status();
        if !pawn.dll_installed {
            println!("Note: PawnIO not detected (optional for Corsair/AMD SMBus RAM RGB: https://pawnio.eu).");
        } else {
            println!(
                "PawnIO detected (Intel SmbusI801.bin={}, AMD SmbusPIIX4.bin={}).",
                pawn.intel_i801_module, pawn.amd_piix4_module
            );
        }
        Ok(())
    }
}

pub fn uninstall_from(target_dir: &Path) -> Result<()> {
    let _ = disable_startup_task();
    #[cfg(windows)]
    {
        remove_start_menu_shortcut();
        remove_windows_uninstaller();
        stop_running_rgb4all();
        std::thread::sleep(std::time::Duration::from_millis(350));

        let cur = std::env::current_exe().ok();
        let running_inside_target = cur
            .as_ref()
            .is_some_and(|p| p.starts_with(target_dir));

        if running_inside_target {
            // Schedule deferred folder cleanup after this process exits
            let dir_str = target_dir.display().to_string();
            let _ = std::process::Command::new("cmd")
                .args(["/C", &format!("ping 127.0.0.1 -n 3 > nul & rmdir /S /Q \"{dir_str}\"")])
                .spawn();
            println!("Scheduled clean removal of {} after exit.", target_dir.display());
            return Ok(());
        }
    }

    if target_dir.exists() {
        std::fs::remove_dir_all(target_dir)?;
        println!("Removed installation directory: {}", target_dir.display());
    } else {
        println!("Installation directory not found (already clean): {}", target_dir.display());
    }
    Ok(())
}

pub fn enable_startup_task(exe_path: &Path) -> Result<()> {
    #[cfg(not(windows))]
    {
        println!("Startup task skipped on non-Windows host ({})", exe_path.display());
        Ok(())
    }
    #[cfg(windows)]
    {
        let tr = format!("\"{}\" serve", exe_path.display());
        let out_hi = std::process::Command::new("schtasks")
            .args(["/Create", "/TN", "rgb4all", "/TR", &tr, "/SC", "ONLOGON", "/RL", "HIGHEST", "/F"])
            .output()?;
        if out_hi.status.success() {
            println!("Windows startup task 'rgb4all' registered (HIGHEST privileges).");
            return Ok(());
        }
        let out_lim = std::process::Command::new("schtasks")
            .args(["/Create", "/TN", "rgb4all", "/TR", &tr, "/SC", "ONLOGON", "/RL", "LIMITED", "/F"])
            .output()?;
        if out_lim.status.success() {
            println!("Windows startup task 'rgb4all' registered (LIMITED privileges).");
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out_lim.stderr);
        bail!("Failed to create startup task: {}", err.trim());
    }
}

pub fn disable_startup_task() -> Result<()> {
    #[cfg(not(windows))]
    {
        Ok(())
    }
    #[cfg(windows)]
    {
        let out = std::process::Command::new("schtasks")
            .args(["/Delete", "/TN", "rgb4all", "/F"])
            .output()?;
        if out.status.success() {
            println!("Windows startup task 'rgb4all' removed.");
        } else {
            println!("Windows startup task 'rgb4all' was not present.");
        }
        Ok(())
    }
}

pub fn fix_vendor_conflicts() {
    #[cfg(not(windows))]
    {
        println!("Conflict fixer is only applicable on Windows.");
    }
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
            if let Ok(out) = std::process::Command::new("sc").args(["stop", svc]).output() {
                if out.status.success() {
                    println!("Stopped Windows service: {svc}");
                }
            }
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
            "Razer Synapse Service.exe",
            "RazerAppEngine.exe",
            "SteelSeriesGG.exe",
            "SteelSeriesGGClient.exe",
            "SteelSeriesEngine.exe",
            "MSI.CentralServer.exe",
            "LEDKeeper2.exe",
            "MysticLight2.exe",
        ];
        let mut killed = 0usize;
        for proc_name in procs {
            if let Ok(out) = std::process::Command::new("taskkill")
                .args(["/F", "/IM", proc_name])
                .output()
            {
                if out.status.success() {
                    println!("Terminated conflicting process: {proc_name}");
                    killed += 1;
                }
            }
        }
        if killed == 0 {
            println!("No active conflicting RGB processes were running.");
        }
    }
}

#[cfg(windows)]
fn stop_running_rgb4all() {
    let my_pid = std::process::id();
    let script = format!(
        "Get-Process rgb4all -ErrorAction SilentlyContinue | Where-Object {{ $_.Id -ne {my_pid} }} | Stop-Process -Force"
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .output();
}

#[cfg(windows)]
fn create_start_menu_shortcut(exe_path: &Path) -> Result<()> {
    let Ok(appdata) = std::env::var("APPDATA") else {
        return Ok(());
    };
    let lnk = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("rgb4all.lnk");
    let exe_s = exe_path.display().to_string().replace('\'', "''");
    let lnk_s = lnk.display().to_string().replace('\'', "''");
    let work_s = exe_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .display()
        .to_string()
        .replace('\'', "''");
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{lnk_s}');$s.TargetPath='{exe_s}';$s.Arguments='serve';$s.WorkingDirectory='{work_s}';$s.Save()"
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .output()?;
    Ok(())
}

#[cfg(windows)]
fn remove_start_menu_shortcut() {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let base = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        let _ = std::fs::remove_file(base.join("rgb4all.lnk"));
        let _ = std::fs::remove_dir_all(base.join("rgb4all"));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let _ = std::fs::remove_file(PathBuf::from(home).join("Desktop").join("rgb4all.lnk"));
    }
}

#[cfg(windows)]
const UNINSTALL_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rgb4all";

#[cfg(windows)]
fn register_windows_uninstaller(target_dir: &Path, dst_exe: &Path, has_ui: bool) -> Result<()> {
    let dir_s = target_dir.display().to_string();
    let ui_exe = target_dir.join("rgb4all-ui.exe");
    let icon_exe = if has_ui { &ui_exe } else { dst_exe };
    let icon_s = format!("{},0", icon_exe.display());
    let uninst = if has_ui {
        format!("\"{}\" --uninstall", ui_exe.display())
    } else {
        format!("\"{}\" setup --uninstall --dir \"{}\"", dst_exe.display(), dir_s)
    };
    let quiet = if has_ui {
        format!("\"{}\" --uninstall-silent", ui_exe.display())
    } else {
        uninst.clone()
    };

    for (k, v) in [
        ("DisplayName", "rgb4all — Multi-Vendor RGB Controller"),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", "Berkan Ozkan"),
        ("DisplayIcon", &icon_s),
        ("InstallLocation", &dir_s),
        ("UninstallString", &uninst),
        ("QuietUninstallString", &quiet),
    ] {
        let _ = std::process::Command::new("reg")
            .args(["add", UNINSTALL_REG_KEY, "/v", k, "/t", "REG_SZ", "/d", v, "/f"])
            .output();
    }
    for (k, d) in [("NoModify", "1"), ("NoRepair", "1")] {
        let _ = std::process::Command::new("reg")
            .args(["add", UNINSTALL_REG_KEY, "/v", k, "/t", "REG_DWORD", "/d", d, "/f"])
            .output();
    }
    Ok(())
}

#[cfg(windows)]
fn remove_windows_uninstaller() {
    let _ = std::process::Command::new("reg")
        .args(["delete", UNINSTALL_REG_KEY, "/f"])
        .output();
}

fn try_launch_gui_setup(uninstall: bool) -> bool {
    let ui_name = if cfg!(windows) { "rgb4all-ui.exe" } else { "rgb4all-ui" };
    let candidate = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(ui_name)))
        .filter(|p| p.is_file());
    let Some(bin) = candidate else {
        return false;
    };
    let flag = if uninstall { "--uninstall" } else { "--setup" };
    std::process::Command::new(bin).arg(flag).spawn().is_ok()
}

fn launch_detached(exe_path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new(exe_path)
            .arg("serve")
            .creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_setup_flags_defaults_to_wizard() {
        let opts = SetupOptions::parse(&[]);
        assert!(opts.wizard);
        assert!(!opts.install);
    }

    #[test]
    fn parse_setup_install_with_dir_and_startup() {
        let args: Vec<String> = [
            "--install",
            "--dir",
            r"C:\Tools\rgb4all",
            "--startup-on",
            "--fix-conflicts",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let opts = SetupOptions::parse(&args);
        assert!(!opts.wizard);
        assert!(opts.install);
        assert!(opts.startup_on);
        assert!(opts.fix_conflicts);
        assert_eq!(opts.target_dir(), PathBuf::from(r"C:\Tools\rgb4all"));
    }
}
