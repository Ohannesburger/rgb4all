use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LhmSnapshot {
    pub cpu_temp_c: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    #[serde(default)]
    pub cpu_power_w: Option<f32>,
    #[serde(default)]
    pub gpu_power_w: Option<f32>,
    #[serde(default)]
    pub cpu_load_pct: Option<f32>,
    #[serde(default)]
    pub gpu_load_pct: Option<f32>,
    #[serde(default)]
    pub ram_used_pct: Option<f32>,
    #[serde(default)]
    pub cpu_clock_mhz: Option<f32>,
    #[serde(default)]
    pub cpu_core_voltage_v: Option<f32>,
    #[serde(default)]
    pub npu_load_pct: Option<f32>,
    #[serde(default)]
    pub npu_temp_c: Option<f32>,
    #[serde(default)]
    pub net_download_kbps: Option<f32>,
    #[serde(default)]
    pub net_upload_kbps: Option<f32>,
}

pub async fn poll_lhm(client: &reqwest::Client, url: &str) -> Option<LhmSnapshot> {
    let resp = client.get(url).send().await.ok()?;
    let json: Value = resp.json().await.ok()?;
    let mut snap = LhmSnapshot::default();
    walk_node(&json, &mut snap, "");
    Some(snap)
}

fn walk_node(node: &Value, snap: &mut LhmSnapshot, parent_hint: &str) {
    let text = node.get("Text").and_then(|v| v.as_str()).unwrap_or("");
    let val_str = node.get("Value").and_then(|v| v.as_str()).unwrap_or("");
    let sensor_type = node.get("Type").and_then(|v| v.as_str()).unwrap_or("");
    let next_hint = if text.is_empty() { parent_hint } else { text };

    if sensor_type == "Temperature" || val_str.contains("°C") || val_str.ends_with("C") {
        if let Some(temp) = parse_celsius(val_str) {
            let combined = format!("{} {}", parent_hint, text).to_lowercase();
            let is_distance = combined.contains("distance") || combined.contains("tjmax");
            if !is_distance {
                if combined.contains("gpu core")
                    || (combined.contains("gpu") && snap.gpu_temp_c.is_none())
                {
                    snap.gpu_temp_c = Some(temp);
                } else if combined.contains("npu") {
                    snap.npu_temp_c = Some(temp);
                } else if combined.contains("cpu package")
                    || combined.contains("tctl")
                    || combined.contains("tdie")
                    || (combined.contains("core") && snap.cpu_temp_c.is_none())
                {
                    snap.cpu_temp_c = Some(temp);
                }
            }
        }
    } else if sensor_type == "Power" || val_str.ends_with(" W") {
        if let Some(watts) = parse_unit_value(val_str, "W") {
            let combined = format!("{} {}", parent_hint, text).to_lowercase();
            if combined.contains("gpu package")
                || (combined.contains("gpu power") && snap.gpu_power_w.is_none())
            {
                snap.gpu_power_w = Some(watts);
            } else if combined.contains("cpu package")
                || (combined.contains("package") && combined.contains("cpu") && snap.cpu_power_w.is_none())
            {
                snap.cpu_power_w = Some(watts);
            }
        }
    } else if sensor_type == "Load" || val_str.ends_with(" %") {
        if let Some(pct) = parse_unit_value(val_str, "%") {
            let combined = format!("{} {}", parent_hint, text).to_lowercase();
            if combined.contains("cpu total") {
                snap.cpu_load_pct = Some(pct);
            } else if combined.contains("npu") {
                snap.npu_load_pct = Some(pct);
            } else if combined.contains("gpu core") {
                snap.gpu_load_pct = Some(pct);
            } else if combined.contains("memory") && !combined.contains("virtual") && snap.ram_used_pct.is_none() {
                snap.ram_used_pct = Some(pct);
            }
        }
    } else if sensor_type == "Throughput" || val_str.contains("/s") {
        let kbps = if val_str.contains("MB/s") {
            parse_unit_value(val_str, "MB/s").map(|v| v * 1024.0)
        } else if val_str.contains("KB/s") {
            parse_unit_value(val_str, "KB/s")
        } else if val_str.contains("B/s") {
            parse_unit_value(val_str, "B/s").map(|v| v / 1024.0)
        } else {
            None
        };
        if let Some(rate) = kbps {
            let combined = format!("{} {}", parent_hint, text).to_lowercase();
            if combined.contains("download") {
                snap.net_download_kbps = Some(snap.net_download_kbps.unwrap_or(0.0) + rate);
            } else if combined.contains("upload") {
                snap.net_upload_kbps = Some(snap.net_upload_kbps.unwrap_or(0.0) + rate);
            }
        }
    }

    if let Some(children) = node.get("Children").and_then(|v| v.as_array()) {
        for child in children {
            walk_node(child, snap, next_hint);
        }
    }
}

fn parse_celsius(s: &str) -> Option<f32> {
    parse_unit_value(s, "°C")
}

fn parse_unit_value(s: &str, unit: &str) -> Option<f32> {
    let cleaned = s.replace(unit, "").replace(',', ".").trim().to_string();
    cleaned.split_whitespace().next()?.parse::<f32>().ok()
}
