use crate::{
    CustomSensorConfig, FanControlCardConfig, FanCurveConfig, FanPluginConfig, HysteresisConfig,
    MixFunction,
};
use anyhow::{Context, Result};
use serde_json::Value;

/// Imports a FanControl (Rem0o/FanControl.Releases v200..v291) JSON config into `FanPluginConfig`.
/// Starts in safe Read-Only mode (`active_control = false`) unless the user explicitly enables Active Control.
pub fn parse_fancontrol_json(raw: &str) -> Result<FanPluginConfig> {
    let clean = raw.trim_start_matches('\u{feff}').trim();
    let root: Value = serde_json::from_str(clean).context("Invalid FanControl JSON")?;
    let fc = root.get("FanControl").unwrap_or(&root);

    let mut cfg = FanPluginConfig {
        installed: true,
        enabled: true,
        active_control: false,
        active_preset: None,
        ..Default::default()
    };

    if let Some(sensors) = root.get("Sensors") {
        if let Some(lhm) = sensors.get("LibreHardwareMonitorSettings") {
            if let Some(z) = lhm.get("ZeroRPMOverride").and_then(|v| v.as_bool()) {
                cfg.zero_rpm_override = z;
            }
            if let Some(ex) = lhm.get("ExcludeUsbStorage").and_then(|v| v.as_bool()) {
                if ex {
                    cfg.exclude_storage_and_ram_sensors = true;
                }
            }
        }
        if let Some(nv) = sensors.get("NvAPIWrapperSettings") {
            if let Some(e) = nv.get("Enabled").and_then(|v| v.as_bool()) {
                cfg.enable_nvapi = e;
            }
            if let Some(z) = nv.get("ZeroRPMOverride").and_then(|v| v.as_bool()) {
                cfg.zero_rpm_override = z;
            }
        }
    }

    if let Some(arr) = fc.get("CustomSensors").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(id) = item.get("Identifier").and_then(|v| v.as_str()) else {
                continue;
            };
            let name = item
                .get("NickName")
                .and_then(|v| v.as_str())
                .unwrap_or(id)
                .to_string();
            let func = parse_mix_fn(item.get("SelectedMixFunction").and_then(|v| v.as_i64()));
            let sources = item
                .get("SelectedSensors")
                .and_then(|v| v.as_array())
                .map(|s| {
                    s.iter()
                        .filter_map(|x| x.get("Identifier").and_then(|v| v.as_str()).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            cfg.custom_sensors.push(CustomSensorConfig {
                id: id.to_string(),
                name,
                function: func,
                sources,
                hidden: item.get("IsHidden").and_then(|v| v.as_bool()).unwrap_or(false),
            });
        }
    }

    if let Some(arr) = fc.get("FanCurves").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(name) = item.get("Name").and_then(|v| v.as_str()) else {
                continue;
            };
            let hidden = item.get("IsHidden").and_then(|v| v.as_bool()).unwrap_or(false);

            if let Some(members) = item.get("SelectedFanCurves").and_then(|v| v.as_array()) {
                let func = parse_mix_fn(item.get("SelectedMixFunction").and_then(|v| v.as_i64()));
                let curve_names = members
                    .iter()
                    .filter_map(|m| m.get("Name").and_then(|v| v.as_str()).map(str::to_string))
                    .collect();
                cfg.curves.push(FanCurveConfig::Mix {
                    name: name.to_string(),
                    hidden,
                    function: func,
                    curve_names,
                });
            } else {
                let temp_source_id = item
                    .get("SelectedTempSource")
                    .and_then(|v| v.get("Identifier"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let points = item
                    .get("Points")
                    .and_then(|v| v.as_array())
                    .map(|pts| {
                        pts.iter()
                            .filter_map(|p| p.as_str().and_then(parse_point_str))
                            .collect()
                    })
                    .unwrap_or_default();
                let hyst = item
                    .get("HysteresisConfig")
                    .map(|h| HysteresisConfig {
                        up_c: h.get("HysteresisValueUp").and_then(|v| v.as_f64()).unwrap_or(2.0) as f32,
                        down_c: h.get("HysteresisValueDown").and_then(|v| v.as_f64()).unwrap_or(3.0) as f32,
                        response_up_sec: h.get("ResponseTimeUp").and_then(|v| v.as_f64()).unwrap_or(3.0) as f32,
                        response_down_sec: h.get("ResponseTimeDown").and_then(|v| v.as_f64()).unwrap_or(5.0) as f32,
                        ignore_at_limits: h.get("IgnoreHysteresisAtLimits").and_then(|v| v.as_bool()).unwrap_or(true),
                    })
                    .unwrap_or_default();

                cfg.curves.push(FanCurveConfig::Graph {
                    name: name.to_string(),
                    hidden,
                    temp_source_id,
                    points,
                    hysteresis: hyst,
                });
            }
        }
    }

    if let Some(arr) = fc.get("Controls").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(id) = item.get("Identifier").and_then(|v| v.as_str()) else {
                continue;
            };
            let nickname = item
                .get("NickName")
                .and_then(|v| v.as_str())
                .unwrap_or(id)
                .to_string();
            let calibration = item
                .get("Calibration")
                .and_then(|v| v.as_array())
                .map(|cal| {
                    cal.iter()
                        .filter_map(|row| {
                            let a = row.as_array()?;
                            Some((a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32))
                        })
                        .collect()
                })
                .unwrap_or_default();

            cfg.controls.push(FanControlCardConfig {
                id: id.to_string(),
                nickname,
                enabled: item.get("Enable").and_then(|v| v.as_bool()).unwrap_or(false),
                hidden: item.get("IsHidden").and_then(|v| v.as_bool()).unwrap_or(false),
                selected_curve: item
                    .get("SelectedFanCurve")
                    .and_then(|v| v.get("Name"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                paired_fan_sensor_id: item
                    .get("PairedFanSensor")
                    .and_then(|v| v.get("Identifier"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                manual_control: item.get("ManualControl").and_then(|v| v.as_bool()).unwrap_or(false),
                manual_pct: item
                    .get("ManualControlValue")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(50.0) as f32,
                offset_pct: item
                    .get("SelectedOffset")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32,
                start_pct: item
                    .get("SelectedStart")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32,
                stop_pct: item
                    .get("SelectedStop")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32,
                min_pct: item
                    .get("MinimumPercent")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as f32,
                max_pct: item
                    .get("MaximumPercent")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(100.0) as f32,
                step_up_pct_per_sec: item
                    .get("SelectedCommandStepUp")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(5.0) as f32,
                step_down_pct_per_sec: item
                    .get("SelectedCommandStepDown")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(5.0) as f32,
                force_apply: item.get("ForceApply").and_then(|v| v.as_bool()).unwrap_or(false),
                calibration,
            });
        }
    }

    Ok(cfg)
}

fn parse_mix_fn(code: Option<i64>) -> MixFunction {
    match code.unwrap_or(0) {
        1 => MixFunction::Min,
        2 => MixFunction::Average,
        _ => MixFunction::Max,
    }
}

fn parse_point_str(s: &str) -> Option<(f32, f32)> {
    let mut parts = s.split(',');
    let t = parts.next()?.trim().parse::<f32>().ok()?;
    let d = parts.next()?.trim().parse::<f32>().ok()?;
    Some((t, d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_v291_fancontrol_config_safely() {
        let sample = r#"{
          "__VERSION__": "291",
          "FanControl": {
            "Controls": [
              {
                "NickName": "AIO Fan",
                "Identifier": "/lpc/nct6796dr/control/1",
                "IsHidden": false,
                "Enable": true,
                "SelectedFanCurve": { "Name": "AIO Mix" },
                "PairedFanSensor": { "Identifier": "/lpc/nct6796dr/fan/1", "Mode": 1 },
                "SelectedStart": 15,
                "SelectedStop": 8,
                "MinimumPercent": 0,
                "MaximumPercent": 100,
                "SelectedCommandStepUp": 2,
                "SelectedCommandStepDown": 3,
                "ForceApply": true,
                "Calibration": [[0,0,false],[100,2042,false]]
              }
            ],
            "CustomSensors": [
              {
                "NickName": "CPU+GPU Avg",
                "Identifier": "Mix/CPU+GPU Avg",
                "SelectedMixFunction": 2,
                "SelectedSensors": [
                  { "Identifier": "/intelcpu/0/temperature/1" },
                  { "Identifier": "NVApiWrapper/0-AD103-A/sensor/0" }
                ]
              }
            ],
            "FanCurves": [
              {
                "Name": "GPU Core Quiet",
                "SelectedTempSource": { "Identifier": "NVApiWrapper/0-AD103-A/sensor/0" },
                "Points": ["54,0", "80,65", "89,100"],
                "HysteresisConfig": {
                  "ResponseTimeUp": 4,
                  "ResponseTimeDown": 6,
                  "HysteresisValueUp": 3,
                  "HysteresisValueDown": 5,
                  "IgnoreHysteresisAtLimits": true
                }
              },
              {
                "Name": "AIO Mix",
                "SelectedFanCurves": [{ "Name": "GPU Core Quiet" }],
                "SelectedMixFunction": 0
              }
            ]
          },
          "Sensors": {
            "NvAPIWrapperSettings": { "Enabled": true, "ZeroRPMOverride": true }
          }
        }"#;
        let cfg = parse_fancontrol_json(sample).expect("parse v291");
        assert!(!cfg.active_control); // Safe read-only on import
        assert_eq!(cfg.controls.len(), 1);
        assert_eq!(cfg.controls[0].nickname, "AIO Fan");
        assert_eq!(cfg.controls[0].start_pct, 15.0);
        assert_eq!(cfg.custom_sensors.len(), 1);
        assert_eq!(cfg.curves.len(), 2);
    }

    #[test]
    fn handles_utf8_bom_prefix() {
        let with_bom = "\u{feff}{\"FanControl\":{\"Controls\":[],\"CustomSensors\":[],\"FanCurves\":[]}}";
        let cfg = parse_fancontrol_json(with_bom).expect("BOM JSON should parse");
        assert!(cfg.installed);
    }
}
