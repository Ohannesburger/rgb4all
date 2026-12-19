#![allow(non_snake_case, dead_code)]

use anyhow::{bail, Result};
use libloading::Library;
use rgb_core::{AmdDriverConfig, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use std::ops::RangeInclusive;
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};

const I2C_SMBUS_WRITE: u64 = 0;
const I2C_SMBUS_READ: u64 = 1;
const I2C_SMBUS_BYTE_DATA: u64 = 2;
const I2C_SMBUS_WORD_DATA: u64 = 3;
const I2C_SMBUS_BLOCK_DATA: u64 = 5;

pub const PIIX4_MODULE_NAME: &str = "SmbusPIIX4.bin";
pub const DDR4_SMBUS_RANGE: RangeInclusive<u8> = 0x58..=0x5F;
pub const DDR5_SMBUS_RANGE: RangeInclusive<u8> = 0x18..=0x1F;
pub const DIMM_REG_COLOR_BLOCK: u8 = 0x31;
pub const DIMM_LED_COUNT: usize = 10;
pub const DIMM_PACKET_LEN: usize = DIMM_LED_COUNT * 3 + 2;

type PawnioVersionFn = unsafe extern "system" fn(*mut u32) -> i32;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmdDimmGeneration {
    Ddr4,
    Ddr5,
}

impl AmdDimmGeneration {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ddr4 => "DDR4",
            Self::Ddr5 => "DDR5",
        }
    }
}

pub fn classify_dimm_addr(addr: u8) -> Option<AmdDimmGeneration> {
    if DDR4_SMBUS_RANGE.contains(&addr) {
        Some(AmdDimmGeneration::Ddr4)
    } else if DDR5_SMBUS_RANGE.contains(&addr) {
        Some(AmdDimmGeneration::Ddr5)
    } else {
        None
    }
}

pub fn all_dimm_scan_addrs() -> Vec<u8> {
    DDR4_SMBUS_RANGE.chain(DDR5_SMBUS_RANGE).collect()
}

pub fn is_supported_dimm_signature(r43: u8, r44: u8) -> bool {
    matches!(r43, 0x1A | 0x1B | 0x1C) && matches!(r44, 0x01 | 0x03 | 0x04)
}

pub fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Builds a 32-byte SMBus DRAM RGB direct packet: [LED_COUNT(10), R,G,B * 10, CRC-8].
pub fn build_color_packet(color: RgbColor) -> [u8; DIMM_PACKET_LEN] {
    let mut pkt = [0u8; DIMM_PACKET_LEN];
    pkt[0] = DIMM_LED_COUNT as u8;
    for i in 0..DIMM_LED_COUNT {
        let off = 1 + i * 3;
        pkt[off] = color.r;
        pkt[off + 1] = color.g;
        pkt[off + 2] = color.b;
    }
    pkt[DIMM_PACKET_LEN - 1] = crc8(&pkt[..DIMM_PACKET_LEN - 1]);
    pkt
}

/// Packs an SMBus block write payload (1..=32 bytes) into PawnIO's 9-word `ioctl_smbus_xfer` buffer.
pub fn build_block_write_inbuf(addr: u8, reg: u8, data: &[u8]) -> Result<[u64; 9]> {
    if data.is_empty() || data.len() > 32 {
        bail!("SMBus block write length must be 1..=32");
    }
    let mut bytes = [0u8; 40];
    bytes[0] = data.len() as u8;
    bytes[1..1 + data.len()].copy_from_slice(data);

    let mut in_buf = [0u64; 9];
    in_buf[0] = addr as u64;
    in_buf[1] = I2C_SMBUS_WRITE;
    in_buf[2] = reg as u64;
    in_buf[3] = I2C_SMBUS_BLOCK_DATA;
    for i in 0..5 {
        let chunk: [u8; 8] = bytes[i * 8..(i + 1) * 8].try_into().unwrap();
        in_buf[4 + i] = u64::from_le_bytes(chunk);
    }
    Ok(in_buf)
}

/// Encodes a DRAM packet into `(register, word)` pairs for the `0x90`/`0xA0` word-write fallback.
pub fn encode_word_write_chunks(pkt: &[u8]) -> Vec<(u8, u16)> {
    let mut ops = Vec::new();
    let mut idx = 0usize;
    while idx < pkt.len() {
        let mut reg0 = if idx == 0 { 0x90u8 } else { 0xA0u8 };
        let mut reg1 = 0x00u8;
        let mut w0 = pkt[idx] as u16;
        idx += 1;
        if idx < pkt.len() {
            w0 |= (pkt[idx] as u16) << 8;
            idx += 1;
        }
        let mut w1 = 0u16;
        if idx < pkt.len() {
            reg1 = 0xA0 | ((pkt[idx] & 0xF0) >> 4);
            reg0 |= pkt[idx] & 0x0F;
            idx += 1;
        }
        if idx < pkt.len() {
            w1 = pkt[idx] as u16;
            idx += 1;
        }
        if idx < pkt.len() {
            w1 |= (pkt[idx] as u16) << 8;
            idx += 1;
        }
        ops.push((reg0, w0));
        if reg1 > 0 {
            ops.push((reg1, w1));
        }
    }
    ops
}

pub fn find_module_in(search_dirs: &[PathBuf], file_name: &str) -> Option<PathBuf> {
    search_dirs
        .iter()
        .map(|d| d.join(file_name))
        .find(|p| p.is_file())
}

fn candidate_search_dirs() -> Vec<PathBuf> {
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

pub fn find_piix4_module() -> Option<PathBuf> {
    find_module_in(&candidate_search_dirs(), PIIX4_MODULE_NAME)
}

fn find_pawnio_dll() -> PathBuf {
    let dirs = candidate_search_dirs();
    find_module_in(&dirs, "PawnIOLib.dll")
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"))
}

pub struct PawnIoPiix4Smbus {
    _lib: Library,
    handle: *mut c_void,
    execute_fn: PawnioExecuteFn,
    close_fn: PawnioCloseFn,
    pub version: u32,
    pub module_path: PathBuf,
}

unsafe impl Send for PawnIoPiix4Smbus {}
unsafe impl Sync for PawnIoPiix4Smbus {}

impl Drop for PawnIoPiix4Smbus {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                let _ = (self.close_fn)(self.handle);
            }
        }
    }
}

impl PawnIoPiix4Smbus {
    pub fn open(bin_path: &Path) -> Result<Self> {
        #[cfg(not(windows))]
        {
            let _ = bin_path;
            bail!("PawnIO PIIX4 SMBus is only supported on Windows");
        }

        #[cfg(windows)]
        unsafe {
            let dll_path = find_pawnio_dll();
            let lib = Library::new(&dll_path)?;

            let ver_fn: libloading::Symbol<PawnioVersionFn> = lib.get(b"pawnio_version\0")?;
            let open_fn: libloading::Symbol<PawnioOpenFn> = lib.get(b"pawnio_open\0")?;
            let load_fn: libloading::Symbol<PawnioLoadFn> = lib.get(b"pawnio_load\0")?;
            let exec_sym: libloading::Symbol<PawnioExecuteFn> = lib.get(b"pawnio_execute\0")?;
            let close_sym: libloading::Symbol<PawnioCloseFn> = lib.get(b"pawnio_close\0")?;
            let execute_fn: PawnioExecuteFn = *exec_sym;
            let close_fn: PawnioCloseFn = *close_sym;

            let mut version = 0u32;
            let hr = ver_fn(&mut version);
            if hr < 0 {
                bail!("pawnio_version failed: 0x{:08X}", hr as u32);
            }

            let mut handle: *mut c_void = std::ptr::null_mut();
            let hr_open = open_fn(&mut handle);
            if hr_open < 0 || handle.is_null() {
                bail!("pawnio_open failed: 0x{:08X} (run as Admin if access denied)", hr_open as u32);
            }

            let blob = std::fs::read(bin_path)?;
            let hr_load = load_fn(handle, blob.as_ptr(), blob.len());
            if hr_load < 0 {
                let _ = close_fn(handle);
                bail!("pawnio_load({}) failed: 0x{:08X}", bin_path.display(), hr_load as u32);
            }

            Ok(Self {
                _lib: lib,
                handle,
                execute_fn,
                close_fn,
                version,
                module_path: bin_path.to_path_buf(),
            })
        }
    }

    pub fn read_byte_data(&self, addr: u8, reg: u8) -> Result<u8> {
        let in_buf = [addr as u64, I2C_SMBUS_READ, reg as u64, I2C_SMBUS_BYTE_DATA];
        let mut out_buf = [0u64; 5];
        let mut ret_size = 0usize;
        let hr = unsafe {
            (self.execute_fn)(
                self.handle,
                b"ioctl_smbus_xfer\0".as_ptr() as *const c_char,
                in_buf.as_ptr(),
                in_buf.len(),
                out_buf.as_mut_ptr(),
                out_buf.len(),
                &mut ret_size,
            )
        };
        if hr < 0 {
            bail!("piix4 smbus read 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
        }
        Ok((out_buf[0] & 0xFF) as u8)
    }

    pub fn write_word_data(&self, addr: u8, reg: u8, word: u16) -> Result<()> {
        let in_buf = [addr as u64, I2C_SMBUS_WRITE, reg as u64, I2C_SMBUS_WORD_DATA, word as u64];
        let mut out_buf = [0u64; 5];
        let mut ret_size = 0usize;
        let hr = unsafe {
            (self.execute_fn)(
                self.handle,
                b"ioctl_smbus_xfer\0".as_ptr() as *const c_char,
                in_buf.as_ptr(),
                in_buf.len(),
                out_buf.as_mut_ptr(),
                out_buf.len(),
                &mut ret_size,
            )
        };
        if hr < 0 {
            bail!("piix4 smbus word write 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
        }
        Ok(())
    }

    pub fn write_block_data(&self, addr: u8, reg: u8, data: &[u8]) -> Result<()> {
        let in_buf = build_block_write_inbuf(addr, reg, data)?;
        let mut out_buf = [0u64; 5];
        let mut ret_size = 0usize;
        let hr = unsafe {
            (self.execute_fn)(
                self.handle,
                b"ioctl_smbus_xfer\0".as_ptr() as *const c_char,
                in_buf.as_ptr(),
                in_buf.len(),
                out_buf.as_mut_ptr(),
                out_buf.len(),
                &mut ret_size,
            )
        };
        if hr < 0 {
            bail!("piix4 smbus block write 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
        }
        Ok(())
    }
}

pub struct AmdSmbusDimmDevice {
    id: String,
    info: DeviceInfo,
    smbus: PawnIoPiix4Smbus,
    dimm_addrs: Vec<u8>,
    safe_mode: bool,
}

impl RgbDevice for AmdSmbusDimmDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        if self.safe_mode || self.dimm_addrs.is_empty() {
            return Ok(());
        }

        let pkt = build_color_packet(color);
        for &addr in &self.dimm_addrs {
            if let Err(e) = self.smbus.write_block_data(addr, DIMM_REG_COLOR_BLOCK, &pkt) {
                tracing::debug!("AMD PIIX4 block write 0x{:02X} fallback to word-write ({})", addr, e);
                for (reg, word) in encode_word_write_chunks(&pkt) {
                    if let Err(ew) = self.smbus.write_word_data(addr, reg, word) {
                        tracing::warn!("AMD PIIX4 word write 0x{:02X}:0x{:02X} failed: {}", addr, reg, ew);
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn discover(cfg: &AmdDriverConfig) -> Vec<rgb_core::BoxedDevice> {
    if !cfg.enabled {
        return Vec::new();
    }

    // Check module availability before opening PawnIO so non-AMD systems avoid opening an extra handle.
    let Some(bin_path) = find_piix4_module() else {
        tracing::debug!("AMD PIIX4: {} not found, skipping AM4/AM5 SMBus scan", PIIX4_MODULE_NAME);
        return Vec::new();
    };

    let ctx = match PawnIoPiix4Smbus::open(&bin_path) {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("AMD PIIX4 init note: {}", e);
            return Vec::new();
        }
    };

    let mut dimm_addrs = Vec::new();
    for addr in all_dimm_scan_addrs() {
        if let (Ok(r43), Ok(r44)) = (ctx.read_byte_data(addr, 0x43), ctx.read_byte_data(addr, 0x44)) {
            if is_supported_dimm_signature(r43, r44) {
                dimm_addrs.push(addr);
            }
        }
    }

    if dimm_addrs.is_empty() {
        tracing::info!(
            "AMD PIIX4 v0x{:X} ({}) loaded, no DIMM responded on 0x58..0x5F/0x18..0x1F",
            ctx.version,
            ctx.module_path.display()
        );
        return Vec::new();
    }

    let addrs_str: Vec<String> = dimm_addrs
        .iter()
        .map(|a| {
            let gen = classify_dimm_addr(*a).map(|g| g.label()).unwrap_or("DIMM");
            format!("{}:0x{:02X}", gen, a)
        })
        .collect();
    let note = format!(
        "PawnIO v0x{:X} PIIX4 (AM4/AM5) active, {} DIMM(s) at [{}]{}",
        ctx.version,
        dimm_addrs.len(),
        addrs_str.join(", "),
        if cfg.safe_mode { " (safe_mode=true)" } else { "" }
    );
    tracing::info!("AMD PIIX4: {}", note);

    let zones: Vec<ZoneInfo> = dimm_addrs
        .iter()
        .enumerate()
        .map(|(i, addr)| {
            let gen = classify_dimm_addr(*addr).map(|g| g.label()).unwrap_or("DIMM");
            ZoneInfo {
                id: format!("amd-dimm-{}", i + 1),
                name: format!("{} DIMM {} (0x{:02X})", gen, i + 1, addr),
                led_count: DIMM_LED_COUNT,
            }
        })
        .collect();

    vec![Box::new(AmdSmbusDimmDevice {
        id: "amd-piix4-dimm".to_string(),
        info: DeviceInfo {
            id: "amd-piix4-dimm".to_string(),
            name: format!("AMD AM4/AM5 SMBus DRAM ({} DIMM)", dimm_addrs.len()),
            brand: DeviceBrand::Amd,
            kind: DeviceKind::Memory,
            zones,
            connected: true,
            note: Some(note),
        },
        smbus: ctx,
        dimm_addrs,
        safe_mode: cfg.safe_mode,
    })]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc8_standard_smbus_vectors() {
        assert_eq!(crc8(&[]), 0x00);
        assert_eq!(crc8(&[0x00]), 0x00);
        assert_eq!(crc8(b"123456789"), 0xF4);
    }

    #[test]
    fn build_color_packet_is_32_bytes_with_valid_crc() {
        let color = RgbColor::new(0x12, 0xAB, 0xEF);
        let pkt = build_color_packet(color);
        assert_eq!(pkt.len(), 32);
        assert_eq!(pkt[0], DIMM_LED_COUNT as u8);
        for i in 0..DIMM_LED_COUNT {
            let off = 1 + i * 3;
            assert_eq!(&pkt[off..off + 3], &[0x12, 0xAB, 0xEF]);
        }
        assert_eq!(pkt[31], crc8(&pkt[..31]));
    }

    #[test]
    fn scan_ranges_cover_ddr4_and_ddr5_only() {
        let addrs = all_dimm_scan_addrs();
        assert_eq!(addrs.len(), 16);
        assert_eq!(&addrs[..8], &[0x58, 0x59, 0x5A, 0x5B, 0x5C, 0x5D, 0x5E, 0x5F]);
        assert_eq!(&addrs[8..], &[0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F]);
        assert_eq!(classify_dimm_addr(0x58), Some(AmdDimmGeneration::Ddr4));
        assert_eq!(classify_dimm_addr(0x1B), Some(AmdDimmGeneration::Ddr5));
        assert_eq!(classify_dimm_addr(0x50), None);
    }

    #[test]
    fn dimm_signature_validation() {
        assert!(is_supported_dimm_signature(0x1A, 0x01));
        assert!(is_supported_dimm_signature(0x1B, 0x03));
        assert!(is_supported_dimm_signature(0x1C, 0x04));
        assert!(!is_supported_dimm_signature(0x1A, 0x02));
        assert!(!is_supported_dimm_signature(0xFF, 0x01));
    }

    #[test]
    fn block_write_inbuf_packs_payload_and_checks_bounds() {
        assert!(build_block_write_inbuf(0x19, DIMM_REG_COLOR_BLOCK, &[]).is_err());
        assert!(build_block_write_inbuf(0x19, DIMM_REG_COLOR_BLOCK, &[0u8; 33]).is_err());

        let pkt = build_color_packet(RgbColor::new(255, 0, 128));
        let in_buf = build_block_write_inbuf(0x19, DIMM_REG_COLOR_BLOCK, &pkt).unwrap();
        assert_eq!(in_buf[0], 0x19);
        assert_eq!(in_buf[1], I2C_SMBUS_WRITE);
        assert_eq!(in_buf[2], DIMM_REG_COLOR_BLOCK as u64);
        assert_eq!(in_buf[3], I2C_SMBUS_BLOCK_DATA);
        let mut unpacked = [0u8; 40];
        for i in 0..5 {
            unpacked[i * 8..(i + 1) * 8].copy_from_slice(&in_buf[4 + i].to_le_bytes());
        }
        assert_eq!(unpacked[0], 32);
        assert_eq!(&unpacked[1..33], &pkt);
    }

    #[test]
    fn word_write_chunks_encode_all_bytes() {
        let pkt = build_color_packet(RgbColor::new(10, 20, 30));
        let ops = encode_word_write_chunks(&pkt);
        assert!(!ops.is_empty());
        assert_eq!(ops[0].0 & 0xF0, 0x90);
        assert_eq!(ops[0].1 & 0xFF, DIMM_LED_COUNT as u16);
        assert!(ops.iter().skip(1).all(|(reg, _)| reg & 0xF0 == 0xA0));
    }

    #[test]
    fn dynamic_module_search_respects_priority() {
        let base = std::env::temp_dir().join(format!("rgb4all-amd-test-{}", std::process::id()));
        let dir1 = base.join("first");
        let dir2 = base.join("second");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&dir1).unwrap();
        std::fs::create_dir_all(&dir2).unwrap();

        assert_eq!(find_module_in(&[dir1.clone(), dir2.clone()], PIIX4_MODULE_NAME), None);
        let p2 = dir2.join(PIIX4_MODULE_NAME);
        std::fs::write(&p2, b"bin2").unwrap();
        assert_eq!(find_module_in(&[dir1.clone(), dir2.clone()], PIIX4_MODULE_NAME), Some(p2));

        let p1 = dir1.join(PIIX4_MODULE_NAME);
        std::fs::write(&p1, b"bin1").unwrap();
        assert_eq!(find_module_in(&[dir1, dir2], PIIX4_MODULE_NAME), Some(p1));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn discover_returns_empty_when_disabled() {
        let cfg = AmdDriverConfig {
            enabled: false,
            safe_mode: true,
        };
        assert!(discover(&cfg).is_empty());
    }
}
