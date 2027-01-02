use anyhow::Result;
use rgb_core::{DeviceBrand, DeviceKind, RawBatteryInfo, RgbEngine};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MAX_BATTERY_HISTORY_SAMPLES: usize = 96;
const HISTORY_MIN_SPACING_SEC: u64 = 900; // 15 minutes
const STANDALONE_PROBE_COOLDOWN_SECS: u64 = 900; // 15 minutes

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatteryChargeState {
    Discharging,
    Charging,
    Full,
    Sleeping,
    Wired,
    Offline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryDeviceCard {
    pub id: String,
    pub name: String,
    pub brand: DeviceBrand,
    pub kind: DeviceKind,
    pub percent: Option<u8>,
    pub voltage_mv: Option<u16>,
    pub state: BatteryChargeState,
    pub connection: String,
    pub last_seen_epoch_sec: u64,
    #[serde(default)]
    pub history: Vec<(u64, u8)>,
    #[serde(default)]
    pub drain_pct_per_hr: Option<f32>,
    #[serde(default)]
    pub est_hours_left: Option<f32>,
    #[serde(default)]
    pub low_battery_alert: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryPluginConfig {
    #[serde(default)]
    pub installed: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_poll_interval")]
    pub poll_interval_sec: u32,
    #[serde(default = "default_low_threshold")]
    pub low_battery_threshold: u8,
    #[serde(default = "default_true")]
    pub notify_low_battery: bool,
    #[serde(default = "default_true")]
    pub show_in_tray_tooltip: bool,
    #[serde(default)]
    pub hide_wired_devices: bool,
    #[serde(default = "default_true")]
    pub smart_sleep_detection: bool,
}

fn default_true() -> bool {
    true
}

fn default_poll_interval() -> u32 {
    60
}

fn default_low_threshold() -> u8 {
    20
}

impl Default for BatteryPluginConfig {
    fn default() -> Self {
        Self {
            installed: false,
            enabled: true,
            poll_interval_sec: 60,
            low_battery_threshold: 20,
            notify_low_battery: true,
            show_in_tray_tooltip: true,
            hide_wired_devices: false,
            smart_sleep_detection: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryPluginConfigPatch {
    pub installed: Option<bool>,
    pub enabled: Option<bool>,
    pub poll_interval_sec: Option<u32>,
    pub low_battery_threshold: Option<u8>,
    pub notify_low_battery: Option<bool>,
    pub show_in_tray_tooltip: Option<bool>,
    pub hide_wired_devices: Option<bool>,
    pub smart_sleep_detection: Option<bool>,
}

impl BatteryPluginConfigPatch {
    pub fn apply_to(self, cfg: &mut BatteryPluginConfig) {
        if let Some(v) = self.installed {
            cfg.installed = v;
        }
        if let Some(v) = self.enabled {
            cfg.enabled = v;
        }
        if let Some(v) = self.poll_interval_sec {
            cfg.poll_interval_sec = v.clamp(15, 600);
        }
        if let Some(v) = self.low_battery_threshold {
            cfg.low_battery_threshold = v.clamp(5, 50);
        }
        if let Some(v) = self.notify_low_battery {
            cfg.notify_low_battery = v;
        }
        if let Some(v) = self.show_in_tray_tooltip {
            cfg.show_in_tray_tooltip = v;
        }
        if let Some(v) = self.hide_wired_devices {
            cfg.hide_wired_devices = v;
        }
        if let Some(v) = self.smart_sleep_detection {
            cfg.smart_sleep_detection = v;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryDashboardSnapshot {
    pub config: BatteryPluginConfig,
    pub devices: Vec<BatteryDeviceCard>,
    pub lowest_percent: Option<u8>,
    pub charging_count: usize,
    pub last_poll_epoch_sec: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct BatterySample {
    pub id: String,
    pub name: String,
    pub brand: DeviceBrand,
    pub kind: DeviceKind,
    pub connection: String,
    pub raw: RawBatteryInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryPluginState {
    #[serde(default)]
    pub config: BatteryPluginConfig,
    #[serde(default)]
    pub devices: Vec<BatteryDeviceCard>,
    #[serde(default)]
    pub last_poll_epoch_sec: Option<u64>,
}

pub fn now_epoch_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn clean_battery_display_name(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for suffix in [
        " Hands-Free AG Audio",
        " Hands-Free AG",
        " Hands-Free",
        " Avrcp Transport",
        " Stereo",
    ] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim().to_string();
        }
    }
    s
}

fn canonical_battery_name(raw: &str) -> String {
    let cleaned = clean_battery_display_name(raw).to_ascii_lowercase();
    let without_le = cleaned
        .strip_suffix(" le")
        .unwrap_or(&cleaned)
        .trim();
    let no_brand = without_le
        .strip_prefix("logitech ")
        .unwrap_or(without_le)
        .trim();
    match no_brand {
        "mx mchncl" | "mx mchncl mini" => "mx mechanical".to_string(),
        "mx ergo s" => "mx ergo".to_string(),
        other => other
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == ' ')
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn logitech_slot_key(id: &str) -> Option<String> {
    let low = id.to_ascii_lowercase();
    if low == "logitech-prox-wireless" || low.starts_with("logitech-bat-0aba-") {
        return Some("0aba".into());
    }
    if low == "logitech-g733" || low.starts_with("logitech-bat-0ab5-") {
        return Some("0ab5".into());
    }
    if low == "logitech-g915-tkl" || low.starts_with("logitech-bat-c545-") {
        return Some("c545".into());
    }
    if low == "logitech-g915" || low.starts_with("logitech-bat-c541-") {
        return Some("c541".into());
    }
    if low == "logitech-g903" || low.starts_with("logitech-bat-c539-") {
        return Some("c539".into());
    }
    let rest = low
        .strip_prefix("logitech-bat-")
        .or_else(|| low.strip_prefix("logitech-"))?;
    if rest.len() == 4 && rest.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(rest.to_string());
    }
    let (pid, slot) = rest.split_once('-')?;
    if pid.len() == 4
        && slot.len() == 2
        && pid.chars().all(|c| c.is_ascii_hexdigit())
        && slot.chars().all(|c| c.is_ascii_hexdigit())
    {
        let is_receiver_pid = matches!(
            pid,
            "c548" | "c52b" | "c532" | "c534" | "c52f" | "c52e" | "c547" | "c54d" | "c53f" | "c53a"
        );
        if is_receiver_pid {
            Some(format!("{pid}-{slot}"))
        } else {
            Some(pid.to_string())
        }
    } else {
        None
    }
}

#[derive(Default)]
struct StandaloneProbeGate {
    slot_cooldowns: HashMap<(u16, u8), Instant>,
    pid_cooldowns: HashMap<u16, Instant>,
    sleeping_pids: HashSet<u16>,
}

impl StandaloneProbeGate {
    fn sync_sleeping_cards(&mut self, devices: &[BatteryDeviceCard]) {
        self.sleeping_pids.clear();
        for card in devices {
            if card.brand != DeviceBrand::Logitech || card.state != BatteryChargeState::Sleeping {
                continue;
            }
            for pid in logitech_pids_from_device_id(&card.id) {
                if matches!(pid, 0xC545 | 0xC541 | 0xC539) {
                    self.sleeping_pids.insert(pid);
                }
            }
        }
    }

    fn should_skip_pid_at(&self, pid: u16, now: Instant) -> bool {
        if matches!(pid, 0xC545 | 0xC541 | 0xC539) && self.sleeping_pids.contains(&pid) {
            return true;
        }
        self.pid_cooldowns
            .get(&pid)
            .is_some_and(|t| now.saturating_duration_since(*t) < Duration::from_secs(STANDALONE_PROBE_COOLDOWN_SECS))
    }

    fn should_skip_slot_at(&self, pid: u16, dev_idx: u8, now: Instant) -> bool {
        self.should_skip_pid_at(pid, now)
            || self
                .slot_cooldowns
                .get(&(pid, dev_idx))
                .is_some_and(|t| now.saturating_duration_since(*t) < Duration::from_secs(STANDALONE_PROBE_COOLDOWN_SECS))
    }

    fn record_slot_result(&mut self, pid: u16, dev_idx: u8, active: bool, now: Instant) {
        if active {
            self.slot_cooldowns.remove(&(pid, dev_idx));
            self.pid_cooldowns.remove(&pid);
        } else {
            self.slot_cooldowns.insert((pid, dev_idx), now);
        }
    }

    fn record_pid_inactive(&mut self, pid: u16, any_active: bool, now: Instant) {
        if any_active {
            self.pid_cooldowns.remove(&pid);
        } else {
            self.pid_cooldowns.insert(pid, now);
        }
    }
}

fn standalone_probe_gate() -> &'static Mutex<StandaloneProbeGate> {
    static GATE: OnceLock<Mutex<StandaloneProbeGate>> = OnceLock::new();
    GATE.get_or_init(|| Mutex::new(StandaloneProbeGate::default()))
}

fn logitech_pids_from_device_id(id: &str) -> Vec<u16> {
    let low = id.to_ascii_lowercase();
    let mut pids = Vec::new();
    if low.contains("g915-tkl") {
        pids.extend([0xC545u16, 0xC343u16]);
    } else if low.contains("g915") {
        pids.extend([0xC545u16, 0xC343u16, 0xC541u16, 0xC33Eu16]);
    }
    if low.contains("g903") {
        pids.extend([0xC539u16, 0xC086u16]);
    }
    if low.contains("prox") {
        pids.extend([0x0ABAu16, 0x0B0Du16]);
    }
    if low.contains("g733") {
        pids.push(0x0AB5u16);
    }
    if let Some(rest) = low
        .strip_prefix("logitech-bat-")
        .or_else(|| low.strip_prefix("logitech-"))
    {
        let pid_hex = rest.split_once('-').map_or(rest, |(p, _)| p);
        if pid_hex.len() == 4 {
            if let Ok(pid) = u16::from_str_radix(pid_hex, 16) {
                if !pids.contains(&pid) {
                    pids.push(pid);
                }
            }
        }
    }
    pids
}

fn compute_skip_logi_targets(engine_ids: &[&str]) -> (HashSet<u16>, HashSet<(u16, u8)>) {
    let mut skip_pids = HashSet::new();
    let mut skip_slots = HashSet::new();
    for id in engine_ids {
        let low = id.to_ascii_lowercase();
        if low.contains("g915") {
            skip_pids.extend([0xC545u16, 0xC343u16, 0xC541u16, 0xC33Eu16]);
        }
        if low.contains("g903") {
            skip_pids.extend([0xC539u16, 0xC086u16]);
        }
        if low.contains("prox") {
            skip_pids.extend([0x0ABAu16, 0x0B0Du16]);
        }
        if low.contains("g733") {
            skip_pids.insert(0x0AB5u16);
        }
        if let Some(rest) = low.strip_prefix("logitech-") {
            if rest.len() == 4 {
                if let Ok(pid) = u16::from_str_radix(rest, 16) {
                    skip_pids.insert(pid);
                }
            } else if let Some((p, s)) = rest.split_once('-') {
                if p.len() == 4 && s.len() == 2 {
                    if let (Ok(pid), Ok(slot)) = (u16::from_str_radix(p, 16), u8::from_str_radix(s, 16)) {
                        skip_slots.insert((pid, slot));
                    }
                }
            }
        }
    }
    (skip_pids, skip_slots)
}

impl BatteryPluginState {
    pub fn load_or_default(path: &Path) -> Self {
        let mut s: Self = match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        };
        s.deduplicate_devices();
        let mut gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
        gate.sync_sleeping_cards(&s.devices);
        s
    }

    pub fn deduplicate_devices(&mut self) {
        // Normalize persisted Bluetooth profile suffixes first.
        for dev in &mut self.devices {
            dev.name = clean_battery_display_name(&dev.name);
        }
        let mut i = 0;
        while i < self.devices.len() {
            let cur_slot = logitech_slot_key(&self.devices[i].id);
            let cur_canon = canonical_battery_name(&self.devices[i].name);
            let dup_idx = (0..i).find(|&idx| {
                let slot_match = cur_slot.is_some()
                    && logitech_slot_key(&self.devices[idx].id).as_deref() == cur_slot.as_deref();
                let name_match = !cur_canon.is_empty()
                    && canonical_battery_name(&self.devices[idx].name) == cur_canon;
                slot_match || name_match
            });
            if let Some(j) = dup_idx {
                let i_is_bat = self.devices[i].id.starts_with("logitech-bat-")
                    || self.devices[i].id.starts_with("bt-audio-");
                let j_is_bat = self.devices[j].id.starts_with("logitech-bat-")
                    || self.devices[j].id.starts_with("bt-audio-");
                let remove_i = match (i_is_bat, j_is_bat) {
                    (true, false) => true,
                    (false, true) => false,
                    _ => match (self.devices[i].percent.is_some(), self.devices[j].percent.is_some()) {
                        (false, true) => true,
                        (true, false) => false,
                        _ => self.devices[i].last_seen_epoch_sec <= self.devices[j].last_seen_epoch_sec,
                    },
                };
                if remove_i {
                    self.devices.remove(i);
                } else {
                    self.devices.remove(j);
                }
                continue;
            }
            i += 1;
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let raw = serde_json::to_string_pretty(self)?;
        std::fs::write(path, raw)?;
        Ok(())
    }

    pub fn apply_samples(&mut self, samples: Vec<BatterySample>, now_sec: u64) {
        self.last_poll_epoch_sec = Some(now_sec);
        let mut seen_ids = HashSet::new();

        for sample in samples {
            if let Some(slot_key) = logitech_slot_key(&sample.id) {
                if let Some(pos) = self.devices.iter().position(|d| {
                    d.id != sample.id && logitech_slot_key(&d.id).as_deref() == Some(&slot_key)
                }) {
                    if sample.raw.percent.is_some() || self.devices[pos].percent.is_none() {
                        self.devices.remove(pos);
                    } else {
                        seen_ids.insert(self.devices[pos].id.clone());
                        continue;
                    }
                }
            }
            seen_ids.insert(sample.id.clone());
            let new_state = classify_state(&sample.raw, self.config.smart_sleep_detection);
            let existing = self.devices.iter_mut().find(|d| d.id == sample.id);

            match existing {
                Some(card) => {
                    let prev_state = card.state;
                    card.name = sample.name;
                    card.brand = sample.brand;
                    card.kind = sample.kind;
                    card.connection = sample.connection;
                    card.state = new_state;

                    if sample.raw.sleeping && self.config.smart_sleep_detection {
                        // Preserve last known % and voltage while sleeping
                        if let Some(pct) = sample.raw.percent {
                            card.percent = Some(pct);
                        }
                    } else {
                        if sample.raw.percent.is_some() {
                            card.percent = sample.raw.percent;
                        }
                        if sample.raw.voltage_mv.is_some() {
                            card.voltage_mv = sample.raw.voltage_mv;
                        }
                        card.last_seen_epoch_sec = now_sec;
                    }

                    if let Some(pct) = card.percent {
                        let should_push = match card.history.last() {
                            None => true,
                            Some(&(last_ts, _)) => {
                                prev_state != new_state
                                    || now_sec.saturating_sub(last_ts) >= HISTORY_MIN_SPACING_SEC
                            }
                        };
                        if should_push && !sample.raw.sleeping {
                            card.history.push((now_sec, pct));
                            if card.history.len() > MAX_BATTERY_HISTORY_SAMPLES {
                                let excess = card.history.len() - MAX_BATTERY_HISTORY_SAMPLES;
                                card.history.drain(0..excess);
                            }
                        }
                    }

                    recompute_drain_metrics(card, self.config.low_battery_threshold);
                }
                None => {
                    let mut history = Vec::new();
                    if let Some(pct) = sample.raw.percent {
                        history.push((now_sec, pct));
                    }
                    let mut card = BatteryDeviceCard {
                        id: sample.id,
                        name: sample.name,
                        brand: sample.brand,
                        kind: sample.kind,
                        percent: sample.raw.percent,
                        voltage_mv: sample.raw.voltage_mv,
                        state: new_state,
                        connection: sample.connection,
                        last_seen_epoch_sec: now_sec,
                        history,
                        drain_pct_per_hr: None,
                        est_hours_left: None,
                        low_battery_alert: false,
                    };
                    recompute_drain_metrics(&mut card, self.config.low_battery_threshold);
                    self.devices.push(card);
                }
            }
        }

        // Mark previously seen devices that weren't in this poll as Sleeping (if smart sleep) or Offline
        for card in &mut self.devices {
            if !seen_ids.contains(&card.id) {
                card.state = if self.config.smart_sleep_detection
                    && card.state != BatteryChargeState::Wired
                    && card.percent.is_some()
                {
                    BatteryChargeState::Sleeping
                } else {
                    BatteryChargeState::Offline
                };
                recompute_drain_metrics(card, self.config.low_battery_threshold);
            }
        }
        self.deduplicate_devices();
        let mut gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
        gate.sync_sleeping_cards(&self.devices);
    }

    pub fn snapshot(&self) -> BatteryDashboardSnapshot {
        let devices: Vec<BatteryDeviceCard> = self
            .devices
            .iter()
            .filter(|d| !(self.config.hide_wired_devices && d.state == BatteryChargeState::Wired))
            .cloned()
            .collect();

        let lowest_percent = devices
            .iter()
            .filter(|d| d.state != BatteryChargeState::Wired)
            .filter_map(|d| d.percent)
            .min();

        let charging_count = devices
            .iter()
            .filter(|d| matches!(d.state, BatteryChargeState::Charging | BatteryChargeState::Full))
            .count();

        BatteryDashboardSnapshot {
            config: self.config.clone(),
            devices,
            lowest_percent,
            charging_count,
            last_poll_epoch_sec: self.last_poll_epoch_sec,
        }
    }
}

fn classify_state(raw: &RawBatteryInfo, smart_sleep: bool) -> BatteryChargeState {
    if raw.sleeping && smart_sleep {
        BatteryChargeState::Sleeping
    } else if raw.full {
        BatteryChargeState::Full
    } else if raw.charging {
        BatteryChargeState::Charging
    } else if raw.wired {
        BatteryChargeState::Wired
    } else if raw.percent.is_none() {
        BatteryChargeState::Offline
    } else {
        BatteryChargeState::Discharging
    }
}

fn recompute_drain_metrics(card: &mut BatteryDeviceCard, threshold: u8) {
    card.low_battery_alert = matches!(
        card.state,
        BatteryChargeState::Discharging | BatteryChargeState::Sleeping
    ) && card.percent.is_some_and(|p| p <= threshold);

    if card.state != BatteryChargeState::Discharging || card.history.len() < 2 {
        card.drain_pct_per_hr = None;
        card.est_hours_left = None;
        return;
    }

    let (t_first, p_first) = card.history[0];
    let (t_last, p_last) = card.history[card.history.len() - 1];
    let dt_sec = t_last.saturating_sub(t_first);
    if dt_sec < 300 || p_first <= p_last {
        card.drain_pct_per_hr = None;
        card.est_hours_left = None;
        return;
    }

    let hours = dt_sec as f32 / 3600.0;
    let drain_per_hr = (p_first - p_last) as f32 / hours;
    if drain_per_hr > 0.05 {
        card.drain_pct_per_hr = Some((drain_per_hr * 10.0).round() / 10.0);
        let cur = card.percent.unwrap_or(p_last) as f32;
        card.est_hours_left = Some(((cur / drain_per_hr) * 10.0).round() / 10.0);
    } else {
        card.drain_pct_per_hr = None;
        card.est_hours_left = None;
    }
}

/// Polls battery state from `RgbEngine` devices first (avoiding duplicate HID handles on claimed
/// devices), then scans unclaimed Logitech HID++ wireless peripherals (mice, headsets, Bolt/Unifying).
pub fn collect_battery_samples(engine: &RgbEngine) -> Vec<BatterySample> {
    let mut samples = Vec::new();
    let mut claimed_ids = HashSet::new();

    for (info, raw) in engine.poll_device_batteries() {
        claimed_ids.insert(info.id.clone());
        let conn = if raw.wired {
            "USB Wired".to_string()
        } else if info.brand == DeviceBrand::Logitech {
            "Lightspeed 2.4GHz".to_string()
        } else {
            "Wireless".to_string()
        };
        samples.push(BatterySample {
            id: info.id,
            name: info.name,
            brand: info.brand,
            kind: info.kind,
            connection: conn,
            raw,
        });
    }

    // Standalone scan for non-RGB wireless Logitech devices (e.g. G Pro X Superlight, PRO X Headset, MX Master, Bolt/Unifying)
    let hid_devices = rgb_hid::enumerate_hid_devices();
    // Skip PIDs/slots already owned by RGB Logitech devices to never contend on the same HID handle
    let engine_devs = engine.snapshots();
    let engine_logi_ids: Vec<&str> = engine_devs
        .iter()
        .filter(|d| d.info.brand == DeviceBrand::Logitech)
        .map(|d| d.info.id.as_str())
        .collect();
    let (skip_logi_pids, skip_logi_slots) = compute_skip_logi_targets(&engine_logi_ids);
    let system_idle = rgb_core::win_os::system_idle_duration()
        .is_some_and(|d| d >= Duration::from_secs(45));

    let mut probed_ok_pids = HashSet::new();
    for info in &hid_devices {
        if system_idle {
            break;
        }
        let usage_ok = info.usage_page == 0xFF00 || info.usage_page == 0xFF43;
        let len_ok = info.output_report_len == 20 || info.output_report_len == 64;
        if info.vid != 0x046D
            || !usage_ok
            || !len_ok
            || skip_logi_pids.contains(&info.pid)
            || probed_ok_pids.contains(&info.pid)
        {
            continue;
        }
        let now = Instant::now();
        {
            let gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
            if gate.should_skip_pid_at(info.pid, now) {
                continue;
            }
        }
        // Probe wireless slot 1 (0x01), slot 2 (0x02), and direct/dongle (0xFF)
        let mut found_for_info = false;
        let mut any_active_for_info = false;
        for dev_idx in [0x01u8, 0x02u8, 0xFFu8] {
            if skip_logi_slots.contains(&(info.pid, dev_idx)) {
                continue;
            }
            {
                let gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
                if gate.should_skip_slot_at(info.pid, dev_idx, now) {
                    continue;
                }
            }
            if let Some((name, kind, raw)) = driver_logitech::probe_hidpp_battery_standalone(info, dev_idx) {
                let active = !raw.sleeping && raw.percent.is_some();
                if active {
                    any_active_for_info = true;
                }
                {
                    let mut gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
                    gate.record_slot_result(info.pid, dev_idx, active, now);
                }
                let id = format!("logitech-bat-{:04x}-{:02x}", info.pid, dev_idx);
                if claimed_ids.contains(&id) {
                    continue;
                }
                if let Some(slot_key) = logitech_slot_key(&id) {
                    if let Some(pos) = samples.iter().position(|s| {
                        logitech_slot_key(&s.id).as_deref() == Some(&slot_key)
                    }) {
                        if raw.percent.is_some() && samples[pos].raw.percent.is_none() {
                            let removed = samples.remove(pos);
                            claimed_ids.remove(&removed.id);
                        } else {
                            continue;
                        }
                    }
                }
                claimed_ids.insert(id.clone());
                found_for_info = true;
                let connection = if raw.wired {
                    "USB Wired".to_string()
                } else {
                    "HID++ Wireless".to_string()
                };
                samples.push(BatterySample {
                    id,
                    name,
                    brand: DeviceBrand::Logitech,
                    kind,
                    connection,
                    raw,
                });
            } else {
                let mut gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
                gate.record_slot_result(info.pid, dev_idx, false, now);
            }
        }
        {
            let mut gate = standalone_probe_gate().lock().unwrap_or_else(|e| e.into_inner());
            gate.record_pid_inactive(info.pid, any_active_for_info, now);
        }
        if found_for_info {
            probed_ok_pids.insert(info.pid);
        }
    }

    // Sony DualSense (0CE6/0DF2), DualShock 4 (05C4/09CC) & DualShock 3 (0268) pure-HID battery reader
    let mut seen_sony_pids = HashSet::new();
    for info in &hid_devices {
        if info.vid != 0x054C
            || !matches!(info.pid, 0x0CE6 | 0x0DF2 | 0x05C4 | 0x09CC | 0x0268)
            || seen_sony_pids.contains(&info.pid)
        {
            continue;
        }
        let probed = match info.pid {
            0x0CE6 | 0x0DF2 => probe_sony_hid_battery(info, decode_dualsense_battery),
            0x05C4 | 0x09CC => probe_sony_hid_battery(info, decode_dualshock4_battery),
            0x0268 => probe_sony_hid_battery(info, decode_dualshock3_battery),
            _ => None,
        };
        if let Some((connection, raw)) = probed {
            seen_sony_pids.insert(info.pid);
            let id = format!("sony-gamepad-{:04x}", info.pid);
            if claimed_ids.insert(id.clone()) {
                let default_name = match info.pid {
                    0x0DF2 => "DualSense Edge Controller",
                    0x0CE6 => "DualSense Wireless Controller",
                    0x05C4 | 0x09CC => "DualShock 4 Wireless Controller",
                    0x0268 => "DualShock 3 Controller",
                    _ => "PlayStation Controller",
                };
                let name = info
                    .product_string
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| default_name.to_string());
                samples.push(BatterySample {
                    id,
                    name,
                    brand: DeviceBrand::Sony,
                    kind: DeviceKind::Gamepad,
                    connection,
                    raw,
                });
            }
        }
    }

    // Windows XInput gamepads (Logitech F710 in XInput mode 046D:C21F & Xbox 360/One/Series X|S)
    for sample in poll_xinput_gamepads(&hid_devices) {
        if claimed_ids.insert(sample.id.clone()) {
            samples.push(sample);
        }
    }

    // Standard Windows Bluetooth audio headsets / peripherals (SetupAPI DEVPKEY_Bluetooth_Battery)
    let claimed_names: Vec<String> = samples
        .iter()
        .map(|s| s.name.to_ascii_lowercase())
        .collect();
    for sample in poll_windows_bluetooth_batteries(&claimed_names) {
        if claimed_ids.insert(sample.id.clone()) {
            samples.push(sample);
        }
    }

    samples
}

#[cfg(windows)]
fn poll_windows_bluetooth_batteries(claimed_names: &[String]) -> Vec<BatterySample> {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DevPropKey {
        fmtid: Guid,
        pid: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct SpDevInfoData {
        cb_size: u32,
        class_guid: Guid,
        dev_inst: u32,
        reserved: usize,
    }

    type LoadLibraryAFn = unsafe extern "system" fn(*const u8) -> *mut c_void;
    type GetProcAddressFn = unsafe extern "system" fn(*mut c_void, *const u8) -> *mut c_void;
    type SetupDiGetClassDevsWFn =
        unsafe extern "system" fn(*const Guid, *const u16, *mut c_void, u32) -> *mut c_void;
    type SetupDiEnumDeviceInfoFn =
        unsafe extern "system" fn(*mut c_void, u32, *mut SpDevInfoData) -> i32;
    type SetupDiGetDevicePropertyWFn = unsafe extern "system" fn(
        *mut c_void,
        *const SpDevInfoData,
        *const DevPropKey,
        *mut u32,
        *mut u8,
        u32,
        *mut u32,
        u32,
    ) -> i32;
    type SetupDiDestroyDeviceInfoListFn = unsafe extern "system" fn(*mut c_void) -> i32;

    extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    }
    let _ = (LoadLibraryA as LoadLibraryAFn, GetProcAddress as GetProcAddressFn);

    struct SetupApi {
        get_class_devs: SetupDiGetClassDevsWFn,
        enum_dev_info: SetupDiEnumDeviceInfoFn,
        get_dev_prop: SetupDiGetDevicePropertyWFn,
        destroy_list: SetupDiDestroyDeviceInfoListFn,
    }
    unsafe impl Send for SetupApi {}
    unsafe impl Sync for SetupApi {}

    static API: OnceLock<Option<SetupApi>> = OnceLock::new();
    let Some(api) = API.get_or_init(|| unsafe {
        let h = LoadLibraryA(c"setupapi.dll".as_ptr().cast());
        if h.is_null() {
            return None;
        }
        let p1 = GetProcAddress(h, c"SetupDiGetClassDevsW".as_ptr().cast());
        let p2 = GetProcAddress(h, c"SetupDiEnumDeviceInfo".as_ptr().cast());
        let p3 = GetProcAddress(h, c"SetupDiGetDevicePropertyW".as_ptr().cast());
        let p4 = GetProcAddress(h, c"SetupDiDestroyDeviceInfoList".as_ptr().cast());
        if p1.is_null() || p2.is_null() || p3.is_null() || p4.is_null() {
            return None;
        }
        Some(SetupApi {
            get_class_devs: std::mem::transmute::<*mut c_void, SetupDiGetClassDevsWFn>(p1),
            enum_dev_info: std::mem::transmute::<*mut c_void, SetupDiEnumDeviceInfoFn>(p2),
            get_dev_prop: std::mem::transmute::<*mut c_void, SetupDiGetDevicePropertyWFn>(p3),
            destroy_list: std::mem::transmute::<*mut c_void, SetupDiDestroyDeviceInfoListFn>(p4),
        })
    }) else {
        return Vec::new();
    };

    const DIGCF_PRESENT: u32 = 0x02;
    const DIGCF_ALLCLASSES: u32 = 0x04;
    // DEVPKEY_Bluetooth_Battery: {104EA319-6EE2-4701-BD47-8DDBF425BBE5}, pid=2
    const DEVPKEY_BT_BATTERY: DevPropKey = DevPropKey {
        fmtid: Guid {
            data1: 0x104EA319,
            data2: 0x6EE2,
            data3: 0x4701,
            data4: [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5],
        },
        pid: 2,
    };
    // DEVPKEY_Device_FriendlyName: {A45C254E-DF1C-4EFD-8020-67D146A850E0}, pid=14
    const DEVPKEY_FRIENDLY_NAME: DevPropKey = DevPropKey {
        fmtid: Guid {
            data1: 0xA45C254E,
            data2: 0xDF1C,
            data3: 0x4EFD,
            data4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
        },
        pid: 14,
    };
    // DEVPKEY_NAME: {B725F130-47EF-101A-A5F1-02608C9EEBAC}, pid=10
    const DEVPKEY_NAME: DevPropKey = DevPropKey {
        fmtid: Guid {
            data1: 0xB725F130,
            data2: 0x47EF,
            data3: 0x101A,
            data4: [0xA5, 0xF1, 0x02, 0x60, 0x8C, 0x9E, 0xEB, 0xAC],
        },
        pid: 10,
    };
    // DEVPKEY_Device_IsConnected: {83DA6326-97A6-4088-9453-A1923F573B29}, pid=15
    const DEVPKEY_IS_CONNECTED: DevPropKey = DevPropKey {
        fmtid: Guid {
            data1: 0x83DA6326,
            data2: 0x97A6,
            data3: 0x4088,
            data4: [0x94, 0x53, 0xA1, 0x92, 0x3F, 0x57, 0x3B, 0x29],
        },
        pid: 15,
    };

    let mut out = Vec::new();
    let mut seen_names = HashSet::new();
    unsafe {
        let hdev = (api.get_class_devs)(
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        );
        if hdev.is_null() || hdev as isize == -1 {
            return out;
        }
        let mut idx = 0u32;
        loop {
            let mut dev_data = SpDevInfoData {
                cb_size: std::mem::size_of::<SpDevInfoData>() as u32,
                class_guid: Guid { data1: 0, data2: 0, data3: 0, data4: [0; 8] },
                dev_inst: 0,
                reserved: 0,
            };
            if (api.enum_dev_info)(hdev, idx, &mut dev_data) == 0 {
                break;
            }
            idx += 1;

            let mut prop_type = 0u32;
            let mut pct_byte = [0u8; 4];
            let mut req_sz = 0u32;
            if (api.get_dev_prop)(
                hdev,
                &dev_data,
                &DEVPKEY_BT_BATTERY,
                &mut prop_type,
                pct_byte.as_mut_ptr(),
                pct_byte.len() as u32,
                &mut req_sz,
                0,
            ) == 0
            {
                continue;
            }
            let pct = pct_byte[0];
            if pct > 100 {
                continue;
            }

            // Skip paired-but-disconnected Bluetooth devices cached in Windows registry.
            let mut conn_type = 0u32;
            let mut conn_byte = [0u8; 4];
            let mut conn_sz = 0u32;
            if (api.get_dev_prop)(
                hdev,
                &dev_data,
                &DEVPKEY_IS_CONNECTED,
                &mut conn_type,
                conn_byte.as_mut_ptr(),
                conn_byte.len() as u32,
                &mut conn_sz,
                0,
            ) != 0
                && conn_byte[0] == 0
            {
                continue;
            }

            let mut name_buf = [0u8; 512];
            let mut name = None;
            for key in [&DEVPKEY_FRIENDLY_NAME, &DEVPKEY_NAME] {
                let mut nt = 0u32;
                let mut nsz = 0u32;
                if (api.get_dev_prop)(
                    hdev,
                    &dev_data,
                    key,
                    &mut nt,
                    name_buf.as_mut_ptr(),
                    name_buf.len() as u32,
                    &mut nsz,
                    0,
                ) != 0
                    && nsz >= 2
                {
                    let u16_slice: Vec<u16> = name_buf[..(nsz as usize).min(name_buf.len())]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|&c| u16::from_le_bytes(c))
                        .take_while(|&ch| ch != 0)
                        .collect();
                    let s = String::from_utf16_lossy(&u16_slice).trim().to_string();
                    if !s.is_empty() {
                        name = Some(s);
                        break;
                    }
                }
            }

            let raw_name = name.unwrap_or_else(|| format!("Bluetooth Audio ({idx})"));
            let clean_name = clean_battery_display_name(&raw_name);
            let low = canonical_battery_name(&clean_name);
            if claimed_names
                .iter()
                .map(|c| canonical_battery_name(c))
                .any(|c| !c.is_empty() && (c == low || c.contains(&low) || low.contains(c.as_str())))
                || !seen_names.insert(low.clone())
            {
                continue;
            }
            let slug: String = low
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            let brand = if low.contains("sony") || low.contains("wh-") || low.contains("wf-") {
                DeviceBrand::Sony
            } else if low.contains("logi") {
                DeviceBrand::Logitech
            } else if low.contains("razer") {
                DeviceBrand::Razer
            } else if low.contains("steelseries") || low.contains("arctis") {
                DeviceBrand::SteelSeries
            } else if low.contains("corsair") {
                DeviceBrand::Corsair
            } else {
                DeviceBrand::Bluetooth
            };
            out.push(BatterySample {
                id: format!("bt-audio-{}", slug.trim_matches('-')),
                name: clean_name,
                brand,
                kind: DeviceKind::Headset,
                connection: "Bluetooth".to_string(),
                raw: RawBatteryInfo {
                    percent: Some(pct),
                    voltage_mv: None,
                    charging: false,
                    full: pct >= 99,
                    wired: false,
                    sleeping: false,
                },
            });
        }
        (api.destroy_list)(hdev);
    }
    out
}

#[cfg(not(windows))]
fn poll_windows_bluetooth_batteries(_claimed_names: &[String]) -> Vec<BatterySample> {
    Vec::new()
}

#[cfg(windows)]
fn poll_xinput_gamepads(hid_devices: &[rgb_hid::HidDeviceInfo]) -> Vec<BatterySample> {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    #[repr(C)]
    #[derive(Default)]
    struct XInputGamepad {
        w_buttons: u16,
        b_left_trigger: u8,
        b_right_trigger: u8,
        s_thumb_lx: i16,
        s_thumb_ly: i16,
        s_thumb_rx: i16,
        s_thumb_ry: i16,
    }
    #[repr(C)]
    #[derive(Default)]
    struct XInputState {
        dw_packet_number: u32,
        gamepad: XInputGamepad,
    }
    #[repr(C)]
    #[derive(Default)]
    struct XInputBatteryInfo {
        battery_type: u8,
        battery_level: u8,
    }

    type FnGetState = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
    type FnGetBat = unsafe extern "system" fn(u32, u8, *mut XInputBatteryInfo) -> u32;

    struct XInputApi {
        get_state: FnGetState,
        get_bat: FnGetBat,
    }
    unsafe impl Send for XInputApi {}
    unsafe impl Sync for XInputApi {}

    extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    }

    static API: OnceLock<Option<XInputApi>> = OnceLock::new();
    let api = API.get_or_init(|| unsafe {
        let mut h = LoadLibraryA(c"xinput1_4.dll".as_ptr().cast());
        if h.is_null() {
            h = LoadLibraryA(c"xinput1_3.dll".as_ptr().cast());
        }
        if h.is_null() {
            return None;
        }
        let st_p = GetProcAddress(h, c"XInputGetState".as_ptr().cast());
        let bat_p = GetProcAddress(h, c"XInputGetBatteryInformation".as_ptr().cast());
        if st_p.is_null() || bat_p.is_null() {
            return None;
        }
        Some(XInputApi {
            get_state: std::mem::transmute::<*mut c_void, FnGetState>(st_p),
            get_bat: std::mem::transmute::<*mut c_void, FnGetBat>(bat_p),
        })
    });
    let Some(api) = api.as_ref() else {
        return Vec::new();
    };

    let has_f710 = hid_devices
        .iter()
        .any(|d| d.vid == 0x046D && d.pid == 0xC21F);
    let mut out = Vec::new();
    for slot in 0..4u32 {
        let mut state = XInputState::default();
        if unsafe { (api.get_state)(slot, &mut state) } != 0 {
            continue;
        }
        let mut bat = XInputBatteryInfo::default();
        if unsafe { (api.get_bat)(slot, 0, &mut bat) } != 0 {
            continue;
        }
        // 0 = BATTERY_TYPE_DISCONNECTED, 1 = WIRED, 2 = ALKALINE, 3 = NIMH, 0xFF = UNKNOWN
        if bat.battery_type == 0 {
            continue;
        }
        let wired = bat.battery_type == 1;
        let percent = if wired {
            100
        } else {
            match bat.battery_level {
                0 => 10,
                1 => 30,
                2 => 65,
                _ => 100,
            }
        };
        let (name, brand, id) = if has_f710 && slot == 0 {
            (
                "Logitech Wireless Gamepad F710".to_string(),
                DeviceBrand::Logitech,
                "xinput-f710-0".to_string(),
            )
        } else {
            (
                format!("Xbox Wireless Controller (Slot {})", slot + 1),
                DeviceBrand::Microsoft,
                format!("xinput-pad-{slot}"),
            )
        };
        out.push(BatterySample {
            id,
            name,
            brand,
            kind: DeviceKind::Gamepad,
            connection: if wired {
                "USB Wired".to_string()
            } else {
                "XInput Wireless".to_string()
            },
            raw: RawBatteryInfo {
                percent: Some(percent),
                voltage_mv: None,
                charging: false,
                full: percent >= 98,
                wired,
                sleeping: false,
            },
        });
    }
    out
}

#[cfg(not(windows))]
fn poll_xinput_gamepads(_hid_devices: &[rgb_hid::HidDeviceInfo]) -> Vec<BatterySample> {
    Vec::new()
}

/// Decodes Sony DualShock 4 USB (`0x01`, byte 30) or Bluetooth (`0x11`, byte 32) battery byte.
pub fn decode_dualshock4_battery(buf: &[u8]) -> Option<(String, RawBatteryInfo)> {
    let (bat_byte, is_bt) = match buf.first().copied()? {
        0x01 if buf.len() >= 31 => (buf[30], false),
        0x11 if buf.len() >= 33 => (buf[32], true),
        _ => return None,
    };
    let cable = (bat_byte & 0x10) != 0;
    let lvl = bat_byte & 0x0F;
    let percent = if cable {
        (lvl.saturating_mul(10)).min(100)
    } else {
        (lvl.saturating_mul(10).saturating_add(5)).min(100)
    };
    let full = percent >= 100 || (cable && lvl >= 10);
    let charging = cable && !full;
    let connection = if is_bt {
        "Bluetooth".to_string()
    } else if charging {
        "USB (Charging)".to_string()
    } else {
        "USB Wired".to_string()
    };
    Some((
        connection,
        RawBatteryInfo {
            percent: Some(percent),
            voltage_mv: None,
            charging,
            full,
            wired: cable && !is_bt,
            sleeping: false,
        },
    ))
}

/// Decodes Sony DualShock 3 HID input report (`0x01`, byte 30) battery byte.
pub fn decode_dualshock3_battery(buf: &[u8]) -> Option<(String, RawBatteryInfo)> {
    if buf.first().copied()? != 0x01 || buf.len() < 31 {
        return None;
    }
    let b = buf[30];
    let (percent, charging, full) = match b {
        0xEE => (80, true, false),
        0xEF => (100, false, true),
        0x05 => (100, false, true),
        0x04 => (75, false, false),
        0x03 => (50, false, false),
        0x02 => (25, false, false),
        0x01 => (10, false, false),
        _ => return None,
    };
    Some((
        if charging {
            "USB (Charging)".to_string()
        } else {
            "PlayStation HID".to_string()
        },
        RawBatteryInfo {
            percent: Some(percent),
            voltage_mv: None,
            charging,
            full,
            wired: charging,
            sleeping: false,
        },
    ))
}

/// Decodes Sony DualSense USB (`0x01`, byte 53) or Bluetooth (`0x31`, byte 54) battery byte.
pub fn decode_dualsense_battery(buf: &[u8]) -> Option<(String, RawBatteryInfo)> {
    let (bat_byte, is_bt) = match buf.first().copied()? {
        0x01 if buf.len() >= 54 => (buf[53], false),
        0x31 if buf.len() >= 55 => (buf[54], true),
        _ => return None,
    };
    let raw_level = bat_byte & 0x0F;
    let status = (bat_byte >> 4) & 0x0F;
    let charging = status == 0x01;
    let full = status == 0x02 || raw_level >= 10;
    let percent = if raw_level >= 10 {
        100
    } else {
        (raw_level.saturating_mul(10) + 5).min(100)
    };
    let connection = if is_bt {
        "Bluetooth".to_string()
    } else if charging {
        "USB (Charging)".to_string()
    } else {
        "USB Wired".to_string()
    };
    Some((
        connection,
        RawBatteryInfo {
            percent: Some(percent),
            voltage_mv: None,
            charging,
            full,
            wired: !is_bt,
            sleeping: false,
        },
    ))
}

fn probe_sony_hid_battery(
    info: &rgb_hid::HidDeviceInfo,
    decoder: fn(&[u8]) -> Option<(String, RawBatteryInfo)>,
) -> Option<(String, RawBatteryInfo)> {
    let dev = rgb_hid::HidDevice::open(info.clone()).ok()?;
    let mut buf = [0u8; 78];
    let n = dev.read_report_timeout(&mut buf, 180).ok()?;
    decoder(&buf[..n])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plugin_is_uninstalled() {
        let st = BatteryPluginState::default();
        assert!(!st.config.installed);
        assert!(st.devices.is_empty());
    }

    #[test]
    fn smart_sleep_preserves_last_known_percent() {
        let mut st = BatteryPluginState::default();
        st.apply_samples(
            vec![BatterySample {
                id: "g903".into(),
                name: "Logitech G903".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Mouse,
                connection: "Lightspeed 2.4GHz".into(),
                raw: RawBatteryInfo {
                    percent: Some(74),
                    voltage_mv: Some(3940),
                    charging: false,
                    full: false,
                    wired: false,
                    sleeping: false,
                },
            }],
            1000,
        );
        assert_eq!(st.devices[0].percent, Some(74));
        assert_eq!(st.devices[0].state, BatteryChargeState::Discharging);

        st.apply_samples(
            vec![BatterySample {
                id: "g903".into(),
                name: "Logitech G903".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Mouse,
                connection: "Lightspeed 2.4GHz".into(),
                raw: RawBatteryInfo {
                    percent: None,
                    voltage_mv: None,
                    charging: false,
                    full: false,
                    wired: false,
                    sleeping: true,
                },
            }],
            1900,
        );
        assert_eq!(st.devices[0].state, BatteryChargeState::Sleeping);
        assert_eq!(st.devices[0].percent, Some(74));
        assert_eq!(st.devices[0].history.len(), 1);
    }

    #[test]
    fn history_ring_buffer_caps_at_96_and_computes_drain() {
        let mut st = BatteryPluginState::default();
        for i in 0..120u64 {
            let pct = (100u64.saturating_sub(i / 2)) as u8;
            st.apply_samples(
                vec![BatterySample {
                    id: "g915".into(),
                    name: "G915 TKL".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Keyboard,
                    connection: "Lightspeed".into(),
                    raw: RawBatteryInfo {
                        percent: Some(pct),
                        voltage_mv: None,
                        charging: false,
                        full: false,
                        wired: false,
                        sleeping: false,
                    },
                }],
                10_000 + i * 1000,
            );
        }
        assert_eq!(st.devices[0].history.len(), MAX_BATTERY_HISTORY_SAMPLES);
        assert!(st.devices[0].drain_pct_per_hr.is_some());
        assert!(st.devices[0].est_hours_left.is_some());
    }

    #[test]
    fn dualsense_usb_and_bt_battery_decoding() {
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[53] = 0x16; // charging (1), raw level 6 -> 65%
        let (conn, info) = decode_dualsense_battery(&usb).unwrap();
        assert_eq!(conn, "USB (Charging)");
        assert_eq!(info.percent, Some(65));
        assert!(info.charging);
        assert!(info.wired);

        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[54] = 0x08; // discharging (0), raw level 8 -> 85%
        let (conn_bt, info_bt) = decode_dualsense_battery(&bt).unwrap();
        assert_eq!(conn_bt, "Bluetooth");
        assert_eq!(info_bt.percent, Some(85));
        assert!(!info_bt.charging);
        assert!(!info_bt.wired);
    }

    #[test]
    fn deduplicates_logitech_engine_and_bolt_ids_by_pid_slot() {
        let mut st = BatteryPluginState::default();
        st.apply_samples(
            vec![
                BatterySample {
                    id: "logitech-c548-02".into(),
                    name: "Logitech MX Master 3S".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Mouse,
                    connection: "Lightspeed 2.4GHz".into(),
                    raw: RawBatteryInfo {
                        percent: None,
                        voltage_mv: None,
                        charging: false,
                        full: false,
                        wired: false,
                        sleeping: false,
                    },
                },
                BatterySample {
                    id: "logitech-bat-c548-02".into(),
                    name: "MX Master 3S".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Mouse,
                    connection: "HID++ Wireless".into(),
                    raw: RawBatteryInfo {
                        percent: Some(85),
                        voltage_mv: Some(4020),
                        charging: false,
                        full: false,
                        wired: false,
                        sleeping: false,
                    },
                },
            ],
            5_000,
        );
        assert_eq!(st.devices.len(), 1);
        assert_eq!(st.devices[0].id, "logitech-bat-c548-02");
        assert_eq!(st.devices[0].percent, Some(85));
    }

    #[test]
    fn dualshock4_and_dualshock3_battery_decoding() {
        let mut ds4_usb = [0u8; 32];
        ds4_usb[0] = 0x01;
        ds4_usb[30] = 0x16; // cable + level 6 -> 60% charging
        let (c1, i1) = decode_dualshock4_battery(&ds4_usb).unwrap();
        assert_eq!(c1, "USB (Charging)");
        assert_eq!(i1.percent, Some(60));
        assert!(i1.charging);

        let mut ds4_bt = [0u8; 34];
        ds4_bt[0] = 0x11;
        ds4_bt[32] = 0x08; // bt + level 8 -> 85%
        let (c2, i2) = decode_dualshock4_battery(&ds4_bt).unwrap();
        assert_eq!(c2, "Bluetooth");
        assert_eq!(i2.percent, Some(85));
        assert!(!i2.charging);

        let mut ds3 = [0u8; 32];
        ds3[0] = 0x01;
        ds3[30] = 0x04;
        let (_, i3) = decode_dualshock3_battery(&ds3).unwrap();
        assert_eq!(i3.percent, Some(75));
    }

    #[test]
    fn deduplicates_prox_wireless_engine_and_standalone_bat_ids() {
        let mut st = BatteryPluginState::default();
        st.apply_samples(
            vec![BatterySample {
                id: "logitech-bat-0aba-ff".into(),
                name: "PRO X Wireless Gaming Headset".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Headset,
                connection: "HID++ Wireless".into(),
                raw: RawBatteryInfo {
                    percent: Some(62),
                    voltage_mv: Some(3879),
                    charging: false,
                    full: false,
                    wired: false,
                    sleeping: false,
                },
            }],
            1_000,
        );
        st.apply_samples(
            vec![BatterySample {
                id: "logitech-prox-wireless".into(),
                name: "Logitech PRO X Wireless Headset".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Headset,
                connection: "Lightspeed 2.4GHz".into(),
                raw: RawBatteryInfo {
                    percent: Some(62),
                    voltage_mv: Some(3880),
                    charging: false,
                    full: false,
                    wired: false,
                    sleeping: false,
                },
            }],
            1_060,
        );
        assert_eq!(st.devices.len(), 1);
        assert_eq!(st.devices[0].id, "logitech-prox-wireless");
        assert_eq!(st.devices[0].percent, Some(62));
    }

    #[test]
    fn deduplicates_thinkpad_bluetooth_and_short_ble_names() {
        let mut st = BatteryPluginState::default();
        st.apply_samples(
            vec![
                BatterySample {
                    id: "bt-audio-earfun-air-pro-4-hands-free-ag".into(),
                    name: "EarFun Air Pro 4+ Hands-Free AG".into(),
                    brand: DeviceBrand::Bluetooth,
                    kind: DeviceKind::Headset,
                    connection: "Bluetooth".into(),
                    raw: RawBatteryInfo {
                        percent: Some(100),
                        voltage_mv: None,
                        charging: false,
                        full: true,
                        wired: false,
                        sleeping: false,
                    },
                },
                BatterySample {
                    id: "bt-audio-earfun-air-pro-4".into(),
                    name: "EarFun Air Pro 4+".into(),
                    brand: DeviceBrand::Bluetooth,
                    kind: DeviceKind::Headset,
                    connection: "Bluetooth".into(),
                    raw: RawBatteryInfo {
                        percent: Some(100),
                        voltage_mv: None,
                        charging: false,
                        full: true,
                        wired: false,
                        sleeping: false,
                    },
                },
                BatterySample {
                    id: "logitech-mx-mechanical".into(),
                    name: "Logitech MX Mechanical".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Keyboard,
                    connection: "Bolt Wireless".into(),
                    raw: RawBatteryInfo {
                        percent: Some(75),
                        voltage_mv: None,
                        charging: false,
                        full: false,
                        wired: false,
                        sleeping: false,
                    },
                },
                BatterySample {
                    id: "bt-audio-mx-mchncl".into(),
                    name: "MX MCHNCL".into(),
                    brand: DeviceBrand::Bluetooth,
                    kind: DeviceKind::Keyboard,
                    connection: "Bluetooth".into(),
                    raw: RawBatteryInfo {
                        percent: Some(75),
                        voltage_mv: None,
                        charging: false,
                        full: false,
                        wired: false,
                        sleeping: false,
                    },
                },
            ],
            2_000,
        );
        assert_eq!(st.devices.len(), 2);
        assert!(st.devices.iter().any(|d| d.name == "EarFun Air Pro 4+"));
        assert!(st.devices.iter().any(|d| d.id == "logitech-mx-mechanical"));
    }

    #[test]
    fn logitech_slot_key_supports_new_receivers_and_g915() {
        assert_eq!(logitech_slot_key("logitech-c547-01").as_deref(), Some("c547-01"));
        assert_eq!(logitech_slot_key("logitech-bat-c54d-02").as_deref(), Some("c54d-02"));
        assert_eq!(logitech_slot_key("logitech-c53f-01").as_deref(), Some("c53f-01"));
        assert_eq!(logitech_slot_key("logitech-bat-c53a-01").as_deref(), Some("c53a-01"));
        assert_eq!(logitech_slot_key("logitech-g915").as_deref(), Some("c541"));
        assert_eq!(logitech_slot_key("logitech-bat-c541-01").as_deref(), Some("c541"));
        assert_eq!(logitech_slot_key("logitech-g915-tkl").as_deref(), Some("c545"));
        assert_eq!(logitech_slot_key("logitech-c548-01").as_deref(), Some("c548-01"));
        assert_eq!(logitech_slot_key("logitech-c094").as_deref(), Some("c094"));
        assert_eq!(logitech_slot_key("logitech-g733").as_deref(), Some("0ab5"));
    }

    #[test]
    fn skip_logi_targets_covers_g915_and_new_pids() {
        let (pids, slots) = compute_skip_logi_targets(&[
            "logitech-g915",
            "logitech-c547-01",
            "logitech-c094",
        ]);
        assert!(pids.contains(&0xC545));
        assert!(pids.contains(&0xC343));
        assert!(pids.contains(&0xC541));
        assert!(pids.contains(&0xC33E));
        assert!(pids.contains(&0xC094));
        assert!(slots.contains(&(0xC547, 0x01)));
    }

    #[test]
    fn standalone_probe_gate_enforces_900s_cooldown_and_sleeping_skip() {
        let mut gate = StandaloneProbeGate::default();
        let t0 = Instant::now();
        assert!(!gate.should_skip_slot_at(0xC547, 0x01, t0));

        // Sleeping or missing slot enters 900s cooldown
        gate.record_slot_result(0xC547, 0x01, false, t0);
        gate.record_pid_inactive(0xC547, false, t0);
        assert!(gate.should_skip_slot_at(0xC547, 0x01, t0 + Duration::from_secs(60)));
        assert!(gate.should_skip_pid_at(0xC547, t0 + Duration::from_secs(899)));
        assert!(!gate.should_skip_pid_at(0xC547, t0 + Duration::from_secs(900)));
        assert!(!gate.should_skip_slot_at(0xC547, 0x01, t0 + Duration::from_secs(900)));

        // Active result clears both slot and PID cooldowns immediately
        gate.record_slot_result(0xC547, 0x01, true, t0 + Duration::from_secs(10));
        gate.record_pid_inactive(0xC547, true, t0 + Duration::from_secs(10));
        assert!(!gate.should_skip_slot_at(0xC547, 0x01, t0 + Duration::from_secs(11)));
        assert!(!gate.should_skip_pid_at(0xC547, t0 + Duration::from_secs(11)));

        // Persisted Sleeping state skips 0xC545 / 0xC541 / 0xC539
        gate.sync_sleeping_cards(&[
            BatteryDeviceCard {
                id: "logitech-g915".into(),
                name: "Logitech G915".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Keyboard,
                percent: Some(60),
                voltage_mv: None,
                state: BatteryChargeState::Sleeping,
                connection: "Lightspeed 2.4GHz".into(),
                last_seen_epoch_sec: 1000,
                history: Vec::new(),
                drain_pct_per_hr: None,
                est_hours_left: None,
                low_battery_alert: false,
            },
            BatteryDeviceCard {
                id: "logitech-g903".into(),
                name: "Logitech G903".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Mouse,
                percent: Some(50),
                voltage_mv: None,
                state: BatteryChargeState::Sleeping,
                connection: "Lightspeed 2.4GHz".into(),
                last_seen_epoch_sec: 1000,
                history: Vec::new(),
                drain_pct_per_hr: None,
                est_hours_left: None,
                low_battery_alert: false,
            },
        ]);
        assert!(gate.should_skip_pid_at(0xC545, t0));
        assert!(gate.should_skip_pid_at(0xC541, t0));
        assert!(gate.should_skip_pid_at(0xC539, t0));
    }
}
