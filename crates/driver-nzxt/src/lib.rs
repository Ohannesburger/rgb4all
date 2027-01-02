use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};

const NZXT_VID: u16 = 0x1E71;
const LED_COUNT_RING: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NzxtProtocol {
    /// 2024+ Kraken Elite / Plus (512B, 0x26 0x14 Direct GRB)
    Direct2024Plus,
    /// Hue2 / Kraken Z / X3 / Smart Device V2 / RGB & Fan Controller (64B, 0x2A 0x04 Direct GRB)
    Hue2Direct,
}

fn classify_nzxt_pid(pid: u16) -> Option<(&'static str, &'static str, DeviceKind, NzxtProtocol)> {
    match pid {
        0x3012 => Some(("nzxt-kraken-elite-v2", "NZXT Kraken Elite V2", DeviceKind::Cooler, NzxtProtocol::Direct2024Plus)),
        0x300E | 0x3010 | 0x3014 | 0x3016 => Some(("nzxt-kraken-2024", "NZXT Kraken (2024+ Series)", DeviceKind::Cooler, NzxtProtocol::Direct2024Plus)),
        0x3008 | 0x2007 | 0x2014 => Some(("nzxt-kraken-z-x3", "NZXT Kraken Z/X3 Series", DeviceKind::Cooler, NzxtProtocol::Hue2Direct)),
        0x2001 | 0x2002 | 0x2006 | 0x2009 | 0x200B | 0x200D | 0x200E | 0x2010 | 0x2011 | 0x2018
        | 0x2019 | 0x201F | 0x2020 => {
            Some(("nzxt-rgb-controller", "NZXT RGB / Smart Device Controller", DeviceKind::Other, NzxtProtocol::Hue2Direct))
        }
        _ => None,
    }
}

pub struct NzxtKrakenDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
    protocol: NzxtProtocol,
}

impl NzxtKrakenDevice {
    fn probe_firmware(&self) {
        let mut pkt = [0u8; 64];
        pkt[0] = 0x10;
        pkt[1] = 0x01;
        if let Err(e) = self.hid.write_padded(&pkt) {
            tracing::warn!("Kraken Elite V2 firmware probe write failed: {}", e);
            return;
        }
        let mut resp = [0u8; 64];
        if let Ok(n) = self.hid.read_report_timeout(&mut resp, 150) {
            if n >= 16 && resp[0] == 0x11 && resp[1] == 0x01 {
                tracing::info!(
                    "NZXT Kraken Elite V2 firmware: {}.{}.{}",
                    resp[0x11],
                    resp[0x12],
                    resp[0x13]
                );
            }
        }
    }

    fn send_static_ring(&self, color: RgbColor) -> Result<()> {
        match self.protocol {
            NzxtProtocol::Direct2024Plus => {
                // NZXT_HUE_2_PROTOCOL_2024_PLUS (SendDirect2024Plus):
                // [0x26, 0x14, 1 << channel, 1 << channel, G, R, B, ...] padded to output_report_len (512 bytes)
                for ch in 0u8..3u8 {
                    let mut pkt = [0u8; 512];
                    pkt[0] = 0x26;
                    pkt[1] = 0x14;
                    pkt[2] = 1 << ch;
                    pkt[3] = 1 << ch;
                    for i in 0..LED_COUNT_RING {
                        let off = 4 + i * 3;
                        pkt[off] = color.g;
                        pkt[off + 1] = color.r;
                        pkt[off + 2] = color.b;
                    }
                    self.hid.write_padded(&pkt)?;
                }
            }
            NzxtProtocol::Hue2Direct => {
                // NZXT Hue2 Direct protocol (64-byte report: [0x22, 0x10|ch, 0x01, ...])
                for ch in 0u8..4u8 {
                    let mut pkt = [0u8; 64];
                    pkt[0] = 0x22;
                    pkt[1] = 0x10 | (1 << ch);
                    pkt[2] = 0x01;
                    for i in 0..18 {
                        let off = 4 + i * 3;
                        if off + 2 < pkt.len() {
                            pkt[off] = color.g;
                            pkt[off + 1] = color.r;
                            pkt[off + 2] = color.b;
                        }
                    }
                    self.hid.write_padded(&pkt)?;
                }
            }
        }
        Ok(())
    }
}

impl RgbDevice for NzxtKrakenDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        self.send_static_ring(color)
    }

    fn set_off(&mut self) -> Result<()> {
        self.send_static_ring(RgbColor::BLACK)
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    let mut seen_pids = std::collections::HashSet::new();

    for info in hid_devices {
        if info.vid != NZXT_VID || info.output_report_len < 64 {
            continue;
        }
        let Some((base_id, default_name, kind, protocol)) = classify_nzxt_pid(info.pid) else {
            continue;
        };
        if !seen_pids.insert(info.pid) {
            continue;
        }
        let id = if info.pid == 0x3012 {
            base_id.to_string()
        } else {
            format!("{}-{:04x}", base_id, info.pid)
        };
        let name = info
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_name.to_string());

        match HidDevice::open(info.clone()) {
            Ok(hid) => {
                let dev = NzxtKrakenDevice {
                    id: id.clone(),
                    info: DeviceInfo {
                        id,
                        name: name.clone(),
                        brand: DeviceBrand::Nzxt,
                        kind,
                        zones: vec![ZoneInfo {
                            id: "ring".into(),
                            name: "LED Channels".into(),
                            led_count: LED_COUNT_RING,
                        }],
                        connected: true,
                        note: Some(format!(
                            "USB HID {:04X}:{:04X} {:?} (out={}B)",
                            info.vid, info.pid, protocol, info.output_report_len
                        )),
                    },
                    hid,
                    protocol,
                };
                if matches!(protocol, NzxtProtocol::Direct2024Plus) {
                    dev.probe_firmware();
                }
                out.push(Box::new(dev));
            }
            Err(e) => {
                tracing::warn!("Could not open {} ({:04X}): {}", name, info.pid, e);
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_nzxt_pid_supports_verified_hue2_only() {
        for pid in [0x2001u16, 0x2002, 0x200D, 0x2018] {
            let classified = classify_nzxt_pid(pid);
            assert_eq!(
                classified.map(|c| (c.2, c.3)),
                Some((DeviceKind::Other, NzxtProtocol::Hue2Direct)),
                "PID 0x{pid:04X} should map to Hue2Direct"
            );
        }
        // Smart Device V1 (0x1714 Hue+) and Function keyboards (0x2100/0x2101) must remain excluded
        assert!(classify_nzxt_pid(0x1714).is_none());
        assert!(classify_nzxt_pid(0x2100).is_none());
        assert!(classify_nzxt_pid(0x2101).is_none());
    }
}
