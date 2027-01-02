use anyhow::{bail, Result};
use rgb_core::{DeviceBrand, DeviceInfo, DeviceKind, Effect, RawBatteryInfo, RgbColor, RgbDevice, ZoneInfo};
use rgb_hid::{HidDevice, HidDeviceInfo};
use std::collections::HashSet;
use std::time::{Duration, Instant};

const LOGITECH_VID: u16 = 0x046D;
const PID_G903: u16 = 0xC539;
const PID_G903_WIRED: u16 = 0xC086;
const PID_G915: u16 = 0xC541;
const PID_G915_WIRED: u16 = 0xC33E;
const PID_G915_TKL: u16 = 0xC545;
const PID_G915_TKL_WIRED: u16 = 0xC343;
const PID_G733: u16 = 0x0AB5;
const PID_PRO_X_WIRELESS: u16 = 0x0ABA;

const MIN_WIRELESS_BATTERY_POLL_SECS: u64 = 900;
const WIRELESS_BG_MIN_INTERVAL_MS: u64 = 100;

const HIDPP_USAGE_PAGE: u16 = 0xFF00;
const HIDPP_HEADSET_USAGE_PAGE: u16 = 0xFF43;
const HIDPP_LONG_USAGE: u16 = 0x0002;
const HIDPP_LONG_REPORT_ID: u8 = 0x11;
const HIDPP_LONG_LEN: usize = 20;
const HIDPP_TIMEOUT_MS: u32 = 450;

const FEAT_DEVICE_NAME: u16 = 0x0005;
const FEAT_BATTERY_STATUS: u16 = 0x1000;
const FEAT_BATTERY_VOLTAGE: u16 = 0x1001;
const FEAT_ADC_MEASUREMENT: u16 = 0x1F20;
const FEAT_UNIFIED_BATTERY: u16 = 0x1004;
const FEAT_WIRELESS_STATUS: u16 = 0x1D4B;
const FEAT_G915_4522: u16 = 0x4522;
const FEAT_BRIGHTNESS_CONTROL: u16 = 0x8040;
const FEAT_COLOR_LED_EFFECTS: u16 = 0x8070;
const FEAT_RGB_EFFECTS: u16 = 0x8071;
const FEAT_ONBOARD_PROFILES: u16 = 0x8100;
const FEAT_ADJUSTABLE_DPI: u16 = 0x2201;
const FEAT_REPORT_RATE: u16 = 0x8060;
const FEAT_EXTENDED_REPORT_RATE: u16 = 0x8061;
const FEAT_SMARTSHIFT: u16 = 0x2110;
const FEAT_SMARTSHIFT_ENHANCED: u16 = 0x2111;
const FEAT_HIRES_WHEEL: u16 = 0x2121;
const FEAT_CHANGE_HOST: u16 = 0x1814;
const FEAT_HOSTS_INFO: u16 = 0x1815;
const FEAT_REPROG_CONTROLS_V4: u16 = 0x1B04;
const FEAT_THUMB_WHEEL: u16 = 0x2150;
const FEAT_SIDETONE: u16 = 0x8310;
const FEAT_EQUALIZER: u16 = 0x8300;

pub struct LogitechDevice {
    id: String,
    info: DeviceInfo,
    is_g915: bool,
    hid: HidDevice,
    dev_idx: u8,
    sw_seq: u8,
    feat_1d4b_idx: Option<u8>,
    feat_1b04_idx: Option<u8>,
    feat_2150_idx: Option<u8>,
    prev_diverted_cids: Vec<u16>,
    desired_diverts: std::collections::HashMap<u16, (bool, bool)>,
    desired_thumbwheel: Option<(bool, bool)>,
    feat_4522_idx: Option<u8>,
    feat_8040_idx: Option<u8>,
    feat_8100_idx: Option<u8>,
    rgb_feature_idx: Option<u8>,
    rgb_feature_id: u16,
    battery_feat: Option<(u16, u8)>,
    battery_probed: bool,
    features_probed: bool,
    host_initialized: bool,
    wireless_sleeping: bool,
    pending_wakeup_restore: bool,
    last_ok: Option<Instant>,
    last_wake_fail: Option<Instant>,
    last_tx: Option<Instant>,
    last_idle_poll: Instant,
    tx_err_count: u8,
    last_offloaded: Option<(Effect, u8)>,
    pending_offload: Option<(Effect, u8)>,
    last_battery_read: Option<(Instant, RawBatteryInfo)>,
    last_sent_color: Option<RgbColor>,
    cached_tuning: Option<rgb_core::MouseTuningInfo>,
}

impl LogitechDevice {
    pub fn is_wireless_inactive(&self, idle_secs: u64) -> bool {
        is_wireless_inactive_with_idle(
            self.dev_idx,
            self.wireless_sleeping,
            rgb_core::win_os::system_idle_duration(),
            idle_secs,
        )
    }

    fn handle_passive_report(&mut self, buf: &[u8]) -> bool {
        let wired_bus = self.dev_idx == 0xFF;
        let wired = wired_bus && !is_wireless_headset_pid(self.hid.info.pid);
        let outcome = classify_passive_report(
            buf,
            self.dev_idx,
            self.feat_1d4b_idx,
            self.battery_feat,
            wired,
        );
        match outcome {
            PassiveReportOutcome::Sleep => {
                self.wireless_sleeping = true;
                self.pending_wakeup_restore = false;
                false
            }
            PassiveReportOutcome::Wakeup => {
                self.wireless_sleeping = false;
                self.host_initialized = false;
                self.pending_wakeup_restore = true;
                self.last_wake_fail = None;
                self.last_ok = Some(Instant::now());
                true
            }
            PassiveReportOutcome::Battery(bat) => {
                if !bat.sleeping && (bat.percent.is_some() || bat.voltage_mv.is_some()) {
                    self.last_battery_read = Some((Instant::now(), bat));
                    self.wireless_sleeping = false;
                    self.last_ok = Some(Instant::now());
                }
                false
            }
            PassiveReportOutcome::None => false,
        }
    }

    fn next_sw_id(&mut self) -> u8 {
        self.sw_seq = if self.sw_seq >= 0x0E || self.sw_seq < 0x08 {
            0x08
        } else {
            self.sw_seq + 1
        };
        self.sw_seq
    }

    fn drain_input(&mut self, wait_ms: u32) {
        let mut tmp = [0u8; HIDPP_LONG_LEN];
        for _ in 0..16 {
            match self.hid.read_report_timeout(&mut tmp, wait_ms) {
                Ok(n) if n >= 7 => {
                    let _ = self.handle_passive_report(&tmp[..n]);
                }
                _ => break,
            }
        }
    }

    fn hidpp_tx(&mut self, feature_idx: u8, func_hi: u8, params: &[u8]) -> Result<[u8; HIDPP_LONG_LEN]> {
        self.hidpp_tx_timeout(feature_idx, func_hi, params, HIDPP_TIMEOUT_MS)
    }

    fn hidpp_tx_timeout(
        &mut self,
        feature_idx: u8,
        func_hi: u8,
        params: &[u8],
        timeout_ms: u32,
    ) -> Result<[u8; HIDPP_LONG_LEN]> {
        self.drain_input(1);

        let sw_id = self.next_sw_id();
        let func_sw = (func_hi & 0xF0) | (sw_id & 0x0F);
        let mut pkt = [0u8; HIDPP_LONG_LEN];
        pkt[0] = HIDPP_LONG_REPORT_ID;
        pkt[1] = self.dev_idx;
        pkt[2] = feature_idx;
        pkt[3] = func_sw;
        let copy_len = params.len().min(HIDPP_LONG_LEN - 4);
        pkt[4..4 + copy_len].copy_from_slice(&params[..copy_len]);
        self.hid.write_report(&pkt)?;

        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        let mut resp = [0u8; HIDPP_LONG_LEN];
        for _ in 0..24 {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let rem = (deadline - now).as_millis().clamp(1, 500) as u32;
            let Ok(n) = self.hid.read_report_timeout(&mut resp, rem) else {
                continue;
            };
            if n < 7 {
                continue;
            }
            if resp[1] != self.dev_idx {
                let _ = self.handle_passive_report(&resp[..n]);
                continue;
            }
            if (resp[2] == 0xFF || resp[2] == 0x8F) && resp[3] == feature_idx && resp[4] == func_sw {
                bail!(
                    "HID++ err 0x{:02X} on feat=0x{:02X} func=0x{:02X}",
                    resp[5],
                    feature_idx,
                    func_sw
                );
            }
            if resp[2] == feature_idx && resp[3] == func_sw {
                self.last_ok = Some(Instant::now());
                self.wireless_sleeping = false;
                return Ok(resp);
            }
            let _ = self.handle_passive_report(&resp[..n]);
        }
        bail!(
            "HID++ timeout waiting for feat=0x{:02X} func=0x{:02X}",
            feature_idx,
            func_sw
        )
    }

    /// Ensures a wireless device is awake before RF writes.
    /// Background paths MUST pass `allow_wake = false` so sleeping devices are never woken with `[0x5A]`/`[0x5B]` bursts.
    /// Only explicit user actions (`set_color_immediate`, startup discovery) may pass `allow_wake = true`.
    fn ensure_awake(&mut self, allow_wake: bool) -> bool {
        if self.dev_idx == 0xFF {
            return true;
        }
        if !allow_wake && self.is_wireless_inactive(120) {
            return false;
        }
        if !self.wireless_sleeping
            && self.last_ok.is_some_and(|t| t.elapsed() < Duration::from_secs(12))
        {
            return true;
        }
        if !allow_wake && self.wireless_sleeping {
            return false;
        }
        let cooldown = if self.is_g915 {
            Duration::from_secs(4)
        } else {
            Duration::from_secs(10)
        };
        if should_skip_wake_cooldown(allow_wake, self.last_wake_fail, cooldown) {
            return false;
        }

        let was_stale = self.wireless_sleeping
            || self.last_ok.is_none_or(|t| t.elapsed() >= Duration::from_secs(45));
        let fast_ms = if self.is_g915 { 220 } else { 250 };
        if self.hidpp_tx_timeout(0x00, 0x10, &[0x00, 0x00, 0xA5], fast_ms).is_ok() {
            if was_stale {
                self.host_initialized = false;
                self.last_sent_color = None;
            }
            self.wireless_sleeping = false;
            self.last_wake_fail = None;
            return true;
        }

        if allow_wake && !self.is_g915 {
            std::thread::sleep(Duration::from_millis(50));
            if self.hidpp_tx_timeout(0x00, 0x10, &[0x00, 0x00, 0xA5], 380).is_ok() {
                self.wireless_sleeping = false;
                self.host_initialized = false;
                self.last_sent_color = None;
                self.last_wake_fail = None;
                return true;
            }
        }

        if allow_wake
            && self.is_g915
            && (self.hidpp_tx_timeout(0x00, 0x10, &[0x00, 0x00, 0x5A], 1800).is_ok()
                || self.hidpp_tx_timeout(0x00, 0x10, &[0x00, 0x00, 0x5B], 600).is_ok())
        {
            self.drain_input(25);
            self.wireless_sleeping = false;
            self.host_initialized = false;
            self.last_sent_color = None;
            self.last_wake_fail = None;
            return true;
        }

        self.wireless_sleeping = true;
        self.last_wake_fail = Some(Instant::now());
        false
    }

    fn query_feature_index(&mut self, feature_id: u16, timeout_ms: u32) -> Result<Option<u8>> {
        let hi = (feature_id >> 8) as u8;
        let lo = (feature_id & 0xFF) as u8;
        let resp = self.hidpp_tx_timeout(0x00, 0x00, &[hi, lo, 0x00], timeout_ms)?;
        if resp[4] != 0 {
            Ok(Some(resp[4]))
        } else {
            Ok(None)
        }
    }

    fn query_device_name(&mut self) -> Option<String> {
        let idx = self.query_feature_index(FEAT_DEVICE_NAME, 250).ok().flatten()?;
        let len_resp = self.hidpp_tx_timeout(idx, 0x00, &[], 250).ok()?;
        let total_len = len_resp[4] as usize;
        if total_len == 0 || total_len > 64 {
            return None;
        }
        let mut name_bytes = Vec::with_capacity(total_len);
        while name_bytes.len() < total_len {
            let offset = name_bytes.len() as u8;
            let chunk = self.hidpp_tx_timeout(idx, 0x10, &[offset], 250).ok()?;
            let avail = (total_len - name_bytes.len()).min(16);
            name_bytes.extend_from_slice(&chunk[4..4 + avail]);
        }
        let s = String::from_utf8_lossy(&name_bytes).trim_matches('\0').trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }

    fn init_features(&mut self, allow_wake: bool) {
        let wired = self.dev_idx == 0xFF;
        if self.is_g915 {
            self.rgb_feature_id = FEAT_RGB_EFFECTS;
            if !self.ensure_awake(allow_wake) {
                tracing::warn!("{}: keyboard asleep/off at startup; will probe on wake", self.info.name);
                return;
            }

            let def_8071 = if wired { 0x09 } else { 0x0A };
            let def_4522 = if wired { 0x0E } else { 0x0F };
            let def_8040 = if wired { 0x13 } else { 0x14 };
            let def_8100 = if wired { 0x14 } else { 0x15 };

            self.rgb_feature_idx = match self.query_feature_index(FEAT_RGB_EFFECTS, 450) {
                Ok(Some(idx)) => Some(idx),
                _ => Some(def_8071),
            };
            self.feat_4522_idx = match self.query_feature_index(FEAT_G915_4522, 450) {
                Ok(Some(idx)) => Some(idx),
                Ok(None) => None,
                Err(_) => Some(def_4522),
            };
            self.feat_8040_idx = match self.query_feature_index(FEAT_BRIGHTNESS_CONTROL, 450) {
                Ok(Some(idx)) => Some(idx),
                Ok(None) => None,
                Err(_) => Some(def_8040),
            };
            self.feat_8100_idx = match self.query_feature_index(FEAT_ONBOARD_PROFILES, 450) {
                Ok(Some(idx)) => Some(idx),
                Ok(None) => None,
                Err(_) => Some(def_8100),
            };
            if !wired {
                self.feat_1d4b_idx = self.query_feature_index(FEAT_WIRELESS_STATUS, 350).ok().flatten().or(Some(0x04));
            }
            self.features_probed = true;
            tracing::info!(
                "{}: HID++ ready (8071={:?}, 4522={:?}, 8040={:?}, 8100={:?})",
                self.info.name,
                self.rgb_feature_idx,
                self.feat_4522_idx,
                self.feat_8040_idx,
                self.feat_8100_idx
            );
            return;
        }

        // Wireless / wired mouse & generic HID++ peripherals
        if !self.ensure_awake(allow_wake) {
            tracing::debug!("{}: mouse asleep at startup; will probe on wake", self.info.name);
            return;
        }
        if !wired && self.feat_1d4b_idx.is_none() {
            self.feat_1d4b_idx = self.query_feature_index(FEAT_WIRELESS_STATUS, 300).ok().flatten();
        }
        match self.query_feature_index(FEAT_RGB_EFFECTS, 350) {
            Ok(Some(idx)) => {
                self.rgb_feature_idx = Some(idx);
                self.rgb_feature_id = FEAT_RGB_EFFECTS;
                self.features_probed = true;
                self.feat_8100_idx = self.query_feature_index(FEAT_ONBOARD_PROFILES, 300).ok().flatten();
                tracing::info!("{}: found HID++ 0x8071 at feature_idx={}", self.info.name, idx);
                return;
            }
            Ok(None) => {}
            Err(_) => {
                self.wireless_sleeping = true;
                self.last_wake_fail = Some(Instant::now());
                return;
            }
        }
        if let Ok(Some(idx)) = self.query_feature_index(FEAT_COLOR_LED_EFFECTS, 350) {
            self.rgb_feature_idx = Some(idx);
            self.rgb_feature_id = FEAT_COLOR_LED_EFFECTS;
            self.features_probed = true;
            self.feat_8100_idx = self.query_feature_index(FEAT_ONBOARD_PROFILES, 300).ok().flatten();
            tracing::info!(
                "{}: found HID++ 0x8070 at feature_idx={} (0x8100={:?})",
                self.info.name,
                idx,
                self.feat_8100_idx
            );
            return;
        }
        self.features_probed = true;
    }

    fn prepare_host_mode(&mut self, feat_8071: u8, active_lighting: bool) {
        if !self.host_initialized {
            if self.is_g915 {
                if let Some(f8100) = self.feat_8100_idx {
                    if let Err(e) = self.hidpp_tx(f8100, 0x10, &[0x02]) {
                        tracing::debug!("{}: 0x8100 setMode(HOST) note: {}", self.info.name, e);
                    }
                }
                if active_lighting {
                    if let Some(f8040) = self.feat_8040_idx {
                        let _ = self.hidpp_tx(f8040, 0x20, &[0x00, 0x64]);
                    }
                    // NOTE: Do NOT send 0x8071 func 0x80 [0x01, 0x00] here — on G915 TKL firmware
                    // that overrides the keyboard's internal inactivity sleep timer persistently.
                }
                if let Err(e) = self.hidpp_tx(feat_8071, 0x50, &[0x01, 0x03, 0x07]) {
                    tracing::debug!("{}: InitializeModeSet note: {}", self.info.name, e);
                }
            } else {
                let _ = self.hidpp_tx(feat_8071, 0x50, &[0x01, 0x03, 0x01]);
            }
            self.host_initialized = true;
        }
    }

    fn send_hw_offload(&mut self, feat_8071: u8, effect: &Effect, brightness: u8) -> Result<bool> {
        if build_offload_params(0x00, effect, brightness).is_none() {
            self.pending_offload = None;
            return Ok(false);
        }
        if self.is_wireless_inactive(120) || !self.ensure_awake(false) {
            return Ok(update_pending_offload_when_inactive(
                &mut self.pending_offload,
                &mut self.last_offloaded,
                effect,
                brightness,
            ));
        }
        let did_init = !self.host_initialized;
        self.prepare_host_mode(feat_8071, true);
        if self.is_g915 && (did_init || self.last_tx.is_none_or(|t| t.elapsed() >= Duration::from_millis(600))) {
            if let Some(f4522) = self.feat_4522_idx {
                let _ = self.hidpp_tx(f4522, 0x30, &[]);
                let _ = self.hidpp_tx(f4522, 0x10, &[]);
            }
        }
        let zones: &[u8] = if self.is_g915 { &[0x01u8, 0x00u8] } else { &[0x00u8, 0x01u8] };
        for &zone in zones {
            let Some(params) = build_offload_params(zone, effect, brightness) else {
                self.pending_offload = None;
                return Ok(false);
            };
            if let Err(e) = self.hidpp_tx_timeout(feat_8071, 0x10, &params, HIDPP_TIMEOUT_MS) {
                self.host_initialized = false;
                self.last_ok = None;
                return Err(e);
            }
        }
        self.tx_err_count = 0;
        self.last_tx = Some(Instant::now());
        self.pending_offload = None;
        self.last_offloaded = Some((effect.clone(), brightness));
        self.last_sent_color = None;
        self.pending_wakeup_restore = false;
        tracing::info!("{}: offloaded {:?} to 0x8071 hardware chip (0% RF/CPU)", self.info.name, effect);
        Ok(true)
    }

    fn send_g915_static(&mut self, feat_8071: u8, color: RgbColor, immediate: bool) -> Result<()> {
        if !immediate && self.is_wireless_inactive(120) {
            return Ok(());
        }
        if !immediate && self.host_initialized && self.last_sent_color == Some(color) {
            return Ok(());
        }
        let is_rapid = !immediate
            && self.last_tx.is_some_and(|t| t.elapsed() < Duration::from_millis(600));
        let min_interval_ms = if self.dev_idx != 0xFF {
            WIRELESS_BG_MIN_INTERVAL_MS
        } else {
            15
        };
        if is_rapid
            && color != RgbColor::BLACK
            && self
                .last_tx
                .is_some_and(|t| t.elapsed() < Duration::from_millis(min_interval_ms))
        {
            return Ok(());
        }

        if !self.ensure_awake(immediate) {
            if immediate || self.last_sent_color != Some(color) {
                self.pending_wakeup_restore = true;
            }
            return Ok(());
        }

        let mode = if color == RgbColor::BLACK { 0x00u8 } else { 0x01u8 };
        let tx_timeout = if is_rapid { 220 } else { HIDPP_TIMEOUT_MS };
        let max_attempts = if immediate { 2 } else { 1 };
        let mut last_err: Option<anyhow::Error> = None;

        for attempt in 1..=max_attempts {
            let did_init = !self.host_initialized;
            if !self.host_initialized {
                // 1. Unlock Onboard Memory Mode (0x01) -> Host Mode (0x02) on 0x8100 so firmware accepts 0x8071 RGB
                if let Some(f8100) = self.feat_8100_idx {
                    if let Err(e) = self.hidpp_tx(f8100, 0x10, &[0x02]) {
                        tracing::debug!("{}: 0x8100 setMode(HOST) note: {}", self.info.name, e);
                    }
                }
                // 2. Ensure hardware brightness dimmer (0x8040) is at 100% when lighting is active.
                // NOTE: Do NOT send 0x8071 func 0x80 [0x01, 0x00] — it disables G915 TKL auto-sleep.
                if color != RgbColor::BLACK {
                    if let Some(f8040) = self.feat_8040_idx {
                        let _ = self.hidpp_tx(f8040, 0x20, &[0x00, 0x64]);
                    }
                }
                // 4. InitializeModeSet (software RGB & power control)
                if let Err(e) = self.hidpp_tx(feat_8071, 0x50, &[0x01, 0x03, 0x07]) {
                    tracing::debug!("{}: InitializeModeSet note: {}", self.info.name, e);
                }
                self.host_initialized = true;
            }

            // 5. BeginModeSet (0x4522) before applying colors (0x30/0x10)
            if did_init || !is_rapid {
                if let Some(f4522) = self.feat_4522_idx {
                    let _ = self.hidpp_tx(f4522, 0x30, &[]);
                    let _ = self.hidpp_tx(f4522, 0x10, &[]);
                }
            }

            // 6. SendMode for KEYBOARD (0x01) and LOGO (0x00).
            // NOTE: On G915 TKL firmware, params[12] MUST be 0x01 for SendMode to take effect.
            let mut failed_err: Option<anyhow::Error> = None;
            for zone in [0x01u8, 0x00u8] {
                let mut params = [0u8; 16];
                params[0] = zone;
                params[1] = mode;
                params[2] = color.r;
                params[3] = color.g;
                params[4] = color.b;
                if mode == 0x01 {
                    params[5] = 0x02;
                }
                params[12] = 0x01;
                if let Err(e) = self.hidpp_tx_timeout(feat_8071, 0x10, &params, tx_timeout) {
                    self.tx_err_count = self.tx_err_count.saturating_add(1);
                    if self.tx_err_count >= 3 || !is_rapid || attempt < max_attempts {
                        self.host_initialized = false;
                        self.last_ok = None;
                        self.tx_err_count = 0;
                    }
                    failed_err = Some(e);
                    break;
                }
            }
            if let Some(e) = failed_err {
                last_err = Some(e);
                if attempt < max_attempts {
                    std::thread::sleep(Duration::from_millis(50));
                    continue;
                }
                self.pending_wakeup_restore = true;
                self.last_tx = Some(Instant::now());
                let err = last_err.unwrap();
                tracing::warn!("{}: G915 RGB write failed: {}", self.info.name, err);
                return Err(err);
            }
            self.tx_err_count = 0;
            self.last_tx = Some(Instant::now());
            self.last_sent_color = Some(color);
            self.pending_wakeup_restore = false;
            return Ok(());
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("G915 RGB write failed")))
    }

    fn send_mouse_static(&mut self, feat_idx: u8, color: RgbColor, immediate: bool) -> Result<()> {
        if !immediate && self.is_wireless_inactive(120) {
            return Ok(());
        }
        if !immediate && self.host_initialized && self.last_sent_color == Some(color) {
            return Ok(());
        }
        let is_rapid = !immediate
            && self.last_tx.is_some_and(|t| t.elapsed() < Duration::from_millis(600));
        let min_interval_ms = if self.dev_idx != 0xFF {
            WIRELESS_BG_MIN_INTERVAL_MS
        } else {
            15
        };
        if is_rapid
            && color != RgbColor::BLACK
            && self
                .last_tx
                .is_some_and(|t| t.elapsed() < Duration::from_millis(min_interval_ms))
        {
            return Ok(());
        }

        if !self.ensure_awake(immediate) {
            if immediate || self.last_sent_color != Some(color) {
                self.pending_wakeup_restore = true;
            }
            return Ok(());
        }

        let mode = if color == RgbColor::BLACK { 0x00u8 } else { 0x01u8 };
        let tx_timeout = if is_rapid { 200 } else { HIDPP_TIMEOUT_MS };
        let max_attempts = if immediate { 2 } else { 1 };
        let mut last_err: Option<anyhow::Error> = None;

        for attempt in 1..=max_attempts {
            if !self.host_initialized {
                if let Some(f8100) = self.feat_8100_idx {
                    let _ = self.hidpp_tx_timeout(f8100, 0x10, &[0x02], 250);
                }
                if self.rgb_feature_id == FEAT_RGB_EFFECTS {
                    let _ = self.hidpp_tx_timeout(feat_idx, 0x50, &[0x01, 0x03, 0x01], 250);
                } else {
                    let _ = self.hidpp_tx_timeout(feat_idx, 0x80, &[0x01, 0x01], 250);
                }
                self.host_initialized = true;
            }

            let mut failed_err: Option<anyhow::Error> = None;
            for zone in [0x00u8, 0x01u8] {
                let mut params = [0u8; 16];
                params[0] = zone;
                params[1] = mode;
                params[2] = color.r;
                params[3] = color.g;
                params[4] = color.b;
                let res = if self.rgb_feature_id == FEAT_RGB_EFFECTS {
                    params[12] = 0x01;
                    self.hidpp_tx_timeout(feat_idx, 0x10, &params, tx_timeout)
                } else {
                    self.hidpp_tx_timeout(feat_idx, 0x30, &params, tx_timeout)
                };
                if let Err(e) = res {
                    self.host_initialized = false;
                    failed_err = Some(e);
                    break;
                }
            }

            if let Some(e) = failed_err {
                last_err = Some(e);
                if attempt < max_attempts {
                    std::thread::sleep(Duration::from_millis(40));
                    continue;
                }
                self.pending_wakeup_restore = true;
                self.last_tx = Some(Instant::now());
                let err = last_err.unwrap();
                tracing::warn!("{}: mouse RGB write failed: {}", self.info.name, err);
                return Err(err);
            }

            self.last_tx = Some(Instant::now());
            self.last_sent_color = Some(color);
            self.pending_wakeup_restore = false;
            return Ok(());
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("mouse RGB write failed")))
    }
}

impl RgbDevice for LogitechDevice {
    fn id(&self) -> &str {
        &self.id
    }

    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }

    fn set_color(&mut self, color: RgbColor) -> Result<()> {
        if self.info.zones.is_empty() {
            return Ok(());
        }
        self.pending_offload = None;
        if self.last_offloaded.take().is_some() {
            self.host_initialized = false;
            self.last_sent_color = None;
        }
        if self.is_wireless_inactive(120) {
            return Ok(());
        }
        if !self.features_probed || self.rgb_feature_idx.is_none() {
            self.init_features(false);
        }
        let Some(feat_idx) = self.rgb_feature_idx else {
            return Ok(());
        };
        if self.is_g915 {
            self.send_g915_static(feat_idx, color, false)
        } else {
            self.send_mouse_static(feat_idx, color, false)
        }
    }

    fn set_color_immediate(&mut self, color: RgbColor) -> Result<()> {
        if self.info.zones.is_empty() {
            return Ok(());
        }
        self.pending_offload = None;
        if self.last_offloaded.take().is_some() {
            self.host_initialized = false;
            self.last_sent_color = None;
        }
        if !self.features_probed || self.rgb_feature_idx.is_none() {
            self.init_features(true);
        }
        let Some(feat_idx) = self.rgb_feature_idx else {
            return Ok(());
        };
        if self.is_g915 {
            self.send_g915_static(feat_idx, color, true)
        } else {
            self.send_mouse_static(feat_idx, color, true)
        }
    }

    fn set_off(&mut self) -> Result<()> {
        self.set_color_immediate(RgbColor::BLACK)
    }

    fn offload_effect(&mut self, effect: &Effect, brightness: u8) -> Result<bool> {
        if self.info.zones.is_empty() {
            self.pending_offload = None;
            return Ok(false);
        }
        if build_offload_params(0x00, effect, brightness).is_none() {
            self.pending_offload = None;
            return Ok(false);
        }
        if self.host_initialized
            && !self.wireless_sleeping
            && self.last_offloaded.as_ref() == Some(&(effect.clone(), brightness))
        {
            self.pending_offload = None;
            return Ok(true);
        }
        if self.is_wireless_inactive(120) {
            return Ok(update_pending_offload_when_inactive(
                &mut self.pending_offload,
                &mut self.last_offloaded,
                effect,
                brightness,
            ));
        }
        if !self.features_probed || self.rgb_feature_idx.is_none() {
            self.init_features(false);
        }
        if self.rgb_feature_id != FEAT_RGB_EFFECTS {
            self.pending_offload = None;
            return Ok(false);
        }
        let Some(feat_idx) = self.rgb_feature_idx else {
            return Ok(update_pending_offload_when_inactive(
                &mut self.pending_offload,
                &mut self.last_offloaded,
                effect,
                brightness,
            ));
        };
        self.send_hw_offload(feat_idx, effect, brightness)
    }

    fn has_idle_poll(&self) -> bool {
        self.dev_idx != 0xFF
    }

    fn is_wireless_sleeping(&self) -> bool {
        self.is_wireless_inactive(45)
    }

    fn poll_idle(&mut self, desired_color: RgbColor) -> bool {
        if self.dev_idx == 0xFF || self.last_idle_poll.elapsed() < Duration::from_millis(1200) {
            return false;
        }
        self.last_idle_poll = Instant::now();

        // Zero-RF passive check: read any unsolicited wakeup/sleep/battery event buffered by Windows HID
        let mut saw_wakeup = false;
        let mut buf = [0u8; HIDPP_LONG_LEN];
        for _ in 0..8 {
            match self.hid.read_report_timeout(&mut buf, 0) {
                Ok(n) if n >= 7 => {
                    if self.handle_passive_report(&buf[..n]) {
                        saw_wakeup = true;
                    }
                }
                _ => break,
            }
        }
        let needs_divert_arm = (!self.desired_diverts.is_empty() && self.feat_1b04_idx.is_none())
            || (self.desired_thumbwheel.is_some() && self.feat_2150_idx.is_none());
        if saw_wakeup
            || ((self.pending_wakeup_restore || needs_divert_arm) && !self.is_wireless_inactive(45))
        {
            self.wireless_sleeping = false;
            self.last_wake_fail = None;
            self.host_initialized = false;
            self.last_sent_color = None;
            tracing::info!("{}: wireless wake event received, restoring RGB & controls", self.info.name);
            let mut all_ok = if let Some((eff, bri)) = self.pending_offload.clone().or_else(|| self.last_offloaded.clone()) {
                self.offload_effect(&eff, bri).is_ok()
            } else if desired_color == RgbColor::BLACK {
                self.set_off().is_ok()
            } else {
                self.set_color_immediate(desired_color).is_ok()
            };
            let diverts: Vec<(u16, (bool, bool))> = self
                .desired_diverts
                .iter()
                .map(|(&cid, &mode)| (cid, mode))
                .collect();
            for (cid, (divert, rawxy)) in diverts {
                if self
                    .set_mouse_tuning_patch(&rgb_core::MouseTuningPatch {
                        divert_cid_rawxy: Some((cid, divert, rawxy)),
                        ..Default::default()
                    })
                    .is_err()
                {
                    all_ok = false;
                }
            }
            if let Some((tw_divert, tw_inv)) = self.desired_thumbwheel {
                if self
                    .set_mouse_tuning_patch(&rgb_core::MouseTuningPatch {
                        thumbwheel_divert: Some(tw_divert),
                        thumbwheel_inverted: Some(tw_inv),
                        ..Default::default()
                    })
                    .is_err()
                {
                    all_ok = false;
                }
            }
            if all_ok {
                self.pending_wakeup_restore = false;
            }
            return true;
        }
        false
    }

    fn poll_battery(&mut self) -> Option<RawBatteryInfo> {
        let wired_bus = self.dev_idx == 0xFF;
        let wireless_dongle = is_wireless_headset_pid(self.hid.info.pid);
        let wired = wired_bus && !wireless_dongle;
        if !wired_bus {
            // Zero-RF passive check first: catch buffered 0x41 / 0x1D4B / 0x1004 / 0x1000 notifications.
            self.drain_input(0);
            if self.is_wireless_inactive(45) {
                return Some(match self.last_battery_read {
                    Some((_, mut cached)) => {
                        cached.sleeping = true;
                        cached.wired = false;
                        cached
                    }
                    None => RawBatteryInfo {
                        sleeping: true,
                        wired: false,
                        ..Default::default()
                    },
                });
            }
            if let Some((ts, cached)) = self.last_battery_read {
                if ts.elapsed() < Duration::from_secs(MIN_WIRELESS_BATTERY_POLL_SECS) {
                    return Some(cached);
                }
            }
        }
        if !self.battery_probed {
            let mut probe_err = false;
            for feat in [
                FEAT_UNIFIED_BATTERY,
                FEAT_BATTERY_STATUS,
                FEAT_BATTERY_VOLTAGE,
                FEAT_ADC_MEASUREMENT,
            ] {
                match self.query_feature_index(feat, 200) {
                    Ok(Some(idx)) => {
                        self.battery_feat = Some((feat, idx));
                        self.battery_probed = true;
                        break;
                    }
                    Ok(None) => {}
                    Err(_) => {
                        probe_err = true;
                        break;
                    }
                }
            }
            if probe_err {
                if !wired_bus {
                    self.wireless_sleeping = true;
                }
                return Some(match self.last_battery_read {
                    Some((_, mut cached)) => {
                        cached.sleeping = !wired;
                        cached.wired = wired;
                        cached
                    }
                    None => RawBatteryInfo {
                        sleeping: !wired,
                        wired,
                        ..Default::default()
                    },
                });
            }
            self.battery_probed = true;
        }
        let (feat_id, feat_idx) = self.battery_feat?;
        let func = if feat_id == FEAT_UNIFIED_BATTERY { 0x10 } else { 0x00 };
        let Ok(resp) = self.hidpp_tx_timeout(feat_idx, func, &[], 220) else {
            if !wired_bus {
                self.wireless_sleeping = true;
            }
            return Some(match self.last_battery_read {
                Some((_, mut cached)) => {
                    cached.sleeping = !wired;
                    cached.wired = wired;
                    cached
                }
                None => RawBatteryInfo {
                    sleeping: !wired,
                    wired,
                    ..Default::default()
                },
            });
        };
        let bat = decode_battery_response(feat_id, &resp, wired);
        if !bat.sleeping && (bat.percent.is_some() || bat.voltage_mv.is_some()) {
            self.last_battery_read = Some((Instant::now(), bat));
        }
        Some(bat)
    }

    fn get_mouse_tuning(&mut self) -> Option<rgb_core::MouseTuningInfo> {
        self.get_mouse_tuning_internal(false)
    }

    fn get_mouse_tuning_force(&mut self, force: bool) -> Option<rgb_core::MouseTuningInfo> {
        self.get_mouse_tuning_internal(force)
    }

    fn set_mouse_tuning(&mut self, dpi: Option<u16>, polling_hz: Option<u16>) -> Result<()> {
        if self.info.kind != DeviceKind::Mouse {
            bail!("Device is not a mouse");
        }
        if let Some(target_dpi) = dpi {
            let dpi_idx = self
                .query_feature_index(FEAT_ADJUSTABLE_DPI, 220)?
                .ok_or_else(|| anyhow::anyhow!("Mouse does not expose HID++ 0x2201 Adjustable DPI"))?;
            let clamped = target_dpi.clamp(100, 32000);
            let [hi, lo] = clamped.to_be_bytes();
            self.hidpp_tx_timeout(dpi_idx, 0x30, &[0x00, hi, lo], 250)?;
        }
        if let Some(target_hz) = polling_hz {
            let rr_idx = self
                .query_feature_index(FEAT_REPORT_RATE, 220)?
                .ok_or_else(|| anyhow::anyhow!("Mouse does not expose HID++ 0x8060 Report Rate"))?;
            let ms = hz_to_interval_ms(target_hz)
                .ok_or_else(|| anyhow::anyhow!("Unsupported polling rate: {target_hz} Hz"))?;
            self.hidpp_tx_timeout(rr_idx, 0x20, &[ms], 250)?;
        }
        Ok(())
    }

    fn set_mouse_tuning_patch(&mut self, patch: &rgb_core::MouseTuningPatch) -> Result<()> {
        if patch.dpi.is_some() || patch.polling_hz.is_some() {
            self.set_mouse_tuning(patch.dpi, patch.polling_hz)?;
        }
        if patch.smartshift_mode.is_some() || patch.smartshift_threshold.is_some() {
            let mode = patch.smartshift_mode.unwrap_or(2);
            let thresh = patch.smartshift_threshold.unwrap_or(0);
            if let Ok(Some(ss_idx)) = self.query_feature_index(FEAT_SMARTSHIFT_ENHANCED, 220) {
                self.hidpp_tx_timeout(ss_idx, 0x20, &[mode, thresh, thresh], 250)?;
            } else if let Ok(Some(ss_idx)) = self.query_feature_index(FEAT_SMARTSHIFT, 220) {
                self.hidpp_tx_timeout(ss_idx, 0x10, &[mode, thresh, thresh], 250)?;
            } else {
                bail!("Device does not expose HID++ SmartShift (0x2111/0x2110)");
            }
        }
        if patch.hires_scroll.is_some() || patch.scroll_inverted.is_some() {
            let w_idx = self
                .query_feature_index(FEAT_HIRES_WHEEL, 250)?
                .ok_or_else(|| anyhow::anyhow!("Device does not expose HID++ 0x2121 Hi-Res Wheel"))?;
            let cur = self
                .hidpp_tx_timeout(w_idx, 0x10, &[], 250)
                .map(|r| r[4])
                .unwrap_or(0x02);
            let mut flags = cur & 0x07;
            if let Some(hr) = patch.hires_scroll {
                if hr {
                    flags |= 0x02;
                } else {
                    flags &= !0x02;
                }
            }
            if let Some(inv) = patch.scroll_inverted {
                if inv {
                    flags |= 0x04;
                } else {
                    flags &= !0x04;
                }
            }
            self.hidpp_tx_timeout(w_idx, 0x20, &[flags], 250)?;
        }
        if let Some(host_idx) = patch.switch_host {
            let ch_idx = self
                .query_feature_index(FEAT_CHANGE_HOST, 250)?
                .ok_or_else(|| anyhow::anyhow!("Device does not expose HID++ 0x1814 Easy-Switch"))?;
            self.hidpp_tx_timeout(ch_idx, 0x10, &[host_idx], 250)?;
        }
        if let Some(lvl) = patch.sidetone_level {
            let st_idx = self
                .query_feature_index(FEAT_SIDETONE, 250)?
                .ok_or_else(|| anyhow::anyhow!("Headset does not expose HID++ 0x8310 Sidetone"))?;
            self.hidpp_tx_timeout(st_idx, 0x10, &[lvl.min(100)], 250)?;
        }
        if let Some(ref bands) = patch.eq_bands {
            let eq_idx = self
                .query_feature_index(FEAT_EQUALIZER, 250)?
                .ok_or_else(|| anyhow::anyhow!("Headset does not expose HID++ 0x8300 Equalizer"))?;
            let band_count = self
                .hidpp_tx_timeout(eq_idx, 0x00, &[], 250)
                .map(|r| (r[4] as usize).clamp(3, 10))
                .unwrap_or(5);
            let mut gains = vec![0u8; band_count];
            for (i, &db) in bands.iter().take(band_count).enumerate() {
                gains[i] = db.clamp(-12, 12) as u8;
            }
            // 0x8300 fn 0x30 = setBandGains. Try slot 0x02 (RAM + EEPROM), fallback to 0x00 (live RAM).
            let mut payload_eeprom = Vec::with_capacity(1 + gains.len());
            payload_eeprom.push(0x02u8);
            payload_eeprom.extend_from_slice(&gains);
            if self.hidpp_tx_timeout(eq_idx, 0x30, &payload_eeprom, 250).is_err() {
                let mut payload_ram = Vec::with_capacity(1 + gains.len());
                payload_ram.push(0x00u8);
                payload_ram.extend_from_slice(&gains);
                self.hidpp_tx_timeout(eq_idx, 0x30, &payload_ram, 250)?;
            }
        }
        if let Some((src_cid, dst_cid_opt)) = patch.button_remap {
            let rc_idx = self
                .query_feature_index(FEAT_REPROG_CONTROLS_V4, 220)?
                .ok_or_else(|| anyhow::anyhow!("Device does not expose HID++ 0x1B04 Programmable Controls"))?;
            self.feat_1b04_idx = Some(rc_idx);
            let [s_hi, s_lo] = src_cid.to_be_bytes();
            let [d_hi, d_lo] = dst_cid_opt.unwrap_or(0).to_be_bytes();
            let flags = 0x02;
            self.hidpp_tx_timeout(rc_idx, 0x30, &[s_hi, s_lo, flags, d_hi, d_lo], 250)?;
        }
        if let Some((cid, divert)) = patch.divert_cid {
            if divert {
                self.desired_diverts.insert(cid, (true, false));
            } else {
                self.desired_diverts.remove(&cid);
            }
            let rc_idx = match self.query_feature_index(FEAT_REPROG_CONTROLS_V4, 250) {
                Ok(Some(idx)) => idx,
                Ok(None) => {
                    anyhow::bail!("Device does not expose HID++ 0x1B04 Programmable Controls");
                }
                Err(e) => {
                    self.pending_wakeup_restore = true;
                    return Err(e);
                }
            };
            self.feat_1b04_idx = Some(rc_idx);
            let [c_hi, c_lo] = cid.to_be_bytes();
            // 0x03 = dvalid | divert; 0x02 = dvalid | !divert
            let flags = if divert { 0x03 } else { 0x02 };
            if let Err(e) = self.hidpp_tx_timeout(rc_idx, 0x30, &[c_hi, c_lo, flags, 0x00, 0x00], 250) {
                self.pending_wakeup_restore = true;
                return Err(e);
            }
        }
        if let Some((cid, divert, rawxy)) = patch.divert_cid_rawxy {
            if divert {
                self.desired_diverts.insert(cid, (true, rawxy));
            } else {
                self.desired_diverts.remove(&cid);
            }
            let rc_idx = match self.query_feature_index(FEAT_REPROG_CONTROLS_V4, 250) {
                Ok(Some(idx)) => idx,
                Ok(None) => {
                    anyhow::bail!("Device does not expose HID++ 0x1B04 Programmable Controls");
                }
                Err(e) => {
                    self.pending_wakeup_restore = true;
                    return Err(e);
                }
            };
            self.feat_1b04_idx = Some(rc_idx);
            let [c_hi, c_lo] = cid.to_be_bytes();
            let (primary_flags, fallback_flags) = match (divert, rawxy) {
                (true, true) => (0x33u8, None),
                (true, false) => (0x23u8, Some(0x03u8)),
                (false, _) => (0x22u8, Some(0x02u8)),
            };
            if let Err(e) = self.hidpp_tx_timeout(rc_idx, 0x30, &[c_hi, c_lo, primary_flags, 0x00, 0x00], 250) {
                if let Some(fb) = fallback_flags {
                    if let Err(e2) = self.hidpp_tx_timeout(rc_idx, 0x30, &[c_hi, c_lo, fb, 0x00, 0x00], 250) {
                        self.pending_wakeup_restore = true;
                        return Err(e2);
                    }
                } else {
                    self.pending_wakeup_restore = true;
                    return Err(e);
                }
            }
        }
        if patch.thumbwheel_divert.is_some() || patch.thumbwheel_inverted.is_some() {
            let prev = self.desired_thumbwheel.unwrap_or((false, false));
            self.desired_thumbwheel = Some((
                patch.thumbwheel_divert.unwrap_or(prev.0),
                patch.thumbwheel_inverted.unwrap_or(prev.1),
            ));
            let tw_idx = match self.query_feature_index(FEAT_THUMB_WHEEL, 250) {
                Ok(Some(idx)) => idx,
                Ok(None) => {
                    anyhow::bail!("Device does not expose HID++ 0x2150 Thumbwheel");
                }
                Err(e) => {
                    self.pending_wakeup_restore = true;
                    return Err(e);
                }
            };
            self.feat_2150_idx = Some(tw_idx);
            let (cur_mode, cur_flags) = self
                .hidpp_tx_timeout(tw_idx, 0x10, &[], 250)
                .map(|r| (r[4], r[5]))
                .unwrap_or((0, 0));
            let mode = match patch.thumbwheel_divert {
                Some(true) => 0x01u8,
                Some(false) => 0x00u8,
                None => cur_mode,
            };
            let mut flags = cur_flags;
            if let Some(inv) = patch.thumbwheel_inverted {
                if inv {
                    flags |= 0x01;
                } else {
                    flags &= !0x01;
                }
            }
            if let Err(e) = self.hidpp_tx_timeout(tw_idx, 0x20, &[mode, flags], 250) {
                self.pending_wakeup_restore = true;
                return Err(e);
            }
            self.desired_thumbwheel = Some((mode != 0, (flags & 0x01) != 0));
        }
        Ok(())
    }

    fn poll_diverted_cids(&mut self) -> Vec<u16> {
        self.poll_diverted_state()
            .into_iter()
            .filter_map(|(cid, pressed)| if pressed { Some(cid) } else { None })
            .collect()
    }

    fn poll_diverted_state(&mut self) -> Vec<(u16, bool)> {
        self.poll_diverted_input()
            .into_iter()
            .filter_map(|ev| match ev {
                rgb_core::DivertedInputEvent::Button { cid, pressed } => Some((cid, pressed)),
                _ => None,
            })
            .collect()
    }

    fn poll_diverted_input(&mut self) -> Vec<rgb_core::DivertedInputEvent> {
        let rc_idx = self.feat_1b04_idx;
        let tw_idx = self.feat_2150_idx;
        if rc_idx.is_none() && tw_idx.is_none() {
            return Vec::new();
        }
        let mut events = Vec::new();
        let mut buf = [0u8; HIDPP_LONG_LEN];
        for _ in 0..16 {
            match self.hid.read_report_timeout(&mut buf, 0) {
                Ok(n) if n >= 7 => {
                    let _ = self.handle_passive_report(&buf[..n]);
                    if buf[1] != self.dev_idx || (buf[3] & 0x0F) != 0x00 {
                        continue;
                    }
                    if rc_idx == Some(buf[2]) {
                        let fn_id = buf[3] >> 4;
                        if fn_id == 0x00 && n >= 12 {
                            let mut cur = Vec::with_capacity(4);
                            for chunk in buf[4..12].as_chunks::<2>().0 {
                                let cid = u16::from_be_bytes([chunk[0], chunk[1]]);
                                if cid == 0 {
                                    break;
                                }
                                cur.push(cid);
                            }
                            for &cid in &cur {
                                if !self.prev_diverted_cids.contains(&cid) {
                                    events.push(rgb_core::DivertedInputEvent::Button {
                                        cid,
                                        pressed: true,
                                    });
                                }
                            }
                            for &cid in &self.prev_diverted_cids {
                                if !cur.contains(&cid) {
                                    events.push(rgb_core::DivertedInputEvent::Button {
                                        cid,
                                        pressed: false,
                                    });
                                }
                            }
                            self.prev_diverted_cids = cur;
                        } else if fn_id == 0x01 && n >= 8 {
                            if let Some(ev) = decode_rawxy_event(&buf[..n]) {
                                events.push(ev);
                            }
                        }
                    } else if tw_idx == Some(buf[2]) && (buf[3] >> 4) == 0x00 && n >= 10 {
                        if let Some(ev) = decode_thumbwheel_event(&buf[..n]) {
                            events.push(ev);
                        }
                    }
                }
                _ => break,
            }
        }
        events
    }
}


impl LogitechDevice {
    fn get_mouse_tuning_internal(&mut self, force: bool) -> Option<rgb_core::MouseTuningInfo> {
        if !matches!(
            self.info.kind,
            DeviceKind::Mouse | DeviceKind::Keyboard | DeviceKind::Headset
        ) {
            return None;
        }
        if force || self.cached_tuning.is_none() {
            self.last_wake_fail = None;
            if self.dev_idx != 0xFF && !self.ensure_awake(true) {
                return self.cached_tuning.clone();
            }
            if !self.features_probed {
                self.init_features(true);
            }
        } else if self.is_wireless_inactive(45) {
            return self.cached_tuning.clone();
        }
        let mut info = rgb_core::MouseTuningInfo {
            dpi: None,
            dpi_min: 100,
            dpi_max: 16000,
            dpi_step: 50,
            polling_hz: None,
            supported_polling_hz: Vec::new(),
            smartshift_supported: false,
            smartshift_mode: None,
            smartshift_threshold: None,
            hires_scroll_supported: false,
            hires_scroll_enabled: false,
            scroll_inverted: false,
            host_count: 0,
            current_host: None,
            programmable_buttons: Vec::new(),
            sidetone_supported: false,
            sidetone_level: None,
            eq_supported: false,
            eq_bands: Vec::new(),
            thumbwheel_supported: false,
            thumbwheel_diverted: false,
            thumbwheel_inverted: false,
        };
        let mut any = false;

        if self.info.kind == DeviceKind::Mouse {
            if let Ok(Some(dpi_idx)) = self.query_feature_index(FEAT_ADJUSTABLE_DPI, 350) {
                if let Ok(resp) = self.hidpp_tx_timeout(dpi_idx, 0x20, &[0x00], 350) {
                    let cur = u16::from_be_bytes([resp[5], resp[6]]);
                    if cur > 0 {
                        info.dpi = Some(cur);
                        any = true;
                    }
                }
                if let Ok(list) = self.hidpp_tx_timeout(dpi_idx, 0x10, &[0x00], 350) {
                    let min_v = u16::from_be_bytes([list[5], list[6]]);
                    if min_v >= 50 {
                        info.dpi_min = min_v;
                    }
                    // Extended range encoding: 0xE000 | step in slot 1, max in slot 2
                    let w1 = u16::from_be_bytes([list[7], list[8]]);
                    let w2 = u16::from_be_bytes([list[9], list[10]]);
                    if (w1 & 0xE000) == 0xE000 && w2 >= info.dpi_min {
                        let step = (w1 & 0x1FFF).max(1);
                        info.dpi_step = step;
                        info.dpi_max = w2;
                    }
                }
            }

            if let Ok(Some(rr_idx)) = self
                .query_feature_index(FEAT_REPORT_RATE, 350)
                .or_else(|_| self.query_feature_index(FEAT_EXTENDED_REPORT_RATE, 350))
            {
                if let Ok(list) = self.hidpp_tx_timeout(rr_idx, 0x00, &[], 350) {
                    let rates = decode_report_rate_mask(list[4]);
                    if !rates.is_empty() {
                        info.supported_polling_hz = rates;
                        any = true;
                    }
                }
                if let Ok(cur) = self.hidpp_tx_timeout(rr_idx, 0x10, &[], 350) {
                    if let Some(hz) = interval_ms_to_hz(cur[4]) {
                        info.polling_hz = Some(hz);
                        any = true;
                    }
                }
            }

            // SmartShift Enhanced (0x2111, MX Master 3S) or Classic (0x2110)
            if let Ok(Some(ss_idx)) = self.query_feature_index(FEAT_SMARTSHIFT_ENHANCED, 350) {
                if let Ok(resp) = self.hidpp_tx_timeout(ss_idx, 0x10, &[], 350) {
                    info.smartshift_supported = true;
                    info.smartshift_mode = Some(resp[4]);
                    info.smartshift_threshold = Some(resp[5]);
                    any = true;
                }
            } else if let Ok(Some(ss_idx)) = self.query_feature_index(FEAT_SMARTSHIFT, 350) {
                if let Ok(resp) = self.hidpp_tx_timeout(ss_idx, 0x00, &[], 350) {
                    info.smartshift_supported = true;
                    info.smartshift_mode = Some(resp[4]);
                    info.smartshift_threshold = Some(resp[5]);
                    any = true;
                }
            }
        }

        // Hi-Res / Inverted Scroll Wheel (0x2121 — MX Master 3/3S/4, Anywhere, etc.)
        if let Ok(Some(w_idx)) = self.query_feature_index(FEAT_HIRES_WHEEL, 300) {
            if let Ok(resp) = self.hidpp_tx_timeout(w_idx, 0x10, &[], 300) {
                info.hires_scroll_supported = true;
                info.scroll_inverted = (resp[4] & 0x04) != 0;
                info.hires_scroll_enabled = (resp[4] & 0x02) != 0;
                any = true;
            }
        }

        // Easy-Switch Multi-Host Info (0x1815 / 0x1814)
        // 0x1815 fn 0x00 (getFeatureInfo): resp[4]=capMask, resp[5]=descriptorSize, resp[6]=numHosts, resp[7]=currentHost
        if let Ok(Some(h_idx)) = self.query_feature_index(FEAT_HOSTS_INFO, 300) {
            if let Ok(resp) = self.hidpp_tx_timeout(h_idx, 0x00, &[], 300) {
                if resp.len() >= 8 {
                    info.host_count = resp[6].min(6);
                    info.current_host = Some(resp[7]);
                    any = true;
                }
            }
        } else if let Ok(Some(ch_idx)) = self.query_feature_index(FEAT_CHANGE_HOST, 300) {
            if let Ok(resp) = self.hidpp_tx_timeout(ch_idx, 0x00, &[], 300) {
                info.host_count = resp[4].min(6);
                info.current_host = Some(resp[5]);
                any = true;
            }
        }

        // Programmable Controls V4 (0x1B04 — MX Master 3S, G903 Lightspeed, G915 TKL)
        // Do NOT send a 0xBB wake ping to wireless devices when querying tuning.
        let rc_idx_opt = self
            .query_feature_index(FEAT_REPROG_CONTROLS_V4, 350)
            .ok()
            .flatten();
        if let Some(rc_idx) = rc_idx_opt {
            self.feat_1b04_idx = Some(rc_idx);
            if let Ok(cnt_resp) = self.hidpp_tx_timeout(rc_idx, 0x00, &[], 350) {
                let count = cnt_resp[4].min(24) as usize;
                for i in 0..count {
                    if let Ok(info_resp) = self.hidpp_tx_timeout(rc_idx, 0x10, &[i as u8], 260) {
                        let cid = u16::from_be_bytes([info_resp[4], info_resp[5]]);
                        let flags = if info_resp.len() > 12 {
                            u16::from_le_bytes([info_resp[8], info_resp[12]])
                        } else {
                            info_resp[8] as u16
                        };
                        if cid == 0 {
                            continue;
                        }
                        // Only include reprogrammable or divertable controls (bit 4 or bit 5)
                        if (flags & 0x0030) != 0 || info.programmable_buttons.len() < 12 {
                            let (diverted, remapped_to_cid) = self
                                .hidpp_tx_timeout(rc_idx, 0x20, &[info_resp[4], info_resp[5]], 160)
                                .ok()
                                .map(|r| {
                                    let div = (r[6] & 0x01) != 0;
                                    let rm = u16::from_be_bytes([r[7], r[8]]);
                                    (div, (rm != 0 && rm != cid).then_some(rm))
                                })
                                .unwrap_or((false, None));
                            info.programmable_buttons.push(rgb_core::ProgrammableButtonInfo {
                                cid,
                                flags,
                                diverted,
                                remapped_to_cid,
                                rawxy_supported: (flags & 0x0100) != 0,
                            });
                            any = true;
                        }
                    }
                }
            }
        }

        // Left Thumbwheel (0x2150 — MX Master / 2S / 3 / 3S / 4)
        if let Ok(Some(tw_idx)) = self.query_feature_index(FEAT_THUMB_WHEEL, 300) {
            self.feat_2150_idx = Some(tw_idx);
            info.thumbwheel_supported = true;
            if let Ok(resp) = self.hidpp_tx_timeout(tw_idx, 0x10, &[], 260) {
                info.thumbwheel_diverted = resp[4] != 0;
                info.thumbwheel_inverted = (resp[5] & 0x01) != 0;
            }
            any = true;
        }

        // Headset Sidetone (0x8310) & Equalizer (0x8300 — PRO X Wireless, G733)
        if self.info.kind == DeviceKind::Headset {
            if let Ok(Some(st_idx)) = self.query_feature_index(FEAT_SIDETONE, 260) {
                info.sidetone_supported = true;
                if let Ok(resp) = self.hidpp_tx_timeout(st_idx, 0x00, &[], 260) {
                    info.sidetone_level = Some(resp[4].min(100));
                }
                any = true;
            }
            if let Ok(Some(eq_idx)) = self.query_feature_index(FEAT_EQUALIZER, 260) {
                info.eq_supported = true;
                let band_count = self
                    .hidpp_tx_timeout(eq_idx, 0x00, &[], 260)
                    .map(|r| (r[4] as usize).clamp(3, 10))
                    .unwrap_or(5);
                // 0x8300 fn 0x20 = getBandGains (fn 0x10 is getBandFrequencies).
                if let Ok(resp) = self.hidpp_tx_timeout(eq_idx, 0x20, &[0x00], 260) {
                    let mut bands = Vec::with_capacity(band_count);
                    for i in 0..band_count {
                        let raw = resp.get(5 + i).copied().unwrap_or(0) as i8;
                        bands.push(raw.clamp(-12, 12));
                    }
                    info.eq_bands = bands;
                }
                any = true;
            }
        }

        if self.id == "logitech-g903" && info.programmable_buttons.is_empty() {
            info.programmable_buttons = g903_default_programmable_buttons();
            any = true;
        }

        if any {
            self.cached_tuning = Some(info.clone());
            Some(info)
        } else {
            self.cached_tuning.clone()
        }
    }
}


fn should_skip_wake_cooldown(
    allow_wake: bool,
    last_wake_fail: Option<Instant>,
    cooldown: Duration,
) -> bool {
    !allow_wake && last_wake_fail.is_some_and(|t| t.elapsed() < cooldown)
}

fn decode_rawxy_event(buf: &[u8]) -> Option<rgb_core::DivertedInputEvent> {
    if buf.len() < 8 {
        return None;
    }
    let dx = i16::from_be_bytes([buf[4], buf[5]]);
    let dy = i16::from_be_bytes([buf[6], buf[7]]);
    Some(rgb_core::DivertedInputEvent::RawXy { dx, dy })
}

fn decode_thumbwheel_event(buf: &[u8]) -> Option<rgb_core::DivertedInputEvent> {
    if buf.len() < 10 {
        return None;
    }
    let rotation = i16::from_be_bytes([buf[4], buf[5]]);
    let status = buf[8];
    let flags = buf[9];
    Some(rgb_core::DivertedInputEvent::ThumbWheel {
        rotation,
        status,
        flags,
    })
}

pub fn decode_report_rate_mask(mask: u8) -> Vec<u16> {
    let mut out = Vec::new();
    for (bit, hz) in [(7, 125u16), (3, 250), (1, 500), (0, 1000)] {
        if (mask & (1 << bit)) != 0 {
            out.push(hz);
        }
    }
    out
}

pub fn interval_ms_to_hz(ms: u8) -> Option<u16> {
    match ms {
        1 => Some(1000),
        2 => Some(500),
        4 => Some(250),
        8 => Some(125),
        _ => None,
    }
}

pub fn hz_to_interval_ms(hz: u16) -> Option<u8> {
    match hz {
        1000 => Some(1),
        500 => Some(2),
        250 => Some(4),
        125 => Some(8),
        _ => None,
    }
}

/// Converts a single-cell Li-Po voltage (mV) into an approximate percentage (0..=100).
pub fn lipo_mv_to_percent(mv: u16) -> u8 {
    const CURVE: [(u16, u8); 11] = [
        (3500, 0),
        (3680, 10),
        (3740, 20),
        (3770, 30),
        (3790, 40),
        (3820, 50),
        (3870, 60),
        (3920, 70),
        (3980, 80),
        (4060, 90),
        (4180, 100),
    ];
    if mv <= CURVE[0].0 {
        return 0;
    }
    if mv >= CURVE[CURVE.len() - 1].0 {
        return 100;
    }
    for w in CURVE.windows(2) {
        let (v0, p0) = w[0];
        let (v1, p1) = w[1];
        if mv >= v0 && mv <= v1 {
            let num = (mv - v0) as u32 * (p1 - p0) as u32;
            let den = (v1 - v0) as u32;
            return p0 + ((num + den / 2) / den) as u8;
        }
    }
    100
}

pub fn decode_battery_response(feat_id: u16, resp: &[u8; HIDPP_LONG_LEN], wired: bool) -> RawBatteryInfo {
    match feat_id {
        FEAT_UNIFIED_BATTERY => {
            let pct = resp[4].min(100);
            let status = resp[6];
            let charging = matches!(status, 1 | 2 | 4);
            let full = status == 3;
            RawBatteryInfo {
                percent: Some(pct),
                voltage_mv: None,
                charging,
                full,
                wired,
                sleeping: false,
            }
        }
        FEAT_BATTERY_STATUS => {
            let pct = resp[4].min(100);
            let status = resp[6];
            let charging = status == 1;
            let full = status == 2;
            RawBatteryInfo {
                percent: Some(pct),
                voltage_mv: None,
                charging,
                full,
                wired,
                sleeping: false,
            }
        }
        FEAT_BATTERY_VOLTAGE => {
            let mv = u16::from_be_bytes([resp[4], resp[5]]);
            let flags = resp[6];
            let ext = (flags & 0x80) != 0;
            let code = flags & 0x07;
            let charging = ext && code == 0;
            let full = ext && code == 1;
            RawBatteryInfo {
                percent: Some(lipo_mv_to_percent(mv)),
                voltage_mv: Some(mv),
                charging,
                full,
                wired,
                sleeping: false,
            }
        }
        FEAT_ADC_MEASUREMENT => {
            let mv = u16::from_be_bytes([resp[4], resp[5]]);
            let status = resp[6];
            if mv == 0 || status == 0 {
                return RawBatteryInfo {
                    sleeping: true,
                    wired: false,
                    ..Default::default()
                };
            }
            let charging = status == 0x03;
            let full = status == 0x07;
            RawBatteryInfo {
                percent: Some(lipo_mv_to_percent(mv)),
                voltage_mv: Some(mv),
                charging,
                full,
                wired: false,
                sleeping: false,
            }
        }
        _ => RawBatteryInfo::default(),
    }
}

/// Non-intrusive standalone HID++ battery probe for non-RGB wireless Logitech devices
/// (e.g. G Pro X Superlight, PRO X Wireless Headset, MX Master, Bolt/Unifying receivers).
pub fn probe_hidpp_battery_standalone(
    info: &HidDeviceInfo,
    dev_idx: u8,
) -> Option<(String, DeviceKind, RawBatteryInfo)> {
    let usage_ok = info.usage_page == HIDPP_USAGE_PAGE || info.usage_page == 0xFF43;
    let out_len_ok = info.output_report_len == HIDPP_LONG_LEN as u16
        || info.output_report_len == 64;
    if info.vid != LOGITECH_VID || !usage_ok || !out_len_ok {
        return None;
    }
    let hid = HidDevice::open(info.clone()).ok()?;
    let mut probe = LogitechDevice {
        id: format!("logitech-bat-{:04x}-{:02x}", info.pid, dev_idx),
        info: DeviceInfo {
            id: String::new(),
            name: String::new(),
            brand: DeviceBrand::Logitech,
            kind: DeviceKind::Other,
            zones: Vec::new(),
            connected: true,
            note: None,
        },
        is_g915: false,
        hid,
        dev_idx,
        sw_seq: 0x08,
        feat_1d4b_idx: None,
        feat_1b04_idx: None,
        feat_2150_idx: None,
        prev_diverted_cids: Vec::new(),
        desired_diverts: std::collections::HashMap::new(),
        desired_thumbwheel: None,
        feat_4522_idx: None,
        feat_8040_idx: None,
        feat_8100_idx: None,
        rgb_feature_idx: None,
        rgb_feature_id: FEAT_RGB_EFFECTS,
        battery_feat: None,
        battery_probed: false,
        features_probed: false,
        host_initialized: false,
        wireless_sleeping: false,
        pending_wakeup_restore: false,
        last_ok: None,
        last_wake_fail: None,
        last_tx: None,
        last_idle_poll: Instant::now(),
        tx_err_count: 0,
        last_offloaded: None,
        pending_offload: None,
        last_battery_read: None,
        last_sent_color: None,
        cached_tuning: None,
    };
    let wired_bus = dev_idx == 0xFF;
    let wireless_dongle = is_wireless_headset_pid(info.pid);
    if !wired_bus && probe.is_wireless_inactive(45) {
        return None;
    }
    if !wired_bus && probe.hidpp_tx_timeout(0x00, 0x10, &[0x00, 0x00, 0xA5], 120).is_err() {
        return None;
    }
    let mut bat = probe.poll_battery()?;
    if wireless_dongle {
        bat.wired = false;
    }
    if bat.sleeping && bat.percent.is_none() {
        return None;
    }
    let name = probe
        .query_device_name()
        .or_else(|| info.product_string.clone())
        .unwrap_or_else(|| format!("Logitech Device ({:04X})", info.pid));
    let kind = guess_generic_logitech_kind(info.pid, Some(&name));
    Some((name, kind, bat))
}

fn is_wireless_headset_pid(pid: u16) -> bool {
    matches!(
        pid,
        0x0A5B | 0x0A87 | 0x0A8F | 0x0A9C | 0x0AB5 | 0x0ABA | 0x0AC4 | 0x0AD1 | 0x0AF7 | 0x0AFE | 0x0B07 | 0x0B0D | 0x0B19
    )
}

fn is_receiver_pid(pid: u16) -> bool {
    matches!(
        pid,
        0xC548 | 0xC52B | 0xC532 | 0xC534 | 0xC52F | 0xC52E | 0xC547 | 0xC54D | 0xC53F | 0xC53A
    )
}

fn guess_generic_logitech_kind(pid: u16, product: Option<&str>) -> DeviceKind {
    if is_wireless_headset_pid(pid) || pid == 0x0A89 {
        return DeviceKind::Headset;
    }
    if matches!(
        pid,
        0xB012
            | 0xB019
            | 0xB01A
            | 0xB01D
            | 0xB020
            | 0xB023
            | 0xB024
            | 0xB026
            | 0xB028
            | 0xB034
            | 0xB037
            | 0xC084
            | 0xC086
            | 0xC088
            | 0xC08B
            | 0xC08D
            | 0xC08F
            | 0xC090
            | 0xC092
            | 0xC094
            | 0xC099
            | 0xC09B
            | 0xC539
    ) {
        return DeviceKind::Mouse;
    }
    if matches!(
        pid,
        0xB366
            | 0xB35B
            | 0xB361
            | 0xB36F
            | 0xB371
            | 0xC336
            | 0xC33A
            | 0xC33C
            | 0xC33E
            | 0xC33F
            | 0xC342
            | 0xC343
            | 0xC34D
            | 0xC351
            | 0xC354
            | 0xC541
            | 0xC545
    ) {
        return DeviceKind::Keyboard;
    }
    let p = product.unwrap_or("").to_ascii_lowercase();
    if p.contains("g733")
        || p.contains("g933")
        || p.contains("g935")
        || p.contains("g633")
        || p.contains("g635")
        || p.contains("g535")
        || p.contains("g435")
        || p.contains("g735")
        || p.contains("headset")
        || (p.contains("pro x") && !p.contains("superlight") && !p.contains("tkl"))
        || p.contains("astro")
    {
        DeviceKind::Headset
    } else if p.contains("mouse")
        || p.contains("mx master")
        || p.contains("mx anywhere")
        || p.contains("mx ergo")
        || p.contains("vertical")
        || p.contains("lift")
        || p.contains("ergo")
        || p.contains("g502")
        || p.contains("g305")
        || p.contains("g703")
        || p.contains("g403")
        || p.contains("g203")
        || p.contains("pro wireless")
        || p.contains("superlight")
    {
        DeviceKind::Mouse
    } else if p.contains("keyboard")
        || p.contains("mx keys")
        || p.contains("mx mech")
        || p.contains("g815")
        || p.contains("g915")
        || p.contains("g512")
        || p.contains("g513")
        || p.contains("g413")
        || p.contains("g213")
        || p.contains("g515")
        || p.contains("g713")
        || p.contains("g715")
        || p.contains("pro x tkl")
    {
        DeviceKind::Keyboard
    } else {
        DeviceKind::Other
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PassiveReportOutcome {
    None,
    Sleep,
    Wakeup,
    Battery(RawBatteryInfo),
}

fn is_wireless_inactive_with_idle(
    dev_idx: u8,
    wireless_sleeping: bool,
    system_idle: Option<Duration>,
    idle_secs: u64,
) -> bool {
    dev_idx != 0xFF
        && (wireless_sleeping || system_idle.is_some_and(|d| d >= Duration::from_secs(idle_secs)))
}

fn classify_passive_report(
    buf: &[u8],
    dev_idx: u8,
    feat_1d4b_idx: Option<u8>,
    battery_feat: Option<(u16, u8)>,
    wired: bool,
) -> PassiveReportOutcome {
    if buf.len() < 5 {
        return PassiveReportOutcome::None;
    }
    // DJ 0x41 wireless connection notification (0x10/0x11/0x20 report):
    // bit 6 (0x40) of buf[4] is 1 on link drop/sleep, 0 on connect/wake.
    if buf[2] == 0x41 && (dev_idx == 0xFF || buf[1] == dev_idx) {
        if (buf[4] & 0x40) != 0 {
            return PassiveReportOutcome::Sleep;
        }
        return PassiveReportOutcome::Wakeup;
    }
    if buf[1] == dev_idx {
        if let Some(f1d4b) = feat_1d4b_idx {
            if buf[2] == f1d4b {
                // HID++ 0x1D4B Wireless Device Status: 0x00 = sleep/disconnect, != 0 = awake/reconnection.
                return if buf[4] == 0 {
                    PassiveReportOutcome::Sleep
                } else {
                    PassiveReportOutcome::Wakeup
                };
            }
        }
        if buf.len() >= 7 && buf[2] != 0xFF && buf[2] != 0x8F && (buf[3] & 0x0F) == 0x00 {
            if let Some((feat_id, feat_idx)) = battery_feat {
                if buf[2] == feat_idx
                    && matches!(
                        feat_id,
                        FEAT_UNIFIED_BATTERY
                            | FEAT_BATTERY_STATUS
                            | FEAT_BATTERY_VOLTAGE
                            | FEAT_ADC_MEASUREMENT
                    )
                {
                    let mut pkt = [0u8; HIDPP_LONG_LEN];
                    let n = buf.len().min(HIDPP_LONG_LEN);
                    pkt[..n].copy_from_slice(&buf[..n]);
                    return PassiveReportOutcome::Battery(decode_battery_response(feat_id, &pkt, wired));
                }
            }
        }
    }
    PassiveReportOutcome::None
}

fn update_pending_offload_when_inactive(
    pending_offload: &mut Option<(Effect, u8)>,
    last_offloaded: &mut Option<(Effect, u8)>,
    effect: &Effect,
    brightness: u8,
) -> bool {
    if build_offload_params(0x00, effect, brightness).is_some() {
        *pending_offload = Some((effect.clone(), brightness));
        *last_offloaded = None;
    } else {
        *pending_offload = None;
    }
    false
}

#[cfg(test)]
fn is_wireless_wakeup_packet(
    buf: &[u8],
    dev_idx: u8,
    feat_1d4b_idx: Option<u8>,
    _features_probed: bool,
) -> bool {
    matches!(
        classify_passive_report(buf, dev_idx, feat_1d4b_idx, None, false),
        PassiveReportOutcome::Wakeup
    )
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ")
}

/// Raw HID++ diagnostic & state verification for the G915 TKL.
pub fn diagnose_g915(hid_devices: &[HidDeviceInfo], color: RgbColor) -> Vec<String> {
    let mut out = Vec::new();
    let mut devs = discover(hid_devices);
    let Some(g915) = devs.iter_mut().find(|d| d.id() == "logitech-g915-tkl") else {
        out.push("G915 TKL not discovered".into());
        return out;
    };
    match g915.set_color(color) {
        Ok(()) => out.push(format!("G915 TKL set_color(#{:02X}{:02X}{:02X}) -> OK", color.r, color.g, color.b)),
        Err(e) => out.push(format!("G915 TKL set_color err: {e}")),
    }
    let _ = hex(&[]);
    out
}

fn g903_default_programmable_buttons() -> Vec<rgb_core::ProgrammableButtonInfo> {
    [0x0052u16, 0x0053, 0x0056, 0x005B, 0x005D, 0x00FD]
        .into_iter()
        .map(|cid| rgb_core::ProgrammableButtonInfo {
            cid,
            flags: 0x0030,
            diverted: false,
            remapped_to_cid: None,
            rawxy_supported: false,
        })
        .collect()
}

pub fn discover(hid_devices: &[HidDeviceInfo]) -> Vec<rgb_core::BoxedDevice> {
    let mut out: Vec<rgb_core::BoxedDevice> = Vec::new();
    let mut seen_ids = HashSet::new();

    // Select UsagePage 0xFF00, Usage 0x0002 (20-byte Long HID++ 0x11) across ALL Logitech devices.
    // Prefer wired USB PIDs over wireless receivers when a charging cable is connected.
    let mut candidates: Vec<&HidDeviceInfo> = hid_devices
        .iter()
        .filter(|d| {
            d.vid == LOGITECH_VID
                && (d.usage_page == HIDPP_USAGE_PAGE || d.usage_page == HIDPP_HEADSET_USAGE_PAGE)
                && d.output_report_len == HIDPP_LONG_LEN as u16
        })
        .collect();

    candidates.sort_by_key(|d| {
        let is_known = matches!(
            d.pid,
            PID_G903
                | PID_G903_WIRED
                | PID_G915
                | PID_G915_WIRED
                | PID_G915_TKL
                | PID_G915_TKL_WIRED
                | PID_G733
                | PID_PRO_X_WIRELESS
        );
        let is_wireless = matches!(d.pid, PID_G903 | PID_G915 | PID_G915_TKL);
        (!is_known, d.usage_page != HIDPP_USAGE_PAGE, d.usage != HIDPP_LONG_USAGE, is_wireless, d.pid)
    });

    for info in candidates {
        let known = match info.pid {
            PID_G915_WIRED => Some(("logitech-g915".to_string(), "Logitech G915".to_string(), DeviceKind::Keyboard, 109, true, 0xFF)),
            PID_G915 => Some(("logitech-g915".to_string(), "Logitech G915".to_string(), DeviceKind::Keyboard, 109, true, 0x01)),
            PID_G915_TKL_WIRED => Some(("logitech-g915-tkl".to_string(), "Logitech G915 TKL".to_string(), DeviceKind::Keyboard, 95, true, 0xFF)),
            PID_G915_TKL => Some(("logitech-g915-tkl".to_string(), "Logitech G915 TKL".to_string(), DeviceKind::Keyboard, 95, true, 0x01)),
            PID_G903_WIRED => Some(("logitech-g903".to_string(), "Logitech G903 Lightspeed".to_string(), DeviceKind::Mouse, 2, false, 0xFF)),
            PID_G903 => Some(("logitech-g903".to_string(), "Logitech G903 Lightspeed".to_string(), DeviceKind::Mouse, 2, false, 0x01)),
            PID_G733 => Some(("logitech-g733".to_string(), "Logitech G733 Gaming Headset".to_string(), DeviceKind::Headset, 2, false, 0xFF)),
            PID_PRO_X_WIRELESS => Some(("logitech-prox-wireless".to_string(), "Logitech PRO X Wireless Headset".to_string(), DeviceKind::Headset, 0, false, 0xFF)),
            _ => None,
        };

        let (id, name, kind, leds, is_g915, dev_idx, is_generic) = match known {
            Some((id, name, kind, leds, is_g915, dev_idx)) => {
                (id, name, kind, leds, is_g915, dev_idx, false)
            }
            None => {
                let fallback_name = match info.pid {
                    0xB366 => "Logitech MX Mechanical",
                    0xB361 => "Logitech MX Mechanical Mini",
                    0xB35B => "Logitech MX Keys",
                    0xB36F => "Logitech MX Keys S",
                    0xB01D => "Logitech MX Ergo",
                    0xB020 => "Logitech MX Vertical",
                    0xB026 => "Logitech Lift",
                    0xB012 => "Logitech MX Master",
                    0xB019 => "Logitech MX Master 2S",
                    0xB01A => "Logitech MX Anywhere 2S",
                    0xB037 => "Logitech MX Anywhere 3S",
                    0xB034 => "Logitech MX Master 3S",
                    0xB023 => "Logitech MX Master 3",
                    0xB024 => "Logitech MX Anywhere 3",
                    0xC08B => "Logitech G502 HERO",
                    0xC08D => "Logitech G502 Lightspeed",
                    0xC099 => "Logitech G502 X",
                    0xC088 => "Logitech G Pro Wireless",
                    0xC094 => "Logitech G Pro X Superlight",
                    0xC09B => "Logitech G Pro X Superlight 2",
                    0xC090 => "Logitech G703 Lightspeed",
                    0xC08F => "Logitech G403 HERO",
                    0xC084 => "Logitech G203 Prodigy",
                    0xC092 => "Logitech G203 Lightsync",
                    0xC33F => "Logitech G815",
                    0xC342 => "Logitech G512",
                    0xC33C => "Logitech G513",
                    0xC33A => "Logitech G413",
                    0xC336 => "Logitech G213",
                    0xC351 => "Logitech PRO X TKL",
                    0xC34D => "Logitech G715",
                    0xC354 => "Logitech G515",
                    0x0AC4 => "Logitech G535 Wireless",
                    0x0AD1 => "Logitech G435 Wireless",
                    0x0B07 => "Logitech G735 Wireless",
                    0x0B0D => "Logitech PRO X 2 Lightspeed",
                    0x0A87 => "Logitech G935 Wireless",
                    0x0A89 => "Logitech G635",
                    _ => "",
                };
                let resolved_name = info
                    .product_string
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| (!fallback_name.is_empty()).then(|| fallback_name.to_string()))
                    .unwrap_or_else(|| format!("Logitech Device (0x{:04X})", info.pid));
                (
                    format!("logitech-{:04x}", info.pid),
                    resolved_name,
                    guess_generic_logitech_kind(info.pid, info.product_string.as_deref()),
                    0,
                    false,
                    0x01,
                    true,
                )
            }
        };
        if !seen_ids.insert(id.clone()) {
            continue;
        }

        match HidDevice::open(info.clone()) {
            Ok(hid) => {
                let mut dev = LogitechDevice {
                    id: id.clone(),
                    info: DeviceInfo {
                        id: id.clone(),
                        name: name.clone(),
                        brand: DeviceBrand::Logitech,
                        kind,
                        zones: if leds > 0 {
                            vec![ZoneInfo {
                                id: "all".into(),
                                name: "All LEDs".into(),
                                led_count: leds,
                            }]
                        } else {
                            Vec::new()
                        },
                        connected: true,
                        note: Some(format!(
                            "HID++ 2.0 {:04X}:{:04X} UP=0x{:04X} U=0x{:04X} (20B, dev=0x{:02X})",
                            info.vid, info.pid, info.usage_page, info.usage, dev_idx
                        )),
                    },
                    is_g915,
                    hid,
                    dev_idx,
                    sw_seq: 0x08,
                    feat_1d4b_idx: None,
        feat_1b04_idx: None,
        feat_2150_idx: None,
        prev_diverted_cids: Vec::new(),
        desired_diverts: std::collections::HashMap::new(),
        desired_thumbwheel: None,
                    feat_4522_idx: None,
                    feat_8040_idx: None,
                    feat_8100_idx: None,
                    rgb_feature_idx: None,
                    rgb_feature_id: FEAT_RGB_EFFECTS,
                    battery_feat: None,
                    battery_probed: false,
                    features_probed: false,
                    host_initialized: false,
                    wireless_sleeping: false,
                    pending_wakeup_restore: false,
                    last_ok: None,
                    last_wake_fail: None,
                    last_tx: None,
                    last_idle_poll: Instant::now(),
                    tx_err_count: 0,
                    last_offloaded: None,
                    pending_offload: None,
                    last_battery_read: None,
                    last_sent_color: None,
                    cached_tuning: None,
                };
                if is_generic {
                    // For unknown Logitech PIDs & multi-slot receivers (Bolt 0xC548 / Unifying 0xC52B.. / Lightspeed 2nd-gen),
                    // probe each slot. Accept RGB devices (0x8070/0x8071) AND Non-RGB peripherals that
                    // expose tuning features (DPI 0x2201, SmartShift 0x2111/0x2110, Buttons 0x1B04).
                    let is_receiver = is_receiver_pid(info.pid);
                    let slots: &[u8] = if is_receiver {
                        &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06]
                    } else {
                        &[0xFF, 0x01, 0x00]
                    };
                    let mut pushed_any = false;
                    for &probe_idx in slots {
                        dev.dev_idx = probe_idx;
                        dev.features_probed = false;
                        dev.rgb_feature_idx = None;
                        dev.last_wake_fail = None;
                        dev.init_features(true);

                        let has_rgb = dev.rgb_feature_idx.is_some();
                        let has_dpi = !has_rgb
                            && matches!(dev.query_feature_index(FEAT_ADJUSTABLE_DPI, 250), Ok(Some(_)));
                        let has_ss = !has_rgb
                            && (matches!(dev.query_feature_index(FEAT_SMARTSHIFT_ENHANCED, 250), Ok(Some(_)))
                                || matches!(dev.query_feature_index(FEAT_SMARTSHIFT, 250), Ok(Some(_))));
                        let has_btns = !has_rgb
                            && matches!(dev.query_feature_index(FEAT_REPROG_CONTROLS_V4, 250), Ok(Some(_)));
                        let has_tw = !has_rgb
                            && matches!(dev.query_feature_index(FEAT_THUMB_WHEEL, 250), Ok(Some(_)));
                        let real_name = dev.query_device_name();
                        let has_bt_hidpp = !has_rgb
                            && info.usage_page == HIDPP_HEADSET_USAGE_PAGE
                            && (real_name.is_some()
                                || matches!(dev.query_feature_index(FEAT_SIDETONE, 220), Ok(Some(_)))
                                || matches!(dev.query_feature_index(FEAT_UNIFIED_BATTERY, 220), Ok(Some(_)))
                                || matches!(dev.query_feature_index(FEAT_BATTERY_STATUS, 220), Ok(Some(_)))
                                || matches!(dev.query_feature_index(FEAT_HOSTS_INFO, 220), Ok(Some(_))));

                        if !has_rgb && !has_dpi && !has_ss && !has_btns && !has_tw && !has_bt_hidpp {
                            continue;
                        }
                        if !has_rgb {
                            dev.info.zones.clear();
                        }

                        let slot_id = if is_receiver {
                            format!("logitech-{:04x}-{:02x}", info.pid, probe_idx)
                        } else {
                            format!("logitech-{:04x}", info.pid)
                        };
                        if !pushed_any && !seen_ids.contains(&slot_id) {
                            // First match on this HID handle reuses `dev`.
                        }
                        if seen_ids.contains(&slot_id) {
                            continue;
                        }
                        let mut slot_dev = match HidDevice::open(info.clone()) {
                            Ok(h2) => LogitechDevice {
                                id: slot_id.clone(),
                                info: DeviceInfo {
                                    id: slot_id.clone(),
                                    name: real_name
                                        .as_deref()
                                        .map(|n| {
                                            if n.to_ascii_lowercase().starts_with("logitech") {
                                                n.to_string()
                                            } else {
                                                format!("Logitech {n}")
                                            }
                                        })
                                        .unwrap_or_else(|| name.clone()),
                                    brand: DeviceBrand::Logitech,
                                    kind: if has_dpi || has_ss || has_tw {
                                        DeviceKind::Mouse
                                    } else {
                                        guess_generic_logitech_kind(
                                            info.pid,
                                            real_name.as_deref().or(info.product_string.as_deref()),
                                        )
                                    },
                                    zones: if has_rgb {
                                        vec![ZoneInfo {
                                            id: "all".into(),
                                            name: "All LEDs".into(),
                                            led_count: leds,
                                        }]
                                    } else {
                                        Vec::new()
                                    },
                                    connected: true,
                                    note: Some(if has_rgb {
                                        format!(
                                            "HID++ 2.0 {:04X}:{:04X} feat=0x{:04X} (auto, dev=0x{:02X})",
                                            info.vid, info.pid, dev.rgb_feature_id, probe_idx
                                        )
                                    } else {
                                        format!(
                                            "HID++ 2.0 {:04X}:{:04X} Non-RGB Peripheral (dev=0x{:02X})",
                                            info.vid, info.pid, probe_idx
                                        )
                                    }),
                                },
                                is_g915: false,
                                hid: h2,
                                dev_idx: probe_idx,
                                sw_seq: 0x08,
                                feat_1d4b_idx: None,
        feat_1b04_idx: None,
        feat_2150_idx: None,
        prev_diverted_cids: Vec::new(),
        desired_diverts: std::collections::HashMap::new(),
        desired_thumbwheel: None,
                                feat_4522_idx: None,
                                feat_8040_idx: None,
                                feat_8100_idx: None,
                                rgb_feature_idx: dev.rgb_feature_idx,
                                rgb_feature_id: dev.rgb_feature_id,
                                battery_feat: None,
                                battery_probed: false,
                                features_probed: true,
                                host_initialized: false,
                                wireless_sleeping: false,
                                pending_wakeup_restore: false,
                                last_ok: Some(Instant::now()),
                                last_wake_fail: None,
                                last_tx: None,
                                last_idle_poll: Instant::now(),
                                tx_err_count: 0,
                                last_offloaded: None,
                                pending_offload: None,
                                last_battery_read: None,
                                last_sent_color: None,
                                cached_tuning: None,
                            },
                            Err(_) => continue,
                        };
                        slot_dev.id = slot_id.clone();
                        seen_ids.insert(slot_id);
                        out.push(Box::new(slot_dev));
                        pushed_any = true;
                        if !is_receiver {
                            break;
                        }
                    }
                    if !pushed_any {
                        if matches!(
                            info.pid,
                            0xB012
                                | 0xB019
                                | 0xB01A
                                | 0xB01D
                                | 0xB020
                                | 0xB026
                                | 0xB366
                                | 0xB034
                                | 0xB037
                                | 0xB023
                                | 0xB024
                                | 0xB361
                                | 0xB35B
                                | 0xB36F
                                | 0xB371
                                | 0xB028
                        ) {
                            dev.info.zones.clear();
                            dev.dev_idx = 0xFF;
                            dev.info.note = Some(format!(
                                "HID++ 2.0 {:04X}:{:04X} Non-RGB Bluetooth Peripheral",
                                info.vid, info.pid
                            ));
                            seen_ids.insert(dev.id.clone());
                            out.push(Box::new(dev));
                        } else {
                            tracing::debug!(
                                "Skipping Logitech {:04X}:{:04X} (no HID++ RGB or tuning features)",
                                info.vid, info.pid
                            );
                        }
                    }
                    continue;
                } else {
                    dev.init_features(true);
                }
                out.push(Box::new(dev));
            }
            Err(e) => {
                tracing::warn!("Could not open {}: {}", name, e);
            }
        }
    }

    out
}

/// Build Logitech HID++ `0x8071` (`SendMode` func `0x10`) payload for hardware-offloaded effects.
/// Supports Breathing (`0x02`) and Color Cycle / Rainbow (`0x03`).
pub fn build_offload_params(zone: u8, effect: &Effect, brightness: u8) -> Option<[u8; 16]> {
    let mut params = [0u8; 16];
    params[0] = zone;
    params[12] = 0x01;
    let bri = brightness.min(100);
    match effect {
        Effect::Breathing { color, speed } => {
            let scaled = color.scale(bri);
            let period_ms = (3000.0 / speed.clamp(0.1, 5.0)).round().clamp(500.0, 10000.0) as u16;
            params[1] = 0x02;
            params[2] = scaled.r;
            params[3] = scaled.g;
            params[4] = scaled.b;
            params[5] = (period_ms >> 8) as u8;
            params[6] = (period_ms & 0xFF) as u8;
            params[7] = bri;
            Some(params)
        }
        Effect::Rainbow { speed } => {
            let period_ms = (6000.0 / speed.clamp(0.1, 5.0)).round().clamp(1000.0, 15000.0) as u16;
            params[1] = 0x03;
            params[7] = (period_ms >> 8) as u8;
            params[8] = (period_ms & 0xFF) as u8;
            params[9] = bri;
            Some(params)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offload_params_breathing_and_rainbow() {
        let b = build_offload_params(
            0x01,
            &Effect::Breathing {
                color: RgbColor::new(200, 100, 50),
                speed: 1.0,
            },
            50,
        )
        .expect("breathing params");
        assert_eq!(b[0], 0x01);
        assert_eq!(b[1], 0x02);
        assert_eq!(&b[2..5], &[100, 50, 25]);
        assert_eq!(u16::from_be_bytes([b[5], b[6]]), 3000);
        assert_eq!(b[7], 50);
        assert_eq!(b[12], 0x01);

        let r = build_offload_params(0x00, &Effect::Rainbow { speed: 2.0 }, 80).expect("rainbow params");
        assert_eq!(r[0], 0x00);
        assert_eq!(r[1], 0x03);
        assert_eq!(u16::from_be_bytes([r[7], r[8]]), 3000);
        assert_eq!(r[9], 80);
        assert_eq!(r[12], 0x01);

        assert!(build_offload_params(0x00, &Effect::Off, 100).is_none());
    }

    #[test]
    fn wireless_wakeup_filter_ignores_sleep_notifications() {
        // DJ 0x41 with link=0 (awake, bit 6 clear) vs link=1 (sleep/disconnect, bit 6 set)
        assert!(is_wireless_wakeup_packet(&[0x10, 0x01, 0x41, 0x04, 0x00, 0x00, 0x00], 0x01, Some(0x0B), true));
        assert!(!is_wireless_wakeup_packet(&[0x10, 0x01, 0x41, 0x04, 0x40, 0x00, 0x00], 0x01, Some(0x0B), true));
        // HID++ 0x1D4B status: 0x01 = reconnection, 0x00 = sleep/disconnect
        assert!(is_wireless_wakeup_packet(&[0x11, 0x01, 0x0B, 0x00, 0x01, 0x00, 0x00], 0x01, Some(0x0B), true));
        assert!(!is_wireless_wakeup_packet(&[0x11, 0x01, 0x0B, 0x00, 0x00, 0x00, 0x00], 0x01, Some(0x0B), true));
        // Regression test (RC5): !features_probed must NOT return true for arbitrary packets
        assert!(!is_wireless_wakeup_packet(&[0x11, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00], 0x01, None, false));
    }

    #[test]
    fn passive_report_handler_decodes_sleep_wake_and_battery() {
        // DJ 0x20/0x41 sleep vs wake
        assert_eq!(
            classify_passive_report(&[0x20, 0x01, 0x41, 0x04, 0x40, 0x00, 0x00], 0x01, Some(0x0B), None, false),
            PassiveReportOutcome::Sleep
        );
        assert_eq!(
            classify_passive_report(&[0x20, 0x01, 0x41, 0x04, 0x00, 0x00, 0x00], 0x01, Some(0x0B), None, false),
            PassiveReportOutcome::Wakeup
        );
        // Cross-slot DJ 0x41 (slot 2) ignored by slot 1
        assert_eq!(
            classify_passive_report(&[0x10, 0x02, 0x41, 0x04, 0x40, 0x00, 0x00], 0x01, Some(0x0B), None, false),
            PassiveReportOutcome::None
        );
        // 0x1D4B sleep vs wake
        assert_eq!(
            classify_passive_report(&[0x11, 0x01, 0x0B, 0x00, 0x00, 0x00, 0x00], 0x01, Some(0x0B), None, false),
            PassiveReportOutcome::Sleep
        );
        assert_eq!(
            classify_passive_report(&[0x11, 0x01, 0x0B, 0x00, 0x01, 0x00, 0x00], 0x01, Some(0x0B), None, false),
            PassiveReportOutcome::Wakeup
        );
        // Unsolicited 0x1004 battery notification (sw_id=0, feat_idx=0x07, 73% discharging)
        let outcome = classify_passive_report(
            &[0x11, 0x01, 0x07, 0x00, 73, 0x00, 0x00],
            0x01,
            Some(0x0B),
            Some((FEAT_UNIFIED_BATTERY, 0x07)),
            false,
        );
        match outcome {
            PassiveReportOutcome::Battery(bat) => {
                assert_eq!(bat.percent, Some(73));
                assert!(!bat.charging);
                assert!(!bat.sleeping);
            }
            other => panic!("expected Battery outcome, got {other:?}"),
        }
        // Solicited response (sw_id=0x08) must not be treated as passive notification
        assert_eq!(
            classify_passive_report(
                &[0x11, 0x01, 0x07, 0x18, 73, 0x00, 0x00],
                0x01,
                Some(0x0B),
                Some((FEAT_UNIFIED_BATTERY, 0x07)),
                false,
            ),
            PassiveReportOutcome::None
        );
        // Unsolicited 0x1000 battery status notification (sw_id=0, feat_idx=0x06, 65% charging)
        match classify_passive_report(
            &[0x11, 0x01, 0x06, 0x00, 65, 0x00, 0x01],
            0x01,
            Some(0x0B),
            Some((FEAT_BATTERY_STATUS, 0x06)),
            false,
        ) {
            PassiveReportOutcome::Battery(bat) => {
                assert_eq!(bat.percent, Some(65));
                assert!(bat.charging);
                assert!(!bat.sleeping);
            }
            other => panic!("expected 0x1000 Battery outcome, got {other:?}"),
        }
        // Unsolicited 0x1001 battery voltage notification (3956 mV, discharging)
        match classify_passive_report(
            &[0x11, 0x01, 0x05, 0x00, 0x0F, 0x74, 0x00],
            0x01,
            Some(0x0B),
            Some((FEAT_BATTERY_VOLTAGE, 0x05)),
            false,
        ) {
            PassiveReportOutcome::Battery(bat) => {
                assert_eq!(bat.voltage_mv, Some(3956));
                assert!(!bat.charging);
            }
            other => panic!("expected 0x1001 Battery outcome, got {other:?}"),
        }
    }

    #[test]
    fn wireless_sleep_thresholds_and_constants_match_spec() {
        assert_eq!(MIN_WIRELESS_BATTERY_POLL_SECS, 900);
        assert_eq!(WIRELESS_BG_MIN_INTERVAL_MS, 100);
        // Background RGB inactivity threshold (120s) vs poll_battery/get_mouse_tuning (45s)
        assert!(!is_wireless_inactive_with_idle(0x01, false, Some(Duration::from_secs(60)), 120));
        assert!(is_wireless_inactive_with_idle(0x01, false, Some(Duration::from_secs(120)), 120));
    }

    #[test]
    fn wireless_inactivity_checks_sleep_flag_and_idle_duration() {
        // Wired device (0xFF) is never wireless-inactive
        assert!(!is_wireless_inactive_with_idle(0xFF, true, Some(Duration::from_secs(600)), 45));
        // Wireless device sleeping -> inactive regardless of OS idle
        assert!(is_wireless_inactive_with_idle(0x01, true, Some(Duration::from_secs(0)), 45));
        // Wireless device awake, OS idle >= threshold -> inactive
        assert!(is_wireless_inactive_with_idle(0x01, false, Some(Duration::from_secs(45)), 45));
        assert!(!is_wireless_inactive_with_idle(0x01, false, Some(Duration::from_secs(44)), 45));
        assert!(!is_wireless_inactive_with_idle(0x01, false, None, 45));
    }

    #[test]
    fn r2_logitech_pids_and_receivers_classify_correctly() {
        assert!(is_receiver_pid(0xC547));
        assert!(is_receiver_pid(0xC54D));
        assert!(is_receiver_pid(0xC53F));
        assert!(is_receiver_pid(0xC53A));
        assert_eq!(guess_generic_logitech_kind(0xC541, None), DeviceKind::Keyboard);
        assert_eq!(guess_generic_logitech_kind(0xC33E, None), DeviceKind::Keyboard);
        assert_eq!(guess_generic_logitech_kind(0xC351, Some("Logitech PRO X TKL")), DeviceKind::Keyboard);
        assert_eq!(guess_generic_logitech_kind(0xC094, Some("G Pro X Superlight")), DeviceKind::Mouse);
        assert_eq!(guess_generic_logitech_kind(0xC08B, None), DeviceKind::Mouse);
        assert_eq!(guess_generic_logitech_kind(0xB020, None), DeviceKind::Mouse);
        assert_eq!(guess_generic_logitech_kind(0xB026, None), DeviceKind::Mouse);
        assert_eq!(guess_generic_logitech_kind(0x0B0D, Some("PRO X 2 Lightspeed")), DeviceKind::Headset);
        assert_eq!(guess_generic_logitech_kind(0x0AC4, None), DeviceKind::Headset);
        assert!(is_wireless_headset_pid(0x0B0D));
        assert!(!is_wireless_headset_pid(0x0A89));
        assert_eq!(guess_generic_logitech_kind(0x0A89, None), DeviceKind::Headset);
    }

    #[test]
    fn lipo_curve_and_battery_decoding() {
        assert_eq!(lipo_mv_to_percent(3400), 0);
        assert_eq!(lipo_mv_to_percent(3820), 50);
        assert_eq!(lipo_mv_to_percent(4200), 100);

        let mut resp = [0u8; HIDPP_LONG_LEN];
        resp[4] = 0x0F;
        resp[5] = 0x74; // 3956 mV (~76%)
        resp[6] = 0x80; // external power + charging (code 0)
        let b = decode_battery_response(FEAT_BATTERY_VOLTAGE, &resp, false);
        assert_eq!(b.voltage_mv, Some(3956));
        assert!(b.charging);
        assert!(!b.full);
        assert!(b.percent.unwrap() >= 70 && b.percent.unwrap() <= 80);

        let mut u = [0u8; HIDPP_LONG_LEN];
        u[4] = 88;
        u[6] = 0; // discharging
        let ub = decode_battery_response(FEAT_UNIFIED_BATTERY, &u, false);
        assert_eq!(ub.percent, Some(88));
        assert!(!ub.charging);

        let mut adc = [0u8; HIDPP_LONG_LEN];
        adc[4] = 0x0F;
        adc[5] = 0x22; // 3874 mV (~61%)
        adc[6] = 0x01; // discharging
        let ab = decode_battery_response(FEAT_ADC_MEASUREMENT, &adc, false);
        assert_eq!(ab.voltage_mv, Some(3874));
        assert_eq!(ab.percent, Some(61));
        assert!(!ab.charging);
        assert!(!ab.wired);
    }

    #[test]
    fn report_rate_mask_and_conversion() {
        assert_eq!(decode_report_rate_mask(0b1000_1011), vec![125, 250, 500, 1000]);
        assert_eq!(decode_report_rate_mask(0b0000_0011), vec![500, 1000]);
        assert_eq!(interval_ms_to_hz(1), Some(1000));
        assert_eq!(interval_ms_to_hz(8), Some(125));
        assert_eq!(hz_to_interval_ms(500), Some(2));
        assert_eq!(hz_to_interval_ms(250), Some(4));
        assert_eq!(hz_to_interval_ms(999), None);
    }

    #[test]
    fn headset_pids_classify_as_headset() {
        assert_eq!(
            guess_generic_logitech_kind(PID_G733, Some("G733 Gaming Headset")),
            DeviceKind::Headset
        );
        assert_eq!(
            guess_generic_logitech_kind(PID_PRO_X_WIRELESS, Some("PRO X Wireless Gaming Headset")),
            DeviceKind::Headset
        );
    }

    #[test]
    fn g903_default_buttons_include_standard_cids() {
        let btns = g903_default_programmable_buttons();
        assert!(btns.iter().any(|b| b.cid == 0x0053));
        assert!(btns.iter().any(|b| b.cid == 0x0056));
        assert!(btns.iter().any(|b| b.cid == 0x00FD));
    }

    #[test]
    fn pending_offload_tracks_sleeping_offload_and_clears_on_non_offloadable() {
        let mut pending: Option<(Effect, u8)> = None;
        let mut last_offloaded: Option<(Effect, u8)> = Some((Effect::Rainbow { speed: 1.0 }, 50));

        // Sleeping wireless device attempting Breathing records pending_offload and clears active offload
        let breathing = Effect::Breathing {
            color: RgbColor::new(10, 200, 30),
            speed: 1.5,
        };
        assert!(!update_pending_offload_when_inactive(
            &mut pending,
            &mut last_offloaded,
            &breathing,
            80
        ));
        assert_eq!(pending, Some((breathing, 80)));
        assert!(last_offloaded.is_none());

        // Non-offloadable effect (Wave / Off / Static) clears pending_offload
        assert!(!update_pending_offload_when_inactive(
            &mut pending,
            &mut last_offloaded,
            &Effect::Off,
            80
        ));
        assert!(pending.is_none());
    }

    #[test]
    fn rawxy_and_thumbwheel_decoders_work() {
        let raw_pkt = [0x11, 0x02, 0x09, 0x10, 0xFF, 0xEC, 0x00, 0x1E];
        assert_eq!(
            decode_rawxy_event(&raw_pkt),
            Some(rgb_core::DivertedInputEvent::RawXy { dx: -20, dy: 30 })
        );
        let tw_pkt = [0x11, 0x02, 0x0A, 0x00, 0x00, 0x10, 0x01, 0x02, 0x02, 0x02];
        assert_eq!(
            decode_thumbwheel_event(&tw_pkt),
            Some(rgb_core::DivertedInputEvent::ThumbWheel {
                rotation: 16,
                status: 2,
                flags: 2,
            })
        );
        let flags = u16::from_le_bytes([0x31, 0x01]);
        assert!((flags & 0x0030) != 0);
        assert!((flags & 0x0100) != 0);
        assert_eq!(guess_generic_logitech_kind(0xB012, None), DeviceKind::Mouse);
        assert_eq!(guess_generic_logitech_kind(0xB037, None), DeviceKind::Mouse);
    }

    #[test]
    fn allow_wake_bypasses_last_wake_fail_cooldown() {
        let recent_fail = Some(Instant::now());
        let cooldown = Duration::from_secs(10);
        assert!(should_skip_wake_cooldown(false, recent_fail, cooldown));
        assert!(!should_skip_wake_cooldown(true, recent_fail, cooldown));
        assert!(!should_skip_wake_cooldown(false, None, cooldown));
    }
}
