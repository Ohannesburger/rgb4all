use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use std::path::Path;

pub const GITHUB_LATEST_API: &str = "https://api.github.com/repos/Ohannesburger/rgb4all/releases/latest";
pub const GITHUB_RELEASES_API: &str = "https://api.github.com/repos/Ohannesburger/rgb4all/releases?per_page=10";
pub const MAX_RELEASE_BYTES: u64 = 50 * 1024 * 1024;
const ALLOWED_DOWNLOAD_HOSTS: [&str; 5] = [
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "github-releases.githubusercontent.com",
];

pub fn is_allowed_download_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    if host.is_empty() || authority.contains('@') {
        return false;
    }
    ALLOWED_DOWNLOAD_HOSTS
        .iter()
        .any(|allowed| host == *allowed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub html_url: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub assets: Vec<GitHubAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    #[serde(default)]
    pub is_prerelease: bool,
    #[serde(default)]
    pub is_beta_ahead_of_stable: bool,
    pub release_url: String,
    pub zip_url: Option<String>,
    pub zip_name: Option<String>,
    pub msi_url: Option<String>,
    pub msi_name: Option<String>,
    pub sha256_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct VerifiedUpdateBundle {
    pub version: String,
    pub daemon_exe: Vec<u8>,
    pub ui_exe: Option<Vec<u8>>,
    pub config_example: Option<Vec<u8>>,
}

pub fn current_version_tag() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

#[allow(dead_code)]
pub fn parse_semver(tag: &str) -> (u64, u64, u64) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let main = clean.split('-').next().unwrap_or(clean);
    let mut parts = main.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Returns `((major, minor, patch), is_stable, prerelease_num)`.
/// Ordering: `0.8.2 < 0.8.3-beta.1 < 0.8.3-beta.2 < 0.8.3`.
pub fn parse_semver_key(tag: &str) -> ((u64, u64, u64), bool, u64) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let (main, pre_opt) = match clean.split_once('-') {
        Some((m, p)) => (m, Some(p)),
        None => (clean, None),
    };
    let mut parts = main.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
    let ver = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    match pre_opt {
        None => (ver, true, u64::MAX),
        Some(pre) => {
            let num = pre
                .rsplit(['.', '-'])
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            (ver, false, num)
        }
    }
}

pub fn is_prerelease_tag(tag: &str) -> bool {
    tag.contains('-')
}

pub fn is_newer_semver(remote: &str, local: &str) -> bool {
    parse_semver_key(remote) > parse_semver_key(local)
}

pub fn parse_sha256sums(txt: &str, target_filename: &str) -> Option<String> {
    let clean = txt.trim_start_matches('\u{feff}');
    let target_base = Path::new(target_filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(target_filename);

    for line in clean.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut split = line.splitn(2, char::is_whitespace);
        let Some(hash) = split.next() else { continue };
        let Some(rest) = split.next() else { continue };
        let file = rest.trim().trim_start_matches('*');
        let file_base = Path::new(file)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(file);
        if (file.eq_ignore_ascii_case(target_filename) || file_base.eq_ignore_ascii_case(target_base))
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_lowercase());
        }
    }
    None
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<()> {
    let actual = sha256_hex(bytes);
    let expected = expected_hex.trim().to_lowercase();
    if actual != expected {
        bail!("SHA-256 mismatch: expected {expected}, got {actual}");
    }
    Ok(())
}

pub fn extract_file_from_zip(zip_bytes: &[u8], filename: &str) -> Result<Option<Vec<u8>>> {
    let reader = Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(reader).context("Invalid release zip archive")?;
    let target_low = filename.to_ascii_lowercase();
    let suffix = format!("/{target_low}");
    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let name = file.name()?.replace('\\', "/").to_ascii_lowercase();
        if name == target_low || name.ends_with(&suffix) {
            let cap = file.size().min(MAX_RELEASE_BYTES) as usize;
            let mut buf = Vec::with_capacity(cap);
            file.take(MAX_RELEASE_BYTES + 1).read_to_end(&mut buf)?;
            if buf.len() as u64 > MAX_RELEASE_BYTES {
                bail!("Extracted {filename} exceeds safety limit ({MAX_RELEASE_BYTES} bytes)");
            }
            if buf.is_empty() {
                bail!("Extracted {filename} from zip is empty");
            }
            return Ok(Some(buf));
        }
    }
    Ok(None)
}

pub fn extract_exe_from_zip(zip_bytes: &[u8]) -> Result<Vec<u8>> {
    extract_file_from_zip(zip_bytes, "rgb4all.exe")?
        .context("rgb4all.exe not found inside release zip archive")
}

pub fn extract_bundle_from_zip(
    zip_bytes: &[u8],
    version: String,
    sha_txt: Option<&str>,
) -> Result<VerifiedUpdateBundle> {
    let daemon_exe = extract_exe_from_zip(zip_bytes)?;
    if let Some(txt) = sha_txt {
        if let Some(expected_exe_hash) = parse_sha256sums(txt, "rgb4all.exe") {
            verify_sha256(&daemon_exe, &expected_exe_hash)
                .context("Extracted rgb4all.exe failed SHA-256 verification")?;
        }
    }
    let ui_exe = extract_file_from_zip(zip_bytes, "rgb4all-ui.exe")?;
    if let (Some(ref ui_bytes), Some(txt)) = (&ui_exe, sha_txt) {
        if let Some(expected_ui_hash) = parse_sha256sums(txt, "rgb4all-ui.exe") {
            verify_sha256(ui_bytes, &expected_ui_hash)
                .context("Extracted rgb4all-ui.exe failed SHA-256 verification")?;
        }
    }
    let config_example = extract_file_from_zip(zip_bytes, "config.example.toml")?;
    Ok(VerifiedUpdateBundle {
        version,
        daemon_exe,
        ui_exe,
        config_example,
    })
}

fn http_client() -> Result<&'static reqwest::Client> {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    let built = reqwest::Client::builder()
        .user_agent(format!("rgb4all/{}", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let _ = CLIENT.set(built);
    Ok(CLIENT.get().expect("OnceLock initialized"))
}

pub async fn check_latest_release() -> Result<UpdateCheckResult> {
    check_release(false).await
}

pub async fn check_release(include_beta: bool) -> Result<UpdateCheckResult> {
    let client = http_client()?;
    let rel: GitHubRelease = if include_beta {
        let list: Vec<GitHubRelease> = client
            .get(GITHUB_RELEASES_API)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .context("Failed to query GitHub releases list")?
            .error_for_status()
            .context("GitHub releases list returned error status")?
            .json()
            .await
            .context("Failed to parse GitHub releases list JSON")?;
        list.into_iter()
            .filter(|r| !r.draft)
            .max_by_key(|r| parse_semver_key(&r.tag_name))
            .context("No published releases found on GitHub")?
    } else {
        client
            .get(GITHUB_LATEST_API)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .context("Failed to query GitHub releases/latest")?
            .error_for_status()
            .context("GitHub releases/latest returned error status")?
            .json()
            .await
            .context("Failed to parse GitHub release JSON")?
    };

    let current = current_version_tag();
    let zip_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with("-windows-x86_64.zip") || low.ends_with(".zip")
    });
    let msi_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low.ends_with("-x64.msi") || low.ends_with(".msi")
    });
    let sha_asset = rel.assets.iter().find(|a| {
        let low = a.name.to_ascii_lowercase();
        low == "sha256sums.txt" || (low.starts_with("sha256sums") && low.ends_with(".txt"))
    });

    let is_prerelease = rel.prerelease || is_prerelease_tag(&rel.tag_name);
    let is_beta_ahead_of_stable = !include_beta
        && is_prerelease_tag(&current)
        && parse_semver_key(&current) > parse_semver_key(&rel.tag_name);

    Ok(UpdateCheckResult {
        update_available: is_newer_semver(&rel.tag_name, &current),
        current_version: current,
        latest_version: rel.tag_name,
        is_prerelease,
        is_beta_ahead_of_stable,
        release_url: rel.html_url,
        zip_url: zip_asset.map(|a| a.browser_download_url.clone()),
        zip_name: zip_asset.map(|a| a.name.clone()),
        msi_url: msi_asset.map(|a| a.browser_download_url.clone()),
        msi_name: msi_asset.map(|a| a.name.clone()),
        sha256_url: sha_asset.map(|a| a.browser_download_url.clone()),
    })
}

pub async fn download_and_verify_latest_bundle() -> Result<VerifiedUpdateBundle> {
    download_and_verify_bundle(false, false).await
}

pub async fn download_and_verify_bundle(
    include_beta: bool,
    force_stable: bool,
) -> Result<VerifiedUpdateBundle> {
    let info = check_release(include_beta && !force_stable).await?;
    if !info.update_available && !(force_stable && info.is_beta_ahead_of_stable) {
        bail!(
            "Already running latest version {} (remote: {})",
            info.current_version,
            info.latest_version
        );
    }
    let Some(zip_url) = info.zip_url else {
        bail!("Release {} has no windows-x86_64.zip asset", info.latest_version);
    };
    let Some(zip_name) = info.zip_name else {
        bail!("Missing zip filename");
    };
    let Some(sha_url) = info.sha256_url else {
        bail!("Release {} has no SHA256SUMS.txt for verification", info.latest_version);
    };
    if !is_allowed_download_url(&zip_url) {
        bail!("Blocked untrusted zip download URL: {zip_url}");
    }
    if !is_allowed_download_url(&sha_url) {
        bail!("Blocked untrusted SHA256SUMS download URL: {sha_url}");
    }

    let client = http_client()?;
    let sha_resp = client
        .get(&sha_url)
        .send()
        .await?
        .error_for_status()?;
    if sha_resp.content_length().unwrap_or(0) > 1024 * 1024 {
        bail!("SHA256SUMS.txt exceeds maximum expected size");
    }
    let sha_txt = sha_resp.text().await?;
    let expected_zip_hash = parse_sha256sums(&sha_txt, &zip_name)
        .with_context(|| format!("No SHA-256 entry found for {zip_name} in SHA256SUMS.txt"))?;

    let zip_resp = client
        .get(&zip_url)
        .send()
        .await?
        .error_for_status()?;
    if zip_resp.content_length().unwrap_or(0) > MAX_RELEASE_BYTES {
        bail!("Release zip exceeds safety limit ({MAX_RELEASE_BYTES} bytes)");
    }
    let zip_bytes = zip_resp.bytes().await?;
    if zip_bytes.len() as u64 > MAX_RELEASE_BYTES {
        bail!("Downloaded release zip exceeds safety limit ({MAX_RELEASE_BYTES} bytes)");
    }
    verify_sha256(&zip_bytes, &expected_zip_hash)
        .context("Downloaded release zip failed SHA-256 verification")?;

    extract_bundle_from_zip(&zip_bytes, info.latest_version, Some(&sha_txt))
}

#[allow(dead_code)]
pub async fn download_and_verify_latest() -> Result<(String, Vec<u8>)> {
    let b = download_and_verify_latest_bundle().await?;
    Ok((b.version, b.daemon_exe))
}

/// Atomically swap the running executable using a `.bak` backup so Windows allows replacing an active binary.
pub fn replace_executable_with_backup(current_exe: &Path, new_exe_bytes: &[u8]) -> Result<()> {
    let parent = current_exe.parent().unwrap_or_else(|| Path::new("."));
    let file_name = current_exe
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("rgb4all.exe");
    let new_path = parent.join(format!("{file_name}.new"));
    let bak_path = parent.join(format!("{file_name}.bak"));

    std::fs::write(&new_path, new_exe_bytes).context("Failed to write staging executable")?;

    if bak_path.exists() {
        let _ = std::fs::remove_file(&bak_path);
    }
    if let Err(e) = std::fs::rename(current_exe, &bak_path) {
        let _ = std::fs::remove_file(&new_path);
        return Err(e).context("Failed to move current executable to .bak");
    }
    if let Err(e) = std::fs::rename(&new_path, current_exe) {
        // Attempt rollback
        let _ = std::fs::rename(&bak_path, current_exe);
        let _ = std::fs::remove_file(&new_path);
        return Err(e).context("Failed to move new executable into place (rolled back)");
    }
    Ok(())
}

/// Apply a verified dual-binary update bundle (`rgb4all.exe` + optional `rgb4all-ui.exe` + `config.example.toml`).
/// Writes detailed progress lines to `<install_dir>\install.log` and preserves `config.toml` & `state.json`.
pub fn apply_verified_bundle(
    current_daemon_exe: &Path,
    bundle: &VerifiedUpdateBundle,
) -> Result<Vec<String>> {
    let install_dir = current_daemon_exe.parent().unwrap_or_else(|| Path::new("."));
    let mut logs = Vec::new();
    logs.push(format!("Verified SHA-256 release bundle {}", bundle.version));
    logs.push(format!("Target folder: {}", install_dir.display()));

    let stopped = rgb_core::win_os::terminate_rgb4all_processes(Some(install_dir), true);
    if stopped > 0 {
        logs.push(format!(
            "Closed {stopped} running rgb4all UI/helper instance(s) in target folder."
        ));
    }

    replace_executable_with_backup(current_daemon_exe, &bundle.daemon_exe)?;
    logs.push(format!(
        "Installed {} ({} bytes, previous saved as .bak)",
        current_daemon_exe.display(),
        bundle.daemon_exe.len()
    ));

    if let Some(ref ui_bytes) = bundle.ui_exe {
        let ui_exe = install_dir.join(if cfg!(windows) {
            "rgb4all-ui.exe"
        } else {
            "rgb4all-ui"
        });
        if ui_exe.exists() {
            replace_executable_with_backup(&ui_exe, ui_bytes)?;
        } else {
            std::fs::write(&ui_exe, ui_bytes).context("Failed to write rgb4all-ui.exe")?;
        }
        logs.push(format!(
            "Installed {} ({} bytes, verified).",
            ui_exe.display(),
            ui_bytes.len()
        ));
    }

    if let Some(ref cfg_ex) = bundle.config_example {
        let _ = std::fs::write(install_dir.join("config.example.toml"), cfg_ex);
        logs.push("Updated config.example.toml.".into());
    }

    let cfg_path = install_dir.join("config.toml");
    let mut cfg_migrated = false;
    if let Ok(raw_cfg) = std::fs::read_to_string(&cfg_path) {
        let mut changed = false;
        let updated_cfg: String = raw_cfg
            .lines()
            .map(|line| {
                if line.trim() == "fps = 20" {
                    changed = true;
                    "fps = 60"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\r\n");
        if changed {
            let final_cfg = if raw_cfg.ends_with('\n') {
                format!("{updated_cfg}\r\n")
            } else {
                updated_cfg
            };
            if std::fs::write(&cfg_path, final_cfg).is_ok() {
                cfg_migrated = true;
                logs.push("Migrated config.toml (fps: 20 -> 60; preserved user settings & state.json).".into());
            }
        }
    }
    if !cfg_migrated {
        logs.push("Preserved existing config.toml & state.json.".into());
    }

    let mut updated_files = vec![
        current_daemon_exe
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("rgb4all.exe")
            .to_string(),
    ];
    if bundle.ui_exe.is_some() {
        updated_files.push(if cfg!(windows) {
            "rgb4all-ui.exe".to_string()
        } else {
            "rgb4all-ui".to_string()
        });
    }
    if bundle.config_example.is_some() {
        updated_files.push("config.example.toml".to_string());
    }
    if cfg_migrated {
        updated_files.push("config.toml (fps=60)".to_string());
    }
    updated_files.push("install.log".to_string());
    logs.push(format!("Updated files: {}", updated_files.join(", ")));

    rgb_core::win_os::update_uninstall_display_version(&bundle.version);
    logs.push("Updated Windows Uninstall registry version.".into());

    let log_path = install_dir.join("install.log");
    let content = logs.join("\r\n") + "\r\n";
    let _ = std::fs::write(&log_path, content);
    Ok(logs)
}

/// Spawn the newly installed executable directly with `--wait-pid <PID>` (zero PowerShell!)
/// so it waits for this PID to release the single-instance mutex & `:7878` before starting.
pub fn schedule_clean_restart(
    exe_path: &Path,
    no_tray: bool,
    show_updated_ver: Option<&str>,
) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let pid = std::process::id();
        let mut cmd = std::process::Command::new(exe_path);
        cmd.args(["--wait-pid", &pid.to_string(), "serve"]);
        if no_tray {
            cmd.arg("--no-tray");
        }
        if let Some(ver) = show_updated_ver {
            cmd.args(["--show-updated", ver]);
        }
        if let Some(parent) = exe_path.parent() {
            cmd.current_dir(parent);
        }
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (exe_path, no_tray, show_updated_ver);
        Ok(())
    }
}

#[cfg(windows)]
mod progress_ui {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
        SetBkMode, SetTextColor, DT_LEFT, DT_SINGLELINE, DT_VCENTER, PAINTSTRUCT, TRANSPARENT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetMessageW, GetSystemMetrics, GetWindowLongPtrW, PostMessageW, PostQuitMessage,
        RegisterClassW, SetWindowLongPtrW, TranslateMessage, GWLP_USERDATA, MSG, SM_CXSCREEN,
        SM_CYSCREEN, WM_CLOSE, WM_DESTROY, WM_PAINT, WNDCLASSW, WS_BORDER, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    const RGB_BG: COLORREF = 0x0020120B; // #0B1220
    const RGB_TRACK: COLORREF = 0x003B291E; // #1E293B
    const RGB_FILL: COLORREF = 0x00FFB400; // #00B4FF
    const RGB_TEXT: COLORREF = 0x00F0E8E2; // #E2E8F0

    struct SharedState {
        pct: AtomicU32,
        status: Mutex<String>,
    }

    pub struct UpdateProgressWindow {
        hwnd: Arc<AtomicIsize>,
        state: Arc<SharedState>,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);

                let bg_brush = CreateSolidBrush(RGB_BG);
                FillRect(hdc, &rc, bg_brush);
                DeleteObject(bg_brush as _);

                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const SharedState;
                let (pct, status_txt) = if !ptr.is_null() {
                    let st = &*ptr;
                    let p = st.pct.load(Ordering::Relaxed).min(100);
                    let s = st.status.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    (p, s)
                } else {
                    (10, "Updating rgb4all...".to_string())
                };

                SetBkMode(hdc, TRANSPARENT as i32);
                SetTextColor(hdc, RGB_TEXT);

                let mut title_rc = RECT {
                    left: 20,
                    top: 14,
                    right: rc.right - 20,
                    bottom: 40,
                };
                let mut title_w = to_wide("rgb4all Updater");
                DrawTextW(
                    hdc,
                    title_w.as_mut_ptr(),
                    (title_w.len() - 1) as i32,
                    &mut title_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );

                let mut status_rc = RECT {
                    left: 20,
                    top: 42,
                    right: rc.right - 20,
                    bottom: 66,
                };
                let mut status_w = to_wide(&status_txt);
                DrawTextW(
                    hdc,
                    status_w.as_mut_ptr(),
                    (status_w.len() - 1) as i32,
                    &mut status_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );

                let bar_rc = RECT {
                    left: 20,
                    top: 76,
                    right: rc.right - 20,
                    bottom: 94,
                };
                let track_brush = CreateSolidBrush(RGB_TRACK);
                FillRect(hdc, &bar_rc, track_brush);
                DeleteObject(track_brush as _);

                let fill_w = ((bar_rc.right - bar_rc.left) as u32 * pct) / 100;
                if fill_w > 0 {
                    let fill_rc = RECT {
                        left: bar_rc.left,
                        top: bar_rc.top,
                        right: bar_rc.left + fill_w as i32,
                        bottom: bar_rc.bottom,
                    };
                    let fill_brush = CreateSolidBrush(RGB_FILL);
                    FillRect(hdc, &fill_rc, fill_brush);
                    DeleteObject(fill_brush as _);
                }

                EndPaint(hwnd, &ps);
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    impl UpdateProgressWindow {
        pub fn show(initial_status: &str) -> Self {
            let state = Arc::new(SharedState {
                pct: AtomicU32::new(10),
                status: Mutex::new(initial_status.to_string()),
            });
            let hwnd_cell = Arc::new(AtomicIsize::new(0));
            let st_clone = Arc::clone(&state);
            let hwnd_clone = Arc::clone(&hwnd_cell);
            std::thread::spawn(move || unsafe {
                let class_name = to_wide("rgb4all_upd_prog");
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: std::ptr::null_mut(),
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);
                let w = 420;
                let h = 118;
                let sx = GetSystemMetrics(SM_CXSCREEN);
                let sy = GetSystemMetrics(SM_CYSCREEN);
                let title_w = to_wide("rgb4all Updater");
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                    class_name.as_ptr(),
                    title_w.as_ptr(),
                    WS_POPUP | WS_VISIBLE | WS_BORDER,
                    (sx - w) / 2,
                    (sy - h) / 2,
                    w,
                    h,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    return;
                }
                let raw_ptr = Arc::into_raw(st_clone);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
                hwnd_clone.store(hwnd as isize, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), 1);
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Arc::from_raw(raw_ptr));
            });
            Self {
                hwnd: hwnd_cell,
                state,
            }
        }

        pub fn set_progress(&self, pct: u32, status: &str) {
            self.state.pct.store(pct.min(100), Ordering::Relaxed);
            *self.state.status.lock().unwrap_or_else(|e| e.into_inner()) = status.to_string();
            let raw = self.hwnd.load(Ordering::SeqCst);
            if raw != 0 {
                unsafe {
                    InvalidateRect(raw as HWND, std::ptr::null(), 0);
                }
            }
        }
    }

    impl Drop for UpdateProgressWindow {
        fn drop(&mut self) {
            let raw = self.hwnd.swap(0, Ordering::SeqCst);
            if raw != 0 {
                unsafe {
                    PostMessageW(raw as HWND, WM_CLOSE, 0, 0);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod progress_ui {
    pub struct UpdateProgressWindow;
    impl UpdateProgressWindow {
        pub fn show(_initial_status: &str) -> Self {
            Self
        }
        pub fn set_progress(&self, _pct: u32, _status: &str) {}
    }
}

pub use progress_ui::UpdateProgressWindow;

pub fn spawn_elevated_update_apply(
    exe_path: &Path,
    wait_pid: u32,
    include_beta: bool,
    force_stable: bool,
) -> Result<()> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
        let file: Vec<u16> = exe_path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut params_str = format!("--wait-pid {wait_pid} update --apply");
        if include_beta {
            params_str.push_str(" --include-beta");
        }
        if force_stable {
            params_str.push_str(" --force-stable");
        }
        let params: Vec<u16> = OsStr::new(&params_str).encode_wide().chain(Some(0)).collect();
        let dir_vec: Option<Vec<u16>> = exe_path
            .parent()
            .map(|p| p.as_os_str().encode_wide().chain(Some(0)).collect());
        let dir_ptr = dir_vec.as_ref().map_or(null(), |v| v.as_ptr());

        let ret = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                dir_ptr,
                SW_SHOWNORMAL,
            )
        };
        if (ret as isize) <= 32 {
            bail!("Administrator approval (UAC) is required to update rgb4all inside Program Files");
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (exe_path, wait_pid, include_beta, force_stable);
        bail!("Elevated update helper is only supported on Windows")
    }
}

pub fn run_update_cli(args: &[String]) -> Result<()> {
    let apply = args.iter().any(|a| a == "--apply");
    let include_beta = args.iter().any(|a| a == "--include-beta");
    let force_stable = args.iter().any(|a| a == "--force-stable");
    let check_only = args.iter().any(|a| a == "--check") || !apply;

    let rt = tokio::runtime::Runtime::new()?;
    if check_only && !apply {
        let info = rt.block_on(check_release(include_beta))?;
        println!("Current version : {}", info.current_version);
        println!("Latest release  : {}", info.latest_version);
        println!(
            "Status          : {}",
            if info.update_available {
                "Update available! Run 'rgb4all update --apply' to install."
            } else {
                "Up to date."
            }
        );
        return Ok(());
    }

    let prog = UpdateProgressWindow::show("Checking GitHub Releases...");
    prog.set_progress(15, "Checking GitHub Releases...");
    println!("Checking GitHub Releases for rgb4all build...");
    prog.set_progress(45, "Downloading & verifying update package (SHA-256)...");
    let bundle = rt.block_on(download_and_verify_bundle(include_beta, force_stable))?;
    prog.set_progress(80, &format!("Installing {} & migrating config...", bundle.version));
    let cur_exe = std::env::current_exe()?;
    for line in apply_verified_bundle(&cur_exe, &bundle)? {
        println!("{line}");
    }
    prog.set_progress(100, "Restarting rgb4all...");
    println!("Restarting rgb4all daemon cleanly...");
    schedule_clean_restart(&cur_exe, false, Some(&bundle.version))?;
    std::thread::sleep(std::time::Duration::from_millis(350));
    drop(prog);
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn download_url_allowlist_blocks_untrusted_origins() {
        assert!(is_allowed_download_url(
            "https://github.com/Ohannesburger/rgb4all/releases/download/v0.5.0/rgb4all-v0.5.0-windows-x86_64.zip"
        ));
        assert!(is_allowed_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset-123/asset"
        ));
        assert!(!is_allowed_download_url("http://github.com/Ohannesburger/rgb4all/a.zip"));
        assert!(!is_allowed_download_url("https://evil.example/rgb4all.zip"));
        assert!(!is_allowed_download_url("https://github.com@evil.example/a.zip"));
    }

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_semver("v0.4.1", "v0.4.0"));
        assert!(is_newer_semver("v1.0.0", "v0.4.0"));
        assert!(!is_newer_semver("v0.4.0", "v0.4.0"));
        assert!(!is_newer_semver("v0.3.9", "v0.4.0"));
    }

    #[test]
    fn parse_sha256sums_handles_bom_and_star() {
        let hash_exe = "a".repeat(64);
        let hash_zip = "b".repeat(64);
        let txt = format!("\u{feff}{hash_exe}  rgb4all.exe\r\n{hash_zip} *rgb4all-v0.4.0-windows-x86_64.zip\r\n");
        assert_eq!(parse_sha256sums(&txt, "rgb4all.exe"), Some(hash_exe));
        assert_eq!(
            parse_sha256sums(&txt, "rgb4all-v0.4.0-windows-x86_64.zip"),
            Some(hash_zip)
        );
        assert_eq!(parse_sha256sums(&txt, "missing.zip"), None);
    }

    #[test]
    fn verify_sha256_and_zip_extract_roundtrip() {
        let payload = b"MZ-fake-rgb4all-exe";
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("rgb4all-v0.4.0-windows-x86_64/rgb4all.exe", opts)
                .unwrap();
            zw.write_all(payload).unwrap();
            zw.finish().unwrap();
        }
        let zip_bytes = cursor.into_inner();
        let expected = sha256_hex(&zip_bytes);
        verify_sha256(&zip_bytes, &expected).unwrap();
        let extracted = extract_exe_from_zip(&zip_bytes).unwrap();
        assert_eq!(extracted, payload);
    }

    #[test]
    fn replace_executable_creates_bak_and_swaps() {
        let dir = std::env::temp_dir().join(format!("rgb4all-upd-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("rgb4all.exe");
        std::fs::write(&exe, b"old-bin").unwrap();
        replace_executable_with_backup(&exe, b"new-bin").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new-bin");
        assert_eq!(std::fs::read(dir.join("rgb4all.exe.bak")).unwrap(), b"old-bin");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_bundle_verifies_daemon_and_ui_binaries() {
        let daemon_bytes = b"MZ-daemon-v060";
        let ui_bytes = b"MZ-ui-v060";
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("rgb4all-v0.6.0-windows-x86_64/rgb4all.exe", opts)
                .unwrap();
            zw.write_all(daemon_bytes).unwrap();
            zw.start_file("rgb4all-v0.6.0-windows-x86_64/rgb4all-ui.exe", opts)
                .unwrap();
            zw.write_all(ui_bytes).unwrap();
            zw.finish().unwrap();
        }
        let zip_bytes = cursor.into_inner();
        let sha_txt = format!(
            "{}  rgb4all.exe\n{}  rgb4all-ui.exe\n",
            sha256_hex(daemon_bytes),
            sha256_hex(ui_bytes)
        );
        let bundle = extract_bundle_from_zip(&zip_bytes, "v0.6.0".into(), Some(&sha_txt)).unwrap();
        assert_eq!(bundle.version, "v0.6.0");
        assert_eq!(bundle.daemon_exe, daemon_bytes);
        assert_eq!(bundle.ui_exe.as_deref(), Some(ui_bytes.as_slice()));
    }
}
