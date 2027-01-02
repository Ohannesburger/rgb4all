use crate::ambience::{smooth_ambience_color, ScreenSampler};
use crate::device::BoxedDevice;
use crate::lhm::{poll_lhm, LhmSnapshot};
use crate::types::{
    AppConfig, DeviceInfo, DeviceSnapshot, DeviceState, Effect, HistoryEntry, HotkeyBinding,
    MouseTuningInfo, MouseTuningPatch, PersistedState, ProcessRule, Profile, RawBatteryInfo,
    RgbColor, TrayIconStyle, UiMode,
};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{broadcast, Notify};

const MAX_HISTORY_ENTRIES: usize = 20;

#[inline]
fn lock_unpoisoned<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "event", content = "data")]
pub enum EngineEvent {
    StateUpdated,
}

struct ManagedDevice {
    device: BoxedDevice,
    state: DeviceState,
    last_color: RgbColor,
    offloaded: bool,
}

pub struct RgbEngine {
    devices: Mutex<Vec<ManagedDevice>>,
    config: Mutex<AppConfig>,
    active_profile: Mutex<Option<String>>,
    master_power: Mutex<bool>,
    lhm_snapshot: Mutex<LhmSnapshot>,
    history: Mutex<VecDeque<HistoryEntry>>,
    conflicts: Mutex<Vec<String>>,
    process_auto_switch_enabled: Mutex<bool>,
    global_hotkeys_enabled: Mutex<bool>,
    lock_screen_blackout_enabled: Mutex<bool>,
    fullscreen_polling_boost: Mutex<bool>,
    desktop_polling_hz: Mutex<u16>,
    fullscreen_polling_hz: Mutex<u16>,
    openrgb_sdk_enabled: Mutex<bool>,
    hardware_offload_enabled: Mutex<bool>,
    language: Mutex<Option<String>>,
    preferred_ui: Mutex<UiMode>,
    tray_icon_style: Mutex<TrayIconStyle>,
    state_path: Option<PathBuf>,
    notify: Arc<Notify>,
    events_tx: broadcast::Sender<EngineEvent>,
}

fn now_iso_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_iso(secs)
}

/// Howard Hinnant civil-from-days algorithm: zero external dependencies.
fn format_unix_iso(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let sod = secs % 86_400;
    let hour = sod / 3_600;
    let min = (sod % 3_600) / 60;
    let sec = sod % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z")
}

fn describe_effect(effect: &Effect) -> (&'static str, &'static str) {
    match effect {
        Effect::Off => ("Off", "Kapalı"),
        Effect::Static { .. } => ("Static", "Sabit"),
        Effect::Breathing { .. } => ("Breathing", "Nefes"),
        Effect::Rainbow { .. } => ("Rainbow", "Gökkuşağı"),
        Effect::Wave { .. } => ("Wave", "Dalga"),
        Effect::TempReactive { .. } => ("Temp Reactive", "Sıcaklık Reaktif"),
        Effect::ScreenAmbience { .. } => ("Screen Ambience", "Ekran Ambiyansı"),
        Effect::ColorPulse { .. } => ("Color Pulse", "Çift Renk Nabız"),
        Effect::SpectrumCycle { .. } => ("Spectrum Cycle", "Spektrum Döngü"),
        Effect::Cyberpunk { .. } => ("Cyberpunk", "Cyberpunk"),
        Effect::Aurora { .. } => ("Aurora", "Kuzey Işıkları"),
        Effect::Sunset { .. } => ("Sunset", "Gün Batımı"),
        Effect::Candle { .. } => ("Candle / Fire", "Mum / Ateş"),
        Effect::Strobe { .. } => ("Strobe", "Flaş (Strobe)"),
        Effect::Police { .. } => ("Police Siren", "Polis Sireni"),
    }
}

fn format_color_hex(c: RgbColor) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

impl RgbEngine {
    pub fn new(
        devices: Vec<BoxedDevice>,
        mut config: AppConfig,
        state_path: Option<PathBuf>,
    ) -> Arc<Self> {
        let persisted = state_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<PersistedState>(&raw).ok());

        if let Some(rules) = persisted.as_ref().and_then(|ps| ps.process_rules.clone()) {
            config.automation.process_rules = rules;
        }
        if let Some(hk) = persisted.as_ref().and_then(|ps| ps.hotkeys.clone()) {
            config.automation.hotkeys = hk;
        }

        let default_effect = config.default_effect.clone();
        let dev_count = devices.len();
        let managed = devices
            .into_iter()
            .map(|d| {
                let state = persisted
                    .as_ref()
                    .and_then(|ps| ps.devices.get(d.id()).cloned())
                    .unwrap_or_else(|| DeviceState {
                        enabled: true,
                        brightness: 100,
                        effect: default_effect.clone(),
                    });
                ManagedDevice {
                    device: d,
                    state,
                    last_color: RgbColor::BLACK,
                    offloaded: false,
                }
            })
            .collect();

        // Both process auto-switch and global hotkeys strictly default to false unless explicitly persisted/configured.
        let process_auto_switch = persisted
            .as_ref()
            .map(|ps| ps.process_auto_switch_enabled)
            .unwrap_or(config.automation.process_auto_switch_enabled);
        let global_hotkeys = persisted
            .as_ref()
            .map(|ps| ps.global_hotkeys_enabled)
            .unwrap_or(config.automation.global_hotkeys_enabled);
        let lock_blackout = persisted
            .as_ref()
            .map(|ps| ps.lock_screen_blackout_enabled)
            .unwrap_or(config.automation.lock_screen_blackout_enabled);
        let fullscreen_polling_boost = persisted
            .as_ref()
            .map(|ps| ps.fullscreen_polling_boost)
            .unwrap_or(config.automation.fullscreen_polling_boost);
        let desktop_polling_hz = persisted
            .as_ref()
            .map(|ps| ps.desktop_polling_hz)
            .filter(|&hz| hz > 0)
            .unwrap_or(config.automation.desktop_polling_hz.max(125));
        let fullscreen_polling_hz = persisted
            .as_ref()
            .map(|ps| ps.fullscreen_polling_hz)
            .filter(|&hz| hz > 0)
            .unwrap_or(config.automation.fullscreen_polling_hz.max(125));
        let openrgb_sdk_enabled = persisted
            .as_ref()
            .map(|ps| ps.openrgb_sdk_enabled)
            .unwrap_or(config.automation.openrgb_sdk_enabled);
        let hardware_offload = persisted
            .as_ref()
            .map(|ps| ps.hardware_offload)
            .unwrap_or(config.hardware_offload);
        let language = persisted.as_ref().and_then(|ps| ps.language.clone());
        let preferred_ui = persisted
            .as_ref()
            .map(|ps| ps.preferred_ui)
            .unwrap_or_default();
        let tray_icon_style = persisted
            .as_ref()
            .map(|ps| ps.tray_icon_style)
            .unwrap_or_default();

        let (events_tx, _) = broadcast::channel(64);
        let engine = Arc::new(Self {
            devices: Mutex::new(managed),
            config: Mutex::new(config),
            active_profile: Mutex::new(persisted.as_ref().and_then(|ps| ps.active_profile.clone())),
            master_power: Mutex::new(persisted.as_ref().map(|ps| ps.master_power).unwrap_or(true)),
            lhm_snapshot: Mutex::new(LhmSnapshot::default()),
            history: Mutex::new(VecDeque::with_capacity(MAX_HISTORY_ENTRIES)),
            conflicts: Mutex::new(Vec::new()),
            process_auto_switch_enabled: Mutex::new(process_auto_switch),
            global_hotkeys_enabled: Mutex::new(global_hotkeys),
            lock_screen_blackout_enabled: Mutex::new(lock_blackout),
            fullscreen_polling_boost: Mutex::new(fullscreen_polling_boost),
            desktop_polling_hz: Mutex::new(desktop_polling_hz),
            fullscreen_polling_hz: Mutex::new(fullscreen_polling_hz),
            openrgb_sdk_enabled: Mutex::new(openrgb_sdk_enabled),
            hardware_offload_enabled: Mutex::new(hardware_offload),
            language: Mutex::new(language),
            preferred_ui: Mutex::new(preferred_ui),
            tray_icon_style: Mutex::new(tray_icon_style),
            state_path,
            notify: Arc::new(Notify::new()),
            events_tx,
        });

        engine.apply_static_now(true);
        engine.record_history(
            "device",
            format!("Connected {dev_count} RGB device(s)"),
            format!("{dev_count} RGB cihaz bağlandı"),
        );
        engine
    }

    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.events_tx.subscribe()
    }

    pub fn record_history(
        &self,
        kind: &str,
        message_en: impl Into<String>,
        message_tr: impl Into<String>,
    ) {
        let mut hist = lock_unpoisoned(&self.history);
        hist.push_front(HistoryEntry {
            ts: now_iso_utc(),
            message_en: message_en.into(),
            message_tr: message_tr.into(),
            kind: kind.to_string(),
        });
        while hist.len() > MAX_HISTORY_ENTRIES {
            hist.pop_back();
        }
    }

    pub fn recent_history(&self, limit: usize) -> Vec<HistoryEntry> {
        let hist = lock_unpoisoned(&self.history);
        hist.iter().take(limit).cloned().collect()
    }

    pub fn conflicts(&self) -> Vec<String> {
        lock_unpoisoned(&self.conflicts).clone()
    }

    pub fn set_conflicts(&self, list: Vec<String>) {
        *lock_unpoisoned(&self.conflicts) = list;
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn process_auto_switch_enabled(&self) -> bool {
        *lock_unpoisoned(&self.process_auto_switch_enabled)
    }

    pub fn global_hotkeys_enabled(&self) -> bool {
        *lock_unpoisoned(&self.global_hotkeys_enabled)
    }

    pub fn lock_screen_blackout_enabled(&self) -> bool {
        *lock_unpoisoned(&self.lock_screen_blackout_enabled)
    }

    pub fn fullscreen_polling_boost_enabled(&self) -> bool {
        *lock_unpoisoned(&self.fullscreen_polling_boost)
    }

    pub fn desktop_polling_hz(&self) -> u16 {
        *lock_unpoisoned(&self.desktop_polling_hz)
    }

    pub fn fullscreen_polling_hz(&self) -> u16 {
        *lock_unpoisoned(&self.fullscreen_polling_hz)
    }

    pub fn openrgb_sdk_enabled(&self) -> bool {
        *lock_unpoisoned(&self.openrgb_sdk_enabled)
    }

    pub fn set_fullscreen_polling_config(
        &self,
        enabled: Option<bool>,
        desktop_hz: Option<u16>,
        fullscreen_hz: Option<u16>,
    ) {
        let mut changed = false;
        if let Some(v) = enabled {
            let mut g = lock_unpoisoned(&self.fullscreen_polling_boost);
            if *g != v {
                *g = v;
                changed = true;
            }
        }
        if let Some(hz) = desktop_hz.filter(|&h| matches!(h, 125 | 250 | 500 | 1000)) {
            let mut g = lock_unpoisoned(&self.desktop_polling_hz);
            if *g != hz {
                *g = hz;
                changed = true;
            }
        }
        if let Some(hz) = fullscreen_hz.filter(|&h| matches!(h, 125 | 250 | 500 | 1000)) {
            let mut g = lock_unpoisoned(&self.fullscreen_polling_hz);
            if *g != hz {
                *g = hz;
                changed = true;
            }
        }
        if changed {
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
    }

    pub fn set_openrgb_sdk_enabled(&self, enabled: bool) {
        let mut g = lock_unpoisoned(&self.openrgb_sdk_enabled);
        if *g != enabled {
            *g = enabled;
            drop(g);
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
    }

    pub fn hardware_offload_enabled(&self) -> bool {
        *lock_unpoisoned(&self.hardware_offload_enabled)
    }

    pub fn process_rules(&self) -> Vec<ProcessRule> {
        lock_unpoisoned(&self.config).automation.process_rules.clone()
    }

    pub fn hotkeys(&self) -> Vec<HotkeyBinding> {
        lock_unpoisoned(&self.config).automation.hotkeys.clone()
    }

    pub fn set_process_rules(&self, rules: Vec<ProcessRule>) {
        {
            let mut cfg = lock_unpoisoned(&self.config);
            cfg.automation.process_rules = rules;
        }
        self.persist_state();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn set_hotkeys(&self, hotkeys: Vec<HotkeyBinding>) {
        {
            let mut cfg = lock_unpoisoned(&self.config);
            cfg.automation.hotkeys = hotkeys;
        }
        self.persist_state();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn poll_device_batteries(&self) -> Vec<(DeviceInfo, RawBatteryInfo)> {
        let mut devs = lock_unpoisoned(&self.devices);
        devs.iter_mut()
            .filter_map(|d| {
                let info = d.device.info();
                d.device.poll_battery().map(|bat| (info, bat))
            })
            .collect()
    }

    pub fn language(&self) -> Option<String> {
        lock_unpoisoned(&self.language).clone()
    }

    pub fn preferred_ui(&self) -> UiMode {
        *lock_unpoisoned(&self.preferred_ui)
    }

    pub fn set_preferred_ui(&self, mode: UiMode) {
        let mut g = lock_unpoisoned(&self.preferred_ui);
        if *g != mode {
            *g = mode;
            drop(g);
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
    }

    pub fn tray_icon_style(&self) -> TrayIconStyle {
        *lock_unpoisoned(&self.tray_icon_style)
    }

    pub fn set_tray_icon_style(&self, style: TrayIconStyle) {
        let mut g = lock_unpoisoned(&self.tray_icon_style);
        if *g != style {
            *g = style;
            drop(g);
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
    }

    pub fn update_automation(
        &self,
        process_auto_switch: Option<bool>,
        global_hotkeys: Option<bool>,
        lock_blackout: Option<bool>,
        hardware_offload: Option<bool>,
        language: Option<String>,
    ) {
        let mut changed = false;
        let mut reapply = false;
        if let Some(v) = process_auto_switch {
            let mut g = lock_unpoisoned(&self.process_auto_switch_enabled);
            if *g != v {
                *g = v;
                drop(g);
                changed = true;
                self.record_history(
                    "automation",
                    if v {
                        "Process auto-switch enabled"
                    } else {
                        "Process auto-switch disabled"
                    },
                    if v {
                        "Otomatik süreç geçişi açıldı"
                    } else {
                        "Otomatik süreç geçişi kapatıldı"
                    },
                );
            }
        }
        if let Some(v) = global_hotkeys {
            let mut g = lock_unpoisoned(&self.global_hotkeys_enabled);
            if *g != v {
                *g = v;
                drop(g);
                changed = true;
                self.record_history(
                    "automation",
                    if v {
                        "Global hotkeys enabled"
                    } else {
                        "Global hotkeys disabled"
                    },
                    if v {
                        "Global kısayollar açıldı"
                    } else {
                        "Global kısayollar kapatıldı"
                    },
                );
            }
        }
        if let Some(v) = lock_blackout {
            let mut g = lock_unpoisoned(&self.lock_screen_blackout_enabled);
            if *g != v {
                *g = v;
                drop(g);
                changed = true;
                self.record_history(
                    "automation",
                    if v {
                        "Lock/sleep auto-blackout enabled"
                    } else {
                        "Lock/sleep auto-blackout disabled"
                    },
                    if v {
                        "Kilit/uyku karartma açıldı"
                    } else {
                        "Kilit/uyku karartma kapatıldı"
                    },
                );
            }
        }
        if let Some(v) = hardware_offload {
            let mut g = lock_unpoisoned(&self.hardware_offload_enabled);
            if *g != v {
                *g = v;
                drop(g);
                changed = true;
                reapply = true;
                self.record_history(
                    "automation",
                    if v {
                        "Hardware offload enabled (0% CPU/RF)"
                    } else {
                        "Hardware offload disabled (software frames)"
                    },
                    if v {
                        "Donanım içi efektler açıldı (%0 CPU/RF)"
                    } else {
                        "Donanım içi efektler kapatıldı (yazılım kareleri)"
                    },
                );
            }
        }
        if let Some(lang) = language {
            let normalized = lang.to_lowercase();
            if normalized == "en" || normalized == "tr" {
                let mut g = lock_unpoisoned(&self.language);
                if g.as_deref() != Some(normalized.as_str()) {
                    *g = Some(normalized);
                    changed = true;
                }
            }
        }
        if reapply {
            self.apply_static_now(true);
            self.notify.notify_one();
        }
        if changed {
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
    }

    pub fn replace_devices(&self, new_devices: Vec<BoxedDevice>) -> usize {
        let default_effect = lock_unpoisoned(&self.config).default_effect.clone();
        let persisted = self
            .state_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<PersistedState>(&raw).ok());

        let count = new_devices.len();
        {
            let mut guard = lock_unpoisoned(&self.devices);
            let prev_states: HashMap<String, DeviceState> = guard
                .iter()
                .map(|m| (m.device.id().to_string(), m.state.clone()))
                .collect();

            *guard = new_devices
                .into_iter()
                .map(|d| {
                    let id = d.id().to_string();
                    let state = prev_states
                        .get(&id)
                        .cloned()
                        .or_else(|| persisted.as_ref().and_then(|ps| ps.devices.get(&id).cloned()))
                        .unwrap_or_else(|| DeviceState {
                            enabled: true,
                            brightness: 100,
                            effect: default_effect.clone(),
                        });
                    ManagedDevice {
                        device: d,
                        state,
                        last_color: RgbColor::BLACK,
                        offloaded: false,
                    }
                })
                .collect();
        }
        self.apply_static_now(true);
        self.persist_state();
        self.record_history(
            "refresh",
            format!("Refreshed hardware: {count} device(s) connected"),
            format!("Donanım taraması yenilendi: {count} cihaz bağlı"),
        );
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
        count
    }

    pub fn snapshots(&self) -> Vec<DeviceSnapshot> {
        let guard = lock_unpoisoned(&self.devices);
        guard
            .iter()
            .map(|m| DeviceSnapshot {
                info: m.device.info(),
                state: m.state.clone(),
                current_color: m.last_color,
                offloaded: m.offloaded,
            })
            .collect()
    }

    pub fn profiles(&self) -> Vec<Profile> {
        lock_unpoisoned(&self.config).profiles.clone()
    }

    pub fn active_profile(&self) -> Option<String> {
        lock_unpoisoned(&self.active_profile).clone()
    }

    pub fn master_power(&self) -> bool {
        *lock_unpoisoned(&self.master_power)
    }

    pub fn lhm(&self) -> LhmSnapshot {
        lock_unpoisoned(&self.lhm_snapshot).clone()
    }

    pub fn update_lhm_snapshot(&self, snap: LhmSnapshot) {
        let mut cur = lock_unpoisoned(&self.lhm_snapshot);
        if snap.cpu_temp_c.is_some() {
            cur.cpu_temp_c = snap.cpu_temp_c;
        }
        if snap.gpu_temp_c.is_some() {
            cur.gpu_temp_c = snap.gpu_temp_c;
        }
    }

    pub fn update_lhm_fallback(&self, cpu_c: Option<f32>, gpu_c: Option<f32>) {
        self.update_native_telemetry(cpu_c, gpu_c, None, None, None, None, None, None, None);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_native_telemetry(
        &self,
        cpu_c: Option<f32>,
        gpu_c: Option<f32>,
        cpu_power_w: Option<f32>,
        gpu_power_w: Option<f32>,
        cpu_load_pct: Option<f32>,
        gpu_load_pct: Option<f32>,
        ram_used_pct: Option<f32>,
        cpu_clock_mhz: Option<f32>,
        cpu_core_voltage_v: Option<f32>,
    ) {
        let mut cur = lock_unpoisoned(&self.lhm_snapshot);
        if cur.cpu_temp_c.is_none() && cpu_c.is_some() {
            cur.cpu_temp_c = cpu_c;
        }
        if cur.gpu_temp_c.is_none() && gpu_c.is_some() {
            cur.gpu_temp_c = gpu_c;
        }
        if cpu_power_w.is_some() {
            cur.cpu_power_w = cpu_power_w;
        }
        if gpu_power_w.is_some() {
            cur.gpu_power_w = gpu_power_w;
        }
        if cpu_load_pct.is_some() {
            cur.cpu_load_pct = cpu_load_pct;
        }
        if gpu_load_pct.is_some() {
            cur.gpu_load_pct = gpu_load_pct;
        }
        if ram_used_pct.is_some() {
            cur.ram_used_pct = ram_used_pct;
        }
        if cpu_clock_mhz.is_some() {
            cur.cpu_clock_mhz = cpu_clock_mhz;
        }
        if cpu_core_voltage_v.is_some() {
            cur.cpu_core_voltage_v = cpu_core_voltage_v;
        }
    }

    pub fn lhm_url(&self) -> String {
        lock_unpoisoned(&self.config).server.lhm_url.clone()
    }

    pub async fn run_telemetry_loop(self: Arc<Self>) {
        let lhm_url = self.lhm_url();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap_or_default();
        let mut fail_streak = 0u32;
        loop {
            match poll_lhm(&client, &lhm_url).await {
                Some(snap) if snap.cpu_temp_c.is_some() || snap.gpu_temp_c.is_some() => {
                    fail_streak = 0;
                    self.update_lhm_snapshot(snap);
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
                _ => {
                    fail_streak = fail_streak.saturating_add(1);
                    let backoff = if fail_streak >= 3 { 15 } else { 5 };
                    tokio::time::sleep(Duration::from_secs(backoff)).await;
                }
            }
        }
    }

    pub fn set_master_power(&self, on: bool) {
        self.set_master_power_with_note(on, None, None);
    }

    pub fn get_mouse_tuning(&self, device_id: &str) -> Option<MouseTuningInfo> {
        let mut guard = lock_unpoisoned(&self.devices);
        let m = guard.iter_mut().find(|d| d.device.id() == device_id)?;
        m.device.get_mouse_tuning()
    }

    pub fn get_mouse_tuning_with_force(&self, device_id: &str, force: bool) -> Option<MouseTuningInfo> {
        let mut guard = lock_unpoisoned(&self.devices);
        let m = guard.iter_mut().find(|d| d.device.id() == device_id)?;
        m.device.get_mouse_tuning_force(force)
    }

    pub fn set_mouse_tuning_patch(
        &self,
        device_id: &str,
        patch: &MouseTuningPatch,
    ) -> anyhow::Result<Option<MouseTuningInfo>> {
        let mut guard = lock_unpoisoned(&self.devices);
        let Some(m) = guard.iter_mut().find(|d| d.device.id() == device_id) else {
            return Ok(None);
        };
        m.device.set_mouse_tuning_patch(patch)?;
        Ok(m.device.get_mouse_tuning())
    }

    pub fn poll_diverted_events(&self) -> Vec<(String, u16)> {
        let mut out = Vec::new();
        let mut guard = lock_unpoisoned(&self.devices);
        for m in guard.iter_mut() {
            let cids = m.device.poll_diverted_cids();
            for cid in cids {
                out.push((m.device.id().to_string(), cid));
            }
        }
        out
    }

    pub fn poll_diverted_state_events(&self) -> Vec<(String, u16, bool)> {
        let mut out = Vec::new();
        let mut guard = lock_unpoisoned(&self.devices);
        for m in guard.iter_mut() {
            let evs = m.device.poll_diverted_state();
            for (cid, pressed) in evs {
                out.push((m.device.id().to_string(), cid, pressed));
            }
        }
        out
    }

    pub fn poll_diverted_input_events(&self) -> Vec<(String, crate::DivertedInputEvent)> {
        let mut out = Vec::new();
        let mut guard = lock_unpoisoned(&self.devices);
        for m in guard.iter_mut() {
            let evs = m.device.poll_diverted_input();
            for ev in evs {
                out.push((m.device.id().to_string(), ev));
            }
        }
        out
    }

    pub fn apply_polling_rate_to_all(&self, target_hz: u16) -> usize {
        let mut applied = 0usize;
        let mut guard = lock_unpoisoned(&self.devices);
        for m in guard.iter_mut() {
            if m.device.is_wireless_sleeping() {
                continue;
            }
            if let Some(info) = m.device.get_mouse_tuning() {
                if !info.supported_polling_hz.is_empty() {
                    let chosen = info
                        .supported_polling_hz
                        .iter()
                        .copied()
                        .min_by_key(|hz| hz.abs_diff(target_hz))
                        .unwrap_or(target_hz);
                    if info.polling_hz != Some(chosen) {
                        let patch = MouseTuningPatch {
                            polling_hz: Some(chosen),
                            ..Default::default()
                        };
                        if m.device.set_mouse_tuning_patch(&patch).is_ok() {
                            applied += 1;
                        }
                    }
                }
            }
        }
        applied
    }

    pub fn set_device_direct_color(&self, device_id: &str, color: RgbColor) -> bool {
        let power_on = *lock_unpoisoned(&self.master_power);
        let mut guard = lock_unpoisoned(&self.devices);
        let Some(m) = guard.iter_mut().find(|d| d.device.id() == device_id) else {
            return false;
        };
        m.state.effect = Effect::Static { color };
        m.last_color = color;
        m.offloaded = false;
        if power_on && m.state.enabled {
            let scaled = RgbColor::new(
                ((color.r as u16 * m.state.brightness as u16) / 100) as u8,
                ((color.g as u16 * m.state.brightness as u16) / 100) as u8,
                ((color.b as u16 * m.state.brightness as u16) / 100) as u8,
            );
            let _ = m.device.set_color_immediate(scaled);
        }
        true
    }

    pub fn cycle_next_profile(&self) -> Option<String> {
        let next_name = {
            let cfg = lock_unpoisoned(&self.config);
            if cfg.profiles.is_empty() {
                return None;
            }
            let cur = lock_unpoisoned(&self.active_profile).clone();
            let idx = cur
                .as_deref()
                .and_then(|c| cfg.profiles.iter().position(|p| p.name == c))
                .map(|i| (i + 1) % cfg.profiles.len())
                .unwrap_or(0);
            cfg.profiles[idx].name.clone()
        };
        if self.apply_profile(&next_name) {
            Some(next_name)
        } else {
            None
        }
    }

    pub fn set_mouse_tuning(
        &self,
        device_id: &str,
        dpi: Option<u16>,
        polling_hz: Option<u16>,
    ) -> anyhow::Result<Option<MouseTuningInfo>> {
        self.set_mouse_tuning_patch(
            device_id,
            &MouseTuningPatch {
                dpi,
                polling_hz,
                ..Default::default()
            },
        )
    }

    pub fn set_master_power_with_note(
        &self,
        on: bool,
        note_en: Option<&str>,
        note_tr: Option<&str>,
    ) {
        *lock_unpoisoned(&self.master_power) = on;
        self.apply_static_now(true);
        self.persist_state();
        let en = note_en
            .map(str::to_string)
            .unwrap_or_else(|| if on { "Power turned ON" } else { "Power turned OFF (Blackout)" }.to_string());
        let tr = note_tr
            .map(str::to_string)
            .unwrap_or_else(|| if on { "Güç açıldı" } else { "Güç kapatıldı (Karartma)" }.to_string());
        self.record_history("power", en, tr);
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn set_all(&self, effect: Effect, brightness: Option<u8>) {
        let (eff_en, eff_tr) = describe_effect(&effect);
        let color_suffix = match &effect {
            Effect::Static { color }
            | Effect::Breathing { color, .. }
            | Effect::ColorPulse { color, .. }
            | Effect::Candle { color, .. }
            | Effect::Strobe { color, .. } => {
                format!(" {}", format_color_hex(*color))
            }
            _ => String::new(),
        };
        let bri_suffix = brightness.map(|b| format!(" ({b}%)")).unwrap_or_default();

        *lock_unpoisoned(&self.master_power) = !matches!(effect, Effect::Off);
        *lock_unpoisoned(&self.active_profile) = None;
        {
            let mut guard = lock_unpoisoned(&self.devices);
            for m in guard.iter_mut() {
                m.state.effect = effect.clone();
                if let Some(b) = brightness {
                    m.state.brightness = b.min(100);
                }
            }
        }
        self.apply_static_now(true);
        self.persist_state();
        self.record_history(
            "effect",
            format!("Applied {eff_en}{color_suffix}{bri_suffix} to all"),
            format!("Tüm cihazlara {eff_tr}{color_suffix}{bri_suffix} uygulandı"),
        );
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn set_global_brightness(&self, brightness: u8) {
        let bri = brightness.min(100);
        *lock_unpoisoned(&self.master_power) = true;
        {
            let mut guard = lock_unpoisoned(&self.devices);
            for m in guard.iter_mut() {
                m.state.brightness = bri;
            }
        }
        self.apply_static_now(true);
        self.persist_state();
        self.record_history(
            "effect",
            format!("Brightness set to {bri}%"),
            format!("Parlaklık %{bri} olarak ayarlandı"),
        );
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn smbus_safe_modes(&self) -> (bool, bool) {
        let cfg = lock_unpoisoned(&self.config);
        (cfg.drivers.corsair.safe_mode, cfg.drivers.amd.safe_mode)
    }

    pub fn set_smbus_safe_modes(&self, corsair: Option<bool>, amd: Option<bool>) -> AppConfig {
        let mut cfg = lock_unpoisoned(&self.config);
        if let Some(v) = corsair {
            cfg.drivers.corsair.safe_mode = v;
        }
        if let Some(v) = amd {
            cfg.drivers.amd.safe_mode = v;
        }
        cfg.clone()
    }

    pub fn set_device_state(&self, device_id: &str, state: DeviceState) -> bool {
        let mut dev_name: Option<String> = None;
        let (eff_en, eff_tr) = describe_effect(&state.effect);
        let color_suffix = match &state.effect {
            Effect::Static { color }
            | Effect::Breathing { color, .. }
            | Effect::ColorPulse { color, .. }
            | Effect::Candle { color, .. }
            | Effect::Strobe { color, .. } => {
                format!(" {}", format_color_hex(*color))
            }
            _ => String::new(),
        };
        let bri = state.brightness.min(100);
        let enabled = state.enabled;
        {
            let mut guard = lock_unpoisoned(&self.devices);
            for m in guard.iter_mut() {
                if m.device.id() == device_id {
                    dev_name = Some(m.device.info().name);
                    m.state = state;
                    m.state.brightness = bri;
                    break;
                }
            }
        }
        if let Some(name) = dev_name {
            *lock_unpoisoned(&self.active_profile) = None;
            self.apply_static_now(true);
            self.persist_state();
            if enabled {
                self.record_history(
                    "effect",
                    format!("{name}: {eff_en}{color_suffix} ({bri}%)"),
                    format!("{name}: {eff_tr}{color_suffix} ({bri}%)"),
                );
            } else {
                self.record_history(
                    "power",
                    format!("{name}: disabled"),
                    format!("{name}: kapatıldı"),
                );
            }
            self.notify.notify_one();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
            true
        } else {
            false
        }
    }

    pub fn apply_profile(&self, name: &str) -> bool {
        self.apply_profile_with_source(name, None, None)
    }

    pub fn apply_profile_with_source(
        &self,
        name: &str,
        src_en: Option<&str>,
        src_tr: Option<&str>,
    ) -> bool {
        let profile = {
            let cfg = lock_unpoisoned(&self.config);
            cfg.profiles
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .cloned()
        };
        let Some(p) = profile else {
            return false;
        };

        *lock_unpoisoned(&self.master_power) = !matches!(p.effect, Effect::Off);
        *lock_unpoisoned(&self.active_profile) = Some(p.name.clone());
        {
            let mut guard = lock_unpoisoned(&self.devices);
            for m in guard.iter_mut() {
                if let Some(ov) = p.overrides.get(m.device.id()) {
                    m.state = ov.clone();
                } else {
                    m.state.enabled = true;
                    m.state.brightness = p.brightness.min(100);
                    m.state.effect = p.effect.clone();
                }
            }
        }
        self.apply_static_now(true);
        self.persist_state();
        let en = match src_en {
            Some(s) => format!("Profile '{}' applied ({s})", p.name),
            None => format!("Profile '{}' applied", p.name),
        };
        let tr = match src_tr {
            Some(s) => format!("'{}' profili uygulandı ({s})", p.name),
            None => format!("'{}' profili uygulandı", p.name),
        };
        self.record_history("profile", en, tr);
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
        true
    }

    fn persist_state(&self) {
        let Some(ref path) = self.state_path else {
            return;
        };
        let master_power = *lock_unpoisoned(&self.master_power);
        let active_profile = lock_unpoisoned(&self.active_profile).clone();
        let process_auto_switch_enabled = *lock_unpoisoned(&self.process_auto_switch_enabled);
        let global_hotkeys_enabled = *lock_unpoisoned(&self.global_hotkeys_enabled);
        let lock_screen_blackout_enabled = *lock_unpoisoned(&self.lock_screen_blackout_enabled);
        let fullscreen_polling_boost = *lock_unpoisoned(&self.fullscreen_polling_boost);
        let desktop_polling_hz = *lock_unpoisoned(&self.desktop_polling_hz);
        let fullscreen_polling_hz = *lock_unpoisoned(&self.fullscreen_polling_hz);
        let openrgb_sdk_enabled = *lock_unpoisoned(&self.openrgb_sdk_enabled);
        let hardware_offload = *lock_unpoisoned(&self.hardware_offload_enabled);
        let language = lock_unpoisoned(&self.language).clone();
        let preferred_ui = *lock_unpoisoned(&self.preferred_ui);
        let tray_icon_style = *lock_unpoisoned(&self.tray_icon_style);
        let (process_rules, hotkeys) = {
            let cfg = lock_unpoisoned(&self.config);
            (
                cfg.automation.process_rules.clone(),
                cfg.automation.hotkeys.clone(),
            )
        };
        let devices = {
            let guard = lock_unpoisoned(&self.devices);
            guard
                .iter()
                .map(|m| (m.device.id().to_string(), m.state.clone()))
                .collect::<HashMap<_, _>>()
        };
        let snapshot = PersistedState {
            master_power,
            active_profile,
            devices,
            process_auto_switch_enabled,
            global_hotkeys_enabled,
            lock_screen_blackout_enabled,
            fullscreen_polling_boost,
            desktop_polling_hz,
            fullscreen_polling_hz,
            openrgb_sdk_enabled,
            hardware_offload,
            language,
            preferred_ui,
            tray_icon_style,
            process_rules: Some(process_rules),
            hotkeys: Some(hotkeys),
        };
        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() && std::fs::rename(&tmp, path).is_err() {
                let _ = std::fs::write(path, json);
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }

    pub fn upsert_profile(&self, profile: Profile) {
        let name = profile.name.clone();
        {
            let mut cfg = lock_unpoisoned(&self.config);
            if let Some(existing) = cfg
                .profiles
                .iter_mut()
                .find(|p| p.name.eq_ignore_ascii_case(&profile.name))
            {
                *existing = profile;
            } else {
                cfg.profiles.push(profile);
            }
        }
        self.record_history(
            "profile",
            format!("Saved profile '{name}'"),
            format!("'{name}' profili kaydedildi"),
        );
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn delete_profile(&self, name: &str) -> bool {
        let removed = {
            let mut cfg = lock_unpoisoned(&self.config);
            let before = cfg.profiles.len();
            cfg.profiles.retain(|p| !p.name.eq_ignore_ascii_case(name));
            cfg.profiles.len() < before
        };
        if removed {
            {
                let mut ap = lock_unpoisoned(&self.active_profile);
                if ap
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case(name))
                    .unwrap_or(false)
                {
                    *ap = None;
                }
            }
            self.record_history(
                "profile",
                format!("Deleted profile '{name}'"),
                format!("'{name}' profili silindi"),
            );
            self.persist_state();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
        removed
    }

    pub fn import_profiles(&self, profiles: Vec<Profile>) -> usize {
        let mut count = 0usize;
        {
            let mut cfg = lock_unpoisoned(&self.config);
            for p in profiles {
                if p.name.trim().is_empty() {
                    continue;
                }
                if let Some(existing) = cfg
                    .profiles
                    .iter_mut()
                    .find(|e| e.name.eq_ignore_ascii_case(&p.name))
                {
                    *existing = p;
                } else {
                    cfg.profiles.push(p);
                }
                count += 1;
            }
        }
        if count > 0 {
            self.record_history(
                "profile",
                format!("Imported {count} profile(s)"),
                format!("{count} profil içe aktarıldı"),
            );
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
        count
    }

    pub fn config(&self) -> AppConfig {
        lock_unpoisoned(&self.config).clone()
    }

    pub fn save_config(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let cfg = lock_unpoisoned(&self.config);
        cfg.save(path)
    }

    fn apply_static_now(&self, force: bool) {
        let power = *lock_unpoisoned(&self.master_power);
        let hw_offload = *lock_unpoisoned(&self.hardware_offload_enabled);
        let lhm = lock_unpoisoned(&self.lhm_snapshot).clone();
        let mut guard = lock_unpoisoned(&self.devices);
        let active_rgb_count = guard
            .iter()
            .filter(|m| m.state.enabled && !m.device.info().zones.is_empty())
            .count();
        for m in guard.iter_mut() {
            // Allow hardware offload when 1 RGB device is active, or for wireless devices (`has_idle_poll`) on multi-device rigs
            let allow_offload = hw_offload && (active_rgb_count <= 1 || m.device.has_idle_poll());
            if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                m.offloaded = false;
                if force || m.last_color != RgbColor::BLACK {
                    if let Err(e) = m.device.set_off() {
                        tracing::warn!("set_off({}) failed: {}", m.device.id(), e);
                    }
                    m.last_color = RgbColor::BLACK;
                }
                continue;
            }
            if !m.state.effect.is_animated() {
                let was_offloaded = m.offloaded;
                m.offloaded = false;
                let color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                if force || was_offloaded || color != m.last_color {
                    let res = if force || was_offloaded {
                        m.device.set_color_immediate(color)
                    } else {
                        m.device.set_color(color)
                    };
                    if let Err(e) = res {
                        tracing::warn!("set_color({}) failed: {}", m.device.id(), e);
                    } else if force && !m.device.info().zones.is_empty() {
                        tracing::info!(
                            "RGB apply [{}]: #{:02X}{:02X}{:02X} (brightness={}%, effect={:?})",
                            m.device.id(),
                            color.r,
                            color.g,
                            color.b,
                            m.state.brightness,
                            m.state.effect
                        );
                    }
                    m.last_color = color;
                }
            } else if allow_offload {
                match m.device.offload_effect(&m.state.effect, m.state.brightness) {
                    Ok(true) => {
                        m.offloaded = true;
                        m.last_color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                    }
                    Ok(false) => {
                        m.offloaded = false;
                    }
                    Err(e) => {
                        tracing::debug!("offload_effect({}) fallback to SW: {}", m.device.id(), e);
                        m.offloaded = false;
                    }
                }
            } else {
                m.offloaded = false;
            }
        }
    }

    fn refresh_keepalive_devices(&self, do_idle_poll: bool) {
        let power = *lock_unpoisoned(&self.master_power);
        let hw_offload = *lock_unpoisoned(&self.hardware_offload_enabled);
        let lhm = lock_unpoisoned(&self.lhm_snapshot).clone();
        let mut guard = lock_unpoisoned(&self.devices);
        let active_rgb_count = guard
            .iter()
            .filter(|m| m.state.enabled && !m.device.info().zones.is_empty())
            .count();
        for m in guard.iter_mut() {
            if !m.device.needs_keepalive() {
                if do_idle_poll && m.device.has_idle_poll() {
                    let desired = if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                        RgbColor::BLACK
                    } else {
                        m.last_color
                    };
                    let allow_offload = hw_offload && (active_rgb_count <= 1 || m.device.has_idle_poll());
                    if m.device.poll_idle(desired)
                        && power
                        && m.state.enabled
                        && m.state.effect.is_animated()
                        && !m.offloaded
                        && allow_offload
                    {
                        if let Ok(true) = m.device.offload_effect(&m.state.effect, m.state.brightness) {
                            m.offloaded = true;
                            m.last_color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                        }
                    }
                }
                continue;
            }
            if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                let _ = m.device.set_off();
                m.last_color = RgbColor::BLACK;
            } else if !m.state.effect.is_animated() {
                let color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                let _ = m.device.set_color(color);
                m.last_color = color;
            }
        }
    }

    fn tick_animated_frame(
        &self,
        t: f32,
        ambience_raw: Option<RgbColor>,
        last_ambience: RgbColor,
        do_keepalive: bool,
        do_idle_poll: bool,
    ) {
        let power = *lock_unpoisoned(&self.master_power);
        let hw_offload = *lock_unpoisoned(&self.hardware_offload_enabled);
        let lhm = lock_unpoisoned(&self.lhm_snapshot).clone();
        let mut guard = lock_unpoisoned(&self.devices);
        let active_rgb_count = guard
            .iter()
            .filter(|m| m.state.enabled && !m.device.info().zones.is_empty())
            .count();
        for m in guard.iter_mut() {
            let allow_offload = hw_offload && (active_rgb_count <= 1 || m.device.has_idle_poll());
            if do_idle_poll && m.device.has_idle_poll() {
                let desired = if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                    RgbColor::BLACK
                } else {
                    m.last_color
                };
                if m.device.poll_idle(desired)
                    && power
                    && m.state.enabled
                    && m.state.effect.is_animated()
                    && !m.offloaded
                    && allow_offload
                {
                    if let Ok(true) = m.device.offload_effect(&m.state.effect, m.state.brightness) {
                        m.offloaded = true;
                        m.last_color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                    }
                }
            }
            if !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                if do_keepalive && m.device.needs_keepalive() {
                    let _ = m.device.set_off();
                    m.last_color = RgbColor::BLACK;
                }
                continue;
            }
            if m.state.effect.is_animated() && !m.offloaded {
                if m.device.is_wireless_sleeping() {
                    continue;
                }
                let color = match &m.state.effect {
                    Effect::ScreenAmbience { speed } => {
                        let raw = ambience_raw.unwrap_or(last_ambience);
                        let target = raw.scale(m.state.brightness);
                        smooth_ambience_color(m.last_color, target, *speed)
                    }
                    other => eval_effect(other, t, &lhm).scale(m.state.brightness),
                };
                if color != m.last_color || (do_keepalive && m.device.needs_keepalive()) {
                    if let Err(e) = m.device.set_color(color) {
                        tracing::trace!("frame set_color({}) err: {}", m.device.id(), e);
                    }
                    m.last_color = color;
                }
            } else if do_keepalive && m.device.needs_keepalive() {
                let color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                let _ = m.device.set_color(color);
                m.last_color = color;
            }
        }
    }

    pub async fn run_loop(self: Arc<Self>) {
        let (fps, lhm_url) = {
            let cfg = lock_unpoisoned(&self.config);
            (cfg.server.fps.clamp(1, 60), cfg.server.lhm_url.clone())
        };
        let frame_dt = Duration::from_secs_f64(1.0 / (fps as f64));
        let mut ticker = tokio::time::interval(frame_dt);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let keepalive_dt = Duration::from_millis(150);
        let idle_poll_dt = Duration::from_millis(1500);
        let start = Instant::now();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap_or_default();
        let mut last_lhm = Instant::now() - Duration::from_secs(10);
        let mut last_keepalive = Instant::now();
        let mut last_idle_poll = Instant::now();
        let mut ambience_sampler: Option<ScreenSampler> = None;
        let mut last_ambience = RgbColor::BLACK;

        loop {
            let (any_animated, needs_temp, needs_ambience, any_keepalive, any_idle_poll) = {
                let power = *lock_unpoisoned(&self.master_power);
                let guard = lock_unpoisoned(&self.devices);
                let keepalive = guard.iter().any(|m| m.device.needs_keepalive());
                let idle_poll = guard.iter().any(|m| m.device.has_idle_poll());
                if !power {
                    (false, false, false, keepalive, idle_poll)
                } else {
                    let anim = guard
                        .iter()
                        .any(|m| m.state.enabled && m.state.effect.is_animated() && !m.offloaded);
                    let temp = guard.iter().any(|m| {
                        m.state.enabled
                            && !m.offloaded
                            && matches!(m.state.effect, Effect::TempReactive { .. })
                    });
                    let amb = guard.iter().any(|m| {
                        m.state.enabled && matches!(m.state.effect, Effect::ScreenAmbience { .. })
                    });
                    (anim, temp, amb, keepalive, idle_poll)
                }
            };

            if !needs_ambience && ambience_sampler.is_some() {
                ambience_sampler = None;
            }

            if !any_animated && !any_keepalive && !any_idle_poll {
                // Zero-CPU idle wait until state changes
                self.notify.notified().await;
                continue;
            }

            if !any_animated && (any_keepalive || any_idle_poll) {
                let wait_dt = if any_keepalive {
                    keepalive_dt
                } else {
                    idle_poll_dt
                };
                tokio::select! {
                    _ = tokio::time::sleep(wait_dt) => {
                        let do_idle_poll = any_idle_poll
                            && (!any_keepalive || last_idle_poll.elapsed() >= idle_poll_dt);
                        self.refresh_keepalive_devices(do_idle_poll);
                        if any_keepalive {
                            last_keepalive = Instant::now();
                        }
                        if do_idle_poll {
                            last_idle_poll = Instant::now();
                        }
                    }
                    _ = self.notify.notified() => {}
                }
                continue;
            }

            if needs_temp && last_lhm.elapsed() >= Duration::from_secs(2) {
                if let Some(snap) = poll_lhm(&client, &lhm_url).await {
                    *lock_unpoisoned(&self.lhm_snapshot) = snap;
                }
                last_lhm = Instant::now();
            }

            let ambience_raw = if needs_ambience {
                let sampler = ambience_sampler.get_or_insert_with(ScreenSampler::new);
                let raw = sampler.sample();
                last_ambience = smooth_ambience_color(last_ambience, raw, 1.0);
                Some(raw)
            } else {
                None
            };

            let t = start.elapsed().as_secs_f32();
            let do_keepalive = last_keepalive.elapsed() >= keepalive_dt;
            let do_idle_poll = any_idle_poll && last_idle_poll.elapsed() >= idle_poll_dt;
            let eng_frame = Arc::clone(&self);
            let frame_start = Instant::now();
            let _ = tokio::task::spawn_blocking(move || {
                eng_frame.tick_animated_frame(
                    t,
                    ambience_raw,
                    last_ambience,
                    do_keepalive,
                    do_idle_poll,
                );
            })
            .await;
            let frame_elapsed = frame_start.elapsed();
            if do_keepalive {
                last_keepalive = Instant::now();
            }
            if do_idle_poll {
                last_idle_poll = Instant::now();
            }

            // Guarantee an unlocked breathing window between frames so HTTP API & button polling never starve.
            if frame_elapsed >= frame_dt {
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_millis(10)) => {}
                    _ = self.notify.notified() => {}
                }
            } else {
                tokio::select! {
                    _ = ticker.tick() => {}
                    _ = self.notify.notified() => {}
                }
            }
        }
    }
}

pub fn eval_effect(effect: &Effect, t: f32, lhm: &LhmSnapshot) -> RgbColor {
    match effect {
        Effect::Off => RgbColor::BLACK,
        Effect::Static { color } => *color,
        Effect::Breathing { color, speed } => {
            let phase = ((t * speed.max(0.05) * std::f32::consts::PI).sin() + 1.0) * 0.5;
            let scaled = (phase * 100.0).round() as u8;
            color.scale(scaled)
        }
        Effect::Rainbow { speed } => {
            let hue = (t * speed.max(0.05) * 60.0) % 360.0;
            RgbColor::from_hsv(hue, 1.0, 1.0)
        }
        Effect::Wave { colors, speed } => {
            if colors.is_empty() {
                return RgbColor::BLACK;
            }
            if colors.len() == 1 {
                return colors[0];
            }
            let pos = (t * speed.max(0.05)) % (colors.len() as f32);
            let idx = pos.floor() as usize;
            let frac = pos - (idx as f32);
            let c1 = colors[idx % colors.len()];
            let c2 = colors[(idx + 1) % colors.len()];
            c1.lerp(c2, frac)
        }
        Effect::TempReactive {
            source,
            low_c,
            high_c,
            cold_color,
            hot_color,
        } => {
            let temp = if source.eq_ignore_ascii_case("CPU") {
                lhm.cpu_temp_c.or(lhm.gpu_temp_c).unwrap_or(*low_c)
            } else {
                lhm.gpu_temp_c.or(lhm.cpu_temp_c).unwrap_or(*low_c)
            };
            let span = (high_c - low_c).max(1.0);
            let ratio = ((temp - low_c) / span).clamp(0.0, 1.0);
            cold_color.lerp(*hot_color, ratio)
        }
        Effect::ScreenAmbience { .. } => RgbColor::new(0, 140, 255),
        Effect::ColorPulse {
            color,
            secondary,
            speed,
        } => {
            let mix = ((t * speed.max(0.05) * std::f32::consts::PI).sin() + 1.0) * 0.5;
            color.lerp(*secondary, mix)
        }
        Effect::SpectrumCycle { speed } => {
            let hue = (t * speed.max(0.05) * 20.0) % 360.0;
            RgbColor::from_hsv(hue, 1.0, 1.0)
        }
        Effect::Cyberpunk { speed } => eval_palette_wave(
            &[
                RgbColor::new(255, 0, 170),
                RgbColor::new(123, 44, 191),
                RgbColor::new(0, 240, 255),
                RgbColor::new(0, 102, 255),
            ],
            t,
            *speed,
        ),
        Effect::Aurora { speed } => eval_palette_wave(
            &[
                RgbColor::new(0, 230, 118),
                RgbColor::new(0, 255, 213),
                RgbColor::new(0, 180, 255),
                RgbColor::new(140, 40, 255),
            ],
            t,
            *speed,
        ),
        Effect::Sunset { speed } => eval_palette_wave(
            &[
                RgbColor::new(255, 42, 0),
                RgbColor::new(255, 109, 0),
                RgbColor::new(255, 179, 0),
                RgbColor::new(157, 0, 255),
            ],
            t,
            *speed,
        ),
        Effect::Candle { color, speed } => {
            let s = speed.max(0.1);
            let f = (0.68
                + 0.18 * (t * s * 7.3).sin()
                + 0.10 * (t * s * 13.7).sin()
                + 0.04 * (t * s * 23.1).cos())
            .clamp(0.25, 1.0);
            color.scale((f * 100.0).round() as u8)
        }
        Effect::Strobe { color, speed } => {
            if ((t * speed.max(0.1) * 6.0) as u32).is_multiple_of(2) {
                *color
            } else {
                RgbColor::BLACK
            }
        }
        Effect::Police { speed } => {
            let step = ((t * speed.max(0.1) * 8.0) as u32) % 8;
            match step {
                0 | 2 => RgbColor::new(255, 0, 0),
                4 | 6 => RgbColor::new(0, 51, 255),
                _ => RgbColor::BLACK,
            }
        }
    }
}

fn eval_palette_wave(colors: &[RgbColor], t: f32, speed: f32) -> RgbColor {
    let pos = (t * speed.max(0.05)) % (colors.len() as f32);
    let idx = pos.floor() as usize;
    let frac = pos - (idx as f32);
    let c1 = colors[idx % colors.len()];
    let c2 = colors[(idx + 1) % colors.len()];
    c1.lerp(c2, frac)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::RgbDevice;
    use crate::types::{DeviceBrand, DeviceInfo, DeviceKind, ZoneInfo};

    struct DummyDevice {
        id: String,
        name: String,
        last: RgbColor,
    }

    impl DummyDevice {
        #[allow(clippy::new_ret_no_self)]
        fn new(id: &str, name: &str) -> BoxedDevice {
            Box::new(Self {
                id: id.into(),
                name: name.into(),
                last: RgbColor::BLACK,
            })
        }
    }

    impl RgbDevice for DummyDevice {
        fn id(&self) -> &str {
            &self.id
        }
        fn info(&self) -> DeviceInfo {
            DeviceInfo {
                id: self.id.clone(),
                name: self.name.clone(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Keyboard,
                zones: vec![ZoneInfo {
                    id: "all".into(),
                    name: "All".into(),
                    led_count: 1,
                }],
                connected: true,
                note: None,
            }
        }
        fn set_color(&mut self, color: RgbColor) -> anyhow::Result<()> {
            self.last = color;
            Ok(())
        }
    }

    #[test]
    fn format_unix_iso_known_dates() {
        assert_eq!(format_unix_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix_iso(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn history_ring_buffer_caps_and_returns_newest_five() {
        let engine = RgbEngine::new(vec![DummyDevice::new("d1", "Dev 1")], AppConfig::default(), None);
        for i in 0..25 {
            engine.record_history("test", format!("msg-{i}"), format!("tr-{i}"));
        }
        assert_eq!(engine.recent_history(50).len(), MAX_HISTORY_ENTRIES);
        let top5 = engine.recent_history(5);
        assert_eq!(top5.len(), 5);
        assert_eq!(top5[0].message_en, "msg-24");
        assert_eq!(top5[4].message_en, "msg-20");
    }

    #[test]
    fn automation_flags_default_off_and_persist() {
        let tmp = std::env::temp_dir().join(format!("rgb4all-test-state-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&tmp);

        let engine = RgbEngine::new(
            vec![DummyDevice::new("d1", "Dev 1")],
            AppConfig::default(),
            Some(tmp.clone()),
        );
        assert!(!engine.process_auto_switch_enabled());
        assert!(!engine.global_hotkeys_enabled());
        assert!(!engine.lock_screen_blackout_enabled());

        engine.update_automation(Some(true), Some(true), Some(false), Some(true), Some("tr".into()));
        let reloaded = RgbEngine::new(vec![DummyDevice::new("d1", "Dev 1")], AppConfig::default(), Some(tmp.clone()));
        assert!(reloaded.process_auto_switch_enabled());
        assert!(reloaded.global_hotkeys_enabled());
        assert!(!reloaded.lock_screen_blackout_enabled());
        assert!(reloaded.hardware_offload_enabled());
        assert_eq!(reloaded.language().as_deref(), Some("tr"));

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn hardware_offload_sets_flag_and_toggles_cleanly() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct OffloadDev {
            id: String,
            offloads: Arc<AtomicUsize>,
        }
        impl RgbDevice for OffloadDev {
            fn id(&self) -> &str { &self.id }
            fn info(&self) -> DeviceInfo {
                DeviceInfo {
                    id: self.id.clone(),
                    name: "Offload Dev".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Keyboard,
                    zones: vec![ZoneInfo { id: "all".into(), name: "All".into(), led_count: 1 }],
                    connected: true,
                    note: None,
                }
            }
            fn set_color(&mut self, _color: RgbColor) -> anyhow::Result<()> { Ok(()) }
            fn offload_effect(&mut self, effect: &Effect, _brightness: u8) -> anyhow::Result<bool> {
                if matches!(effect, Effect::Breathing { .. } | Effect::Rainbow { .. }) {
                    self.offloads.fetch_add(1, Ordering::SeqCst);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
        }

        let offloads = Arc::new(AtomicUsize::new(0));
        let dev: BoxedDevice = Box::new(OffloadDev {
            id: "logi-1".into(),
            offloads: Arc::clone(&offloads),
        });
        let engine = RgbEngine::new(vec![dev], AppConfig::default(), None);
        assert!(engine.hardware_offload_enabled());

        engine.set_all(Effect::Rainbow { speed: 1.0 }, Some(90));
        assert_eq!(offloads.load(Ordering::SeqCst), 1);
        assert!(engine.snapshots()[0].offloaded);

        engine.update_automation(None, None, None, Some(false), None);
        assert!(!engine.snapshots()[0].offloaded);
    }

    #[test]
    fn replace_devices_preserves_state_and_records_history() {
        let engine = RgbEngine::new(vec![DummyDevice::new("d1", "Dev 1")], AppConfig::default(), None);
        engine.set_all(
            Effect::Static {
                color: RgbColor::new(12, 34, 56),
            },
            Some(77),
        );
        let count = engine.replace_devices(vec![
            DummyDevice::new("d1", "Dev 1"),
            DummyDevice::new("d2", "Dev 2"),
        ]);
        assert_eq!(count, 2);
        let snaps = engine.snapshots();
        assert_eq!(snaps[0].state.brightness, 77);
        assert_eq!(engine.recent_history(1)[0].kind, "refresh");
    }

    #[test]
    fn profile_import_and_delete() {
        let engine = RgbEngine::new(vec![DummyDevice::new("d1", "Dev 1")], AppConfig::default(), None);
        let imported = engine.import_profiles(vec![Profile {
            name: "CustomSim".into(),
            brightness: 60,
            effect: Effect::Static {
                color: RgbColor::new(10, 200, 120),
            },
            overrides: HashMap::new(),
        }]);
        assert_eq!(imported, 1);
        assert!(engine.apply_profile("CustomSim"));
        assert!(engine.delete_profile("CustomSim"));
        assert!(!engine.apply_profile("CustomSim"));
    }

    #[test]
    fn apply_polling_rate_skips_sleeping_wireless_devices() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct SleepingMouse {
            id: String,
            sleeping: bool,
            tuning_reads: Arc<AtomicUsize>,
            tuning_writes: Arc<AtomicUsize>,
        }
        impl RgbDevice for SleepingMouse {
            fn id(&self) -> &str { &self.id }
            fn info(&self) -> DeviceInfo {
                DeviceInfo {
                    id: self.id.clone(),
                    name: self.id.clone(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Mouse,
                    zones: Vec::new(),
                    connected: true,
                    note: None,
                }
            }
            fn set_color(&mut self, _color: RgbColor) -> anyhow::Result<()> { Ok(()) }
            fn is_wireless_sleeping(&self) -> bool { self.sleeping }
            fn get_mouse_tuning(&mut self) -> Option<MouseTuningInfo> {
                self.tuning_reads.fetch_add(1, Ordering::SeqCst);
                Some(MouseTuningInfo {
                    polling_hz: Some(125),
                    supported_polling_hz: vec![125, 500, 1000],
                    ..Default::default()
                })
            }
            fn set_mouse_tuning_patch(&mut self, _patch: &MouseTuningPatch) -> anyhow::Result<()> {
                self.tuning_writes.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
        }

        let sleep_reads = Arc::new(AtomicUsize::new(0));
        let sleep_writes = Arc::new(AtomicUsize::new(0));
        let active_reads = Arc::new(AtomicUsize::new(0));
        let active_writes = Arc::new(AtomicUsize::new(0));
        let engine = RgbEngine::new(
            vec![
                Box::new(SleepingMouse {
                    id: "sleep-mouse".into(),
                    sleeping: true,
                    tuning_reads: Arc::clone(&sleep_reads),
                    tuning_writes: Arc::clone(&sleep_writes),
                }),
                Box::new(SleepingMouse {
                    id: "active-mouse".into(),
                    sleeping: false,
                    tuning_reads: Arc::clone(&active_reads),
                    tuning_writes: Arc::clone(&active_writes),
                }),
            ],
            AppConfig::default(),
            None,
        );
        let applied = engine.apply_polling_rate_to_all(1000);
        assert_eq!(applied, 1);
        assert_eq!(sleep_reads.load(Ordering::SeqCst), 0);
        assert_eq!(sleep_writes.load(Ordering::SeqCst), 0);
        assert_eq!(active_reads.load(Ordering::SeqCst), 1);
        assert_eq!(active_writes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn multi_device_rig_offloads_wireless_devices() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct WirelessOffloadDev {
            id: String,
            idle_poll: bool,
            offloads: Arc<AtomicUsize>,
        }
        impl RgbDevice for WirelessOffloadDev {
            fn id(&self) -> &str { &self.id }
            fn info(&self) -> DeviceInfo {
                DeviceInfo {
                    id: self.id.clone(),
                    name: self.id.clone(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Keyboard,
                    zones: vec![ZoneInfo { id: "all".into(), name: "All".into(), led_count: 1 }],
                    connected: true,
                    note: None,
                }
            }
            fn set_color(&mut self, _color: RgbColor) -> anyhow::Result<()> { Ok(()) }
            fn has_idle_poll(&self) -> bool { self.idle_poll }
            fn offload_effect(&mut self, effect: &Effect, _brightness: u8) -> anyhow::Result<bool> {
                if self.idle_poll && matches!(effect, Effect::Breathing { .. } | Effect::Rainbow { .. }) {
                    self.offloads.fetch_add(1, Ordering::SeqCst);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
        }

        let wired_offloads = Arc::new(AtomicUsize::new(0));
        let wireless_offloads = Arc::new(AtomicUsize::new(0));
        let engine = RgbEngine::new(
            vec![
                Box::new(WirelessOffloadDev {
                    id: "wired-kb".into(),
                    idle_poll: false,
                    offloads: Arc::clone(&wired_offloads),
                }),
                Box::new(WirelessOffloadDev {
                    id: "wireless-kb".into(),
                    idle_poll: true,
                    offloads: Arc::clone(&wireless_offloads),
                }),
            ],
            AppConfig::default(),
            None,
        );
        engine.set_all(Effect::Rainbow { speed: 1.0 }, Some(80));
        let snaps = engine.snapshots();
        assert!(!snaps[0].offloaded);
        assert!(snaps[1].offloaded);
        assert_eq!(wired_offloads.load(Ordering::SeqCst), 0);
        assert_eq!(wireless_offloads.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn animated_loop_still_polls_idle_devices_and_offloads_on_wake() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        struct SwAnimDevice {
            id: String,
            frames: Arc<AtomicUsize>,
        }
        impl RgbDevice for SwAnimDevice {
            fn id(&self) -> &str { &self.id }
            fn info(&self) -> DeviceInfo {
                DeviceInfo {
                    id: self.id.clone(),
                    name: "Corsair RAM".into(),
                    brand: DeviceBrand::Corsair,
                    kind: DeviceKind::Memory,
                    zones: vec![ZoneInfo { id: "all".into(), name: "All".into(), led_count: 1 }],
                    connected: true,
                    note: None,
                }
            }
            fn set_color(&mut self, _color: RgbColor) -> anyhow::Result<()> {
                self.frames.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
        }

        struct SleepingWirelessRgbDevice {
            id: String,
            sleeping: Arc<AtomicBool>,
            wake_queued: Arc<AtomicBool>,
            idle_polls: Arc<AtomicUsize>,
            sw_frames: Arc<AtomicUsize>,
            offloads: Arc<AtomicUsize>,
        }
        impl RgbDevice for SleepingWirelessRgbDevice {
            fn id(&self) -> &str { &self.id }
            fn info(&self) -> DeviceInfo {
                DeviceInfo {
                    id: self.id.clone(),
                    name: "Logitech G915 TKL".into(),
                    brand: DeviceBrand::Logitech,
                    kind: DeviceKind::Keyboard,
                    zones: vec![ZoneInfo { id: "all".into(), name: "All".into(), led_count: 95 }],
                    connected: true,
                    note: None,
                }
            }
            fn set_color(&mut self, _color: RgbColor) -> anyhow::Result<()> {
                self.sw_frames.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
            fn has_idle_poll(&self) -> bool {
                true
            }
            fn is_wireless_sleeping(&self) -> bool {
                self.sleeping.load(Ordering::SeqCst)
            }
            fn poll_idle(&mut self, _desired_color: RgbColor) -> bool {
                self.idle_polls.fetch_add(1, Ordering::SeqCst);
                if self.wake_queued.swap(false, Ordering::SeqCst) {
                    self.sleeping.store(false, Ordering::SeqCst);
                    return true;
                }
                false
            }
            fn offload_effect(&mut self, effect: &Effect, _brightness: u8) -> anyhow::Result<bool> {
                if self.sleeping.load(Ordering::SeqCst) {
                    return Ok(false);
                }
                if matches!(effect, Effect::Breathing { .. } | Effect::Rainbow { .. }) {
                    self.offloads.fetch_add(1, Ordering::SeqCst);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
        }

        let ram_frames = Arc::new(AtomicUsize::new(0));
        let sleeping = Arc::new(AtomicBool::new(true));
        let wake_queued = Arc::new(AtomicBool::new(false));
        let idle_polls = Arc::new(AtomicUsize::new(0));
        let sw_frames = Arc::new(AtomicUsize::new(0));
        let offloads = Arc::new(AtomicUsize::new(0));

        let engine = RgbEngine::new(
            vec![
                Box::new(SwAnimDevice {
                    id: "corsair-ram".into(),
                    frames: Arc::clone(&ram_frames),
                }),
                Box::new(SleepingWirelessRgbDevice {
                    id: "logitech-g915-tkl".into(),
                    sleeping: Arc::clone(&sleeping),
                    wake_queued: Arc::clone(&wake_queued),
                    idle_polls: Arc::clone(&idle_polls),
                    sw_frames: Arc::clone(&sw_frames),
                    offloads: Arc::clone(&offloads),
                }),
            ],
            AppConfig::default(),
            None,
        );

        // Apply Breathing while wireless keyboard is sleeping -> RAM is SW-animated, KB is not offloaded yet
        engine.set_all(
            Effect::Breathing {
                color: RgbColor::new(0, 180, 255),
                speed: 1.0,
            },
            Some(80),
        );
        assert!(!engine.snapshots()[1].offloaded);
        assert_eq!(offloads.load(Ordering::SeqCst), 0);

        // Clear startup static-apply counters so assertions measure animated-loop frames only
        ram_frames.store(0, Ordering::SeqCst);
        sw_frames.store(0, Ordering::SeqCst);

        // Tick animated frame while KB still sleeps: poll_idle runs, RAM animates, KB receives 0 SW frames
        engine.tick_animated_frame(0.5, None, RgbColor::BLACK, false, true);
        assert_eq!(idle_polls.load(Ordering::SeqCst), 1);
        assert_eq!(ram_frames.load(Ordering::SeqCst), 1);
        assert_eq!(sw_frames.load(Ordering::SeqCst), 0);
        assert!(!engine.snapshots()[1].offloaded);

        // Device wakes up: next idle poll tick detects wake and transitions KB to 0x8071 hardware offload
        wake_queued.store(true, Ordering::SeqCst);
        engine.tick_animated_frame(2.0, None, RgbColor::BLACK, false, true);
        assert_eq!(idle_polls.load(Ordering::SeqCst), 2);
        assert_eq!(offloads.load(Ordering::SeqCst), 1);
        assert!(engine.snapshots()[1].offloaded);
        assert_eq!(sw_frames.load(Ordering::SeqCst), 0);
        assert_eq!(ram_frames.load(Ordering::SeqCst), 2);
    }
}
