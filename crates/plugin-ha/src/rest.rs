use crate::{HaEntityCard, HaPluginConfig};
use anyhow::{bail, Context, Result};
use rgb_core::RgbColor;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Converts Home Assistant `[hue (0..360), saturation (0..100)]` to `[r, g, b]`.
pub fn hs_to_rgb(h: f32, s: f32) -> [u8; 3] {
    let c = RgbColor::from_hsv(h, (s / 100.0).clamp(0.0, 1.0), 1.0);
    [c.r, c.g, c.b]
}

pub fn parse_ha_states(raw: &Value, synced_ids: &[String]) -> Vec<HaEntityCard> {
    let Some(arr) = raw.as_array() else {
        return Vec::new();
    };
    let mut screen_states: HashMap<String, String> = HashMap::new();
    for item in arr {
        let Some(eid) = item.get("entity_id").and_then(|v| v.as_str()) else {
            continue;
        };
        if let Some(prefix) = eid
            .strip_prefix("switch.")
            .and_then(|s| s.strip_suffix("_screen_state"))
        {
            let st = item
                .get("state")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            screen_states.insert(prefix.to_string(), st);
        }
    }

    let mut out = Vec::new();
    for item in arr {
        let Some(entity_id) = item.get("entity_id").and_then(|v| v.as_str()) else {
            continue;
        };
        if entity_id.to_ascii_lowercase().contains("rgb4all") {
            continue;
        }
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
        let supported_features = attrs
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let supports_transition = (supported_features & 32) != 0;
        let has_manual_effect = attrs
            .get("effect_list")
            .and_then(|v| v.as_array())
            .is_some_and(|list| list.iter().any(|e| e.as_str() == Some("Mode: manual")));
        let supports_rgb = domain == "light"
            && color_modes
                .iter()
                .any(|m| matches!(m.as_str(), "rgb" | "rgbw" | "rgbww" | "hs" | "xy"));
        let supports_brightness = domain == "light"
            && (color_modes.is_empty()
                || color_modes
                    .iter()
                    .any(|m| !matches!(m.as_str(), "onoff" | "unknown")));
        let effect = attrs
            .get("effect")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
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
            })
            .or_else(|| {
                attrs
                    .get("hs_color")
                    .and_then(|v| v.as_array())
                    .and_then(|a| {
                        if a.len() >= 2 {
                            let h = a[0].as_f64()? as f32;
                            let s = a[1].as_f64()? as f32;
                            Some(hs_to_rgb(h, s))
                        } else {
                            None
                        }
                    })
            });
        let brightness = attrs
            .get("brightness")
            .and_then(|v| v.as_u64())
            .map(|b| ((b.min(255) as f32 / 255.0) * 100.0).round() as u8);
        let sub_status = if has_manual_effect || entity_id.ends_with("_ambilight") {
            let prefix = entity_id
                .strip_prefix("light.")
                .and_then(|s| s.strip_suffix("_ambilight"))
                .unwrap_or("");
            if screen_states.get(prefix).is_some_and(|s| s == "off") {
                Some("TV Screen Off".to_string())
            } else {
                effect.clone()
            }
        } else {
            effect.clone()
        };
        let synced = synced_ids.iter().any(|s| s == entity_id);
        out.push(HaEntityCard {
            entity_id: entity_id.to_string(),
            friendly_name,
            domain: domain.to_string(),
            state,
            supports_rgb,
            color_modes,
            has_manual_effect,
            supports_brightness,
            supports_transition,
            effect,
            sub_status,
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

#[allow(clippy::too_many_arguments)]
pub async fn control_single_ha_entity(
    client: &reqwest::Client,
    cfg: &HaPluginConfig,
    ent_meta: Option<&HaEntityCard>,
    entity_id: &str,
    domain: &str,
    turn_on: bool,
    rgb_color: Option<[u8; 3]>,
    brightness_pct: Option<u8>,
    effect: Option<&str>,
    enter_manual_mode: bool,
    transition_sec: Option<f32>,
) -> Result<()> {
    if entity_id.to_ascii_lowercase().contains("rgb4all") {
        return Ok(());
    }
    let resolved_domain = if domain.trim().is_empty() {
        entity_id.split('.').next().unwrap_or("light")
    } else {
        domain
    };
    if resolved_domain == "scene" {
        return call_ha_service(
            client,
            &cfg.ha_url,
            &cfg.ha_token,
            "scene",
            "turn_on",
            json!({ "entity_id": entity_id }),
        )
        .await;
    }
    if !turn_on {
        if ent_meta.is_some_and(|m| m.has_manual_effect) && effect == Some("FOLLOW_VIDEO: STANDARD") {
            return restore_ambilight_video_mode(client, cfg, entity_id).await;
        }
        return call_ha_service(
            client,
            &cfg.ha_url,
            &cfg.ha_token,
            resolved_domain,
            "turn_off",
            json!({ "entity_id": entity_id }),
        )
        .await;
    }

    if resolved_domain != "light" {
        return call_ha_service(
            client,
            &cfg.ha_url,
            &cfg.ha_token,
            resolved_domain,
            "turn_on",
            json!({ "entity_id": entity_id }),
        )
        .await;
    }

    if let Some(eff) = effect {
        if eff != "Mode: manual" {
            return call_ha_service(
                client,
                &cfg.ha_url,
                &cfg.ha_token,
                "light",
                "turn_on",
                json!({
                    "entity_id": entity_id,
                    "effect": eff,
                }),
            )
            .await;
        }
    }

    let bri_255 = brightness_pct.map(|b| ((b.min(100) as f32 / 100.0) * 255.0).round() as u8);
    let is_ambilight = ent_meta.is_some_and(|m| m.has_manual_effect);
    if is_ambilight {
        let needs_manual = enter_manual_mode
            || effect == Some("Mode: manual")
            || ent_meta.and_then(|m| m.effect.as_deref()) != Some("Mode: manual");
        if needs_manual {
            let _ = call_ha_service(
                client,
                &cfg.ha_url,
                &cfg.ha_token,
                "light",
                "turn_on",
                json!({
                    "entity_id": entity_id,
                    "effect": "Mode: manual"
                }),
            )
            .await;
            if rgb_color.is_none() && bri_255.is_none() {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        }
        let mut payload = json!({ "entity_id": entity_id });
        if let Some([r, g, b]) = rgb_color {
            let (h, s) = rgb_to_hs(r, g, b);
            payload["hs_color"] = json!([h, s]);
        }
        if let Some(b255) = bri_255 {
            payload["brightness"] = json!(b255.max(1));
        }
        if ent_meta.is_some_and(|m| m.supports_transition) {
            if let Some(tr) = transition_sec {
                payload["transition"] = json!(tr);
            }
        }
        return call_ha_service(client, &cfg.ha_url, &cfg.ha_token, "light", "turn_on", payload).await;
    }

    let mut payload = json!({ "entity_id": entity_id });
    if let Some([r, g, b]) = rgb_color {
        if let Some(meta) = ent_meta {
            let has_rgb = meta
                .color_modes
                .iter()
                .any(|m| matches!(m.as_str(), "rgb" | "rgbw" | "rgbww"));
            let has_hs = meta
                .color_modes
                .iter()
                .any(|m| matches!(m.as_str(), "hs" | "xy"));
            if has_hs && !has_rgb {
                let (h, s) = rgb_to_hs(r, g, b);
                payload["hs_color"] = json!([h, s]);
            } else if meta.supports_rgb {
                payload["rgb_color"] = json!([r, g, b]);
            }
        } else {
            payload["rgb_color"] = json!([r, g, b]);
        }
    }
    if let Some(b255) = bri_255 {
        if ent_meta.map_or(true, |m| m.supports_brightness) {
            payload["brightness"] = json!(b255.max(1));
        }
    }
    if ent_meta.is_some_and(|m| m.supports_transition) {
        if let Some(tr) = transition_sec {
            payload["transition"] = json!(tr);
        }
    }
    call_ha_service(client, &cfg.ha_url, &cfg.ha_token, "light", "turn_on", payload).await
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
    let mut first_err: Option<anyhow::Error> = None;

    for entity_id in &cfg.synced_entity_ids {
        let domain = entity_id.split('.').next().unwrap_or("light");
        if !matches!(domain, "light" | "switch") {
            continue;
        }
        let ent_meta = entities.iter().find(|e| e.entity_id == *entity_id);
        let res = control_single_ha_entity(
            client,
            cfg,
            ent_meta,
            entity_id,
            domain,
            !off,
            (!off).then_some([color.r, color.g, color.b]),
            (!off).then_some(brightness_pct),
            None,
            enter_manual_mode,
            transition_sec,
        )
        .await;
        if let Err(e) = res {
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
    entities: &[HaEntityCard],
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
        let ent_meta = entities.iter().find(|e| e.entity_id == rule.entity_id);
        let (resolved_domain, turn_on) = match rule.action.as_str() {
            "turn_off" => (domain, false),
            "activate_scene" => ("scene", true),
            _ => (domain, true),
        };
        let _ = control_single_ha_entity(
            client,
            cfg,
            ent_meta,
            &rule.entity_id,
            resolved_domain,
            turn_on,
            rule.rgb_color,
            rule.brightness,
            None,
            true,
            None,
        )
        .await;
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

        let raw = json!([
            {
                "entity_id": "light.living_room_living_room_tv_ambilight",
                "state": "off",
                "attributes": {
                    "friendly_name": "Living Room TV Ambilight",
                    "supported_color_modes": ["hs"],
                    "supported_features": 4,
                    "hs_color": [240.0, 100.0],
                    "effect": "FOLLOW_VIDEO: NATURAL",
                    "effect_list": ["FOLLOW_VIDEO: NATURAL", "Mode: manual"]
                }
            },
            {
                "entity_id": "switch.living_room_living_room_tv_screen_state",
                "state": "off",
                "attributes": { "friendly_name": "TV Screen state" }
            },
            {
                "entity_id": "light.hangzhou_pc_rgb4all_rgb_lighting",
                "state": "on",
                "attributes": { "friendly_name": "Hangzhou PC RGB", "supported_color_modes": ["rgb"] }
            },
            {
                "entity_id": "light.bedroom_fan",
                "state": "on",
                "attributes": { "friendly_name": "Bedroom Light", "supported_color_modes": ["onoff"] }
            }
        ]);
        let cards = parse_ha_states(&raw, &[]);
        assert_eq!(cards.len(), 3);
        assert!(!cards.iter().any(|c| c.entity_id.contains("rgb4all")));
        let ambi = cards.iter().find(|c| c.entity_id.contains("ambilight")).unwrap();
        assert!(ambi.supports_rgb);
        assert!(ambi.has_manual_effect);
        assert!(!ambi.supports_transition);
        assert!(ambi.supports_brightness);
        assert_eq!(ambi.rgb_color, Some([0, 0, 255]));
        assert_eq!(ambi.sub_status.as_deref(), Some("TV Screen Off"));
        assert_eq!(ambi.color_modes, vec!["hs".to_string()]);
        let fan_light = cards.iter().find(|c| c.entity_id == "light.bedroom_fan").unwrap();
        assert!(!fan_light.supports_rgb);
        assert!(!fan_light.supports_brightness);
    }
}
