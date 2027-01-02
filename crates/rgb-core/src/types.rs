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
    ScreenAmbience {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    ColorPulse {
        color: RgbColor,
        #[serde(default = "default_pulse_secondary")]
        secondary: RgbColor,
        #[serde(default = "default_speed")]
        speed: f32,
    },
    SpectrumCycle {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Cyberpunk {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Aurora {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Sunset {
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Candle {
        color: RgbColor,
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Strobe {
        color: RgbColor,
        #[serde(default = "default_speed")]
        speed: f32,
    },
    Police {
        #[serde(default = "default_speed")]
        speed: f32,
    },
}

fn default_speed() -> f32 {
    1.0
}
fn default_pulse_secondary() -> RgbColor {
    RgbColor::new(157, 0, 255)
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
    Sony,
    QmkVia,
    Microsoft,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Headset,
    Gamepad,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RawBatteryInfo {
    pub percent: Option<u8>,
    pub voltage_mv: Option<u16>,
    pub charging: bool,
    pub full: bool,
    pub wired: bool,
    pub sleeping: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub vk: u16,
    pub down: bool,
    #[serde(default)]
    pub delay_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ButtonAction {
    #[default]
    Default,
    HardwareRemap {
        target_cid: u16,
    },
    Preset {
        id: String,
    },
    Shortcut {
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        alt: bool,
        #[serde(default)]
        shift: bool,
        #[serde(default)]
        win: bool,
        vk: u16,
    },
    GShiftHold,
    Macro {
        #[serde(default)]
        name: String,
        #[serde(default)]
        steps: Vec<MacroStep>,
    },
    Gesture {
        #[serde(default)]
        click: Box<ButtonAction>,
        #[serde(default)]
        up: Box<ButtonAction>,
        #[serde(default)]
        down: Box<ButtonAction>,
        #[serde(default)]
        left: Box<ButtonAction>,
        #[serde(default)]
        right: Box<ButtonAction>,
        #[serde(default = "default_gesture_threshold")]
        threshold: i32,
    },
}

fn default_gesture_threshold() -> i32 {
    50
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProgrammableButtonInfo {
    pub cid: u16,
    pub flags: u16,
    #[serde(default)]
    pub diverted: bool,
    #[serde(default)]
    pub remapped_to_cid: Option<u16>,
    #[serde(default)]
    pub rawxy_supported: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MouseTuningInfo {
    pub dpi: Option<u16>,
    pub dpi_min: u16,
    pub dpi_max: u16,
    pub dpi_step: u16,
    pub polling_hz: Option<u16>,
    #[serde(default)]
    pub supported_polling_hz: Vec<u16>,
    /// Logitech HID++ `0x2111`/`0x2110` SmartShift ratchet/free-spin state.
    #[serde(default)]
    pub smartshift_supported: bool,
    #[serde(default)]
    pub smartshift_mode: Option<u8>,
    #[serde(default)]
    pub smartshift_threshold: Option<u8>,
    /// Logitech HID++ `0x2121` Hi-Res / Inverted scroll wheel support.
    #[serde(default)]
    pub hires_scroll_supported: bool,
    #[serde(default)]
    pub hires_scroll_enabled: bool,
    #[serde(default)]
    pub scroll_inverted: bool,
    /// Logitech HID++ `0x1814`/`0x1815` Easy-Switch multi-host support.
    #[serde(default)]
    pub host_count: u8,
    #[serde(default)]
    pub current_host: Option<u8>,
    /// Logitech HID++ `0x1B04` programmable buttons/controls (`MX Master 3S`, `G903`, `G915`).
    #[serde(default)]
    pub programmable_buttons: Vec<ProgrammableButtonInfo>,
    /// Logitech HID++ `0x8310` headset sidetone support & current level (0..=100).
    #[serde(default)]
    pub sidetone_supported: bool,
    #[serde(default)]
    pub sidetone_level: Option<u8>,
    /// Logitech HID++ `0x8300` onboard headset equalizer support & band gains (-12..=12 dB).
    #[serde(default)]
    pub eq_supported: bool,
    #[serde(default)]
    pub eq_bands: Vec<i8>,
    /// Logitech HID++ `0x2150` left thumbwheel support, reporting mode, and inversion.
    #[serde(default)]
    pub thumbwheel_supported: bool,
    #[serde(default)]
    pub thumbwheel_diverted: bool,
    #[serde(default)]
    pub thumbwheel_inverted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MouseTuningPatch {
    #[serde(default)]
    pub dpi: Option<u16>,
    #[serde(default)]
    pub polling_hz: Option<u16>,
    #[serde(default)]
    pub smartshift_mode: Option<u8>,
    #[serde(default)]
    pub smartshift_threshold: Option<u8>,
    #[serde(default)]
    pub hires_scroll: Option<bool>,
    #[serde(default)]
    pub scroll_inverted: Option<bool>,
    #[serde(default)]
    pub switch_host: Option<u8>,
    #[serde(default)]
    pub button_remap: Option<(u16, Option<u16>)>,
    #[serde(default)]
    pub sidetone_level: Option<u8>,
    #[serde(default)]
    pub eq_bands: Option<Vec<i8>>,
    #[serde(default)]
    pub divert_cid: Option<(u16, bool)>,
    #[serde(default)]
    pub divert_cid_rawxy: Option<(u16, bool, bool)>,
    #[serde(default)]
    pub thumbwheel_divert: Option<bool>,
    #[serde(default)]
    pub thumbwheel_inverted: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivertedInputEvent {
    Button { cid: u16, pressed: bool },
    RawXy { dx: i16, dy: i16 },
    ThumbWheel { rotation: i16, status: u8, flags: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThumbWheelMode {
    #[default]
    Native,
    TabSwitch,
    Zoom,
    Volume,
    Custom,
}

fn default_thumbwheel_step() -> u16 {
    15
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThumbWheelConfig {
    #[serde(default)]
    pub mode: ThumbWheelMode,
    #[serde(default)]
    pub inverted: bool,
    #[serde(default)]
    pub up_right: ButtonAction,
    #[serde(default)]
    pub down_left: ButtonAction,
    #[serde(default = "default_thumbwheel_step")]
    pub step_threshold: u16,
}

impl Default for ThumbWheelConfig {
    fn default() -> Self {
        Self {
            mode: ThumbWheelMode::Native,
            inverted: false,
            up_right: ButtonAction::Default,
            down_left: ButtonAction::Default,
            step_threshold: default_thumbwheel_step(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButtonKind {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioFormatSpec {
    pub channels: u16,
    pub bits_per_sample: u16,
    pub sample_rate_hz: u32,
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AudioEndpointInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub format: Option<AudioFormatSpec>,
    #[serde(default)]
    pub available_formats: Vec<AudioFormatSpec>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemAudioState {
    pub system_volume: Option<u8>,
    pub system_muted: Option<bool>,
    pub mic_level: Option<u8>,
    pub mic_muted: Option<bool>,
    #[serde(default)]
    pub backend: String,
    #[serde(default)]
    pub output_endpoints: Vec<AudioEndpointInfo>,
    #[serde(default)]
    pub input_endpoints: Vec<AudioEndpointInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemAudioPatch {
    pub system_volume: Option<u8>,
    pub system_muted: Option<bool>,
    pub mic_level: Option<u8>,
    pub mic_muted: Option<bool>,
    #[serde(default)]
    pub default_output_id: Option<String>,
    #[serde(default)]
    pub default_input_id: Option<String>,
    #[serde(default)]
    pub output_format: Option<AudioFormatSpec>,
    #[serde(default)]
    pub input_format: Option<AudioFormatSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomVoicePreset {
    pub name: String,
    #[serde(default)]
    pub preamp_db: f32,
    #[serde(default = "default_hpf_hz")]
    pub hpf_hz: f32,
    #[serde(default)]
    pub lpf_hz: f32,
    #[serde(default)]
    pub low_db: f32,
    #[serde(default)]
    pub mid_db: f32,
    #[serde(default)]
    pub high_db: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomHeadphonePreset {
    pub name: String,
    #[serde(default)]
    pub bass_db: f32,
    #[serde(default)]
    pub treble_db: f32,
    #[serde(default)]
    pub bands_5: [f32; 5],
    #[serde(default)]
    pub surround_enabled: bool,
    #[serde(default)]
    pub surround_crossfeed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqualizerApoProfile {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub voice_eq_enabled: bool,
    #[serde(default)]
    pub voice_preamp_db: f32,
    #[serde(default)]
    pub voice_low_db: f32,
    #[serde(default)]
    pub voice_mid_db: f32,
    #[serde(default)]
    pub voice_high_db: f32,
    #[serde(default = "default_voice_low_hz")]
    pub voice_low_hz: f32,
    #[serde(default = "default_voice_mid_hz")]
    pub voice_mid_hz: f32,
    #[serde(default = "default_voice_high_hz")]
    pub voice_high_hz: f32,
    #[serde(default = "default_hpf_hz")]
    pub voice_hpf_hz: f32,
    #[serde(default)]
    pub voice_lpf_hz: f32,
    #[serde(default)]
    pub voice_preset: String,
    #[serde(default)]
    pub headphone_eq_enabled: bool,
    #[serde(default)]
    pub headphone_preset: String,
    #[serde(default)]
    pub bass_db: f32,
    #[serde(default)]
    pub treble_db: f32,
    #[serde(default)]
    pub bands_5: [f32; 5],
    #[serde(default)]
    pub surround_enabled: bool,
    #[serde(default)]
    pub surround_mode: String,
    #[serde(default)]
    pub super_stereo: String,
    #[serde(default)]
    pub surround_crossfeed: Option<f32>,
    #[serde(default)]
    pub custom_voice_presets: Vec<CustomVoicePreset>,
    #[serde(default)]
    pub custom_headphone_presets: Vec<CustomHeadphonePreset>,
}

fn default_hpf_hz() -> f32 {
    80.0
}

fn default_voice_low_hz() -> f32 {
    200.0
}

fn default_voice_mid_hz() -> f32 {
    500.0
}

fn default_voice_high_hz() -> f32 {
    3000.0
}

impl Default for EqualizerApoProfile {
    fn default() -> Self {
        Self {
            enabled: false,
            voice_eq_enabled: true,
            voice_preamp_db: -3.0,
            voice_low_db: 1.5,
            voice_mid_db: -2.0,
            voice_high_db: 4.0,
            voice_low_hz: default_voice_low_hz(),
            voice_mid_hz: default_voice_mid_hz(),
            voice_high_hz: default_voice_high_hz(),
            voice_hpf_hz: 90.0,
            voice_lpf_hz: 0.0,
            voice_preset: "Low Voice - Loud".to_string(),
            headphone_eq_enabled: false,
            headphone_preset: "Flat".to_string(),
            bass_db: 0.0,
            treble_db: 0.0,
            bands_5: [0.0; 5],
            surround_enabled: false,
            surround_mode: "gaming".to_string(),
            super_stereo: "off".to_string(),
            surround_crossfeed: None,
            custom_voice_presets: Vec::new(),
            custom_headphone_presets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EqualizerApoStatus {
    pub installed: bool,
    pub config_path: Option<String>,
    pub profile: EqualizerApoProfile,
    pub last_error: Option<String>,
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
    #[serde(default)]
    pub offloaded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub ts: String,
    pub message_en: String,
    pub message_tr: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProcessRule {
    pub process: String,
    pub profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotkeyBinding {
    pub mods: String,
    pub key: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationConfig {
    #[serde(default)]
    pub process_auto_switch_enabled: bool,
    #[serde(default)]
    pub global_hotkeys_enabled: bool,
    #[serde(default)]
    pub lock_screen_blackout_enabled: bool,
    #[serde(default)]
    pub fullscreen_polling_boost: bool,
    #[serde(default = "default_desktop_polling_hz")]
    pub desktop_polling_hz: u16,
    #[serde(default = "default_fullscreen_polling_hz")]
    pub fullscreen_polling_hz: u16,
    #[serde(default = "default_true")]
    pub openrgb_sdk_enabled: bool,
    #[serde(default = "default_process_rules")]
    pub process_rules: Vec<ProcessRule>,
    #[serde(default = "default_hotkeys")]
    pub hotkeys: Vec<HotkeyBinding>,
}

fn default_desktop_polling_hz() -> u16 {
    250
}

fn default_fullscreen_polling_hz() -> u16 {
    1000
}

fn default_process_rules() -> Vec<ProcessRule> {
    vec![
        ProcessRule {
            process: "DCS.exe".into(),
            profile: "Gaming".into(),
        },
        ProcessRule {
            process: "FlightSimulator.exe".into(),
            profile: "Gaming".into(),
        },
        ProcessRule {
            process: "FlightSimulator2024.exe".into(),
            profile: "Gaming".into(),
        },
        ProcessRule {
            process: "vlc.exe".into(),
            profile: "Cinema".into(),
        },
    ]
}

fn default_hotkeys() -> Vec<HotkeyBinding> {
    vec![
        HotkeyBinding {
            mods: "Ctrl+Alt+Shift".into(),
            key: "0".into(),
            action: "TOGGLE_POWER".into(),
        },
        HotkeyBinding {
            mods: "Ctrl+Alt+Shift".into(),
            key: "1".into(),
            action: "Work".into(),
        },
        HotkeyBinding {
            mods: "Ctrl+Alt+Shift".into(),
            key: "2".into(),
            action: "Gaming".into(),
        },
        HotkeyBinding {
            mods: "Ctrl+Alt+Shift".into(),
            key: "3".into(),
            action: "Cinema".into(),
        },
        HotkeyBinding {
            mods: "Ctrl+Alt+Shift".into(),
            key: "4".into(),
            action: "Night".into(),
        },
    ]
}

impl Default for AutomationConfig {
    fn default() -> Self {
        Self {
            process_auto_switch_enabled: false,
            global_hotkeys_enabled: false,
            lock_screen_blackout_enabled: false,
            fullscreen_polling_boost: false,
            desktop_polling_hz: default_desktop_polling_hz(),
            fullscreen_polling_hz: default_fullscreen_polling_hz(),
            openrgb_sdk_enabled: true,
            process_rules: default_process_rules(),
            hotkeys: default_hotkeys(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UiMode {
    Windows,
    Web,
    #[default]
    Modern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TrayIconStyle {
    #[default]
    MonoWhite,
    MonoCyan,
    ColorMascot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub master_power: bool,
    pub active_profile: Option<String>,
    #[serde(default)]
    pub devices: HashMap<String, DeviceState>,
    #[serde(default)]
    pub process_auto_switch_enabled: bool,
    #[serde(default)]
    pub global_hotkeys_enabled: bool,
    #[serde(default)]
    pub lock_screen_blackout_enabled: bool,
    #[serde(default)]
    pub fullscreen_polling_boost: bool,
    #[serde(default = "default_desktop_polling_hz")]
    pub desktop_polling_hz: u16,
    #[serde(default = "default_fullscreen_polling_hz")]
    pub fullscreen_polling_hz: u16,
    #[serde(default = "default_true")]
    pub openrgb_sdk_enabled: bool,
    #[serde(default = "default_true")]
    pub hardware_offload: bool,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub preferred_ui: UiMode,
    #[serde(default)]
    pub tray_icon_style: TrayIconStyle,
    #[serde(default)]
    pub process_rules: Option<Vec<ProcessRule>>,
    #[serde(default)]
    pub hotkeys: Option<Vec<HotkeyBinding>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuTelemetry {
    pub name: Option<String>,
    pub load_pct: Option<f32>,
    pub temp_c: Option<f32>,
    pub power_w: Option<f32>,
    pub clock_mhz: Option<f32>,
    pub core_voltage_v: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamTelemetry {
    pub used_gb: Option<f32>,
    pub total_gb: Option<f32>,
    pub used_pct: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuTelemetry {
    pub name: Option<String>,
    pub util_pct: Option<f32>,
    pub temp_c: Option<f32>,
    pub power_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub clock_mhz: Option<f32>,
    pub mem_clock_mhz: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub fan_pct: Option<f32>,
    pub fan_rpm: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FanTelemetryItem {
    pub id: String,
    pub name: String,
    pub rpm: Option<u32>,
    pub pct: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskTelemetry {
    pub used_gb: Option<f32>,
    pub total_gb: Option<f32>,
    pub used_pct: Option<f32>,
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NpuTelemetry {
    pub name: Option<String>,
    pub load_pct: Option<f32>,
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkTelemetry {
    pub name: Option<String>,
    pub download_kbps: Option<f32>,
    pub upload_kbps: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PcTelemetrySnapshot {
    pub cpu: CpuTelemetry,
    pub ram: RamTelemetry,
    pub gpu: GpuTelemetry,
    #[serde(default)]
    pub disk: DiskTelemetry,
    #[serde(default)]
    pub npu: NpuTelemetry,
    #[serde(default)]
    pub network: NetworkTelemetry,
    pub liquid_temp_c: Option<f32>,
    pub pc_power_w: Option<f32>,
    pub uptime_sec: Option<u64>,
    pub fans: Vec<FanTelemetryItem>,
    #[serde(default)]
    pub pawnio_active: bool,
    #[serde(default)]
    pub lhm_active: bool,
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
    #[serde(default)]
    pub lan_enabled: bool,
    #[serde(default)]
    pub api_token: Option<String>,
}

impl ServerConfig {
    pub fn lan_refused_without_token(&self) -> bool {
        self.lan_enabled && self.active_token().is_none()
    }

    pub fn effective_bind(&self) -> String {
        if self.lan_enabled && self.active_token().is_some() {
            return self.bind.clone();
        }
        if let Some(port) = self.bind.strip_prefix("0.0.0.0:") {
            format!("127.0.0.1:{port}")
        } else if let Some(port) = self.bind.strip_prefix("[::]:") {
            format!("[::1]:{port}")
        } else {
            self.bind.clone()
        }
    }

    pub fn active_token(&self) -> Option<String> {
        self.api_token
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
}

fn default_bind() -> String {
    "0.0.0.0:7878".to_string()
}
fn default_fps() -> u32 {
    60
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
            lan_enabled: false,
            api_token: None,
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
    #[serde(default)]
    pub automation: AutomationConfig,
    #[serde(default = "default_true")]
    pub hardware_offload: bool,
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

pub const MAX_QUICK_PROFILES: usize = 10;

pub const BUILTIN_PROFILE_NAMES: &[&str] = &[
    "Work",
    "Gaming",
    "Cinema",
    "Spectrum",
    "Rainbow",
    "Red",
    "AI Load",
    "Night",
    "Cyberpunk",
    "Aurora",
    "Fire",
    "Police",
];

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
            name: "Red".into(),
            brightness: 100,
            effect: Effect::Static {
                color: RgbColor::new(255, 0, 0),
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
            name: "Cyberpunk".into(),
            brightness: 100,
            effect: Effect::Cyberpunk { speed: 1.0 },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Aurora".into(),
            brightness: 100,
            effect: Effect::Aurora { speed: 0.8 },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Fire".into(),
            brightness: 95,
            effect: Effect::Candle {
                color: RgbColor::new(255, 90, 0),
                speed: 1.0,
            },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Spectrum".into(),
            brightness: 100,
            effect: Effect::SpectrumCycle { speed: 1.0 },
            overrides: HashMap::new(),
        },
        Profile {
            name: "Police".into(),
            brightness: 100,
            effect: Effect::Police { speed: 1.0 },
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
            automation: AutomationConfig::default(),
            hardware_offload: true,
            default_effect: default_effect(),
            profiles: default_profiles(),
        }
    }
}

impl AppConfig {
    pub fn from_toml_str(raw: &str) -> anyhow::Result<Self> {
        let cfg: Self = toml::from_str(raw.trim_start_matches('\u{feff}'))?;
        Ok(cfg)
    }

    pub fn load_or_default(path: &std::path::Path) -> Self {
        let mut cfg = match std::fs::read_to_string(path) {
            Ok(raw) => toml::from_str(&raw).unwrap_or_else(|e| {
                tracing::warn!("Failed to parse config {}: {}, using defaults", path.display(), e);
                Self::default()
            }),
            Err(_) => Self::default(),
        };
        for def in default_profiles() {
            if !cfg
                .profiles
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&def.name))
            {
                cfg.profiles.push(def);
            }
        }
        cfg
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_defaults_are_off() {
        let cfg = AppConfig::default();
        assert!(!cfg.automation.process_auto_switch_enabled);
        assert!(!cfg.automation.global_hotkeys_enabled);
        assert!(!cfg.automation.lock_screen_blackout_enabled);
        assert!(cfg
            .automation
            .process_rules
            .iter()
            .any(|r| r.process.eq_ignore_ascii_case("DCS.exe")));
    }

    #[test]
    fn persisted_state_v015_backward_compat() {
        let raw = r#"{"master_power":true,"active_profile":"Work","devices":{}}"#;
        let ps: PersistedState = serde_json::from_str(raw).expect("deserialize v0.1.5 state");
        assert!(ps.master_power);
        assert!(!ps.process_auto_switch_enabled);
        assert!(!ps.global_hotkeys_enabled);
        assert!(!ps.lock_screen_blackout_enabled);
        assert!(ps.hardware_offload);
        assert!(ps.language.is_none());
        assert_eq!(ps.preferred_ui, UiMode::Modern);
    }

    #[test]
    fn server_effective_bind_respects_lan_flag() {
        let mut s = ServerConfig::default();
        assert!(!s.lan_enabled);
        assert!(!s.lan_refused_without_token());
        assert_eq!(s.effective_bind(), "127.0.0.1:7878");
        s.lan_enabled = true;
        assert!(s.lan_refused_without_token());
        assert_eq!(s.effective_bind(), "127.0.0.1:7878");
        s.api_token = Some("secret-token".to_string());
        assert!(!s.lan_refused_without_token());
        assert_eq!(s.effective_bind(), "0.0.0.0:7878");
    }

    #[test]
    fn app_config_from_toml_str_validates_and_rejects_bad_toml() {
        let valid = "[server]\nlan_enabled = false\nfps = 60\n";
        let parsed = AppConfig::from_toml_str(valid).expect("valid config toml");
        assert!(!parsed.server.lan_enabled);
        assert_eq!(parsed.server.fps, 60);

        assert!(AppConfig::from_toml_str("not = [valid toml").is_err());
        assert!(AppConfig::from_toml_str("[server]\nfps = \"bad\"").is_err());
    }
}
