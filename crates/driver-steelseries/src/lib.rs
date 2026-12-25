use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};
use std::collections::HashSet;

pub const STEELSERIES_VID: u16 = 0x1038;
pub const STEELSERIES_PACKET_LEN: usize = 64;

const CMD_APEX_STATIC: u8 = 0x21;
const CMD_RIVAL_STATIC: u8 = 0x05;
const CMD_ARCTIS_STATIC: u8 = 0x06;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteelSeriesFamily {
    Apex,
    Rival,
    Arctis,
}

pub fn classify_device(pid: u16, product: Option<&str>) -> Option<(SteelSeriesFamily, &'static str, DeviceKind)> {
    match pid {
        // Apex keyboards
        0x1610 | 0x1612 | 0x1614 | 0x1618 | 0x161A | 0x161C | 0x161E | 0x1622 | 0x1624 | 0x1628
        | 0x162A | 0x162C | 0x1630 | 0x1632 => {
            Some((SteelSeriesFamily::Apex, "SteelSeries Apex Keyboard", DeviceKind::Keyboard))
        }
        // Rival / Aerox mice
        0x1702 | 0x1710 | 0x1720 | 0x1724 | 0x1726 | 0x1729 | 0x172B | 0x172E | 0x1824 | 0x1826
        | 0x1830 | 0x1836 | 0x1838 | 0x183A | 0x183C | 0x184C | 0x184E | 0x1850 | 0x1852 | 0x1854 => {
            Some((SteelSeriesFamily::Rival, "SteelSeries Rival/Aerox Mouse", DeviceKind::Mouse))
        }
        // Arctis headsets
        0x1250 | 0x1252 | 0x12AA | 0x12AD | 0x12B3 | 0x12E0 | 0x12E5 | 0x2202 | 0x2204 | 0x2206 => {
            Some((SteelSeriesFamily::Arctis, "SteelSeries Arctis Headset", DeviceKind::Headset))
        }
        _ => {
            let p = product.unwrap_or("").to_ascii_lowercase();
            if p.contains("apex") {
                Some((SteelSeriesFamily::Apex, "SteelSeries Apex Keyboard", DeviceKind::Keyboard))
            } else if p.contains("rival") || p.contains("aerox") || p.contains("sensei") || p.contains("prime") {
                Some((SteelSeriesFamily::Rival, "SteelSeries Rival/Aerox Mouse", DeviceKind::Mouse))
            } else if p.contains("arctis") {
                Some((SteelSeriesFamily::Arctis, "SteelSeries Arctis Headset", DeviceKind::Headset))
            } else {
                None
            }
        }
    }
}

/// Builds a 64-byte SteelSeries basic color packet for Apex, Rival/Aerox, or Arctis devices.
pub fn build_color_packet(family: SteelSeriesFamily, color: RgbColor) -> [u8; STEELSERIES_PACKET_LEN] {
    let mut pkt = [0u8; STEELSERIES_PACKET_LEN];
    match family {
        SteelSeriesFamily::Apex => {
            // [0x00 ReportId, 0x21 StaticCmd, 0xFF AllZones, 0x00, R, G, B, ...]
            pkt[0] = 0x00;
            pkt[1] = CMD_APEX_STATIC;
            pkt[2] = 0xFF;
            pkt[3] = 0x00;
            pkt[4] = color.r;
            pkt[5] = color.g;
            pkt[6] = color.b;
        }
        SteelSeriesFamily::Rival => {
            // [0x00 ReportId, 0x05 SetColor, 0x00 Zone0, R, G, B, ...]
            pkt[0] = 0x00;
            pkt[1] = CMD_RIVAL_STATIC;
            pkt[2] = 0x00;
            pkt[3] = color.r;
            pkt[4] = color.g;
            pkt[5] = color.b;
        }
        SteelSeriesFamily::Arctis => {
            // [0x06 ArctisRgbCmd, 0x01 Enable, 0x00, 0x00, R, G, B, ...]
            pkt[0] = CMD_ARCTIS_STATIC;
            pkt[1] = 0x01;
            pkt[2] = 0x00;
            pkt[3] = 0x00;
            pkt[4] = color.r;
            pkt[5] = color.g;
            pkt[6] = color.b;
        }
    }
    pkt
}

pub fn build_off_packet(family: SteelSeriesFamily) -> [u8; STEELSERIES_PACKET_LEN] {
    build_color_packet(family, RgbColor::BLACK)
}

pub struct SteelSeriesDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
    family: SteelSeriesFamily,
}

impl SteelSeriesDevice {
    fn send_packet(&self, pkt: &[u8; STEELSERIES_PACKET_LEN]) -> Result<()> {
        if self.hid.write_padded(pkt).is_ok() {
            return Ok(());
        }
        self.hid.send_feature_report(pkt)
    }
}

impl RgbDevice for SteelSeriesDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        let pkt = build_color_packet(self.family, color);
        self.send_packet(&pkt)
    }

    fn set_off(&mut self) -> Result<()> {
        let pkt = build_off_packet(self.family);
        self.send_packet(&pkt)
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    let mut seen_pids = HashSet::new();

    for info in hid_devices {
        if info.vid != STEELSERIES_VID {
            continue;
        }
        if info.output_report_len < 32 && info.feature_report_len < 32 {
            continue;
        }
        let Some((family, default_name, kind)) = classify_device(info.pid, info.product_string.as_deref()) else {
            continue;
        };
        if !seen_pids.insert(info.pid) {
            continue;
        }

        let id = format!("steelseries-{:04x}", info.pid);
        let name = info
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_name.to_string());

        match HidDevice::open(info.clone()) {
            Ok(hid) => {
                out.push(Box::new(SteelSeriesDevice {
                    id: id.clone(),
                    info: DeviceInfo {
                        id,
                        name,
                        brand: DeviceBrand::SteelSeries,
                        kind,
                        zones: vec![ZoneInfo {
                            id: "all".into(),
                            name: format!("{:?} Zones", family),
                            led_count: 1,
                        }],
                        connected: true,
                        note: Some(format!(
                            "USB HID {:04X}:{:04X} {:?} (out={}B feat={}B)",
                            info.vid, info.pid, family, info.output_report_len, info.feature_report_len
                        )),
                    },
                    hid,
                    family,
                }));
            }
            Err(e) => {
                tracing::warn!("Could not open SteelSeries {:04X}:{:04X}: {}", info.vid, info.pid, e);
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_device_matches_pids_and_names() {
        assert_eq!(classify_device(0x1618, None).map(|x| (x.0, x.2)), Some((SteelSeriesFamily::Apex, DeviceKind::Keyboard)));
        assert_eq!(classify_device(0x1830, None).map(|x| (x.0, x.2)), Some((SteelSeriesFamily::Rival, DeviceKind::Mouse)));
        assert_eq!(classify_device(0x12AA, None).map(|x| (x.0, x.2)), Some((SteelSeriesFamily::Arctis, DeviceKind::Headset)));
        assert_eq!(classify_device(0x9999, Some("SteelSeries Aerox 5 Wireless")).map(|x| x.0), Some(SteelSeriesFamily::Rival));
        assert_eq!(classify_device(0x9999, Some("Unknown")), None);
    }

    #[test]
    fn build_color_packets_match_family_layouts() {
        let c = RgbColor::new(0x12, 0x34, 0x56);

        let apex = build_color_packet(SteelSeriesFamily::Apex, c);
        assert_eq!(apex.len(), 64);
        assert_eq!(&apex[0..7], &[0x00, CMD_APEX_STATIC, 0xFF, 0x00, 0x12, 0x34, 0x56]);

        let rival = build_color_packet(SteelSeriesFamily::Rival, c);
        assert_eq!(rival.len(), 64);
        assert_eq!(&rival[0..6], &[0x00, CMD_RIVAL_STATIC, 0x00, 0x12, 0x34, 0x56]);

        let arctis = build_color_packet(SteelSeriesFamily::Arctis, c);
        assert_eq!(arctis.len(), 64);
        assert_eq!(&arctis[0..7], &[CMD_ARCTIS_STATIC, 0x01, 0x00, 0x00, 0x12, 0x34, 0x56]);
    }

    #[test]
    fn build_off_packets_zero_rgb_channels() {
        let apex_off = build_off_packet(SteelSeriesFamily::Apex);
        assert_eq!(&apex_off[4..7], &[0, 0, 0]);
        let rival_off = build_off_packet(SteelSeriesFamily::Rival);
        assert_eq!(&rival_off[3..6], &[0, 0, 0]);
        let arctis_off = build_off_packet(SteelSeriesFamily::Arctis);
        assert_eq!(&arctis_off[4..7], &[0, 0, 0]);
    }

    #[test]
    fn discover_ignores_non_steelseries_devices() {
        let other = HidDeviceInfo {
            path: "mock".into(),
            vid: 0x046D,
            pid: 0xC545,
            usage_page: 0xFF00,
            usage: 0x0002,
            input_report_len: 20,
            output_report_len: 64,
            feature_report_len: 64,
            product_string: Some("Apex Fake".into()),
            manufacturer_string: Some("Logitech".into()),
        };
        assert!(discover(&[other]).is_empty());
    }
}
