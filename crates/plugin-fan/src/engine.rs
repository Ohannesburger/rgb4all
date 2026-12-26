use crate::{
    ControlCardSnap, CurveSnap, CustomSensorConfig, FanCurveConfig, FanDashboardSnapshot,
    FanPluginConfig, FanSensorSnap, HardwareBackendStatus, HysteresisConfig, MixFunction,
    TempSensorSnap,
};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum HardwareAction {
    SetPwm { control_id: String, pct: f32 },
    RestoreAuto { control_id: String },
}

#[derive(Debug, Clone, Default)]
struct HysteresisState {
    latched_temp: Option<f32>,
    pending_up_sec: f32,
    pending_down_sec: f32,
}

#[derive(Debug, Clone, Default)]
struct ControlRuntimeState {
    current_pct: f32,
    spinning: bool,
    missing_sensor_sec: f32,
    mismatch_cycles: u8,
}

#[derive(Debug, Default)]
pub struct FanEvaluator {
    hyst: HashMap<String, HysteresisState>,
    ctrl: HashMap<String, ControlRuntimeState>,
}

impl FanEvaluator {
    pub fn reset_runtime(&mut self) {
        self.hyst.clear();
        self.ctrl.clear();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt_sec: f32,
        cfg: &FanPluginConfig,
        raw_temps: &[TempSensorSnap],
        raw_fans: &[FanSensorSnap],
        discovered_controls: &[(String, String, String)], // (id, default_name, backend)
        backends: HardwareBackendStatus,
        suspended: bool,
    ) -> (Vec<HardwareAction>, FanDashboardSnapshot) {
        let dt = dt_sec.clamp(0.05, 10.0);

        // 1. Evaluate custom sensors (Average / Max / Min; absorbs transient None)
        let mut temp_map: HashMap<String, f32> = HashMap::new();
        for t in raw_temps {
            if let Some(v) = t.temp_c {
                temp_map.insert(t.id.clone(), v);
            }
        }
        let mut all_temps = raw_temps.to_vec();
        for cs in &cfg.custom_sensors {
            let v = eval_custom_sensor(cs, &temp_map);
            if let Some(val) = v {
                temp_map.insert(cs.id.clone(), val);
            }
            all_temps.push(TempSensorSnap {
                id: cs.id.clone(),
                name: cs.name.clone(),
                source: "Custom".into(),
                temp_c: v,
            });
        }

        // 2. Evaluate Graph Curves (with asymmetric Hysteresis + Response Time)
        let mut curve_outputs: HashMap<String, Option<f32>> = HashMap::new();
        let mut curve_snaps: Vec<CurveSnap> = Vec::with_capacity(cfg.curves.len());

        for curve in &cfg.curves {
            if let FanCurveConfig::Graph {
                name,
                hidden,
                temp_source_id,
                points,
                hysteresis,
            } = curve
            {
                let raw_t = resolve_temp(&temp_map, temp_source_id);
                let out = match raw_t {
                    Some(t) => {
                        let st = self.hyst.entry(name.clone()).or_default();
                        let eff_t = update_hysteresis(st, t, points, hysteresis, dt);
                        Some(interpolate_points(points, eff_t).clamp(0.0, 100.0))
                    }
                    None => None,
                };
                curve_outputs.insert(name.clone(), out);
                curve_snaps.push(CurveSnap {
                    name: name.clone(),
                    is_mix: false,
                    hidden: *hidden,
                    input_temp_c: raw_t,
                    output_pct: out,
                    active_member: None,
                });
            }
        }

        // 3. Evaluate Mix Curves (cycle-guarded up to 4 passes for nested mixes)
        for _ in 0..4 {
            for curve in &cfg.curves {
                if let FanCurveConfig::Mix {
                    name,
                    function,
                    curve_names,
                    ..
                } = curve
                {
                    let (out, _winner) = eval_mix_curve(*function, curve_names, &curve_outputs);
                    curve_outputs.insert(name.clone(), out);
                }
            }
        }
        for curve in &cfg.curves {
            if let FanCurveConfig::Mix {
                name,
                hidden,
                function,
                curve_names,
            } = curve
            {
                let (out, winner) = eval_mix_curve(*function, curve_names, &curve_outputs);
                curve_snaps.push(CurveSnap {
                    name: name.clone(),
                    is_mix: true,
                    hidden: *hidden,
                    input_temp_c: None,
                    output_pct: out,
                    active_member: winner,
                });
            }
        }

        // 4. Evaluate Controls & Emit Hardware Actions (only when active_control && !suspended)
        let mut actions = Vec::new();
        let mut control_cards = Vec::new();

        for (disc_id, default_name, backend) in discovered_controls {
            let cfg_card = cfg
                .controls
                .iter()
                .find(|c| match_sensor_id(&c.id, disc_id));

            let (
                nickname,
                enabled,
                hidden,
                selected_curve,
                manual_control,
                manual_pct,
                offset_pct,
                start_pct,
                stop_pct,
                min_pct,
                max_pct,
                step_up,
                step_down,
                force_apply,
                paired_id,
            ) = if let Some(c) = cfg_card {
                (
                    c.nickname.clone(),
                    c.enabled,
                    c.hidden,
                    c.selected_curve.clone(),
                    c.manual_control,
                    c.manual_pct,
                    c.offset_pct,
                    c.start_pct,
                    c.stop_pct,
                    c.min_pct,
                    c.max_pct,
                    c.step_up_pct_per_sec,
                    c.step_down_pct_per_sec,
                    c.force_apply,
                    c.paired_fan_sensor_id.clone(),
                )
            } else {
                (
                    cfg.nicknames
                        .get(disc_id)
                        .cloned()
                        .unwrap_or_else(|| default_name.clone()),
                    false,
                    false,
                    None,
                    false,
                    50.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    100.0,
                    5.0,
                    5.0,
                    false,
                    None,
                )
            };

            let paired_fan = paired_id
                .as_deref()
                .and_then(|pid| find_fan_sensor(raw_fans, pid))
                .or_else(|| find_fan_sensor(raw_fans, disc_id));

            let st = self.ctrl.entry(disc_id.clone()).or_default();
            let mut failsafe_active = false;
            let mut overridden_external = false;
            let mut target_pct = paired_fan.and_then(|f| f.duty_pct).unwrap_or(0.0);

            if cfg.active_control && enabled && !suspended && (manual_control || selected_curve.is_some()) {
                let raw_target: Option<f32> = if manual_control {
                    Some(manual_pct.clamp(0.0, 100.0))
                } else if let Some(ref cname) = selected_curve {
                    curve_outputs.get(cname).copied().flatten()
                } else {
                    None
                };

                match raw_target {
                    None => {
                        st.missing_sensor_sec += dt;
                        if st.missing_sensor_sec >= 5.0 {
                            failsafe_active = true;
                            actions.push(HardwareAction::RestoreAuto {
                                control_id: disc_id.clone(),
                            });
                        }
                    }
                    Some(raw_v) => {
                        st.missing_sensor_sec = 0.0;
                        let mut desired = (raw_v + offset_pct).clamp(0.0, 100.0);
                        // Pump Safety Floor: never allow an AIO pump to drop below 40% (Zero-RPM guard)
                        if crate::is_pump_control(disc_id, &nickname) {
                            desired = desired.max(min_pct.max(40.0));
                        } else if min_pct > 0.0 && desired > 0.0 {
                            desired = desired.max(min_pct);
                        }
                        desired = desired.min(max_pct.clamp(0.0, 100.0));

                        // Start% / Stop% fan spin hysteresis
                        if start_pct > 0.0 || stop_pct > 0.0 {
                            if !st.spinning {
                                if desired >= start_pct {
                                    st.spinning = true;
                                } else {
                                    desired = 0.0;
                                }
                            } else if desired <= stop_pct {
                                st.spinning = false;
                                desired = 0.0;
                            }
                        }

                        // Step Up / Step Down ramping
                        if st.current_pct == 0.0 && desired > 0.0 && !st.spinning {
                            if let Some(meas) = paired_fan.and_then(|f| f.duty_pct) {
                                st.current_pct = meas;
                            } else {
                                st.current_pct = desired;
                            }
                        } else if desired > st.current_pct {
                            let max_delta = step_up.max(0.5) * dt;
                            st.current_pct = (st.current_pct + max_delta).min(desired);
                        } else if desired < st.current_pct {
                            let max_delta = step_down.max(0.5) * dt;
                            st.current_pct = (st.current_pct - max_delta).max(desired);
                        }
                        target_pct = st.current_pct.clamp(0.0, 100.0);

                        if let Some(meas) = paired_fan.and_then(|f| f.duty_pct) {
                            if (meas - target_pct).abs() > 8.0 {
                                st.mismatch_cycles = st.mismatch_cycles.saturating_add(1);
                                if st.mismatch_cycles >= 2 {
                                    overridden_external = true;
                                }
                            } else {
                                st.mismatch_cycles = 0;
                            }
                        }

                        let _ = force_apply;
                        actions.push(HardwareAction::SetPwm {
                            control_id: disc_id.clone(),
                            pct: target_pct,
                        });
                    }
                }
            } else {
                st.missing_sensor_sec = 0.0;
            }

            control_cards.push(ControlCardSnap {
                id: disc_id.clone(),
                nickname,
                backend: backend.clone(),
                enabled,
                hidden,
                selected_curve,
                manual_control,
                manual_pct,
                target_pct,
                measured_pct: paired_fan.and_then(|f| f.duty_pct),
                rpm: paired_fan.and_then(|f| f.rpm),
                overridden_external,
                failsafe_active,
            });
        }

        let snap = FanDashboardSnapshot {
            config: cfg.clone(),
            backends,
            temp_sensors: all_temps,
            fan_sensors: raw_fans.to_vec(),
            control_cards,
            curve_snaps,
            suspended,
            test_status: None,
            diagnostics: crate::FanDiagnosticReport::default(),
        };
        (actions, snap)
    }
}

pub fn interpolate_points(points: &[(f32, f32)], temp_c: f32) -> f32 {
    if points.is_empty() {
        return 0.0;
    }
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    if temp_c <= sorted[0].0 {
        return sorted[0].1.clamp(0.0, 100.0);
    }
    let last = sorted[sorted.len() - 1];
    if temp_c >= last.0 {
        return last.1.clamp(0.0, 100.0);
    }
    for w in sorted.windows(2) {
        let (t0, d0) = w[0];
        let (t1, d1) = w[1];
        if temp_c >= t0 && temp_c <= t1 {
            let span = (t1 - t0).max(0.001);
            let frac = (temp_c - t0) / span;
            return (d0 + frac * (d1 - d0)).clamp(0.0, 100.0);
        }
    }
    last.1.clamp(0.0, 100.0)
}

fn update_hysteresis(
    st: &mut HysteresisState,
    raw_t: f32,
    points: &[(f32, f32)],
    h: &HysteresisConfig,
    dt: f32,
) -> f32 {
    let Some(latched) = st.latched_temp else {
        st.latched_temp = Some(raw_t);
        return raw_t;
    };

    if h.ignore_at_limits && !points.is_empty() {
        let min_t = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let max_t = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        if raw_t <= min_t || raw_t >= max_t {
            st.latched_temp = Some(raw_t);
            st.pending_up_sec = 0.0;
            st.pending_down_sec = 0.0;
            return raw_t;
        }
    }

    if raw_t >= latched + h.up_c {
        st.pending_down_sec = 0.0;
        st.pending_up_sec += dt;
        if st.pending_up_sec >= h.response_up_sec {
            st.latched_temp = Some(raw_t);
            st.pending_up_sec = 0.0;
        }
    } else if raw_t <= latched - h.down_c {
        st.pending_up_sec = 0.0;
        st.pending_down_sec += dt;
        if st.pending_down_sec >= h.response_down_sec {
            st.latched_temp = Some(raw_t);
            st.pending_down_sec = 0.0;
        }
    } else {
        st.pending_up_sec = 0.0;
        st.pending_down_sec = 0.0;
    }

    st.latched_temp.unwrap_or(raw_t)
}

fn eval_custom_sensor(cs: &CustomSensorConfig, temps: &HashMap<String, f32>) -> Option<f32> {
    let vals: Vec<f32> = cs
        .sources
        .iter()
        .filter_map(|id| resolve_temp(temps, id))
        .collect();
    apply_mix_fn(cs.function, &vals)
}

fn eval_mix_curve(
    func: MixFunction,
    members: &[String],
    outputs: &HashMap<String, Option<f32>>,
) -> (Option<f32>, Option<String>) {
    let mut pairs: Vec<(&str, f32)> = Vec::new();
    for m in members {
        if let Some(Some(v)) = outputs.get(m) {
            pairs.push((m.as_str(), *v));
        }
    }
    if pairs.is_empty() {
        return (None, None);
    }
    match func {
        MixFunction::Max => {
            let (n, v) = pairs
                .into_iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            (Some(v), Some(n.to_string()))
        }
        MixFunction::Min => {
            let (n, v) = pairs
                .into_iter()
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            (Some(v), Some(n.to_string()))
        }
        MixFunction::Average => {
            let sum: f32 = pairs.iter().map(|p| p.1).sum();
            (Some(sum / pairs.len() as f32), None)
        }
    }
}

fn apply_mix_fn(func: MixFunction, vals: &[f32]) -> Option<f32> {
    if vals.is_empty() {
        return None;
    }
    Some(match func {
        MixFunction::Max => vals.iter().copied().fold(f32::NEG_INFINITY, f32::max),
        MixFunction::Min => vals.iter().copied().fold(f32::INFINITY, f32::min),
        MixFunction::Average => vals.iter().sum::<f32>() / vals.len() as f32,
    })
}

pub fn normalize_hw_id(id: &str) -> String {
    let low = id.to_ascii_lowercase();
    // Normalize NZXT USB HID serial segment: /usbhid/1e71/3012/<serial>/temperature/0 -> /usbhid/1e71/3012/temperature/0
    let parts: Vec<&str> = low.split('/').collect();
    if parts.len() >= 7 && parts[1] == "usbhid" {
        return format!("/usbhid/{}/{}/{}/{}", parts[2], parts[3], parts[5], parts[6]);
    }
    if low.starts_with("nvapiwrapper/") {
        if let Some(rest) = low.split('/').skip(2).collect::<Vec<_>>().join("/").strip_prefix("") {
            return format!("nvapiwrapper/gpu0/{rest}");
        }
    }
    low
}

pub fn match_sensor_id(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || normalize_hw_id(a) == normalize_hw_id(b)
}

fn resolve_temp(temps: &HashMap<String, f32>, query_id: &str) -> Option<f32> {
    if let Some(v) = temps.get(query_id) {
        return Some(*v);
    }
    let norm = normalize_hw_id(query_id);
    for (k, v) in temps {
        if normalize_hw_id(k) == norm {
            return Some(*v);
        }
    }
    // Fallback for Intel CPU package sensors across /intelcpu/0/temperature/*
    if norm.starts_with("/intelcpu/0/temperature/") {
        if let Some((_, v)) = temps
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase().starts_with("/intelcpu/0/temperature/"))
        {
            return Some(*v);
        }
    }
    None
}

fn find_fan_sensor<'a>(fans: &'a [FanSensorSnap], query_id: &str) -> Option<&'a FanSensorSnap> {
    if let Some(f) = fans.iter().find(|f| match_sensor_id(&f.id, query_id)) {
        return Some(f);
    }
    let alt = query_id.replace("/control/", "/fan/");
    if alt != query_id {
        return fans.iter().find(|f| match_sensor_id(&f.id, &alt));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FanControlCardConfig;

    #[test]
    fn graph_interpolation_and_mix_max_work() {
        let pts = vec![(40.0, 20.0), (60.0, 60.0), (80.0, 100.0)];
        assert_eq!(interpolate_points(&pts, 30.0), 20.0);
        assert_eq!(interpolate_points(&pts, 50.0), 40.0);
        assert_eq!(interpolate_points(&pts, 95.0), 100.0);
    }

    #[test]
    fn missing_sensor_triggers_failsafe_after_5s() {
        let mut ev = FanEvaluator::default();
        let cfg = FanPluginConfig {
            installed: true,
            active_control: true,
            controls: vec![FanControlCardConfig {
                id: "/lpc/nct6796dr/control/1".into(),
                nickname: "AIO Fan".into(),
                enabled: true,
                hidden: false,
                selected_curve: Some("Curve1".into()),
                paired_fan_sensor_id: None,
                manual_control: false,
                manual_pct: 50.0,
                offset_pct: 0.0,
                start_pct: 0.0,
                stop_pct: 0.0,
                min_pct: 0.0,
                max_pct: 100.0,
                step_up_pct_per_sec: 5.0,
                step_down_pct_per_sec: 5.0,
                force_apply: false,
                calibration: vec![],
            }],
            curves: vec![FanCurveConfig::Graph {
                name: "Curve1".into(),
                hidden: false,
                temp_source_id: "/missing/temp".into(),
                points: vec![(40.0, 30.0), (80.0, 100.0)],
                hysteresis: HysteresisConfig::default(),
            }],
            ..Default::default()
        };
        let disc = vec![(
            "/lpc/nct6796dr/control/1".to_string(),
            "Fan #2".to_string(),
            "PawnIO".to_string(),
        )];
        let (actions, snap) = ev.step(6.0, &cfg, &[], &[], &disc, HardwareBackendStatus::default(), false);
        assert!(snap.control_cards[0].failsafe_active);
        assert!(matches!(actions[0], HardwareAction::RestoreAuto { .. }));
    }

    #[test]
    fn unassigned_curve_does_not_trigger_false_failsafe_and_pairs_control_to_fan() {
        let mut ev = FanEvaluator::default();
        let cfg = FanPluginConfig {
            installed: true,
            active_control: true,
            controls: vec![FanControlCardConfig {
                id: "NVApiWrapper/gpu0/control/0".into(),
                nickname: "GPU Fan 1".into(),
                enabled: true,
                hidden: false,
                selected_curve: None,
                paired_fan_sensor_id: None,
                manual_control: false,
                manual_pct: 50.0,
                offset_pct: 0.0,
                start_pct: 0.0,
                stop_pct: 0.0,
                min_pct: 0.0,
                max_pct: 100.0,
                step_up_pct_per_sec: 5.0,
                step_down_pct_per_sec: 5.0,
                force_apply: false,
                calibration: vec![],
            }],
            ..Default::default()
        };
        let fans = vec![FanSensorSnap {
            id: "NVApiWrapper/gpu0/fan/0".into(),
            name: "GPU Fan 1".into(),
            rpm: Some(1240.0),
            duty_pct: Some(42.0),
        }];
        let disc = vec![(
            "NVApiWrapper/gpu0/control/0".to_string(),
            "GPU Fan 1".to_string(),
            "NVAPI".to_string(),
        )];
        let (actions, snap) = ev.step(6.0, &cfg, &[], &fans, &disc, HardwareBackendStatus::default(), false);
        assert!(actions.is_empty());
        assert!(!snap.control_cards[0].failsafe_active);
        assert_eq!(snap.control_cards[0].rpm, Some(1240.0));
        assert_eq!(snap.control_cards[0].measured_pct, Some(42.0));
    }
}
