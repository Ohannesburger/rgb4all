use crate::device::BoxedDevice;
use crate::lhm::{poll_lhm, LhmSnapshot};
use crate::types::{
    AppConfig, DeviceSnapshot, DeviceState, Effect, PersistedState, Profile, RgbColor,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, Notify};

#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "event", content = "data")]
pub enum EngineEvent {
    StateUpdated,
}

struct ManagedDevice {
    device: BoxedDevice,
    state: DeviceState,
    last_color: RgbColor,
}

pub struct RgbEngine {
    devices: Mutex<Vec<ManagedDevice>>,
    config: Mutex<AppConfig>,
    active_profile: Mutex<Option<String>>,
    master_power: Mutex<bool>,
    lhm_snapshot: Mutex<LhmSnapshot>,
    state_path: Option<PathBuf>,
    notify: Arc<Notify>,
    events_tx: broadcast::Sender<EngineEvent>,
}

impl RgbEngine {
    pub fn new(
        devices: Vec<BoxedDevice>,
        config: AppConfig,
        state_path: Option<PathBuf>,
    ) -> Arc<Self> {
        let persisted = state_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<PersistedState>(&raw).ok());

        let default_effect = config.default_effect.clone();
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
                }
            })
            .collect();

        let (events_tx, _) = broadcast::channel(64);
        let engine = Arc::new(Self {
            devices: Mutex::new(managed),
            config: Mutex::new(config),
            active_profile: Mutex::new(persisted.as_ref().and_then(|ps| ps.active_profile.clone())),
            master_power: Mutex::new(persisted.as_ref().map(|ps| ps.master_power).unwrap_or(true)),
            lhm_snapshot: Mutex::new(LhmSnapshot::default()),
            state_path,
            notify: Arc::new(Notify::new()),
            events_tx,
        });

        engine.apply_static_now(true);
        engine
    }

    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.events_tx.subscribe()
    }

    pub fn snapshots(&self) -> Vec<DeviceSnapshot> {
        let guard = self.devices.lock().unwrap();
        guard
            .iter()
            .map(|m| DeviceSnapshot {
                info: m.device.info(),
                state: m.state.clone(),
                current_color: m.last_color,
            })
            .collect()
    }

    pub fn profiles(&self) -> Vec<Profile> {
        self.config.lock().unwrap().profiles.clone()
    }

    pub fn active_profile(&self) -> Option<String> {
        self.active_profile.lock().unwrap().clone()
    }

    pub fn master_power(&self) -> bool {
        *self.master_power.lock().unwrap()
    }

    pub fn lhm(&self) -> LhmSnapshot {
        self.lhm_snapshot.lock().unwrap().clone()
    }

    pub fn set_master_power(&self, on: bool) {
        *self.master_power.lock().unwrap() = on;
        self.apply_static_now(true);
        self.persist_state();
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn set_all(&self, effect: Effect, brightness: Option<u8>) {
        *self.master_power.lock().unwrap() = !matches!(effect, Effect::Off);
        *self.active_profile.lock().unwrap() = None;
        {
            let mut guard = self.devices.lock().unwrap();
            for m in guard.iter_mut() {
                m.state.effect = effect.clone();
                if let Some(b) = brightness {
                    m.state.brightness = b.min(100);
                }
            }
        }
        self.apply_static_now(true);
        self.persist_state();
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn set_device_state(&self, device_id: &str, state: DeviceState) -> bool {
        let mut found = false;
        {
            let mut guard = self.devices.lock().unwrap();
            for m in guard.iter_mut() {
                if m.device.id() == device_id {
                    m.state = state;
                    found = true;
                    break;
                }
            }
        }
        if found {
            *self.active_profile.lock().unwrap() = None;
            self.apply_static_now(true);
            self.persist_state();
            self.notify.notify_one();
            let _ = self.events_tx.send(EngineEvent::StateUpdated);
        }
        found
    }

    pub fn apply_profile(&self, name: &str) -> bool {
        let profile = {
            let cfg = self.config.lock().unwrap();
            cfg.profiles
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .cloned()
        };
        let Some(p) = profile else {
            return false;
        };

        *self.master_power.lock().unwrap() = !matches!(p.effect, Effect::Off);
        *self.active_profile.lock().unwrap() = Some(p.name.clone());
        {
            let mut guard = self.devices.lock().unwrap();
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
        self.notify.notify_one();
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
        true
    }

    fn persist_state(&self) {
        let Some(ref path) = self.state_path else {
            return;
        };
        let master_power = *self.master_power.lock().unwrap();
        let active_profile = self.active_profile.lock().unwrap().clone();
        let devices = {
            let guard = self.devices.lock().unwrap();
            guard
                .iter()
                .map(|m| (m.device.id().to_string(), m.state.clone()))
                .collect::<HashMap<_, _>>()
        };
        let snapshot = PersistedState {
            master_power,
            active_profile,
            devices,
        };
        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() {
                if std::fs::rename(&tmp, path).is_err() {
                    let _ = std::fs::write(path, json);
                    let _ = std::fs::remove_file(&tmp);
                }
            }
        }
    }

    pub fn upsert_profile(&self, profile: Profile) {
        let mut cfg = self.config.lock().unwrap();
        if let Some(existing) = cfg
            .profiles
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(&profile.name))
        {
            *existing = profile;
        } else {
            cfg.profiles.push(profile);
        }
        let _ = self.events_tx.send(EngineEvent::StateUpdated);
    }

    pub fn save_config(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let cfg = self.config.lock().unwrap();
        cfg.save(path)
    }

    fn apply_static_now(&self, force: bool) {
        let power = *self.master_power.lock().unwrap();
        let lhm = self.lhm_snapshot.lock().unwrap().clone();
        let mut guard = self.devices.lock().unwrap();
        for m in guard.iter_mut() {
            if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                if force || m.last_color != RgbColor::BLACK {
                    if let Err(e) = m.device.set_off() {
                        tracing::warn!("set_off({}) failed: {}", m.device.id(), e);
                    }
                    m.last_color = RgbColor::BLACK;
                }
                continue;
            }
            if !m.state.effect.is_animated() {
                let color = eval_effect(&m.state.effect, 0.0, &lhm).scale(m.state.brightness);
                if force || color != m.last_color {
                    let res = if force {
                        m.device.set_color_immediate(color)
                    } else {
                        m.device.set_color(color)
                    };
                    if let Err(e) = res {
                        tracing::warn!("set_color({}) failed: {}", m.device.id(), e);
                    }
                    m.last_color = color;
                }
            }
        }
    }

    fn refresh_keepalive_devices(&self) {
        let power = *self.master_power.lock().unwrap();
        let lhm = self.lhm_snapshot.lock().unwrap().clone();
        let mut guard = self.devices.lock().unwrap();
        for m in guard.iter_mut() {
            if !m.device.needs_keepalive() {
                if m.device.has_idle_poll() {
                    let desired = if !power || !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                        RgbColor::BLACK
                    } else {
                        m.last_color
                    };
                    m.device.poll_idle(desired);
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

    pub async fn run_loop(self: Arc<Self>) {
        let (fps, lhm_url) = {
            let cfg = self.config.lock().unwrap();
            (cfg.server.fps.clamp(1, 60), cfg.server.lhm_url.clone())
        };
        let frame_dt = Duration::from_secs_f64(1.0 / (fps as f64));
        let keepalive_dt = Duration::from_millis(150);
        let start = Instant::now();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap_or_default();
        let mut last_lhm = Instant::now() - Duration::from_secs(10);
        let mut last_keepalive = Instant::now();

        loop {
            let (any_animated, needs_temp, any_keepalive, any_idle_poll) = {
                let power = *self.master_power.lock().unwrap();
                let guard = self.devices.lock().unwrap();
                let keepalive = guard.iter().any(|m| m.device.needs_keepalive());
                let idle_poll = guard.iter().any(|m| m.device.has_idle_poll());
                if !power {
                    (false, false, keepalive, idle_poll)
                } else {
                    let anim = guard
                        .iter()
                        .any(|m| m.state.enabled && m.state.effect.is_animated());
                    let temp = guard.iter().any(|m| {
                        m.state.enabled && matches!(m.state.effect, Effect::TempReactive { .. })
                    });
                    (anim, temp, keepalive, idle_poll)
                }
            };

            if !any_animated && !any_keepalive && !any_idle_poll {
                // Zero-CPU idle wait until state changes
                self.notify.notified().await;
                continue;
            }

            if !any_animated && (any_keepalive || any_idle_poll) {
                let wait_dt = if any_keepalive {
                    keepalive_dt
                } else {
                    Duration::from_millis(1500)
                };
                tokio::select! {
                    _ = tokio::time::sleep(wait_dt) => {
                        self.refresh_keepalive_devices();
                        last_keepalive = Instant::now();
                    }
                    _ = self.notify.notified() => {}
                }
                continue;
            }

            if needs_temp && last_lhm.elapsed() >= Duration::from_secs(2) {
                if let Some(snap) = poll_lhm(&client, &lhm_url).await {
                    *self.lhm_snapshot.lock().unwrap() = snap;
                }
                last_lhm = Instant::now();
            }

            let t = start.elapsed().as_secs_f32();
            let do_keepalive = last_keepalive.elapsed() >= keepalive_dt;
            let lhm = self.lhm_snapshot.lock().unwrap().clone();
            {
                let mut guard = self.devices.lock().unwrap();
                for m in guard.iter_mut() {
                    if !m.state.enabled || matches!(m.state.effect, Effect::Off) {
                        if do_keepalive && m.device.needs_keepalive() {
                            let _ = m.device.set_off();
                            m.last_color = RgbColor::BLACK;
                        }
                        continue;
                    }
                    if m.state.effect.is_animated() {
                        let color = eval_effect(&m.state.effect, t, &lhm).scale(m.state.brightness);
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
            if do_keepalive {
                last_keepalive = Instant::now();
            }

            tokio::select! {
                _ = tokio::time::sleep(frame_dt) => {}
                _ = self.notify.notified() => {}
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
    }
}
