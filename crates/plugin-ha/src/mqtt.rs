use crate::HaPluginConfig;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub enum HaInboundCommand {
    SetRgbPower(bool),
    SetRgbColor { r: u8, g: u8, b: u8, brightness: Option<u8> },
    SetRgbBrightness(u8),
    ApplyProfile(String),
    ApplyFanPreset(String),
    SetFanActive(bool),
}

pub fn build_discovery_payloads(
    cfg: &HaPluginConfig,
    profile_names: &[String],
    battery_devices: &[(String, String)], // (slug, name)
) -> Vec<(String, Value)> {
    let node = cfg.sanitized_node_id();
    let avail = format!("rgb4all/{node}/availability");
    let device = json!({
        "identifiers": [node],
        "name": cfg.device_name,
        "manufacturer": "rgb4all",
        "model": "Unified Rust RGB, Battery & Fan Controller",
        "sw_version": concat!("v", env!("CARGO_PKG_VERSION")),
    });
    let mut out = Vec::new();

    out.push((
        format!("homeassistant/binary_sensor/{node}_status/config"),
        json!({
            "name": "PC Online",
            "unique_id": format!("{node}_status"),
            "state_topic": avail,
            "device_class": "connectivity",
            "payload_on": "online",
            "payload_off": "offline",
            "device": device,
        }),
    ));

    if cfg.expose_rgb {
        out.push((
            format!("homeassistant/light/{node}_rgb/config"),
            json!({
                "name": "RGB Lighting",
                "unique_id": format!("{node}_rgb"),
                "schema": "json",
                "availability_topic": avail,
                "state_topic": format!("rgb4all/{node}/rgb/state"),
                "command_topic": format!("rgb4all/{node}/rgb/set"),
                "brightness": true,
                "supported_color_modes": ["rgb"],
                "device": device,
            }),
        ));
        if !profile_names.is_empty() {
            out.push((
                format!("homeassistant/select/{node}_rgb_profile/config"),
                json!({
                    "name": "RGB Profile",
                    "unique_id": format!("{node}_rgb_profile"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/profile/state"),
                    "command_topic": format!("rgb4all/{node}/profile/set"),
                    "options": profile_names,
                    "icon": "mdi:palette",
                    "device": device,
                }),
            ));
        }
    }

    if cfg.expose_fan {
        out.push((
            format!("homeassistant/select/{node}_fan_preset/config"),
            json!({
                "name": "Fan Preset",
                "unique_id": format!("{node}_fan_preset"),
                "availability_topic": avail,
                "state_topic": format!("rgb4all/{node}/fan_preset/state"),
                "command_topic": format!("rgb4all/{node}/fan_preset/set"),
                "options": ["Extra Silent", "Silent", "Medium", "High", "BIOS / Auto"],
                "icon": "mdi:fan",
                "device": device,
            }),
        ));
        out.push((
            format!("homeassistant/switch/{node}_fan_active/config"),
            json!({
                "name": "Fan Active Control",
                "unique_id": format!("{node}_fan_active"),
                "availability_topic": avail,
                "state_topic": format!("rgb4all/{node}/fan_active/state"),
                "command_topic": format!("rgb4all/{node}/fan_active/set"),
                "payload_on": "ON",
                "payload_off": "OFF",
                "icon": "mdi:fan-auto",
                "device": device,
            }),
        ));
    }

    if cfg.expose_temps {
        for (key, name) in [
            ("cpu_temp", "CPU Temperature"),
            ("gpu_temp", "GPU Temperature"),
            ("liquid_temp", "AIO Liquid Temperature"),
        ] {
            out.push((
                format!("homeassistant/sensor/{node}_{key}/config"),
                json!({
                    "name": name,
                    "unique_id": format!("{node}_{key}"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/{key}/state"),
                    "device_class": "temperature",
                    "unit_of_measurement": "°C",
                    "state_class": "measurement",
                    "device": device,
                }),
            ));
        }
        for (key, name, icon) in [
            ("cpu_power", "CPU Power", "mdi:flash"),
            ("gpu_power", "GPU Power", "mdi:flash"),
            ("pc_power", "Estimated PC Power", "mdi:lightning-bolt"),
        ] {
            out.push((
                format!("homeassistant/sensor/{node}_{key}/config"),
                json!({
                    "name": name,
                    "unique_id": format!("{node}_{key}"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/{key}/state"),
                    "device_class": "power",
                    "unit_of_measurement": "W",
                    "state_class": "measurement",
                    "icon": icon,
                    "device": device,
                }),
            ));
        }
        for (key, name, icon) in [
            ("cpu_load", "CPU Load", "mdi:cpu-64-bit"),
            ("gpu_load", "GPU Load", "mdi:expansion-card"),
            ("ram_usage", "RAM Usage", "mdi:memory"),
        ] {
            out.push((
                format!("homeassistant/sensor/{node}_{key}/config"),
                json!({
                    "name": name,
                    "unique_id": format!("{node}_{key}"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/{key}/state"),
                    "unit_of_measurement": "%",
                    "state_class": "measurement",
                    "icon": icon,
                    "device": device,
                }),
            ));
        }
    }

    if cfg.expose_fan {
        for (key, name) in [
            ("pump_rpm", "Pump RPM"),
            ("aio_fan_rpm", "AIO Fan RPM"),
            ("gpu_fan_rpm", "GPU Fan RPM"),
        ] {
            out.push((
                format!("homeassistant/sensor/{node}_{key}/config"),
                json!({
                    "name": name,
                    "unique_id": format!("{node}_{key}"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/{key}/state"),
                    "unit_of_measurement": "RPM",
                    "icon": "mdi:fan",
                    "state_class": "measurement",
                    "device": device,
                }),
            ));
        }
    }

    if cfg.expose_battery {
        for (slug, name) in battery_devices {
            out.push((
                format!("homeassistant/sensor/{node}_bat_{slug}/config"),
                json!({
                    "name": format!("{name} Battery"),
                    "unique_id": format!("{node}_bat_{slug}"),
                    "availability_topic": avail,
                    "state_topic": format!("rgb4all/{node}/bat_{slug}/state"),
                    "device_class": "battery",
                    "unit_of_measurement": "%",
                    "state_class": "measurement",
                    "device": device,
                }),
            ));
        }
    }

    out
}

pub fn parse_inbound_command(node: &str, topic: &str, payload: &[u8]) -> Option<HaInboundCommand> {
    let prefix = format!("rgb4all/{node}/");
    let rest = topic.strip_prefix(&prefix)?;
    let text = std::str::from_utf8(payload).ok()?.trim();

    match rest {
        "rgb/set" => {
            let v: Value = serde_json::from_str(text).ok()?;
            let on = v.get("state").and_then(|s| s.as_str()).map(|s| s.eq_ignore_ascii_case("ON"));
            let bri = v
                .get("brightness")
                .and_then(|b| b.as_u64())
                .map(|b| ((b.min(255) as f32 / 255.0) * 100.0).round() as u8);
            if on == Some(false) {
                return Some(HaInboundCommand::SetRgbPower(false));
            }
            if let Some(col) = v.get("color") {
                let r = col.get("r")?.as_u64()? as u8;
                let g = col.get("g")?.as_u64()? as u8;
                let b = col.get("b")?.as_u64()? as u8;
                return Some(HaInboundCommand::SetRgbColor { r, g, b, brightness: bri });
            }
            if let Some(b) = bri {
                return Some(HaInboundCommand::SetRgbBrightness(b));
            }
            on.map(HaInboundCommand::SetRgbPower)
        }
        "profile/set" => {
            if text.is_empty() {
                None
            } else {
                Some(HaInboundCommand::ApplyProfile(text.to_string()))
            }
        }
        "fan_preset/set" => {
            if text.is_empty() {
                None
            } else {
                Some(HaInboundCommand::ApplyFanPreset(text.to_string()))
            }
        }
        "fan_active/set" => Some(HaInboundCommand::SetFanActive(text.eq_ignore_ascii_case("ON"))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_discovery_payloads_and_parses_commands() {
        let cfg = HaPluginConfig {
            node_id: "hangzhou".into(),
            device_name: "Hangzhou PC".into(),
            ..Default::default()
        };
        let payloads = build_discovery_payloads(
            &cfg,
            &["Work".into(), "Gaming".into()],
            &[("g903".into(), "G903".into())],
        );
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/binary_sensor/hangzhou_status/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/light/hangzhou_rgb/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/select/hangzhou_fan_preset/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/sensor/hangzhou_cpu_temp/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/sensor/hangzhou_pc_power/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/sensor/hangzhou_cpu_load/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/sensor/hangzhou_ram_usage/config"));
        assert!(payloads.iter().any(|(t, _)| t == "homeassistant/sensor/hangzhou_bat_g903/config"));
        let (_, cpu_payload) = payloads
            .iter()
            .find(|(t, _)| t == "homeassistant/sensor/hangzhou_cpu_temp/config")
            .unwrap();
        assert_eq!(cpu_payload["availability_topic"], "rgb4all/hangzhou/availability");

        let cmd = parse_inbound_command(
            "hangzhou",
            "rgb4all/hangzhou/rgb/set",
            br#"{"state":"ON","color":{"r":255,"g":0,"b":120},"brightness":128}"#,
        );
        assert!(matches!(cmd, Some(HaInboundCommand::SetRgbColor { r: 255, g: 0, b: 120, brightness: Some(50) })));
        let bri_cmd = parse_inbound_command(
            "hangzhou",
            "rgb4all/hangzhou/rgb/set",
            br#"{"state":"ON","brightness":128}"#,
        );
        assert!(matches!(bri_cmd, Some(HaInboundCommand::SetRgbBrightness(50))));
        assert!(matches!(
            parse_inbound_command("hangzhou", "rgb4all/hangzhou/fan_active/set", b"ON"),
            Some(HaInboundCommand::SetFanActive(true))
        ));
    }
}
