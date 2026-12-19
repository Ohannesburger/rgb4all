use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255 };

    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn scale(self, brightness_pct: u8) -> Self {
        let f = (brightness_pct.min(100) as f32) / 100.0;
        Self {
            r: ((self.r as f32) * f).round() as u8,
            g: ((self.g as f32) * f).round() as u8,
            b: ((self.b as f32) * f).round() as u8,
        }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: (self.r as f32 + (other.r as f32 - self.r as f32) * t).round() as u8,
            g: (self.g as f32 + (other.g as f32 - self.g as f32) * t).round() as u8,
            b: (self.b as f32 + (other.b as f32 - self.b as f32) * t).round() as u8,
        }
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0;
        let s = s.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self {
            r: ((r1 + m) * 255.0).round() as u8,
            g: ((g1 + m) * 255.0).round() as u8,
            b: ((b1 + m) * 255.0).round() as u8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum Effect {
    Off,
    Static {
        color: RgbColor,
    },
    Breathing {
        color: RgbColor,
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Rainbow {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Wave {
        colors: Vec<RgbColor>,
        #[serde(default = "default_speed")]
        speed: f32,
    },
    TempReactive {
        #[serde(default = "default_temp_source")]
        source: String,
        #[serde(default = "default_low_c")]
        low_c: f32,
        #[serde(default = "default_high_c")]
        high_c: f32,
        cold_color: RgbColor,
        hot_color: RgbColor,
    },
}

fn default_speed() -> f32 {
    1.0
}
fn default_temp_source() -> String {
    "GPU".to_string()
}
fn default_low_c() -> f32 {
    40.0
}
fn default_high_c() -> f32 {
    80.0
}

impl Effect {
    pub fn is_animated(&self) -> bool {
        !matches!(self, Effect::Off | Effect::Static { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceBrand {
    Logitech,
    Nzxt,
    Colorful,
    Corsair,
    Amd,
    Msi,
    Razer,
    SteelSeries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Cooler,
    Motherboard,
    Gpu,
    Memory,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneInfo {
    pub id: String,
    pub name: String,
    pub led_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub brand: DeviceBrand,
    pub kind: DeviceKind,
    pub zones: Vec<ZoneInfo>,
    pub connected: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceState {
    pub enabled: bool,
    pub brightness: u8,
    pub effect: Effect,
}

impl Default for DeviceState {
    fn default() -> Self {
        let color = RgbColor::new(0, 180, 255);
        Self {
            enabled: true,
            brightness: 100,
            effect: Effect::Static { color },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub info: DeviceInfo,
    pub state: DeviceState,
    pub current_color: RgbColor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub master_power: bool,
    pub active_profile: Option<String>,
    #[serde(default)]
    pub devices: HashMap<String, DeviceState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default = "default_brightness")]
    pub brightness: u8,
    pub effect: Effect,
    #[serde(default)]
    pub overrides: HashMap<String, DeviceState>,
}

fn default_brightness() -> u8 {
    80
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_lhm_url")]
    pub lhm_url: String,
}

fn default_bind() -> String {
    "0.0.0.0:7878".to_string()
}
fn default_fps() -> u32 {
    20
}
fn default_lhm_url() -> String {
    "http://127.0.0.1:8085/data.json".to_string()
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            fps: default_fps(),
            lhm_url: default_lhm_url(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogitechDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for LogitechDriverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NzxtDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for NzxtDriverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorfulDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_mb_leds")]
    pub mb_argb_leds: usize,
    #[serde(default = "default_true")]
    pub gpu_enabled: bool,
}

fn default_mb_leds() -> usize {
    24
}

impl Default for ColorfulDriverConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mb_argb_leds: 24,
            gpu_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorsairDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub safe_mode: bool,
}

impl Default for CorsairDriverConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            safe_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmdDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub safe_mode: bool,
}

impl Default for AmdDriverConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            safe_mode: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MsiDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for MsiDriverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RazerDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for RazerDriverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteelSeriesDriverConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for SteelSeriesDriverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DriversConfig {
    #[serde(default)]
    pub logitech: LogitechDriverConfig,
    #[serde(default)]
    pub nzxt: NzxtDriverConfig,
    #[serde(default)]
    pub colorful: ColorfulDriverConfig,
    #[serde(default)]
    pub corsair: CorsairDriverConfig,
    #[serde(default)]
    pub amd: AmdDriverConfig,
    #[serde(default)]
    pub msi: MsiDriverConfig,
    #[serde(default)]
    pub razer: RazerDriverConfig,
    #[serde(default)]
    pub steelseries: SteelSeriesDriverConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub drivers: DriversConfig,
    #[serde(default = "default_effect")]
    pub default_effect: Effect,
    #[serde(default = "default_profiles")]
    pub profiles: Vec<Profile>,
}

fn default_effect() -> Effect {
    Effect::Static {
        color: RgbColor::new(0, 180, 255),
    }
}

fn default_profiles() -> Vec<Profile> {
    vec![
        Profile {
            name: "Work".into(),
            brightness: 80,
            effect: Effect::Static {
                color: RgbColor::new(255, 240, 210),
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Gaming".into(),
            brightness: 100,
            effect: Effect::Rainbow { speed: 1.0 },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Cinema".into(),
            brightness: 30,
            effect: Effect::Static {
                color: RgbColor::new(140, 40, 255),
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "AI Load".into(),
            brightness: 100,
            effect: Effect::TempReactive {
                source: "GPU".into(),
                low_c: 40.0,
                high_c: 80.0,
                cold_color: RgbColor::new(0, 200, 255),
                hot_color: RgbColor::new(255, 40, 20),
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Night".into(),
            brightness: 15,
            effect: Effect::Breathing {
                color: RgbColor::new(255, 90, 20),
                speed: 0.5,
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Off".into(),
            brightness: 0,
            effect: Effect::Off,
            overrides: HashMap::new(),
        },
        Profile {
            name: "Tam Kırmızı".into(),
            brightness: 100,
            effect: Effect::Static {
                color: RgbColor::new(255, 0, 0),
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Tam Beyaz".into(),
            brightness: 100,
            effect: Effect::Static {
                color: RgbColor::new(255, 255, 255),
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Rainbow".into(),
            brightness: 100,
            effect: Effect::Rainbow { speed: 1.0 },
            overrides: HashMap::new(),
        },
    ]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            drivers: DriversConfig::default(),
            default_effect: default_effect(),
            profiles: default_profiles(),
        }
    }
}

impl AppConfig {
    pub fn load_or_default(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => toml::from_str(&raw).unwrap_or_else(|e| {
                tracing::warn!("Failed to parse config {}: {}, using defaults", path.display(), e);
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let raw = toml::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, raw)?;
        Ok(())
    }
}
