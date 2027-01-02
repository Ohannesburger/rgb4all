mod nvapi;

use anyhow::Result;
use nvapi::NvApiContext;
use rgb_core::{ColorfulDriverConfig, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};
use std::time::{Duration, Instant};

const ANIMATED_NVAPI_MIN_INTERVAL: Duration = Duration::from_millis(80);

const COLORFUL_VID: u16 = 0x2F4C;
const COLORFUL_MB_PID: u16 = 0x1000;
const COLORFUL_GPU_I2C_ADDR: u8 = 0x61;

pub struct ColorfulMotherboardDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
}

impl RgbDevice for ColorfulMotherboardDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn needs_keepalive(&self) -> bool {
        // JW_X570 (2F4C:1000) 0x88 direct streaming mode requires periodic refresh
        // so the MCU direct-mode watchdog does not revert to onboard EEPROM color.
        true
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        // Colorful 2F4C:1000 (JW_X570, MI_02 / UsagePage 0xFF01):
        // 7 windows (0..7 = 140 LEDs) of 65-byte report: [0x00, 0x01, 0x00, 0x88, window_idx, <20 x (R, G, B)>]
        // followed by commit: [0x00, 0x01, 0x00, 0x88, 0xFF, 0x00, ...]
        for window in 0u8..7u8 {
            let mut pkt = [0u8; 65];
            pkt[0] = 0x00;
            pkt[1] = 0x01;
            pkt[2] = 0x00;
            pkt[3] = 0x88;
            pkt[4] = window;
            for i in 0..20 {
                let p = 5 + i * 3;
                pkt[p] = color.r;
                pkt[p + 1] = color.g;
                pkt[p + 2] = color.b;
            }
            self.hid.write_padded(&pkt)?;
        }

        let mut commit = [0u8; 65];
        commit[0] = 0x00;
        commit[1] = 0x01;
        commit[2] = 0x00;
        commit[3] = 0x88;
        commit[4] = 0xFF;
        self.hid.write_padded(&commit)?;
        Ok(())
    }
}

pub struct ColorfulGpuDevice {
    id: String,
    info: DeviceInfo,
    nvapi: NvApiContext,
    cached_port: Option<Option<u8>>,
    last_tx: Option<Instant>,
    last_color: Option<RgbColor>,
}

impl ColorfulGpuDevice {
    fn finalize_crc(pkt: &mut [u8]) {
        let len = pkt.len();
        if len >= 2 {
            let crc: u16 = pkt[..len - 2].iter().map(|&b| b as u16).sum();
            pkt[len - 2] = (crc & 0xFF) as u8;
            pkt[len - 1] = (crc >> 8) as u8;
        }
    }

    fn send_packet(&mut self, pkt: &mut [u8]) -> Result<()> {
        Self::finalize_crc(pkt);
        let addr = COLORFUL_GPU_I2C_ADDR << 1;
        if let Some(port) = self.cached_port {
            if self.nvapi.i2c_write_raw(addr, pkt, port).is_ok() {
                return Ok(());
            }
            self.cached_port = None;
        }
        for &port in &[None, Some(0u8), Some(1u8), Some(2u8)] {
            if self.nvapi.i2c_write_raw(addr, pkt, port).is_ok() {
                self.cached_port = Some(port);
                tracing::info!("Colorful RTX 4080 NVAPI I2C locked port={:?}", port);
                return Ok(());
            }
        }
        self.nvapi.i2c_write_raw(addr, pkt, None)
    }
}

impl ColorfulGpuDevice {
    fn write_color(&mut self, color: RgbColor, immediate: bool) -> Result<()> {
        if color == RgbColor::BLACK {
            self.last_tx = Some(Instant::now());
            self.last_color = Some(RgbColor::BLACK);
            return self.set_off();
        }
        if !immediate {
            if self.last_color == Some(color) {
                return Ok(());
            }
            if self
                .last_tx
                .is_some_and(|t| t.elapsed() < ANIMATED_NVAPI_MIN_INTERVAL)
            {
                return Ok(());
            }
        }
        // Colorful RTX 4080 (20007377 = GCard_2020_AD = V1 11-byte protocol)
        let mut pkt_v1 = [0xAA, 0xEF, 0x12, 0x03, 0x01, 0xFF, color.r, color.g, color.b, 0x00, 0x00];
        if let Err(e) = self.send_packet(&mut pkt_v1) {
            tracing::warn!("Colorful RTX 4080 NVAPI I2C V1 write failed: {}", e);
        }
        self.last_tx = Some(Instant::now());
        self.last_color = Some(color);
        Ok(())
    }
}

impl RgbDevice for ColorfulGpuDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        self.write_color(color, false)
    }

    fn set_color_immediate(&mut self, color: RgbColor) -> Result<()> {
        self.write_color(color, true)
    }

    fn set_off(&mut self) -> Result<()> {
        let mut pkt = [0xAA, 0xEF, 0x12, 0x03, 0x00, 0x00, 0x00];
        if let Err(e) = self.send_packet(&mut pkt) {
            tracing::warn!("Colorful RTX 4080 NVAPI I2C off failed: {}", e);
        }
        self.last_tx = Some(Instant::now());
        self.last_color = Some(RgbColor::BLACK);
        Ok(())
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo], cfg: &ColorfulDriverConfig) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    if !cfg.enabled {
        return out;
    }

    // 1. Motherboard USB HID controller (2F4C:1000, UsagePage 0xFF01 = real COLORFUL controller; 0xFF00 is decoy)
    let mut mb_candidates: Vec<&HidDeviceInfo> = hid_devices
        .iter()
        .filter(|d| {
            d.vid == COLORFUL_VID
                && matches!(d.pid, COLORFUL_MB_PID | 0x1001 | 0x1002 | 0x1003)
                && d.usage_page >= 0xFF00
        })
        .collect();
    mb_candidates.sort_by_key(|d| (d.usage_page != 0xFF01, std::cmp::Reverse(d.output_report_len)));

    if let Some(info) = mb_candidates.first() {
        let mb_name = info
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Colorful BATTLE-AX Z790M-PLUS D5 (ARGB)".to_string());
        match HidDevice::open((*info).clone()) {
            Ok(hid) => {
                out.push(Box::new(ColorfulMotherboardDevice {
                    id: "colorful-z790m-argb".to_string(),
                    info: DeviceInfo {
                        id: "colorful-z790m-argb".to_string(),
                        name: mb_name,
                        brand: DeviceBrand::Colorful,
                        kind: DeviceKind::Motherboard,
                        zones: vec![ZoneInfo {
                            id: "argb".into(),
                            name: "Motherboard & Case ARGB".into(),
                            led_count: cfg.mb_argb_leds,
                        }],
                        connected: true,
                        note: Some(format!(
                            "USB HID {:04X}:{:04X} UP=0x{:04X} (out={}B, keepalive)",
                            info.vid, info.pid, info.usage_page, info.output_report_len
                        )),
                    },
                    hid,
                }));
            }
            Err(e) => tracing::warn!("Could not open Colorful {:04X}:{:04X}: {}", info.vid, info.pid, e),
        }
    }

    // 2. Colorful iGame NVIDIA GPU via NVAPI I2C (0x61) — strictly verify Colorful PCI Subsys Vendor 0x7377
    if cfg.gpu_enabled {
        match NvApiContext::open_first_gpu() {
            Ok(nvapi) if (nvapi.gpu_info.subsys_id & 0xFFFF) == 0x7377 => {
                let name = format!("Colorful iGame {}", nvapi.gpu_info.name);
                let note = format!(
                    "NVAPI PCI {:08X} / Subsys {:08X} (I2C 0x{:02X})",
                    nvapi.gpu_info.device_id, nvapi.gpu_info.subsys_id, COLORFUL_GPU_I2C_ADDR
                );
                out.push(Box::new(ColorfulGpuDevice {
                    id: "colorful-rtx4080".to_string(),
                    info: DeviceInfo {
                        id: "colorful-rtx4080".to_string(),
                        name,
                        brand: DeviceBrand::Colorful,
                        kind: DeviceKind::Gpu,
                        zones: vec![ZoneInfo {
                            id: "gpu".into(),
                            name: "iGame Logo & Shroud".into(),
                            led_count: 8,
                        }],
                        connected: true,
                        note: Some(note),
                    },
                    nvapi,
                    cached_port: None,
                    last_tx: None,
                    last_color: None,
                }));
            }
            Ok(nvapi) => {
                tracing::info!(
                    "Skipping non-Colorful NVIDIA GPU '{}' (Subsys {:08X} != *7377)",
                    nvapi.gpu_info.name,
                    nvapi.gpu_info.subsys_id
                );
            }
            Err(e) => tracing::debug!("NVAPI GPU discovery skipped: {}", e),
        }
    }

    out
}
