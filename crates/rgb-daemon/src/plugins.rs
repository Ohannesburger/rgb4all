use anyhow::Result;
use plugin_battery::{
    collect_battery_samples, now_epoch_sec, BatteryDashboardSnapshot, BatteryPluginConfigPatch,
    BatteryPluginState,
};
use plugin_fan::engine::{FanEvaluator, HardwareAction};
use plugin_fan::fancontrol_import::parse_fancontrol_json;
use plugin_fan::nvapi::NvApiFanBackend;
use plugin_fan::nzxt::NzxtFanBackend;
use plugin_fan::pawnio::{ensure_pawnio_modules, is_pawnio_driver_installed, PawnIoFanBackend};
use plugin_fan::presets::apply_preset;
use plugin_fan::{
    FanDashboardSnapshot, FanDiagnosticReport, FanPluginConfig, FanPluginConfigPatch, FanPreset,
    FanTestStatus, HardwareBackendStatus, TempSensorSnap,
};
use plugin_ha::{
    apply_profile_rules, build_discovery_payloads, control_single_ha_entity, fetch_ha_entities,
    mqtt::parse_inbound_command, push_rgb_to_synced_lights, restore_ambilight_video_mode,
    HaDashboardSnapshot, HaInboundCommand, HaPluginConfig, HaPluginConfigPatch,
};
use rgb_core::RgbEngine;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

#[derive(Debug, Clone)]
enum FanTestOverride {
    Global {
        pct: f32,
        include_pumps: bool,
        expires_at: u64,
    },
    Single {
        control_id: String,
        pct: f32,
        expires_at: u64,
    },
    Identify {
        control_id: String,
        baseline_rpm: HashMap<String, f32>,
        expires_at: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginsSummary {
    pub battery_installed: bool,
    pub battery_enabled: bool,
    pub fan_installed: bool,
    pub fan_enabled: bool,
    pub fan_active_control: bool,
    #[serde(default)]
    pub ha_installed: bool,
    #[serde(default)]
    pub ha_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BatterySnapshotSignature {
    devices: Vec<(
        String,
        Option<u8>,
        plugin_battery::BatteryChargeState,
        usize,
        bool,
    )>,
}

fn battery_snapshot_signature(st: &BatteryPluginState) -> BatterySnapshotSignature {
    let mut devices: Vec<_> = st
        .devices
        .iter()
        .map(|d| (d.id.clone(), d.percent, d.state, d.history.len(), d.low_battery_alert))
        .collect();
    devices.sort_by(|a, b| a.0.cmp(&b.0));
    BatterySnapshotSignature { devices }
}

pub struct PluginManager {
    plugins_dir: PathBuf,
    engine: Arc<RgbEngine>,
    battery: Arc<Mutex<BatteryPluginState>>,
    battery_last_saved_sig: Mutex<Option<BatterySnapshotSignature>>,
    battery_task: Mutex<Option<tokio::task::AbortHandle>>,
    fan_cfg: Arc<RwLock<FanPluginConfig>>,
    fan_snap: Arc<RwLock<FanDashboardSnapshot>>,
    fan_task: Mutex<Option<tokio::task::AbortHandle>>,
    fan_suspended: Arc<AtomicBool>,
    fan_test: Arc<Mutex<Option<FanTestOverride>>>,
    fan_nvapi: Arc<Mutex<Option<NvApiFanBackend>>>,
    fan_nzxt: Arc<Mutex<Option<NzxtFanBackend>>>,
    fan_pawnio: Arc<Mutex<Option<PawnIoFanBackend>>>,
    ha_cfg: Arc<RwLock<HaPluginConfig>>,
    ha_snap: Arc<RwLock<HaDashboardSnapshot>>,
    ha_task: Mutex<Option<tokio::task::AbortHandle>>,
    ha_mqtt_task: Mutex<Option<tokio::task::AbortHandle>>,
}

fn resolve_plugins_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if rgb_core::win_os::is_dir_writable(dir) {
                return dir.join("plugins");
            }
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("rgb4all").join("plugins");
    }
    PathBuf::from("plugins")
}

impl PluginManager {
    pub fn new(engine: Arc<RgbEngine>) -> Arc<Self> {
        let plugins_dir = resolve_plugins_dir();
        let bat_state = BatteryPluginState::load_or_default(&plugins_dir.join("battery.json"));
        let init_bat_sig = battery_snapshot_signature(&bat_state);
        let fan_cfg = FanPluginConfig::load_or_default(&plugins_dir.join("fan.json"));
        let ha_cfg = HaPluginConfig::load_or_default(&plugins_dir.join("ha.json"));
        let init_snap = FanDashboardSnapshot {
            config: fan_cfg.clone(),
            ..Default::default()
        };
        let init_ha_snap = HaDashboardSnapshot {
            config: ha_cfg.clone(),
            ..Default::default()
        };

        Arc::new(Self {
            plugins_dir,
            engine,
            battery: Arc::new(Mutex::new(bat_state)),
            battery_last_saved_sig: Mutex::new(Some(init_bat_sig)),
            battery_task: Mutex::new(None),
            fan_cfg: Arc::new(RwLock::new(fan_cfg)),
            fan_snap: Arc::new(RwLock::new(init_snap)),
            fan_task: Mutex::new(None),
            fan_suspended: Arc::new(AtomicBool::new(false)),
            fan_test: Arc::new(Mutex::new(None)),
            fan_nvapi: Arc::new(Mutex::new(None)),
            fan_nzxt: Arc::new(Mutex::new(None)),
            fan_pawnio: Arc::new(Mutex::new(None)),
            ha_cfg: Arc::new(RwLock::new(ha_cfg)),
            ha_snap: Arc::new(RwLock::new(init_ha_snap)),
            ha_task: Mutex::new(None),
            ha_mqtt_task: Mutex::new(None),
        })
    }

    pub fn summary(&self) -> PluginsSummary {
        let bat = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        let fan = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner());
        let ha = self.ha_cfg.read().unwrap_or_else(|e| e.into_inner());
        PluginsSummary {
            battery_installed: bat.config.installed,
            battery_enabled: bat.config.enabled,
            fan_installed: fan.installed,
            fan_enabled: fan.enabled,
            fan_active_control: fan.active_control,
            ha_installed: ha.installed,
            ha_enabled: ha.enabled,
        }
    }

    pub fn start_installed_workers(self: &Arc<Self>) {
        let sum = self.summary();
        if sum.battery_installed && sum.battery_enabled {
            self.spawn_battery_worker();
        }
        if sum.fan_installed && sum.fan_enabled {
            self.spawn_fan_worker();
        }
        if sum.ha_installed && sum.ha_enabled {
            self.spawn_ha_workers();
        }
        start_power_and_ctrl_hooks(Arc::clone(self));
    }

    // ---- Home Assistant Plugin API ----

    pub fn ha_snapshot(&self) -> HaDashboardSnapshot {
        self.ha_snap
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .redacted()
    }

    pub async fn install_ha(self: &Arc<Self>) -> HaDashboardSnapshot {
        {
            let mut cfg = self.ha_cfg.write().unwrap_or_else(|e| e.into_inner());
            cfg.installed = true;
            cfg.enabled = true;
            let _ = cfg.save(&self.plugins_dir.join("ha.json"));
            let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
            snap.config = cfg.clone();
        }
        self.spawn_ha_workers();
        self.refresh_ha_entities().await
    }

    pub fn uninstall_ha(&self) -> HaDashboardSnapshot {
        self.stop_ha_workers();
        let mut cfg = self.ha_cfg.write().unwrap_or_else(|e| e.into_inner());
        cfg.installed = false;
        let _ = cfg.save(&self.plugins_dir.join("ha.json"));
        let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg.clone();
        snap.ha_connected = false;
        snap.mqtt_connected = false;
        snap.redacted()
    }

    pub async fn update_ha_config(
        self: &Arc<Self>,
        patch: HaPluginConfigPatch,
    ) -> HaDashboardSnapshot {
        let (active, restore_list, restore_cfg) = {
            let mut cfg = self.ha_cfg.write().unwrap_or_else(|e| e.into_inner());
            let prev_sync_enabled = cfg.sync_lights_enabled;
            let prev_synced = cfg.synced_entity_ids.clone();
            patch.apply_to(&mut cfg);
            let _ = cfg.save(&self.plugins_dir.join("ha.json"));
            let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
            snap.config = cfg.clone();

            let mut to_restore = Vec::new();
            for eid in &prev_synced {
                let removed = !cfg.synced_entity_ids.iter().any(|x| x == eid);
                let sync_turned_off = prev_sync_enabled && !cfg.sync_lights_enabled;
                if (removed || sync_turned_off)
                    && snap
                        .entities
                        .iter()
                        .any(|e| e.entity_id == *eid && e.has_manual_effect)
                {
                    to_restore.push(eid.clone());
                }
            }
            (cfg.installed && cfg.enabled, to_restore, cfg.clone())
        };
        if !restore_list.is_empty() && !restore_cfg.ha_token.trim().is_empty() {
            tokio::spawn(async move {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(4))
                    .build()
                    .unwrap_or_default();
                for eid in restore_list {
                    let _ = restore_ambilight_video_mode(&client, &restore_cfg, &eid).await;
                }
            });
        }
        if active {
            self.spawn_ha_workers();
            let snap = self.refresh_ha_entities().await;
            let cfg_now = self.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if cfg_now.sync_lights_enabled
                && !cfg_now.synced_entity_ids.is_empty()
                && !cfg_now.ha_token.trim().is_empty()
            {
                let power_on = self.engine.master_power();
                let (color, bri) = pick_sync_rgb(&self.engine);
                let entities = snap.entities.clone();
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(4))
                    .build()
                    .unwrap_or_default();
                if let Err(e) = push_rgb_to_synced_lights(
                    &client, &cfg_now, &entities, power_on, color, bri, true, None,
                )
                .await
                {
                    tracing::warn!("HA initial light sync failed: {e}");
                }
            }
            snap
        } else {
            self.stop_ha_workers();
            self.ha_snapshot()
        }
    }

    pub async fn refresh_ha_entities(&self) -> HaDashboardSnapshot {
        let cfg = self.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        if !cfg.installed || cfg.ha_token.trim().is_empty() {
            let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
            snap.config = cfg;
            snap.ha_connected = false;
            snap.last_error = if snap.config.ha_token.trim().is_empty() {
                Some("Enter your Home Assistant Long-Lived Access Token".into())
            } else {
                None
            };
            return snap.redacted();
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(4))
            .build()
            .unwrap_or_default();
        match fetch_ha_entities(&client, &cfg.ha_url, &cfg.ha_token, &cfg.synced_entity_ids).await {
            Ok(entities) => {
                let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
                snap.config = cfg;
                snap.ha_connected = true;
                snap.last_error = None;
                snap.entities = entities;
                snap.last_sync_epoch_sec = Some(now_epoch_sec());
                snap.redacted()
            }
            Err(e) => {
                let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
                snap.config = cfg;
                snap.ha_connected = false;
                snap.last_error = Some(e.to_string());
                snap.redacted()
            }
        }
    }

    pub async fn control_ha_entity(
        &self,
        entity_id: &str,
        domain: &str,
        turn_on: bool,
        rgb_color: Option<[u8; 3]>,
        brightness: Option<u8>,
        effect: Option<&str>,
    ) -> Result<HaDashboardSnapshot> {
        let cfg = self.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        let ent_meta = self
            .ha_snap
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .entities
            .iter()
            .find(|e| e.entity_id == entity_id)
            .cloned();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(4))
            .build()
            .unwrap_or_default();
        control_single_ha_entity(
            &client,
            &cfg,
            ent_meta.as_ref(),
            entity_id,
            domain,
            turn_on,
            rgb_color,
            brightness,
            effect,
            true,
            None,
        )
        .await?;
        let next_state = if domain == "scene" || turn_on {
            "on"
        } else {
            "off"
        };
        {
            let mut snap = self.ha_snap.write().unwrap_or_else(|e| e.into_inner());
            if let Some(ent) = snap.entities.iter_mut().find(|e| e.entity_id == entity_id) {
                ent.state = next_state.to_string();
                if domain == "light" && turn_on {
                    if let Some(eff) = effect {
                        ent.effect = Some(eff.to_string());
                        if ent.sub_status.as_deref() != Some("TV Screen Off") {
                            ent.sub_status = Some(eff.to_string());
                        }
                    } else if ent.has_manual_effect {
                        ent.effect = Some("Mode: manual".to_string());
                    }
                    if let Some(rgb) = rgb_color {
                        ent.rgb_color = Some(rgb);
                    }
                    if let Some(bri) = brightness {
                        ent.brightness = Some(bri.min(100));
                    }
                }
            }
            snap.last_sync_epoch_sec = Some(now_epoch_sec());
            Ok(snap.redacted())
        }
    }

    fn stop_ha_workers(&self) {
        if let Some(h) = self
            .ha_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        if let Some(h) = self
            .ha_mqtt_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
    }

    fn spawn_ha_workers(self: &Arc<Self>) {
        self.stop_ha_workers();

        // 1. Event watcher + initial startup refresh + 15s background state sync
        let mgr_evt = Arc::clone(self);
        let h_evt = tokio::spawn(async move {
            let init_cfg = mgr_evt.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if init_cfg.installed && !init_cfg.ha_token.trim().is_empty() {
                let _ = mgr_evt.refresh_ha_entities().await;
            }
            let mut rx = mgr_evt.engine.subscribe();
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(3))
                .build()
                .unwrap_or_default();
            let mut last_profile: Option<String> = mgr_evt.engine.active_profile();
            let mut last_push = std::time::Instant::now() - Duration::from_secs(5);
            let mut last_sent: Option<(bool, rgb_core::RgbColor, u8)> = None;
            let mut refresh_tick = tokio::time::interval(Duration::from_secs(10));
            refresh_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            refresh_tick.tick().await;
            let mut anim_tick = tokio::time::interval(Duration::from_millis(500));
            anim_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            anim_tick.tick().await;
            loop {
                tokio::select! {
                    _ = refresh_tick.tick() => {
                        let cfg = mgr_evt.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
                        if cfg.installed && !cfg.ha_token.trim().is_empty() {
                            let _ = mgr_evt.refresh_ha_entities().await;
                        }
                    }
                    _ = anim_tick.tick() => {
                        let cfg = mgr_evt.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
                        if !cfg.installed || !cfg.enabled || !cfg.sync_lights_enabled || cfg.synced_entity_ids.is_empty() || cfg.ha_token.is_empty() {
                            continue;
                        }
                        let power_on = mgr_evt.engine.master_power();
                        let (color, bri) = pick_sync_rgb(&mgr_evt.engine);
                        let changed = match last_sent {
                            None => true,
                            Some((pp, pc, pb)) => {
                                power_on != pp
                                    || bri.abs_diff(pb) >= 3
                                    || color_delta(color, pc) >= 12
                            }
                        };
                        if !changed {
                            continue;
                        }
                        let enter_manual = last_sent.is_none_or(|(pp, _, _)| power_on && !pp);
                        let entities = mgr_evt
                            .ha_snap
                            .read()
                            .unwrap_or_else(|e| e.into_inner())
                            .entities
                            .clone();
                        last_push = std::time::Instant::now();
                        last_sent = Some((power_on, color, bri));
                        if let Err(e) = push_rgb_to_synced_lights(
                            &client, &cfg, &entities, power_on, color, bri, enter_manual, Some(0.4),
                        )
                        .await
                        {
                            tracing::warn!("HA animated light sync failed: {e}");
                        }
                    }
                    ev = rx.recv() => {
                        if ev.is_err() {
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            continue;
                        }
                        let cfg = mgr_evt.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
                        if !cfg.installed || !cfg.enabled || cfg.ha_token.is_empty() {
                            continue;
                        }
                        let power_on = mgr_evt.engine.master_power();
                        let power_changed = last_sent.is_none_or(|(pp, _, _)| power_on != pp);
                        let cur_profile = mgr_evt.engine.active_profile();
                        let profile_changed = cur_profile != last_profile;
                        if !power_changed && !profile_changed && last_push.elapsed() < Duration::from_millis(200) {
                            continue;
                        }
                        last_push = std::time::Instant::now();
                        let entities = mgr_evt
                            .ha_snap
                            .read()
                            .unwrap_or_else(|e| e.into_inner())
                            .entities
                            .clone();
                        if profile_changed {
                            if let Some(ref p) = cur_profile {
                                if let Err(e) = apply_profile_rules(&client, &cfg, &entities, p).await {
                                    tracing::warn!("HA profile rules failed: {e}");
                                }
                            }
                            last_profile = cur_profile;
                        }
                        let (color, bri) = pick_sync_rgb(&mgr_evt.engine);
                        last_sent = Some((power_on, color, bri));
                        if let Err(e) = push_rgb_to_synced_lights(
                            &client, &cfg, &entities, power_on, color, bri, true, None,
                        )
                        .await
                        {
                            tracing::warn!("HA light sync failed: {e}");
                        }
                    }
                }
            }
        })
        .abort_handle();
        *self.ha_task.lock().unwrap_or_else(|e| e.into_inner()) = Some(h_evt);

        // 2. MQTT Auto-Discovery Bridge (only when enabled & broker host provided)
        let mqtt_cfg = self.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        if mqtt_cfg.mqtt_enabled && !mqtt_cfg.mqtt_host.trim().is_empty() {
            let mgr_mq = Arc::clone(self);
            let h_mq = tokio::spawn(async move {
                run_ha_mqtt_loop(mgr_mq).await;
            })
            .abort_handle();
            *self.ha_mqtt_task.lock().unwrap_or_else(|e| e.into_inner()) = Some(h_mq);
        }
    }

    // ---- Battery Plugin API ----

    pub fn battery_snapshot(&self) -> BatteryDashboardSnapshot {
        self.battery
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot()
    }

    pub async fn install_battery(self: &Arc<Self>) -> BatteryDashboardSnapshot {
        {
            let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
            st.config.installed = true;
            st.config.enabled = true;
            if st.save(&self.plugins_dir.join("battery.json")).is_ok() {
                *self
                    .battery_last_saved_sig
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(battery_snapshot_signature(&st));
            }
        }
        self.spawn_battery_worker();
        self.refresh_battery().await
    }

    pub fn uninstall_battery(&self) -> BatteryDashboardSnapshot {
        if let Some(h) = self
            .battery_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        st.config.installed = false;
        if st.save(&self.plugins_dir.join("battery.json")).is_ok() {
            *self
                .battery_last_saved_sig
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(battery_snapshot_signature(&st));
        }
        st.snapshot()
    }

    pub fn update_battery_config(self: &Arc<Self>, patch: BatteryPluginConfigPatch) -> BatteryDashboardSnapshot {
        let (active, snap) = {
            let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
            patch.apply_to(&mut st.config);
            if st.save(&self.plugins_dir.join("battery.json")).is_ok() {
                *self
                    .battery_last_saved_sig
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(battery_snapshot_signature(&st));
            }
            (st.config.installed && st.config.enabled, st.snapshot())
        };
        if active {
            self.spawn_battery_worker();
        } else if let Some(h) = self
            .battery_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        snap
    }

    pub async fn refresh_battery(&self) -> BatteryDashboardSnapshot {
        let eng = Arc::clone(&self.engine);
        let samples = tokio::task::spawn_blocking(move || collect_battery_samples(&eng))
            .await
            .unwrap_or_default();
        let mut st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        st.apply_samples(samples, now_epoch_sec());
        let cur_sig = battery_snapshot_signature(&st);
        let mut last_sig = self
            .battery_last_saved_sig
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if last_sig.as_ref() != Some(&cur_sig)
            && st.save(&self.plugins_dir.join("battery.json")).is_ok()
        {
            *last_sig = Some(cur_sig);
        }
        st.snapshot()
    }

    pub fn tray_battery_summary(&self) -> Option<String> {
        let st = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        if !st.config.installed || !st.config.enabled || !st.config.show_in_tray_tooltip {
            return None;
        }
        let parts: Vec<String> = st
            .devices
            .iter()
            .filter_map(|d| d.percent.map(|p| format!("{}: {}%", d.name, p)))
            .take(3)
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    }

    fn spawn_battery_worker(self: &Arc<Self>) {
        let mut guard = self.battery_task.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.take() {
            old.abort();
        }
        let mgr = Arc::clone(self);
        let handle = tokio::spawn(async move {
            loop {
                let (active, interval_sec) = {
                    let st = mgr.battery.lock().unwrap_or_else(|e| e.into_inner());
                    (
                        st.config.installed && st.config.enabled,
                        st.config.poll_interval_sec.clamp(15, 600),
                    )
                };
                if !active {
                    break;
                }
                let _ = mgr.refresh_battery().await;
                tokio::time::sleep(Duration::from_secs(interval_sec as u64)).await;
            }
        })
        .abort_handle();
        *guard = Some(handle);
    }

    // ---- Fan Control Plugin API ----

    pub fn fan_snapshot(&self) -> FanDashboardSnapshot {
        self.fan_snap
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn cpu_power_w(&self) -> Option<f32> {
        let guard = self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner());
        guard.as_ref().and_then(|p| p.read_cpu_power_w())
    }

    pub fn cpu_core_voltage_v(&self) -> Option<f32> {
        let guard = self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner());
        guard.as_ref().and_then(|p| p.read_cpu_core_voltage_v())
    }

    pub fn pc_telemetry(&self) -> rgb_core::PcTelemetrySnapshot {
        let lhm = self.engine.lhm();
        let fsnap = self.fan_snapshot();
        let nvml = rgb_core::win_os::read_nvml_metrics();
        let win_cpu_load = rgb_core::win_os::read_cpu_load_pct();
        let ram_details = rgb_core::win_os::read_ram_details();
        let cpu_clock_mhz = lhm.cpu_clock_mhz.or_else(rgb_core::win_os::read_cpu_clock_mhz);
        let uptime_sec = rgb_core::win_os::read_uptime_sec();
        let pawnio_cpu_w = self.cpu_power_w();
        let cpu_core_voltage_v = self.cpu_core_voltage_v().or(lhm.cpu_core_voltage_v);

        let cpu_load = lhm.cpu_load_pct.or(win_cpu_load);
        let cpu_temp = fsnap
            .temp_sensors
            .iter()
            .find(|t| t.id.to_ascii_lowercase().contains("intelcpu") || t.name.to_ascii_lowercase().contains("cpu"))
            .and_then(|t| t.temp_c)
            .or(lhm.cpu_temp_c);
        let cpu_power = pawnio_cpu_w
            .or(lhm.cpu_power_w)
            .or_else(|| cpu_load.map(|l| (15.0 + l * 0.85).clamp(15.0, 180.0)));

        let gpu_temp = nvml
            .temp_c
            .or_else(|| {
                fsnap
                    .temp_sensors
                    .iter()
                    .find(|t| t.id.to_ascii_lowercase().contains("nvapi") || t.name.to_ascii_lowercase().contains("gpu"))
                    .and_then(|t| t.temp_c)
            })
            .or(lhm.gpu_temp_c);
        let gpu_power = nvml.power_w.or(lhm.gpu_power_w);
        let gpu_load = nvml.load_pct.or(lhm.gpu_load_pct);
        let gpu_fan = fsnap
            .fan_sensors
            .iter()
            .find(|f| f.id.to_ascii_lowercase().contains("nvapi"));
        let liquid_temp = fsnap
            .temp_sensors
            .iter()
            .find(|t| t.id.to_ascii_lowercase().contains("1e71"))
            .and_then(|t| t.temp_c);

        let pc_power = match (cpu_power, gpu_power) {
            (Some(c), Some(g)) => Some(c + g + 35.0),
            (Some(c), None) => Some(c + 45.0),
            (None, Some(g)) => Some(g + 55.0),
            _ => None,
        };

        let fans = fsnap
            .fan_sensors
            .iter()
            .map(|f| rgb_core::FanTelemetryItem {
                id: f.id.clone(),
                name: f.name.clone(),
                rpm: f.rpm.map(|r| r.max(0.0).round() as u32),
                pct: f.duty_pct,
            })
            .collect();

        let disk_details = rgb_core::win_os::read_system_disk_usage();
        let disk_temp = fsnap
            .temp_sensors
            .iter()
            .find(|t| {
                let low = format!("{} {}", t.id, t.name).to_ascii_lowercase();
                low.contains("nvme") || low.contains("ssd") || low.contains("disk") || low.contains("drive")
            })
            .and_then(|t| t.temp_c)
            .or_else(rgb_core::win_os::read_system_disk_temp_c);
        let win_net = if lhm.net_download_kbps.is_none() && lhm.net_upload_kbps.is_none() {
            rgb_core::win_os::read_system_network_kbps()
        } else {
            None
        };
        let pawnio_active = self
            .fan_pawnio
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
            || is_pawnio_driver_installed();
        let lhm_active = lhm.cpu_temp_c.is_some()
            || lhm.gpu_temp_c.is_some()
            || lhm.cpu_load_pct.is_some();

        rgb_core::PcTelemetrySnapshot {
            cpu: rgb_core::CpuTelemetry {
                name: None,
                load_pct: cpu_load,
                temp_c: cpu_temp,
                power_w: cpu_power,
                clock_mhz: cpu_clock_mhz,
                core_voltage_v: cpu_core_voltage_v,
            },
            ram: rgb_core::RamTelemetry {
                used_gb: ram_details.map(|(u, _, _)| u),
                total_gb: ram_details.map(|(_, t, _)| t),
                used_pct: ram_details.map(|(_, _, p)| p).or(lhm.ram_used_pct),
            },
            gpu: rgb_core::GpuTelemetry {
                name: nvml.name,
                util_pct: gpu_load,
                temp_c: gpu_temp,
                power_w: gpu_power,
                power_limit_w: nvml.power_limit_w,
                clock_mhz: nvml.clock_mhz,
                mem_clock_mhz: nvml.mem_clock_mhz,
                vram_used_gb: nvml.vram_used_gb,
                vram_total_gb: nvml.vram_total_gb,
                fan_pct: nvml.fan_pct.or_else(|| gpu_fan.and_then(|f| f.duty_pct)),
                fan_rpm: gpu_fan.and_then(|f| f.rpm).map(|r| r.max(0.0).round() as u32),
            },
            disk: rgb_core::DiskTelemetry {
                used_gb: disk_details.map(|(u, _, _)| u),
                total_gb: disk_details.map(|(_, t, _)| t),
                used_pct: disk_details.map(|(_, _, p)| p),
                temp_c: disk_temp,
            },
            npu: rgb_core::NpuTelemetry {
                name: None,
                load_pct: lhm.npu_load_pct,
                temp_c: lhm.npu_temp_c,
            },
            network: rgb_core::NetworkTelemetry {
                name: None,
                download_kbps: lhm.net_download_kbps.or_else(|| win_net.map(|(d, _)| d)),
                upload_kbps: lhm.net_upload_kbps.or_else(|| win_net.map(|(_, u)| u)),
            },
            liquid_temp_c: liquid_temp,
            pc_power_w: pc_power,
            uptime_sec,
            fans,
            pawnio_active,
            lhm_active,
        }
    }

    pub async fn install_fan(self: &Arc<Self>) -> FanDashboardSnapshot {
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            cfg.installed = true;
            cfg.enabled = true;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.spawn_fan_worker();
        let has_curves = !self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).curves.is_empty();
        if !has_curves {
            return self.apply_fan_preset(FanPreset::ExtraSilent);
        }
        self.fan_snapshot()
    }

    pub fn apply_fan_preset(self: &Arc<Self>, preset: FanPreset) -> FanDashboardSnapshot {
        let snap_now = self.fan_snapshot();
        let ctrls: Vec<(String, String, String)> = snap_now
            .control_cards
            .iter()
            .map(|c| (c.id.clone(), c.nickname.clone(), c.backend.clone()))
            .collect();
        let updated_cfg = {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            apply_preset(&mut cfg, preset, &snap_now.temp_sensors, &snap_now.fan_sensors, &ctrls);
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
            cfg.clone()
        };
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = updated_cfg;
        snap.clone()
    }

    pub fn uninstall_fan(&self) -> FanDashboardSnapshot {
        self.stop_fan_worker_and_restore();
        let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
        cfg.installed = false;
        cfg.active_control = false;
        let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg.clone();
        snap.clone()
    }

    pub fn update_fan_config(self: &Arc<Self>, patch: FanPluginConfigPatch) -> FanDashboardSnapshot {
        let (was_active, now_installed_enabled, now_active_ctrl) = {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            let prev = cfg.active_control;
            patch.apply_to(&mut cfg);
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
            (prev, cfg.installed && cfg.enabled, cfg.active_control)
        };
        if was_active && !now_active_ctrl {
            self.restore_all_hardware_auto();
        }
        if now_installed_enabled {
            if self
                .fan_task
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_none()
            {
                self.spawn_fan_worker();
            }
        } else {
            self.stop_fan_worker_and_restore();
        }
        let cfg = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg;
        snap.clone()
    }

    pub fn import_fancontrol(self: &Arc<Self>, raw_json: &str) -> Result<FanDashboardSnapshot> {
        let imported = parse_fancontrol_json(raw_json)?;
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            *cfg = imported;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.restore_all_hardware_auto();
        self.spawn_fan_worker();
        Ok(self.fan_snapshot())
    }

    pub fn reset_fan_auto(&self) -> FanDashboardSnapshot {
        self.clear_fan_test();
        {
            let mut cfg = self.fan_cfg.write().unwrap_or_else(|e| e.into_inner());
            cfg.active_control = false;
            let _ = cfg.save(&self.plugins_dir.join("fan.json"));
        }
        self.restore_all_hardware_auto();
        let cfg = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
        snap.config = cfg;
        snap.test_status = None;
        snap.clone()
    }

    pub fn set_fan_test(
        &self,
        mode: &str,
        control_id: Option<String>,
        pct: Option<f32>,
        duration_sec: Option<u64>,
        include_pumps: bool,
    ) -> FanDashboardSnapshot {
        let now = now_epoch_sec();
        match mode {
            "global" => {
                let target_pct = pct.unwrap_or(60.0).clamp(0.0, 100.0);
                let dur = duration_sec.unwrap_or(30).clamp(5, 120);
                *self.fan_test.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(FanTestOverride::Global {
                        pct: target_pct,
                        include_pumps,
                        expires_at: now + dur,
                    });
                let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
                snap.test_status = Some(FanTestStatus {
                    mode: "global".into(),
                    target_control_id: None,
                    target_pct,
                    remaining_sec: dur as u32,
                    include_pumps,
                    rpm_deltas: HashMap::new(),
                });
                snap.clone()
            }
            "single" => {
                if let Some(cid) = control_id {
                    let target_pct = pct.unwrap_or(70.0).clamp(0.0, 100.0);
                    let dur = duration_sec.unwrap_or(20).clamp(5, 120);
                    *self.fan_test.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(FanTestOverride::Single {
                            control_id: cid.clone(),
                            pct: target_pct,
                            expires_at: now + dur,
                        });
                    let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
                    snap.test_status = Some(FanTestStatus {
                        mode: "single".into(),
                        target_control_id: Some(cid),
                        target_pct,
                        remaining_sec: dur as u32,
                        include_pumps: false,
                        rpm_deltas: HashMap::new(),
                    });
                    return snap.clone();
                }
                self.fan_snapshot()
            }
            "identify" => {
                if let Some(cid) = control_id {
                    let dur = duration_sec.unwrap_or(8).clamp(4, 30);
                    let baseline_rpm: HashMap<String, f32> = self
                        .fan_snap
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .fan_sensors
                        .iter()
                        .filter_map(|f| f.rpm.map(|r| (f.id.clone(), r)))
                        .collect();
                    *self.fan_test.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(FanTestOverride::Identify {
                            control_id: cid.clone(),
                            baseline_rpm,
                            expires_at: now + dur,
                        });
                    let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
                    snap.test_status = Some(FanTestStatus {
                        mode: "identify".into(),
                        target_control_id: Some(cid),
                        target_pct: 85.0,
                        remaining_sec: dur as u32,
                        include_pumps: false,
                        rpm_deltas: HashMap::new(),
                    });
                    return snap.clone();
                }
                self.fan_snapshot()
            }
            _ => {
                self.clear_fan_test();
                let active_ctrl = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).active_control;
                if !active_ctrl {
                    self.restore_all_hardware_auto();
                }
                let mut snap = self.fan_snap.write().unwrap_or_else(|e| e.into_inner());
                snap.test_status = None;
                snap.clone()
            }
        }
    }

    pub fn clear_fan_test(&self) {
        *self.fan_test.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn restore_all_hardware_auto(&self) {
        if let Some(ref mut nv) = *self.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            nv.restore_all_auto();
        }
        if let Some(ref mut pio) = *self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            pio.restore_all_auto();
        }
    }

    pub fn on_suspend(&self) {
        self.fan_suspended.store(true, Ordering::SeqCst);
        self.restore_all_hardware_auto();
        tracing::info!("Power suspend: restored all controlled fans to BIOS/Auto");
    }

    pub fn on_resume(self: &Arc<Self>) {
        let mgr = Arc::clone(self);
        let delay = self
            .fan_cfg
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .wake_resume_delay_sec
            .clamp(1, 15);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(delay as u64));
            if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
                pio.reinit_after_wake(&mgr.plugins_dir);
            }
            mgr.fan_suspended.store(false, Ordering::SeqCst);
            tracing::info!("Power resume: re-initialized fan hardware after {delay}s");
        });
    }

    pub fn shutdown_failsafe(&self) {
        self.stop_ha_workers();
        self.stop_fan_worker_and_restore();
        let bat = self.battery.lock().unwrap_or_else(|e| e.into_inner());
        let _ = bat.save(&self.plugins_dir.join("battery.json"));
        let fan = self.fan_cfg.read().unwrap_or_else(|e| e.into_inner());
        let _ = fan.save(&self.plugins_dir.join("fan.json"));
    }

    fn stop_fan_worker_and_restore(&self) {
        if let Some(h) = self
            .fan_task
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            h.abort();
        }
        self.restore_all_hardware_auto();
        *self.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn spawn_fan_worker(self: &Arc<Self>) {
        let mut guard = self.fan_task.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = guard.take() {
            old.abort();
        }
        let mgr = Arc::clone(self);
        let handle = tokio::spawn(async move {
            let plugins_dir = mgr.plugins_dir.clone();
            let mut evaluator = FanEvaluator::default();

            // Initialize hardware backends once asynchronously (PawnIO download never blocks UI)
            let init_cfg = mgr.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if init_cfg.enable_pawnio && is_pawnio_driver_installed() {
                if let Err(e) = ensure_pawnio_modules(&plugins_dir).await {
                    tracing::warn!("PawnIO module download note: {}", e);
                }
            }
            let (nv_opt, nz_opt, pio_opt) = tokio::task::spawn_blocking(move || {
                let nv = if init_cfg.enable_nvapi {
                    NvApiFanBackend::open().ok()
                } else {
                    None
                };
                let nz = if init_cfg.enable_nzxt {
                    let hids = rgb_hid::enumerate_hid_devices();
                    NzxtFanBackend::discover_first(&hids)
                } else {
                    None
                };
                let pio = if init_cfg.enable_pawnio && is_pawnio_driver_installed() {
                    Some(PawnIoFanBackend::open(&plugins_dir))
                } else {
                    None
                };
                (nv, nz, pio)
            })
            .await
            .unwrap_or((None, None, None));

            *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) = nv_opt;
            *mgr.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) = nz_opt;
            *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) = pio_opt;

            let mut last_tick = std::time::Instant::now();
            loop {
                let cfg = mgr.fan_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
                if !cfg.installed || !cfg.enabled {
                    break;
                }
                let dt = last_tick.elapsed().as_secs_f32().clamp(0.1, 5.0);
                last_tick = std::time::Instant::now();
                let suspended = mgr.fan_suspended.load(Ordering::SeqCst);
                let lhm = mgr.engine.lhm();

                let mgr_poll = Arc::clone(&mgr);
                let cfg_poll = cfg.clone();
                let (temps, fans, controls, backends) = tokio::task::spawn_blocking(move || {
                    let mut all_temps = Vec::new();
                    let mut all_fans = Vec::new();
                    let mut all_ctrls = Vec::new();
                    let mut bstat = HardwareBackendStatus {
                        pawnio_installed: is_pawnio_driver_installed(),
                        lhm_installed: crate::setup::check_lhm_installed(),
                        ..Default::default()
                    };

                    if let Some(ref mut nv) = *mgr_poll.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.nvapi_ready = true;
                        let (t, f) = nv.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(nv.control_descriptors());
                    }
                    if let Some(ref nz) = *mgr_poll.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.nzxt_ready = true;
                        let (t, f) = nz.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(nz.control_descriptors());
                    }
                    if let Some(ref pio) = *mgr_poll.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
                        bstat.pawnio_cpu_ready = pio.cpu_ready();
                        bstat.pawnio_superio_ready = pio.superio_ready();
                        bstat.superio_chip_name = pio.chip_name().map(str::to_string);
                        let (t, f) = pio.poll_sensors();
                        all_temps.extend(t);
                        all_fans.extend(f);
                        all_ctrls.extend(pio.control_descriptors());
                    }
                    if let Some(cpu_c) = lhm.cpu_temp_c {
                        bstat.lhm_bridge_ready = true;
                        if !all_temps.iter().any(|t| t.id.contains("/intelcpu/")) {
                            all_temps.push(TempSensorSnap {
                                id: "/intelcpu/0/temperature/1".into(),
                                name: "CPU Package (LHM)".into(),
                                source: "LHM".into(),
                                temp_c: Some(cpu_c),
                            });
                        }
                    }
                    if let Some(gpu_c) = lhm.gpu_temp_c {
                        bstat.lhm_bridge_ready = true;
                        if !all_temps.iter().any(|t| t.id.contains("NVApiWrapper")) {
                            all_temps.push(TempSensorSnap {
                                id: "NVApiWrapper/gpu0/sensor/0".into(),
                                name: "GPU Core (LHM)".into(),
                                source: "LHM".into(),
                                temp_c: Some(gpu_c),
                            });
                        }
                    }
                    if !cfg_poll.active_control {
                        bstat.note = Some("Read-Only Monitoring (Safe Mode)".into());
                    }
                    (all_temps, all_fans, all_ctrls, bstat)
                })
                .await
                .unwrap_or_default();

                let (mut actions, mut snap) =
                    evaluator.step(dt, &cfg, &temps, &fans, &controls, backends, suspended);

                // Feed native NVAPI GPU & PawnIO CPU temps as fallback into topbar telemetry
                let native_cpu = temps
                    .iter()
                    .find(|t| t.source.contains("PawnIO") && t.name.to_ascii_lowercase().contains("cpu"))
                    .and_then(|t| t.temp_c);
                let native_gpu = temps
                    .iter()
                    .find(|t| t.source == "NVAPI" && t.name.to_ascii_lowercase().contains("core"))
                    .and_then(|t| t.temp_c);
                let win_cpu_load = rgb_core::win_os::read_cpu_load_pct();
                let win_ram = rgb_core::win_os::read_ram_usage_pct();
                let (nvml_power, nvml_load) = rgb_core::win_os::read_nvml_power_and_load();
                let pawnio_cpu_w = mgr.cpu_power_w().or_else(|| {
                    win_cpu_load.map(|l| (15.0 + l * 0.85).clamp(15.0, 180.0))
                });
                let cpu_clock_mhz = rgb_core::win_os::read_cpu_clock_mhz();
                let cpu_vcore = mgr.cpu_core_voltage_v();
                mgr.engine.update_native_telemetry(
                    native_cpu,
                    native_gpu,
                    pawnio_cpu_w,
                    nvml_power,
                    win_cpu_load,
                    nvml_load,
                    win_ram,
                    cpu_clock_mhz,
                    cpu_vcore,
                );

                // Populate diagnostics (conflicting fan tools & notes)
                let mut diag = FanDiagnosticReport::default();
                let conflicts = mgr.engine.conflicts();
                for c in &conflicts {
                    let low = c.to_ascii_lowercase();
                    if low.contains("fancontrol") || low.contains("cam") || low.contains("icue") || low.contains("armoury") {
                        diag.conflicting_processes.push(c.clone());
                    }
                }
                if !snap.backends.pawnio_superio_ready && !snap.backends.nvapi_ready && !snap.backends.nzxt_ready {
                    diag.notes.push("No native fan hardware backend ready".into());
                }
                if snap.config.active_control && !diag.conflicting_processes.is_empty() {
                    diag.notes.push("Close conflicting fan tools before Active Control".into());
                }
                snap.diagnostics = diag;

                // Evaluate active Fan Tester / Identifier override (auto-expires for safety)
                let now = now_epoch_sec();
                let mut restore_after_test = false;
                let active_override = {
                    let mut tg = mgr.fan_test.lock().unwrap_or_else(|e| e.into_inner());
                    match tg.clone() {
                        Some(ov) => {
                            let exp = match &ov {
                                FanTestOverride::Global { expires_at, .. } => *expires_at,
                                FanTestOverride::Single { expires_at, .. } => *expires_at,
                                FanTestOverride::Identify { expires_at, .. } => *expires_at,
                            };
                            if now >= exp || suspended {
                                *tg = None;
                                restore_after_test = !cfg.active_control;
                                None
                            } else {
                                Some(ov)
                            }
                        }
                        None => None,
                    }
                };
                if let Some(ov) = active_override {
                    match ov {
                        FanTestOverride::Global {
                            pct,
                            include_pumps,
                            expires_at,
                        } => {
                            actions.clear();
                            for card in &snap.control_cards {
                                let is_pump = plugin_fan::is_pump_control(&card.id, &card.nickname);
                                if is_pump && !include_pumps {
                                    continue;
                                }
                                let eff_pct = if is_pump { pct.max(40.0) } else { pct };
                                actions.push(HardwareAction::SetPwm {
                                    control_id: card.id.clone(),
                                    pct: eff_pct,
                                });
                            }
                            snap.test_status = Some(FanTestStatus {
                                mode: "global".into(),
                                target_control_id: None,
                                target_pct: pct,
                                remaining_sec: expires_at.saturating_sub(now) as u32,
                                include_pumps,
                                rpm_deltas: HashMap::new(),
                            });
                        }
                        FanTestOverride::Single {
                            control_id,
                            pct,
                            expires_at,
                        } => {
                            let nick = snap
                                .control_cards
                                .iter()
                                .find(|c| c.id == control_id)
                                .map(|c| c.nickname.as_str())
                                .unwrap_or("");
                            let eff_pct = if plugin_fan::is_pump_control(&control_id, nick) {
                                pct.max(40.0)
                            } else {
                                pct
                            };
                            actions.retain(|a| !matches!(a, HardwareAction::SetPwm { control_id: cid, .. } if cid == &control_id));
                            actions.push(HardwareAction::SetPwm {
                                control_id: control_id.clone(),
                                pct: eff_pct,
                            });
                            snap.test_status = Some(FanTestStatus {
                                mode: "single".into(),
                                target_control_id: Some(control_id),
                                target_pct: eff_pct,
                                remaining_sec: expires_at.saturating_sub(now) as u32,
                                include_pumps: false,
                                rpm_deltas: HashMap::new(),
                            });
                        }
                        FanTestOverride::Identify {
                            control_id,
                            baseline_rpm,
                            expires_at,
                        } => {
                            let mut deltas = HashMap::new();
                            for f in &fans {
                                if let (Some(base), Some(cur)) = (baseline_rpm.get(&f.id), f.rpm) {
                                    deltas.insert(f.id.clone(), cur - base);
                                }
                            }
                            actions.retain(|a| !matches!(a, HardwareAction::SetPwm { control_id: cid, .. } if cid == &control_id));
                            actions.push(HardwareAction::SetPwm {
                                control_id: control_id.clone(),
                                pct: 85.0,
                            });
                            snap.test_status = Some(FanTestStatus {
                                mode: "identify".into(),
                                target_control_id: Some(control_id),
                                target_pct: 85.0,
                                remaining_sec: expires_at.saturating_sub(now) as u32,
                                include_pumps: false,
                                rpm_deltas: deltas,
                            });
                        }
                    }
                } else if restore_after_test {
                    mgr.restore_all_hardware_auto();
                }

                *mgr.fan_snap.write().unwrap_or_else(|e| e.into_inner()) = snap;

                if !actions.is_empty() {
                    let mgr_act = Arc::clone(&mgr);
                    let zero_rpm = cfg.zero_rpm_override;
                    let _ = tokio::task::spawn_blocking(move || {
                        for act in actions {
                            match act {
                                HardwareAction::SetPwm { control_id, pct } => {
                                    apply_hw_pwm(&mgr_act, &control_id, pct, zero_rpm);
                                }
                                HardwareAction::RestoreAuto { control_id } => {
                                    restore_hw_auto(&mgr_act, &control_id);
                                }
                            }
                        }
                    })
                    .await;
                }

                tokio::time::sleep(Duration::from_millis(cfg.poll_interval_ms.clamp(250, 5000))).await;
            }
        })
        .abort_handle();
        *guard = Some(handle);
    }
}

fn parse_trailing_index(id: &str) -> Option<usize> {
    id.rsplit('/').next()?.parse::<usize>().ok()
}

fn apply_hw_pwm(mgr: &PluginManager, control_id: &str, pct: f32, zero_rpm_override: bool) {
    let Some(idx) = parse_trailing_index(control_id) else {
        return;
    };
    let low = control_id.to_ascii_lowercase();
    if low.starts_with("nvapiwrapper/") {
        if let Some(ref mut nv) = *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nv.set_duty(idx, pct, zero_rpm_override);
        }
    } else if low.starts_with("/usbhid/1e71/") {
        if let Some(ref nz) = *mgr.fan_nzxt.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nz.set_duty(idx, pct);
        }
    } else if low.starts_with("/lpc/") {
        if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = pio.set_duty(idx, pct);
        }
    }
}

fn restore_hw_auto(mgr: &PluginManager, control_id: &str) {
    let Some(idx) = parse_trailing_index(control_id) else {
        return;
    };
    let low = control_id.to_ascii_lowercase();
    if low.starts_with("nvapiwrapper/") {
        if let Some(ref mut nv) = *mgr.fan_nvapi.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = nv.restore_auto(idx);
        }
    } else if low.starts_with("/lpc/") {
        if let Some(ref mut pio) = *mgr.fan_pawnio.lock().unwrap_or_else(|e| e.into_inner()) {
            let _ = pio.restore_auto(idx);
        }
    }
}

async fn run_ha_mqtt_loop(mgr: Arc<PluginManager>) {
    use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};

    let cfg = mgr.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
    if cfg.mqtt_host.trim().is_empty() {
        return;
    }
    let node = cfg.sanitized_node_id();
    let client_id = format!("rgb4all_{node}_{}", std::process::id());
    let avail_topic = format!("rgb4all/{node}/availability");
    let mut opts = MqttOptions::new(client_id, cfg.mqtt_host.trim(), cfg.mqtt_port.max(1));
    opts.set_keep_alive(Duration::from_secs(30));
    opts.set_last_will(rumqttc::LastWill::new(
        avail_topic.clone(),
        "offline",
        QoS::AtLeastOnce,
        true,
    ));
    if !cfg.mqtt_user.trim().is_empty() {
        opts.set_credentials(cfg.mqtt_user.trim(), cfg.mqtt_pass.clone());
    }

    let (client, mut eventloop) = AsyncClient::new(opts, 32);
    let _ = client
        .subscribe(format!("rgb4all/{node}/+/set"), QoS::AtMostOnce)
        .await;

    let profiles: Vec<String> = mgr
        .engine
        .profiles()
        .into_iter()
        .map(|p| p.name)
        .collect();
    let bat_list: Vec<(String, String)> = mgr
        .battery_snapshot()
        .devices
        .into_iter()
        .map(|d| {
            let slug: String = d
                .id
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                .collect();
            (slug, d.name)
        })
        .collect();

    for (topic, payload) in build_discovery_payloads(&cfg, &profiles, &bat_list) {
        let _ = client
            .publish(topic, QoS::AtLeastOnce, true, payload.to_string())
            .await;
    }

    let mgr_pub = Arc::clone(&mgr);
    let client_pub = client.clone();
    let node_pub = node.clone();
    let _pub_task = tokio::spawn(async move {
        let mut rx_pub = mgr_pub.engine.subscribe();
        let mut last_evt_pub = std::time::Instant::now() - Duration::from_secs(5);
        loop {
            let cur_cfg = mgr_pub.ha_cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
            if !cur_cfg.installed || !cur_cfg.enabled || !cur_cfg.mqtt_enabled {
                break;
            }
            let interval = cur_cfg.publish_interval_sec.clamp(2, 60) as u64;
            if cur_cfg.expose_rgb {
                publish_ha_rgb_state(&client_pub, &node_pub, &mgr_pub.engine).await;
            }
            if cur_cfg.expose_temps {
                let lhm = mgr_pub.engine.lhm();
                if let Some(c) = lhm.cpu_temp_c {
                    let _ = client_pub
                        .publish(format!("rgb4all/{node_pub}/cpu_temp/state"), QoS::AtMostOnce, false, format!("{c:.1}"))
                        .await;
                }
                if let Some(g) = lhm.gpu_temp_c {
                    let _ = client_pub
                        .publish(format!("rgb4all/{node_pub}/gpu_temp/state"), QoS::AtMostOnce, false, format!("{g:.1}"))
                        .await;
                }
                let win_cpu_load = rgb_core::win_os::read_cpu_load_pct();
                let win_ram = rgb_core::win_os::read_ram_usage_pct();
                let (nvml_power, nvml_load) = rgb_core::win_os::read_nvml_power_and_load();

                let cpu_load = lhm.cpu_load_pct.or(win_cpu_load);
                let gpu_load = nvml_load.or(lhm.gpu_load_pct);
                let ram_pct = win_ram.or(lhm.ram_used_pct);
                let gpu_w = nvml_power.or(lhm.gpu_power_w);
                let cpu_w = mgr_pub
                    .cpu_power_w()
                    .or(lhm.cpu_power_w)
                    .or_else(|| cpu_load.map(|l| (15.0 + l * 0.85).clamp(15.0, 180.0)));
                let pc_w = match (cpu_w, gpu_w) {
                    (Some(c), Some(g)) => Some(c + g + 35.0),
                    (Some(c), None) => Some(c + 45.0),
                    (None, Some(g)) => Some(g + 55.0),
                    _ => None,
                };
                for (k, val) in [
                    ("cpu_power", cpu_w),
                    ("gpu_power", gpu_w),
                    ("pc_power", pc_w),
                ] {
                    if let Some(v) = val {
                        let _ = client_pub
                            .publish(
                                format!("rgb4all/{node_pub}/{k}/state"),
                                QoS::AtMostOnce,
                                false,
                                format!("{v:.1}"),
                            )
                            .await;
                    }
                }
                for (k, val) in [
                    ("cpu_load", cpu_load),
                    ("gpu_load", gpu_load),
                    ("ram_usage", ram_pct),
                ] {
                    if let Some(v) = val {
                        let _ = client_pub
                            .publish(
                                format!("rgb4all/{node_pub}/{k}/state"),
                                QoS::AtMostOnce,
                                false,
                                format!("{v:.0}"),
                            )
                            .await;
                    }
                }
            }
            let fsnap = mgr_pub.fan_snapshot();
            if cur_cfg.expose_temps {
                if let Some(liq) = fsnap.temp_sensors.iter().find(|t| t.id.to_ascii_lowercase().contains("1e71")) {
                    if let Some(v) = liq.temp_c {
                        let _ = client_pub
                            .publish(format!("rgb4all/{node_pub}/liquid_temp/state"), QoS::AtMostOnce, false, format!("{v:.1}"))
                            .await;
                    }
                }
            }
            if cur_cfg.expose_fan {
                let _ = client_pub
                    .publish(
                        format!("rgb4all/{node_pub}/fan_active/state"),
                        QoS::AtMostOnce,
                        false,
                        if fsnap.config.active_control { "ON" } else { "OFF" },
                    )
                    .await;
                let preset_name = match fsnap.config.active_preset {
                    Some(FanPreset::ExtraSilent) => "Extra Silent",
                    Some(FanPreset::Silent) => "Silent",
                    Some(FanPreset::Medium) => "Medium",
                    Some(FanPreset::High) => "High",
                    None if fsnap.config.active_control => "Extra Silent",
                    None => "BIOS / Auto",
                };
                let _ = client_pub
                    .publish(format!("rgb4all/{node_pub}/fan_preset/state"), QoS::AtMostOnce, false, preset_name)
                    .await;
                for c in &fsnap.control_cards {
                    if let Some(rpm) = c.rpm {
                        let n = c.nickname.to_ascii_lowercase();
                        let topic_key = if n.contains("pump") {
                            Some("pump_rpm")
                        } else if n.contains("aio") {
                            Some("aio_fan_rpm")
                        } else if n.contains("4080") || n.contains("gpu") {
                            Some("gpu_fan_rpm")
                        } else {
                            None
                        };
                        if let Some(k) = topic_key {
                            let _ = client_pub
                                .publish(format!("rgb4all/{node_pub}/{k}/state"), QoS::AtMostOnce, false, format!("{rpm:.0}"))
                                .await;
                        }
                    }
                }
            }
            if cur_cfg.expose_battery {
                for d in mgr_pub.battery_snapshot().devices {
                    if let Some(pct) = d.percent {
                        let slug: String = d
                            .id
                            .chars()
                            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                            .collect();
                        let _ = client_pub
                            .publish(format!("rgb4all/{node_pub}/bat_{slug}/state"), QoS::AtMostOnce, false, format!("{pct}"))
                            .await;
                    }
                }
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(interval)) => {}
                ev = rx_pub.recv() => {
                    if ev.is_ok() && last_evt_pub.elapsed() >= Duration::from_millis(200) {
                        last_evt_pub = std::time::Instant::now();
                        if cur_cfg.expose_rgb {
                            publish_ha_rgb_state(&client_pub, &node_pub, &mgr_pub.engine).await;
                        }
                    }
                }
            }
        }
    });

    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                mgr.ha_snap.write().unwrap_or_else(|e| e.into_inner()).mqtt_connected = true;
                let _ = client
                    .publish(avail_topic.clone(), QoS::AtLeastOnce, true, "online")
                    .await;
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                if let Some(cmd) = parse_inbound_command(&node, &p.topic, &p.payload) {
                    match cmd {
                        HaInboundCommand::SetRgbPower(on) => {
                            mgr.engine.set_master_power(on);
                            publish_ha_rgb_state(&client, &node, &mgr.engine).await;
                        }
                        HaInboundCommand::SetRgbColor { r, g, b, brightness } => {
                            mgr.engine.set_all(
                                rgb_core::Effect::Static { color: rgb_core::RgbColor::new(r, g, b) },
                                brightness,
                            );
                            publish_ha_rgb_state(&client, &node, &mgr.engine).await;
                        }
                        HaInboundCommand::SetRgbBrightness(bri) => {
                            mgr.engine.set_global_brightness(bri);
                            publish_ha_rgb_state(&client, &node, &mgr.engine).await;
                        }
                        HaInboundCommand::ApplyProfile(name) => {
                            let _ = mgr.engine.apply_profile(&name);
                            publish_ha_rgb_state(&client, &node, &mgr.engine).await;
                        }
                        HaInboundCommand::ApplyFanPreset(name) => match name.as_str() {
                            "Extra Silent" => { mgr.apply_fan_preset(FanPreset::ExtraSilent); }
                            "Silent" => { mgr.apply_fan_preset(FanPreset::Silent); }
                            "Medium" => { mgr.apply_fan_preset(FanPreset::Medium); }
                            "High" => { mgr.apply_fan_preset(FanPreset::High); }
                            _ => { mgr.reset_fan_auto(); }
                        },
                        HaInboundCommand::SetFanActive(on) => {
                            mgr.update_fan_config(FanPluginConfigPatch {
                                active_control: Some(on),
                                ..Default::default()
                            });
                        }
                    }
                }
            }
            Ok(_) => {}
            Err(e) => {
                mgr.ha_snap.write().unwrap_or_else(|e| e.into_inner()).mqtt_connected = false;
                tracing::warn!("HA MQTT error: {}", e);
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
    #[allow(unreachable_code)]
    _pub_task.abort();
}

#[cfg(windows)]
static GLOBAL_PLUGINS: std::sync::OnceLock<Arc<PluginManager>> = std::sync::OnceLock::new();

#[cfg(windows)]
unsafe extern "system" fn console_ctrl_handler(_ctrl_type: u32) -> i32 {
    if let Some(mgr) = GLOBAL_PLUGINS.get() {
        mgr.shutdown_failsafe();
    }
    0
}

#[cfg(windows)]
unsafe extern "system" fn power_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION,
    };
    const PBT_APMSUSPEND: usize = 0x0004;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

    if msg == WM_POWERBROADCAST {
        if let Some(mgr) = GLOBAL_PLUGINS.get() {
            if wparam == PBT_APMSUSPEND {
                mgr.on_suspend();
            } else if wparam == PBT_APMRESUMEAUTOMATIC {
                mgr.on_resume();
            }
        }
        return 1;
    }
    if msg == WM_QUERYENDSESSION || msg == WM_ENDSESSION {
        if let Some(mgr) = GLOBAL_PLUGINS.get() {
            mgr.shutdown_failsafe();
        }
        return 1;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn start_power_and_ctrl_hooks(mgr: Arc<PluginManager>) {
    #[cfg(windows)]
    {
        if GLOBAL_PLUGINS.set(mgr).is_err() {
            return;
        }
        unsafe {
            windows_sys::Win32::System::Console::SetConsoleCtrlHandler(
                Some(console_ctrl_handler),
                1,
            );
        }
        std::thread::spawn(|| unsafe {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, TranslateMessage,
                MSG, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            };
            let class_name: Vec<u16> = OsStr::new("rgb4allPowerWatcher")
                .encode_wide()
                .chain(Some(0))
                .collect();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(power_wnd_proc),
                lpszClassName: class_name.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            let _hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = mgr;
    }
}

async fn publish_ha_rgb_state(
    client: &rumqttc::AsyncClient,
    node: &str,
    engine: &RgbEngine,
) {
    use rumqttc::QoS;
    let on = engine.master_power();
    let (col, bri) = pick_sync_rgb(engine);
    let rgb_json = serde_json::json!({
        "state": if on { "ON" } else { "OFF" },
        "color_mode": "rgb",
        "brightness": ((bri.min(100) as f32 / 100.0) * 255.0).round() as u8,
        "color": { "r": col.r, "g": col.g, "b": col.b },
    });
    let _ = client
        .publish(
            format!("rgb4all/{node}/rgb/state"),
            QoS::AtMostOnce,
            false,
            rgb_json.to_string(),
        )
        .await;
    if let Some(p) = engine.active_profile() {
        let _ = client
            .publish(
                format!("rgb4all/{node}/profile/state"),
                QoS::AtMostOnce,
                false,
                p,
            )
            .await;
    }
}

fn pick_sync_rgb(engine: &RgbEngine) -> (rgb_core::RgbColor, u8) {
    let snaps = engine.snapshots();
    snaps
        .iter()
        .find(|d| !d.info.zones.is_empty() && d.state.enabled && !d.offloaded)
        .or_else(|| snaps.iter().find(|d| !d.info.zones.is_empty() && d.state.enabled))
        .map(|d| (d.current_color, d.state.brightness))
        .unwrap_or((rgb_core::RgbColor::new(0, 180, 255), 80))
}

fn color_delta(a: rgb_core::RgbColor, b: rgb_core::RgbColor) -> u16 {
    (a.r.abs_diff(b.r) as u16) + (a.g.abs_diff(b.g) as u16) + (a.b.abs_diff(b.b) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugin_battery::{BatteryChargeState, BatteryDeviceCard};
    use rgb_core::{DeviceBrand, DeviceKind};

    fn sample_card(id: &str, pct: Option<u8>, state: BatteryChargeState) -> BatteryDeviceCard {
        BatteryDeviceCard {
            id: id.to_string(),
            name: id.to_string(),
            brand: DeviceBrand::Logitech,
            kind: DeviceKind::Mouse,
            percent: pct,
            voltage_mv: None,
            state,
            connection: "LIGHTSPEED".into(),
            last_seen_epoch_sec: 100,
            history: Vec::new(),
            drain_pct_per_hr: None,
            est_hours_left: None,
            low_battery_alert: false,
        }
    }

    #[test]
    fn battery_signature_detects_state_and_percent_changes_only() {
        let mut st1 = BatteryPluginState::default();
        st1.devices.push(sample_card("g903", Some(80), BatteryChargeState::Discharging));
        let sig1 = battery_snapshot_signature(&st1);

        // Changing timestamp alone does not dirty the signature
        let mut st_same = st1.clone();
        st_same.last_poll_epoch_sec = Some(999);
        st_same.devices[0].last_seen_epoch_sec = 999;
        assert_eq!(sig1, battery_snapshot_signature(&st_same));

        // Changing percent or sleep/charge state dirties the signature
        let mut st_pct = st1.clone();
        st_pct.devices[0].percent = Some(79);
        assert_ne!(sig1, battery_snapshot_signature(&st_pct));

        let mut st_sleep = st1.clone();
        st_sleep.devices[0].state = BatteryChargeState::Sleeping;
        assert_ne!(sig1, battery_snapshot_signature(&st_sleep));
    }
}
