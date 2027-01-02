use crate::{HaEntityCard, HaPluginConfig};
use anyhow::{bail, Context, Result};
use rgb_core::RgbColor;
use serde_json::{json, Value};

pub fn parse_ha_states(raw: &Value, synced_ids: &[String]) -> Vec<HaEntityCard> {
    let Some(arr) = raw.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(entity_id) = item.get("entity_id").and_then(|v| v.as_str()) else {
            continue;
        };
        let domain = entity_id.split('.').next().unwrap_or("");
        if !matches!(domain, "light" | "switch" | "fan" | "scene") {
            continue;
        }
        let state = item
            .get("state")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let attrs = item.get("attributes").unwrap_or(&Value::Null);
        let friendly_name = attrs
            .get("friendly_name")
            .and_then(|v| v.as_str())
            .unwrap_or(entity_id)
            .to_string();
        let color_modes: Vec<String> = attrs
            .get("supported_color_modes")
            .and_then(|v| v.as_array())
            .map(|modes| {
                modes
                    .iter()
                    .filter_map(|m| m.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let has_manual_effect = attrs
            .get("effect_list")
            .and_then(|v| v.as_array())
            .is_some_and(|list| list.iter().any(|e| e.as_str() == Some("Mode: manual")));
        let supports_rgb = domain == "light"
            && color_modes
                .iter()
                .any(|m| matches!(m.as_str(), "rgb" | "rgbw" | "rgbww" | "hs" | "xy"));
        let rgb_color = attrs
            .get("rgb_color")
            .and_then(|v| v.as_array())
            .and_then(|a| {
                if a.len() == 3 {
                    Some([
                        a[0].as_u64()? as u8,
                        a[1].as_u64()? as u8,
                        a[2].as_u64()? as u8,
                    ])
                } else {
                    None
                }
            });
        let brightness = attrs
            .get("brightness")
            .and_then(|v| v.as_u64())
            .map(|b| ((b.min(255) as f32 / 255.0) * 100.0).round() as u8);
        let synced = synced_ids.iter().any(|s| s == entity_id);
        out.push(HaEntityCard {
            entity_id: entity_id.to_string(),
            friendly_name,
            domain: domain.to_string(),
            state,
            supports_rgb,
            color_modes,
            has_manual_effect,
            rgb_color,
            brightness,
            synced,
        });
    }
    out.sort_by(|a, b| a.domain.cmp(&b.domain).then(a.friendly_name.cmp(&b.friendly_name)));
    out
}

pub async fn fetch_ha_entities(
    client: &reqwest::Client,
    ha_url: &str,
    token: &str,
    synced_ids: &[String],
) -> Result<Vec<HaEntityCard>> {
    let base = ha_url.trim().trim_end_matches('/');
    if base.is_empty() || token.trim().is_empty() {
        bail!("Home Assistant URL and Long-Lived Access Token are required");
    }
    let url = format!("{base}/api/states");
    let resp = client
        .get(&url)
        .bearer_auth(token.trim())
        .send()
        .await
        .context("Failed to connect to Home Assistant")?;
    if !resp.status().is_success() {
        bail!("Home Assistant returned HTTP {}", resp.status());
    }
    let json: Value = resp.json().await.context("Invalid JSON from Home Assistant")?;
    Ok(parse_ha_states(&json, synced_ids))
}

pub async fn call_ha_service(
    client: &reqwest::Client,
    ha_url: &str,
    token: &str,
    domain: &str,
    service: &str,
    payload: Value,
) -> Result<()> {
    let base = ha_url.trim().trim_end_matches('/');
    if base.is_empty() || token.trim().is_empty() {
        bail!("Home Assistant URL and token are required");
    }
    let url = format!("{base}/api/services/{domain}/{service}");
    let resp = client
        .post(&url)
        .bearer_auth(token.trim())
        .json(&payload)
        .send()
        .await
        .with_context(|| format!("HA service {domain}.{service} failed"))?;
    if !resp.status().is_success() {
        bail!("HA service {domain}.{service} returned HTTP {}", resp.status());
    }
    Ok(())
}

/// Converts 8-bit RGB to Home Assistant `[hue (0..360), saturation (0..100)]`.
pub fn rgb_to_hs(r: u8, g: u8, b: u8) -> (f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let s = if max <= 0.0001 { 0.0 } else { (d / max) * 100.0 };
    let h = if d <= 0.0001 {
        0.0
    } else if (max - rf).abs() < 0.0001 {
        60.0 * (((gf - bf) / d) % 6.0)
    } else if (max - gf).abs() < 0.0001 {
        60.0 * (((bf - rf) / d) + 2.0)
    } else {
        60.0 * (((rf - gf) / d) + 4.0)
    };
    let h_norm = if h < 0.0 { h + 360.0 } else { h };
    ((h_norm * 10.0).round() / 10.0, (s * 10.0).round() / 10.0)
}

pub async fn push_rgb_to_synced_lights(
    client: &reqwest::Client,
    cfg: &HaPluginConfig,
    entities: &[HaEntityCard],
    power_on: bool,
    color: RgbColor,
    brightness_pct: u8,
    enter_manual_mode: bool,
    transition_sec: Option<f32>,
) -> Result<()> {
    if !cfg.sync_lights_enabled || cfg.synced_entity_ids.is_empty() || cfg.ha_token.is_empty() {
        return Ok(());
    }
    let off = !power_on || (color.r == 0 && color.g == 0 && color.b == 0);
    let bri_255 = ((brightness_pct.min(100) as f32 / 100.0) * 255.0).round() as u8;
    let (h, s) = rgb_to_hs(color.r, color.g, color.b);
    let mut first_err: Option<anyhow::Error> = None;

    for entity_id in &cfg.synced_entity_ids {
        // Avoid self-looping rgb4all's own MQTT-discovered light back into HA
        if entity_id.to_ascii_lowercase().contains("rgb4all") {
            continue;
        }
        let domain = entity_id.split('.').next().unwrap_or("light");
        if !matches!(domain, "light" | "switch") {
            continue;
        }
        if off {
            if let Err(e) = call_ha_service(
                client,
                &cfg.ha_url,
                &cfg.ha_token,
                domain,
                "turn_off",
                json!({ "entity_id": entity_id }),
            )
            .await
            {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            continue;
        }
        let ent_meta = entities.iter().find(|e| e.entity_id == *entity_id);
        if domain == "light" && ent_meta.is_some_and(|m| m.has_manual_effect) {
            // Philips TV Ambilight requires two-stage override when in FOLLOW_VIDEO mode:
            // 1) switch effect to "Mode: manual" (only on initial sync/power-on), 2) send hs_color + brightness.
            if enter_manual_mode {
                let _ = call_ha_service(
                    client,
                    &cfg.ha_url,
                    &cfg.ha_token,
                    domain,
                    "turn_on",
                    json!({
                        "entity_id": entity_id,
                        "effect": "Mode: manual"
                    }),
                )
                .await;
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            }
            let mut payload = json!({
                "entity_id": entity_id,
                "hs_color": [h, s],
                "brightness": bri_255.max(1)
            });
            if let Some(tr) = transition_sec {
                payload["transition"] = json!(tr);
            }
            if let Err(e) =
                call_ha_service(client, &cfg.ha_url, &cfg.ha_token, domain, "turn_on", payload)
                    .await
            {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            continue;
        }
        let mut payload = if domain == "switch" {
            json!({ "entity_id": entity_id })
        } else if let Some(meta) = ent_meta {
            let has_rgb = meta
                .color_modes
                .iter()
                .any(|m| matches!(m.as_str(), "rgb" | "rgbw" | "rgbww"));
            let has_hs = meta.color_modes.iter().any(|m| m == "hs");
            if has_hs && !has_rgb {
                json!({
                    "entity_id": entity_id,
                    "hs_color": [h, s],
                    "brightness": bri_255.max(1)
                })
            } else if meta.supports_rgb {
                json!({
                    "entity_id": entity_id,
                    "rgb_color": [color.r, color.g, color.b],
                    "brightness": bri_255.max(1)
                })
            } else {
                json!({ "entity_id": entity_id })
            }
        } else {
            json!({
                "entity_id": entity_id,
                "rgb_color": [color.r, color.g, color.b],
                "brightness": bri_255.max(1)
            })
        };
        if domain == "light" {
            if let Some(tr) = transition_sec {
                payload["transition"] = json!(tr);
            }
        }
        if let Err(e) =
            call_ha_service(client, &cfg.ha_url, &cfg.ha_token, domain, "turn_on", payload).await
        {
            if first_err.is_none() {
                first_err = Some(e);
            }
        }
    }
    if let Some(e) = first_err {
        Err(e)
    } else {
        Ok(())
    }
}

/// Restore a Philips TV Ambilight entity back to screen-following video mode.
pub async fn restore_ambilight_video_mode(
    client: &reqwest::Client,
    cfg: &HaPluginConfig,
    entity_id: &str,
) -> Result<()> {
    if cfg.ha_token.is_empty() {
        return Ok(());
    }
    let _ = call_ha_service(
        client,
        &cfg.ha_url,
        &cfg.ha_token,
        "light",
        "turn_on",
        json!({
            "entity_id": entity_id,
            "effect": "FOLLOW_VIDEO: STANDARD"
        }),
    )
    .await;
    Ok(())
}

pub async fn apply_profile_rules(
    client: &reqwest::Client,
    cfg: &HaPluginConfig,
    profile_name: &str,
) -> Result<()> {
    if cfg.ha_token.is_empty() {
        return Ok(());
    }
    for rule in &cfg.profile_rules {
        if !rule.rgb_profile.eq_ignore_ascii_case(profile_name) {
            continue;
        }
        let domain = rule.entity_id.split('.').next().unwrap_or("light");
        match rule.action.as_str() {
            "turn_off" => {
                let _ = call_ha_service(
                    client,
                    &cfg.ha_url,
                    &cfg.ha_token,
                    domain,
                    "turn_off",
                    json!({ "entity_id": rule.entity_id }),
                )
                .await;
            }
            "activate_scene" => {
                let _ = call_ha_service(
                    client,
                    &cfg.ha_url,
                    &cfg.ha_token,
                    "scene",
                    "turn_on",
                    json!({ "entity_id": rule.entity_id }),
                )
                .await;
            }
            _ => {
                let mut payload = json!({ "entity_id": rule.entity_id });
                if let Some(rgb) = rule.rgb_color {
                    payload["rgb_color"] = json!([rgb[0], rgb[1], rgb[2]]);
                }
                if let Some(bri) = rule.brightness {
                    payload["brightness"] =
                        json!(((bri.min(100) as f32 / 100.0) * 255.0).round() as u8);
                }
                let _ = call_ha_service(
                    client,
                    &cfg.ha_url,
                    &cfg.ha_token,
                    domain,
                    "turn_on",
                    payload,
                )
                .await;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ha_entities_and_filters_domains() {
        let raw = json!([
            {
                "entity_id": "light.h60b0",
                "state": "on",
                "attributes": {
                    "friendly_name": "Govee Uplighter",
                    "supported_color_modes": ["color_temp", "rgb"],
                    "rgb_color": [0, 180, 255],
                    "brightness": 204
                }
            },
            {
                "entity_id": "sensor.cpu_temp",
                "state": "52",
                "attributes": { "friendly_name": "CPU Temp" }
            },
            {
                "entity_id": "scene.cinema",
                "state": "scening",
                "attributes": { "friendly_name": "Cinema" }
            }
        ]);
        let cards = parse_ha_states(&raw, &["light.h60b0".to_string()]);
        assert_eq!(cards.len(), 2);
        let light = cards.iter().find(|c| c.entity_id == "light.h60b0").unwrap();
        assert!(light.supports_rgb);
        assert!(light.synced);
        assert_eq!(light.rgb_color, Some([0, 180, 255]));
        assert_eq!(light.brightness, Some(80));
    }

    #[test]
    fn rgb_to_hs_and_ambilight_manual_effect() {
        let (h, s) = rgb_to_hs(255, 0, 0);
        assert!((h - 0.0).abs() < 0.2);
        assert!((s - 100.0).abs() < 0.2);

        let (hb, sb) = rgb_to_hs(0, 128, 255);
        assert!(hb > 205.0 && hb < 215.0);
        assert!((sb - 100.0).abs() < 0.2);

        let raw = json!([{
            "entity_id": "light.living_room_living_room_tv_ambilight",
            "state": "off",
            "attributes": {
                "friendly_name": "Living Room TV Ambilight",
                "supported_color_modes": ["hs"],
                "effect_list": ["FOLLOW_VIDEO: NATURAL", "Mode: manual"]
            }
        }]);
        let cards = parse_ha_states(&raw, &[]);
        assert_eq!(cards.len(), 1);
        assert!(cards[0].supports_rgb);
        assert!(cards[0].has_manual_effect);
        assert_eq!(cards[0].color_modes, vec!["hs".to_string()]);
    }
}
