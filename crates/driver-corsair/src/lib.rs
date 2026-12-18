#![allow(non_snake_case, dead_code)]

use anyhow::{bail, Result};
use libloading::Library;
use rgb_core::{CorsairDriverConfig, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use std::os::raw::{c_char, c_void};
use std::path::PathBuf;

const I2C_SMBUS_WRITE: u64 = 0;
const I2C_SMBUS_READ: u64 = 1;
const I2C_SMBUS_BYTE_DATA: u64 = 2;
const I2C_SMBUS_WORD_DATA: u64 = 3;
const I2C_SMBUS_BLOCK_DATA: u64 = 5;

const CORSAIR_REG_COLOR_BLOCK_1: u8 = 0x31;
const CORSAIR_LED_COUNT: usize = 10;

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

pub struct PawnIoSmbus {
    _lib: Library,
    handle: *mut c_void,
    execute_fn: PawnioExecuteFn,
    close_fn: PawnioCloseFn,
    pub version: u32,
    pub module_loaded: bool,
    pub module_path: Option<String>,
}

unsafe impl Send for PawnIoSmbus {}
unsafe impl Sync for PawnIoSmbus {}

impl Drop for PawnIoSmbus {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                let _ = (self.close_fn)(self.handle);
            }
        }
    }
}

fn find_smbus_module() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("SmbusI801.bin"));
        }
    }
    candidates.push(PathBuf::from("SmbusI801.bin"));
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(pf).join("PawnIO").join("SmbusI801.bin"));
    }
    candidates.push(PathBuf::from(r"C:\Program Files\PawnIO\SmbusI801.bin"));
    candidates.into_iter().find(|p| p.exists())
}

fn find_pawnio_dll() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join("PawnIOLib.dll");
            if local.exists() {
                return local;
            }
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        let pf_dll = PathBuf::from(pf).join("PawnIO").join("PawnIOLib.dll");
        if pf_dll.exists() {
            return pf_dll;
        }
    }
    PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll")
}

impl PawnIoSmbus {
    pub fn open() -> Result<Self> {
        #[cfg(not(windows))]
        bail!("PawnIO only supported on Windows");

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

            let mut module_loaded = false;
            let mut module_path = None;
            if let Some(bin_path) = find_smbus_module() {
                let blob = std::fs::read(&bin_path)?;
                let hr_load = load_fn(handle, blob.as_ptr(), blob.len());
                if hr_load >= 0 {
                    module_loaded = true;
                    module_path = Some(bin_path.display().to_string());
                } else {
                    bail!("pawnio_load({}) failed: 0x{:08X}", bin_path.display(), hr_load as u32);
                }
            }

            Ok(Self {
                _lib: lib,
                handle,
                execute_fn,
                close_fn,
                version,
                module_loaded,
                module_path,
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
            bail!("smbus read 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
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
            bail!("smbus word write 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
        }
        Ok(())
    }

    pub fn write_block_data(&self, addr: u8, reg: u8, data: &[u8]) -> Result<()> {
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
            bail!("smbus block write 0x{:02X}:0x{:02X} failed 0x{:08X}", addr, reg, hr as u32);
        }
        Ok(())
    }
}

fn crc8(data: &[u8]) -> u8 {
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

pub struct CorsairDdr5Device {
    id: String,
    info: DeviceInfo,
    smbus: Option<PawnIoSmbus>,
    dimm_addrs: Vec<u8>,
    safe_mode: bool,
}

impl RgbDevice for CorsairDdr5Device {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        if self.safe_mode {
            return Ok(());
        }
        let Some(ref smbus) = self.smbus else {
            return Ok(());
        };
        if self.dimm_addrs.is_empty() {
            return Ok(());
        }

        // Corsair Vengeance DDR5 direct packet: [LED_COUNT(10), R,G,B * 10, CRC8] = 32 bytes
        let mut pkt = [0u8; CORSAIR_LED_COUNT * 3 + 2];
        pkt[0] = CORSAIR_LED_COUNT as u8;
        for i in 0..CORSAIR_LED_COUNT {
            let off = 1 + i * 3;
            pkt[off] = color.r;
            pkt[off + 1] = color.g;
            pkt[off + 2] = color.b;
        }
        pkt[pkt.len() - 1] = crc8(&pkt[..pkt.len() - 1]);

        for &addr in &self.dimm_addrs {
            if let Err(e) = smbus.write_block_data(addr, CORSAIR_REG_COLOR_BLOCK_1, &pkt) {
                tracing::debug!("Corsair DDR5 block write 0x{:02X} fallback to word-write ({})", addr, e);
                // OpenRGB CorsairDRAMController word-write fallback (0x90/0xA0 nibble packing)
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
                    if let Err(ew) = smbus.write_word_data(addr, reg0, w0) {
                        tracing::warn!("Corsair DDR5 word write 0x{:02X}:0x{:02X} failed: {}", addr, reg0, ew);
                        break;
                    }
                    if reg1 > 0 {
                        if let Err(ew) = smbus.write_word_data(addr, reg1, w1) {
                            tracing::warn!("Corsair DDR5 word write 0x{:02X}:0x{:02X} failed: {}", addr, reg1, ew);
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn discover(cfg: &CorsairDriverConfig) -> Vec<rgb_core::BoxedDevice> {
    if !cfg.enabled {
        return Vec::new();
    }

    let mut dimm_addrs = Vec::new();
    let (smbus, note) = match PawnIoSmbus::open() {
        Ok(ctx) => {
            if ctx.module_loaded {
                // Probe standard Corsair DDR5 / DRAM SMBus addresses (0x58..=0x5F and 0x18..=0x1F)
                for addr in (0x58u8..=0x5Fu8).chain(0x18u8..=0x1Fu8) {
                    if let Ok(r43) = ctx.read_byte_data(addr, 0x43) {
                        if matches!(r43, 0x1A | 0x1B | 0x1C) {
                            if let Ok(r44) = ctx.read_byte_data(addr, 0x44) {
                                if matches!(r44, 0x01 | 0x03 | 0x04) {
                                    dimm_addrs.push(addr);
                                }
                            }
                        }
                    }
                }
                let msg = if dimm_addrs.is_empty() {
                    format!(
                        "PawnIO v0x{:X} + SmbusI801.bin loaded, no Corsair DIMM responded on 0x58..0x5F/0x18..0x1F",
                        ctx.version
                    )
                } else {
                    let addrs_str: Vec<String> = dimm_addrs.iter().map(|a| format!("0x{:02X}", a)).collect();
                    format!(
                        "PawnIO v0x{:X} active, {} DIMM(s) at [{}]{}",
                        ctx.version,
                        dimm_addrs.len(),
                        addrs_str.join(", "),
                        if cfg.safe_mode { " (safe_mode=true)" } else { "" }
                    )
                };
                tracing::info!("Corsair DDR5: {}", msg);
                (Some(ctx), msg)
            } else {
                let msg = format!(
                    "PawnIO v0x{:X} ready, SmbusI801.bin not found",
                    ctx.version
                );
                tracing::warn!("Corsair DDR5: {}", msg);
                (Some(ctx), msg)
            }
        }
        Err(e) => {
            let msg = format!("PawnIO init note: {}", e);
            tracing::warn!("Corsair DDR5: {}", msg);
            (None, msg)
        }
    };

    if smbus.is_none() || dimm_addrs.is_empty() {
        return Vec::new();
    }

    let zones: Vec<ZoneInfo> = dimm_addrs
        .iter()
        .enumerate()
        .map(|(i, addr)| ZoneInfo {
            id: format!("dimm-{}", i + 1),
            name: format!("DIMM {} (0x{:02X})", i + 1, addr),
            led_count: CORSAIR_LED_COUNT,
        })
        .collect();

    vec![Box::new(CorsairDdr5Device {
        id: "corsair-vengeance-ddr5".to_string(),
        info: DeviceInfo {
            id: "corsair-vengeance-ddr5".to_string(),
            name: format!("Corsair Vengeance RGB DDR5 ({} DIMM)", dimm_addrs.len()),
            brand: DeviceBrand::Corsair,
            kind: DeviceKind::Memory,
            zones,
            connected: true,
            note: Some(note),
        },
        smbus,
        dimm_addrs,
        safe_mode: cfg.safe_mode,
    })]
}
