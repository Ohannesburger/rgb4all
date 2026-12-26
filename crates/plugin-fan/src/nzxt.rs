use crate::{FanSensorSnap, TempSensorSnap};
use anyhow::{bail, Result};
use rgb_hid::{HidDevice, HidDeviceInfo};

const NZXT_VID: u16 = 0x1E71;

fn is_kraken_cooler_pid(pid: u16) -> Option<(&'static str, bool)> {
    // Returns (model_name, is_2023_plus)
    match pid {
        0x3012 => Some(("NZXT Kraken Elite V2", true)),
        0x300E | 0x3010 | 0x3014 | 0x3016 => Some(("NZXT Kraken (2024+)", true)),
        0x3008 | 0x2007 | 0x2014 => Some(("NZXT Kraken Z/X3", false)),
        _ => None,
    }
}

pub struct NzxtFanBackend {
    hid: HidDevice,
    pid: u16,
    model: String,
    is_2023_plus: bool,
}

impl NzxtFanBackend {
    pub fn discover_first(hid_devices: &[HidDeviceInfo]) -> Option<Self> {
        for info in hid_devices {
            if info.vid != NZXT_VID || info.output_report_len < 64 {
                continue;
            }
            let Some((model, is_2023_plus)) = is_kraken_cooler_pid(info.pid) else {
                continue;
            };
            if let Ok(hid) = HidDevice::open(info.clone()) {
                return Some(Self {
                    hid,
                    pid: info.pid,
                    model: model.to_string(),
                    is_2023_plus,
                });
            }
        }
        None
    }

    pub fn control_descriptors(&self) -> Vec<(String, String, String)> {
        let base = format!("/usbhid/1E71/{:04X}", self.pid);
        vec![
            (
                format!("{base}/control/0"),
                format!("{} Pump", self.model),
                "NZXT HID".to_string(),
            ),
            (
                format!("{base}/control/1"),
                format!("{} Fans", self.model),
                "NZXT HID".to_string(),
            ),
        ]
    }

    /// Bounded non-blocking status read (120 ms timeout so a slow AIO never stalls other fans).
    pub fn poll_sensors(&self) -> (Vec<TempSensorSnap>, Vec<FanSensorSnap>) {
        let mut req = [0u8; 64];
        req[0] = 0x74;
        req[1] = 0x01;
        if self.hid.write_padded(&req).is_err() {
            return (Vec::new(), Vec::new());
        }
        let in_len = (self.hid.info.input_report_len as usize).max(65);
        let mut resp = vec![0u8; in_len];
        let mut payload_offset = None;
        for _ in 0..4 {
            match self.hid.read_report_timeout(&mut resp, 120) {
                Ok(n) if n >= 26 && resp[0] == 0x75 => {
                    payload_offset = Some(0usize);
                    break;
                }
                Ok(n) if n >= 27 && resp[0] == 0x00 && resp[1] == 0x75 => {
                    payload_offset = Some(1usize);
                    break;
                }
                Ok(_) => continue,
                Err(_) => break,
            }
        }
        let Some(off) = payload_offset else {
            return (Vec::new(), Vec::new());
        };
        let p = &resp[off..];

        let base = format!("/usbhid/1E71/{:04X}", self.pid);
        let mut temps = Vec::new();
        if !(p[15] == 0xFF && p[16] == 0xFF) {
            let liquid_c = p[15] as f32 + (p[16] as f32) / 10.0;
            if (0.0..=95.0).contains(&liquid_c) {
                temps.push(TempSensorSnap {
                    id: format!("{base}/temperature/0"),
                    name: format!("{} Liquid", self.model),
                    source: "NZXT HID".into(),
                    temp_c: Some(liquid_c),
                });
            }
        }

        let pump_rpm = u16::from_le_bytes([p[17], p[18]]) as f32;
        let pump_duty = p[19].min(100) as f32;
        let fan_rpm = u16::from_le_bytes([p[23], p[24]]) as f32;
        let fan_duty = p[25].min(100) as f32;

        let fans = vec![
            FanSensorSnap {
                id: format!("{base}/fan/0"),
                name: format!("{} Pump", self.model),
                rpm: Some(pump_rpm),
                duty_pct: Some(pump_duty),
            },
            FanSensorSnap {
                id: format!("{base}/fan/1"),
                name: format!("{} Fans", self.model),
                rpm: Some(fan_rpm),
                duty_pct: Some(fan_duty),
            },
        ];

        (temps, fans)
    }

    pub fn set_duty(&self, channel_idx: usize, pct: f32) -> Result<()> {
        let mut pkt = [0u8; 64];
        pkt[0] = 0x72;
        let duty = match channel_idx {
            0 => {
                // Pump channel: safety floor 20%
                if self.is_2023_plus {
                    pkt[1] = 0x01;
                    pkt[2] = 0x01;
                    pkt[3] = 0x00;
                } else {
                    pkt[1] = 0x01;
                    pkt[2] = 0x00;
                    pkt[3] = 0x00;
                }
                pct.round().clamp(20.0, 100.0) as u8
            }
            1 => {
                if self.is_2023_plus {
                    pkt[1] = 0x02;
                    pkt[2] = 0x01;
                    pkt[3] = 0x01;
                } else {
                    pkt[1] = 0x02;
                    pkt[2] = 0x00;
                    pkt[3] = 0x00;
                }
                pct.round().clamp(0.0, 100.0) as u8
            }
            _ => bail!("Invalid NZXT channel {channel_idx}"),
        };
        // Fill 40-point curve (20..=59°C) with flat target duty
        for i in 4..44 {
            pkt[i] = duty;
        }
        self.hid.write_padded(&pkt)?;
        Ok(())
    }
}
