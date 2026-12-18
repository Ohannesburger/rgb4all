use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};

const NZXT_VID: u16 = 0x1E71;
const PID_KRAKEN_ELITE_V2: u16 = 0x3012;
const LED_COUNT_RING: usize = 24;

pub struct NzxtKrakenDevice {
    id: String,
    info: DeviceInfo,
    hid: HidDevice,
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

    for info in hid_devices {
        if info.vid == NZXT_VID && info.pid == PID_KRAKEN_ELITE_V2 && info.output_report_len >= 64 {
            match HidDevice::open(info.clone()) {
                Ok(hid) => {
                    let dev = NzxtKrakenDevice {
                        id: "nzxt-kraken-elite-v2".to_string(),
                        info: DeviceInfo {
                            id: "nzxt-kraken-elite-v2".to_string(),
                            name: "NZXT Kraken Elite V2".to_string(),
                            brand: DeviceBrand::Nzxt,
                            kind: DeviceKind::Cooler,
                            zones: vec![ZoneInfo {
                                id: "ring".into(),
                                name: "Pump Ring & Fans".into(),
                                led_count: LED_COUNT_RING,
                            }],
                            connected: true,
                            note: Some(format!("USB HID 1E71:3012 (out={}B)", info.output_report_len)),
                        },
                        hid,
                    };
                    dev.probe_firmware();
                    out.push(Box::new(dev));
                    break;
                }
                Err(e) => {
                    tracing::warn!("Could not open NZXT Kraken Elite V2: {}", e);
                }
            }
        }
    }

    out
}
