pub mod mqtt;
pub mod rest;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub use mqtt::{build_discovery_payloads, HaInboundCommand};
pub use rest::{
    apply_profile_rules, call_ha_service, control_single_ha_entity, fetch_ha_entities,
    push_rgb_to_synced_lights, restore_ambilight_video_mode,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HaProfileRule {
    pub rgb_profile: String,
    pub entity_id: String,
    /// "turn_on" | "turn_off" | "activate_scene"
    pub action: String,
    #[serde(default)]
    pub rgb_color: Option<[u8; 3]>,
    #[serde(default)]
    pub brightness: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaPluginConfig {
    #[serde(default)]
    pub installed: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_ha_url")]
    pub ha_url: String,
    #[serde(default)]
    pub ha_token: String,
    #[serde(default = "default_true")]
    pub sync_lights_enabled: bool,
    #[serde(default)]
    pub synced_entity_ids: Vec<String>,
    #[serde(default)]
    pub favorite_entity_ids: Vec<String>,
    #[serde(default)]
    pub rgb_light_entity_ids: Vec<String>,
    #[serde(default)]
    pub switch_fan_entity_ids: Vec<String>,
    #[serde(default)]
    pub mqtt_enabled: bool,
    #[serde(default)]
    pub mqtt_host: String,
    #[serde(default = "default_mqtt_port")]
    pub mqtt_port: u16,
    #[serde(default)]
    pub mqtt_user: String,
    #[serde(default)]
    pub mqtt_pass: String,
    #[serde(default = "default_node_id")]
    pub node_id: String,
    #[serde(default = "default_device_name")]
    pub device_name: String,
    #[serde(default = "default_publish_interval")]
    pub publish_interval_sec: u32,
    #[serde(default = "default_true")]
    pub expose_rgb: bool,
    #[serde(default = "default_true")]
    pub expose_fan: bool,
    #[serde(default = "default_true")]
    pub expose_temps: bool,
    #[serde(default = "default_true")]
    pub expose_battery: bool,
    #[serde(default)]
    pub profile_rules: Vec<HaProfileRule>,
}

fn default_true() -> bool {
    true
}
fn default_ha_url() -> String {
    "http://homeassistant.local:8123".to_string()
}
fn default_mqtt_port() -> u16 {
    1883
}
fn default_node_id() -> String {
    "rgb4all_pc".to_string()
}
fn default_device_name() -> String {
    "PC (rgb4all)".to_string()
}
fn default_publish_interval() -> u32 {
    5
}

impl Default for HaPluginConfig {
    fn default() -> Self {
        Self {
            installed: false,
            enabled: true,
            ha_url: default_ha_url(),
            ha_token: String::new(),
            sync_lights_enabled: true,
            synced_entity_ids: Vec::new(),
            favorite_entity_ids: Vec::new(),
            rgb_light_entity_ids: Vec::new(),
            switch_fan_entity_ids: Vec::new(),
            mqtt_enabled: false,
            mqtt_host: String::new(),
            mqtt_port: 1883,
            mqtt_user: String::new(),
            mqtt_pass: String::new(),
            node_id: default_node_id(),
            device_name: default_device_name(),
            publish_interval_sec: 5,
            expose_rgb: true,
            expose_fan: true,
            expose_temps: true,
            expose_battery: true,
            profile_rules: Vec::new(),
        }
    }
}

/// Allow both `http://` and `https://` for local Home Assistant instances; reject other schemes
/// and cloud metadata endpoints (`169.254.169.254`, `metadata.google.internal`).
pub fn is_valid_http_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    else {
        return false;
    };
    if rest.is_empty() || rest.starts_with('/') || rest.chars().any(char::is_whitespace) {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        host_port
            .trim_start_matches('[')
            .split(']')
            .next()
            .unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    !host.is_empty() && host != "169.254.169.254" && host != "metadata.google.internal"
}

impl HaPluginConfig {
    pub fn load_or_default(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => {
                let cleaned = raw.trim_start_matches('\u{feff}');
                let mut cfg: Self = serde_json::from_str(cleaned).unwrap_or_default();
                let had_plain_token = !cfg.ha_token.is_empty()
                    && !cfg.ha_token.starts_with(rgb_core::win_os::DPAPI_PREFIX);
                let had_plain_pass = !cfg.mqtt_pass.is_empty()
                    && !cfg.mqtt_pass.starts_with(rgb_core::win_os::DPAPI_PREFIX);
                cfg.ha_token = rgb_core::win_os::dpapi_unprotect_str(&cfg.ha_token);
                cfg.mqtt_pass = rgb_core::win_os::dpapi_unprotect_str(&cfg.mqtt_pass);
                if cfg!(windows) && (had_plain_token || had_plain_pass) {
                    let _ = cfg.save(path);
                }
                cfg
            }
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let mut on_disk = self.clone();
        on_disk.ha_token = rgb_core::win_os::dpapi_protect_str(&on_disk.ha_token);
        on_disk.mqtt_pass = rgb_core::win_os::dpapi_protect_str(&on_disk.mqtt_pass);
        let raw = serde_json::to_string_pretty(&on_disk)?;
        std::fs::write(path, raw)?;
        Ok(())
    }

    pub fn sanitized_node_id(&self) -> String {
        let s: String = self
            .node_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = s.trim_matches('_');
        if trimmed.is_empty() {
            "rgb4all_pc".to_string()
        } else {
            trimmed.to_string()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HaPluginConfigPatch {
    pub installed: Option<bool>,
    pub enabled: Option<bool>,
    pub ha_url: Option<String>,
    pub ha_token: Option<String>,
    pub sync_lights_enabled: Option<bool>,
    pub synced_entity_ids: Option<Vec<String>>,
    pub favorite_entity_ids: Option<Vec<String>>,
    pub rgb_light_entity_ids: Option<Vec<String>>,
    pub switch_fan_entity_ids: Option<Vec<String>>,
    pub mqtt_enabled: Option<bool>,
    pub mqtt_host: Option<String>,
    pub mqtt_port: Option<u16>,
    pub mqtt_user: Option<String>,
    pub mqtt_pass: Option<String>,
    pub node_id: Option<String>,
    pub device_name: Option<String>,
    pub publish_interval_sec: Option<u32>,
    pub expose_rgb: Option<bool>,
    pub expose_fan: Option<bool>,
    pub expose_temps: Option<bool>,
    pub expose_battery: Option<bool>,
    pub profile_rules: Option<Vec<HaProfileRule>>,
}

impl HaPluginConfigPatch {
    pub fn apply_to(self, cfg: &mut HaPluginConfig) {
        if let Some(v) = self.installed {
            cfg.installed = v;
        }
        if let Some(v) = self.enabled {
            cfg.enabled = v;
        }
        if let Some(v) = self.ha_url {
            let trimmed = v.trim().trim_end_matches('/');
            if is_valid_http_url(trimmed) {
                cfg.ha_url = trimmed.to_string();
            }
        }
        if let Some(v) = self.ha_token {
            let t = v.trim();
            if !t.is_empty() {
                cfg.ha_token = t.to_string();
            }
        }
        if let Some(v) = self.sync_lights_enabled {
            cfg.sync_lights_enabled = v;
        }
        if let Some(v) = self.synced_entity_ids {
            cfg.synced_entity_ids = v;
        }
        if let Some(v) = self.favorite_entity_ids {
            cfg.favorite_entity_ids = v;
        }
        if let Some(v) = self.rgb_light_entity_ids {
            cfg.rgb_light_entity_ids = v;
        }
        if let Some(v) = self.switch_fan_entity_ids {
            cfg.switch_fan_entity_ids = v;
        }
        if let Some(v) = self.mqtt_enabled {
            cfg.mqtt_enabled = v;
        }
        if let Some(v) = self.mqtt_host {
            cfg.mqtt_host = v.trim().to_string();
        }
        if let Some(v) = self.mqtt_port {
            cfg.mqtt_port = v.max(1);
        }
        if let Some(v) = self.mqtt_user {
            cfg.mqtt_user = v.trim().to_string();
        }
        if let Some(v) = self.mqtt_pass {
            if !v.is_empty() {
                cfg.mqtt_pass = v;
            }
        }
        if let Some(v) = self.node_id {
            cfg.node_id = v.trim().to_string();
        }
        if let Some(v) = self.device_name {
            let t = v.trim();
            if !t.is_empty() {
                cfg.device_name = t.to_string();
            }
        }
        if let Some(v) = self.publish_interval_sec {
            cfg.publish_interval_sec = v.clamp(2, 60);
        }
        if let Some(v) = self.expose_rgb {
            cfg.expose_rgb = v;
        }
        if let Some(v) = self.expose_fan {
            cfg.expose_fan = v;
        }
        if let Some(v) = self.expose_temps {
            cfg.expose_temps = v;
        }
        if let Some(v) = self.expose_battery {
            cfg.expose_battery = v;
        }
        if let Some(v) = self.profile_rules {
            cfg.profile_rules = v;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaEntityCard {
    pub entity_id: String,
    pub friendly_name: String,
    pub domain: String, // "light" | "switch" | "fan" | "scene"
    pub state: String,
    pub supports_rgb: bool,
    #[serde(default)]
    pub color_modes: Vec<String>,
    #[serde(default)]
    pub has_manual_effect: bool,
    #[serde(default)]
    pub supports_brightness: bool,
    #[serde(default)]
    pub supports_transition: bool,
    #[serde(default)]
    pub effect: Option<String>,
    #[serde(default)]
    pub sub_status: Option<String>,
    pub rgb_color: Option<[u8; 3]>,
    pub brightness: Option<u8>,
    pub synced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HaDashboardSnapshot {
    pub config: HaPluginConfig,
    pub has_token: bool,
    pub has_mqtt_pass: bool,
    pub ha_connected: bool,
    pub mqtt_connected: bool,
    pub last_error: Option<String>,
    pub entities: Vec<HaEntityCard>,
    pub last_sync_epoch_sec: Option<u64>,
}

impl HaDashboardSnapshot {
    /// Returns a snapshot copy with secret strings redacted for API/UI responses.
    pub fn redacted(&self) -> Self {
        let mut s = self.clone();
        s.has_token = !self.config.ha_token.is_empty();
        s.has_mqtt_pass = !self.config.mqtt_pass.is_empty();
        s.config.ha_token.clear();
        s.config.mqtt_pass.clear();
        s
    }
}

pub fn now_epoch_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ha_plugin_is_uninstalled_and_redacts_secrets() {
        let mut cfg = HaPluginConfig::default();
        assert!(!cfg.installed);
        cfg.ha_token = "super_secret_token".into();
        cfg.mqtt_pass = "super_secret_pass".into();
        let snap = HaDashboardSnapshot {
            config: cfg,
            ..Default::default()
        }
        .redacted();
        assert!(snap.has_token);
        assert!(snap.has_mqtt_pass);
        assert!(snap.config.ha_token.is_empty());
        assert!(snap.config.mqtt_pass.is_empty());
    }

    #[test]
    fn http_url_validation_allows_local_http_and_https() {
        assert!(is_valid_http_url("http://192.168.31.17:8123"));
        assert!(is_valid_http_url("https://home.example.com:8123"));
        assert!(is_valid_http_url("http://homeassistant.local:8123"));
        assert!(!is_valid_http_url("ftp://192.168.1.1"));
        assert!(!is_valid_http_url("javascript:alert(1)"));
        assert!(!is_valid_http_url("file:///etc/passwd"));
        assert!(!is_valid_http_url("http://"));
        assert!(!is_valid_http_url(""));
        assert!(!is_valid_http_url("http://169.254.169.254/latest/meta-data"));
        assert!(!is_valid_http_url("http://metadata.google.internal/computeMetadata/v1/"));
    }

    #[test]
    fn node_id_sanitization() {
        let cfg = HaPluginConfig {
            node_id: "Hangzhou-PC 01!".into(),
            ..Default::default()
        };
        assert_eq!(cfg.sanitized_node_id(), "hangzhou_pc_01");
    }
}
