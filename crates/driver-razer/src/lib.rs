use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, RawBatteryInfo, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};
use std::collections::HashSet;

pub const RAZER_VID: u16 = 0x1532;
pub const RAZER_REPORT_LEN: usize = 90;
pub const RAZER_WIN_REPORT_LEN: usize = 91;

const RAZER_CMD_CLASS_STANDARD: u8 = 0x03;
const RAZER_CMD_ID_STANDARD_RGB: u8 = 0x03;
const RAZER_CMD_CLASS_EXTENDED_MATRIX: u8 = 0x0F;
const RAZER_CMD_ID_EXTENDED_EFFECT: u8 = 0x02;

const RAZER_VARSTORE_NONE: u8 = 0x00;
const RAZER_LED_ZERO: u8 = 0x00;
const RAZER_EFFECT_NONE: u8 = 0x00;
const RAZER_EFFECT_STATIC: u8 = 0x01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RazerProtocol {
    ExtendedMatrix,
    StandardLed,
}

/// Computes the Razer Chroma 90-byte report XOR checksum over bytes `2..88`.
pub fn compute_crc(report: &[u8; RAZER_REPORT_LEN]) -> u8 {
    let mut crc = 0u8;
    for &b in &report[2..88] {
        crc ^= b;
    }
    crc
}

pub fn finalize_report(report: &mut [u8; RAZER_REPORT_LEN]) {
    report[88] = compute_crc(report);
    report[89] = 0x00;
}

/// Builds a 90-byte Razer Chroma Extended Matrix effect report (class `0x0F`, id `0x02`).
/// Uses `NOSTORE` (`0x00`) to avoid wearing onboard flash.
pub fn build_extended_static_report(tx_id: u8, color: RgbColor, enabled: bool) -> [u8; RAZER_REPORT_LEN] {
    let mut buf = [0u8; RAZER_REPORT_LEN];
    buf[0] = 0x00; // status: new command
    buf[1] = tx_id;
    buf[2] = 0x00; // remaining packets high
    buf[3] = 0x00; // remaining packets low
    buf[4] = 0x00; // protocol type
    buf[5] = 0x09; // data_size
    buf[6] = RAZER_CMD_CLASS_EXTENDED_MATRIX;
    buf[7] = RAZER_CMD_ID_EXTENDED_EFFECT;

    buf[8] = RAZER_VARSTORE_NONE;
    buf[9] = RAZER_LED_ZERO;
    if enabled {
        buf[10] = RAZER_EFFECT_STATIC;
        buf[11] = 0x00;
        buf[12] = 0x00;
        buf[13] = 0x01; // 1 color triplet
        buf[14] = color.r;
        buf[15] = color.g;
        buf[16] = color.b;
    } else {
        buf[10] = RAZER_EFFECT_NONE;
    }

    finalize_report(&mut buf);
    buf
}

/// Builds a 90-byte Razer Standard LED RGB report (class `0x03`, id `0x03`) for legacy devices.
pub fn build_standard_static_report(tx_id: u8, led_id: u8, color: RgbColor, enabled: bool) -> [u8; RAZER_REPORT_LEN] {
    let mut buf = [0u8; RAZER_REPORT_LEN];
    buf[0] = 0x00;
    buf[1] = tx_id;
    buf[5] = 0x05; // data_size
    buf[6] = RAZER_CMD_CLASS_STANDARD;
    buf[7] = RAZER_CMD_ID_STANDARD_RGB;

    buf[8] = RAZER_VARSTORE_NONE;
    buf[9] = led_id;
    if enabled {
        buf[10] = color.r;
        buf[11] = color.g;
        buf[12] = color.b;
    }

    finalize_report(&mut buf);
    buf
}

/// Prepends Windows HID Report ID `0x00` for 91-byte `HidD_SetFeature` buffers.
pub fn to_windows_feature_report(report: &[u8; RAZER_REPORT_LEN]) -> [u8; RAZER_WIN_REPORT_LEN] {
    let mut win_buf = [0u8; RAZER_WIN_REPORT_LEN];
    win_buf[0] = 0x00;
    win_buf[1..].copy_from_slice(report);
    win_buf
}

pub fn is_razer_candidate(info: &HidDeviceInfo) -> bool {
    if info.vid != RAZER_VID {
        return false;
    }
    let feat = info.feature_report_len as usize;
    let out = info.output_report_len as usize;
    feat == RAZER_REPORT_LEN
        || feat == RAZER_WIN_REPORT_LEN
        || (RAZER_REPORT_LEN..=96).contains(&feat)
        || (out >= RAZER_REPORT_LEN && info.usage_page >= 0xFF00)
}

fn default_tx_id_for_pid(pid: u16) -> u8 {
    // OpenRazer: modern Razer mice (0x0078..=0x00FF, e.g. Cobra Pro 0x00AF/0x00B0,
    // Cobra 0x00A3, Viper, Basilisk V3, DeathAdder V3) and modern keyboards/gear
    // (>= 0x0240) require transaction ID 0x1F. Legacy Chroma devices use 0xFF.
    if pid >= 0x0240 || (0x0078..=0x00FF).contains(&pid) {
        0x1F
    } else {
        0xFF
    }
}

fn fallback_tx_id(tx_id: u8) -> u8 {
    if tx_id == 0x1F { 0xFF } else { 0x1F }
}

fn guess_kind(product: Option<&str>) -> DeviceKind {
    let p = product.unwrap_or("").to_ascii_lowercase();
    if p.contains("hanbo") || p.contains("cooler") {
        DeviceKind::Cooler
    } else if p.contains("chroma addressable")
        || p.contains("base station")
        || p.contains("firefly")
        || p.contains("goliathus")
        || p.contains("kunai")
        || p.contains("nommo")
        || p.contains("leviathan")
    {
        DeviceKind::Other
    } else if p.contains("mouse")
        || p.contains("deathadder")
        || p.contains("viper")
        || p.contains("basilisk")
        || p.contains("naga")
        || p.contains("orochi")
        || p.contains("cobra")
        || p.contains("mamba")
    {
        DeviceKind::Mouse
    } else if p.contains("keyboard")
        || p.contains("blackwidow")
        || p.contains("huntsman")
        || p.contains("ornata")
        || p.contains("cynosa")
        || p.contains("deathstalker")
        || p.contains("tartarus")
    {
        DeviceKind::Keyboard
    } else if p.contains("kraken")
        || p.contains("blackshark")
        || p.contains("barracuda")
        || p.contains("kaira")
        || p.contains("headset")
        || p.contains("opus")
    {
        DeviceKind::Headset
    } else {
        DeviceKind::Other
    }
}

pub struct RazerChromaDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
    tx_id: u8,
    protocol: RazerProtocol,
}

impl RazerChromaDevice {
    fn tx_and_check_resp(&self, report: &[u8; RAZER_REPORT_LEN]) -> Result<Option<[u8; RAZER_REPORT_LEN]>> {
        if self.hid.info.feature_report_len as usize >= RAZER_WIN_REPORT_LEN {
            let win_buf = to_windows_feature_report(report);
            self.hid.send_feature_report(&win_buf)?;
            std::thread::sleep(std::time::Duration::from_millis(2));
            let mut resp = [0u8; RAZER_WIN_REPORT_LEN];
            resp[0] = 0x00;
            if self.hid.get_feature_report(&mut resp).is_ok() {
                let mut out = [0u8; RAZER_REPORT_LEN];
                out.copy_from_slice(&resp[1..1 + RAZER_REPORT_LEN]);
                return Ok(Some(out));
            }
            return Ok(None);
        }
        if self.hid.send_feature_report(report).is_ok() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            let mut resp = [0u8; RAZER_REPORT_LEN];
            if self.hid.get_feature_report(&mut resp).is_ok() {
                return Ok(Some(resp));
            }
            return Ok(None);
        }
        let win_buf = to_windows_feature_report(report);
        let _ = self.hid.write_padded(&win_buf)?;
        Ok(None)
    }

    fn tx_and_check(&self, report: &[u8; RAZER_REPORT_LEN]) -> Result<Option<u8>> {
        Ok(self.tx_and_check_resp(report)?.map(|r| r[0]))
    }

    fn query_razer_battery(&self) -> Option<RawBatteryInfo> {
        let mut bat_req = [0u8; RAZER_REPORT_LEN];
        bat_req[1] = self.tx_id;
        bat_req[5] = 0x02;
        bat_req[6] = 0x07; // Power class
        bat_req[7] = 0x80; // Get battery level
        finalize_report(&mut bat_req);
        let bat_resp = self.tx_and_check_resp(&bat_req).ok().flatten()?;
        if bat_resp[0] != 0x02 {
            return None;
        }
        let raw_level = bat_resp[9];
        let pct = ((raw_level as u16 * 100 + 127) / 255).min(100) as u8;

        let mut chg_req = [0u8; RAZER_REPORT_LEN];
        chg_req[1] = self.tx_id;
        chg_req[5] = 0x02;
        chg_req[6] = 0x07;
        chg_req[7] = 0x84; // Get charging status
        finalize_report(&mut chg_req);
        let charging = self
            .tx_and_check_resp(&chg_req)
            .ok()
            .flatten()
            .is_some_and(|r| r[0] == 0x02 && r[9] != 0);

        Some(RawBatteryInfo {
            percent: Some(pct),
            voltage_mv: None,
            charging,
            full: charging && pct >= 100,
            wired: false,
            sleeping: false,
        })
    }

    fn send_report(&mut self, report: &[u8; RAZER_REPORT_LEN]) -> Result<()> {
        let status = self.tx_and_check(report)?;
        // Razer firmware status byte: 0x02 = success, 0x00 = new/no response,
        // 0x01 = busy, 0x03 = failure, 0x04 = timeout, 0x05 = unsupported.
        if matches!(status, Some(0x03..=0x05)) {
            tracing::debug!(
                "{}: Razer tx=0x{:02X} returned status=0x{:02X}, trying fallback tx/protocol",
                self.info.name,
                self.tx_id,
                status.unwrap_or(0)
            );
            let alt_tx = fallback_tx_id(self.tx_id);
            let mut retry = *report;
            retry[1] = alt_tx;
            finalize_report(&mut retry);
            if matches!(self.tx_and_check(&retry)?, Some(0x02)) {
                self.tx_id = alt_tx;
                return Ok(());
            }
        }
        Ok(())
    }

    fn apply(&mut self, color: RgbColor, enabled: bool) -> Result<()> {
        let report = match self.protocol {
            RazerProtocol::ExtendedMatrix => build_extended_static_report(self.tx_id, color, enabled),
            RazerProtocol::StandardLed => build_standard_static_report(self.tx_id, RAZER_LED_ZERO, color, enabled),
        };
        self.send_report(&report)
    }
}

impl RgbDevice for RazerChromaDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        self.apply(color, color != RgbColor::BLACK)
    }

    fn set_off(&mut self) -> Result<()> {
        self.apply(RgbColor::BLACK, false)
    }

    fn poll_battery(&mut self) -> Option<RawBatteryInfo> {
        self.query_razer_battery()
    }
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    let mut seen_pids = HashSet::new();

    for info in hid_devices {
        if !is_razer_candidate(info) || !seen_pids.insert(info.pid) {
            continue;
        }
        let id = format!("razer-chroma-{:04x}", info.pid);
        let name = info
            .product_string
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Razer Chroma ({:04X})", info.pid));
        let kind = guess_kind(info.product_string.as_deref());
        let tx_id = default_tx_id_for_pid(info.pid);
        let protocol = RazerProtocol::ExtendedMatrix;

        match HidDevice::open(info.clone()) {
            Ok(hid) => {
                out.push(Box::new(RazerChromaDevice {
                    id: id.clone(),
                    info: DeviceInfo {
                        id,
                        name,
                        brand: DeviceBrand::Razer,
                        kind,
                        zones: vec![ZoneInfo {
                            id: "all".into(),
                            name: "Chroma Lighting".into(),
                            led_count: 1,
                        }],
                        connected: true,
                        note: Some(format!(
                            "USB HID {:04X}:{:04X} Chroma 90B (tx=0x{:02X}, feat={}B)",
                            info.vid, info.pid, tx_id, info.feature_report_len
                        )),
                    },
                    hid,
                    tx_id,
                    protocol,
                }));
            }
            Err(e) => {
                tracing::warn!("Could not open Razer device {:04X}:{:04X}: {}", info.vid, info.pid, e);
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_hid(vid: u16, pid: u16, feat: u16, out: u16, prod: &str) -> HidDeviceInfo {
        HidDeviceInfo {
            path: "mock".into(),
            vid,
            pid,
            usage_page: 0xFF00,
            usage: 0x0001,
            input_report_len: 0,
            output_report_len: out,
            feature_report_len: feat,
            product_string: Some(prod.into()),
            manufacturer_string: Some("Razer".into()),
        }
    }

    #[test]
    fn compute_crc_xors_bytes_2_to_87_only() {
        let mut pkt = [0u8; RAZER_REPORT_LEN];
        pkt[0] = 0xAA; // ignored
        pkt[1] = 0xFF; // ignored
        pkt[2] = 0x12;
        pkt[7] = 0x02;
        pkt[87] = 0x55;
        pkt[88] = 0x99; // ignored
        pkt[89] = 0x77; // ignored
        assert_eq!(compute_crc(&pkt), 0x12 ^ 0x02 ^ 0x55);
    }

    #[test]
    fn extended_static_report_has_valid_header_rgb_and_crc() {
        let pkt = build_extended_static_report(0x1F, RgbColor::new(0x10, 0x80, 0xFE), true);
        assert_eq!(pkt.len(), 90);
        assert_eq!(pkt[0], 0x00);
        assert_eq!(pkt[1], 0x1F);
        assert_eq!(pkt[5], 0x09);
        assert_eq!(pkt[6], RAZER_CMD_CLASS_EXTENDED_MATRIX);
        assert_eq!(pkt[7], RAZER_CMD_ID_EXTENDED_EFFECT);
        assert_eq!(pkt[8], RAZER_VARSTORE_NONE);
        assert_eq!(pkt[10], RAZER_EFFECT_STATIC);
        assert_eq!(pkt[13], 0x01);
        assert_eq!(&pkt[14..17], &[0x10, 0x80, 0xFE]);
        assert_eq!(pkt[88], compute_crc(&pkt));
        assert_eq!(pkt[89], 0x00);
    }

    #[test]
    fn standard_static_and_off_reports_have_valid_crc() {
        let std_pkt = build_standard_static_report(0xFF, 0x04, RgbColor::new(1, 2, 3), true);
        assert_eq!(std_pkt[6], RAZER_CMD_CLASS_STANDARD);
        assert_eq!(std_pkt[7], RAZER_CMD_ID_STANDARD_RGB);
        assert_eq!(&std_pkt[10..13], &[1, 2, 3]);
        assert_eq!(std_pkt[88], compute_crc(&std_pkt));

        let off_pkt = build_extended_static_report(0x1F, RgbColor::new(255, 255, 255), false);
        assert_eq!(off_pkt[10], RAZER_EFFECT_NONE);
        assert_eq!(&off_pkt[14..17], &[0, 0, 0]);
        assert_eq!(off_pkt[88], compute_crc(&off_pkt));
    }

    #[test]
    fn windows_feature_report_prepends_zero_report_id() {
        let pkt = build_extended_static_report(0x1F, RgbColor::new(200, 10, 20), true);
        let win = to_windows_feature_report(&pkt);
        assert_eq!(win.len(), 91);
        assert_eq!(win[0], 0x00);
        assert_eq!(&win[1..], &pkt);
    }

    #[test]
    fn cobra_pro_and_modern_mice_use_tx_id_0x1f() {
        assert_eq!(default_tx_id_for_pid(0x00B0), 0x1F); // Razer Cobra Pro Wireless
        assert_eq!(default_tx_id_for_pid(0x00AF), 0x1F); // Razer Cobra Pro Wired
        assert_eq!(default_tx_id_for_pid(0x00A3), 0x1F); // Razer Cobra
        assert_eq!(default_tx_id_for_pid(0x00AA), 0x1F); // Basilisk V3 Pro
        assert_eq!(default_tx_id_for_pid(0x024E), 0x1F); // BlackWidow V3
        assert_eq!(default_tx_id_for_pid(0x0043), 0xFF); // Legacy DeathAdder Chroma
        assert_eq!(fallback_tx_id(0x1F), 0xFF);
        assert_eq!(fallback_tx_id(0xFF), 0x1F);
    }

    #[test]
    fn razer_candidate_filter_and_discover() {
        assert!(is_razer_candidate(&mock_hid(RAZER_VID, 0x00B0, 91, 0, "Razer Cobra Pro")));
        assert!(is_razer_candidate(&mock_hid(RAZER_VID, 0x008A, 91, 0, "Razer Viper")));
        assert!(is_razer_candidate(&mock_hid(RAZER_VID, 0x024E, 90, 0, "Razer BlackWidow")));
        assert!(!is_razer_candidate(&mock_hid(RAZER_VID, 0x008A, 8, 8, "Razer Mouse")));
        assert!(!is_razer_candidate(&mock_hid(0x046D, 0xC539, 91, 0, "Logitech G903")));
        assert_eq!(guess_kind(Some("Razer Cobra Pro")), DeviceKind::Mouse);
        assert_eq!(guess_kind(Some("Razer Viper V3")), DeviceKind::Mouse);
        assert_eq!(guess_kind(Some("Razer Huntsman Mini")), DeviceKind::Keyboard);
        assert_eq!(guess_kind(Some("Razer Tartarus Pro")), DeviceKind::Keyboard);
        assert_eq!(guess_kind(Some("Razer Kraken V3")), DeviceKind::Headset);
        assert_eq!(guess_kind(Some("Razer Hanbo Chroma 360mm")), DeviceKind::Cooler);
        assert_eq!(guess_kind(Some("Razer Chroma Addressable RGB Controller")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Base Station V2 Chroma")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Firefly V2")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Goliathus Extended Chroma Mouse Mat")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Kunai Chroma 120mm")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Nommo Chroma")), DeviceKind::Other);
        assert_eq!(guess_kind(Some("Razer Leviathan V2")), DeviceKind::Other);
        assert!(discover(&[mock_hid(0x046D, 0xC539, 91, 0, "Other")]).is_empty());
    }
}
