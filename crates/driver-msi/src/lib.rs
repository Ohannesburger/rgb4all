use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};
use std::collections::HashSet;

pub const MSI_VID: u16 = 0x1462;
pub const MSI_REPORT_ID: u8 = 0x52;
pub const MSI_PACKET_LEN_64: usize = 64;
pub const MSI_PACKET_LEN_185: usize = 185;
pub const MSI_ZONE_STRIDE: usize = 10;
pub const MSI_ZONES_64: usize = 6;
pub const MSI_ZONES_185: usize = 18;

const MSI_EFFECT_DISABLE: u8 = 0x00;
const MSI_EFFECT_STEADY: u8 = 0x01;
const MSI_SPEED_BRIGHTNESS_DEFAULT: u8 = 0x28; // speed=0, brightness=10 (max)
const MSI_COLOR_FLAGS_STATIC: u8 = 0x80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsiProtocol {
    Packet64,
    Packet185,
}

impl MsiProtocol {
    pub fn packet_len(self) -> usize {
        match self {
            Self::Packet64 => MSI_PACKET_LEN_64,
            Self::Packet185 => MSI_PACKET_LEN_185,
        }
    }

    pub fn zone_count(self) -> usize {
        match self {
            Self::Packet64 => MSI_ZONES_64,
            Self::Packet185 => MSI_ZONES_185,
        }
    }
}

pub fn detect_protocol(info: &HidDeviceInfo) -> Option<MsiProtocol> {
    if info.vid != MSI_VID {
        return None;
    }
    let feat = info.feature_report_len as usize;
    let out = info.output_report_len as usize;
    if feat == MSI_PACKET_LEN_185 || feat == MSI_PACKET_LEN_185 + 1 || out == MSI_PACKET_LEN_185 {
        return Some(MsiProtocol::Packet185);
    }
    if feat == MSI_PACKET_LEN_64
        || feat == MSI_PACKET_LEN_64 + 1
        || out == MSI_PACKET_LEN_64
        || out == MSI_PACKET_LEN_64 + 1
    {
        return Some(MsiProtocol::Packet64);
    }
    if info.usage_page >= 0xFF00 && (feat > 0 || out >= 64) {
        return Some(MsiProtocol::Packet64);
    }
    None
}

fn fill_zone_slots(pkt: &mut [u8], zones: usize, color: RgbColor, enabled: bool) {
    let effect = if enabled { MSI_EFFECT_STEADY } else { MSI_EFFECT_DISABLE };
    let (r, g, b) = if enabled { (color.r, color.g, color.b) } else { (0, 0, 0) };
    pkt[0] = MSI_REPORT_ID;
    for z in 0..zones {
        let off = 1 + z * MSI_ZONE_STRIDE;
        if off + MSI_ZONE_STRIDE > pkt.len() - 1 {
            break;
        }
        pkt[off] = effect;
        pkt[off + 1] = r;
        pkt[off + 2] = g;
        pkt[off + 3] = b;
        pkt[off + 4] = MSI_SPEED_BRIGHTNESS_DEFAULT;
        pkt[off + 5] = r;
        pkt[off + 6] = g;
        pkt[off + 7] = b;
        pkt[off + 8] = MSI_COLOR_FLAGS_STATIC;
        pkt[off + 9] = 0x00;
    }
    // Keep last byte (save_data) at 0x00 to avoid wearing onboard flash.
    if let Some(last) = pkt.last_mut() {
        *last = 0x00;
    }
}

pub fn build_packet_64(color: RgbColor, enabled: bool) -> [u8; MSI_PACKET_LEN_64] {
    let mut pkt = [0u8; MSI_PACKET_LEN_64];
    fill_zone_slots(&mut pkt, MSI_ZONES_64, color, enabled);
    pkt
}

pub fn build_packet_185(color: RgbColor, enabled: bool) -> [u8; MSI_PACKET_LEN_185] {
    let mut pkt = [0u8; MSI_PACKET_LEN_185];
    fill_zone_slots(&mut pkt, MSI_ZONES_185, color, enabled);
    pkt
}

pub fn build_packet(protocol: MsiProtocol, color: RgbColor, enabled: bool) -> Vec<u8> {
    match protocol {
        MsiProtocol::Packet64 => build_packet_64(color, enabled).to_vec(),
        MsiProtocol::Packet185 => build_packet_185(color, enabled).to_vec(),
    }
}

pub struct MsiMysticLightDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
    protocol: MsiProtocol,
}

impl MsiMysticLightDevice {
    fn send_color(&self, color: RgbColor, enabled: bool) -> Result<()> {
        let pkt = build_packet(self.protocol, color, enabled);
        if self.hid.send_feature_report(&pkt).is_ok() {
            return Ok(());
        }
        let _ = self.hid.write_padded(&pkt)?;
        Ok(())
    }
}

impl RgbDevice for MsiMysticLightDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        let enabled = color != RgbColor::BLACK;
        self.send_color(color, enabled)
    }

    fn set_off(&mut self) -> Result<()> {
        self.send_color(RgbColor::BLACK, false)
    }
}

pub fn guess_msi_kind(name: &str) -> DeviceKind {
    let low = name.to_ascii_lowercase();
    if low.contains("vigor") || low.contains("keyboard") {
        DeviceKind::Keyboard
    } else if low.contains("clutch") || low.contains("mouse") {
        DeviceKind::Mouse
    } else if low.contains("immerse") || low.contains("headset") {
        DeviceKind::Headset
    } else {
        DeviceKind::Motherboard
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    let mut seen_pids = HashSet::new();

    for info in hid_devices {
        let Some(protocol) = detect_protocol(info) else {
            continue;
        };
        if !seen_pids.insert(info.pid) {
            continue;
        }
        let id = format!("msi-mystic-{:04x}", info.pid);
        let name = info
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("MSI Mystic Light ({:04X})", info.pid));
        let kind = guess_msi_kind(&name);

        match HidDevice::open(info.clone()) {
            Ok(hid) => {
                out.push(Box::new(MsiMysticLightDevice {
                    id: id.clone(),
                    info: DeviceInfo {
                        id,
                        name,
                        brand: DeviceBrand::Msi,
                        kind,
                        zones: vec![ZoneInfo {
                            id: "all".into(),
                            name: "Mystic Light Zones".into(),
                            led_count: protocol.zone_count(),
                        }],
                        connected: true,
                        note: Some(format!(
                            "USB HID {:04X}:{:04X} {:?} ({}B, feat={}B out={}B)",
                            info.vid,
                            info.pid,
                            protocol,
                            protocol.packet_len(),
                            info.feature_report_len,
                            info.output_report_len
                        )),
                    },
                    hid,
                    protocol,
                }));
            }
            Err(e) => {
                tracing::warn!("Could not open MSI Mystic Light {:04X}:{:04X}: {}", info.vid, info.pid, e);
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_hid(vid: u16, pid: u16, usage_page: u16, feat: u16, out: u16) -> HidDeviceInfo {
        HidDeviceInfo {
            path: "mock".into(),
            vid,
            pid,
            usage_page,
            usage: 0x0001,
            input_report_len: 0,
            output_report_len: out,
            feature_report_len: feat,
            product_string: Some("Mystic Light".into()),
            manufacturer_string: Some("MSI".into()),
        }
    }

    #[test]
    fn detect_protocol_matches_64_and_185_byte_reports() {
        assert_eq!(detect_protocol(&mock_hid(MSI_VID, 0x7C91, 0xFF00, 185, 0)), Some(MsiProtocol::Packet185));
        assert_eq!(detect_protocol(&mock_hid(MSI_VID, 0x7D25, 0xFF00, 186, 0)), Some(MsiProtocol::Packet185));
        assert_eq!(detect_protocol(&mock_hid(MSI_VID, 0x7B22, 0xFF00, 64, 64)), Some(MsiProtocol::Packet64));
        assert_eq!(detect_protocol(&mock_hid(MSI_VID, 0x7B89, 0x0001, 0, 64)), Some(MsiProtocol::Packet64));
        assert_eq!(detect_protocol(&mock_hid(0x046D, 0xC545, 0xFF00, 185, 64)), None);
        assert_eq!(detect_protocol(&mock_hid(MSI_VID, 0x7B00, 0x0001, 8, 8)), None);
    }

    #[test]
    fn build_packet_64_encodes_steady_and_off() {
        let pkt = build_packet_64(RgbColor::new(0x11, 0x22, 0x33), true);
        assert_eq!(pkt.len(), 64);
        assert_eq!(pkt[0], MSI_REPORT_ID);
        assert_eq!(pkt[1], MSI_EFFECT_STEADY);
        assert_eq!(&pkt[2..5], &[0x11, 0x22, 0x33]);
        assert_eq!(pkt[5], MSI_SPEED_BRIGHTNESS_DEFAULT);
        assert_eq!(&pkt[6..9], &[0x11, 0x22, 0x33]);
        assert_eq!(pkt[9], MSI_COLOR_FLAGS_STATIC);
        assert_eq!(pkt[51], MSI_EFFECT_STEADY);
        assert_eq!(pkt[63], 0x00);

        let off = build_packet_64(RgbColor::new(255, 0, 0), false);
        assert_eq!(off[1], MSI_EFFECT_DISABLE);
        assert_eq!(&off[2..5], &[0, 0, 0]);
        assert_eq!(off[63], 0x00);
    }

    #[test]
    fn build_packet_185_encodes_all_18_zones_without_flash_save() {
        let pkt = build_packet_185(RgbColor::new(200, 100, 50), true);
        assert_eq!(pkt.len(), 185);
        assert_eq!(pkt[0], MSI_REPORT_ID);
        for z in 0..MSI_ZONES_185 {
            let off = 1 + z * MSI_ZONE_STRIDE;
            assert_eq!(pkt[off], MSI_EFFECT_STEADY);
            assert_eq!(&pkt[off + 1..off + 4], &[200, 100, 50]);
        }
        assert_eq!(pkt[184], 0x00);
    }

    #[test]
    fn discover_ignores_non_msi_devices() {
        let devs = vec![mock_hid(0x046D, 0xC545, 0xFF00, 185, 64)];
        assert!(discover(&devs).is_empty());
    }

    #[test]
    fn guess_msi_kind_classifies_peripherals_and_boards() {
        assert_eq!(guess_msi_kind("MSI Vigor GK50 Elite"), DeviceKind::Keyboard);
        assert_eq!(guess_msi_kind("MSI Clutch GM41 Lightweight"), DeviceKind::Mouse);
        assert_eq!(guess_msi_kind("MSI Immerse GH50"), DeviceKind::Headset);
        assert_eq!(guess_msi_kind("MSI Mystic Light (7C91)"), DeviceKind::Motherboard);
        assert_eq!(guess_msi_kind("MAG B650 TOMAHAWK WIFI"), DeviceKind::Motherboard);
    }
}
