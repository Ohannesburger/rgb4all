pub mod engine;
pub mod fancontrol_import;
pub mod nvapi;
pub mod nzxt;
pub mod pawnio;
pub mod presets;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FanPreset {
    ExtraSilent,
    Silent,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixFunction {
    Max,
    Average,
    Min,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HysteresisConfig {
    #[serde(default = "default_hyst_up")]
    pub up_c: f32,
    #[serde(default = "default_hyst_down")]
    pub down_c: f32,
    #[serde(default = "default_resp_up")]
    pub response_up_sec: f32,
    #[serde(default = "default_resp_down")]
    pub response_down_sec: f32,
    #[serde(default = "default_true")]
    pub ignore_at_limits: bool,
}

fn default_hyst_up() -> f32 {
    2.0
}
fn default_hyst_down() -> f32 {
    3.0
}
fn default_resp_up() -> f32 {
    3.0
}
fn default_resp_down() -> f32 {
    5.0
}

impl Default for HysteresisConfig {
    fn default() -> Self {
        Self {
            up_c: 2.0,
            down_c: 3.0,
            response_up_sec: 3.0,
            response_down_sec: 5.0,
            ignore_at_limits: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum FanCurveConfig {
    Graph {
        name: String,
        #[serde(default)]
        hidden: bool,
        temp_source_id: String,
        points: Vec<(f32, f32)>,
        #[serde(default)]
        hysteresis: HysteresisConfig,
    },
    Mix {
        name: String,
        #[serde(default)]
        hidden: bool,
        function: MixFunction,
        curve_names: Vec<String>,
    },
}

impl FanCurveConfig {
    pub fn name(&self) -> &str {
        match self {
            Self::Graph { name, .. } | Self::Mix { name, .. } => name,
        }
    }

    pub fn is_hidden(&self) -> bool {
        match self {
            Self::Graph { hidden, .. } | Self::Mix { hidden, .. } => *hidden,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSensorConfig {
    pub id: String,
    pub name: String,
    pub function: MixFunction,
    pub sources: Vec<String>,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanControlCardConfig {
    pub id: String,
    pub nickname: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub selected_curve: Option<String>,
    #[serde(default)]
    pub paired_fan_sensor_id: Option<String>,
    #[serde(default)]
    pub manual_control: bool,
    #[serde(default = "default_manual_pct")]
    pub manual_pct: f32,
    #[serde(default)]
    pub offset_pct: f32,
    #[serde(default)]
    pub start_pct: f32,
    #[serde(default)]
    pub stop_pct: f32,
    #[serde(default)]
    pub min_pct: f32,
    #[serde(default = "default_max_pct")]
    pub max_pct: f32,
    #[serde(default = "default_step_up")]
    pub step_up_pct_per_sec: f32,
    #[serde(default = "default_step_down")]
    pub step_down_pct_per_sec: f32,
    #[serde(default)]
    pub force_apply: bool,
    #[serde(default)]
    pub calibration: Vec<(f32, f32)>,
}

fn default_manual_pct() -> f32 {
    50.0
}
fn default_max_pct() -> f32 {
    100.0
}
fn default_step_up() -> f32 {
    5.0
}
fn default_step_down() -> f32 {
    5.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FanControlUnit {
    #[default]
    Percent,
    Rpm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanTestStatus {
    pub mode: String, // "global" | "single" | "identify"
    pub target_control_id: Option<String>,
    pub target_pct: f32,
    pub remaining_sec: u32,
    pub include_pumps: bool,
    #[serde(default)]
    pub rpm_deltas: HashMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FanDiagnosticReport {
    pub conflicting_processes: Vec<String>,
    pub notes: Vec<String>,
}

pub fn is_pump_control(id: &str, nickname: &str) -> bool {
    let id_l = id.to_ascii_lowercase();
    let nick_l = nickname.to_ascii_lowercase();
    (id_l.starts_with("/usbhid/1e71/") && id_l.ends_with("/control/0"))
        || nick_l.contains("pump")
        || nick_l.contains("pompa")
}

/// Converts PWM percentage (0..=100) to estimated RPM using calibration table or linear fallback.
pub fn pct_to_rpm(pct: f32, calibration: &[(f32, f32)], fallback_max_rpm: f32) -> f32 {
    let p = pct.clamp(0.0, 100.0);
    if calibration.len() >= 2 {
        let mut pts = calibration.to_vec();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if p <= pts[0].0 {
            return if p <= 0.5 { 0.0 } else { pts[0].1 };
        }
        if let Some(last) = pts.last() {
            if p >= last.0 {
                return last.1;
            }
        }
        for w in pts.windows(2) {
            let (p0, r0) = w[0];
            let (p1, r1) = w[1];
            if p >= p0 && p <= p1 {
                let dp = (p1 - p0).max(0.001);
                let t = (p - p0) / dp;
                return (r0 + (r1 - r0) * t).max(0.0);
            }
        }
    }
    (p / 100.0) * fallback_max_rpm.max(500.0)
}

/// Converts target RPM to PWM percentage (0..=100) using calibration table or linear fallback.
pub fn rpm_to_pct(rpm: f32, calibration: &[(f32, f32)], fallback_max_rpm: f32) -> f32 {
    let r = rpm.max(0.0);
    if r <= 0.5 {
        return 0.0;
    }
    if calibration.len() >= 2 {
        let mut pts = calibration.to_vec();
        pts.sort_by(|a, b| a.1.total_cmp(&b.1));
        if r <= pts[0].1 {
            return pts[0].0.clamp(0.0, 100.0);
        }
        if let Some(last) = pts.last() {
            if r >= last.1 {
                return last.0.clamp(0.0, 100.0);
            }
        }
        for w in pts.windows(2) {
            let (p0, r0) = w[0];
            let (p1, r1) = w[1];
            if r >= r0 && r <= r1 {
                let dr = (r1 - r0).max(0.001);
                let t = (r - r0) / dr;
                return (p0 + (p1 - p0) * t).clamp(0.0, 100.0);
            }
        }
    }
    ((r / fallback_max_rpm.max(500.0)) * 100.0).clamp(0.0, 100.0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanPluginConfig {
    #[serde(default)]
    pub installed: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Safety default: Read-Only Monitoring until explicitly enabled by the user.
    #[serde(default)]
    pub active_control: bool,
    #[serde(default = "default_poll_ms")]
    pub poll_interval_ms: u64,
    #[serde(default = "default_wake_delay")]
    pub wake_resume_delay_sec: u32,
    #[serde(default = "default_true")]
    pub restore_auto_on_exit: bool,
    #[serde(default = "default_true")]
    pub zero_rpm_override: bool,
    /// Safety rule from FanControl audit: never probe NVMe/USB storage or extra RAM SMBus sensors by default.
    #[serde(default = "default_true")]
    pub exclude_storage_and_ram_sensors: bool,
    #[serde(default = "default_true")]
    pub enable_nvapi: bool,
    #[serde(default = "default_true")]
    pub enable_nzxt: bool,
    #[serde(default = "default_true")]
    pub enable_pawnio: bool,
    #[serde(default)]
    pub show_hidden: bool,
    #[serde(default)]
    pub control_unit: FanControlUnit,
    #[serde(default)]
    pub active_preset: Option<FanPreset>,
    #[serde(default)]
    pub controls: Vec<FanControlCardConfig>,
    #[serde(default)]
    pub custom_sensors: Vec<CustomSensorConfig>,
    #[serde(default)]
    pub curves: Vec<FanCurveConfig>,
    #[serde(default)]
    pub nicknames: HashMap<String, String>,
}

fn default_true() -> bool {
    true
}
fn default_poll_ms() -> u64 {
    1000
}
fn default_wake_delay() -> u32 {
    4
}

impl Default for FanPluginConfig {
    fn default() -> Self {
        Self {
            installed: false,
            enabled: true,
            active_control: false,
            poll_interval_ms: 1000,
            wake_resume_delay_sec: 4,
            restore_auto_on_exit: true,
            zero_rpm_override: true,
            exclude_storage_and_ram_sensors: true,
            enable_nvapi: true,
            enable_nzxt: true,
            enable_pawnio: true,
            show_hidden: false,
            control_unit: FanControlUnit::Percent,
            active_preset: None,
            controls: Vec::new(),
            custom_sensors: Vec::new(),
            curves: Vec::new(),
            nicknames: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FanPluginConfigPatch {
    pub installed: Option<bool>,
    pub enabled: Option<bool>,
    pub active_control: Option<bool>,
    pub poll_interval_ms: Option<u64>,
    pub wake_resume_delay_sec: Option<u32>,
    pub restore_auto_on_exit: Option<bool>,
    pub zero_rpm_override: Option<bool>,
    pub exclude_storage_and_ram_sensors: Option<bool>,
    pub enable_nvapi: Option<bool>,
    pub enable_nzxt: Option<bool>,
    pub enable_pawnio: Option<bool>,
    pub show_hidden: Option<bool>,
    pub control_unit: Option<FanControlUnit>,
    pub active_preset: Option<Option<FanPreset>>,
    pub controls: Option<Vec<FanControlCardConfig>>,
    pub custom_sensors: Option<Vec<CustomSensorConfig>>,
    pub curves: Option<Vec<FanCurveConfig>>,
}

impl FanPluginConfigPatch {
    pub fn apply_to(self, cfg: &mut FanPluginConfig) {
        if let Some(v) = self.installed {
            cfg.installed = v;
        }
        if let Some(v) = self.enabled {
            cfg.enabled = v;
        }
        if let Some(v) = self.active_control {
            cfg.active_control = v;
        }
        if let Some(v) = self.poll_interval_ms {
            cfg.poll_interval_ms = v.clamp(250, 5000);
        }
        if let Some(v) = self.wake_resume_delay_sec {
            cfg.wake_resume_delay_sec = v.clamp(1, 15);
        }
        if let Some(v) = self.restore_auto_on_exit {
            cfg.restore_auto_on_exit = v;
        }
        if let Some(v) = self.zero_rpm_override {
            cfg.zero_rpm_override = v;
        }
        if let Some(v) = self.exclude_storage_and_ram_sensors {
            cfg.exclude_storage_and_ram_sensors = v;
        }
        if let Some(v) = self.enable_nvapi {
            cfg.enable_nvapi = v;
        }
        if let Some(v) = self.enable_nzxt {
            cfg.enable_nzxt = v;
        }
        if let Some(v) = self.enable_pawnio {
            cfg.enable_pawnio = v;
        }
        if let Some(v) = self.show_hidden {
            cfg.show_hidden = v;
        }
        if let Some(v) = self.control_unit {
            cfg.control_unit = v;
        }
        if let Some(v) = self.active_preset {
            cfg.active_preset = v;
        }
        if let Some(v) = self.controls {
            cfg.controls = v;
        }
        if let Some(v) = self.custom_sensors {
            cfg.custom_sensors = v;
        }
        if let Some(v) = self.curves {
            cfg.curves = v;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempSensorSnap {
    pub id: String,
    pub name: String,
    pub source: String,
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanSensorSnap {
    pub id: String,
    pub name: String,
    pub rpm: Option<f32>,
    pub duty_pct: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlCardSnap {
    pub id: String,
    pub nickname: String,
    pub backend: String,
    pub enabled: bool,
    pub hidden: bool,
    pub selected_curve: Option<String>,
    pub manual_control: bool,
    pub manual_pct: f32,
    pub target_pct: f32,
    pub measured_pct: Option<f32>,
    pub rpm: Option<f32>,
    pub overridden_external: bool,
    pub failsafe_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurveSnap {
    pub name: String,
    pub is_mix: bool,
    pub hidden: bool,
    pub input_temp_c: Option<f32>,
    pub output_pct: Option<f32>,
    pub active_member: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HardwareBackendStatus {
    pub nvapi_ready: bool,
    pub nzxt_ready: bool,
    pub pawnio_installed: bool,
    pub pawnio_superio_ready: bool,
    pub pawnio_cpu_ready: bool,
    pub superio_chip_name: Option<String>,
    pub lhm_installed: bool,
    pub lhm_bridge_ready: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FanDashboardSnapshot {
    pub config: FanPluginConfig,
    pub backends: HardwareBackendStatus,
    pub temp_sensors: Vec<TempSensorSnap>,
    pub fan_sensors: Vec<FanSensorSnap>,
    pub control_cards: Vec<ControlCardSnap>,
    pub curve_snaps: Vec<CurveSnap>,
    pub suspended: bool,
    #[serde(default)]
    pub test_status: Option<FanTestStatus>,
    #[serde(default)]
    pub diagnostics: FanDiagnosticReport,
}

impl FanPluginConfig {
    pub fn load_or_default(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let raw = serde_json::to_string_pretty(self)?;
        std::fs::write(path, raw)?;
        Ok(())
    }
}
