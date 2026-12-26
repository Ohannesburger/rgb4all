use rgb_core::{ButtonAction, MouseTuningPatch, RgbEngine};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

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
}

fn parse_persisted_actions(raw: &str) -> PersistedActions {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(obj) = v.as_object() {
            if obj.contains_key("normal") || obj.contains_key("gshift") {
                if let Ok(p) = serde_json::from_value::<PersistedActions>(v) {
                    return p;
                }
            } else if let Ok(flat) = serde_json::from_value::<ActionMap>(v) {
                return PersistedActions {
                    normal: flat,
                    gshift: ActionMap::new(),
                };
            }
        }
    }
    PersistedActions::default()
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
        let patch = if is_gshift {
            if matches!(action, ButtonAction::Default) {
                None
            } else {
                Some(MouseTuningPatch {
                    divert_cid: Some((cid, true)),
                    ..Default::default()
                })
            }
        } else {
            Some(match &action {
                ButtonAction::Default => MouseTuningPatch {
                    button_remap: Some((cid, None)),
                    divert_cid: Some((cid, false)),
                    ..Default::default()
                },
                ButtonAction::HardwareRemap { target_cid } => MouseTuningPatch {
                    divert_cid: Some((cid, false)),
                    button_remap: Some((cid, Some(*target_cid))),
                    ..Default::default()
                },
                ButtonAction::Preset { .. }
                | ButtonAction::Shortcut { .. }
                | ButtonAction::GShiftHold
                | ButtonAction::Macro { .. } => MouseTuningPatch {
                    divert_cid: Some((cid, true)),
                    ..Default::default()
                },
            })
        };
        if let Some(p) = patch {
            let _ = engine.set_mouse_tuning_patch(device_id, &p);
        }

        let updated = {
            let mut guard = self.layers.write().unwrap_or_else(|e| e.into_inner());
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
            let out = entry.clone();
            if entry.is_empty() {
                map.remove(device_id);
            }
            self.persist_locked(&guard);
            out
        };
        Ok(updated)
    }

    pub fn apply_saved_to_devices(&self, engine: &RgbEngine) {
        let snapshot = self.layers.read().unwrap_or_else(|e| e.into_inner()).clone();
        for (dev_id, map) in snapshot.normal {
            for (cid, action) in map {
                let patch = match action {
                    ButtonAction::Default => continue,
                    ButtonAction::HardwareRemap { target_cid } => MouseTuningPatch {
                        divert_cid: Some((cid, false)),
                        button_remap: Some((cid, Some(target_cid))),
                        ..Default::default()
                    },
                    ButtonAction::Preset { .. }
                    | ButtonAction::Shortcut { .. }
                    | ButtonAction::GShiftHold
                    | ButtonAction::Macro { .. } => MouseTuningPatch {
                        divert_cid: Some((cid, true)),
                        ..Default::default()
                    },
                };
                let _ = engine.set_mouse_tuning_patch(&dev_id, &patch);
            }
        }
        for (dev_id, map) in snapshot.gshift {
            for cid in map.into_keys() {
                let patch = MouseTuningPatch {
                    divert_cid: Some((cid, true)),
                    ..Default::default()
                };
                let _ = engine.set_mouse_tuning_patch(&dev_id, &patch);
            }
        }
    }

    pub fn has_diverted_actions(&self) -> bool {
        let guard = self.layers.read().unwrap_or_else(|e| e.into_inner());
        let normal_div = guard.normal.values().any(|m| {
            m.values().any(|a| {
                matches!(
                    a,
                    ButtonAction::Preset { .. }
                        | ButtonAction::Shortcut { .. }
                        | ButtonAction::GShiftHold
                        | ButtonAction::Macro { .. }
                )
            })
        });
        normal_div || guard.gshift.values().any(|m| !m.is_empty())
    }

    pub fn start_worker(self: &Arc<Self>, engine: Arc<RgbEngine>) {
        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let mgr_init = Arc::clone(&mgr);
            let eng_init = Arc::clone(&engine);
            let _ = tokio::task::spawn_blocking(move || mgr_init.apply_saved_to_devices(&eng_init)).await;

            let mut gshift_held: HashSet<(String, u16)> = HashSet::new();

            loop {
                if !mgr.has_diverted_actions() {
                    gshift_held.clear();
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    continue;
                }
                let eng = Arc::clone(&engine);
                let events = tokio::task::spawn_blocking(move || eng.poll_diverted_state_events())
                    .await
                    .unwrap_or_default();
                if !events.is_empty() {
                    let guard = mgr.layers.read().unwrap_or_else(|e| e.into_inner());
                    for (dev_id, cid, pressed) in events {
                        if !pressed {
                            gshift_held.remove(&(dev_id, cid));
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
                            let eng_exec = Arc::clone(&engine);
                            std::thread::spawn(move || {
                                execute_action(&action, &eng_exec);
                            });
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(15)).await;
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

pub fn execute_action(action: &ButtonAction, engine: &RgbEngine) {
    use rgb_core::win_os::{
        cycle_default_audio_output, lock_workstation, send_key_chord, send_key_event,
    };
    match action {
        ButtonAction::Default | ButtonAction::HardwareRemap { .. } | ButtonAction::GShiftHold => {}
        ButtonAction::Preset { id } => match id.as_str() {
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
            _ => {}
        },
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
}
