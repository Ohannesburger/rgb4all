use anyhow::Result;
use rgb_core::{BoxedDevice, DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};

const VIA_USAGE_PAGE: u16 = 0xFF60;
const VIA_USAGE: u16 = 0x0061;
const VIA_SET_LIGHTING_VALUE: u8 = 0x07;
const VIA_LIGHTING_BRIGHTNESS: u8 = 0x09;
const VIA_LIGHTING_EFFECT: u8 = 0x0A;
const VIA_LIGHTING_COLOR: u8 = 0x0C;

const KNOWN_VENDOR_VIDS: &[u16] = &[0x046D, 0x1E71, 0x2F4C, 0x1B1C, 0x1462, 0x1532, 0x1038];

pub struct QmkViaDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
}

impl QmkViaDevice {
    fn send_via(&self, cmd: &[u8]) -> Result<()> {
        let mut pkt = [0u8; 33];
        // pkt[0] = 0x00 report ID
        let n = cmd.len().min(32);
        pkt[1..1 + n].copy_from_slice(&cmd[..n]);
        let _ = self.hid.write_report(&pkt)?;
        Ok(())
    }
}

impl RgbDevice for QmkViaDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        let (h, s, v) = rgb_to_hsv_u8(color);
        let _ = self.send_via(&[VIA_SET_LIGHTING_VALUE, VIA_LIGHTING_EFFECT, 1]); // solid
        let _ = self.send_via(&[VIA_SET_LIGHTING_VALUE, VIA_LIGHTING_BRIGHTNESS, v]);
        self.send_via(&[VIA_SET_LIGHTING_VALUE, VIA_LIGHTING_COLOR, h, s])
    }

    fn set_off(&mut self) -> Result<()> {
        self.send_via(&[VIA_SET_LIGHTING_VALUE, VIA_LIGHTING_BRIGHTNESS, 0])
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<BoxedDevice> {
    let mut out: Vec<BoxedDevice> = Vec::new();
    let mut seen = Vec::new();

    for d in hid_devices {
        if d.usage_page != VIA_USAGE_PAGE || d.usage != VIA_USAGE {
            continue;
        }
        if KNOWN_VENDOR_VIDS.contains(&d.vid) {
            continue;
        }
        if seen.contains(&(d.vid, d.pid)) {
            continue;
        }
        let Ok(hid) = HidDevice::open(d.clone()) else {
            continue;
        };
        seen.push((d.vid, d.pid));
        let id = format!("qmk-via-{:04x}-{:04x}", d.vid, d.pid);
        let name = d
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("QMK/VIA Keyboard ({:04X}:{:04X})", d.vid, d.pid));
        out.push(Box::new(QmkViaDevice {
            id: id.clone(),
            info: DeviceInfo {
                id,
                name,
                brand: DeviceBrand::QmkVia,
                kind: DeviceKind::Keyboard,
                zones: vec![ZoneInfo {
                    id: "all".into(),
                    name: "Backlight".into(),
                    led_count: 1,
                }],
                connected: true,
                note: Some("QMK/VIA Raw HID (0xFF60/0x0061) RGB Bridge".into()),
            },
            hid,
        }));
    }
    out
}

pub fn rgb_to_hsv_u8(c: RgbColor) -> (u8, u8, u8) {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    (
        ((h / 360.0) * 255.0).round().clamp(0.0, 255.0) as u8,
        (s * 255.0).round().clamp(0.0, 255.0) as u8,
        (max * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_primary_rgb_to_via_hsv() {
        assert_eq!(rgb_to_hsv_u8(RgbColor::new(255, 0, 0)), (0, 255, 255));
        assert_eq!(rgb_to_hsv_u8(RgbColor::new(0, 255, 0)), (85, 255, 255));
        assert_eq!(rgb_to_hsv_u8(RgbColor::new(0, 0, 0)), (0, 0, 0));
    }
}
