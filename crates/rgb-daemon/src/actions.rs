use rgb_core::{
    ButtonAction, DivertedInputEvent, MouseTuningPatch, RgbEngine, ThumbWheelConfig,
    ThumbWheelMode,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

const VK_TAB: u16 = 0x09;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12; // Alt
const VK_LWIN: u16 = 0x5B;
const VK_F5: u16 = 0x74;
const VK_VOLUME_MUTE: u16 = 0xAD;
const VK_VOLUME_DOWN: u16 = 0xAE;
const VK_VOLUME_UP: u16 = 0xAF;
const VK_MEDIA_NEXT_TRACK: u16 = 0xB0;
const VK_MEDIA_PREV_TRACK: u16 = 0xB1;
const VK_MEDIA_PLAY_PAUSE: u16 = 0xB3;

type ActionMap = HashMap<String, HashMap<u16, ButtonAction>>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedActions {
    #[serde(default)]
    normal: ActionMap,
    #[serde(default)]
    gshift: ActionMap,
    #[serde(default)]
    thumbwheel: HashMap<String, ThumbWheelConfig>,
}

fn parse_persisted_actions(raw: &str) -> PersistedActions {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(obj) = v.as_object() {
            if obj.contains_key("normal")
                || obj.contains_key("gshift")
                || obj.contains_key("thumbwheel")
            {
                if let Ok(p) = serde_json::from_value::<PersistedActions>(v) {
                    return p;
                }
            } else if let Ok(flat) = serde_json::from_value::<ActionMap>(v) {
                return PersistedActions {
                    normal: flat,
                    gshift: ActionMap::new(),
                    thumbwheel: HashMap::new(),
                };
            }
        }
    }
    PersistedActions::default()
}

fn action_needs_divert(a: &ButtonAction) -> bool {
    matches!(
        a,
        ButtonAction::Preset { .. }
            | ButtonAction::Shortcut { .. }
            | ButtonAction::GShiftHold
            | ButtonAction::Macro { .. }
            | ButtonAction::Gesture { .. }
    )
}

fn action_needs_rawxy(a: &ButtonAction) -> bool {
    matches!(
        a,
        ButtonAction::Gesture {
            up,
            down,
            left,
            right,
            ..
        } if !matches!(up.as_ref(), ButtonAction::Default)
            || !matches!(down.as_ref(), ButtonAction::Default)
            || !matches!(left.as_ref(), ButtonAction::Default)
            || !matches!(right.as_ref(), ButtonAction::Default)
    )
}

fn resolve_gesture_action(gesture: &ButtonAction, acc_dx: i32, acc_dy: i32) -> &ButtonAction {
    if let ButtonAction::Gesture {
        click,
        up,
        down,
        left,
        right,
        threshold,
    } = gesture
    {
        let thresh = (*threshold).clamp(10, 1200);
        let ax = acc_dx.abs();
        let ay = acc_dy.abs();
        if ax < thresh && ay < thresh {
            click.as_ref()
        } else if ax >= ay {
            if acc_dx < 0 {
                left.as_ref()
            } else {
                right.as_ref()
            }
        } else if acc_dy < 0 {
            up.as_ref()
        } else {
            down.as_ref()
        }
    } else {
        gesture
    }
}

struct GestureHoldState {
    cid: u16,
    action: ButtonAction,
    acc_dx: i32,
    acc_dy: i32,
    pressed_at: Instant,
}

fn diverted_poll_interval_ms(
    gshift_held_empty: bool,
    system_idle: Option<Duration>,
    since_last_event: Duration,
) -> u64 {
    if !gshift_held_empty {
        return 25;
    }
    let idle = match system_idle {
        Some(d) => d >= Duration::from_secs(45),
        None => since_last_event >= Duration::from_secs(45),
    };
    if idle {
        100
    } else {
        25
    }
}

pub struct ButtonActionManager {
    path: PathBuf,
    layers: RwLock<PersistedActions>,
}

impl ButtonActionManager {
    pub fn load_default() -> Arc<Self> {
        let base_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        let path = base_dir.join("plugins").join("logitech_actions.json");
        let layers = std::fs::read_to_string(&path)
            .ok()
            .map(|s| parse_persisted_actions(&s))
            .unwrap_or_default();
        Arc::new(Self {
            path,
            layers: RwLock::new(layers),
        })
    }

    pub fn get_device_actions(&self, device_id: &str, layer: u8) -> HashMap<u16, ButtonAction> {
        let guard = self.layers.read().unwrap_or_else(|e| e.into_inner());
        let map = if layer == 1 { &guard.gshift } else { &guard.normal };
        map.get(device_id).cloned().unwrap_or_default()
    }

    pub fn set_action(
        &self,
        engine: &RgbEngine,
        device_id: &str,
        cid: u16,
        layer: u8,
        action: ButtonAction,
    ) -> anyhow::Result<HashMap<u16, ButtonAction>> {
        let is_gshift = layer == 1;
        let (updated, patch) = {
            let mut guard = self.layers.write().unwrap_or_else(|e| e.into_inner());
            {
                let map = if is_gshift {
                    &mut guard.gshift
                } else {
                    &mut guard.normal
                };
                let entry = map.entry(device_id.to_string()).or_default();
                if matches!(action, ButtonAction::Default) {
                    entry.remove(&cid);
                } else {
                    entry.insert(cid, action);
                }
                if entry.is_empty() {
                    map.remove(device_id);
                }
            }
            self.persist_locked(&guard);

            let normal_act = guard.normal.get(device_id).and_then(|m| m.get(&cid));
            let gshift_act = guard.gshift.get(device_id).and_then(|m| m.get(&cid));
            let any_divert = normal_act.is_some_and(action_needs_divert)
                || gshift_act.is_some_and(action_needs_divert);
            let any_rawxy = normal_act.is_some_and(action_needs_rawxy)
                || gshift_act.is_some_and(action_needs_rawxy);
            let hw_remap = match normal_act {
                Some(ButtonAction::HardwareRemap { target_cid }) => Some(*target_cid),
                _ => None,
            };
            let patch = if any_divert {
                MouseTuningPatch {
                    divert_cid_rawxy: Some((cid, true, any_rawxy)),
                    ..Default::default()
                }
            } else if hw_remap.is_some() {
                MouseTuningPatch {
                    divert_cid_rawxy: Some((cid, false, false)),
                    button_remap: Some((cid, hw_remap)),
                    ..Default::default()
                }
            } else {
                MouseTuningPatch {
                    button_remap: Some((cid, None)),
                    divert_cid_rawxy: Some((cid, false, false)),
                    ..Default::default()
                }
            };
            let out = if is_gshift {
                guard.gshift.get(device_id).cloned().unwrap_or_default()
            } else {
                guard.normal.get(device_id).cloned().unwrap_or_default()
            };
            (out, patch)
        };
        let _ = engine.set_mouse_tuning_patch(device_id, &patch);
        Ok(updated)
    }

    pub fn get_thumbwheel(&self, device_id: &str) -> ThumbWheelConfig {
        let guard = self.layers.read().unwrap_or_else(|e| e.into_inner());
        guard.thumbwheel.get(device_id).cloned().unwrap_or_default()
    }

    pub fn set_thumbwheel(
        &self,
        engine: &RgbEngine,
        device_id: &str,
        cfg: ThumbWheelConfig,
    ) -> anyhow::Result<ThumbWheelConfig> {
        let patch = MouseTuningPatch {
            thumbwheel_divert: Some(cfg.mode != ThumbWheelMode::Native),
            thumbwheel_inverted: Some(cfg.inverted),
            ..Default::default()
        };
        engine.set_mouse_tuning_patch(device_id, &patch)?;
        let mut guard = self.layers.write().unwrap_or_else(|e| e.into_inner());
        if cfg == ThumbWheelConfig::default() {
            guard.thumbwheel.remove(device_id);
        } else {
            guard.thumbwheel.insert(device_id.to_string(), cfg.clone());
        }
        self.persist_locked(&guard);
        Ok(cfg)
    }

    pub fn sync_thumbwheel_inverted(&self, device_id: &str, inverted: bool) {
        let mut guard = self.layers.write().unwrap_or_else(|e| e.into_inner());
        let mut cfg = guard.thumbwheel.get(device_id).cloned().unwrap_or_default();
        if cfg.inverted == inverted {
            return;
        }
        cfg.inverted = inverted;
        if cfg == ThumbWheelConfig::default() {
            guard.thumbwheel.remove(device_id);
        } else {
            guard.thumbwheel.insert(device_id.to_string(), cfg);
        }
        self.persist_locked(&guard);
    }

    pub fn apply_saved_to_devices(&self, engine: &RgbEngine) {
        let snapshot = self.layers.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut dev_ids: HashSet<String> = snapshot.normal.keys().cloned().collect();
        dev_ids.extend(snapshot.gshift.keys().cloned());
        for dev_id in dev_ids {
            let norm_map = snapshot.normal.get(&dev_id);
            let gs_map = snapshot.gshift.get(&dev_id);
            let mut cids: HashSet<u16> = HashSet::new();
            if let Some(m) = norm_map {
                cids.extend(m.keys().copied());
            }
            if let Some(m) = gs_map {
                cids.extend(m.keys().copied());
            }
            for cid in cids {
                let normal_act = norm_map.and_then(|m| m.get(&cid));
                let gshift_act = gs_map.and_then(|m| m.get(&cid));
                let any_divert = normal_act.is_some_and(action_needs_divert)
                    || gshift_act.is_some_and(action_needs_divert);
                let any_rawxy = normal_act.is_some_and(action_needs_rawxy)
                    || gshift_act.is_some_and(action_needs_rawxy);
                if any_divert {
                    let _ = engine.set_mouse_tuning_patch(
                        &dev_id,
                        &MouseTuningPatch {
                            divert_cid_rawxy: Some((cid, true, any_rawxy)),
                            ..Default::default()
                        },
                    );
                } else if let Some(ButtonAction::HardwareRemap { target_cid }) = normal_act {
                    let _ = engine.set_mouse_tuning_patch(
                        &dev_id,
                        &MouseTuningPatch {
                            divert_cid_rawxy: Some((cid, false, false)),
                            button_remap: Some((cid, Some(*target_cid))),
                            ..Default::default()
                        },
                    );
                }
            }
        }
        for (dev_id, cfg) in snapshot.thumbwheel {
            let _ = engine.set_mouse_tuning_patch(
                &dev_id,
                &MouseTuningPatch {
                    thumbwheel_divert: Some(cfg.mode != ThumbWheelMode::Native),
                    thumbwheel_inverted: Some(cfg.inverted),
                    ..Default::default()
                },
            );
        }
    }

    pub fn has_diverted_actions(&self) -> bool {
        let guard = self.layers.read().unwrap_or_else(|e| e.into_inner());
        let normal_div = guard.normal.values().any(|m| m.values().any(action_needs_divert));
        let tw_div = guard
            .thumbwheel
            .values()
            .any(|tw| tw.mode != ThumbWheelMode::Native);
        normal_div || guard.gshift.values().any(|m| !m.is_empty()) || tw_div
    }

    pub fn start_worker(self: &Arc<Self>, engine: Arc<RgbEngine>) {
        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let mgr_init = Arc::clone(&mgr);
            let eng_init = Arc::clone(&engine);
            let _ = tokio::task::spawn_blocking(move || mgr_init.apply_saved_to_devices(&eng_init)).await;

            let mut gshift_held: HashSet<(String, u16)> = HashSet::new();
            let mut active_gesture: HashMap<String, GestureHoldState> = HashMap::new();
            let mut tw_accum: HashMap<String, i32> = HashMap::new();
            let mut last_event_at = std::time::Instant::now();

            loop {
                if !mgr.has_diverted_actions() {
                    gshift_held.clear();
                    active_gesture.clear();
                    tw_accum.clear();
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    continue;
                }
                let eng = Arc::clone(&engine);
                let events = tokio::task::spawn_blocking(move || eng.poll_diverted_input_events())
                    .await
                    .unwrap_or_default();
                if !events.is_empty() {
                    last_event_at = std::time::Instant::now();
                    let guard = mgr.layers.read().unwrap_or_else(|e| e.into_inner());
                    for (dev_id, ev) in events {
                        match ev {
                            DivertedInputEvent::Button { cid, pressed } => {
                                if !pressed {
                                    gshift_held.remove(&(dev_id.clone(), cid));
                                    if let Some(st) = active_gesture.get(&dev_id) {
                                        if st.cid == cid {
                                            if let Some(st) = active_gesture.remove(&dev_id) {
                                                // Quick-click guard (<180ms): treat brief clicks as pure Click despite micro hand movement
                                                let quick_click = st.pressed_at.elapsed() < Duration::from_millis(180);
                                                let resolved = if quick_click {
                                                    if let ButtonAction::Gesture { ref click, .. } = st.action {
                                                        (**click).clone()
                                                    } else {
                                                        st.action.clone()
                                                    }
                                                } else {
                                                    resolve_gesture_action(&st.action, st.acc_dx, st.acc_dy).clone()
                                                };
                                                if !matches!(resolved, ButtonAction::Default) {
                                                    let eng_exec = Arc::clone(&engine);
                                                    std::thread::spawn(move || {
                                                        execute_action(&resolved, &eng_exec);
                                                    });
                                                }
                                            }
                                        }
                                    }
                                    continue;
                                }
                                let normal_act = guard.normal.get(&dev_id).and_then(|m| m.get(&cid));
                                if matches!(normal_act, Some(ButtonAction::GShiftHold)) {
                                    gshift_held.insert((dev_id, cid));
                                    continue;
                                }
                                let action_opt = if !gshift_held.is_empty() {
                                    guard
                                        .gshift
                                        .get(&dev_id)
                                        .and_then(|m| m.get(&cid))
                                        .or(normal_act)
                                } else {
                                    normal_act
                                };
                                if let Some(action) = action_opt.cloned() {
                                    if matches!(action, ButtonAction::Gesture { .. }) {
                                        active_gesture.insert(
                                            dev_id,
                                            GestureHoldState {
                                                cid,
                                                action,
                                                acc_dx: 0,
                                                acc_dy: 0,
                                                pressed_at: Instant::now(),
                                            },
                                        );
                                    } else {
                                        let eng_exec = Arc::clone(&engine);
                                        std::thread::spawn(move || {
                                            execute_action(&action, &eng_exec);
                                        });
                                    }
                                }
                            }
                            DivertedInputEvent::RawXy { dx, dy } => {
                                if let Some(st) = active_gesture.get_mut(&dev_id) {
                                    st.acc_dx = st.acc_dx.saturating_add(dx as i32);
                                    st.acc_dy = st.acc_dy.saturating_add(dy as i32);
                                }
                            }
                            DivertedInputEvent::ThumbWheel {
                                rotation, status, ..
                            } => {
                                let Some(tw_cfg) = guard.thumbwheel.get(&dev_id).cloned() else {
                                    continue;
                                };
                                if tw_cfg.mode == ThumbWheelMode::Native {
                                    continue;
                                }
                                if rotation == 0 && (status == 0 || status == 3) {
                                    tw_accum.insert(dev_id, 0);
                                    continue;
                                }
                                let acc = tw_accum.entry(dev_id).or_insert(0);
                                *acc = acc.saturating_add(rotation as i32);
                                let step = (tw_cfg.step_threshold.max(1)) as i32;
                                let mut steps_to_run = Vec::new();
                                while acc.abs() >= step && steps_to_run.len() < 8 {
                                    let positive = *acc > 0;
                                    if positive {
                                        *acc -= step;
                                    } else {
                                        *acc += step;
                                    }
                                    steps_to_run.push(positive);
                                }
                                if !steps_to_run.is_empty() {
                                    let eng_exec = Arc::clone(&engine);
                                    std::thread::spawn(move || {
                                        for positive in steps_to_run {
                                            execute_thumbwheel_step(&tw_cfg, positive, &eng_exec);
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
                let interval_ms = diverted_poll_interval_ms(
                    gshift_held.is_empty() && active_gesture.is_empty(),
                    rgb_core::win_os::system_idle_duration(),
                    last_event_at.elapsed(),
                );
                tokio::time::sleep(Duration::from_millis(interval_ms)).await;
            }
        });
    }

    fn persist_locked(&self, layers: &PersistedActions) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(layers) {
            let _ = std::fs::write(&self.path, raw);
        }
    }
}

fn execute_thumbwheel_step(cfg: &ThumbWheelConfig, positive: bool, engine: &RgbEngine) {
    use rgb_core::win_os::{send_key_chord, send_key_event, send_mouse_wheel};
    match cfg.mode {
        ThumbWheelMode::Native => {}
        ThumbWheelMode::TabSwitch => {
            if positive {
                let _ = send_key_chord(&[VK_CONTROL], VK_TAB);
            } else {
                let _ = send_key_chord(&[VK_CONTROL, VK_SHIFT], VK_TAB);
            }
        }
        ThumbWheelMode::Zoom => {
            let _ = send_key_event(VK_CONTROL, true);
            let _ = send_mouse_wheel(if positive { 120 } else { -120 }, false);
            let _ = send_key_event(VK_CONTROL, false);
        }
        ThumbWheelMode::Volume => {
            let vk = if positive { VK_VOLUME_UP } else { VK_VOLUME_DOWN };
            let _ = send_key_chord(&[], vk);
            let _ = send_key_chord(&[], vk);
        }
        ThumbWheelMode::Custom => {
            let act = if positive { &cfg.up_right } else { &cfg.down_left };
            execute_action(act, engine);
        }
    }
}

pub fn execute_action(action: &ButtonAction, engine: &RgbEngine) {
    use rgb_core::win_os::{
        cycle_default_audio_output, lock_workstation, send_key_chord, send_key_event,
        send_mouse_button, send_mouse_wheel,
    };
    use rgb_core::MouseButtonKind;
    match action {
        ButtonAction::Default | ButtonAction::HardwareRemap { .. } | ButtonAction::GShiftHold => {}
        ButtonAction::Preset { id } => match id.as_str() {
            "mouse_left" => { let _ = send_mouse_button(MouseButtonKind::Left); }
            "mouse_right" => { let _ = send_mouse_button(MouseButtonKind::Right); }
            "mouse_middle" => { let _ = send_mouse_button(MouseButtonKind::Middle); }
            "mouse_back" => { let _ = send_mouse_button(MouseButtonKind::Back); }
            "mouse_forward" => { let _ = send_mouse_button(MouseButtonKind::Forward); }
            "browser_back" => { let _ = send_key_chord(&[VK_MENU], 0x25); }
            "browser_forward" => { let _ = send_key_chord(&[VK_MENU], 0x27); }
            "copy" => { send_key_chord(&[VK_CONTROL], b'C' as u16); }
            "cut" => { send_key_chord(&[VK_CONTROL], b'X' as u16); }
            "paste" => { send_key_chord(&[VK_CONTROL], b'V' as u16); }
            "undo" => { send_key_chord(&[VK_CONTROL], b'Z' as u16); }
            "redo" => { send_key_chord(&[VK_CONTROL], b'Y' as u16); }
            "select_all" => { send_key_chord(&[VK_CONTROL], b'A' as u16); }
            "find" => { send_key_chord(&[VK_CONTROL], b'F' as u16); }
            "refresh_f5" => { send_key_chord(&[], VK_F5); }
            "new_tab" => { send_key_chord(&[VK_CONTROL], b'T' as u16); }
            "close_tab" => { send_key_chord(&[VK_CONTROL], b'W' as u16); }
            "alt_tab" => { send_key_chord(&[VK_MENU], VK_TAB); }
            "win_tab" => { send_key_chord(&[VK_LWIN], VK_TAB); }
            "show_desktop" => { send_key_chord(&[VK_LWIN], b'D' as u16); }
            "screenshot" => { send_key_chord(&[VK_LWIN, VK_SHIFT], b'S' as u16); }
            "lock_screen" => { lock_workstation(); }
            "vol_mute" => { send_key_chord(&[], VK_VOLUME_MUTE); }
            "vol_up" => { send_key_chord(&[], VK_VOLUME_UP); }
            "vol_down" => { send_key_chord(&[], VK_VOLUME_DOWN); }
            "media_play_pause" => { send_key_chord(&[], VK_MEDIA_PLAY_PAUSE); }
            "media_next" => { send_key_chord(&[], VK_MEDIA_NEXT_TRACK); }
            "media_prev" => { send_key_chord(&[], VK_MEDIA_PREV_TRACK); }
            "cycle_audio" => match cycle_default_audio_output() {
                Ok(id) => tracing::info!("Switched default audio output to {id}"),
                Err(e) => tracing::warn!("Audio output switch failed: {e}"),
            },
            "rgb_toggle_power" => {
                let on = engine.master_power();
                engine.set_master_power_with_note(
                    !on,
                    Some("Toggled RGB via mouse/keyboard button"),
                    Some("Fare/klavye tuşuyla RGB değiştirildi"),
                );
            }
            "rgb_next_profile" => {
                let _ = engine.cycle_next_profile();
            }
            "scroll_up" => { let _ = send_mouse_wheel(120, false); }
            "scroll_down" => { let _ = send_mouse_wheel(-120, false); }
            "hscroll_left" => { let _ = send_mouse_wheel(-120, true); }
            "hscroll_right" => { let _ = send_mouse_wheel(120, true); }
            "tab_next" => { let _ = send_key_chord(&[VK_CONTROL], VK_TAB); }
            "tab_prev" => { let _ = send_key_chord(&[VK_CONTROL, VK_SHIFT], VK_TAB); }
            "zoom_in" => {
                let _ = send_key_event(VK_CONTROL, true);
                let _ = send_mouse_wheel(120, false);
                let _ = send_key_event(VK_CONTROL, false);
            }
            "zoom_out" => {
                let _ = send_key_event(VK_CONTROL, true);
                let _ = send_mouse_wheel(-120, false);
                let _ = send_key_event(VK_CONTROL, false);
            }
            _ => {}
        },
        ButtonAction::Gesture { click, .. } => {
            execute_action(click, engine);
        }
        ButtonAction::Shortcut {
            ctrl,
            alt,
            shift,
            win,
            vk,
        } => {
            let mut mods = Vec::with_capacity(4);
            if *ctrl { mods.push(VK_CONTROL); }
            if *alt { mods.push(VK_MENU); }
            if *shift { mods.push(VK_SHIFT); }
            if *win { mods.push(VK_LWIN); }
            let _ = send_key_chord(&mods, *vk);
        }
        ButtonAction::Macro { steps, .. } => {
            for step in steps {
                if step.delay_ms > 0 {
                    std::thread::sleep(Duration::from_millis(step.delay_ms.min(5000) as u64));
                }
                let _ = send_key_event(step.vk, step.down);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_flat_and_layered_actions() {
        let legacy = r#"{"logitech-c548-02":{"86":{"type":"preset","id":"copy"}}}"#;
        let parsed = parse_persisted_actions(legacy);
        assert!(parsed.normal.contains_key("logitech-c548-02"));
        assert!(parsed.gshift.is_empty());

        let layered = r#"{"normal":{"dev1":{"86":{"type":"g_shift_hold"}}},"gshift":{"dev1":{"83":{"type":"preset","id":"paste"}}}}"#;
        let parsed2 = parse_persisted_actions(layered);
        assert!(matches!(
            parsed2.normal.get("dev1").and_then(|m| m.get(&86)),
            Some(ButtonAction::GShiftHold)
        ));
        assert!(parsed2.gshift.contains_key("dev1"));
    }

    #[test]
    fn diverted_poll_interval_scales_when_idle() {
        assert_eq!(
            diverted_poll_interval_ms(true, Some(Duration::from_secs(5)), Duration::from_secs(60)),
            25
        );
        assert_eq!(
            diverted_poll_interval_ms(true, Some(Duration::from_secs(45)), Duration::from_secs(0)),
            100
        );
        assert_eq!(
            diverted_poll_interval_ms(false, Some(Duration::from_secs(120)), Duration::from_secs(120)),
            25
        );
        assert_eq!(
            diverted_poll_interval_ms(true, None, Duration::from_secs(50)),
            100
        );
    }

    #[test]
    fn gesture_resolution_and_serde_compat_work() {
        let g = ButtonAction::Gesture {
            click: Box::new(ButtonAction::Preset { id: "media_play_pause".into() }),
            up: Box::new(ButtonAction::Preset { id: "vol_up".into() }),
            down: Box::new(ButtonAction::Preset { id: "vol_down".into() }),
            left: Box::new(ButtonAction::Preset { id: "tab_prev".into() }),
            right: Box::new(ButtonAction::Preset { id: "tab_next".into() }),
            threshold: 5, // clamped to 10
        };
        assert!(action_needs_divert(&g));
        assert!(action_needs_rawxy(&g));

        assert_eq!(
            resolve_gesture_action(&g, 8, -9),
            &ButtonAction::Preset { id: "media_play_pause".into() }
        );
        assert_eq!(
            resolve_gesture_action(&g, 5, -15),
            &ButtonAction::Preset { id: "vol_up".into() }
        );
        assert_eq!(
            resolve_gesture_action(&g, 5, 15),
            &ButtonAction::Preset { id: "vol_down".into() }
        );
        assert_eq!(
            resolve_gesture_action(&g, -25, 10),
            &ButtonAction::Preset { id: "tab_prev".into() }
        );
        assert_eq!(
            resolve_gesture_action(&g, 25, 10),
            &ButtonAction::Preset { id: "tab_next".into() }
        );

        let json = serde_json::to_string(&g).unwrap();
        let round: ButtonAction = serde_json::from_str(&json).unwrap();
        assert_eq!(round, g);

        let legacy_no_tw = r#"{"normal":{"dev1":{"195":{"type":"preset","id":"copy"}}},"gshift":{}}"#;
        let parsed = parse_persisted_actions(legacy_no_tw);
        assert!(parsed.thumbwheel.is_empty());
    }
}
