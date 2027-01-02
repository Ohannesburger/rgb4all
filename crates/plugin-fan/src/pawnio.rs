use crate::{FanSensorSnap, TempSensorSnap};
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

const PAWNIO_MODULES_API: &str =
    "https://api.github.com/repos/namazso/PawnIO.Modules/releases/latest";
const MAX_PAWNIO_HTTP_BYTES: usize = 16 * 1024 * 1024;
const MAX_PAWNIO_ENTRY_BYTES: u64 = 16 * 1024 * 1024;

fn is_allowed_pawnio_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    if host.is_empty() || authority.contains('@') {
        return false;
    }
    matches!(
        host.as_str(),
        "api.github.com"
            | "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    )
}

async fn read_response_bytes_capped(
    mut resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    if let Some(len) = resp.content_length() {
        if len > max_bytes as u64 {
            bail!("PawnIO HTTP response exceeds safety limit ({max_bytes} bytes)");
        }
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if out.len().saturating_add(chunk.len()) > max_bytes {
            bail!("PawnIO HTTP response body exceeds safety limit ({max_bytes} bytes)");
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

fn extract_pawnio_modules_from_zip(
    zip_bytes: &[u8],
    out_dir: &Path,
    max_entry_bytes: u64,
) -> Result<Vec<String>> {
    let cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(cursor)?;
    std::fs::create_dir_all(out_dir)?;

    let mut extracted = Vec::new();
    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let Ok(raw_name) = file.name() else {
            continue;
        };
        let fname = Path::new(raw_name.as_ref())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if matches!(fname.as_str(), "IntelMSR.bin" | "LpcIO.bin") {
            let cap = file.size().min(max_entry_bytes) as usize;
            let mut buf = Vec::with_capacity(cap);
            file.take(max_entry_bytes + 1).read_to_end(&mut buf)?;
            if buf.len() as u64 > max_entry_bytes {
                bail!("PawnIO module {fname} exceeds safety limit ({max_entry_bytes} bytes)");
            }
            verify_pawnio_module_sha256(&fname, &buf)?;
            std::fs::write(out_dir.join(&fname), &buf)?;
            extracted.push(fname);
        }
    }
    Ok(extracted)
}

const KNOWN_PAWNIO_SHA256: &[(&str, &str)] = &[
    (
        "IntelMSR.bin",
        "30a5a302283de1e080dfee99e686eca91d7e53e911095cb91a320fb961f1ce12",
    ),
    (
        "LpcIO.bin",
        "b3896a1cab0d808fca31fe2ebcae045d59dac690da87b17c858bb8da357eb45e",
    ),
];

pub fn verify_pawnio_module_sha256(name: &str, bytes: &[u8]) -> Result<()> {
    let Some((_, expected)) = KNOWN_PAWNIO_SHA256.iter().find(|(n, _)| *n == name) else {
        return Ok(());
    };
    let digest = Sha256::digest(bytes);
    let mut actual = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut actual, "{b:02x}");
    }
    if actual != *expected {
        bail!("PawnIO module {name} SHA-256 mismatch: expected {expected}, got {actual}");
    }
    Ok(())
}

pub fn is_pawnio_driver_installed() -> bool {
    #[cfg(windows)]
    {
        for env_key in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
            if let Ok(pf) = std::env::var(env_key) {
                let dir = PathBuf::from(pf).join("PawnIO");
                if dir.join("PawnIOLib.dll").is_file() || dir.join("PawnIO.sys").is_file() {
                    return true;
                }
            }
        }
        Path::new(r"C:\Program Files\PawnIO\PawnIOLib.dll").is_file()
            || Path::new(r"C:\Program Files\PawnIO\PawnIO.sys").is_file()
            || Path::new(r"C:\Windows\System32\drivers\PawnIO.sys").is_file()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn find_pawnio_module(plugins_dir: &Path, name: &str) -> Option<PathBuf> {
    let candidates = [
        plugins_dir.join("pawnio").join(name),
        PathBuf::from(r"C:\Program Files\PawnIO").join(name),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Fetches signed `IntelMSR.bin` and `LpcIO.bin` from official `namazso/PawnIO.Modules` release
/// into `<plugins_dir>/pawnio/` when PawnIO is installed on Windows.
pub async fn ensure_pawnio_modules(plugins_dir: &Path) -> Result<Vec<String>> {
    let need_msr = find_pawnio_module(plugins_dir, "IntelMSR.bin").is_none();
    let need_lpc = find_pawnio_module(plugins_dir, "LpcIO.bin").is_none();
    if !need_msr && !need_lpc {
        return Ok(Vec::new());
    }

    let client = reqwest::Client::builder()
        .user_agent("rgb4all-fan-plugin/0.7.0")
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 10 {
                attempt.error("too many redirects")
            } else if !is_allowed_pawnio_url(attempt.url().as_str()) {
                attempt.error("blocked untrusted PawnIO redirect URL")
            } else {
                attempt.follow()
            }
        }))
        .build()?;
    let rel_resp = client
        .get(PAWNIO_MODULES_API)
        .send()
        .await?
        .error_for_status()?;
    let rel_bytes = read_response_bytes_capped(rel_resp, MAX_PAWNIO_HTTP_BYTES).await?;
    let rel: serde_json::Value = serde_json::from_slice(&rel_bytes)?;
    let zip_url = rel["assets"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find_map(|a| a["browser_download_url"].as_str())
                .filter(|u| {
                    u.starts_with("https://github.com/namazso/PawnIO.Modules/")
                        || u.starts_with("https://objects.githubusercontent.com/")
                })
        })
        .context("No valid PawnIO.Modules release zip asset found")?;

    let zip_resp = client.get(zip_url).send().await?.error_for_status()?;
    let bytes = read_response_bytes_capped(zip_resp, MAX_PAWNIO_HTTP_BYTES).await?;
    let out_dir = plugins_dir.join("pawnio");
    extract_pawnio_modules_from_zip(&bytes, &out_dir, MAX_PAWNIO_ENTRY_BYTES)
}

#[cfg(windows)]
mod win_impl {
    use super::*;
    use libloading::Library;
    use std::ffi::CString;
    use std::os::raw::{c_char, c_void};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{OpenMutexW, ReleaseMutex, WaitForSingleObject};

    type PawnioOpenFn = unsafe extern "system" fn(*mut *mut c_void) -> i32;
    type PawnioLoadFn = unsafe extern "system" fn(*mut c_void, *const u8, usize) -> i32;
    type PawnioExecuteFn = unsafe extern "system" fn(
        *mut c_void,
        *const c_char,
        *const u64,
        usize,
        *mut u64,
        usize,
        *mut usize,
    ) -> i32;
    type PawnioCloseFn = unsafe extern "system" fn(*mut c_void) -> i32;

    struct PawnIoMod {
        _lib: Library,
        handle: *mut c_void,
        exec_fn: PawnioExecuteFn,
        close_fn: PawnioCloseFn,
    }

    unsafe impl Send for PawnIoMod {}
    unsafe impl Sync for PawnIoMod {}

    impl PawnIoMod {
        fn open(bin_path: &Path) -> Result<Self> {
            let mut candidates = Vec::new();
            for env_key in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
                if let Ok(pf) = std::env::var(env_key) {
                    candidates.push(PathBuf::from(pf).join("PawnIO").join("PawnIOLib.dll"));
                }
            }
            candidates.push(PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"));
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    candidates.push(dir.join("PawnIOLib.dll"));
                }
            }
            candidates.push(PathBuf::from(r"C:\Windows\System32\PawnIOLib.dll"));
            let dll_path = candidates
                .into_iter()
                .find(|p| p.is_file())
                .unwrap_or_else(|| PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"));
            let bin = std::fs::read(bin_path)?;
            unsafe {
                let lib = Library::new(&dll_path)?;
                let open_fn: libloading::Symbol<PawnioOpenFn> = lib.get(b"pawnio_open\0")?;
                let load_fn: libloading::Symbol<PawnioLoadFn> = lib.get(b"pawnio_load\0")?;
                let exec_fn: PawnioExecuteFn = *lib.get::<PawnioExecuteFn>(b"pawnio_execute\0")?;
                let close_fn: PawnioCloseFn = *lib.get::<PawnioCloseFn>(b"pawnio_close\0")?;

                let mut handle: *mut c_void = std::ptr::null_mut();
                let hr = open_fn(&mut handle);
                if hr < 0 || handle.is_null() {
                    bail!("pawnio_open failed: 0x{:08X}", hr as u32);
                }
                let hr = load_fn(handle, bin.as_ptr(), bin.len());
                if hr < 0 {
                    let _ = close_fn(handle);
                    bail!("pawnio_load({}) failed: 0x{:08X}", bin_path.display(), hr as u32);
                }
                Ok(Self {
                    _lib: lib,
                    handle,
                    exec_fn,
                    close_fn,
                })
            }
        }

        fn exec(&self, name: &str, in_buf: &[u64], out_len: usize) -> Result<Vec<u64>> {
            let cname = CString::new(name)?;
            let mut out = vec![0u64; out_len.max(1)];
            let mut ret_len = 0usize;
            let hr = unsafe {
                (self.exec_fn)(
                    self.handle,
                    cname.as_ptr(),
                    in_buf.as_ptr(),
                    in_buf.len(),
                    out.as_mut_ptr(),
                    out_len,
                    &mut ret_len,
                )
            };
            if hr < 0 {
                bail!("pawnio_execute({name}) failed: 0x{:08X}", hr as u32);
            }
            out.truncate(ret_len);
            Ok(out)
        }
    }

    impl Drop for PawnIoMod {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.close_fn)(self.handle);
            }
        }
    }

    struct IsaMutexGuard(Option<HANDLE>);

    impl IsaMutexGuard {
        fn acquire_10ms() -> Self {
            use std::os::windows::ffi::OsStrExt;
            let name: Vec<u16> = std::ffi::OsStr::new(r"Global\Access_ISABUS.HTP.Method")
                .encode_wide()
                .chain(Some(0))
                .collect();
            unsafe {
                let h = OpenMutexW(0x0010_0000, 0, name.as_ptr()); // SYNCHRONIZE
                if h.is_null() {
                    return Self(None);
                }
                let wr = WaitForSingleObject(h, 10);
                if wr == WAIT_OBJECT_0 || wr == WAIT_ABANDONED {
                    Self(Some(h))
                } else {
                    CloseHandle(h);
                    Self(None)
                }
            }
        }
    }

    impl Drop for IsaMutexGuard {
        fn drop(&mut self) {
            if let Some(h) = self.0.take() {
                unsafe {
                    let _ = ReleaseMutex(h);
                    CloseHandle(h);
                }
            }
        }
    }

    const NCT_PWM_OUT_REG: [u16; 7] = [0x001, 0x003, 0x011, 0x013, 0x015, 0x017, 0x029];
    const NCT_PWM_CMD_REG: [u16; 7] = [0x109, 0x209, 0x309, 0x809, 0x909, 0xA09, 0xB09];
    const NCT_CTRL_MODE_REG: [u16; 7] = [0x102, 0x202, 0x302, 0x802, 0x902, 0xA02, 0xB02];
    const NCT_FAN_CNT_REG: [u16; 7] = [0x4B0, 0x4B2, 0x4B4, 0x4B6, 0x4B8, 0x4BA, 0x4CC];

    pub struct PawnIoFanBackend {
        msr: Option<PawnIoMod>,
        lpc: Option<PawnIoMod>,
        hwm_bar: Option<u16>,
        chip_name: Option<String>,
        chip_slug: String,
        fan_count: usize,
        saved_mode: [Option<u8>; 7],
        saved_pwm: [Option<u8>; 7],
        last_rapl: std::sync::Mutex<Option<(u32, std::time::Instant)>>,
    }

    impl PawnIoFanBackend {
        pub fn open(plugins_dir: &Path) -> Self {
            let msr = find_pawnio_module(plugins_dir, "IntelMSR.bin")
                .and_then(|p| PawnIoMod::open(&p).ok());
            let mut lpc = find_pawnio_module(plugins_dir, "LpcIO.bin")
                .and_then(|p| PawnIoMod::open(&p).ok());
            let mut hwm_bar = None;
            let mut chip_name = None;
            let mut chip_slug = "nct6796dr".to_string();
            let mut fan_count = 0usize;

            if let Some(ref lpc_mod) = lpc {
                if let Some((bar, cname, slug, count)) = probe_nuvoton_lpc(lpc_mod) {
                    hwm_bar = Some(bar);
                    chip_name = Some(cname);
                    chip_slug = slug;
                    fan_count = count;
                } else {
                    lpc = None;
                }
            }

            Self {
                msr,
                lpc,
                hwm_bar,
                chip_name,
                chip_slug,
                fan_count,
                saved_mode: [None; 7],
                saved_pwm: [None; 7],
                last_rapl: std::sync::Mutex::new(None),
            }
        }

        pub fn cpu_ready(&self) -> bool {
            self.msr.is_some()
        }

        pub fn superio_ready(&self) -> bool {
            self.lpc.is_some() && self.hwm_bar.is_some()
        }

        pub fn chip_name(&self) -> Option<&str> {
            self.chip_name.as_deref()
        }

        pub fn reinit_after_wake(&mut self, plugins_dir: &Path) {
            self.restore_all_auto();
            *self = Self::open(plugins_dir);
        }

        pub fn control_descriptors(&self) -> Vec<(String, String, String)> {
            if !self.superio_ready() {
                return Vec::new();
            }
            (0..self.fan_count)
                .map(|i| {
                    (
                        format!("/lpc/{}/control/{i}", self.chip_slug),
                        format!("Fan #{}", i + 1),
                        "PawnIO Super I/O".to_string(),
                    )
                })
                .collect()
        }

        pub fn poll_sensors(&self) -> (Vec<TempSensorSnap>, Vec<FanSensorSnap>) {
            let mut temps = Vec::new();
            let mut fans = Vec::new();

            if let Some(ref msr) = self.msr {
                let tj_max = msr
                    .exec("ioctl_read_msr", &[0x1A2], 1)
                    .ok()
                    .and_then(|v| v.first().copied())
                    .map(|val| ((val >> 16) & 0xFF) as f32)
                    .filter(|&t| (60.0..=125.0).contains(&t))
                    .unwrap_or(100.0);
                if let Ok(out) = msr.exec("ioctl_read_msr", &[0x1B1], 1) {
                    if let Some(&val) = out.first() {
                        let valid = (val & (1 << 31)) != 0;
                        if valid {
                            let delta = ((val >> 16) & 0x7F) as f32;
                            temps.push(TempSensorSnap {
                                id: "/intelcpu/0/temperature/26".into(),
                                name: "Intel CPU Package".into(),
                                source: "PawnIO MSR".into(),
                                temp_c: Some((tj_max - delta).clamp(0.0, 125.0)),
                            });
                        }
                    }
                }
            }

            if let (Some(ref lpc), Some(bar)) = (&self.lpc, self.hwm_bar) {
                let _guard = IsaMutexGuard::acquire_10ms();
                for i in 0..self.fan_count {
                    let hi = read_nct_reg(lpc, bar, NCT_FAN_CNT_REG[i]);
                    let lo = read_nct_reg(lpc, bar, NCT_FAN_CNT_REG[i] + 1);
                    let rpm = match (hi, lo) {
                        (Ok(h), Ok(l)) => {
                            let cnt = ((h as u32) << 5) | ((l as u32) & 0x1F);
                            if (0x15..0x1FFF).contains(&cnt) {
                                Some((1_350_000.0 / cnt as f32).round())
                            } else {
                                Some(0.0)
                            }
                        }
                        _ => None,
                    };
                    let duty_pct = read_nct_reg(lpc, bar, NCT_PWM_OUT_REG[i])
                        .ok()
                        .map(|v| ((v as f32) * 100.0 / 255.0).round().clamp(0.0, 100.0));
                    fans.push(FanSensorSnap {
                        id: format!("/lpc/{}/fan/{i}", self.chip_slug),
                        name: format!("Fan #{}", i + 1),
                        rpm,
                        duty_pct,
                    });
                }
            }

            (temps, fans)
        }

        pub fn read_cpu_power_w(&self) -> Option<f32> {
            let msr = self.msr.as_ref()?;
            let unit_raw = msr
                .exec("ioctl_read_msr", &[0x606], 1)
                .ok()
                .and_then(|v| v.first().copied())?;
            let esu = ((unit_raw >> 8) & 0x1F) as i32;
            let energy_unit = 0.5_f64.powi(esu);
            let pkg_raw = msr
                .exec("ioctl_read_msr", &[0x611], 1)
                .ok()
                .and_then(|v| v.first().copied())?;
            let cur_ticks = (pkg_raw & 0xFFFF_FFFF) as u32;
            let now = std::time::Instant::now();
            let mut guard = self.last_rapl.lock().unwrap_or_else(|e| e.into_inner());
            let prev = *guard;
            *guard = Some((cur_ticks, now));
            let (prev_ticks, prev_ts) = prev?;
            let dt = now.duration_since(prev_ts).as_secs_f64();
            if dt < 0.05 {
                return None;
            }
            let delta = cur_ticks.wrapping_sub(prev_ticks) as f64;
            let watts = (delta * energy_unit) / dt;
            (watts.is_finite() && (1.0..=450.0).contains(&watts)).then_some(watts as f32)
        }

        pub fn read_cpu_core_voltage_v(&self) -> Option<f32> {
            let msr = self.msr.as_ref()?;
            let perf_raw = msr
                .exec("ioctl_read_msr", &[0x198], 1)
                .ok()
                .and_then(|v| v.first().copied())?;
            let raw_vid = ((perf_raw >> 32) & 0xFFFF) as f32;
            let v = raw_vid / 8192.0;
            (0.4..=1.75)
                .contains(&v)
                .then_some((v * 1000.0).round() / 1000.0)
        }

        pub fn set_duty(&mut self, index: usize, pct: f32) -> Result<()> {
            let (Some(ref lpc), Some(bar)) = (&self.lpc, self.hwm_bar) else {
                bail!("PawnIO Super I/O unavailable");
            };
            if index >= self.fan_count || index >= 7 {
                bail!("Invalid Super I/O fan index {index}");
            }
            let _guard = IsaMutexGuard::acquire_10ms();
            if self.saved_mode[index].is_none() {
                self.saved_mode[index] = read_nct_reg(lpc, bar, NCT_CTRL_MODE_REG[index]).ok();
                self.saved_pwm[index] = read_nct_reg(lpc, bar, NCT_PWM_CMD_REG[index]).ok();
            }
            let raw_pwm = (pct.clamp(0.0, 100.0) * 255.0 / 100.0).round() as u8;
            write_nct_reg(lpc, bar, NCT_CTRL_MODE_REG[index], 0)?;
            write_nct_reg(lpc, bar, NCT_PWM_CMD_REG[index], raw_pwm)?;
            Ok(())
        }

        pub fn restore_auto(&mut self, index: usize) -> Result<()> {
            let (Some(ref lpc), Some(bar)) = (&self.lpc, self.hwm_bar) else {
                return Ok(());
            };
            if index >= 7 {
                return Ok(());
            }
            if let (Some(mode), Some(pwm)) = (self.saved_mode[index].take(), self.saved_pwm[index].take()) {
                let _guard = IsaMutexGuard::acquire_10ms();
                let _ = write_nct_reg(lpc, bar, NCT_CTRL_MODE_REG[index], mode);
                let _ = write_nct_reg(lpc, bar, NCT_PWM_CMD_REG[index], pwm);
            }
            Ok(())
        }

        pub fn restore_all_auto(&mut self) {
            for i in 0..7 {
                if self.saved_mode[i].is_some() {
                    let _ = self.restore_auto(i);
                }
            }
        }
    }

    impl Drop for PawnIoFanBackend {
        fn drop(&mut self) {
            self.restore_all_auto();
        }
    }

    fn probe_nuvoton_lpc(lpc: &PawnIoMod) -> Option<(u16, String, String, usize)> {
        let _guard = IsaMutexGuard::acquire_10ms();
        for slot in [0u64, 1u64] {
            if lpc.exec("ioctl_select_slot", &[slot], 0).is_err() {
                continue;
            }
            let port = if slot == 0 { 0x2Eu64 } else { 0x4Eu64 };
            // Enter Winbond/Nuvoton extended function mode: write 0x87 twice
            let _ = lpc.exec("ioctl_pio_outb", &[port, 0x87], 0);
            let _ = lpc.exec("ioctl_pio_outb", &[port, 0x87], 0);

            let chip_id = lpc
                .exec("ioctl_superio_inw", &[0x20], 1)
                .ok()
                .and_then(|v| v.first().copied())
                .unwrap_or(0) as u16;

            let info = match chip_id & 0xFFF0 {
                0xC560 => Some(("Nuvoton NCT6779D", "nct6779d", 5)),
                0xC800 => Some(("Nuvoton NCT6791D", "nct6791d", 6)),
                0xC910 => Some(("Nuvoton NCT6792D", "nct6792d", 6)),
                0xD120 => Some(("Nuvoton NCT6793D", "nct6793d", 6)),
                0xD350 => Some(("Nuvoton NCT6795D", "nct6795d", 6)),
                0xD420 => Some(("Nuvoton NCT6796D-R", "nct6796dr", 7)),
                0xD450 => Some(("Nuvoton NCT6797D", "nct6797d", 7)),
                0xD428 | 0xD429 => Some(("Nuvoton NCT6798D", "nct6798d", 7)),
                0xD800 => Some(("Nuvoton NCT6799D", "nct6799d", 7)),
                _ => None,
            };

            if let Some((cname, slug, count)) = info {
                if lpc.exec("ioctl_find_bars", &[], 0).is_ok() {
                    // Select LDN 0x0B (Hardware Monitor) and read BAR at 0x60
                    let _ = lpc.exec("ioctl_superio_outb", &[0x07, 0x0B], 0);
                    let bar = lpc
                        .exec("ioctl_superio_inw", &[0x60], 1)
                        .ok()
                        .and_then(|v| v.first().copied())
                        .unwrap_or(0) as u16
                        & 0xFFF8;
                    let _ = lpc.exec("ioctl_pio_outb", &[port, 0xAA], 0);
                    if bar >= 0x100 {
                        return Some((bar, cname.to_string(), slug.to_string(), count));
                    }
                }
            }
            let _ = lpc.exec("ioctl_pio_outb", &[port, 0xAA], 0);
        }
        None
    }

    fn read_nct_reg(lpc: &PawnIoMod, bar: u16, reg: u16) -> Result<u8> {
        let bank = (reg >> 8) as u64;
        let offset = (reg & 0xFF) as u64;
        let addr_port = (bar + 5) as u64;
        let data_port = (bar + 6) as u64;
        lpc.exec("ioctl_pio_outb", &[addr_port, 0x4E], 0)?;
        lpc.exec("ioctl_pio_outb", &[data_port, bank], 0)?;
        lpc.exec("ioctl_pio_outb", &[addr_port, offset], 0)?;
        let out = lpc.exec("ioctl_pio_inb", &[data_port], 1)?;
        Ok(out.first().copied().unwrap_or(0) as u8)
    }

    fn write_nct_reg(lpc: &PawnIoMod, bar: u16, reg: u16, val: u8) -> Result<()> {
        let bank = (reg >> 8) as u64;
        let offset = (reg & 0xFF) as u64;
        let addr_port = (bar + 5) as u64;
        let data_port = (bar + 6) as u64;
        lpc.exec("ioctl_pio_outb", &[addr_port, 0x4E], 0)?;
        lpc.exec("ioctl_pio_outb", &[data_port, bank], 0)?;
        lpc.exec("ioctl_pio_outb", &[addr_port, offset], 0)?;
        lpc.exec("ioctl_pio_outb", &[data_port, val as u64], 0)?;
        Ok(())
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::*;
    pub struct PawnIoFanBackend;
    impl PawnIoFanBackend {
        pub fn open(_plugins_dir: &Path) -> Self {
            Self
        }
        pub fn cpu_ready(&self) -> bool {
            false
        }
        pub fn superio_ready(&self) -> bool {
            false
        }
        pub fn chip_name(&self) -> Option<&str> {
            None
        }
        pub fn reinit_after_wake(&mut self, _plugins_dir: &Path) {}
        pub fn control_descriptors(&self) -> Vec<(String, String, String)> {
            Vec::new()
        }
        pub fn poll_sensors(&self) -> (Vec<TempSensorSnap>, Vec<FanSensorSnap>) {
            (Vec::new(), Vec::new())
        }
        pub fn read_cpu_power_w(&self) -> Option<f32> {
            None
        }
        pub fn read_cpu_core_voltage_v(&self) -> Option<f32> {
            None
        }
        pub fn set_duty(&mut self, _index: usize, _pct: f32) -> Result<()> {
            Ok(())
        }
        pub fn restore_auto(&mut self, _index: usize) -> Result<()> {
            Ok(())
        }
        pub fn restore_all_auto(&mut self) {}
    }
}

pub use win_impl::PawnIoFanBackend;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_pawnio_module_sha256() {
        assert!(verify_pawnio_module_sha256("IntelMSR.bin", b"tampered").is_err());
        assert!(verify_pawnio_module_sha256("Unknown.bin", b"anything").is_ok());
    }

    #[test]
    fn zip_extraction_rejects_oversized_entry() {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("IntelMSR.bin", opts).unwrap();
            zw.write_all(&[0xAAu8; 64]).unwrap();
            zw.finish().unwrap();
        }
        let zip_bytes = cursor.into_inner();
        let out_dir = std::env::temp_dir().join(format!("rgb4all-pawnio-test-{}", std::process::id()));
        let err = extract_pawnio_modules_from_zip(&zip_bytes, &out_dir, 32).unwrap_err();
        assert!(err.to_string().contains("exceeds safety limit"));
        let _ = std::fs::remove_dir_all(&out_dir);
    }

    #[test]
    fn allowed_pawnio_urls_enforce_https_github_allowlist() {
        assert!(is_allowed_pawnio_url("https://api.github.com/repos/namazso/PawnIO.Modules/releases/latest"));
        assert!(is_allowed_pawnio_url("https://objects.githubusercontent.com/github-production-release-asset/foo.zip"));
        assert!(!is_allowed_pawnio_url("http://github.com/namazso/PawnIO.Modules/releases/latest"));
        assert!(!is_allowed_pawnio_url("https://evil.example/pawnio.zip"));
        assert!(!is_allowed_pawnio_url("https://github.com@evil.example/pawnio.zip"));
    }
}
