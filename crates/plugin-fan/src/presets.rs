use crate::{
    CustomSensorConfig, FanControlCardConfig, FanCurveConfig, FanPluginConfig, FanPreset,
    FanSensorSnap, HysteresisConfig, MixFunction, TempSensorSnap,
};

impl FanPreset {
    pub const ALL: [FanPreset; 4] = [
        FanPreset::ExtraSilent,
        FanPreset::Silent,
        FanPreset::Medium,
        FanPreset::High,
    ];
}

/// Applies one of the 4 optimized 0-RPM fan presets (`ExtraSilent` modeled on Berkan's v291 config,
/// `Silent`, `Medium`, `High`) and binds discovered hardware controls intelligently.
pub fn apply_preset(
    cfg: &mut FanPluginConfig,
    preset: FanPreset,
    temps: &[TempSensorSnap],
    fans: &[FanSensorSnap],
    controls: &[(String, String, String)],
) {
    let gpu_sensor = temps
        .iter()
        .find(|t| {
            let low = t.id.to_ascii_lowercase();
            low.contains("nvapiwrapper") || low.contains("gpu")
        })
        .map(|t| t.id.clone())
        .unwrap_or_else(|| "NVApiWrapper/gpu0/sensor/0".to_string());

    let cpu_sensor = temps
        .iter()
        .find(|t| {
            let low = t.id.to_ascii_lowercase();
            low.contains("/intelcpu/") || low.contains("cpu")
        })
        .map(|t| t.id.clone())
        .unwrap_or_else(|| "/intelcpu/0/temperature/26".to_string());

    let liquid_sensor = temps
        .iter()
        .find(|t| t.id.to_ascii_lowercase().contains("/usbhid/1e71/"))
        .map(|t| t.id.clone());

    cfg.zero_rpm_override = true;
    cfg.active_preset = Some(preset);

    cfg.custom_sensors = vec![CustomSensorConfig {
        id: "Mix/CPU+GPU Avg".into(),
        name: "CPU+GPU Avg".into(),
        function: MixFunction::Average,
        sources: vec![cpu_sensor.clone(), gpu_sensor.clone()],
        hidden: false,
    }];

    let (
        gpu_pts,
        avg_pts,
        liq_pts,
        cpu_pts,
        case_gpu_pts,
        hyst_gpu,
        hyst_avg,
        hyst_liq,
        hyst_cpu,
        step_up,
        step_down,
        start_pct,
        stop_pct,
    ) = match preset {
        FanPreset::ExtraSilent => (
            vec![
                (54.0, 0.0),
                (56.0, 30.0),
                (64.0, 36.0),
                (70.0, 44.0),
                (76.0, 52.0),
                (80.0, 65.0),
                (85.0, 82.0),
                (89.0, 100.0),
            ],
            vec![
                (51.0, 0.0),
                (52.0, 20.0),
                (60.0, 28.0),
                (70.0, 46.0),
                (80.0, 72.0),
                (90.0, 100.0),
            ],
            vec![
                (37.0, 0.0),
                (38.0, 22.0),
                (42.0, 36.0),
                (46.0, 50.0),
                (50.0, 68.0),
                (54.0, 92.0),
            ],
            vec![
                (69.0, 0.0),
                (70.0, 32.0),
                (80.0, 58.0),
                (88.0, 82.0),
                (94.0, 100.0),
            ],
            vec![
                (54.0, 0.0),
                (56.0, 28.0),
                (65.0, 42.0),
                (75.0, 58.0),
                (82.0, 78.0),
                (88.0, 100.0),
            ],
            HysteresisConfig {
                up_c: 3.0,
                down_c: 5.0,
                response_up_sec: 4.0,
                response_down_sec: 6.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 3.0,
                down_c: 4.0,
                response_up_sec: 4.0,
                response_down_sec: 6.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.0,
                down_c: 3.0,
                response_up_sec: 5.0,
                response_down_sec: 8.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 3.0,
                down_c: 5.0,
                response_up_sec: 6.0,
                response_down_sec: 8.0,
                ignore_at_limits: true,
            },
            2.0_f32,
            3.0_f32,
            15.0_f32,
            8.0_f32,
        ),
        FanPreset::Silent => (
            vec![
                (46.0, 0.0),
                (48.0, 30.0),
                (58.0, 40.0),
                (68.0, 54.0),
                (78.0, 75.0),
                (85.0, 100.0),
            ],
            vec![
                (45.0, 0.0),
                (47.0, 24.0),
                (58.0, 38.0),
                (68.0, 56.0),
                (78.0, 80.0),
                (86.0, 100.0),
            ],
            vec![
                (34.0, 0.0),
                (35.0, 26.0),
                (40.0, 44.0),
                (45.0, 64.0),
                (50.0, 85.0),
                (54.0, 100.0),
            ],
            vec![
                (62.0, 0.0),
                (64.0, 35.0),
                (75.0, 62.0),
                (84.0, 86.0),
                (90.0, 100.0),
            ],
            vec![
                (46.0, 0.0),
                (48.0, 28.0),
                (60.0, 45.0),
                (72.0, 65.0),
                (82.0, 88.0),
                (86.0, 100.0),
            ],
            HysteresisConfig {
                up_c: 2.5,
                down_c: 4.0,
                response_up_sec: 3.0,
                response_down_sec: 5.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.5,
                down_c: 3.5,
                response_up_sec: 3.0,
                response_down_sec: 5.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.0,
                down_c: 3.0,
                response_up_sec: 4.0,
                response_down_sec: 6.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.5,
                down_c: 4.0,
                response_up_sec: 4.0,
                response_down_sec: 6.0,
                ignore_at_limits: true,
            },
            3.0,
            4.0,
            15.0,
            10.0,
        ),
        FanPreset::Medium => (
            vec![
                (38.0, 0.0),
                (40.0, 32.0),
                (54.0, 48.0),
                (65.0, 64.0),
                (75.0, 84.0),
                (82.0, 100.0),
            ],
            vec![
                (38.0, 0.0),
                (40.0, 28.0),
                (52.0, 45.0),
                (64.0, 65.0),
                (74.0, 85.0),
                (82.0, 100.0),
            ],
            vec![
                (31.0, 0.0),
                (32.0, 32.0),
                (37.0, 52.0),
                (42.0, 72.0),
                (47.0, 90.0),
                (51.0, 100.0),
            ],
            vec![
                (54.0, 0.0),
                (56.0, 42.0),
                (68.0, 68.0),
                (78.0, 88.0),
                (85.0, 100.0),
            ],
            vec![
                (38.0, 0.0),
                (40.0, 30.0),
                (55.0, 50.0),
                (68.0, 72.0),
                (78.0, 90.0),
                (83.0, 100.0),
            ],
            HysteresisConfig {
                up_c: 2.0,
                down_c: 3.0,
                response_up_sec: 2.0,
                response_down_sec: 4.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.0,
                down_c: 3.0,
                response_up_sec: 2.0,
                response_down_sec: 4.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 1.5,
                down_c: 2.5,
                response_up_sec: 3.0,
                response_down_sec: 5.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 2.0,
                down_c: 3.0,
                response_up_sec: 3.0,
                response_down_sec: 5.0,
                ignore_at_limits: true,
            },
            5.0,
            5.0,
            18.0,
            12.0,
        ),
        FanPreset::High => (
            vec![
                (30.0, 0.0),
                (32.0, 38.0),
                (46.0, 58.0),
                (58.0, 76.0),
                (68.0, 92.0),
                (75.0, 100.0),
            ],
            vec![
                (30.0, 0.0),
                (32.0, 36.0),
                (45.0, 56.0),
                (58.0, 76.0),
                (68.0, 92.0),
                (76.0, 100.0),
            ],
            vec![
                (28.0, 0.0),
                (29.0, 42.0),
                (34.0, 62.0),
                (39.0, 80.0),
                (44.0, 95.0),
                (48.0, 100.0),
            ],
            vec![
                (45.0, 0.0),
                (48.0, 50.0),
                (60.0, 76.0),
                (70.0, 92.0),
                (78.0, 100.0),
            ],
            vec![
                (30.0, 0.0),
                (32.0, 38.0),
                (48.0, 60.0),
                (60.0, 80.0),
                (70.0, 95.0),
                (76.0, 100.0),
            ],
            HysteresisConfig {
                up_c: 1.5,
                down_c: 2.5,
                response_up_sec: 1.5,
                response_down_sec: 3.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 1.5,
                down_c: 2.5,
                response_up_sec: 1.5,
                response_down_sec: 3.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 1.0,
                down_c: 2.0,
                response_up_sec: 2.0,
                response_down_sec: 4.0,
                ignore_at_limits: true,
            },
            HysteresisConfig {
                up_c: 1.5,
                down_c: 2.5,
                response_up_sec: 2.0,
                response_down_sec: 4.0,
                ignore_at_limits: true,
            },
            8.0,
            6.0,
            20.0,
            15.0,
        ),
    };

    let mut curves = vec![
        FanCurveConfig::Graph {
            name: "GPU Core".into(),
            hidden: false,
            temp_source_id: gpu_sensor,
            points: gpu_pts,
            hysteresis: hyst_gpu.clone(),
        },
        FanCurveConfig::Graph {
            name: "CPU+GPU Avg".into(),
            hidden: false,
            temp_source_id: "Mix/CPU+GPU Avg".into(),
            points: avg_pts,
            hysteresis: hyst_avg,
        },
        FanCurveConfig::Graph {
            name: "CPU Package Guard".into(),
            hidden: false,
            temp_source_id: cpu_sensor,
            points: cpu_pts,
            hysteresis: hyst_cpu,
        },
        FanCurveConfig::Graph {
            name: "Case GPU".into(),
            hidden: false,
            temp_source_id: "NVApiWrapper/gpu0/sensor/0".into(),
            points: case_gpu_pts,
            hysteresis: hyst_gpu,
        },
    ];

    let mut aio_members = vec!["CPU+GPU Avg".to_string(), "CPU Package Guard".to_string()];
    if let Some(liq_id) = liquid_sensor {
        curves.push(FanCurveConfig::Graph {
            name: "AIO Liquid".into(),
            hidden: false,
            temp_source_id: liq_id,
            points: liq_pts,
            hysteresis: hyst_liq,
        });
        aio_members.insert(0, "AIO Liquid".to_string());
    }

    curves.push(FanCurveConfig::Mix {
        name: "AIO Mix".into(),
        hidden: false,
        function: MixFunction::Max,
        curve_names: aio_members,
    });
    curves.push(FanCurveConfig::Mix {
        name: "Case Mix".into(),
        hidden: false,
        function: MixFunction::Max,
        curve_names: vec!["CPU+GPU Avg".into(), "Case GPU".into()],
    });
    cfg.curves = curves;

    let mut next_controls = Vec::new();
    let mut assigned_aio = false;
    for (id, default_name, _backend) in controls {
        let low = id.to_ascii_lowercase();
        let fan_id = id.replace("/control/", "/fan/");
        let rpm = fans
            .iter()
            .find(|f| crate::engine::match_sensor_id(&f.id, &fan_id))
            .and_then(|f| f.rpm)
            .unwrap_or(0.0);

        let existing = cfg
            .controls
            .iter()
            .find(|c| crate::engine::match_sensor_id(&c.id, id));

        let (enabled, hidden, selected_curve, nickname, s_up, s_dn, st_p, sp_p) =
            if low.starts_with("nvapiwrapper/") {
                (
                    true,
                    false,
                    Some("GPU Core".to_string()),
                    existing
                        .map(|c| c.nickname.clone())
                        .unwrap_or_else(|| default_name.clone()),
                    step_up.max(3.0),
                    step_down.max(5.0),
                    0.0,
                    0.0,
                )
            } else if low.starts_with("/usbhid/1e71/") {
                let is_pump = low.ends_with("/control/0");
                if is_pump {
                    (
                        false,
                        false,
                        None,
                        existing
                            .map(|c| c.nickname.clone())
                            .unwrap_or_else(|| default_name.clone()),
                        step_up,
                        step_down,
                        0.0,
                        0.0,
                    )
                } else {
                    (
                        rpm > 50.0,
                        rpm <= 50.0,
                        (rpm > 50.0).then(|| "AIO Mix".to_string()),
                        existing
                            .map(|c| c.nickname.clone())
                            .unwrap_or_else(|| default_name.clone()),
                        step_up,
                        step_down,
                        start_pct,
                        stop_pct,
                    )
                }
            } else {
                // Super I/O header: protect high-RPM pump tach headers (e.g. >2000 RPM on idx 6)
                let is_pump_tach = low.ends_with("/control/6") && rpm > 2000.0;
                if is_pump_tach {
                    (
                        false,
                        false,
                        None,
                        existing
                            .map(|c| c.nickname.clone())
                            .unwrap_or_else(|| "AIO Pump Tach".to_string()),
                        step_up,
                        step_down,
                        0.0,
                        0.0,
                    )
                } else if rpm > 50.0 {
                    let (curve, nick) = if !assigned_aio {
                        assigned_aio = true;
                        (
                            "AIO Mix".to_string(),
                            existing
                                .map(|c| c.nickname.clone())
                                .unwrap_or_else(|| "AIO / CPU Fan".to_string()),
                        )
                    } else {
                        (
                            "Case Mix".to_string(),
                            existing
                                .map(|c| c.nickname.clone())
                                .unwrap_or_else(|| default_name.clone()),
                        )
                    };
                    (true, false, Some(curve), nick, step_up, step_down, start_pct, stop_pct)
                } else {
                    (
                        false,
                        true,
                        None,
                        existing
                            .map(|c| c.nickname.clone())
                            .unwrap_or_else(|| default_name.clone()),
                        step_up,
                        step_down,
                        0.0,
                        0.0,
                    )
                }
            };

        next_controls.push(FanControlCardConfig {
            id: id.clone(),
            nickname,
            enabled,
            hidden,
            selected_curve,
            paired_fan_sensor_id: Some(fan_id),
            manual_control: false,
            manual_pct: 50.0,
            offset_pct: 0.0,
            start_pct: st_p,
            stop_pct: sp_p,
            min_pct: 0.0,
            max_pct: 100.0,
            step_up_pct_per_sec: s_up,
            step_down_pct_per_sec: s_dn,
            force_apply: false,
            calibration: existing.map(|c| c.calibration.clone()).unwrap_or_default(),
        });
    }
    cfg.controls = next_controls;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_presets_start_at_zero_and_ramp_monotonically() {
        let temps = vec![
            TempSensorSnap {
                id: "NVApiWrapper/gpu0/sensor/0".into(),
                name: "GPU".into(),
                source: "NVAPI".into(),
                temp_c: Some(40.0),
            },
            TempSensorSnap {
                id: "/intelcpu/0/temperature/26".into(),
                name: "CPU".into(),
                source: "PawnIO".into(),
                temp_c: Some(38.0),
            },
        ];
        let fans = vec![FanSensorSnap {
            id: "/lpc/nct6796dr/fan/1".into(),
            name: "Fan #2".into(),
            rpm: Some(880.0),
            duty_pct: Some(36.0),
        }];
        let ctrls = vec![
            ("NVApiWrapper/gpu0/control/0".into(), "GPU Fan 1".into(), "NVAPI".into()),
            ("/lpc/nct6796dr/control/1".into(), "Fan #2".into(), "PawnIO".into()),
            ("/lpc/nct6796dr/control/2".into(), "Fan #3".into(), "PawnIO".into()),
        ];

        for preset in FanPreset::ALL {
            let mut cfg = FanPluginConfig::default();
            apply_preset(&mut cfg, preset, &temps, &fans, &ctrls);
            assert_eq!(cfg.active_preset, Some(preset));
            for c in &cfg.curves {
                if let FanCurveConfig::Graph { points, .. } = c {
                    assert_eq!(points.first().unwrap().1, 0.0);
                    assert!(points.last().unwrap().1 >= 90.0);
                    for w in points.windows(2) {
                        assert!(w[0].0 < w[1].0 && w[0].1 <= w[1].1);
                    }
                }
            }
            assert!(cfg.controls[0].enabled);
            assert!(cfg.controls[1].enabled);
            assert!(!cfg.controls[2].enabled);
            assert!(cfg.controls[2].hidden);
        }
    }
}
