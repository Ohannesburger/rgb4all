use crate::i18n::Lang;
use crate::installer::{
    perform_install, perform_uninstall, probe_setup_status, set_startup_task,
    stop_conflicting_vendor_apps, InstallPlan, InstallReport, SetupStatus, UninstallPlan,
};
use anyhow::{bail, Context, Result};
pub use plugin_battery::{
    BatteryChargeState, BatteryDashboardSnapshot, BatteryDeviceCard, BatteryPluginConfig,
    BatteryPluginConfigPatch,
};
pub use plugin_fan::{
    is_pump_control, pct_to_rpm, rpm_to_pct, ControlCardSnap, CurveSnap, CustomSensorConfig,
    FanControlCardConfig, FanControlUnit, FanCurveConfig, FanDashboardSnapshot,
    FanDiagnosticReport, FanPluginConfig, FanPluginConfigPatch, FanPreset, FanSensorSnap,
    FanTestStatus, HardwareBackendStatus, HysteresisConfig, MixFunction, TempSensorSnap,
};
pub use plugin_ha::{
    HaDashboardSnapshot, HaEntityCard, HaPluginConfig, HaPluginConfigPatch, HaProfileRule,
};
use rgb_core::{
    DeviceSnapshot, DeviceState, Effect, HistoryEntry, LhmSnapshot, MouseTuningInfo, ProcessRule,
    Profile, RgbColor, UiMode,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

pub const DEFAULT_DAEMON_URL: &str = "http://127.0.0.1:7878";
pub const GITHUB_LATEST_API: &str =
    "https://api.github.com/repos/Ohannesburger/rgb4all/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatusResponse {
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub master_power: bool,
    #[serde(default)]
    pub active_profile: Option<String>,
    #[serde(default)]
    pub lhm: LhmSnapshot,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub devices: Vec<DeviceSnapshot>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub process_auto_switch_enabled: bool,
    #[serde(default)]
    pub global_hotkeys_enabled: bool,
    #[serde(default)]
    pub lock_screen_blackout_enabled: bool,
    #[serde(default)]
    pub fullscreen_polling_boost: bool,
    #[serde(default = "default_desktop_hz")]
    pub desktop_polling_hz: u16,
    #[serde(default = "default_fullscreen_hz")]
    pub fullscreen_polling_hz: u16,
    #[serde(default = "default_true")]
    pub openrgb_sdk_enabled: bool,
    #[serde(default)]
    pub openrgb_sdk_clients: Vec<String>,
    #[serde(default = "default_true")]
    pub hardware_offload: bool,
    #[serde(default)]
    pub process_rules: Vec<ProcessRule>,
    #[serde(default)]
    pub hotkeys: Vec<rgb_core::types::HotkeyBinding>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub preferred_ui: UiMode,
    #[serde(default)]
    pub tray_icon_style: rgb_core::TrayIconStyle,
    #[serde(default)]
    pub lan_enabled: bool,
    #[serde(default)]
    pub auth_required: bool,
    #[serde(default)]
    pub plugins: PluginsSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginsSummary {
    #[serde(default)]
    pub battery_installed: bool,
    #[serde(default)]
    pub battery_enabled: bool,
    #[serde(default)]
    pub fan_installed: bool,
    #[serde(default)]
    pub fan_enabled: bool,
    #[serde(default)]
    pub fan_active_control: bool,
    #[serde(default)]
    pub ha_installed: bool,
    #[serde(default)]
    pub ha_enabled: bool,
}

fn default_true() -> bool {
    true
}

fn default_desktop_hz() -> u16 {
    250
}

fn default_fullscreen_hz() -> u16 {
    1000
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    #[serde(default)]
    pub is_prerelease: bool,
    #[serde(default)]
    pub is_beta_ahead_of_stable: bool,
    pub release_url: String,
    #[serde(default)]
    pub zip_url: Option<String>,
    #[serde(default)]
    pub zip_name: Option<String>,
    #[serde(default)]
    pub msi_url: Option<String>,
    #[serde(default)]
    pub msi_name: Option<String>,
    #[serde(default)]
    pub sha256_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Static,
    Breathing,
    ColorPulse,
    Rainbow,
    SpectrumCycle,
    Wave,
    Cyberpunk,
    Aurora,
    Sunset,
    Candle,
    Strobe,
    Police,
    TempReactive,
    ScreenAmbience,
    Off,
}

impl EffectKind {
    pub const ALL: [EffectKind; 15] = [
        EffectKind::Static,
        EffectKind::Breathing,
        EffectKind::ColorPulse,
        EffectKind::Rainbow,
        EffectKind::SpectrumCycle,
        EffectKind::Wave,
        EffectKind::Cyberpunk,
        EffectKind::Aurora,
        EffectKind::Sunset,
        EffectKind::Candle,
        EffectKind::Strobe,
        EffectKind::Police,
        EffectKind::TempReactive,
        EffectKind::ScreenAmbience,
        EffectKind::Off,
    ];

    pub fn from_effect(eff: &Effect) -> Self {
        match eff {
            Effect::Static { .. } => Self::Static,
            Effect::Breathing { .. } => Self::Breathing,
            Effect::ColorPulse { .. } => Self::ColorPulse,
            Effect::Rainbow { .. } => Self::Rainbow,
            Effect::SpectrumCycle { .. } => Self::SpectrumCycle,
            Effect::Wave { .. } => Self::Wave,
            Effect::Cyberpunk { .. } => Self::Cyberpunk,
            Effect::Aurora { .. } => Self::Aurora,
            Effect::Sunset { .. } => Self::Sunset,
            Effect::Candle { .. } => Self::Candle,
            Effect::Strobe { .. } => Self::Strobe,
            Effect::Police { .. } => Self::Police,
            Effect::TempReactive { .. } => Self::TempReactive,
            Effect::ScreenAmbience { .. } => Self::ScreenAmbience,
            Effect::Off => Self::Off,
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Static => "eff_Static",
            Self::Breathing => "eff_Breathing",
            Self::ColorPulse => "eff_ColorPulse",
            Self::Rainbow => "eff_Rainbow",
            Self::SpectrumCycle => "eff_SpectrumCycle",
            Self::Wave => "eff_Wave",
            Self::Cyberpunk => "eff_Cyberpunk",
            Self::Aurora => "eff_Aurora",
            Self::Sunset => "eff_Sunset",
            Self::Candle => "eff_Candle",
            Self::Strobe => "eff_Strobe",
            Self::Police => "eff_Police",
            Self::TempReactive => "eff_TempReactive",
            Self::ScreenAmbience => "eff_ScreenAmbience",
            Self::Off => "eff_Off",
        }
    }
}

pub fn build_effect(kind: EffectKind, color: RgbColor) -> Effect {
    build_effect_with_speed(kind, color, 1.0)
}

pub fn build_effect_with_speed(kind: EffectKind, color: RgbColor, speed: f32) -> Effect {
    let s = speed.clamp(0.1, 5.0);
    match kind {
        EffectKind::Off => Effect::Off,
        EffectKind::Static => Effect::Static { color },
        EffectKind::Breathing => Effect::Breathing { color, speed: s },
        EffectKind::ColorPulse => Effect::ColorPulse {
            color,
            secondary: RgbColor::new(157, 0, 255),
            speed: s,
        },
        EffectKind::Rainbow => Effect::Rainbow { speed: s },
        EffectKind::SpectrumCycle => Effect::SpectrumCycle { speed: s },
        EffectKind::Wave => Effect::Wave {
            colors: vec![
                color,
                RgbColor::new(160, 40, 255),
                RgbColor::new(0, 255, 180),
            ],
            speed: 0.8 * s,
        },
        EffectKind::Cyberpunk => Effect::Cyberpunk { speed: s },
        EffectKind::Aurora => Effect::Aurora { speed: 0.8 * s },
        EffectKind::Sunset => Effect::Sunset { speed: 0.8 * s },
        EffectKind::Candle => Effect::Candle { color, speed: s },
        EffectKind::Strobe => Effect::Strobe { color, speed: s },
        EffectKind::Police => Effect::Police { speed: s },
        EffectKind::TempReactive => Effect::TempReactive {
            source: "GPU".into(),
            low_c: 40.0,
            high_c: 80.0,
            cold_color: RgbColor::new(0, 200, 255),
            hot_color: RgbColor::new(255, 40, 20),
        },
        EffectKind::ScreenAmbience => Effect::ScreenAmbience { speed: s },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RgbDeviceGroup {
    pub name: String,
    #[serde(default)]
    pub device_ids: Vec<String>,
    #[serde(default)]
    pub ha_entity_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    #[serde(default = "default_url")]
    pub daemon_url: String,
    #[serde(default = "default_true")]
    pub auto_start_on_launch: bool,
    #[serde(default)]
    pub language: Option<Lang>,
    #[serde(default)]
    pub api_token: Option<String>,
    #[serde(default)]
    pub include_beta_releases: bool,
    #[serde(default)]
    pub preferred_ui: UiMode,
    #[serde(default)]
    pub device_groups: Vec<RgbDeviceGroup>,
}

fn default_url() -> String {
    DEFAULT_DAEMON_URL.to_string()
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            daemon_url: default_url(),
            auto_start_on_launch: true,
            language: None,
            api_token: None,
            include_beta_releases: false,
            preferred_ui: UiMode::Windows,
            device_groups: Vec::new(),
        }
    }
}

impl UiSettings {
    pub fn settings_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rgb4all-ui.json")))
            .unwrap_or_else(|| PathBuf::from("rgb4all-ui.json"))
    }

    pub fn load() -> Self {
        let p = Self::settings_path();
        if let Ok(raw) = std::fs::read_to_string(&p) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let p = Self::settings_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, json);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AutomationPatch {
    pub process_auto_switch_enabled: Option<bool>,
    pub global_hotkeys_enabled: Option<bool>,
    pub lock_screen_blackout_enabled: Option<bool>,
    pub fullscreen_polling_boost: Option<bool>,
    pub desktop_polling_hz: Option<u16>,
    pub fullscreen_polling_hz: Option<u16>,
    pub openrgb_sdk_enabled: Option<bool>,
    pub hardware_offload: Option<bool>,
    pub language: Option<String>,
    pub preferred_ui: Option<UiMode>,
    pub tray_icon_style: Option<rgb_core::TrayIconStyle>,
    pub process_rules: Option<Vec<ProcessRule>>,
    pub hotkeys: Option<Vec<rgb_core::types::HotkeyBinding>>,
}

#[derive(Debug, Clone)]
pub enum ApiCommand {
    Configure {
        base_url: String,
        token: Option<String>,
    },
    FetchStatus,
    RefreshDevices,
    SetPower(bool),
    SetAllEffect {
        effect: Effect,
        brightness: u8,
    },
    SetDeviceState {
        id: String,
        state: DeviceState,
    },
    UpdateAutomation(AutomationPatch),
    ApplyProfile(String),
    UpsertProfile(Profile),
    DeleteProfile(String),
    ImportProfiles(Vec<Profile>),
    CheckUpdates { include_beta: bool },
    ApplyUpdate { include_beta: bool, force_stable: bool },
    StartLocalDaemon,
    ProbeSetup(PathBuf),
    RunInstall(InstallPlan),
    RunUninstall(UninstallPlan),
    SetStartupTask { target_dir: PathBuf, enable: bool },
    StopVendorConflicts(PathBuf),
    BrowseFolder(String),
    FetchBattery,
    InstallBattery,
    UninstallBattery,
    UpdateBatteryConfig(BatteryPluginConfigPatch),
    RefreshBattery,
    FetchFan,
    InstallFan,
    UninstallFan,
    UpdateFanConfig(FanPluginConfigPatch),
    ImportFanControl(String),
    ApplyFanPreset(FanPreset),
    BrowseFanJsonFile(String),
    BrowseExeFile(String),
    ResetFanAuto,
    FanTest {
        mode: String,
        control_id: Option<String>,
        pct: Option<f32>,
        duration_sec: Option<u64>,
        include_pumps: bool,
    },
    FetchMouseTuning(String),
    SetMouseTuning {
        device_id: String,
        dpi: Option<u16>,
        polling_hz: Option<u16>,
    },
    SetMouseTuningPatch {
        device_id: String,
        patch: rgb_core::MouseTuningPatch,
    },
    FetchButtonActions {
        device_id: String,
        layer: u8,
    },
    SetButtonAction {
        device_id: String,
        cid: u16,
        layer: u8,
        action: rgb_core::ButtonAction,
    },
    ImportExternal {
        format: String,
        content: String,
    },
    ExportAllSettingsFile,
    ImportAllSettingsJson(String),
    ExportHaConfigFile,
    ExportFanConfigFile,
    FetchHa,
    InstallHa,
    UninstallHa,
    UpdateHaConfig(HaPluginConfigPatch),
    RefreshHa,
    ControlHaEntity {
        entity_id: String,
        domain: String,
        turn_on: bool,
        rgb_color: Option<[u8; 3]>,
        brightness: Option<u8>,
    },
    GenerateHardwareReport,
}

#[derive(Debug, Clone)]
pub enum ApiEvent {
    Status(StatusResponse),
    AuthRequired,
    DaemonOffline(String),
    UpdateChecked(UpdateCheckResult),
    UpdateApplied { updated_to: String },
    UpdateError(String),
    DaemonStarted,
    ActionError(String),
    SetupProbed(SetupStatus),
    SetupInstallDone {
        report: InstallReport,
        status: SetupStatus,
    },
    SetupOperationDone {
        message: String,
        status: SetupStatus,
        uninstalled: bool,
    },
    SetupOperationError(String),
    FolderSelected(PathBuf),
    ExeFileSelected(String),
    BatterySnapshot(BatteryDashboardSnapshot),
    FanSnapshot(FanDashboardSnapshot),
    FanImportError(String),
    FanJsonFileLoaded { path: PathBuf, content: String },
    MouseTuning { device_id: String, info: MouseTuningInfo },
    ButtonActions {
        device_id: String,
        layer: u8,
        actions: std::collections::HashMap<u16, rgb_core::ButtonAction>,
    },
    ExternalImportResult {
        profiles: usize,
        macros: usize,
        message: String,
    },
    HaSnapshot(HaDashboardSnapshot),
    HardwareReportSaved(Result<String, String>),
    SettingsBackupSaved(Result<String, String>),
    SettingsBackupImported(Result<Vec<String>, String>),
    HaExportSaved(Result<String, String>),
    FanExportSaved(Result<String, String>),
}

pub struct ApiWorker {
    tx: Sender<ApiCommand>,
    rx: Receiver<ApiEvent>,
}

impl ApiWorker {
    pub fn spawn(base_url: String, token: Option<String>) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<ApiCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<ApiEvent>();

        std::thread::Builder::new()
            .name("rgb-ui-api".into())
            .spawn(move || {
                let mut client = DaemonHttp::new(base_url, token);
                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        ApiCommand::Configure { base_url, token } => {
                            client.base_url = normalize_base_url(&base_url);
                            client.token = token.filter(|t| !t.trim().is_empty());
                        }
                        ApiCommand::FetchStatus => match client.get_status() {
                            Ok(st) => {
                                let _ = evt_tx.send(ApiEvent::Status(st));
                            }
                            Err(HttpErr::Unauthorized) => {
                                let _ = evt_tx.send(ApiEvent::AuthRequired);
                            }
                            Err(HttpErr::Offline(msg)) => {
                                let _ = evt_tx.send(ApiEvent::DaemonOffline(msg));
                            }
                            Err(HttpErr::Other(msg)) => {
                                let _ = evt_tx.send(ApiEvent::ActionError(msg));
                            }
                        },
                        ApiCommand::RefreshDevices => {
                            client.emit_status_result(client.post_empty("/api/devices/refresh"), &evt_tx);
                        }
                        ApiCommand::SetPower(on) => {
                            client.emit_status_result(
                                client.post_json("/api/power", &serde_json::json!({ "on": on })),
                                &evt_tx,
                            );
                        }
                        ApiCommand::SetAllEffect { effect, brightness } => {
                            client.emit_status_result(
                                client.post_json(
                                    "/api/all/effect",
                                    &serde_json::json!({ "effect": effect, "brightness": brightness }),
                                ),
                                &evt_tx,
                            );
                        }
                        ApiCommand::SetDeviceState { id, state } => {
                            let path = format!("/api/devices/{}/state", url_encode_segment(&id));
                            client.emit_status_result(client.post_json(&path, &state), &evt_tx);
                        }
                        ApiCommand::UpdateAutomation(patch) => {
                            if let Some(ui_mode) = patch.preferred_ui {
                                let mut cfg = UiSettings::load();
                                cfg.preferred_ui = ui_mode;
                                cfg.save();
                            }
                            let body = serde_json::json!({
                                "process_auto_switch_enabled": patch.process_auto_switch_enabled,
                                "global_hotkeys_enabled": patch.global_hotkeys_enabled,
                                "lock_screen_blackout_enabled": patch.lock_screen_blackout_enabled,
                                "fullscreen_polling_boost": patch.fullscreen_polling_boost,
                                "desktop_polling_hz": patch.desktop_polling_hz,
                                "fullscreen_polling_hz": patch.fullscreen_polling_hz,
                                "openrgb_sdk_enabled": patch.openrgb_sdk_enabled,
                                "hardware_offload": patch.hardware_offload,
                                "language": patch.language,
                                "preferred_ui": patch.preferred_ui,
                                "tray_icon_style": patch.tray_icon_style,
                                "process_rules": patch.process_rules,
                                "hotkeys": patch.hotkeys,
                            });
                            client.emit_status_result(
                                client.post_json("/api/automation", &body),
                                &evt_tx,
                            );
                        }
                        ApiCommand::ApplyProfile(name) => {
                            let path =
                                format!("/api/profiles/{}/apply", url_encode_segment(&name));
                            client.emit_status_result(client.post_empty(&path), &evt_tx);
                        }
                        ApiCommand::UpsertProfile(prof) => {
                            match client.post_json_raw::<_, Vec<Profile>>("/api/profiles", &prof) {
                                Ok(_) => client.emit_status_result(client.get_status(), &evt_tx),
                                Err(HttpErr::Unauthorized) => {
                                    let _ = evt_tx.send(ApiEvent::AuthRequired);
                                }
                                Err(HttpErr::Offline(m)) => {
                                    let _ = evt_tx.send(ApiEvent::DaemonOffline(m));
                                }
                                Err(HttpErr::Other(m)) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(m));
                                }
                            }
                        }
                        ApiCommand::DeleteProfile(name) => {
                            let path = format!("/api/profiles/{}", url_encode_segment(&name));
                            client.emit_status_result(client.delete_status(&path), &evt_tx);
                        }
                        ApiCommand::ImportProfiles(profiles) => {
                            client.emit_status_result(
                                client.post_json("/api/profiles/import", &profiles),
                                &evt_tx,
                            );
                        }
                        ApiCommand::CheckUpdates { include_beta } => match client.check_updates(include_beta) {
                            Ok(res) => {
                                let _ = evt_tx.send(ApiEvent::UpdateChecked(res));
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::UpdateError(e.to_string()));
                            }
                        },
                        ApiCommand::ApplyUpdate { include_beta, force_stable } => match client.apply_update(include_beta, force_stable) {
                            Ok(ver) => {
                                let _ = evt_tx.send(ApiEvent::UpdateApplied { updated_to: ver });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::UpdateError(e.to_string()));
                            }
                        },
                        ApiCommand::FetchBattery => {
                            if let Ok(snap) = client.get_plugin_json::<BatteryDashboardSnapshot>("/api/plugins/battery") {
                                let _ = evt_tx.send(ApiEvent::BatterySnapshot(snap));
                            }
                        }
                        ApiCommand::InstallBattery => {
                            match client.post_plugin_empty::<BatteryDashboardSnapshot>("/api/plugins/battery/install") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::BatterySnapshot(snap));
                                    if let Ok(st) = client.get_status() {
                                        let _ = evt_tx.send(ApiEvent::Status(st));
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::UninstallBattery => {
                            match client.post_plugin_empty::<BatteryDashboardSnapshot>("/api/plugins/battery/uninstall") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::BatterySnapshot(snap));
                                    if let Ok(st) = client.get_status() {
                                        let _ = evt_tx.send(ApiEvent::Status(st));
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::UpdateBatteryConfig(patch) => {
                            match client.post_plugin_json::<_, BatteryDashboardSnapshot>("/api/plugins/battery/config", &patch) {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::BatterySnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::RefreshBattery => {
                            match client.post_plugin_empty::<BatteryDashboardSnapshot>("/api/plugins/battery/refresh") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::BatterySnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::FetchFan => {
                            if let Ok(snap) = client.get_plugin_json::<FanDashboardSnapshot>("/api/plugins/fan") {
                                let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                            }
                        }
                        ApiCommand::InstallFan => {
                            match client.post_plugin_empty::<FanDashboardSnapshot>("/api/plugins/fan/install") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                    if let Ok(st) = client.get_status() {
                                        let _ = evt_tx.send(ApiEvent::Status(st));
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::UninstallFan => {
                            match client.post_plugin_empty::<FanDashboardSnapshot>("/api/plugins/fan/uninstall") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                    if let Ok(st) = client.get_status() {
                                        let _ = evt_tx.send(ApiEvent::Status(st));
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::UpdateFanConfig(patch) => {
                            match client.post_plugin_json::<_, FanDashboardSnapshot>("/api/plugins/fan/config", &patch) {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::ImportFanControl(json) => {
                            let body = serde_json::json!({ "json": json });
                            match client.post_plugin_json::<_, FanDashboardSnapshot>("/api/plugins/fan/import-fancontrol", &body) {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                    if let Ok(st) = client.get_status() {
                                        let _ = evt_tx.send(ApiEvent::Status(st));
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::FanImportError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::ApplyFanPreset(preset) => {
                            let body = serde_json::json!({ "preset": preset });
                            match client.post_plugin_json::<_, FanDashboardSnapshot>("/api/plugins/fan/preset", &body) {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::BrowseFanJsonFile(title) => {
                            if let Some(path) = rgb_core::win_os::browse_for_json_file(&title) {
                                match std::fs::read_to_string(&path) {
                                    Ok(content) => {
                                        let _ = evt_tx.send(ApiEvent::FanJsonFileLoaded { path, content });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(ApiEvent::FanImportError(e.to_string()));
                                    }
                                }
                            }
                        }
                        ApiCommand::ResetFanAuto => {
                            match client.post_plugin_empty::<FanDashboardSnapshot>("/api/plugins/fan/reset-auto") {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::FanTest {
                            mode,
                            control_id,
                            pct,
                            duration_sec,
                            include_pumps,
                        } => {
                            let body = serde_json::json!({
                                "mode": mode,
                                "control_id": control_id,
                                "pct": pct,
                                "duration_sec": duration_sec,
                                "include_pumps": include_pumps,
                            });
                            match client.post_plugin_json::<_, FanDashboardSnapshot>("/api/plugins/fan/test", &body) {
                                Ok(snap) => {
                                    let _ = evt_tx.send(ApiEvent::FanSnapshot(snap));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::FetchMouseTuning(device_id) => {
                            let ep = format!("/api/devices/{}/mouse-tuning", url_encode_segment(&device_id));
                            if let Ok(info) = client.get_plugin_json::<MouseTuningInfo>(&ep) {
                                let _ = evt_tx.send(ApiEvent::MouseTuning { device_id, info });
                            }
                        }
                        ApiCommand::SetMouseTuning {
                            device_id,
                            dpi,
                            polling_hz,
                        } => {
                            let ep = format!("/api/devices/{}/mouse-tuning", url_encode_segment(&device_id));
                            let body = serde_json::json!({ "dpi": dpi, "polling_hz": polling_hz });
                            match client.post_plugin_json::<_, MouseTuningInfo>(&ep, &body) {
                                Ok(info) => {
                                    let _ = evt_tx.send(ApiEvent::MouseTuning { device_id, info });
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::SetMouseTuningPatch { device_id, patch } => {
                            let ep = format!("/api/devices/{}/mouse-tuning", url_encode_segment(&device_id));
                            match client.post_plugin_json::<_, MouseTuningInfo>(&ep, &patch) {
                                Ok(info) => {
                                    let _ = evt_tx.send(ApiEvent::MouseTuning { device_id, info });
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::FetchButtonActions { device_id, layer } => {
                            let ep = format!(
                                "/api/devices/{}/button-actions?layer={}",
                                url_encode_segment(&device_id),
                                layer
                            );
                            if let Ok(actions) = client.get_plugin_json::<std::collections::HashMap<u16, rgb_core::ButtonAction>>(&ep) {
                                let _ = evt_tx.send(ApiEvent::ButtonActions {
                                    device_id,
                                    layer,
                                    actions,
                                });
                            }
                        }
                        ApiCommand::SetButtonAction {
                            device_id,
                            cid,
                            layer,
                            action,
                        } => {
                            let ep = format!("/api/devices/{}/button-actions", url_encode_segment(&device_id));
                            let body = serde_json::json!({ "cid": cid, "layer": layer, "action": action });
                            match client.post_plugin_json::<_, std::collections::HashMap<u16, rgb_core::ButtonAction>>(&ep, &body) {
                                Ok(actions) => {
                                    let _ = evt_tx.send(ApiEvent::ButtonActions {
                                        device_id,
                                        layer,
                                        actions,
                                    });
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::ImportExternal { format, content } => {
                            let body = serde_json::json!({ "format": format, "content": content });
                            match client.post_plugin_json::<_, serde_json::Value>("/api/import/external", &body) {
                                Ok(v) => {
                                    let profiles = v.get("imported_profiles").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                                    let macros = v.get("imported_macros").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                                    let warns = v
                                        .get("warnings")
                                        .and_then(|x| x.as_array())
                                        .map(|arr| {
                                            arr.iter()
                                                .filter_map(|w| w.as_str())
                                                .collect::<Vec<_>>()
                                                .join(" | ")
                                        })
                                        .unwrap_or_default();
                                    let message = if warns.is_empty() {
                                        format!("Imported {profiles} profile(s), {macros} macro(s).")
                                    } else {
                                        format!("Imported {profiles} profile(s), {macros} macro(s). {warns}")
                                    };
                                    let _ = evt_tx.send(ApiEvent::ExternalImportResult {
                                        profiles,
                                        macros,
                                        message,
                                    });
                                    client.emit_status_result(client.get_status(), &evt_tx);
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::ExportAllSettingsFile => {
                            match client.post_plugin_empty::<serde_json::Value>("/api/settings/export-file") {
                                Ok(v) => {
                                    let p = v
                                        .get("path")
                                        .and_then(|x| x.as_str())
                                        .unwrap_or("rgb4all-settings-backup.json")
                                        .to_string();
                                    let _ = evt_tx.send(ApiEvent::SettingsBackupSaved(Ok(p)));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::SettingsBackupSaved(Err(e.to_string())));
                                }
                            }
                        }
                        ApiCommand::ImportAllSettingsJson(raw) => {
                            let parsed: Result<serde_json::Value> =
                                serde_json::from_str(&raw).context("Invalid backup JSON");
                            match parsed {
                                Ok(val) => match client.post_plugin_json::<_, serde_json::Value>("/api/settings/import", &val) {
                                    Ok(v) => {
                                        let restored = v
                                            .get("restored")
                                            .and_then(|x| x.as_array())
                                            .map(|arr| {
                                                arr.iter()
                                                    .filter_map(|i| i.as_str().map(str::to_string))
                                                    .collect::<Vec<_>>()
                                            })
                                            .unwrap_or_default();
                                        let _ = evt_tx.send(ApiEvent::SettingsBackupImported(Ok(restored)));
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(ApiEvent::SettingsBackupImported(Err(e.to_string())));
                                    }
                                },
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::SettingsBackupImported(Err(e.to_string())));
                                }
                            }
                        }
                        ApiCommand::ExportHaConfigFile => {
                            match client.get_plugin_json::<HaDashboardSnapshot>("/api/plugins/ha") {
                                Ok(snap) => {
                                    let out = std::env::current_exe()
                                        .ok()
                                        .and_then(|p| p.parent().map(|d| d.join("ha-config-backup.json")))
                                        .unwrap_or_else(|| PathBuf::from("ha-config-backup.json"));
                                    match serde_json::to_string_pretty(&snap.config)
                                        .map_err(|e| e.to_string())
                                        .and_then(|s| std::fs::write(&out, s).map_err(|e| e.to_string()))
                                    {
                                        Ok(()) => {
                                            let _ = evt_tx.send(ApiEvent::HaExportSaved(Ok(out.display().to_string())));
                                        }
                                        Err(e) => {
                                            let _ = evt_tx.send(ApiEvent::HaExportSaved(Err(e)));
                                        }
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::HaExportSaved(Err(e.to_string())));
                                }
                            }
                        }
                        ApiCommand::ExportFanConfigFile => {
                            match client.get_plugin_json::<serde_json::Value>("/api/plugins/fan/export") {
                                Ok(val) => {
                                    let out = std::env::var_os("USERPROFILE")
                                        .map(PathBuf::from)
                                        .map(|home| {
                                            let dl = home.join("Downloads");
                                            if dl.is_dir() {
                                                dl.join("rgb4all-fan-config.json")
                                            } else {
                                                home.join("Desktop").join("rgb4all-fan-config.json")
                                            }
                                        })
                                        .unwrap_or_else(|| PathBuf::from("rgb4all-fan-config.json"));
                                    match serde_json::to_string_pretty(&val)
                                        .map_err(|e| e.to_string())
                                        .and_then(|s| std::fs::write(&out, s).map_err(|e| e.to_string()))
                                    {
                                        Ok(()) => {
                                            let _ = evt_tx.send(ApiEvent::FanExportSaved(Ok(out.display().to_string())));
                                        }
                                        Err(e) => {
                                            let _ = evt_tx.send(ApiEvent::FanExportSaved(Err(e)));
                                        }
                                    }
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::FanExportSaved(Err(e.to_string())));
                                }
                            }
                        }
                        ApiCommand::FetchHa => {
                            if let Ok(snap) = client.get_plugin_json::<HaDashboardSnapshot>("/api/plugins/ha") {
                                let _ = evt_tx.send(ApiEvent::HaSnapshot(snap));
                            }
                        }
                        ApiCommand::InstallHa => {
                            match client.post_plugin_empty::<HaDashboardSnapshot>("/api/plugins/ha/install") {
                                Ok(snap) => { let _ = evt_tx.send(ApiEvent::HaSnapshot(snap)); }
                                Err(e) => { let _ = evt_tx.send(ApiEvent::ActionError(e.to_string())); }
                            }
                        }
                        ApiCommand::UninstallHa => {
                            match client.post_plugin_empty::<HaDashboardSnapshot>("/api/plugins/ha/uninstall") {
                                Ok(snap) => { let _ = evt_tx.send(ApiEvent::HaSnapshot(snap)); }
                                Err(e) => { let _ = evt_tx.send(ApiEvent::ActionError(e.to_string())); }
                            }
                        }
                        ApiCommand::UpdateHaConfig(patch) => {
                            match client.post_plugin_json::<_, HaDashboardSnapshot>("/api/plugins/ha/config", &patch) {
                                Ok(snap) => { let _ = evt_tx.send(ApiEvent::HaSnapshot(snap)); }
                                Err(e) => { let _ = evt_tx.send(ApiEvent::ActionError(e.to_string())); }
                            }
                        }
                        ApiCommand::RefreshHa => {
                            match client.post_plugin_empty::<HaDashboardSnapshot>("/api/plugins/ha/refresh") {
                                Ok(snap) => { let _ = evt_tx.send(ApiEvent::HaSnapshot(snap)); }
                                Err(e) => { let _ = evt_tx.send(ApiEvent::ActionError(e.to_string())); }
                            }
                        }
                        ApiCommand::ControlHaEntity {
                            entity_id,
                            domain,
                            turn_on,
                            rgb_color,
                            brightness,
                        } => {
                            let body = serde_json::json!({
                                "entity_id": entity_id,
                                "domain": domain,
                                "turn_on": turn_on,
                                "rgb_color": rgb_color,
                                "brightness": brightness,
                            });
                            match client.post_plugin_json::<_, HaDashboardSnapshot>("/api/plugins/ha/entity/control", &body) {
                                Ok(snap) => { let _ = evt_tx.send(ApiEvent::HaSnapshot(snap)); }
                                Err(e) => { let _ = evt_tx.send(ApiEvent::ActionError(e.to_string())); }
                            }
                        }
                        ApiCommand::GenerateHardwareReport => {
                            match client.post_plugin_empty::<serde_json::Value>("/api/hardware/report") {
                                Ok(v) => {
                                    let p = v
                                        .get("path")
                                        .and_then(|x| x.as_str())
                                        .unwrap_or("User Hardware Report.json")
                                        .to_string();
                                    let _ = evt_tx.send(ApiEvent::HardwareReportSaved(Ok(p)));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(ApiEvent::HardwareReportSaved(Err(e.to_string())));
                                }
                            }
                        }
                        ApiCommand::StartLocalDaemon => match spawn_local_daemon() {
                            Ok(()) => {
                                let _ = evt_tx.send(ApiEvent::DaemonStarted);
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::ActionError(e.to_string()));
                            }
                        },
                        ApiCommand::ProbeSetup(dir) => {
                            let st = probe_setup_status(&dir);
                            let _ = evt_tx.send(ApiEvent::SetupProbed(st));
                        }
                        ApiCommand::RunInstall(plan) => match perform_install(&plan) {
                            Ok(report) => {
                                let st = probe_setup_status(&plan.target_dir);
                                let _ = evt_tx.send(ApiEvent::SetupInstallDone {
                                    report,
                                    status: st,
                                });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::SetupOperationError(e.to_string()));
                            }
                        },
                        ApiCommand::RunUninstall(plan) => match perform_uninstall(&plan) {
                            Ok(msg) => {
                                let st = probe_setup_status(&plan.target_dir);
                                let _ = evt_tx.send(ApiEvent::SetupOperationDone {
                                    message: msg,
                                    status: st,
                                    uninstalled: true,
                                });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(ApiEvent::SetupOperationError(e.to_string()));
                            }
                        },
                        ApiCommand::SetStartupTask { target_dir, enable } => {
                            match set_startup_task(&target_dir, enable) {
                                Ok(()) => {
                                    let st = probe_setup_status(&target_dir);
                                    let _ = evt_tx.send(ApiEvent::SetupOperationDone {
                                        message: if enable {
                                            "Windows startup task enabled".into()
                                        } else {
                                            "Windows startup task disabled".into()
                                        },
                                        status: st,
                                        uninstalled: false,
                                    });
                                }
                                Err(e) => {
                                    let _ =
                                        evt_tx.send(ApiEvent::SetupOperationError(e.to_string()));
                                }
                            }
                        }
                        ApiCommand::StopVendorConflicts(dir) => {
                            stop_conflicting_vendor_apps();
                            if let Ok(st) = client.post_empty("/api/devices/refresh") {
                                let _ = evt_tx.send(ApiEvent::Status(st));
                            }
                            let st = probe_setup_status(&dir);
                            let _ = evt_tx.send(ApiEvent::SetupOperationDone {
                                message: "Stopped conflicting vendor RGB processes/services".into(),
                                status: st,
                                uninstalled: false,
                            });
                        }
                        ApiCommand::BrowseExeFile(title) => {
                            if let Some(path) = rgb_core::win_os::browse_for_exe_file(&title) {
                                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                    let _ = evt_tx.send(ApiEvent::ExeFileSelected(name.to_string()));
                                }
                            }
                        }
                        ApiCommand::BrowseFolder(title) => {
                            if let Some(dir) = rgb_core::win_os::browse_for_folder(&title) {
                                let _ = evt_tx.send(ApiEvent::FolderSelected(dir));
                            }
                        }
                    }
                }
            })
            .expect("spawn rgb-ui API worker thread");

        Self {
            tx: cmd_tx,
            rx: evt_rx,
        }
    }

    pub fn send(&self, cmd: ApiCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<ApiEvent> {
        self.rx.try_recv().ok()
    }
}

enum HttpErr {
    Unauthorized,
    Offline(String),
    Other(String),
}

struct DaemonHttp {
    base_url: String,
    token: Option<String>,
    short: reqwest::blocking::Client,
    long: reqwest::blocking::Client,
}

impl DaemonHttp {
    fn new(base_url: String, token: Option<String>) -> Self {
        let short = reqwest::blocking::Client::builder()
            .user_agent(concat!("rgb4all-ui/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(3))
            .build()
            .expect("build short reqwest client");
        let long = reqwest::blocking::Client::builder()
            .user_agent(concat!("rgb4all-ui/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(60))
            .build()
            .expect("build long reqwest client");
        Self {
            base_url: normalize_base_url(&base_url),
            token: token.filter(|t| !t.trim().is_empty()),
            short,
            long,
        }
    }

    fn apply_auth(
        &self,
        req: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        if let Some(ref tok) = self.token {
            req.header("Authorization", format!("Bearer {tok}"))
                .header("X-API-Token", tok)
        } else {
            req
        }
    }

    fn emit_status_result(&self, res: std::result::Result<StatusResponse, HttpErr>, tx: &Sender<ApiEvent>) {
        match res {
            Ok(st) => {
                let _ = tx.send(ApiEvent::Status(st));
            }
            Err(HttpErr::Unauthorized) => {
                let _ = tx.send(ApiEvent::AuthRequired);
            }
            Err(HttpErr::Offline(m)) => {
                let _ = tx.send(ApiEvent::DaemonOffline(m));
            }
            Err(HttpErr::Other(m)) => {
                let _ = tx.send(ApiEvent::ActionError(m));
            }
        }
    }

    fn get_status(&self) -> std::result::Result<StatusResponse, HttpErr> {
        let url = format!("{}/api/status", self.base_url);
        let resp = self
            .apply_auth(self.short.get(&url))
            .send()
            .map_err(|e| HttpErr::Offline(e.to_string()))?;
        parse_status_response(resp)
    }

    fn post_empty(&self, path: &str) -> std::result::Result<StatusResponse, HttpErr> {
        let url = format!("{}{path}", self.base_url);
        let client = if path.contains("refresh") {
            &self.long
        } else {
            &self.short
        };
        let resp = self
            .apply_auth(client.post(&url))
            .send()
            .map_err(|e| HttpErr::Offline(e.to_string()))?;
        parse_status_response(resp)
    }

    fn post_json<T: Serialize>(
        &self,
        path: &str,
        body: &T,
    ) -> std::result::Result<StatusResponse, HttpErr> {
        self.post_json_raw(path, body)
    }

    fn post_json_raw<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: &T,
    ) -> std::result::Result<R, HttpErr> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .apply_auth(self.short.post(&url).json(body))
            .send()
            .map_err(|e| HttpErr::Offline(e.to_string()))?;
        parse_json_response(resp)
    }

    fn delete_status(&self, path: &str) -> std::result::Result<StatusResponse, HttpErr> {
        let url = format!("{}{path}", self.base_url);
        let resp = self
            .apply_auth(self.short.delete(&url))
            .send()
            .map_err(|e| HttpErr::Offline(e.to_string()))?;
        parse_status_response(resp)
    }

    fn check_updates(&self, include_beta: bool) -> Result<UpdateCheckResult> {
        // Prefer daemon's /api/update/check when online; fall back to direct GitHub query when daemon is offline.
        let daemon_url = format!(
            "{}/api/update/check?include_beta={}",
            self.base_url,
            if include_beta { "true" } else { "false" }
        );
        if let Ok(resp) = self.apply_auth(self.long.get(&daemon_url)).send() {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<UpdateCheckResult>() {
                    return Ok(parsed);
                }
            }
        }

        #[derive(Deserialize)]
        struct GhRel {
            tag_name: String,
            html_url: String,
            #[serde(default)]
            prerelease: bool,
        }
        let rel: GhRel = self
            .long
            .get(GITHUB_LATEST_API)
            .header("Accept", "application/vnd.github+json")
            .send()
            .context("Failed to query GitHub releases/latest")?
            .error_for_status()
            .context("GitHub releases/latest returned error")?
            .json()
            .context("Failed to parse GitHub release")?;

        let current = concat!("v", env!("CARGO_PKG_VERSION")).to_string();
        Ok(UpdateCheckResult {
            update_available: is_newer_semver(&rel.tag_name, &current),
            current_version: current,
            latest_version: rel.tag_name,
            is_prerelease: rel.prerelease,
            is_beta_ahead_of_stable: false,
            release_url: rel.html_url,
            zip_url: None,
            zip_name: None,
            msi_url: None,
            msi_name: None,
            sha256_url: None,
        })
    }

    fn apply_update(&self, include_beta: bool, force_stable: bool) -> Result<String> {
        #[derive(Deserialize)]
        struct ApplyResp {
            #[serde(default)]
            updated_to: String,
            #[serde(default)]
            error: Option<String>,
        }
        let url = format!("{}/api/update/apply", self.base_url);
        let resp = self
            .apply_auth(self.long.post(&url))
            .json(&serde_json::json!({
                "include_beta": include_beta,
                "force_stable": force_stable,
            }))
            .send()
            .context("Daemon unreachable for update")?;
        let status = resp.status();
        let body: ApplyResp = resp.json().unwrap_or(ApplyResp {
            updated_to: String::new(),
            error: Some(format!("HTTP {status}")),
        });
        if !status.is_success() {
            bail!(body.error.unwrap_or_else(|| format!("HTTP {status}")));
        }
        Ok(body.updated_to)
    }

    fn get_plugin_json<R: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<R> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.apply_auth(self.short.get(&url)).send()?;
        if !resp.status().is_success() {
            bail!("HTTP {}", resp.status());
        }
        Ok(resp.json::<R>()?)
    }

    fn post_plugin_empty<R: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<R> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.apply_auth(self.long.post(&url)).send()?;
        if !resp.status().is_success() {
            bail!("HTTP {}", resp.status());
        }
        Ok(resp.json::<R>()?)
    }

    fn post_plugin_json<T: Serialize, R: for<'de> Deserialize<'de>>(&self, path: &str, body: &T) -> Result<R> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.apply_auth(self.short.post(&url).json(body)).send()?;
        if !resp.status().is_success() {
            bail!("HTTP {}", resp.status());
        }
        Ok(resp.json::<R>()?)
    }
}

fn parse_status_response(resp: reqwest::blocking::Response) -> std::result::Result<StatusResponse, HttpErr> {
    parse_json_response(resp)
}

fn parse_json_response<R: for<'de> Deserialize<'de>>(
    resp: reqwest::blocking::Response,
) -> std::result::Result<R, HttpErr> {
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(HttpErr::Unauthorized);
    }
    if !status.is_success() {
        return Err(HttpErr::Other(format!("HTTP {status}")));
    }
    resp.json::<R>().map_err(|e| HttpErr::Other(e.to_string()))
}

pub fn normalize_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        DEFAULT_DAEMON_URL.to_string()
    } else if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    }
}

pub fn url_encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => {
                use std::fmt::Write;
                let _ = write!(&mut out, "%{b:02X}");
            }
        }
    }
    out
}

pub fn parse_semver(tag: &str) -> (u64, u64, u64) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let main = clean.split('-').next().unwrap_or(clean);
    let mut parts = main.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer_semver(remote: &str, local: &str) -> bool {
    parse_semver(remote) > parse_semver(local)
}

pub fn find_daemon_executable() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "rgb4all.exe" } else { "rgb4all" };
    if let Ok(cur) = std::env::current_exe() {
        let cur_name = cur
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if cur_name == exe_name {
            return Some(cur);
        }
        if let Some(dir) = cur.parent() {
            let sibling = dir.join(exe_name);
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    let cwd_candidate = PathBuf::from(exe_name);
    if cwd_candidate.exists() {
        return Some(cwd_candidate);
    }
    None
}

pub fn spawn_local_daemon() -> Result<()> {
    let bin = find_daemon_executable().unwrap_or_else(|| {
        PathBuf::from(if cfg!(windows) { "rgb4all.exe" } else { "rgb4all" })
    });
    let mut cmd = std::process::Command::new(&bin);
    cmd.arg("serve");
    if let Some(parent) = bin.parent().filter(|p| !p.as_os_str().is_empty()) {
        cmd.current_dir(parent);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);
    }
    cmd.spawn()
        .with_context(|| format!("Failed to start daemon '{}'", bin.display()))?;
    Ok(())
}

pub fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return;
    }
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = OsStr::new(trimmed).encode_wide().chain(Some(0)).collect();
        unsafe {
            ShellExecuteW(
                null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(trimmed).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_response_defaults_match_safety_policy() {
        let raw = r#"{
            "app": "rgb4all",
            "version": "v0.4.0",
            "master_power": true,
            "lhm": {"cpu_temp_c": 45.0, "gpu_temp_c": 51.0},
            "profiles": [],
            "devices": [],
            "history": [],
            "conflicts": []
        }"#;
        let parsed: StatusResponse = serde_json::from_str(raw).expect("parse StatusResponse");
        assert!(parsed.master_power);
        assert!(parsed.hardware_offload);
        assert!(!parsed.process_auto_switch_enabled);
        assert!(!parsed.global_hotkeys_enabled);
        assert!(!parsed.lock_screen_blackout_enabled);
    }

    #[test]
    fn build_effect_covers_all_seven_modes() {
        let c = RgbColor::new(0, 180, 255);
        for kind in EffectKind::ALL {
            let eff = build_effect(kind, c);
            let json = serde_json::to_string(&eff).expect("serialize effect");
            assert!(!json.is_empty());
        }
        assert!(matches!(
            build_effect(EffectKind::ScreenAmbience, c),
            Effect::ScreenAmbience { .. }
        ));
    }

    #[test]
    fn semver_and_url_helpers_work() {
        assert!(is_newer_semver("v0.5.1", "v0.5.0-dev"));
        assert!(!is_newer_semver("v0.4.0", "v0.5.0-dev"));
        assert_eq!(normalize_base_url("127.0.0.1:7878/"), "http://127.0.0.1:7878");
        assert_eq!(url_encode_segment("Tam Kırmızı"), "Tam%20K%C4%B1rm%C4%B1z%C4%B1");
    }
}
