use crate::api::{
    build_effect, build_effect_with_speed, normalize_base_url, open_external_url, ApiCommand,
    ApiEvent, ApiWorker, AutomationPatch, BatteryDashboardSnapshot, EffectKind,
    FanDashboardSnapshot, StatusResponse, UiSettings, UpdateCheckResult,
};
use crate::i18n::{detect_default_lang, localize_history_kind, localize_profile_name, tr, Lang};
use crate::installer::{
    default_install_dir, load_install_log, open_install_log, relaunch_as_admin, InstallPlan,
    SetupStatus, UninstallPlan,
};
use crate::rig_preview::RigPreviewState;
use crate::theme::{
    apply_theme, draw_window_titlebar_controls, github_icon_button, glass_frame,
    glass_subcard, gradient_button, handle_frameless_resize, icon_pill_badge, load_logo_texture,
    paint_ambient_background, paint_brand_title_sized, paint_vector_icon, pill_badge,
    pill_toggle_switch, profile_chip_button, styled_icon_button, BtnStyle, VectorIcon, BG_BASE,
    BORDER_HI, BORDER_SUBTLE, CYAN, CYAN_SOFT, DANGER, EMERALD, EMERALD_SOFT, SURFACE_DEEP,
    SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, VIOLET_SOFT, WARN_SOFT,
};
use eframe::egui::{
    self, Align, Color32, ComboBox, CornerRadius, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureHandle, Ui, Vec2,
};
use rgb_core::{DeviceBrand, DeviceKind, DeviceSnapshot, DeviceState, Effect, Profile, RgbColor, UiMode};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const UI_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const GLOBAL_COLOR_SWATCHES: [([u8; 3], &str); 16] = [
    ([255, 0, 0], "Red / Kırmızı (#FF0000)"),
    ([255, 23, 68], "Crimson / Kızıl (#FF1744)"),
    ([255, 85, 0], "Orange / Turuncu (#FF5500)"),
    ([255, 179, 0], "Gold / Altın (#FFB300)"),
    ([255, 238, 0], "Yellow / Sarı (#FFEE00)"),
    ([0, 255, 0], "Green / Yeşil (#00FF00)"),
    ([0, 230, 118], "Emerald / Zümrüt (#00E676)"),
    ([0, 255, 213], "Turquoise / Turkuaz (#00FFD5)"),
    ([0, 180, 255], "Cyan / Camgöbeği (#00B4FF)"),
    ([0, 68, 255], "Blue / Mavi (#0044FF)"),
    ([94, 53, 177], "Indigo / Çivit (#5E35B1)"),
    ([157, 0, 255], "Purple / Mor (#9D00FF)"),
    ([255, 0, 170], "Magenta (#FF00AA)"),
    ([255, 102, 204], "Pink / Pembe (#FF66CC)"),
    ([255, 240, 210], "Warm White / Sıcak Beyaz (#FFF0D2)"),
    ([255, 255, 255], "Pure White / Tam Beyaz (#FFFFFF)"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchMode {
    Normal,
    OpenSetup,
    OpenUninstall,
    SetupComplete(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum NavTab {
    Dashboard,
    Battery,
    Fan,
    HomeAssistant,
    Devices,
    Profiles,
    Automation,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrandFilter {
    All,
    Brand(DeviceBrand),
}

impl BrandFilter {
    fn label(self, lang: Lang, count: usize) -> String {
        match self {
            BrandFilter::All => format!("{} ({count})", tr(lang, "filter_all")),
            BrandFilter::Brand(b) => format!("{b:?} ({count})"),
        }
    }
}

#[derive(Debug, Clone)]
struct DeviceEditDraft {
    color: [u8; 3],
    effect: EffectKind,
    brightness: u8,
}

pub struct RgbUiApp {
    settings: UiSettings,
    pub(crate) lang: Lang,
    lang_synced_from_server: bool,

    pub(crate) worker: ApiWorker,
    pub(crate) status: Option<StatusResponse>,
    pub(crate) daemon_online: bool,
    last_error: Option<String>,
    last_poll: Instant,
    start_ts: Instant,
    last_frame_ts: Instant,
    auto_start_attempted: bool,
    pub(crate) refreshing_devices: bool,

    logo_tex: Option<TextureHandle>,
    rig: RigPreviewState,
    last_right_col_height: f32,

    // Topbar / connection controls
    url_input: String,

    // Token modal
    show_token_modal: bool,
    token_input: String,
    remember_token: bool,

    // Navigation & All Done view
    active_tab: NavTab,
    sidebar_collapsed: bool,
    show_all_done: bool,
    done_version: String,
    done_show_details: bool,
    done_log_dir: PathBuf,
    setup_log_lines: Vec<(bool, String)>,

    // Setup & Uninstaller modal
    show_setup_modal: bool,
    setup_uninstall_focus: bool,
    setup_dir_input: String,
    setup_plan: InstallPlan,
    setup_keep_cfg: bool,
    setup_status: SetupStatus,
    setup_busy: bool,
    setup_msg: Option<(bool, String)>,

    // Profiles UI
    show_new_profile: bool,
    new_prof_name: String,
    new_prof_color: [u8; 3],
    new_prof_bri: u8,
    new_prof_eff: EffectKind,

    // Profiles Import/Export modal
    show_json_modal: bool,
    json_modal_buf: String,
    json_modal_msg: Option<String>,

    // Master Controls
    master_color: [u8; 3],
    master_hex: String,
    master_brightness: u8,
    master_speed: f32,
    master_effect: EffectKind,
    initial_color_synced: bool,

    // Devices
    brand_filter: BrandFilter,
    highlighted_kind: Option<DeviceKind>,
    device_drafts: HashMap<String, DeviceEditDraft>,

    // Updater & Add-on Plugins
    update_info: Option<UpdateCheckResult>,
    update_checking: bool,
    update_applying: bool,
    update_status_msg: Option<String>,
    hw_report_status: Option<(bool, String)>,
    run_as_admin_compat: bool,
    settings_backup_status: Option<(bool, String)>,
    show_settings_import_modal: bool,
    settings_import_buf: String,
    pub(crate) ha_export_status: Option<(bool, String)>,
    pub(crate) fan_export_status: Option<(bool, String)>,
    // RGB Studio Device Grouping
    active_group_idx: Option<usize>,
    show_group_modal: bool,
    group_draft_name: String,
    group_draft_pc_ids: Vec<String>,
    group_draft_ha_ids: Vec<String>,
    pub(crate) battery_snap: Option<BatteryDashboardSnapshot>,
    pub(crate) fan_snap: Option<FanDashboardSnapshot>,
    pub(crate) show_fan_import_modal: bool,
    pub(crate) fan_import_buf: String,
    pub(crate) fan_import_status: Option<(bool, String)>,
    pub(crate) fan_import_pending: bool,
    pub(crate) fan_dragging_point: Option<(usize, usize)>,
    pub(crate) fan_graph_dirty_pending: bool,
    pub(crate) fan_global_test_pct: f32,
    pub(crate) fan_test_include_pumps: bool,
    pub(crate) fan_per_test_pct: HashMap<String, f32>,
    new_rule_exe: String,
    new_rule_profile: String,
    new_hotkey_mods: String,
    new_hotkey_key: String,
    new_hotkey_action: String,
    mouse_tuning: HashMap<String, rgb_core::MouseTuningInfo>,
    mouse_dpi_draft: HashMap<String, u16>,
    mouse_hz_draft: HashMap<String, u16>,
    mouse_ss_thresh_draft: HashMap<String, u8>,
    mouse_tuning_requested: HashMap<String, Instant>,
    mouse_sidetone_draft: HashMap<String, u8>,
    button_actions: HashMap<String, HashMap<u16, rgb_core::ButtonAction>>,
    button_actions_gshift: HashMap<String, HashMap<u16, rgb_core::ButtonAction>>,
    button_layer_active: HashMap<String, u8>,
    shortcut_modal_target: Option<(String, u16)>,
    shortcut_modal_layer: u8,
    shortcut_ctrl: bool,
    shortcut_alt: bool,
    shortcut_shift: bool,
    shortcut_win: bool,
    shortcut_vk: u16,
    macro_modal_target: Option<(String, u16)>,
    macro_modal_layer: u8,
    macro_name_buf: String,
    macro_recording: bool,
    macro_last_ts: Option<Instant>,
    macro_steps_buf: Vec<rgb_core::MacroStep>,
    show_external_import_modal: bool,
    external_import_format: String,
    external_import_buf: String,
    external_import_msg: Option<String>,
    pub(crate) ha_snap: Option<crate::api::HaDashboardSnapshot>,
    pub(crate) last_ha_poll: Option<Instant>,
    pub(crate) ha_url_input: String,
    pub(crate) ha_token_input: String,
    pub(crate) ha_mqtt_enabled_draft: bool,
    pub(crate) ha_mqtt_host_input: String,
    pub(crate) ha_mqtt_port_input: String,
    pub(crate) ha_mqtt_user_input: String,
    pub(crate) ha_mqtt_pass_input: String,
    pub(crate) ha_entity_filter: u8,
    pub(crate) ha_rule_profile: String,
    pub(crate) ha_rule_action: String,
    pub(crate) ha_rule_entity: String,
    pub(crate) ha_search_query: String,
    /// None | Some("fav" | "rgb" | "switch_fan")
    pub(crate) ha_add_picker_target: Option<String>,
    last_window_bounds: Option<crate::ClassicWindowBounds>,
    window_bounds_dirty: bool,
    last_bounds_save_ts: Instant,
}

impl RgbUiApp {
    pub fn new(cc: &eframe::CreationContext<'_>, mode: LaunchMode) -> Self {
        apply_theme(&cc.egui_ctx);
        let logo_tex = load_logo_texture(&cc.egui_ctx);

        let settings = UiSettings::load();
        let lang = settings.language.unwrap_or_else(detect_default_lang);
        let base_url = normalize_base_url(&settings.daemon_url);
        let token = settings.api_token.clone();

        let setup_plan = InstallPlan::default();
        let setup_dir_input = setup_plan.target_dir.display().to_string();

        let (show_all_done, done_version, done_log_dir, setup_log_lines) = match &mode {
            LaunchMode::SetupComplete(ver) => {
                let exe_dir = std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(PathBuf::from))
                    .unwrap_or_else(|| setup_plan.target_dir.clone());
                let logs = load_install_log(&exe_dir);
                (true, ver.clone(), exe_dir, logs)
            }
            _ => (false, UI_VERSION.to_string(), setup_plan.target_dir.clone(), Vec::new()),
        };

        let open_setup_tab = matches!(mode, LaunchMode::OpenSetup | LaunchMode::OpenUninstall);
        let worker = ApiWorker::spawn(base_url.clone(), token.clone());
        worker.send(ApiCommand::FetchStatus);
        worker.send(ApiCommand::CheckUpdates {
            include_beta: settings.include_beta_releases,
        });
        worker.send(ApiCommand::ProbeSetup(setup_plan.target_dir.clone()));

        let now = Instant::now();
        let last_window_bounds = if matches!(mode, LaunchMode::SetupComplete(_)) {
            None
        } else {
            crate::load_classic_window_bounds()
        };
        Self {
            url_input: base_url,
            token_input: token.clone().unwrap_or_default(),
            remember_token: token.is_some(),
            settings,
            lang,
            lang_synced_from_server: false,
            worker,
            status: None,
            daemon_online: false,
            last_error: None,
            last_poll: now,
            start_ts: now,
            last_frame_ts: now,
            auto_start_attempted: false,
            refreshing_devices: false,
            logo_tex,
            rig: RigPreviewState::default(),
            last_right_col_height: 440.0,
            show_token_modal: false,
            active_tab: if open_setup_tab { NavTab::System } else { NavTab::Dashboard },
            sidebar_collapsed: false,
            show_all_done,
            done_version,
            done_show_details: false,
            done_log_dir,
            setup_log_lines,
            show_setup_modal: false,
            setup_uninstall_focus: matches!(mode, LaunchMode::OpenUninstall),
            setup_dir_input,
            setup_plan,
            setup_keep_cfg: false,
            setup_status: SetupStatus::default(),
            setup_busy: false,
            setup_msg: None,
            show_new_profile: false,
            new_prof_name: String::new(),
            new_prof_color: [0, 180, 255],
            new_prof_bri: 100,
            new_prof_eff: EffectKind::Static,
            show_json_modal: false,
            json_modal_buf: String::new(),
            json_modal_msg: None,
            master_color: [0, 180, 255],
            master_hex: "#00B4FF".into(),
            master_brightness: 100,
            master_speed: 1.0,
            master_effect: EffectKind::Static,
            initial_color_synced: false,
            brand_filter: BrandFilter::All,
            highlighted_kind: None,
            device_drafts: HashMap::new(),
            update_info: None,
            update_checking: true,
            update_applying: false,
            update_status_msg: None,
            hw_report_status: None,
            run_as_admin_compat: rgb_core::win_os::get_run_as_admin_compat(),
            settings_backup_status: None,
            show_settings_import_modal: false,
            settings_import_buf: String::new(),
            ha_export_status: None,
            fan_export_status: None,
            new_rule_exe: String::new(),
            new_rule_profile: "Gaming".to_string(),
            new_hotkey_mods: "Ctrl+Alt+Shift".to_string(),
            new_hotkey_key: "5".to_string(),
            new_hotkey_action: "TOGGLE_POWER".to_string(),
            active_group_idx: None,
            show_group_modal: false,
            group_draft_name: String::new(),
            group_draft_pc_ids: Vec::new(),
            group_draft_ha_ids: Vec::new(),
            battery_snap: None,
            fan_snap: None,
            show_fan_import_modal: false,
            fan_import_buf: String::new(),
            fan_import_status: None,
            fan_import_pending: false,
            fan_dragging_point: None,
            fan_graph_dirty_pending: false,
            fan_global_test_pct: 60.0,
            fan_test_include_pumps: false,
            fan_per_test_pct: HashMap::new(),
            mouse_tuning: HashMap::new(),
            mouse_dpi_draft: HashMap::new(),
            mouse_hz_draft: HashMap::new(),
            mouse_ss_thresh_draft: HashMap::new(),
            mouse_tuning_requested: HashMap::new(),
            mouse_sidetone_draft: HashMap::new(),
            button_actions: HashMap::new(),
            button_actions_gshift: HashMap::new(),
            button_layer_active: HashMap::new(),
            shortcut_modal_target: None,
            shortcut_modal_layer: 0,
            shortcut_ctrl: true,
            shortcut_alt: false,
            shortcut_shift: false,
            shortcut_win: false,
            shortcut_vk: b'C' as u16,
            macro_modal_target: None,
            macro_modal_layer: 0,
            macro_name_buf: "My Macro".into(),
            macro_recording: false,
            macro_last_ts: None,
            macro_steps_buf: Vec::new(),
            show_external_import_modal: false,
            external_import_format: "json".into(),
            external_import_buf: String::new(),
            external_import_msg: None,
            ha_snap: None,
            last_ha_poll: None,
            ha_url_input: "http://192.168.31.17:8123".to_string(),
            ha_token_input: String::new(),
            ha_mqtt_enabled_draft: false,
            ha_mqtt_host_input: "192.168.31.17".to_string(),
            ha_mqtt_port_input: "1883".to_string(),
            ha_mqtt_user_input: String::new(),
            ha_mqtt_pass_input: String::new(),
            ha_entity_filter: 0,
            ha_rule_profile: "Cinema".to_string(),
            ha_rule_action: "turn_off".to_string(),
            ha_rule_entity: String::new(),
            ha_search_query: String::new(),
            ha_add_picker_target: None,
            last_window_bounds,
            window_bounds_dirty: false,
            last_bounds_save_ts: now,
        }
    }

    fn flush_window_bounds(&mut self) {
        if !self.show_all_done && self.window_bounds_dirty {
            if let Some(ref b) = self.last_window_bounds {
                crate::save_classic_window_bounds(b);
                self.window_bounds_dirty = false;
                self.last_bounds_save_ts = Instant::now();
            }
        }
    }

    fn track_window_bounds(&mut self, ctx: &egui::Context) {
        if self.show_all_done {
            return;
        }
        let (minimized, maximized, rect, close_requested) = ctx.input(|i| {
            let vp = i.viewport();
            (
                vp.minimized.unwrap_or(false),
                vp.maximized.unwrap_or(false),
                vp.outer_rect.or(vp.inner_rect),
                vp.close_requested(),
            )
        });
        if minimized {
            return;
        }

        if !maximized {
            if let Some(r) = rect {
                let finite = r.min.x.is_finite()
                    && r.min.y.is_finite()
                    && r.width().is_finite()
                    && r.height().is_finite();
                if finite
                    && r.width() >= 640.0
                    && r.height() >= 480.0
                    && r.min.x > -10000.0
                    && r.min.y > -10000.0
                {
                    let next = crate::ClassicWindowBounds {
                        x: r.min.x,
                        y: r.min.y,
                        width: r.width(),
                        height: r.height(),
                        maximized: false,
                    };
                    if self.last_window_bounds.as_ref() != Some(&next) {
                        self.last_window_bounds = Some(next);
                        self.window_bounds_dirty = true;
                    }
                }
            }
        } else if let Some(ref mut prev) = self.last_window_bounds {
            if !prev.maximized {
                prev.maximized = true;
                self.window_bounds_dirty = true;
            }
        } else if let Some(r) = rect {
            let finite = r.min.x.is_finite()
                && r.min.y.is_finite()
                && r.width().is_finite()
                && r.height().is_finite();
            if finite
                && r.width() >= 640.0
                && r.height() >= 480.0
                && r.min.x > -10000.0
                && r.min.y > -10000.0
            {
                self.last_window_bounds = Some(crate::ClassicWindowBounds {
                    x: r.min.x,
                    y: r.min.y,
                    width: r.width(),
                    height: r.height(),
                    maximized: true,
                });
                self.window_bounds_dirty = true;
            }
        }

        if self.window_bounds_dirty
            && (close_requested || self.last_bounds_save_ts.elapsed() >= Duration::from_millis(750))
        {
            self.flush_window_bounds();
        }
    }

    fn drain_events(&mut self) {
        while let Some(evt) = self.worker.try_recv() {
            match evt {
                ApiEvent::Status(st) => {
                    self.daemon_online = true;
                    self.auto_start_attempted = true;
                    self.refreshing_devices = false;
                    self.show_token_modal = false;
                    self.last_error = None;

                    if !self.lang_synced_from_server && self.settings.language.is_none() {
                        if let Some(ref srv_lang) = st.language {
                            if let Some(parsed) = Lang::from_code(srv_lang) {
                                self.lang = parsed;
                            }
                        }
                    }
                    self.lang_synced_from_server = true;

                    if !self.initial_color_synced {
                        if let Some(first) = st.devices.first() {
                            let c = first.current_color;
                            if (c.r, c.g, c.b) != (0, 0, 0) {
                                self.master_color = [c.r, c.g, c.b];
                                self.master_hex = format_hex(self.master_color);
                            }
                            self.master_brightness = first.state.brightness;
                            self.master_effect = EffectKind::from_effect(&first.state.effect);
                        }
                        self.initial_color_synced = true;
                    }

                    for d in &st.devices {
                        let c = effect_or_current_color(d);
                        self.device_drafts.insert(
                            d.info.id.clone(),
                            DeviceEditDraft {
                                color: [c.r, c.g, c.b],
                                effect: EffectKind::from_effect(&d.state.effect),
                                brightness: d.state.brightness,
                            },
                        );
                    }

                    self.status = Some(st);
                }
                ApiEvent::AuthRequired => {
                    self.daemon_online = true;
                    self.refreshing_devices = false;
                    self.show_token_modal = true;
                }
                ApiEvent::DaemonOffline(msg) => {
                    self.daemon_online = false;
                    self.refreshing_devices = false;
                    self.last_error = Some(msg);
                    if self.settings.auto_start_on_launch && !self.auto_start_attempted {
                        self.auto_start_attempted = true;
                        self.worker.send(ApiCommand::StartLocalDaemon);
                    }
                }
                ApiEvent::UpdateChecked(res) => {
                    self.update_checking = false;
                    self.update_info = Some(res);
                }
                ApiEvent::UpdateApplied { updated_to } => {
                    self.update_applying = false;
                    self.update_status_msg = Some(format!("Updated to {updated_to}"));
                    self.worker.send(ApiCommand::FetchStatus);
                }
                ApiEvent::UpdateError(err) => {
                    self.update_checking = false;
                    self.update_applying = false;
                    self.update_status_msg = Some(err);
                }
                ApiEvent::DaemonStarted => {
                    self.last_error = None;
                    self.last_poll = Instant::now() - Duration::from_millis(900);
                }
                ApiEvent::ActionError(err) => {
                    self.refreshing_devices = false;
                    self.last_error = Some(err);
                }
                ApiEvent::SetupProbed(st) => {
                    self.setup_status = st;
                }
                ApiEvent::SetupInstallDone { report, status } => {
                    self.setup_busy = false;
                    self.setup_status = status;
                    self.setup_msg = Some((true, report.summary));
                    self.done_version = UI_VERSION.to_string();
                    self.done_log_dir = report.target_dir;
                    self.setup_log_lines = report.steps;
                    self.done_show_details = false;
                    self.show_setup_modal = false;
                    self.show_all_done = true;
                    self.worker.send(ApiCommand::FetchStatus);
                }
                ApiEvent::SetupOperationDone {
                    message,
                    status,
                    uninstalled,
                } => {
                    self.setup_busy = false;
                    self.setup_status = status;
                    self.setup_msg = Some((true, message));
                    if !uninstalled {
                        self.worker.send(ApiCommand::FetchStatus);
                    }
                }
                ApiEvent::SetupOperationError(err) => {
                    self.setup_busy = false;
                    self.setup_msg = Some((false, err));
                }
                ApiEvent::FolderSelected(dir) => {
                    self.setup_dir_input = dir.display().to_string();
                    self.setup_plan.target_dir = dir.clone();
                    self.worker.send(ApiCommand::ProbeSetup(dir));
                }
                ApiEvent::ExeFileSelected(exe) => {
                    self.new_rule_exe = exe;
                }
                ApiEvent::BatterySnapshot(snap) => {
                    self.refreshing_devices = false;
                    self.battery_snap = Some(snap);
                }
                ApiEvent::FanSnapshot(snap) => {
                    if self.fan_import_pending {
                        self.fan_import_pending = false;
                        self.show_fan_import_modal = false;
                        self.fan_import_status = None;
                    }
                    if self.fan_dragging_point.is_none() && !self.fan_graph_dirty_pending {
                        self.fan_snap = Some(snap);
                    }
                }
                ApiEvent::FanImportError(err) => {
                    self.fan_import_pending = false;
                    self.fan_import_status = Some((false, err));
                }
                ApiEvent::FanJsonFileLoaded { path, content } => {
                    self.fan_import_buf = content;
                    self.fan_import_status = Some((true, format!("Loaded: {}", path.display())));
                }
                ApiEvent::MouseTuning { device_id, info } => {
                    if let Some(dpi) = info.dpi {
                        self.mouse_dpi_draft.insert(device_id.clone(), dpi);
                    }
                    if let Some(hz) = info.polling_hz {
                        self.mouse_hz_draft.insert(device_id.clone(), hz);
                    }
                    if let Some(t) = info.smartshift_threshold {
                        self.mouse_ss_thresh_draft.insert(device_id.clone(), t);
                    }
                    self.mouse_tuning.insert(device_id, info);
                }
                ApiEvent::ButtonActions {
                    device_id,
                    layer,
                    actions,
                } => {
                    if layer == 1 {
                        self.button_actions_gshift.insert(device_id, actions);
                    } else {
                        self.button_actions.insert(device_id, actions);
                    }
                }
                ApiEvent::ExternalImportResult { message, .. } => {
                    self.external_import_msg = Some(message);
                }
                ApiEvent::HaSnapshot(snap) => {
                    self.ha_url_input = snap.config.ha_url.clone();
                    self.ha_mqtt_enabled_draft = snap.config.mqtt_enabled;
                    self.ha_mqtt_host_input = snap.config.mqtt_host.clone();
                    self.ha_mqtt_port_input = snap.config.mqtt_port.to_string();
                    self.ha_mqtt_user_input = snap.config.mqtt_user.clone();
                    self.ha_snap = Some(snap);
                }
                ApiEvent::HardwareReportSaved(res) => match res {
                    Ok(path) => {
                        self.hw_report_status = Some((true, path));
                    }
                    Err(e) => {
                        self.hw_report_status = Some((false, e));
                    }
                },
                ApiEvent::SettingsBackupSaved(res) => match res {
                    Ok(path) => {
                        self.settings_backup_status = Some((true, path));
                    }
                    Err(e) => {
                        self.settings_backup_status = Some((false, e));
                    }
                },
                ApiEvent::SettingsBackupImported(res) => match res {
                    Ok(restored) => {
                        let msg = if restored.is_empty() {
                            "No matching sections found in backup.".to_string()
                        } else {
                            format!("Restored: {}", restored.join(", "))
                        };
                        self.settings_backup_status = Some((true, msg));
                        self.show_settings_import_modal = false;
                        self.worker.send(ApiCommand::FetchStatus);
                        self.worker.send(ApiCommand::FetchFan);
                        self.worker.send(ApiCommand::FetchBattery);
                        self.worker.send(ApiCommand::FetchHa);
                    }
                    Err(e) => {
                        self.settings_backup_status = Some((false, e));
                    }
                },
                ApiEvent::HaExportSaved(res) => match res {
                    Ok(path) => {
                        self.ha_export_status = Some((true, path));
                    }
                    Err(e) => {
                        self.ha_export_status = Some((false, e));
                    }
                },
                ApiEvent::FanExportSaved(res) => match res {
                    Ok(path) => {
                        self.fan_export_status = Some((true, path));
                    }
                    Err(e) => {
                        self.fan_export_status = Some((false, e));
                    }
                },
            }
        }
    }

    fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
        self.settings.language = Some(lang);
        self.settings.save();
        if self.daemon_online {
            self.worker
                .send(ApiCommand::UpdateAutomation(AutomationPatch {
                    language: Some(lang.code().to_string()),
                    ..Default::default()
                }));
        }
    }

    fn has_active_animations(&self) -> bool {
        if self.refreshing_devices || self.setup_busy {
            return true;
        }
        let Some(ref st) = self.status else {
            return true;
        };
        st.master_power
            && st.devices.iter().any(|d| {
                d.state.enabled
                    && !matches!(d.state.effect, Effect::Off | Effect::Static { .. })
            })
    }

    pub(crate) fn spin_millirad(&self, t_sec: f32) -> i32 {
        if self.refreshing_devices {
            ((t_sec * 6.5) % std::f32::consts::TAU * 1000.0) as i32
        } else {
            0
        }
    }

    fn draw_topbar_pills(&mut self, ui: &mut Ui) {
        let lang = self.lang;

        // GPU / CPU Temp Pill
        let (gpu_s, cpu_s) = if let Some(ref st) = self.status {
            (
                st.lhm
                    .gpu_temp_c
                    .map(|t| format!("{t:.0}°C"))
                    .unwrap_or_else(|| "--°C".into()),
                st.lhm
                    .cpu_temp_c
                    .map(|t| format!("{t:.0}°C"))
                    .unwrap_or_else(|| "--°C".into()),
            )
        } else {
            ("--°C".into(), "--°C".into())
        };
        pill_badge(
            ui,
            &format!("GPU {gpu_s} · CPU {cpu_s}"),
            TEXT_MUTED,
            SURFACE_ELEVATED,
            BORDER_SUBTLE,
        );

        // Conflict warning badge (only when active conflict exists)
        if let Some(ref st) = self.status {
            if !st.conflicts.is_empty() {
                icon_pill_badge(
                    ui,
                    VectorIcon::Warn,
                    &format!(
                        "{} {}",
                        tr(lang, "conflict_prefix"),
                        st.conflicts.join(", ")
                    ),
                    WARN_SOFT,
                    Color32::from_rgba_unmultiplied(245, 158, 11, 35),
                    Color32::from_rgba_unmultiplied(245, 158, 11, 130),
                );
            }
        }
    }

    fn draw_offline_bar(&mut self, ui: &mut Ui) {
        if self.daemon_online {
            return;
        }
        let lang = self.lang;
        Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(20, 27, 45, 238))
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(245, 158, 11, 130),
            ))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                let panel_w = ui.available_width();
                ui.set_min_width(panel_w);
                ui.set_max_width(panel_w);
                ui.horizontal_wrapped(|ui| {
                    let (ico_rect, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                    paint_vector_icon(
                        ui.painter(),
                        ico_rect.center(),
                        6.0,
                        VectorIcon::Warn,
                        WARN_SOFT,
                    );
                    ui.label(
                        RichText::new(tr(lang, "daemon_offline_hint"))
                            .size(12.5)
                            .color(WARN_SOFT),
                    );
                    if styled_icon_button(
                        ui,
                        Some(VectorIcon::Power),
                        tr(lang, "btn_start_daemon"),
                        BtnStyle::PrimaryGradient,
                        true,
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::StartLocalDaemon);
                    }
                });
            });
    }

    fn draw_rig_preview_panel(&mut self, ui: &mut Ui, t_sec: f32, dt: f32, min_stage_h: f32) {
        let lang = self.lang;
        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "hdr_preview").to_uppercase())
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_on = self.status.as_ref().map(|s| s.master_power).unwrap_or(true);
                    pill_badge(
                        ui,
                        tr(lang, if is_on { "preview_active" } else { "preview_off" }),
                        if is_on { CYAN_SOFT } else { TEXT_MUTED },
                        Color32::from_rgba_unmultiplied(56, 189, 248, 30),
                        Color32::from_rgba_unmultiplied(56, 189, 248, 90),
                    );
                });
            });
            ui.add_space(6.0);

            let mc = RgbColor::new(
                self.master_color[0],
                self.master_color[1],
                self.master_color[2],
            );
            let (clicked_opt, dbl_opt) = self.rig.update_and_draw(
                ui,
                self.status.as_ref(),
                mc,
                t_sec,
                dt,
                lang,
                min_stage_h,
                self.highlighted_kind,
            );
            if let Some(clicked_kind) = clicked_opt {
                if self.highlighted_kind == Some(clicked_kind) {
                    self.highlighted_kind = None;
                } else {
                    self.highlighted_kind = Some(clicked_kind);
                    self.brand_filter = BrandFilter::All;
                }
            }
            if let Some(dk) = dbl_opt {
                let matching: Vec<String> = self
                    .status
                    .as_ref()
                    .map(|s| {
                        s.devices
                            .iter()
                            .filter(|d| d.info.kind == dk)
                            .map(|d| d.info.id.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                let first_name = self
                    .status
                    .as_ref()
                    .and_then(|s| s.devices.iter().find(|d| d.info.kind == dk))
                    .map(|d| d.info.name.clone())
                    .unwrap_or_else(|| format!("{dk:?}"));
                self.group_draft_name = format!("{first_name} Group");
                self.group_draft_pc_ids = matching;
                self.group_draft_ha_ids.clear();
                self.show_group_modal = true;
            }
        });
    }

    fn draw_profiles_panel(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "hdr_profiles").to_uppercase())
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .small_button(if lang == Lang::Tr {
                            "Dışa İçe Aktar"
                        } else {
                            "Import External"
                        })
                        .on_hover_text(if lang == Lang::Tr {
                            "Razer Synapse (XML), Logitech G HUB veya Corsair iCUE profil/makro içe aktar"
                        } else {
                            "Import profiles/macros from Razer Synapse (XML), Logitech G HUB, or Corsair iCUE"
                        })
                        .clicked()
                    {
                        self.external_import_msg = None;
                        self.show_external_import_modal = true;
                    }
                    if ui.small_button(tr(lang, "btn_import")).clicked() {
                        self.json_modal_buf = self
                            .status
                            .as_ref()
                            .and_then(|s| serde_json::to_string_pretty(&s.profiles).ok())
                            .unwrap_or_else(|| "[]".into());
                        self.json_modal_msg = None;
                        self.show_json_modal = true;
                    }
                    if ui.small_button(tr(lang, "btn_export")).clicked() {
                        self.json_modal_buf = self
                            .status
                            .as_ref()
                            .and_then(|s| serde_json::to_string_pretty(&s.profiles).ok())
                            .unwrap_or_else(|| "[]".into());
                        self.json_modal_msg = None;
                        self.show_json_modal = true;
                    }
                    if ui.small_button(tr(lang, "btn_new_profile")).clicked() {
                        self.show_new_profile = !self.show_new_profile;
                    }
                    if ui
                        .small_button(if lang == Lang::Tr {
                            "+ Grup"
                        } else {
                            "+ Group"
                        })
                        .on_hover_text(if lang == Lang::Tr {
                            "PC ve Home Assistant cihazları için yeni RGB grubu oluştur"
                        } else {
                            "Create a new RGB group with PC and Home Assistant devices"
                        })
                        .clicked()
                    {
                        self.group_draft_name = if lang == Lang::Tr {
                            "Yeni Grup".into()
                        } else {
                            "New Group".into()
                        };
                        self.group_draft_pc_ids = self
                            .status
                            .as_ref()
                            .and_then(|s| s.devices.first())
                            .map(|d| vec![d.info.id.clone()])
                            .unwrap_or_default();
                        self.group_draft_ha_ids.clear();
                        self.show_group_modal = true;
                    }
                });
            });
            ui.add_space(6.0);

            if !self.settings.device_groups.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                    ui.label(
                        RichText::new(if lang == Lang::Tr { "GRUPLAR:" } else { "GROUPS:" })
                            .size(10.5)
                            .strong()
                            .color(CYAN_SOFT),
                    );
                    let mut remove_idx: Option<usize> = None;
                    for (idx, grp) in self.settings.device_groups.iter().enumerate() {
                        let selected = self.active_group_idx == Some(idx);
                        let label = format!(
                            "{} ({})",
                            grp.name,
                            grp.device_ids.len() + grp.ha_entity_ids.len()
                        );
                        let btn = egui::Button::new(
                            RichText::new(label).size(11.0).strong().color(if selected {
                                Color32::from_rgb(5, 17, 29)
                            } else {
                                TEXT_PRIMARY
                            }),
                        )
                        .fill(if selected { CYAN } else { SURFACE_ELEVATED })
                        .corner_radius(CornerRadius::same(255));
                        if ui.add(btn).clicked() {
                            self.active_group_idx = if selected { None } else { Some(idx) };
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text(if lang == Lang::Tr {
                                "Grubu sil"
                            } else {
                                "Delete group"
                            })
                            .clicked()
                        {
                            remove_idx = Some(idx);
                        }
                    }
                    if let Some(rm) = remove_idx {
                        self.settings.device_groups.remove(rm);
                        if self.active_group_idx == Some(rm) {
                            self.active_group_idx = None;
                        }
                        self.settings.save();
                    }
                });
                ui.add_space(4.0);
            }

            let profiles: Vec<Profile> = self
                .status
                .as_ref()
                .map(|s| s.profiles.clone())
                .unwrap_or_else(default_offline_profiles);
            let active_profile = self.status.as_ref().and_then(|s| s.active_profile.clone());

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for p in profiles.iter().take(rgb_core::MAX_QUICK_PROFILES) {
                    let is_active = active_profile.as_deref() == Some(p.name.as_str());
                    let is_builtin = rgb_core::BUILTIN_PROFILE_NAMES.contains(&p.name.as_str());
                    let disp = localize_profile_name(lang, &p.name);
                    let (apply_clicked, del_clicked) =
                        profile_chip_button(ui, disp, is_active, !is_builtin, self.daemon_online);
                    if apply_clicked {
                        self.worker.send(ApiCommand::ApplyProfile(p.name.clone()));
                    } else if del_clicked {
                        self.worker.send(ApiCommand::DeleteProfile(p.name.clone()));
                    }
                }
            });
            if profiles.len() > rgb_core::MAX_QUICK_PROFILES {
                let extra = profiles.len() - rgb_core::MAX_QUICK_PROFILES;
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if lang == Lang::Tr {
                        format!("+{extra} profil daha aşağıda Genel Kontrol menüsünde")
                    } else {
                        format!("+{extra} more presets in Master Control pull-down")
                    })
                    .size(11.0)
                    .color(TEXT_MUTED),
                );
            }

            if self.show_new_profile {
                ui.add_space(8.0);
                Frame::NONE
                    .fill(SURFACE_DEEP)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_prof_name)
                                    .desired_width(130.0)
                                    .hint_text(tr(lang, "prof_name_ph")),
                            );
                            ui.color_edit_button_srgb(&mut self.new_prof_color);
                            ui.add(
                                egui::DragValue::new(&mut self.new_prof_bri)
                                    .range(0..=100)
                                    .suffix("%"),
                            );
                            ComboBox::from_id_salt("new_prof_eff")
                                .selected_text(tr(lang, self.new_prof_eff.i18n_key()))
                                .show_ui(ui, |ui| {
                                    for kind in EffectKind::ALL {
                                        ui.selectable_value(
                                            &mut self.new_prof_eff,
                                            kind,
                                            tr(lang, kind.i18n_key()),
                                        );
                                    }
                                });
                            if gradient_button(ui, tr(lang, "btn_save")).clicked() {
                                let name = self.new_prof_name.trim().to_string();
                                if !name.is_empty() && self.daemon_online {
                                    let col = RgbColor::new(
                                        self.new_prof_color[0],
                                        self.new_prof_color[1],
                                        self.new_prof_color[2],
                                    );
                                    self.worker.send(ApiCommand::UpsertProfile(Profile {
                                        name,
                                        brightness: self.new_prof_bri,
                                        effect: build_effect(self.new_prof_eff, col),
                                        overrides: HashMap::new(),
                                    }));
                                    self.new_prof_name.clear();
                                    self.show_new_profile = false;
                                }
                            }
                            if ui.button(tr(lang, "btn_cancel")).clicked() {
                                self.show_new_profile = false;
                            }
                        });
                    });
            }
        });
    }

    fn draw_master_panel(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            ui.label(
                RichText::new(tr(lang, "hdr_master").to_uppercase())
                    .size(12.5)
                    .strong()
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);

            let single_row = panel_w >= 560.0;
            if single_row {
                let flex_slider_w = (panel_w - 430.0).clamp(80.0, 210.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    self.draw_master_color_group(ui);
                    self.draw_master_brightness_group(ui, flex_slider_w);
                    self.draw_master_effect_group(ui, 165.0);
                    self.draw_master_apply_group(ui);
                });
            } else {
                let row1_slider_w = (panel_w - 150.0).clamp(90.0, 320.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    self.draw_master_color_group(ui);
                    self.draw_master_brightness_group(ui, row1_slider_w);
                });
                ui.add_space(6.0);
                let row2_cb_w = (panel_w - 155.0).clamp(130.0, 260.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    self.draw_master_effect_group(ui, row2_cb_w);
                    self.draw_master_apply_group(ui);
                });
            }

            // Global Default Color Swatches + More Presets Pull-Down Menu
            ui.add_space(8.0);
            let profiles: Vec<Profile> = self
                .status
                .as_ref()
                .map(|s| s.profiles.clone())
                .unwrap_or_else(default_offline_profiles);
            let overflow_profiles: Vec<&Profile> = profiles
                .iter()
                .skip(rgb_core::MAX_QUICK_PROFILES)
                .collect();
            let active_profile = self.status.as_ref().and_then(|s| s.active_profile.clone());

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                ui.label(
                    RichText::new(tr(lang, "lbl_quick_colors"))
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                for (rgb, tip) in GLOBAL_COLOR_SWATCHES {
                    let selected = self.master_color == rgb;
                    let (srect, sresp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                    let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    let stroke = if selected {
                        Stroke::new(2.0, Color32::WHITE)
                    } else if sresp.hovered() {
                        Stroke::new(1.5, CYAN)
                    } else {
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55))
                    };
                    ui.painter().rect(
                        srect,
                        CornerRadius::same(5),
                        fill,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    if sresp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.master_color = rgb;
                        self.master_hex = format_hex(rgb);
                        if self.master_effect == EffectKind::Off {
                            self.master_effect = EffectKind::Static;
                        }
                        if self.daemon_online {
                            let col = RgbColor::new(rgb[0], rgb[1], rgb[2]);
                            let eff = build_effect_with_speed(
                                self.master_effect,
                                col,
                                self.master_speed,
                            );
                            if let Some(grp) = self
                                .active_group_idx
                                .and_then(|i| self.settings.device_groups.get(i))
                                .cloned()
                            {
                                let ha_bri = (self.master_brightness as f32 * 2.55).round() as u8;
                                for dev_id in grp.device_ids {
                                    self.worker.send(ApiCommand::SetDeviceState {
                                        id: dev_id,
                                        state: DeviceState {
                                            enabled: self.master_effect != EffectKind::Off,
                                            brightness: self.master_brightness,
                                            effect: eff.clone(),
                                        },
                                    });
                                }
                                for ent_id in grp.ha_entity_ids {
                                    self.worker.send(ApiCommand::ControlHaEntity {
                                        entity_id: ent_id,
                                        domain: "light".into(),
                                        turn_on: self.master_effect != EffectKind::Off,
                                        rgb_color: Some(rgb),
                                        brightness: Some(ha_bri),
                                    });
                                }
                            } else {
                                self.worker.send(ApiCommand::SetAllEffect {
                                    effect: eff,
                                    brightness: self.master_brightness,
                                });
                            }
                        }
                    }
                }
            });

            if !overflow_profiles.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                    ui.label(
                        RichText::new(tr(lang, "lbl_more_presets"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                    let active_overflow = active_profile
                        .as_deref()
                        .and_then(|ap| overflow_profiles.iter().find(|p| p.name == ap).copied());
                    let sel_text = active_overflow
                        .map(|p| localize_profile_name(lang, &p.name))
                        .unwrap_or_else(|| tr(lang, "preset_select_ph"));
                    ComboBox::from_id_salt("master_more_profiles_cb")
                        .width(210.0)
                        .selected_text(sel_text)
                        .show_ui(ui, |ui| {
                            for p in &overflow_profiles {
                                let is_sel = active_profile.as_deref() == Some(p.name.as_str());
                                let disp = localize_profile_name(lang, &p.name);
                                if ui.selectable_label(is_sel, disp).clicked() {
                                    self.master_brightness = p.brightness;
                                    self.master_effect = EffectKind::from_effect(&p.effect);
                                    if let Some(c) = effect_primary_color(&p.effect) {
                                        self.master_color = [c.r, c.g, c.b];
                                        self.master_hex = format_hex(self.master_color);
                                    }
                                    if self.daemon_online {
                                        self.worker.send(ApiCommand::ApplyProfile(p.name.clone()));
                                    }
                                }
                            }
                        });
                    if let Some(ap) = active_overflow {
                        if !rgb_core::BUILTIN_PROFILE_NAMES.contains(&ap.name.as_str())
                            && ui.small_button("×").clicked()
                            && self.daemon_online
                        {
                            self.worker.send(ApiCommand::DeleteProfile(ap.name.clone()));
                        }
                    }
                });
            }

            // Smooth indicator bar
            ui.add_space(8.0);
            let track_w = ui.available_width().max(60.0);
            let (track_rect, _) = ui.allocate_exact_size(Vec2::new(track_w, 4.5), Sense::hover());
            if ui.is_rect_visible(track_rect) {
                let p = ui.painter();
                p.rect_filled(
                    track_rect,
                    CornerRadius::same(3),
                    Color32::from_rgba_unmultiplied(148, 163, 184, 38),
                );
                let fill_w = track_w * (self.master_brightness as f32 / 100.0);
                if fill_w > 1.0 {
                    let fill_rect =
                        Rect::from_min_size(track_rect.min, Vec2::new(fill_w, track_rect.height()));
                    p.rect_filled(
                        fill_rect,
                        CornerRadius::same(3),
                        self.rig.master.to_color32(0.95),
                    );
                }
            }
        });
    }

    fn draw_master_color_group(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(tr(lang, "lbl_color")).size(11.5).color(TEXT_MUTED));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui.color_edit_button_srgb(&mut self.master_color).changed() {
                    self.master_hex = format_hex(self.master_color);
                }
                let hex_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.master_hex)
                        .desired_width(70.0)
                        .min_size(Vec2::new(70.0, 28.0))
                        .font(egui::TextStyle::Monospace),
                );
                if hex_resp.changed() {
                    if let Some(parsed) = parse_hex(&self.master_hex) {
                        self.master_color = parsed;
                    }
                }
            });
        });
    }

    fn draw_master_brightness_group(&mut self, ui: &mut Ui, slider_w: f32) {
        let lang = self.lang;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                RichText::new(format!(
                    "{}: {}%",
                    tr(lang, "lbl_brightness"),
                    self.master_brightness
                ))
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.spacing_mut().slider_width = slider_w;
            ui.add_sized(
                [slider_w, 28.0],
                egui::Slider::new(&mut self.master_brightness, 0..=100)
                    .show_value(false)
                    .suffix("%"),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "{}: {:.2}x",
                    tr(lang, "lbl_speed"),
                    self.master_speed
                ))
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.add_sized(
                [slider_w, 24.0],
                egui::Slider::new(&mut self.master_speed, 0.2..=3.0)
                    .step_by(0.05)
                    .show_value(false)
                    .suffix("x"),
            );
        });
    }

    fn draw_master_effect_group(&mut self, ui: &mut Ui, cb_w: f32) {
        let lang = self.lang;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(tr(lang, "lbl_effect")).size(11.5).color(TEXT_MUTED));
            ComboBox::from_id_salt("master_effect_cb")
                .width(cb_w)
                .selected_text(tr(lang, self.master_effect.i18n_key()))
                .show_ui(ui, |ui| {
                    for kind in EffectKind::ALL {
                        ui.selectable_value(
                            &mut self.master_effect,
                            kind,
                            tr(lang, kind.i18n_key()),
                        );
                    }
                });
        });
    }

    fn draw_master_apply_group(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let active_grp = self
            .active_group_idx
            .and_then(|i| self.settings.device_groups.get(i))
            .cloned();
        let apply_label = if let Some(ref g) = active_grp {
            if lang == Lang::Tr {
                format!("Gruba Uygula: {}", g.name)
            } else {
                format!("Apply to Group: {}", g.name)
            }
        } else {
            tr(lang, "apply_all").to_string()
        };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(" ").size(11.5));
            if styled_icon_button(
                ui,
                None,
                &apply_label,
                BtnStyle::PrimaryGradient,
                self.daemon_online,
            )
            .clicked()
            {
                let col = RgbColor::new(
                    self.master_color[0],
                    self.master_color[1],
                    self.master_color[2],
                );
                let eff = build_effect_with_speed(
                    self.master_effect,
                    col,
                    self.master_speed,
                );
                if let Some(grp) = active_grp {
                    let ha_bri = (self.master_brightness as f32 * 2.55).round() as u8;
                    for dev_id in grp.device_ids {
                        self.worker.send(ApiCommand::SetDeviceState {
                            id: dev_id,
                            state: DeviceState {
                                enabled: self.master_effect != EffectKind::Off,
                                brightness: self.master_brightness,
                                effect: eff.clone(),
                            },
                        });
                    }
                    for ent_id in grp.ha_entity_ids {
                        self.worker.send(ApiCommand::ControlHaEntity {
                            entity_id: ent_id,
                            domain: "light".into(),
                            turn_on: self.master_effect != EffectKind::Off,
                            rgb_color: Some(self.master_color),
                            brightness: Some(ha_bri),
                        });
                    }
                } else {
                    self.worker.send(ApiCommand::SetAllEffect {
                        effect: eff,
                        brightness: self.master_brightness,
                    });
                }
            }
        });
    }

    fn draw_automation_panel(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            let mut auto_sw = self
                .status
                .as_ref()
                .map(|s| s.process_auto_switch_enabled)
                .unwrap_or(false);
            let mut hotkeys = self
                .status
                .as_ref()
                .map(|s| s.global_hotkeys_enabled)
                .unwrap_or(false);
            let mut lock_bl = self
                .status
                .as_ref()
                .map(|s| s.lock_screen_blackout_enabled)
                .unwrap_or(false);
            let mut hw_offload = self
                .status
                .as_ref()
                .map(|s| s.hardware_offload)
                .unwrap_or(true);

            let note = if auto_sw || hotkeys || lock_bl {
                tr(lang, "auto_active_note")
            } else {
                tr(lang, "auto_cpu_note")
            };
            if panel_w >= 480.0 {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "hdr_automation").to_uppercase())
                            .size(12.5)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(note).size(11.5).color(EMERALD_SOFT));
                    });
                });
            } else {
                ui.label(
                    RichText::new(tr(lang, "hdr_automation").to_uppercase())
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.label(RichText::new(note).size(11.5).color(EMERALD_SOFT));
            }
            ui.add_space(6.0);

            let online = self.daemon_online;
            if draw_auto_row(
                ui,
                &mut auto_sw,
                tr(lang, "lbl_auto_switch"),
                tr(lang, "desc_auto_switch"),
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        process_auto_switch_enabled: Some(auto_sw),
                        ..Default::default()
                    }));
            }
            if auto_sw {
                let mut rules = self
                    .status
                    .as_ref()
                    .map(|s| s.process_rules.clone())
                    .unwrap_or_default();
                let profile_names: Vec<String> = self
                    .status
                    .as_ref()
                    .map(|s| s.profiles.iter().map(|p| p.name.clone()).collect())
                    .unwrap_or_else(|| vec!["Gaming".into(), "Work".into(), "Cinema".into()]);
                if !profile_names.iter().any(|p| p == &self.new_rule_profile) {
                    if let Some(first) = profile_names.first() {
                        self.new_rule_profile = first.clone();
                    }
                }
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 8))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_rule_exe)
                                    .desired_width(140.0)
                                    .hint_text("game.exe"),
                            );
                            if ui.button(tr(lang, "browse_exe")).clicked() {
                                self.worker
                                    .send(ApiCommand::BrowseExeFile(tr(lang, "browse_exe").to_string()));
                            }
                            egui::ComboBox::from_id_salt("new_rule_prof_combo")
                                .selected_text(localize_profile_name(lang, &self.new_rule_profile))
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for pname in &profile_names {
                                        ui.selectable_value(
                                            &mut self.new_rule_profile,
                                            pname.clone(),
                                            localize_profile_name(lang, pname),
                                        );
                                    }
                                });
                            if ui
                                .add_enabled(
                                    online && !self.new_rule_exe.trim().is_empty(),
                                    egui::Button::new(tr(lang, "add_rule")),
                                )
                                .clicked()
                            {
                                let proc_name = self.new_rule_exe.trim().to_string();
                                rules.retain(|r| !r.process.eq_ignore_ascii_case(&proc_name));
                                rules.push(rgb_core::ProcessRule {
                                    process: proc_name,
                                    profile: self.new_rule_profile.clone(),
                                });
                                self.new_rule_exe.clear();
                                self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    process_rules: Some(rules.clone()),
                                    ..Default::default()
                                }));
                            }
                        });
                        if !rules.is_empty() {
                            ui.add_space(4.0);
                            let mut remove_idx: Option<usize> = None;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                for (idx, r) in rules.iter().enumerate() {
                                    let lbl = format!(
                                        "{} -> {}  ×",
                                        r.process,
                                        localize_profile_name(lang, &r.profile)
                                    );
                                    if ui.small_button(lbl).clicked() && online {
                                        remove_idx = Some(idx);
                                    }
                                }
                            });
                            if let Some(idx) = remove_idx {
                                rules.remove(idx);
                                self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    process_rules: Some(rules),
                                    ..Default::default()
                                }));
                            }
                        }
                    });
            }
            if draw_auto_row(
                ui,
                &mut hotkeys,
                tr(lang, "lbl_hotkeys"),
                tr(lang, "desc_hotkeys"),
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        global_hotkeys_enabled: Some(hotkeys),
                        ..Default::default()
                    }));
            }
            if hotkeys {
                let mut hk_list = self
                    .status
                    .as_ref()
                    .map(|s| s.hotkeys.clone())
                    .unwrap_or_default();
                let mut action_opts = vec!["TOGGLE_POWER".to_string()];
                if let Some(st) = self.status.as_ref() {
                    for p in &st.profiles {
                        action_opts.push(p.name.clone());
                    }
                }
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 8))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            egui::ComboBox::from_id_salt("hk_mods_combo")
                                .selected_text(&self.new_hotkey_mods)
                                .width(115.0)
                                .show_ui(ui, |ui| {
                                    for m in [
                                        "Ctrl+Alt+Shift",
                                        "Ctrl+Alt",
                                        "Ctrl+Shift",
                                        "Alt+Shift",
                                    ] {
                                        ui.selectable_value(
                                            &mut self.new_hotkey_mods,
                                            m.to_string(),
                                            m,
                                        );
                                    }
                                });
                            egui::ComboBox::from_id_salt("hk_key_combo")
                                .selected_text(&self.new_hotkey_key)
                                .width(55.0)
                                .show_ui(ui, |ui| {
                                    for k in [
                                        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "F1",
                                        "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10",
                                        "F11", "F12", "R", "G", "B",
                                    ] {
                                        ui.selectable_value(
                                            &mut self.new_hotkey_key,
                                            k.to_string(),
                                            k,
                                        );
                                    }
                                });
                            let act_lbl = if self.new_hotkey_action == "TOGGLE_POWER" {
                                "Power Toggle"
                            } else {
                                localize_profile_name(lang, &self.new_hotkey_action)
                            };
                            egui::ComboBox::from_id_salt("hk_act_combo")
                                .selected_text(act_lbl)
                                .width(115.0)
                                .show_ui(ui, |ui| {
                                    for act in &action_opts {
                                        let lbl = if act == "TOGGLE_POWER" {
                                            "Power Toggle"
                                        } else {
                                            localize_profile_name(lang, act)
                                        };
                                        ui.selectable_value(
                                            &mut self.new_hotkey_action,
                                            act.clone(),
                                            lbl,
                                        );
                                    }
                                });
                            if ui
                                .add_enabled(online, egui::Button::new(tr(lang, "add_hotkey")))
                                .clicked()
                            {
                                hk_list.retain(|h| {
                                    !(h.mods.eq_ignore_ascii_case(&self.new_hotkey_mods)
                                        && h.key.eq_ignore_ascii_case(&self.new_hotkey_key))
                                });
                                hk_list.push(rgb_core::types::HotkeyBinding {
                                    mods: self.new_hotkey_mods.clone(),
                                    key: self.new_hotkey_key.clone(),
                                    action: self.new_hotkey_action.clone(),
                                });
                                self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    hotkeys: Some(hk_list.clone()),
                                    ..Default::default()
                                }));
                            }
                        });
                        if !hk_list.is_empty() {
                            ui.add_space(4.0);
                            let mut remove_idx: Option<usize> = None;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                for (idx, hk) in hk_list.iter().enumerate() {
                                    let act_txt = if hk.action == "TOGGLE_POWER" {
                                        "Power"
                                    } else {
                                        localize_profile_name(lang, &hk.action)
                                    };
                                    let lbl =
                                        format!("{}+{} -> {}  ×", hk.mods, hk.key, act_txt);
                                    if ui.small_button(lbl).clicked() && online {
                                        remove_idx = Some(idx);
                                    }
                                }
                            });
                            if let Some(idx) = remove_idx {
                                hk_list.remove(idx);
                                self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    hotkeys: Some(hk_list),
                                    ..Default::default()
                                }));
                            }
                        }
                    });
            }
            if draw_auto_row(
                ui,
                &mut lock_bl,
                tr(lang, "lbl_lock_blackout"),
                tr(lang, "desc_lock_blackout"),
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        lock_screen_blackout_enabled: Some(lock_bl),
                        ..Default::default()
                    }));
            }
            if draw_auto_row(
                ui,
                &mut hw_offload,
                tr(lang, "lbl_hw_offload"),
                tr(lang, "desc_hw_offload"),
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        hardware_offload: Some(hw_offload),
                        ..Default::default()
                    }));
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);

            let mut fs_boost = self
                .status
                .as_ref()
                .map(|s| s.fullscreen_polling_boost)
                .unwrap_or(false);
            let desktop_hz = self
                .status
                .as_ref()
                .map(|s| s.desktop_polling_hz)
                .unwrap_or(250);
            let fs_hz = self
                .status
                .as_ref()
                .map(|s| s.fullscreen_polling_hz)
                .unwrap_or(1000);
            let mut openrgb_on = self
                .status
                .as_ref()
                .map(|s| s.openrgb_sdk_enabled)
                .unwrap_or(true);
            let openrgb_clients = self
                .status
                .as_ref()
                .map(|s| s.openrgb_sdk_clients.len())
                .unwrap_or(0);

            if draw_auto_row(
                ui,
                &mut fs_boost,
                if lang == Lang::Tr {
                    "Tam Ekranda Otomatik Polling Boost"
                } else {
                    "Fullscreen Auto Polling Boost"
                },
                if lang == Lang::Tr {
                    "Masaüstünde düşük Hz ile pil tasarrufu, tam ekran oyun açılınca yüksek Hz'e otomatik geçer"
                } else {
                    "Saves wireless battery on desktop and boosts mouse polling rate in fullscreen apps/games"
                },
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        fullscreen_polling_boost: Some(fs_boost),
                        ..Default::default()
                    }));
            }
            if fs_boost {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.label(
                        RichText::new(if lang == Lang::Tr { "Masaüstü:" } else { "Desktop:" })
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    for hz in [125u16, 250, 500] {
                        if pill_button(ui, &format!("{hz} Hz"), desktop_hz == hz, None).clicked() {
                            self.worker
                                .send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    desktop_polling_hz: Some(hz),
                                    ..Default::default()
                                }));
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(if lang == Lang::Tr { "Tam Ekran:" } else { "Fullscreen:" })
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    for hz in [500u16, 1000] {
                        if pill_button(ui, &format!("{hz} Hz"), fs_hz == hz, None).clicked() {
                            self.worker
                                .send(ApiCommand::UpdateAutomation(AutomationPatch {
                                    fullscreen_polling_hz: Some(hz),
                                    ..Default::default()
                                }));
                        }
                    }
                });
            }

            if draw_auto_row(
                ui,
                &mut openrgb_on,
                if lang == Lang::Tr {
                    "OpenRGB SDK Sunucusu (127.0.0.1:6742)"
                } else {
                    "OpenRGB SDK Server (127.0.0.1:6742)"
                },
                if lang == Lang::Tr {
                    "Harici OpenRGB SDK istemcilerinin rgb4all cihazlarını sürmesine izin verir"
                } else {
                    "Allows external OpenRGB SDK clients to drive rgb4all devices"
                },
                lang,
                online,
            ) {
                self.worker
                    .send(ApiCommand::UpdateAutomation(AutomationPatch {
                        openrgb_sdk_enabled: Some(openrgb_on),
                        ..Default::default()
                    }));
            }
            ui.horizontal(|ui| {
                let badge = if openrgb_on {
                    if lang == Lang::Tr {
                        format!("Bağlı istemci: {openrgb_clients}")
                    } else {
                        format!("Connected clients: {openrgb_clients}")
                    }
                } else if lang == Lang::Tr {
                    "Devre dışı".into()
                } else {
                    "Disabled".into()
                };
                ui.label(
                    RichText::new(badge)
                        .size(11.0)
                        .color(if openrgb_on { EMERALD_SOFT } else { TEXT_MUTED }),
                );
            });
        });
    }

    fn draw_devices_panel(&mut self, ui: &mut Ui, t_sec: f32) {
        let lang = self.lang;
        let spin_angle = self.spin_millirad(t_sec);
        let devices: Vec<DeviceSnapshot> = self
            .status
            .as_ref()
            .map(|s| s.devices.clone())
            .unwrap_or_default();
        let master_on = self.status.as_ref().map(|s| s.master_power).unwrap_or(true);

        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);

            // System Telemetry Bar + PawnIO / LHM alerts (parity with HeroUI Hardware)
            let lhm_snap = self.status.as_ref().map(|s| &s.lhm);
            let cpu_t = lhm_snap.and_then(|l| l.cpu_temp_c);
            let gpu_t = lhm_snap.and_then(|l| l.gpu_temp_c);
            let cpu_l = lhm_snap.and_then(|l| l.cpu_load_pct).or_else(rgb_core::win_os::read_cpu_load_pct);
            let gpu_l = lhm_snap.and_then(|l| l.gpu_load_pct);
            let ram_p = lhm_snap.and_then(|l| l.ram_used_pct).or_else(rgb_core::win_os::read_ram_usage_pct);
            let disk_p = rgb_core::win_os::read_system_disk_usage().map(|(_, _, p)| p);
            let pawnio_ok = self.setup_status.pawnio_dll
                || self.setup_status.pawnio_intel
                || self.setup_status.pawnio_amd;
            let lhm_ok = cpu_t.is_some()
                || std::path::Path::new(r"C:\Program Files\LibreHardwareMonitor\LibreHardwareMonitorLib.dll").is_file();

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 4.0);
                let fmt_t = |v: Option<f32>| v.map(|x| format!("{:.0}°C", x)).unwrap_or_else(|| "--°C".into());
                let fmt_p = |v: Option<f32>| v.map(|x| format!("{:.0}%", x)).unwrap_or_else(|| "--%".into());
                ui.label(
                    RichText::new(format!(
                        "CPU {} ({})   GPU {} ({})   RAM {}   DISK {}",
                        fmt_t(cpu_t), fmt_p(cpu_l), fmt_t(gpu_t), fmt_p(gpu_l), fmt_p(ram_p), fmt_p(disk_p)
                    ))
                    .monospace()
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                if !pawnio_ok {
                    pill_badge(
                        ui,
                        if lang == Lang::Tr { "PawnIO: Yüklü Değil" } else { "PawnIO: Not Installed" },
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 110),
                    );
                }
                if !lhm_ok {
                    pill_badge(
                        ui,
                        if lang == Lang::Tr { "LHM: Yüklü Değil" } else { "LHM: Not Installed" },
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 110),
                    );
                }
            });
            ui.add_space(6.0);

            let mut brands_present = BTreeSet::new();
            for d in &devices {
                brands_present.insert(brand_sort_key(d.info.brand));
            }
            let mut filters = vec![BrandFilter::All];
            for key in brands_present {
                if let Some(b) = brand_from_sort_key(key) {
                    filters.push(BrandFilter::Brand(b));
                }
            }
            if !filters.contains(&self.brand_filter) {
                self.brand_filter = BrandFilter::All;
            }

            let toolbar_fits_one_row = panel_w >= (340.0 + (filters.len() as f32) * 95.0);
            if toolbar_fits_one_row {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            tr(lang, "hdr_devices").to_uppercase(),
                            devices.len()
                        ))
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if styled_icon_button(
                            ui,
                            Some(VectorIcon::Refresh { spin_angle }),
                            tr(lang, "lbl_refresh"),
                            BtnStyle::Ghost,
                            self.daemon_online && !self.refreshing_devices,
                        )
                        .clicked()
                        {
                            self.refreshing_devices = true;
                            self.worker.send(ApiCommand::RefreshDevices);
                        }
                        self.draw_brand_filter_pills(ui, &filters, &devices, true);
                    });
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            tr(lang, "hdr_devices").to_uppercase(),
                            devices.len()
                        ))
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if styled_icon_button(
                            ui,
                            Some(VectorIcon::Refresh { spin_angle }),
                            tr(lang, "lbl_refresh"),
                            BtnStyle::Ghost,
                            self.daemon_online && !self.refreshing_devices,
                        )
                        .clicked()
                        {
                            self.refreshing_devices = true;
                            self.worker.send(ApiCommand::RefreshDevices);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    self.draw_brand_filter_pills(ui, &filters, &devices, false);
                });
            }

            ui.add_space(10.0);

            let filtered: Vec<&DeviceSnapshot> = devices
                .iter()
                .filter(|d| match self.brand_filter {
                    BrandFilter::All => true,
                    BrandFilter::Brand(b) => d.info.brand == b,
                })
                .collect();

            if filtered.is_empty() {
                ui.label(
                    RichText::new(tr(lang, "no_devices"))
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
                return;
            }

            let avail_w = ui.available_width();
            let cols = if avail_w >= 1000.0 {
                3
            } else if avail_w >= 640.0 {
                2
            } else {
                1
            };
            let spacing = 10.0;
            let card_w = ((avail_w - spacing * ((cols - 1) as f32)) / (cols as f32)).max(240.0);

            let (rgb_devs, non_rgb_devs): (Vec<&DeviceSnapshot>, Vec<&DeviceSnapshot>) =
                filtered.into_iter().partition(|d| !d.info.zones.is_empty());

            if !rgb_devs.is_empty() {
                self.draw_devices_masonry(ui, &rgb_devs, master_on, cols, card_w, spacing);
            }
            if !non_rgb_devs.is_empty() {
                if !rgb_devs.is_empty() {
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            tr(lang, "hdr_non_rgb_devices"),
                            non_rgb_devs.len()
                        ))
                        .size(11.5)
                        .strong()
                        .color(TEXT_MUTED),
                    );
                    ui.add_space(6.0);
                }
                self.draw_devices_masonry(ui, &non_rgb_devs, master_on, cols, card_w, spacing);
            }
        });
    }

    fn draw_devices_masonry(
        &mut self,
        ui: &mut Ui,
        devs: &[&DeviceSnapshot],
        master_on: bool,
        cols: usize,
        card_w: f32,
        spacing: f32,
    ) {
        let mut col_items: Vec<Vec<&DeviceSnapshot>> = vec![Vec::new(); cols];
        let mut col_weights = vec![0usize; cols];
        for &d in devs {
            let weight = if d.info.brand == DeviceBrand::Logitech
                && d.info.kind == DeviceKind::Mouse
            {
                2
            } else {
                1
            };
            let target_col = col_weights
                .iter()
                .enumerate()
                .min_by_key(|&(_, w)| *w)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            col_items[target_col].push(d);
            col_weights[target_col] += weight;
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            for list in col_items {
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(card_w);
                        for (idx, d) in list.into_iter().enumerate() {
                            if idx > 0 {
                                ui.add_space(spacing);
                            }
                            self.draw_device_card(ui, d, master_on, card_w);
                        }
                    },
                );
            }
        });
    }

    fn draw_brand_filter_pills(
        &mut self,
        ui: &mut Ui,
        filters: &[BrandFilter],
        devices: &[DeviceSnapshot],
        reverse: bool,
    ) {
        let lang = self.lang;
        let iter: Box<dyn Iterator<Item = &BrandFilter>> = if reverse {
            Box::new(filters.iter().rev())
        } else {
            Box::new(filters.iter())
        };
        for &f in iter {
            let count = match f {
                BrandFilter::All => devices.len(),
                BrandFilter::Brand(b) => devices.iter().filter(|d| d.info.brand == b).count(),
            };
            let active = self.brand_filter == f;
            let pill = egui::Button::new(
                RichText::new(f.label(lang, count))
                    .size(11.5)
                    .strong()
                    .color(if active { CYAN_SOFT } else { TEXT_MUTED }),
            )
            .fill(if active {
                Color32::from_rgba_unmultiplied(0, 180, 255, 45)
            } else {
                Color32::from_rgba_unmultiplied(148, 163, 184, 20)
            })
            .stroke(Stroke::new(
                1.0,
                if active { CYAN } else { BORDER_SUBTLE },
            ))
            .corner_radius(CornerRadius::same(255));
            if ui.add(pill).clicked() {
                self.brand_filter = f;
            }
        }
    }

    fn draw_device_card(&mut self, ui: &mut Ui, d: &DeviceSnapshot, master_on: bool, card_w: f32) {
        let lang = self.lang;
        let is_highlighted = self.highlighted_kind == Some(d.info.kind);
        let id = d.info.id.clone();
        let draft = self.device_drafts.entry(id.clone()).or_insert_with(|| {
            let c = effect_or_current_color(d);
            DeviceEditDraft {
                color: [c.r, c.g, c.b],
                effect: EffectKind::from_effect(&d.state.effect),
                brightness: d.state.brightness,
            }
        });
        let mut color_rgb = draft.color;
        let mut eff_kind = draft.effect;
        let mut bri = draft.brightness;

        let inner_w = (card_w - 26.0).max(180.0);

        glass_subcard(is_highlighted).show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);

            // Top 3px accent bar
            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 3.0), Sense::hover());
            if ui.is_rect_visible(bar_rect) {
                let p = ui.painter();
                let active_lit =
                    d.state.enabled && master_on && !matches!(d.state.effect, Effect::Off);
                if active_lit && matches!(d.state.effect, Effect::Rainbow { .. }) {
                    let mut mesh = egui::Mesh::default();
                    let stops = [
                        Color32::from_rgb(255, 89, 94),
                        Color32::from_rgb(255, 202, 58),
                        Color32::from_rgb(138, 201, 38),
                        Color32::from_rgb(25, 130, 196),
                        Color32::from_rgb(139, 92, 246),
                    ];
                    let seg_w = bar_rect.width() / ((stops.len() - 1) as f32);
                    for i in 0..(stops.len() - 1) {
                        let x0 = bar_rect.left() + (i as f32) * seg_w;
                        let x1 = x0 + seg_w;
                        let idx = mesh.vertices.len() as u32;
                        mesh.colored_vertex(egui::pos2(x0, bar_rect.top()), stops[i]);
                        mesh.colored_vertex(egui::pos2(x1, bar_rect.top()), stops[i + 1]);
                        mesh.colored_vertex(egui::pos2(x1, bar_rect.bottom()), stops[i + 1]);
                        mesh.colored_vertex(egui::pos2(x0, bar_rect.bottom()), stops[i]);
                        mesh.add_triangle(idx, idx + 1, idx + 2);
                        mesh.add_triangle(idx, idx + 2, idx + 3);
                    }
                    p.add(egui::Shape::mesh(mesh));
                } else {
                    let bar_col = if active_lit {
                        Color32::from_rgb(
                            d.current_color.r,
                            d.current_color.g,
                            d.current_color.b,
                        )
                    } else {
                        Color32::from_rgba_unmultiplied(148, 163, 184, 56)
                    };
                    p.rect_filled(bar_rect, CornerRadius::same(2), bar_col);
                }
            }
            ui.add_space(5.0);

            let is_non_rgb = d.info.zones.is_empty();
            // Header row: Swatch + Name + visible "+ Group" action (also supports double-click)
            let title_resp = ui.horizontal(|ui| {
                let (sw_rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                let dot_col = if is_non_rgb {
                    CYAN_SOFT
                } else {
                    Color32::from_rgb(d.current_color.r, d.current_color.g, d.current_color.b)
                };
                ui.painter().circle_filled(sw_rect.center(), 5.0, dot_col);
                let name_resp = ui.add(
                    egui::Label::new(
                        RichText::new(&d.info.name)
                            .size(13.5)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .sense(Sense::click()),
                );
                if !is_non_rgb {
                    if name_resp
                        .on_hover_text(if lang == Lang::Tr {
                            "Grup oluşturmak için çift tıklayın"
                        } else {
                            "Double-click to create a group"
                        })
                        .double_clicked()
                    {
                        self.group_draft_name = format!("{} Group", d.info.name);
                        self.group_draft_pc_ids = vec![id.clone()];
                        self.group_draft_ha_ids.clear();
                        self.show_group_modal = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(if lang == Lang::Tr { "+ Grup" } else { "+ Group" })
                            .on_hover_text(if lang == Lang::Tr {
                                "Bu cihazla yeni grup oluştur"
                            } else {
                                "Create a device group starting with this device"
                            })
                            .clicked()
                        {
                            self.group_draft_name = format!("{} Group", d.info.name);
                            self.group_draft_pc_ids = vec![id.clone()];
                            self.group_draft_ha_ids.clear();
                            self.show_group_modal = true;
                        }
                    });
                }
            });
            let _ = title_resp;

            let note_str = d.info.note.as_deref().unwrap_or(" ");
            ui.label(RichText::new(note_str).size(11.0).color(TEXT_MUTED));

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if is_non_rgb {
                    pill_badge(
                        ui,
                        "Non-RGB",
                        CYAN_SOFT,
                        Color32::from_rgba_unmultiplied(56, 189, 248, 28),
                        Color32::from_rgba_unmultiplied(56, 189, 248, 80),
                    );
                } else {
                    if d.offloaded {
                        pill_badge(
                            ui,
                            tr(lang, "hw_offload_badge"),
                            EMERALD_SOFT,
                            Color32::from_rgba_unmultiplied(34, 197, 94, 40),
                            Color32::from_rgba_unmultiplied(34, 197, 94, 95),
                        );
                    }
                    let zones = d.info.zones.len().max(1);
                    pill_badge(
                        ui,
                        &format!("{zones} {}", tr(lang, "zones")),
                        Color32::from_rgb(165, 180, 252),
                        Color32::from_rgba_unmultiplied(99, 102, 241, 36),
                        Color32::from_rgba_unmultiplied(99, 102, 241, 80),
                    );
                }
                pill_badge(
                    ui,
                    &format!("{:?}", d.info.brand),
                    TEXT_MUTED,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    BORDER_SUBTLE,
                );
            });

            if !is_non_rgb {
                ui.add_space(4.0);

                // Controls: Color + Effect + On/Off
                let mut push_needed = false;
                ui.horizontal(|ui| {
                    if ui.color_edit_button_srgb(&mut color_rgb).changed() {
                        push_needed = true;
                    }
                    let prev_eff = eff_kind;
                    let cb_w = (inner_w - 118.0).clamp(95.0, 210.0);
                    ComboBox::from_id_salt(("dev_eff", &id))
                        .width(cb_w)
                        .selected_text(tr(lang, eff_kind.i18n_key()))
                        .show_ui(ui, |ui| {
                            for k in EffectKind::ALL {
                                ui.selectable_value(&mut eff_kind, k, tr(lang, k.i18n_key()));
                            }
                        });
                    if eff_kind != prev_eff {
                        push_needed = true;
                    }

                    let toggle_lbl = if d.state.enabled {
                        tr(lang, "dev_on")
                    } else {
                        tr(lang, "dev_off")
                    };
                    let toggle_btn = egui::Button::new(
                        RichText::new(toggle_lbl)
                            .size(12.0)
                            .strong()
                            .color(if d.state.enabled {
                                EMERALD_SOFT
                            } else {
                                TEXT_MUTED
                            }),
                    )
                    .fill(if d.state.enabled {
                        Color32::from_rgba_unmultiplied(34, 197, 94, 30)
                    } else {
                        SURFACE_DEEP
                    })
                    .stroke(Stroke::new(
                        1.0,
                        if d.state.enabled {
                            Color32::from_rgba_unmultiplied(34, 197, 94, 90)
                        } else {
                            BORDER_SUBTLE
                        },
                    ));
                    if ui.add(toggle_btn).clicked() && self.daemon_online {
                        let mut next = d.state.clone();
                        next.enabled = !d.state.enabled;
                        self.worker.send(ApiCommand::SetDeviceState {
                            id: id.clone(),
                            state: next,
                        });
                    }
                });

                // Brightness row (stretches cleanly across the card)
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "lbl_brightness"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                    let slider_w = (inner_w - 118.0).max(80.0);
                    ui.spacing_mut().slider_width = slider_w;
                    let slider_resp = ui.add(
                        egui::Slider::new(&mut bri, 0..=100)
                            .show_value(false)
                            .suffix("%"),
                    );
                    ui.label(RichText::new(format!("{bri}%")).size(11.5).strong());
                    if slider_resp.drag_stopped()
                        || (slider_resp.changed() && !slider_resp.dragged())
                    {
                        push_needed = true;
                    }
                });

                if let Some(slot) = self.device_drafts.get_mut(&id) {
                    slot.color = color_rgb;
                    slot.effect = eff_kind;
                    slot.brightness = bri;
                }

                if push_needed && self.daemon_online {
                    let c = RgbColor::new(color_rgb[0], color_rgb[1], color_rgb[2]);
                    self.worker.send(ApiCommand::SetDeviceState {
                        id: id.clone(),
                        state: DeviceState {
                            enabled: d.state.enabled,
                            brightness: bri,
                            effect: build_effect(eff_kind, c),
                        },
                    });
                }
            }

            // Logitech HID++ 2.0 Peripheral Tuning (DPI, Polling Rate, SmartShift, Sidetone, Programmable Buttons)
            if matches!(d.info.kind, DeviceKind::Mouse | DeviceKind::Keyboard | DeviceKind::Headset)
                && d.info.brand == DeviceBrand::Logitech
                && self.daemon_online
            {
                let should_fetch = !self.mouse_tuning.contains_key(&id)
                    && self
                        .mouse_tuning_requested
                        .get(&id)
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(10));
                if should_fetch {
                    self.mouse_tuning_requested.insert(id.clone(), Instant::now());
                    self.worker.send(ApiCommand::FetchMouseTuning(id.clone()));
                    self.worker.send(ApiCommand::FetchButtonActions {
                        device_id: id.clone(),
                        layer: 0,
                    });
                    self.worker.send(ApiCommand::FetchButtonActions {
                        device_id: id.clone(),
                        layer: 1,
                    });
                }
                if !self.mouse_tuning.contains_key(&id) {
                    let is_tr = matches!(lang, Lang::Tr);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if styled_icon_button(
                            ui,
                            Some(VectorIcon::Refresh { spin_angle: 0 }),
                            if is_tr { "Kontrolleri Algıla" } else { "Detect Controls" },
                            BtnStyle::Ghost,
                            true,
                        )
                        .clicked()
                        {
                            self.mouse_tuning_requested.insert(id.clone(), Instant::now());
                            self.worker.send(ApiCommand::FetchMouseTuning(id.clone()));
                            self.worker.send(ApiCommand::FetchButtonActions {
                                device_id: id.clone(),
                                layer: 0,
                            });
                            self.worker.send(ApiCommand::FetchButtonActions {
                                device_id: id.clone(),
                                layer: 1,
                            });
                        }
                    });
                }
                if let Some(mt) = self.mouse_tuning.get(&id).cloned() {
                    let is_tr = matches!(lang, Lang::Tr);
                    ui.separator();
                    if mt.dpi.is_some() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            ui.label(
                                RichText::new("DPI:")
                                    .size(11.5)
                                    .strong()
                                    .color(CYAN_SOFT),
                            );
                            let dpi_val = self
                                .mouse_dpi_draft
                                .entry(id.clone())
                                .or_insert_with(|| mt.dpi.unwrap_or(800));
                            let dpi_min = mt.dpi_min.max(100);
                            let dpi_max = mt.dpi_max.max(dpi_min + 100);
                            ui.add(
                                egui::Slider::new(dpi_val, dpi_min..=dpi_max)
                                    .step_by(mt.dpi_step.max(50) as f64)
                                    .suffix(" DPI"),
                            )
                            .on_hover_text(if is_tr {
                                "Fare hassasiyeti (HID++ 0x2201 Adjustable DPI)."
                            } else {
                                "Mouse sensor sensitivity (HID++ 0x2201 Adjustable DPI)."
                            });
                            for preset_dpi in [400u16, 800, 1600, 3200] {
                                let active = *dpi_val == preset_dpi;
                                let pbtn = egui::Button::new(
                                    RichText::new(format!("{preset_dpi}")).size(10.5).color(if active {
                                        Color32::from_rgb(5, 17, 29)
                                    } else {
                                        TEXT_MUTED
                                    }),
                                )
                                .fill(if active { CYAN } else { SURFACE_ELEVATED })
                                .corner_radius(CornerRadius::same(255));
                                if ui.add(pbtn).clicked() {
                                    *dpi_val = preset_dpi;
                                }
                            }
                        });
                    }
                    if !mt.supported_polling_hz.is_empty() {
                        let mut hz_val = *self
                            .mouse_hz_draft
                            .entry(id.clone())
                            .or_insert_with(|| mt.polling_hz.unwrap_or(1000));
                        let mut apply_mouse = false;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            ui.label(
                                RichText::new("Polling:")
                                    .size(11.5)
                                    .strong()
                                    .color(CYAN_SOFT),
                            );
                            for &hz in &mt.supported_polling_hz {
                                let active = hz_val == hz;
                                let hbtn = egui::Button::new(
                                    RichText::new(format!("{hz} Hz")).size(10.5).color(if active {
                                        Color32::from_rgb(5, 17, 29)
                                    } else {
                                        TEXT_MUTED
                                    }),
                                )
                                .fill(if active { CYAN } else { SURFACE_ELEVATED })
                                .corner_radius(CornerRadius::same(255));
                                if ui
                                    .add(hbtn)
                                    .on_hover_text(if is_tr {
                                        "USB/Lightspeed raporlama hızı (yüksek Hz = daha düşük gecikme, daha yüksek pil tüketimi)."
                                    } else {
                                        "USB/Lightspeed report rate (higher Hz = lower latency, higher battery use)."
                                    })
                                    .clicked()
                                {
                                    hz_val = hz;
                                }
                            }
                            if styled_icon_button(
                                ui,
                                None,
                                if is_tr { "Uygula" } else { "Apply" },
                                BtnStyle::SubtleCyan,
                                true,
                            )
                            .clicked()
                            {
                                apply_mouse = true;
                            }
                        });
                        self.mouse_hz_draft.insert(id.clone(), hz_val);
                        if apply_mouse {
                            let d_opt = self.mouse_dpi_draft.get(&id).copied();
                            self.worker.send(ApiCommand::SetMouseTuning {
                                device_id: id.clone(),
                                dpi: d_opt,
                                polling_hz: Some(hz_val),
                            });
                        }
                    } else if mt.dpi.is_some() {
                        if let Some(d_val) = self.mouse_dpi_draft.get(&id).copied() {
                            if styled_icon_button(
                                ui,
                                None,
                                if is_tr { "DPI Uygula" } else { "Apply DPI" },
                                BtnStyle::SubtleCyan,
                                true,
                            )
                            .clicked()
                            {
                                self.worker.send(ApiCommand::SetMouseTuning {
                                    device_id: id.clone(),
                                    dpi: Some(d_val),
                                    polling_hz: None,
                                });
                            }
                        }
                    }
                    if let Some(info) = self.mouse_tuning.get(&id).cloned() {
                        if info.smartshift_supported {
                            let cur_mode = info.smartshift_mode.unwrap_or(2);
                            let mut thresh = *self
                                .mouse_ss_thresh_draft
                                .entry(id.clone())
                                .or_insert_with(|| info.smartshift_threshold.unwrap_or(20));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                let mode_lbl = match cur_mode {
                                    1 => if is_tr { "SmartShift: Serbest" } else { "SmartShift: Free-Spin" },
                                    _ => if is_tr { "SmartShift: Kademeli" } else { "SmartShift: Ratchet" },
                                };
                                ui.label(RichText::new(mode_lbl).size(10.5).color(CYAN_SOFT));
                                for (lbl, target_mode) in [
                                    (if is_tr { "Serbest" } else { "Free" }, 1u8),
                                    (if is_tr { "Kademeli" } else { "Ratchet" }, 2u8),
                                ] {
                                    let active = cur_mode == target_mode;
                                    let sbtn = egui::Button::new(
                                        RichText::new(lbl).size(10.5).strong().color(if active {
                                            Color32::from_rgb(5, 17, 29)
                                        } else {
                                            TEXT_MUTED
                                        }),
                                    )
                                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                                    .corner_radius(CornerRadius::same(255));
                                    if ui.add(sbtn).clicked() {
                                        self.worker.send(ApiCommand::SetMouseTuningPatch {
                                            device_id: id.clone(),
                                            patch: rgb_core::MouseTuningPatch {
                                                smartshift_mode: Some(target_mode),
                                                smartshift_threshold: Some(thresh),
                                                ..Default::default()
                                            },
                                        });
                                    }
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(if is_tr { "Hassasiyet:" } else { "Sensitivity:" })
                                        .size(10.5)
                                        .color(TEXT_MUTED),
                                );
                                let sl = ui.add(egui::Slider::new(&mut thresh, 1..=255));
                                if sl.drag_stopped() || (sl.changed() && !sl.dragged()) {
                                    self.worker.send(ApiCommand::SetMouseTuningPatch {
                                        device_id: id.clone(),
                                        patch: rgb_core::MouseTuningPatch {
                                            smartshift_mode: Some(cur_mode),
                                            smartshift_threshold: Some(thresh),
                                            ..Default::default()
                                        },
                                    });
                                }
                            });
                            self.mouse_ss_thresh_draft.insert(id.clone(), thresh);
                        }
                        if info.hires_scroll_supported {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                let mut hr = info.hires_scroll_enabled;
                                let mut inv = info.scroll_inverted;
                                if ui
                                    .checkbox(
                                        &mut hr,
                                        if is_tr { "Yüksek Çöz. Kaydırma" } else { "Hi-Res Scroll" },
                                    )
                                    .changed()
                                {
                                    self.worker.send(ApiCommand::SetMouseTuningPatch {
                                        device_id: id.clone(),
                                        patch: rgb_core::MouseTuningPatch {
                                            hires_scroll: Some(hr),
                                            ..Default::default()
                                        },
                                    });
                                }
                                if ui
                                    .checkbox(
                                        &mut inv,
                                        if is_tr { "Ters Kaydırma" } else { "Invert Scroll" },
                                    )
                                    .changed()
                                {
                                    self.worker.send(ApiCommand::SetMouseTuningPatch {
                                        device_id: id.clone(),
                                        patch: rgb_core::MouseTuningPatch {
                                            scroll_inverted: Some(inv),
                                            ..Default::default()
                                        },
                                    });
                                }
                            });
                        }
                        if info.host_count > 1 {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                ui.label(RichText::new("Easy-Switch:").size(10.5).color(CYAN_SOFT));
                                for h in 0..info.host_count {
                                    let active = info.current_host == Some(h);
                                    let btn = egui::Button::new(
                                        RichText::new(format!("PC {}", h + 1))
                                            .size(10.5)
                                            .strong()
                                            .color(if active {
                                                Color32::from_rgb(5, 17, 29)
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    )
                                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                                    .corner_radius(CornerRadius::same(255));
                                    if ui.add(btn).clicked() {
                                        self.worker.send(ApiCommand::SetMouseTuningPatch {
                                            device_id: id.clone(),
                                            patch: rgb_core::MouseTuningPatch {
                                                switch_host: Some(h),
                                                ..Default::default()
                                            },
                                        });
                                    }
                                }
                            });
                        }
                        if info.sidetone_supported {
                            let st_val = self
                                .mouse_sidetone_draft
                                .entry(id.clone())
                                .or_insert_with(|| info.sidetone_level.unwrap_or(30));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                ui.label(
                                    RichText::new(if is_tr { "Sidetone (Mikrofon):" } else { "Sidetone:" })
                                        .size(11.0)
                                        .strong()
                                        .color(CYAN_SOFT),
                                );
                                let s_resp = ui.add(
                                    egui::Slider::new(st_val, 0..=100).suffix("%"),
                                );
                                let next_st = *st_val;
                                if s_resp.drag_stopped()
                                    || (s_resp.changed() && !s_resp.dragged())
                                {
                                    self.worker.send(ApiCommand::SetMouseTuningPatch {
                                        device_id: id.clone(),
                                        patch: rgb_core::MouseTuningPatch {
                                            sidetone_level: Some(next_st),
                                            ..Default::default()
                                        },
                                    });
                                }
                            });
                        }
                        if !info.programmable_buttons.is_empty() {
                            let active_layer = *self.button_layer_active.get(&id).unwrap_or(&0);
                            let dev_actions = if active_layer == 1 {
                                self.button_actions_gshift
                                    .get(&id)
                                    .cloned()
                                    .unwrap_or_default()
                            } else {
                                self.button_actions
                                    .get(&id)
                                    .cloned()
                                    .unwrap_or_default()
                            };
                            ui.collapsing(
                                RichText::new(if is_tr {
                                    format!("Programlanabilir Tuşlar ({})", info.programmable_buttons.len())
                                } else {
                                    format!("Programmable Buttons ({})", info.programmable_buttons.len())
                                })
                                .size(10.5)
                                .color(CYAN_SOFT),
                                |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                        if pill_button(
                                            ui,
                                            "Normal",
                                            active_layer == 0,
                                            None,
                                        )
                                        .clicked()
                                        {
                                            self.button_layer_active.insert(id.clone(), 0);
                                            self.worker.send(ApiCommand::FetchButtonActions {
                                                device_id: id.clone(),
                                                layer: 0,
                                            });
                                        }
                                        if pill_button(
                                            ui,
                                            if is_tr { "G-Shift Katmanı" } else { "G-Shift Layer" },
                                            active_layer == 1,
                                            None,
                                        )
                                        .clicked()
                                        {
                                            self.button_layer_active.insert(id.clone(), 1);
                                            self.worker.send(ApiCommand::FetchButtonActions {
                                                device_id: id.clone(),
                                                layer: 1,
                                            });
                                        }
                                    });
                                    let mut pending_action: Option<(u16, rgb_core::ButtonAction)> = None;
                                    for b in info.programmable_buttons.iter().take(12) {
                                        let cur_act = dev_actions
                                            .get(&b.cid)
                                            .cloned()
                                            .unwrap_or({
                                                if active_layer == 0 {
                                                    if let Some(rm) = b.remapped_to_cid {
                                                        rgb_core::ButtonAction::HardwareRemap { target_cid: rm }
                                                    } else {
                                                        rgb_core::ButtonAction::Default
                                                    }
                                                } else {
                                                    rgb_core::ButtonAction::Default
                                                }
                                            });
                                        let is_custom = !matches!(cur_act, rgb_core::ButtonAction::Default);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                            ui.label(
                                                RichText::new(cid_label(b.cid, is_tr))
                                                    .size(10.5)
                                                    .strong()
                                                    .color(TEXT_PRIMARY),
                                            )
                                            .on_hover_text(format!("CID 0x{:04X}", b.cid));
                                            ComboBox::from_id_salt(("btn_act", &id, b.cid, active_layer))
                                                .width(165.0)
                                                .selected_text(action_summary(&cur_act, is_tr))
                                                .show_ui(ui, |ui| {
                                                    if ui
                                                        .selectable_label(
                                                            matches!(cur_act, rgb_core::ButtonAction::Default),
                                                            if is_tr { "Varsayılan" } else { "Default" },
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_action = Some((b.cid, rgb_core::ButtonAction::Default));
                                                    }
                                                    if active_layer == 0
                                                        && ui
                                                            .selectable_label(
                                                                matches!(cur_act, rgb_core::ButtonAction::GShiftHold),
                                                                if is_tr {
                                                                    "G-Shift (Basılı Tut -> Katman 2)"
                                                                } else {
                                                                    "G-Shift (Hold for Layer 2)"
                                                                },
                                                            )
                                                            .clicked()
                                                    {
                                                        pending_action = Some((b.cid, rgb_core::ButtonAction::GShiftHold));
                                                    }
                                                    ui.separator();
                                                    for &(pid, en, tr_lbl) in PRESET_BUTTON_ACTIONS {
                                                        let lbl = if is_tr { tr_lbl } else { en };
                                                        let sel = matches!(&cur_act, rgb_core::ButtonAction::Preset { id: x } if x == pid);
                                                        if ui.selectable_label(sel, lbl).clicked() {
                                                            pending_action = Some((
                                                                b.cid,
                                                                rgb_core::ButtonAction::Preset { id: pid.to_string() },
                                                            ));
                                                        }
                                                    }
                                                    if active_layer == 0 {
                                                        ui.separator();
                                                        for &(tcid, en, tr_lbl) in HW_REMAP_TARGETS {
                                                            let lbl = if is_tr { tr_lbl } else { en };
                                                            let sel = matches!(cur_act, rgb_core::ButtonAction::HardwareRemap { target_cid } if target_cid == tcid);
                                                            if ui.selectable_label(sel, lbl).clicked() {
                                                                pending_action = Some((
                                                                    b.cid,
                                                                    rgb_core::ButtonAction::HardwareRemap { target_cid: tcid },
                                                                ));
                                                            }
                                                        }
                                                    }
                                                    ui.separator();
                                                    if ui
                                                        .selectable_label(
                                                            false,
                                                            if is_tr { "Özel Kısayol..." } else { "Custom Shortcut..." },
                                                        )
                                                        .clicked()
                                                    {
                                                        self.shortcut_modal_target = Some((id.clone(), b.cid));
                                                        self.shortcut_modal_layer = active_layer;
                                                    }
                                                    if ui
                                                        .selectable_label(
                                                            false,
                                                            if is_tr { "Makro Kaydet..." } else { "Record Macro..." },
                                                        )
                                                        .clicked()
                                                    {
                                                        self.macro_modal_target = Some((id.clone(), b.cid));
                                                        self.macro_modal_layer = active_layer;
                                                        self.macro_steps_buf.clear();
                                                        self.macro_recording = false;
                                                        self.macro_last_ts = None;
                                                    }
                                                });
                                            if is_custom
                                                && ui
                                                    .small_button(if is_tr { "Sıfırla" } else { "Reset" })
                                                    .clicked()
                                            {
                                                pending_action = Some((b.cid, rgb_core::ButtonAction::Default));
                                            }
                                        });
                                    }
                                    if let Some((cid, action)) = pending_action {
                                        self.worker.send(ApiCommand::SetButtonAction {
                                            device_id: id.clone(),
                                            cid,
                                            layer: active_layer,
                                            action,
                                        });
                                    }
                                },
                            );
                        }
                    }
                } else {
                    let is_tr = matches!(lang, Lang::Tr);
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(
                            RichText::new(if is_tr {
                                "HID++ ayarları alınamadı (cihaz uykuda olabilir)."
                            } else {
                                "HID++ tuning unavailable (device may be asleep)."
                            })
                            .size(10.5)
                            .color(TEXT_MUTED),
                        );
                        if ui
                            .small_button(if is_tr {
                                "Ayarları Algıla"
                            } else {
                                "Detect Tuning"
                            })
                            .on_hover_text(if is_tr {
                                "Fare/klavyeyi uyandırıp DPI, Polling Rate, SmartShift ve tuşları tekrar sorgula."
                            } else {
                                "Wake device and re-query DPI, Polling Rate, SmartShift, and programmable buttons."
                            })
                            .clicked()
                        {
                            self.worker.send(ApiCommand::FetchMouseTuning(id.clone()));
                        }
                    });
                }
            }
        });
    }

    fn draw_history_panel(&self, ui: &mut Ui) {
        let lang = self.lang;
        let hist = self
            .status
            .as_ref()
            .map(|s| &s.history[..s.history.len().min(5)])
            .unwrap_or(&[]);

        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "hdr_history").to_uppercase())
                        .size(12.5)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}/5", hist.len()))
                            .size(11.5)
                            .monospace()
                            .color(TEXT_MUTED),
                    );
                });
            });
            ui.add_space(6.0);

            if hist.is_empty() {
                ui.label(
                    RichText::new(tr(lang, "history_empty"))
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
                return;
            }

            let row_w = ui.available_width();
            for h in hist {
                Frame::NONE
                    .fill(SURFACE_DEEP)
                    .stroke(Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(148, 163, 184, 28),
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width((row_w - 22.0).max(160.0));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let ts_short = format_ts_hhmmss(&h.ts);
                            ui.label(
                                RichText::new(ts_short)
                                    .size(11.5)
                                    .monospace()
                                    .color(TEXT_MUTED),
                            );
                            let (fg, bg) = history_kind_colors(&h.kind);
                            pill_badge(
                                ui,
                                &localize_history_kind(lang, &h.kind),
                                fg,
                                bg,
                                Color32::TRANSPARENT,
                            );
                            let msg = match lang {
                                Lang::Tr => {
                                    if h.message_tr.is_empty() {
                                        &h.message_en
                                    } else {
                                        &h.message_tr
                                    }
                                }
                                Lang::En => {
                                    if h.message_en.is_empty() {
                                        &h.message_tr
                                    } else {
                                        &h.message_en
                                    }
                                }
                            };
                            ui.label(RichText::new(msg).size(12.0).color(TEXT_PRIMARY));
                        });
                    });
            }
        });
    }

    fn draw_footer(&mut self, ui: &mut Ui) {
        glass_frame().show(ui, |ui| {
            let panel_w = ui.available_width();
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);

            if panel_w >= 860.0 {
                ui.horizontal(|ui| {
                    self.draw_footer_left(ui);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        self.draw_footer_actions(ui);
                    });
                });
            } else {
                self.draw_footer_left(ui);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                    self.draw_footer_actions(ui);
                });
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(self.lang, "trademark_disclaimer"))
                    .size(10.0)
                    .color(TEXT_MUTED),
            );
        });
    }

    fn draw_footer_left(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(
                    RichText::new(format!("rgb4all {UI_VERSION}"))
                        .size(13.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                if let Some(ref info) = self.update_info {
                    if info.update_available {
                        let txt = format!(
                            "{} ({})",
                            tr(lang, "update_available"),
                            info.latest_version
                        );
                        let btn = egui::Button::new(
                            RichText::new(txt).size(11.5).strong().color(WARN_SOFT),
                        )
                        .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 30))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 115),
                        ))
                        .corner_radius(CornerRadius::same(255));
                        if ui.add(btn).clicked() {
                            open_external_url(&info.release_url);
                        }

                        let upd_lbl = if self.update_applying {
                            tr(lang, "updating")
                        } else {
                            tr(lang, "update_now")
                        };
                        if styled_icon_button(
                            ui,
                            None,
                            upd_lbl,
                            BtnStyle::PrimaryGradient,
                            self.daemon_online && !self.update_applying,
                        )
                        .clicked()
                        {
                            self.update_applying = true;
                            self.worker.send(ApiCommand::ApplyUpdate {
                                include_beta: self.settings.include_beta_releases,
                                force_stable: false,
                            });
                        }
                    } else {
                        icon_pill_badge(
                            ui,
                            VectorIcon::Check,
                            &format!("{} ({})", tr(lang, "up_to_date"), info.latest_version),
                            EMERALD_SOFT,
                            Color32::from_rgba_unmultiplied(34, 197, 94, 22),
                            Color32::from_rgba_unmultiplied(34, 197, 94, 75),
                        );
                    }
                }
                if self.update_applying {
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(0.65)
                        .animate(true)
                        .text(if lang == Lang::Tr {
                            "Güncelleme indiriliyor ve doğrulanıyor..."
                        } else {
                            "Downloading & verifying update..."
                        }),
                );
            }
            if let Some(ref msg) = self.update_status_msg {
                    ui.label(RichText::new(msg).size(11.5).color(WARN_SOFT));
                }
            });
            ui.label(
                RichText::new(tr(lang, "sig_roadmap"))
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
    }

    fn draw_footer_actions(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        if github_icon_button(ui, "GitHub — https://github.com/Ohannesburger").clicked() {
            open_external_url("https://github.com/Ohannesburger");
        }

        pill_badge(
            ui,
            "GPL-2.0-or-later",
            TEXT_MUTED,
            SURFACE_ELEVATED,
            BORDER_SUBTLE,
        );

        if styled_icon_button(
            ui,
            None,
            tr(lang, "check_updates"),
            BtnStyle::Ghost,
            !self.update_checking,
        )
        .clicked()
        {
            self.update_checking = true;
            self.update_status_msg = None;
            self.worker.send(ApiCommand::CheckUpdates {
                include_beta: self.settings.include_beta_releases,
            });
        }
    }

    fn draw_setup_modal(&mut self, ctx: &egui::Context) {
        if !self.show_setup_modal {
            return;
        }
        let lang = self.lang;
        let screen_h = ctx.content_rect().height();
        let win_h = (screen_h - 80.0).clamp(420.0, 680.0);
        egui::Window::new(tr(lang, "settings_title"))
            .collapsible(false)
            .resizable(false)
            .default_size(Vec2::new(620.0, win_h))
            .min_width(600.0)
            .max_width(640.0)
            .max_height(win_h)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .max_height((win_h - 64.0).max(280.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let modal_w = 576.0;
                        ui.set_min_width(modal_w);
                        ui.set_max_width(modal_w);

                        // ====================================================
                        // SECTION 1: General, Language, Network & Memory
                        // ====================================================
                        ui.label(
                            RichText::new(tr(lang, "settings_sec_general"))
                                .size(11.5)
                                .strong()
                                .color(CYAN_SOFT),
                        );
                        ui.add_space(4.0);
                        Frame::NONE
                            .fill(SURFACE_DEEP)
                            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                let inner = modal_w - 22.0;
                                ui.set_min_width(inner);
                                ui.set_max_width(inner);
                                ui.spacing_mut().item_spacing.y = 8.0;

                                // 1) Language EN | TR
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(tr(lang, "settings_lbl_lang"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                    Frame::NONE
                                        .fill(SURFACE_ELEVATED)
                                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(255))
                                        .inner_margin(Margin::symmetric(3, 2))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            for (code, target) in
                                                [("EN — English", Lang::En), ("TR — Türkçe", Lang::Tr)]
                                            {
                                                let active = self.lang == target;
                                                let btn = egui::Button::new(
                                                    RichText::new(code)
                                                        .size(11.5)
                                                        .strong()
                                                        .color(if active {
                                                            Color32::from_rgb(5, 17, 29)
                                                        } else {
                                                            TEXT_MUTED
                                                        }),
                                                )
                                                .fill(if active {
                                                    CYAN
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .stroke(Stroke::NONE)
                                                .corner_radius(CornerRadius::same(255))
                                                .min_size(Vec2::new(72.0, 22.0));
                                                if ui.add(btn).clicked() && !active {
                                                    self.set_lang(target);
                                                }
                                            }
                                        });
                                });

                                // 1b) Default Tray Interface (Windows UI vs Web UI)
                                let current_mode = self
                                    .status
                                    .as_ref()
                                    .map(|s| s.preferred_ui)
                                    .unwrap_or(UiMode::Windows);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                    ui.label(
                                        RichText::new(tr(lang, "settings_lbl_uimode"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                    Frame::NONE
                                        .fill(SURFACE_ELEVATED)
                                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(255))
                                        .inner_margin(Margin::symmetric(3, 2))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            for (lbl_key, target) in [
                                                ("settings_use_win_ui", UiMode::Windows),
                                                ("settings_use_modern_ui", UiMode::Modern),
                                                ("settings_use_web_ui", UiMode::Web),
                                            ] {
                                                let active = current_mode == target;
                                                let btn = egui::Button::new(
                                                    RichText::new(tr(lang, lbl_key))
                                                        .size(11.5)
                                                        .strong()
                                                        .color(if active {
                                                            Color32::from_rgb(5, 17, 29)
                                                        } else {
                                                            TEXT_MUTED
                                                        }),
                                                )
                                                .fill(if active {
                                                    CYAN
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .stroke(Stroke::NONE)
                                                .corner_radius(CornerRadius::same(255))
                                                .min_size(Vec2::new(108.0, 22.0));
                                                if ui.add(btn).clicked() && !active {
                                                    self.worker.send(ApiCommand::UpdateAutomation(
                                                        AutomationPatch {
                                                            preferred_ui: Some(target),
                                                            ..Default::default()
                                                        },
                                                    ));
                                                }
                                            }
                                        });
                                });
                                ui.label(
                                    RichText::new(tr(lang, "settings_uimode_hint"))
                                        .size(10.5)
                                        .color(TEXT_MUTED),
                                );

                                // 1c) System Tray Icon Style (Mono White / Mono Cyan / Color Mascot)
                                let current_tray = self
                                    .status
                                    .as_ref()
                                    .map(|s| s.tray_icon_style)
                                    .unwrap_or(rgb_core::TrayIconStyle::MonoWhite);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                    ui.label(
                                        RichText::new(tr(lang, "settings_lbl_tray_icon"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                    Frame::NONE
                                        .fill(SURFACE_ELEVATED)
                                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(255))
                                        .inner_margin(Margin::symmetric(3, 2))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            for (lbl_key, target) in [
                                                ("tray_style_white", rgb_core::TrayIconStyle::MonoWhite),
                                                ("tray_style_cyan", rgb_core::TrayIconStyle::MonoCyan),
                                                ("tray_style_color", rgb_core::TrayIconStyle::ColorMascot),
                                            ] {
                                                let active = current_tray == target;
                                                let btn = egui::Button::new(
                                                    RichText::new(tr(lang, lbl_key))
                                                        .size(11.0)
                                                        .strong()
                                                        .color(if active {
                                                            Color32::from_rgb(5, 17, 29)
                                                        } else {
                                                            TEXT_MUTED
                                                        }),
                                                )
                                                .fill(if active {
                                                    CYAN
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .stroke(Stroke::NONE)
                                                .corner_radius(CornerRadius::same(255))
                                                .min_size(Vec2::new(84.0, 22.0));
                                                if ui.add(btn).clicked() && !active {
                                                    self.worker.send(ApiCommand::UpdateAutomation(
                                                        AutomationPatch {
                                                            tray_icon_style: Some(target),
                                                            ..Default::default()
                                                        },
                                                    ));
                                                }
                                            }
                                        });
                                });

                                // 2) Network, LAN/Auth status, Daemon URL & API Token
                                let sec_lbl = if let Some(ref st) = self.status {
                                    if st.auth_required {
                                        tr(lang, "sec_token")
                                    } else if st.lan_enabled {
                                        tr(lang, "sec_lan")
                                    } else {
                                        tr(lang, "sec_local")
                                    }
                                } else {
                                    tr(lang, "daemon_offline")
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                    ui.label(
                                        RichText::new(tr(lang, "settings_lbl_net"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                    pill_badge(
                                        ui,
                                        sec_lbl,
                                        VIOLET_SOFT,
                                        Color32::from_rgba_unmultiplied(139, 92, 246, 28),
                                        Color32::from_rgba_unmultiplied(139, 92, 246, 95),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.url_input)
                                            .desired_width(155.0)
                                            .hint_text("http://127.0.0.1:7878"),
                                    );
                                    if ui.button(tr(lang, "btn_save")).clicked() {
                                        let norm = normalize_base_url(&self.url_input);
                                        self.url_input = norm.clone();
                                        self.settings.daemon_url = norm.clone();
                                        self.settings.save();
                                        self.worker.send(ApiCommand::Configure {
                                            base_url: norm,
                                            token: self.settings.api_token.clone(),
                                        });
                                        self.worker.send(ApiCommand::FetchStatus);
                                    }
                                    if ui.button(tr(lang, "set_web_ui_addr")).clicked() {
                                        let raw = if self.url_input.trim().is_empty() {
                                            "http://127.0.0.1:7878".to_string()
                                        } else {
                                            self.url_input.clone()
                                        };
                                        let norm = normalize_base_url(&raw);
                                        self.url_input = norm.clone();
                                        self.settings.daemon_url = norm.clone();
                                        self.settings.save();
                                        self.worker.send(ApiCommand::Configure {
                                            base_url: norm,
                                            token: self.settings.api_token.clone(),
                                        });
                                        self.worker.send(ApiCommand::FetchStatus);
                                    }
                                    if ui.button(tr(lang, "tok_btn")).clicked() {
                                        self.show_token_modal = true;
                                    }
                                });

                                if ui
                                    .checkbox(
                                        &mut self.settings.auto_start_on_launch,
                                        tr(lang, "chk_auto_start_daemon"),
                                    )
                                    .changed()
                                {
                                    self.settings.save();
                                }

                                // 3) Memory / Resource Footprint
                                ui.separator();
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                                    ui.label(
                                        RichText::new(tr(lang, "settings_lbl_ram"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                    pill_badge(
                                        ui,
                                        tr(lang, "perf_pill"),
                                        EMERALD_SOFT,
                                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                                        Color32::from_rgba_unmultiplied(34, 197, 94, 85),
                                    );
                                });
                                ui.label(
                                    RichText::new(tr(lang, "setup_ram_note"))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                    let btn_resp = crate::theme::styled_icon_button(
                                        ui,
                                        Some(VectorIcon::Folder),
                                        "User Hardware Report",
                                        BtnStyle::SubtleCyan,
                                        true,
                                    )
                                    .on_hover_text(if matches!(lang, Lang::Tr) {
                                        "Anonim donanım raporu (PII içermez) oluşturup kurulum klasörüne 'User Hardware Report.json' olarak kaydeder."
                                    } else {
                                        "Writes an anonymized hardware diagnostic report (zero PII) as 'User Hardware Report.json' inside the install directory."
                                    });
                                    if btn_resp.clicked() {
                                        self.hw_report_status = Some((
                                            true,
                                            if matches!(lang, Lang::Tr) {
                                                "Oluşturuluyor...".into()
                                            } else {
                                                "Generating...".into()
                                            },
                                        ));
                                        self.worker.send(ApiCommand::GenerateHardwareReport);
                                    }
                                    if let Some((ok, ref msg)) = self.hw_report_status {
                                        ui.label(
                                            RichText::new(msg)
                                                .size(11.0)
                                                .color(if ok { EMERALD_SOFT } else { Color32::from_rgb(248, 113, 113) }),
                                        );
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr(lang, "trademark_disclaimer"))
                                        .size(10.0)
                                        .color(TEXT_MUTED),
                                );
                            });

                        ui.add_space(10.0);

                        // ====================================================
                        // SECTION 2: Setup, Drivers & Uninstaller
                        // ====================================================
                        ui.label(
                            RichText::new(tr(lang, "settings_sec_install"))
                                .size(11.5)
                                .strong()
                                .color(CYAN_SOFT),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(lang, "setup_subtitle"))
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(6.0);

                        // Administrator elevation requirement notice + one-click UAC relaunch
                        let is_admin = self.setup_status.is_elevated;
                        Frame::NONE
                            .fill(if is_admin {
                                Color32::from_rgba_unmultiplied(34, 197, 94, 20)
                            } else {
                                Color32::from_rgba_unmultiplied(245, 158, 11, 28)
                            })
                            .stroke(Stroke::new(
                                1.0,
                                if is_admin {
                                    Color32::from_rgba_unmultiplied(34, 197, 94, 85)
                                } else {
                                    Color32::from_rgba_unmultiplied(245, 158, 11, 130)
                                },
                            ))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(modal_w - 22.0);
                                ui.horizontal(|ui| {
                                    icon_pill_badge(
                                        ui,
                                        if is_admin {
                                            VectorIcon::Check
                                        } else {
                                            VectorIcon::Warn
                                        },
                                        tr(
                                            lang,
                                            if is_admin {
                                                "setup_admin_ok"
                                            } else {
                                                "setup_admin_no"
                                            },
                                        ),
                                        if is_admin { EMERALD_SOFT } else { WARN_SOFT },
                                        SURFACE_DEEP,
                                        BORDER_SUBTLE,
                                    );
                                    if !is_admin {
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if styled_icon_button(
                                                    ui,
                                                    Some(VectorIcon::Power),
                                                    tr(lang, "setup_btn_relaunch_admin"),
                                                    BtnStyle::PrimaryGradient,
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    let arg = if self.setup_uninstall_focus {
                                                        "--uninstall"
                                                    } else {
                                                        "--settings"
                                                    };
                                                    if relaunch_as_admin(arg) {
                                                        ctx.send_viewport_cmd(
                                                            egui::ViewportCommand::Close,
                                                        );
                                                    }
                                                }
                                            },
                                        );
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr(lang, "setup_admin_note"))
                                        .size(11.5)
                                        .color(if is_admin { TEXT_MUTED } else { WARN_SOFT }),
                                );
                            });

                        ui.add_space(8.0);

                        // Live status badges
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            let is_inst = self.setup_status.daemon_installed
                                || self.setup_status.ui_installed;
                            if is_inst {
                                icon_pill_badge(
                                    ui,
                                    VectorIcon::Check,
                                    tr(lang, "setup_status_installed"),
                                    EMERALD_SOFT,
                                    Color32::from_rgba_unmultiplied(34, 197, 94, 28),
                                    Color32::from_rgba_unmultiplied(34, 197, 94, 90),
                                );
                            } else {
                                pill_badge(
                                    ui,
                                    tr(lang, "setup_status_portable"),
                                    WARN_SOFT,
                                    Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                                    Color32::from_rgba_unmultiplied(245, 158, 11, 90),
                                );
                            }

                            let st_on = self.setup_status.startup_task_enabled;
                            let startup_btn = egui::Button::new(
                                RichText::new(tr(
                                    lang,
                                    if st_on {
                                        "setup_startup_on"
                                    } else {
                                        "setup_startup_off"
                                    },
                                ))
                                .size(11.5)
                                .strong()
                                .color(if st_on { CYAN_SOFT } else { TEXT_MUTED }),
                            )
                            .fill(SURFACE_ELEVATED)
                            .stroke(Stroke::new(
                                1.0,
                                if st_on { CYAN } else { BORDER_SUBTLE },
                            ))
                            .corner_radius(CornerRadius::same(255));
                            if ui.add_enabled(!self.setup_busy, startup_btn).clicked() {
                                self.setup_busy = true;
                                self.worker.send(ApiCommand::SetStartupTask {
                                    target_dir: self.setup_status.target_dir.clone(),
                                    enable: !st_on,
                                });
                            }

                            let reg_ok = self.setup_status.uninstall_reg_present;
                            pill_badge(
                                ui,
                                tr(lang, if reg_ok { "setup_reg_ok" } else { "setup_reg_no" }),
                                if reg_ok { VIOLET_SOFT } else { TEXT_MUTED },
                                SURFACE_ELEVATED,
                                BORDER_SUBTLE,
                            );
                        });

                        // Driver, Shortcut & Source Binary Readiness summary
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            let fmt_flag = |name: &str, ok: bool| {
                                format!("{name}: {}", if ok { "OK" } else { "—" })
                            };
                            for (lbl, ok) in [
                                ("Daemon Bin", self.setup_status.source_daemon_exe.is_some()),
                                ("UI Bin", self.setup_status.source_ui_exe.is_some()),
                                ("Start Menu", self.setup_status.start_menu_shortcut),
                                ("Desktop", self.setup_status.desktop_shortcut),
                                ("PawnIO", self.setup_status.pawnio_dll),
                                ("Intel I801", self.setup_status.pawnio_intel),
                                ("AMD PIIX4", self.setup_status.pawnio_amd),
                                ("NVAPI", self.setup_status.nvapi_dll),
                            ] {
                                pill_badge(
                                    ui,
                                    &fmt_flag(lbl, ok),
                                    if ok { EMERALD_SOFT } else { TEXT_MUTED },
                                    SURFACE_DEEP,
                                    BORDER_SUBTLE,
                                );
                            }
                        });

                        ui.add_space(8.0);

        // Target directory selection
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "setup_dir_lbl"))
                                    .size(12.0)
                                    .strong(),
                            );
                            if ui.small_button(tr(lang, "setup_user_dir")).clicked() {
                                let d = default_install_dir(false);
                                self.setup_dir_input = d.display().to_string();
                                self.setup_plan.target_dir = d.clone();
                                self.worker.send(ApiCommand::ProbeSetup(d));
                            }
                            if ui.small_button(tr(lang, "setup_sys_dir")).clicked() {
                                let d = default_install_dir(true);
                                self.setup_dir_input = d.display().to_string();
                                self.setup_plan.target_dir = d.clone();
                                self.worker.send(ApiCommand::ProbeSetup(d));
                            }
                            if styled_icon_button(
                                ui,
                                Some(VectorIcon::Folder),
                                tr(lang, "btn_browse"),
                                BtnStyle::Ghost,
                                !self.setup_busy,
                            )
                            .clicked()
                            {
                                self.worker.send(ApiCommand::BrowseFolder(
                                    tr(lang, "setup_dir_lbl").to_string(),
                                ));
                            }
                        });

                        let dir_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.setup_dir_input)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace),
                        );
                        if dir_resp.changed() {
                            self.setup_plan.target_dir =
                                PathBuf::from(self.setup_dir_input.trim());
                        }
                        if dir_resp.lost_focus() {
                            self.worker
                                .send(ApiCommand::ProbeSetup(self.setup_plan.target_dir.clone()));
                        }

                        ui.add_space(6.0);
                        Frame::NONE
                            .fill(SURFACE_DEEP)
                            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(modal_w - 22.0);
                                ui.checkbox(
                                    &mut self.setup_plan.enable_startup,
                                    tr(lang, "setup_opt_startup"),
                                );
                                ui.checkbox(
                                    &mut self.setup_plan.create_start_menu,
                                    tr(lang, "setup_opt_startmenu"),
                                );
                                ui.checkbox(
                                    &mut self.setup_plan.create_desktop_shortcut,
                                    tr(lang, "setup_opt_desktop"),
                                );
                                ui.checkbox(
                                    &mut self.setup_plan.fix_conflicts,
                                    tr(lang, "setup_opt_conflicts"),
                                );
                                ui.separator();
                                ui.checkbox(
                                    &mut self.setup_keep_cfg,
                                    tr(lang, "setup_opt_keep_cfg"),
                                );
                            });

                        if let Some((ok, ref m)) = self.setup_msg {
                            ui.add_space(6.0);
                            icon_pill_badge(
                                ui,
                                if ok {
                                    VectorIcon::Check
                                } else {
                                    VectorIcon::Warn
                                },
                                m,
                                if ok { EMERALD_SOFT } else { WARN_SOFT },
                                SURFACE_DEEP,
                                if ok {
                                    Color32::from_rgba_unmultiplied(34, 197, 94, 90)
                                } else {
                                    Color32::from_rgba_unmultiplied(245, 158, 11, 100)
                                },
                            );
                        }

                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            if styled_icon_button(
                                ui,
                                Some(VectorIcon::Setup),
                                tr(lang, "setup_btn_install"),
                                if self.setup_uninstall_focus {
                                    BtnStyle::Ghost
                                } else {
                                    BtnStyle::PrimaryGradient
                                },
                                !self.setup_busy,
                            )
                            .clicked()
                            {
                                self.setup_busy = true;
                                self.setup_msg = None;
                                self.setup_plan.target_dir =
                                    PathBuf::from(self.setup_dir_input.trim());
                                self.worker
                                    .send(ApiCommand::RunInstall(self.setup_plan.clone()));
                            }

                            if styled_icon_button(
                                ui,
                                None,
                                tr(lang, "setup_btn_fix_conflicts"),
                                BtnStyle::Ghost,
                                !self.setup_busy,
                            )
                            .clicked()
                            {
                                self.setup_busy = true;
                                self.setup_msg = None;
                                self.worker.send(ApiCommand::StopVendorConflicts(
                                    self.setup_plan.target_dir.clone(),
                                ));
                            }

                            if styled_icon_button(
                                ui,
                                None,
                                tr(lang, "setup_btn_uninstall"),
                                BtnStyle::Danger,
                                !self.setup_busy,
                            )
                            .clicked()
                            {
                                self.setup_busy = true;
                                self.setup_msg = None;
                                let target_dir = PathBuf::from(self.setup_dir_input.trim());
                                self.worker.send(ApiCommand::RunUninstall(UninstallPlan {
                                    target_dir,
                                    keep_user_config: self.setup_keep_cfg,
                                }));
                            }

                            if ui.button(tr(lang, "setup_btn_close")).clicked() {
                                self.show_setup_modal = false;
                            }
                        });
                    });
            });
    }

    fn draw_sidebar(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let dev_count = self.status.as_ref().map(|s| s.devices.len()).unwrap_or(0);
        let has_update = self.update_info.as_ref().is_some_and(|u| u.update_available);
        let master_on = self.status.as_ref().map(|s| s.master_power).unwrap_or(false);

        Frame::NONE
            .fill(SURFACE_DEEP)
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_width(206.0);
                ui.set_max_width(206.0);
                ui.set_min_height(ui.available_height());

                // Full-box lightbulb-cat logo + large bold rgb4all brand title
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let (box_rect, _) = ui.allocate_exact_size(Vec2::splat(68.0), Sense::hover());
                    ui.painter().rect(
                        box_rect,
                        CornerRadius::same(14),
                        SURFACE_ELEVATED,
                        Stroke::new(1.2, BORDER_HI),
                        egui::StrokeKind::Inside,
                    );
                    if let Some(ref tex) = self.logo_tex {
                        ui.painter().image(
                            tex.id(),
                            box_rect.shrink(4.0),
                            Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        paint_brand_title_sized(ui, 27.0);
                        let (dot_col, txt) = if self.daemon_online {
                            (EMERALD, tr(lang, "daemon_online"))
                        } else {
                            (DANGER, tr(lang, "daemon_offline"))
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter().circle_filled(dr.center(), 3.6, dot_col);
                            ui.label(RichText::new(txt).size(11.0).color(if self.daemon_online { EMERALD_SOFT } else { WARN_SOFT }));
                        });
                        if !self.daemon_online
                            && ui
                                .small_button(tr(lang, "btn_start_daemon"))
                                .clicked()
                        {
                            self.worker.send(ApiCommand::StartLocalDaemon);
                        }
                    });
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let p_lbl = if master_on {
                        tr(lang, "power_on")
                    } else {
                        tr(lang, "power_off")
                    };
                    let p_style = if master_on {
                        BtnStyle::PrimaryGradient
                    } else {
                        BtnStyle::Ghost
                    };
                    if styled_icon_button(ui, Some(VectorIcon::Power), p_lbl, p_style, true)
                        .on_hover_text(if matches!(lang, Lang::Tr) {
                            "Tüm RGB cihazları açar veya kapatır."
                        } else {
                            "Toggle RGB power ON or OFF across all devices."
                        })
                        .clicked()
                    {
                        self.worker.send(ApiCommand::SetPower(!master_on));
                    }
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(8.0);

                let bat_installed = self
                    .battery_snap
                    .as_ref()
                    .map(|b| b.config.installed)
                    .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.battery_installed));
                let fan_installed = self
                    .fan_snap
                    .as_ref()
                    .map(|f| f.config.installed)
                    .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.fan_installed));
                let ha_installed = self
                    .ha_snap
                    .as_ref()
                    .map(|h| h.config.installed)
                    .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.ha_installed));

                #[allow(clippy::type_complexity)]
                let tabs: [(NavTab, VectorIcon, &str, Option<&str>, Option<String>); 6] = [
                    (NavTab::Dashboard, VectorIcon::Dashboard, tr(lang, "nav_dashboard"), None, None),
                    (
                        NavTab::Devices,
                        VectorIcon::Devices,
                        tr(lang, "nav_devices"),
                        None,
                        if dev_count > 0 { Some(format!("{dev_count}")) } else { None },
                    ),
                    (
                        NavTab::Battery,
                        VectorIcon::Battery,
                        tr(lang, "nav_battery"),
                        if !bat_installed { Some(tr(lang, "plugin_needs_install")) } else { None },
                        None,
                    ),
                    (
                        NavTab::Fan,
                        VectorIcon::Fan,
                        tr(lang, "nav_fan"),
                        if !fan_installed { Some(tr(lang, "plugin_needs_install")) } else { None },
                        None,
                    ),
                    (
                        NavTab::HomeAssistant,
                        VectorIcon::Home,
                        tr(lang, "nav_ha"),
                        if !ha_installed { Some(tr(lang, "plugin_needs_install")) } else { None },
                        None,
                    ),
                    (
                        NavTab::System,
                        VectorIcon::Gear,
                        tr(lang, "nav_system"),
                        None,
                        if has_update { Some("!".to_string()) } else { None },
                    ),
                ];

                for (tab, icon, label, sub_warn, badge) in tabs {
                    let active = self.active_tab == tab;
                    let bg = if active {
                        Color32::from_rgba_unmultiplied(0, 180, 255, 38)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let border = if active {
                        Color32::from_rgba_unmultiplied(0, 180, 255, 115)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let fg = if active { CYAN_SOFT } else { TEXT_PRIMARY };
                    let row_h = if sub_warn.is_some() { 44.0 } else { 34.0 };
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
                    let bg_draw = if !active && resp.hovered() {
                        Color32::from_rgba_unmultiplied(148, 163, 184, 24)
                    } else {
                        bg
                    };
                    ui.painter().rect(
                        rect,
                        CornerRadius::same(9),
                        bg_draw,
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );
                    paint_vector_icon(
                        ui.painter(),
                        egui::Pos2::new(rect.left() + 18.0, rect.center().y),
                        6.8,
                        icon,
                        if active { CYAN } else { TEXT_MUTED },
                    );
                    if let Some(warn_sub) = sub_warn {
                        ui.painter().text(
                            egui::Pos2::new(rect.left() + 34.0, rect.top() + 14.0),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(12.5),
                            fg,
                        );
                        ui.painter().text(
                            egui::Pos2::new(rect.left() + 34.0, rect.top() + 30.0),
                            egui::Align2::LEFT_CENTER,
                            warn_sub,
                            egui::FontId::proportional(10.0),
                            WARN_SOFT,
                        );
                    } else {
                        ui.painter().text(
                            egui::Pos2::new(rect.left() + 34.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(12.5),
                            fg,
                        );
                    }
                    if let Some(btxt) = badge {
                        let bcol = if btxt == "!" { WARN_SOFT } else { CYAN_SOFT };
                        let bpos = egui::Pos2::new(rect.right() - 18.0, rect.center().y);
                        ui.painter().circle_filled(
                            bpos,
                            9.0,
                            Color32::from_rgba_unmultiplied(bcol.r(), bcol.g(), bcol.b(), 36),
                        );
                        ui.painter().text(
                            bpos,
                            egui::Align2::CENTER_CENTER,
                            btxt,
                            egui::FontId::proportional(10.5),
                            bcol,
                        );
                    }
                    if resp.clicked() {
                        self.active_tab = tab;
                        if tab == NavTab::Battery {
                            self.worker.send(ApiCommand::FetchBattery);
                        } else if tab == NavTab::Fan {
                            self.worker.send(ApiCommand::FetchFan);
                        } else if tab == NavTab::HomeAssistant {
                            self.worker.send(ApiCommand::FetchHa);
                        } else if tab == NavTab::System {
                            self.worker.send(ApiCommand::ProbeSetup(self.setup_plan.target_dir.clone()));
                            self.worker.send(ApiCommand::FetchBattery);
                            self.worker.send(ApiCommand::FetchFan);
                        }
                    }
                    ui.add_space(4.0);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if github_icon_button(ui, "GitHub — https://github.com/Ohannesburger").clicked() {
                            open_external_url("https://github.com/Ohannesburger");
                        }
                        for (lbl, target) in [("EN", Lang::En), ("TR", Lang::Tr)] {
                            let active = self.lang == target;
                            let btn = egui::Button::new(
                                RichText::new(lbl).size(10.5).strong().color(if active {
                                    Color32::from_rgb(5, 17, 29)
                                } else {
                                    TEXT_MUTED
                                }),
                            )
                            .fill(if active { CYAN } else { SURFACE_ELEVATED })
                            .corner_radius(CornerRadius::same(255))
                            .min_size(Vec2::new(34.0, 22.0));
                            if ui.add(btn).clicked() && !active {
                                self.set_lang(target);
                            }
                        }
                    });
                    ui.label(
                        RichText::new(format!("rgb4all {UI_VERSION}, x64"))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    ui.separator();
                });
            });
    }

    fn draw_compact_nav(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let bat_installed = self
            .battery_snap
            .as_ref()
            .map(|b| b.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.battery_installed));
        let fan_installed = self
            .fan_snap
            .as_ref()
            .map(|f| f.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.fan_installed));
        let bat_lbl = if bat_installed {
            tr(lang, "nav_battery").to_string()
        } else {
            format!("{} {}", tr(lang, "nav_battery"), tr(lang, "plugin_needs_install"))
        };
        let fan_lbl = if fan_installed {
            tr(lang, "nav_fan").to_string()
        } else {
            format!("{} {}", tr(lang, "nav_fan"), tr(lang, "plugin_needs_install"))
        };

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (tab, label) in [
                (NavTab::Dashboard, tr(lang, "nav_dashboard").to_string()),
                (NavTab::Devices, tr(lang, "nav_devices").to_string()),
                (NavTab::Battery, bat_lbl),
                (NavTab::Fan, fan_lbl),
                (NavTab::HomeAssistant, tr(lang, "nav_ha").to_string()),
                (NavTab::System, tr(lang, "nav_system").to_string()),
            ] {
                let active = self.active_tab == tab;
                let btn = egui::Button::new(
                    RichText::new(label).size(12.0).strong().color(if active {
                        Color32::from_rgb(5, 17, 29)
                    } else {
                        TEXT_PRIMARY
                    }),
                )
                .fill(if active { CYAN } else { SURFACE_ELEVATED })
                .corner_radius(CornerRadius::same(255));
                if ui.add(btn).clicked() {
                    self.active_tab = tab;
                    if tab == NavTab::Battery {
                        self.worker.send(ApiCommand::FetchBattery);
                    } else if tab == NavTab::Fan {
                        self.worker.send(ApiCommand::FetchFan);
                    } else if tab == NavTab::HomeAssistant {
                        self.worker.send(ApiCommand::FetchHa);
                    } else if tab == NavTab::System {
                        self.worker
                            .send(ApiCommand::ProbeSetup(self.setup_plan.target_dir.clone()));
                        self.worker.send(ApiCommand::FetchBattery);
                        self.worker.send(ApiCommand::FetchFan);
                    }
                }
            }
        });
    }

    fn draw_all_done_view(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let lang = self.lang;
        paint_ambient_background(ui.painter(), ui.max_rect());

        ui.vertical_centered(|ui| {
            ui.add_space(if self.done_show_details { 10.0 } else { 22.0 });
            let (circle_rect, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
            ui.painter().circle_filled(circle_rect.center(), 22.0, EMERALD);
            paint_vector_icon(
                ui.painter(),
                circle_rect.center(),
                10.5,
                VectorIcon::Check,
                Color32::from_rgb(10, 24, 15),
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(tr(lang, "done_title"))
                    .size(21.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(3.0);
            let sub = if lang == Lang::Tr {
                format!("rgb4all {} kuruldu.", self.done_version)
            } else {
                format!("rgb4all {} is installed.", self.done_version)
            };
            ui.label(RichText::new(sub).size(12.5).color(TEXT_MUTED));
        });

        if self.done_show_details {
            ui.add_space(10.0);
            let box_w = (ui.available_width() - 24.0).clamp(280.0, 440.0);
            ui.vertical_centered(|ui| {
                Frame::NONE
                    .fill(SURFACE_DEEP)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_width(box_w);
                        ui.set_max_width(box_w);
                        ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
                            if self.setup_log_lines.is_empty() {
                                ui.label(
                                    RichText::new("Verified installation files and registry entries.")
                                        .monospace()
                                        .size(11.5)
                                        .color(EMERALD_SOFT),
                                );
                            } else {
                                for (ok, line) in &self.setup_log_lines {
                                    ui.label(
                                        RichText::new(line)
                                            .monospace()
                                            .size(11.5)
                                            .color(if *ok { EMERALD_SOFT } else { TEXT_MUTED }),
                                    );
                                }
                            }
                        });
                    });
            });
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                let toggle_lbl = tr(
                    lang,
                    if self.done_show_details {
                        "done_hide_details"
                    } else {
                        "done_show_details"
                    },
                );
                if ui
                    .add(
                        egui::Button::new(RichText::new(toggle_lbl).size(12.5).color(CYAN_SOFT))
                            .frame(false),
                    )
                    .clicked()
                {
                    self.done_show_details = !self.done_show_details;
                }
                ui.add_space(10.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(tr(lang, "done_open_log"))
                                .size(12.5)
                                .color(CYAN_SOFT),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    open_install_log(&self.done_log_dir);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(18.0);
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "done_open_app"),
                        BtnStyle::PrimaryGradient,
                        true,
                    )
                    .clicked()
                    {
                        self.show_all_done = false;
                        self.active_tab = NavTab::Dashboard;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(Vec2::new(720.0, 560.0)));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(1240.0, 860.0)));
                        self.worker.send(ApiCommand::FetchStatus);
                    }
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "setup_btn_close"),
                        BtnStyle::Ghost,
                        true,
                    )
                    .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }

    fn draw_system_and_updates_page(&mut self, ui: &mut Ui, _ctx: &egui::Context) {
        let lang = self.lang;
        // 1. Background Daemon & Default Interface Card
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "daemon_card_title"))
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                if self.daemon_online {
                    let dver = self
                        .status
                        .as_ref()
                        .map(|s| s.version.as_str())
                        .unwrap_or(UI_VERSION);
                    icon_pill_badge(
                        ui,
                        VectorIcon::Check,
                        &format!("{} ({dver} · {})", tr(lang, "daemon_online"), self.settings.daemon_url),
                        EMERALD_SOFT,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 85),
                    );
                } else {
                    icon_pill_badge(
                        ui,
                        VectorIcon::Warn,
                        tr(lang, "daemon_offline"),
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 115),
                    );
                    if styled_icon_button(
                        ui,
                        Some(VectorIcon::Power),
                        tr(lang, "btn_start_daemon"),
                        BtnStyle::PrimaryGradient,
                        true,
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::StartLocalDaemon);
                    }
                }
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Folder),
                    "User Hardware Report",
                    BtnStyle::SubtleCyan,
                    true,
                )
                .on_hover_text(if matches!(lang, Lang::Tr) {
                    "Anonim donanım raporu (PII içermez) oluşturup kurulum klasörüne 'User Hardware Report.json' olarak kaydeder."
                } else {
                    "Writes an anonymized hardware diagnostic report (zero PII) as 'User Hardware Report.json' inside the install directory."
                })
                .clicked()
                {
                    self.hw_report_status = Some((
                        true,
                        if matches!(lang, Lang::Tr) {
                            "Oluşturuluyor...".into()
                        } else {
                            "Generating...".into()
                        },
                    ));
                    self.worker.send(ApiCommand::GenerateHardwareReport);
                }
            });
            if let Some((ok, ref msg)) = self.hw_report_status {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(msg).size(11.0).color(if ok {
                        EMERALD_SOFT
                    } else {
                        Color32::from_rgb(248, 113, 113)
                    }),
                );
            }
            ui.add_space(6.0);
            let mut win_startup = self.setup_status.startup_task_enabled;
            if draw_auto_row(
                ui,
                &mut win_startup,
                tr(lang, "chk_start_with_windows"),
                tr(lang, "desc_start_with_windows"),
                lang,
                !self.setup_busy,
            ) {
                self.setup_status.startup_task_enabled = win_startup;
                self.setup_busy = true;
                self.worker.send(ApiCommand::SetStartupTask {
                    target_dir: self.setup_status.target_dir.clone(),
                    enable: win_startup,
                });
            }
            ui.add_space(6.0);
            if draw_auto_row(
                ui,
                &mut self.settings.auto_start_on_launch,
                tr(lang, "chk_auto_start_daemon"),
                tr(lang, "desc_auto_start_daemon"),
                lang,
                true,
            ) {
                self.settings.save();
                if self.settings.auto_start_on_launch && !self.daemon_online {
                    self.worker.send(ApiCommand::StartLocalDaemon);
                }
            }
            ui.add_space(6.0);
            let mut always_admin = self.run_as_admin_compat;
            if draw_auto_row(
                ui,
                &mut always_admin,
                if lang == Lang::Tr {
                    "Her Zaman Yönetici Çalıştır (PawnIO için gerekli)"
                } else {
                    "Always Run as Administrator (Required for PawnIO)"
                },
                if lang == Lang::Tr {
                    "PawnIO (Corsair/AMD SMBus RAM RGB ve anakart Super I/O fan/CPU telemetrisi) için gereklidir."
                } else {
                    "Required for PawnIO (Corsair/AMD SMBus RAM RGB & motherboard Super I/O fan/CPU telemetry)."
                },
                lang,
                true,
            ) {
                match rgb_core::win_os::set_run_as_admin_compat(always_admin) {
                    Ok(()) => {
                        self.run_as_admin_compat = always_admin;
                    }
                    Err(e) => {
                        self.setup_msg = Some((false, e.to_string()));
                    }
                }
            }
            if !self.setup_status.is_elevated {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        Some(VectorIcon::Power),
                        if lang == Lang::Tr {
                            "Yönetici Olarak Yeniden Başlat"
                        } else {
                            "Relaunch as Admin"
                        },
                        BtnStyle::SubtleCyan,
                        true,
                    )
                    .clicked()
                    {
                        if let Err(e) = rgb_core::win_os::relaunch_elevated() {
                            self.setup_msg = Some((false, e.to_string()));
                        } else {
                            std::process::exit(0);
                        }
                    }
                });
            }
            ui.add_space(8.0);
            let current_mode = self
                .status
                .as_ref()
                .map(|s| s.preferred_ui)
                .unwrap_or(UiMode::Windows);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new(tr(lang, "settings_lbl_uimode")).size(12.0).strong());
                for (lbl_key, target) in [
                    ("settings_use_win_ui", UiMode::Windows),
                    ("settings_use_modern_ui", UiMode::Modern),
                    ("settings_use_web_ui", UiMode::Web),
                ] {
                    let active = current_mode == target;
                    let btn = egui::Button::new(
                        RichText::new(tr(lang, lbl_key)).size(11.5).strong().color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() && !active {
                        self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                            preferred_ui: Some(target),
                            ..Default::default()
                        }));
                    }
                }
                if current_mode != UiMode::Windows {
                    let restart_lbl = if lang == Lang::Tr {
                        "Uygulamak için Yeniden Başlat"
                    } else {
                        "Restart to Apply"
                    };
                    if styled_icon_button(ui, Some(VectorIcon::Refresh { spin_angle: 0 }), restart_lbl, BtnStyle::SubtleCyan, true).clicked() {
                        self.flush_window_bounds();
                        if current_mode == UiMode::Web {
                            let _ = rgb_core::win_os::open_external_url(&self.settings.daemon_url);
                            std::process::exit(0);
                        } else if let Ok(exe) = std::env::current_exe() {
                            let mut cmd = std::process::Command::new(exe);
                            if current_mode == UiMode::Modern {
                                cmd.arg("--modern-ui");
                            }
                            let _ = cmd.spawn();
                            std::process::exit(0);
                        }
                    }
                }
            });
            ui.label(RichText::new(tr(lang, "settings_uimode_hint")).size(11.0).color(TEXT_MUTED));
            ui.add_space(6.0);
            let current_tray = self
                .status
                .as_ref()
                .map(|s| s.tray_icon_style)
                .unwrap_or(rgb_core::TrayIconStyle::MonoWhite);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new(tr(lang, "settings_lbl_tray_icon")).size(12.0).strong());
                for (lbl_key, target) in [
                    ("tray_style_white", rgb_core::TrayIconStyle::MonoWhite),
                    ("tray_style_cyan", rgb_core::TrayIconStyle::MonoCyan),
                    ("tray_style_color", rgb_core::TrayIconStyle::ColorMascot),
                ] {
                    let active = current_tray == target;
                    let btn = egui::Button::new(
                        RichText::new(tr(lang, lbl_key)).size(11.5).strong().color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() && !active {
                        self.worker.send(ApiCommand::UpdateAutomation(AutomationPatch {
                            tray_icon_style: Some(target),
                            ..Default::default()
                        }));
                    }
                }
            });
            ui.label(RichText::new(tr(lang, "setup_ram_note")).size(11.0).color(TEXT_MUTED));
        });

        // 2. Software Updates Card
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "updates_card_title"))
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(tr(lang, "updates_card_desc"))
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                pill_badge(ui, UI_VERSION, CYAN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                if let Some(ref info) = self.update_info {
                    if info.update_available {
                        icon_pill_badge(
                            ui,
                            VectorIcon::Warn,
                            &format!("{} ({})", tr(lang, "update_available"), info.latest_version),
                            WARN_SOFT,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                            Color32::from_rgba_unmultiplied(245, 158, 11, 115),
                        );
                        let upd_lbl = if self.update_applying {
                            tr(lang, "updating")
                        } else {
                            tr(lang, "update_now")
                        };
                        if styled_icon_button(
                            ui,
                            None,
                            upd_lbl,
                            BtnStyle::PrimaryGradient,
                            self.daemon_online && !self.update_applying,
                        )
                        .clicked()
                        {
                            self.update_applying = true;
                            self.worker.send(ApiCommand::ApplyUpdate {
                                include_beta: self.settings.include_beta_releases,
                                force_stable: false,
                            });
                        }
                        if let Some(ref msi_url) = info.msi_url {
                            if styled_icon_button(
                                ui,
                                Some(VectorIcon::Setup),
                                tr(lang, "updates_download_msi"),
                                BtnStyle::Ghost,
                                true,
                            )
                            .clicked()
                            {
                                open_external_url(msi_url);
                            }
                        }
                    } else if info.is_beta_ahead_of_stable {
                        icon_pill_badge(
                            ui,
                            VectorIcon::Warn,
                            &format!(
                                "Beta {} > Stable {}",
                                info.current_version, info.latest_version
                            ),
                            WARN_SOFT,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                            Color32::from_rgba_unmultiplied(245, 158, 11, 115),
                        );
                        if styled_icon_button(
                            ui,
                            None,
                            if lang == Lang::Tr {
                                "Kararlı Sürüme Geç"
                            } else {
                                "Switch to Stable"
                            },
                            BtnStyle::Ghost,
                            self.daemon_online && !self.update_applying,
                        )
                        .clicked()
                        {
                            self.update_applying = true;
                            self.worker.send(ApiCommand::ApplyUpdate {
                                include_beta: false,
                                force_stable: true,
                            });
                        }
                    } else {
                        icon_pill_badge(
                            ui,
                            VectorIcon::Check,
                            &format!("{} ({})", tr(lang, "up_to_date"), info.latest_version),
                            EMERALD_SOFT,
                            Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                            Color32::from_rgba_unmultiplied(34, 197, 94, 80),
                        );
                    }
                }
                if styled_icon_button(
                    ui,
                    None,
                    tr(lang, "check_updates"),
                    BtnStyle::Ghost,
                    !self.update_checking,
                )
                .clicked()
                {
                    self.update_checking = true;
                    self.update_status_msg = None;
                    self.worker.send(ApiCommand::CheckUpdates {
                        include_beta: self.settings.include_beta_releases,
                    });
                }
                if ui
                    .checkbox(
                        &mut self.settings.include_beta_releases,
                        if lang == Lang::Tr {
                            "Beta sürümleri dahil et"
                        } else {
                            "Include Beta Releases"
                        },
                    )
                    .on_hover_text(if lang == Lang::Tr {
                        "İşaretlendiğinde GitHub'daki ön-sürüm (beta) güncellemelerini de kontrol eder."
                    } else {
                        "When enabled, checks GitHub pre-release (beta) builds in addition to stable releases."
                    })
                    .changed()
                {
                    self.settings.save();
                    self.update_checking = true;
                    self.update_status_msg = None;
                    self.worker.send(ApiCommand::CheckUpdates {
                        include_beta: self.settings.include_beta_releases,
                    });
                }
            });
            if self.update_applying {
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(0.65)
                        .animate(true)
                        .text(if lang == Lang::Tr {
                            "Güncelleme indiriliyor ve doğrulanıyor..."
                        } else {
                            "Downloading & verifying update..."
                        }),
                );
            }
            if let Some(ref msg) = self.update_status_msg {
                ui.add_space(4.0);
                ui.label(RichText::new(msg).size(11.5).color(WARN_SOFT));
            }
        });

        // 3. Language, Network, Startup & Conflict Guard Card
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "settings_sec_general"))
                    .size(12.0)
                    .strong()
                    .color(CYAN_SOFT),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                ui.label(RichText::new(tr(lang, "settings_lbl_lang")).size(12.0).strong());
                for (lbl, target) in [("EN — English", Lang::En), ("TR — Türkçe", Lang::Tr)] {
                    let active = self.lang == target;
                    let btn = egui::Button::new(
                        RichText::new(lbl).size(11.5).strong().color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() && !active {
                        self.set_lang(target);
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                ui.label(RichText::new(tr(lang, "settings_lbl_net")).size(12.0).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.url_input)
                        .desired_width(180.0)
                        .hint_text("http://127.0.0.1:7878"),
                );
                if ui.button(tr(lang, "btn_save")).clicked() {
                    let norm = normalize_base_url(&self.url_input);
                    self.url_input = norm.clone();
                    self.settings.daemon_url = norm.clone();
                    self.settings.save();
                    self.worker.send(ApiCommand::Configure {
                        base_url: norm,
                        token: self.settings.api_token.clone(),
                    });
                    self.worker.send(ApiCommand::FetchStatus);
                }
                if ui.button(tr(lang, "tok_btn")).clicked() {
                    self.show_token_modal = true;
                }
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 6.0);
                if styled_icon_button(
                    ui,
                    None,
                    tr(lang, "setup_btn_fix_conflicts"),
                    BtnStyle::Ghost,
                    !self.setup_busy,
                )
                .clicked()
                {
                    self.setup_busy = true;
                    self.setup_msg = None;
                    self.worker
                        .send(ApiCommand::StopVendorConflicts(self.setup_plan.target_dir.clone()));
                }
                if styled_icon_button(
                    ui,
                    None,
                    if lang == Lang::Tr {
                        "Tüm Ayarları Dışa Aktar"
                    } else {
                        "Export All Settings"
                    },
                    BtnStyle::SubtleCyan,
                    self.daemon_online,
                )
                .on_hover_text(if lang == Lang::Tr {
                    "config.toml, state.json, fan.json, battery.json ve ha.json (tokenlar gizlenerek) tek dosyaya kaydedilir."
                } else {
                    "Bundles config.toml, state.json, fan.json, battery.json and ha.json (secrets redacted) into one JSON backup."
                })
                .clicked()
                {
                    self.worker.send(ApiCommand::ExportAllSettingsFile);
                }
                if styled_icon_button(
                    ui,
                    None,
                    if lang == Lang::Tr {
                        "Ayarları İçe Aktar"
                    } else {
                        "Import Settings"
                    },
                    BtnStyle::Ghost,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.settings_import_buf.clear();
                    self.show_settings_import_modal = true;
                }
            });
            if let Some((ok, ref msg)) = self.settings_backup_status {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(msg).size(11.0).color(if ok {
                        EMERALD_SOFT
                    } else {
                        Color32::from_rgb(248, 113, 113)
                    }),
                );
            }
            if let Some((ok, ref m)) = self.setup_msg {
                ui.add_space(6.0);
                icon_pill_badge(
                    ui,
                    if ok { VectorIcon::Check } else { VectorIcon::Warn },
                    m,
                    if ok { EMERALD_SOFT } else { WARN_SOFT },
                    SURFACE_DEEP,
                    BORDER_SUBTLE,
                );
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(tr(lang, "uninstall_msi_hint"))
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        });

        // 4. Add-on Plugins Card (Battery Dashboard & Fan Control)
        let bat_installed = self
            .battery_snap
            .as_ref()
            .map(|b| b.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.battery_installed));
        let fan_installed = self
            .fan_snap
            .as_ref()
            .map(|f| f.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|s| s.plugins.fan_installed));

        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "plugins_card_title"))
                    .size(13.5)
                    .strong()
                    .color(CYAN_SOFT),
            );
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 6.0);
                ui.label(RichText::new(tr(lang, "nav_battery")).size(12.5).strong());
                pill_badge(
                    ui,
                    if bat_installed {
                        tr(lang, "plugin_installed")
                    } else {
                        tr(lang, "plugin_not_installed")
                    },
                    if bat_installed { EMERALD_SOFT } else { WARN_SOFT },
                    SURFACE_ELEVATED,
                    BORDER_SUBTLE,
                );
                if bat_installed {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "plugin_uninstall_btn"),
                        BtnStyle::Danger,
                        self.daemon_online,
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::UninstallBattery);
                    }
                } else if styled_icon_button(
                    ui,
                    Some(VectorIcon::Battery),
                    tr(lang, "plugin_install_btn"),
                    BtnStyle::PrimaryGradient,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::InstallBattery);
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 6.0);
                ui.label(RichText::new(tr(lang, "nav_fan")).size(12.5).strong());
                pill_badge(
                    ui,
                    if fan_installed {
                        tr(lang, "plugin_installed")
                    } else {
                        tr(lang, "plugin_not_installed")
                    },
                    if fan_installed { EMERALD_SOFT } else { WARN_SOFT },
                    SURFACE_ELEVATED,
                    BORDER_SUBTLE,
                );
                if fan_installed {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "plugin_uninstall_btn"),
                        BtnStyle::Danger,
                        self.daemon_online,
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::UninstallFan);
                    }
                } else if styled_icon_button(
                    ui,
                    Some(VectorIcon::Fan),
                    tr(lang, "plugin_install_btn"),
                    BtnStyle::PrimaryGradient,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::InstallFan);
                }
            });
        });

        self.draw_battery_settings_card(ui);
        self.draw_fan_settings_card(ui);

        ui.add_space(10.0);
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "trademark_disclaimer"))
                    .size(10.5)
                    .color(TEXT_MUTED),
            );
        });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        self.draw_setup_modal(ctx);
        self.draw_fan_import_modal(ctx);

        if let Some((dev_id, cid)) = self.shortcut_modal_target.clone() {
            let is_tr = matches!(self.lang, Lang::Tr);
            egui::Window::new(if is_tr {
                "Özel Kısayol Ata"
            } else {
                "Assign Custom Shortcut"
            })
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(cid_label(cid, is_tr))
                        .size(12.0)
                        .strong()
                        .color(CYAN_SOFT),
                );
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.shortcut_ctrl, "Ctrl");
                    ui.checkbox(&mut self.shortcut_alt, "Alt");
                    ui.checkbox(&mut self.shortcut_shift, "Shift");
                    ui.checkbox(&mut self.shortcut_win, "Win");
                });
                let cur_key_name = SHORTCUT_KEYS
                    .iter()
                    .find(|(vk, _)| *vk == self.shortcut_vk)
                    .map(|(_, n)| *n)
                    .unwrap_or("Key");
                ComboBox::from_id_salt("shortcut_vk_combo")
                    .selected_text(cur_key_name)
                    .show_ui(ui, |ui| {
                        for &(vk, name) in SHORTCUT_KEYS {
                            ui.selectable_value(&mut self.shortcut_vk, vk, name);
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(self.lang, "btn_save"),
                        BtnStyle::PrimaryGradient,
                        true,
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::SetButtonAction {
                            device_id: dev_id,
                            cid,
                            layer: self.shortcut_modal_layer,
                            action: rgb_core::ButtonAction::Shortcut {
                                ctrl: self.shortcut_ctrl,
                                alt: self.shortcut_alt,
                                shift: self.shortcut_shift,
                                win: self.shortcut_win,
                                vk: self.shortcut_vk,
                            },
                        });
                        self.shortcut_modal_target = None;
                    }
                    if ui.button(tr(self.lang, "btn_cancel")).clicked() {
                        self.shortcut_modal_target = None;
                    }
                });
            });
        }

        if let Some((dev_id, cid)) = self.macro_modal_target.clone() {
            let is_tr = matches!(self.lang, Lang::Tr);
            if self.macro_recording {
                let events = ctx.input(|i| i.events.clone());
                for ev in events {
                    if let egui::Event::Key { key, pressed, repeat: false, .. } = ev {
                        if let Some(vk) = egui_key_to_vk(key) {
                            let now = Instant::now();
                            let delay_ms = self
                                .macro_last_ts
                                .map(|prev| now.duration_since(prev).as_millis().min(5000) as u32)
                                .unwrap_or(0);
                            self.macro_last_ts = Some(now);
                            self.macro_steps_buf.push(rgb_core::MacroStep {
                                vk,
                                down: pressed,
                                delay_ms,
                            });
                        }
                    }
                }
            }
            egui::Window::new(if is_tr {
                "Makro Kaydedici"
            } else {
                "Macro Recorder"
            })
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(if is_tr { "Ad:" } else { "Name:" });
                    ui.add(egui::TextEdit::singleline(&mut self.macro_name_buf).desired_width(200.0));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        if self.macro_recording {
                            if is_tr { "Kaydı Durdur" } else { "Stop Recording" }
                        } else if is_tr {
                            "Kaydı Başlat"
                        } else {
                            "Start Recording"
                        },
                        if self.macro_recording {
                            BtnStyle::Danger
                        } else {
                            BtnStyle::PrimaryGradient
                        },
                        true,
                    )
                    .clicked()
                    {
                        self.macro_recording = !self.macro_recording;
                        if self.macro_recording {
                            self.macro_last_ts = Some(Instant::now());
                        }
                    }
                    if ui.button(if is_tr { "Temizle" } else { "Clear" }).clicked() {
                        self.macro_steps_buf.clear();
                    }
                });
                ui.add_space(4.0);
                ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                    if self.macro_steps_buf.is_empty() {
                        ui.label(
                            RichText::new(if is_tr {
                                "Kayıt başlatıp klavye tuşlarına basın..."
                            } else {
                                "Start recording and press keyboard keys..."
                            })
                            .size(11.0)
                            .color(TEXT_MUTED),
                        );
                    } else {
                        for st in &self.macro_steps_buf {
                            let dir = if st.down { "↓" } else { "↑" };
                            ui.label(
                                RichText::new(format!("+{}ms  VK 0x{:02X} {}", st.delay_ms, st.vk, dir))
                                    .size(10.5)
                                    .color(TEXT_PRIMARY),
                            );
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(self.lang, "btn_save"),
                        BtnStyle::PrimaryGradient,
                        !self.macro_steps_buf.is_empty(),
                    )
                    .clicked()
                    {
                        self.macro_recording = false;
                        self.worker.send(ApiCommand::SetButtonAction {
                            device_id: dev_id,
                            cid,
                            layer: self.macro_modal_layer,
                            action: rgb_core::ButtonAction::Macro {
                                name: self.macro_name_buf.trim().to_string(),
                                steps: self.macro_steps_buf.clone(),
                            },
                        });
                        self.macro_modal_target = None;
                    }
                    if ui.button(tr(self.lang, "btn_cancel")).clicked() {
                        self.macro_recording = false;
                        self.macro_modal_target = None;
                    }
                });
            });
        }

        if self.show_external_import_modal {
            let is_tr = matches!(self.lang, Lang::Tr);
            egui::Window::new(if is_tr {
                "Harici Profil / Makro İçe Aktar"
            } else {
                "Import External (Synapse / G HUB / iCUE)"
            })
            .collapsible(false)
            .resizable(true)
            .default_size(Vec2::new(480.0, 320.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Format:");
                    if pill_button(ui, "JSON", self.external_import_format == "json", None).clicked() {
                        self.external_import_format = "json".into();
                    }
                    if pill_button(ui, "Synapse XML", self.external_import_format == "xml", None).clicked() {
                        self.external_import_format = "xml".into();
                    }
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.external_import_buf)
                            .desired_width(f32::INFINITY)
                            .desired_rows(8)
                            .hint_text(r##"{"profiles":[{"name":"Neon","color":"#00FFAA","brightness":90}]}"##),
                    );
                });
                if let Some(msg) = &self.external_import_msg {
                    ui.label(RichText::new(msg).size(11.0).color(EMERALD_SOFT));
                }
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        if is_tr { "İçe Aktar" } else { "Import" },
                        BtnStyle::PrimaryGradient,
                        !self.external_import_buf.trim().is_empty(),
                    )
                    .clicked()
                    {
                        self.worker.send(ApiCommand::ImportExternal {
                            format: self.external_import_format.clone(),
                            content: self.external_import_buf.clone(),
                        });
                    }
                    if ui.button(tr(self.lang, "btn_close")).clicked() {
                        self.show_external_import_modal = false;
                    }
                });
            });
        }

        if self.show_settings_import_modal {
            let lang = self.lang;
            egui::Window::new(if lang == Lang::Tr {
                "Ayar Yedeğini İçe Aktar"
            } else {
                "Import Settings Backup"
            })
            .collapsible(false)
            .resizable(true)
            .default_size(Vec2::new(480.0, 320.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(if lang == Lang::Tr {
                        "rgb4all-settings-backup.json içeriğini yapıştırın (mevcut HA/MQTT tokenlarınız korunur)."
                    } else {
                        "Paste rgb4all-settings-backup.json contents (existing local HA/MQTT secrets are preserved)."
                    })
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.settings_import_buf)
                            .desired_width(f32::INFINITY)
                            .desired_rows(10),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "btn_import"),
                        BtnStyle::PrimaryGradient,
                        !self.settings_import_buf.trim().is_empty(),
                    )
                    .clicked()
                    {
                        self.worker
                            .send(ApiCommand::ImportAllSettingsJson(self.settings_import_buf.clone()));
                    }
                    if ui.button(tr(lang, "btn_cancel")).clicked() {
                        self.show_settings_import_modal = false;
                    }
                });
            });
        }

        if self.show_group_modal {
            let lang = self.lang;
            let pc_devices: Vec<(String, String)> = self
                .status
                .as_ref()
                .map(|s| {
                    s.devices
                        .iter()
                        .filter(|d| !d.info.zones.is_empty())
                        .map(|d| (d.info.id.clone(), d.info.name.clone()))
                        .collect()
                })
                .unwrap_or_default();
            let ha_lights: Vec<(String, String)> = self
                .ha_snap
                .as_ref()
                .filter(|h| h.config.installed)
                .map(|h| {
                    h.entities
                        .iter()
                        .filter(|e| e.domain == "light")
                        .map(|e| (e.entity_id.clone(), e.friendly_name.clone()))
                        .collect()
                })
                .unwrap_or_default();

            egui::Window::new(if lang == Lang::Tr {
                "Cihaz Grubu Oluştur"
            } else {
                "Create Device Group"
            })
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(if lang == Lang::Tr { "Grup Adı:" } else { "Group Name:" });
                    ui.add(
                        egui::TextEdit::singleline(&mut self.group_draft_name).desired_width(240.0),
                    );
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(if lang == Lang::Tr {
                        "Başka PC cihazı eklemek ister misiniz?"
                    } else {
                        "Add other PC devices?"
                    })
                    .size(11.5)
                    .strong()
                    .color(CYAN_SOFT),
                );
                for (dev_id, dev_name) in &pc_devices {
                    let mut checked = self.group_draft_pc_ids.contains(dev_id);
                    if ui.checkbox(&mut checked, dev_name).changed() {
                        if checked {
                            if !self.group_draft_pc_ids.contains(dev_id) {
                                self.group_draft_pc_ids.push(dev_id.clone());
                            }
                        } else {
                            self.group_draft_pc_ids.retain(|x| x != dev_id);
                        }
                    }
                }
                if !ha_lights.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(if lang == Lang::Tr {
                            "Home Assistant cihazı eklemek ister misiniz?"
                        } else {
                            "Add Home Assistant devices?"
                        })
                        .size(11.5)
                        .strong()
                        .color(CYAN_SOFT),
                    );
                    ScrollArea::vertical().max_height(130.0).show(ui, |ui| {
                        for (ent_id, ent_name) in &ha_lights {
                            let mut checked = self.group_draft_ha_ids.contains(ent_id);
                            if ui.checkbox(&mut checked, ent_name).changed() {
                                if checked {
                                    if !self.group_draft_ha_ids.contains(ent_id) {
                                        self.group_draft_ha_ids.push(ent_id.clone());
                                    }
                                } else {
                                    self.group_draft_ha_ids.retain(|x| x != ent_id);
                                }
                            }
                        }
                    });
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if styled_icon_button(
                        ui,
                        None,
                        tr(lang, "btn_save"),
                        BtnStyle::PrimaryGradient,
                        !self.group_draft_name.trim().is_empty()
                            && (!self.group_draft_pc_ids.is_empty()
                                || !self.group_draft_ha_ids.is_empty()),
                    )
                    .clicked()
                    {
                        self.settings.device_groups.push(crate::api::RgbDeviceGroup {
                            name: self.group_draft_name.trim().to_string(),
                            device_ids: self.group_draft_pc_ids.clone(),
                            ha_entity_ids: self.group_draft_ha_ids.clone(),
                        });
                        self.active_group_idx = Some(self.settings.device_groups.len() - 1);
                        self.settings.save();
                        self.show_group_modal = false;
                    }
                    if ui.button(tr(lang, "btn_cancel")).clicked() {
                        self.show_group_modal = false;
                    }
                });
            });
        }

        let lang = self.lang;
        if self.show_token_modal {
            egui::Window::new(tr(lang, "tok_title"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(RichText::new(tr(lang, "tok_desc")).size(12.5).color(TEXT_MUTED));
                    ui.add_space(6.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.token_input)
                            .password(true)
                            .desired_width(260.0)
                            .hint_text("Bearer / API token"),
                    );
                    ui.checkbox(&mut self.remember_token, "Save in rgb4all-ui.json");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if gradient_button(ui, tr(lang, "tok_unlock")).clicked() {
                            let tok = self.token_input.trim().to_string();
                            let tok_opt = if tok.is_empty() { None } else { Some(tok) };
                            if self.remember_token {
                                self.settings.api_token = tok_opt.clone();
                            } else {
                                self.settings.api_token = None;
                            }
                            self.settings.save();
                            self.worker.send(ApiCommand::Configure {
                                base_url: self.settings.daemon_url.clone(),
                                token: tok_opt,
                            });
                            self.worker.send(ApiCommand::FetchStatus);
                            self.show_token_modal = false;
                        }
                        if ui.button(tr(lang, "btn_cancel")).clicked() {
                            self.show_token_modal = false;
                        }
                    });
                });
        }

        if self.show_json_modal {
            egui::Window::new(tr(lang, "import_title"))
                .collapsible(false)
                .default_width(480.0)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.json_modal_buf)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace),
                        );
                    });
                    if let Some(ref m) = self.json_modal_msg {
                        ui.label(RichText::new(m).size(11.5).color(CYAN_SOFT));
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if gradient_button(ui, tr(lang, "import_apply")).clicked()
                            && self.daemon_online
                        {
                            match parse_profiles_json(&self.json_modal_buf) {
                                Ok(list) => {
                                    self.worker.send(ApiCommand::ImportProfiles(list));
                                    self.show_json_modal = false;
                                }
                                Err(e) => {
                                    self.json_modal_msg = Some(e);
                                }
                            }
                        }
                        if ui.button(tr(lang, "export_save_file")).clicked() {
                            let path = default_profiles_export_path();
                            match std::fs::write(&path, &self.json_modal_buf) {
                                Ok(()) => {
                                    self.json_modal_msg =
                                        Some(format!("Saved: {}", path.display()));
                                }
                                Err(e) => {
                                    self.json_modal_msg = Some(e.to_string());
                                }
                            }
                        }
                        if ui.button(tr(lang, "load_from_file")).clicked() {
                            let path = default_profiles_export_path();
                            match std::fs::read_to_string(&path) {
                                Ok(txt) => {
                                    self.json_modal_buf = txt;
                                    self.json_modal_msg =
                                        Some(format!("Loaded: {}", path.display()));
                                }
                                Err(e) => {
                                    self.json_modal_msg = Some(e.to_string());
                                }
                            }
                        }
                        if ui.button(tr(lang, "btn_cancel")).clicked() {
                            self.show_json_modal = false;
                        }
                    });
                });
        }
    }
}

impl eframe::App for RgbUiApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame_ts).as_secs_f32().clamp(0.001, 0.1);
        self.last_frame_ts = now;
        let t_sec = (now - self.start_ts).as_secs_f32();

        self.drain_events();

        // Global Ctrl+V clipboard fallback (since eframe is built with default-features = false)
        let (has_nonempty_paste, ctrl_v_pressed) = ui.ctx().input(|i| {
            let has_paste = i
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Paste(s) if !s.is_empty()));
            let cv = i.key_pressed(egui::Key::V) && (i.modifiers.ctrl || i.modifiers.command);
            (has_paste, cv)
        });
        if ctrl_v_pressed && !has_nonempty_paste {
            if let Some(clip) = rgb_core::win_os::read_clipboard_text() {
                ui.ctx().input_mut(|i| {
                    i.events
                        .retain(|e| !matches!(e, egui::Event::Paste(s) if s.is_empty()));
                    i.events.push(egui::Event::Paste(clip));
                });
            }
        }

        if now.duration_since(self.last_poll) >= Duration::from_millis(1200) {
            self.last_poll = now;
            self.worker.send(ApiCommand::FetchStatus);
            if self.active_tab == NavTab::Battery {
                self.worker.send(ApiCommand::FetchBattery);
            } else if self.active_tab == NavTab::Fan {
                self.worker.send(ApiCommand::FetchFan);
            }
        }

        if self.has_active_animations() {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        } else {
            ui.ctx().request_repaint_after(Duration::from_millis(1000));
        }

        if self.show_all_done {
            let ctx = ui.ctx().clone();
            egui::CentralPanel::default()
                .frame(
                    Frame::NONE
                        .fill(BG_BASE)
                        .stroke(Stroke::new(1.0, BORDER_HI))
                        .inner_margin(Margin::same(16)),
                )
                .show(ui, |ui| {
                    handle_frameless_resize(&ctx, ui);
                    ui.horizontal(|ui| {
                        let drag_r = egui::Rect::from_min_size(
                            ui.min_rect().min,
                            Vec2::new((ui.available_width() - 110.0).max(80.0), 26.0),
                        );
                        let dr = ui.interact(drag_r, ui.scope_id().with("done_drag"), Sense::drag());
                        if dr.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            draw_window_titlebar_controls(ui, &ctx);
                        });
                    });
                    self.draw_all_done_view(ui, &ctx);
                });
            return;
        }

        let total_w = ui.available_width();
        let use_sidebar = total_w >= 860.0 && !self.sidebar_collapsed;
        let sidebar_w = 236.0;

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG_BASE).stroke(Stroke::new(1.0, BORDER_HI)))
            .show(ui, |ui| {
                let outer_ctx = ui.ctx().clone();
                handle_frameless_resize(&outer_ctx, ui);
                paint_ambient_background(ui.painter(), ui.max_rect());
                let outer_h = ui.available_height();

                let draw_content = |ui: &mut Ui, this: &mut Self| {
                    let lang = this.lang;
                    // Compact integrated frameless title strip: brand + live status + temps + power + window controls
                    let title_h = 38.0;
                    let win_w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.set_min_height(title_h);
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let (hrect, hresp) = ui.allocate_exact_size(Vec2::new(28.0, 26.0), Sense::click());
                        paint_vector_icon(
                            ui.painter(),
                            hrect.center(),
                            7.2,
                            VectorIcon::Menu,
                            if hresp.hovered() { CYAN_SOFT } else { TEXT_MUTED },
                        );
                        if hresp
                            .on_hover_text(if matches!(lang, Lang::Tr) {
                                "Sol kenar çubuğunu aç/kapat"
                            } else {
                                "Toggle sidebar navigation"
                            })
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            this.sidebar_collapsed = !this.sidebar_collapsed;
                        }
                        if !use_sidebar {
                            if let Some(ref tex) = this.logo_tex {
                                ui.image((tex.id(), Vec2::splat(22.0)));
                            }
                            paint_brand_title_sized(ui, 16.5);
                            if win_w >= 720.0 {
                                if this.daemon_online {
                                    icon_pill_badge(
                                        ui,
                                        VectorIcon::Check,
                                        tr(lang, "daemon_online"),
                                        EMERALD_SOFT,
                                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                                        Color32::from_rgba_unmultiplied(34, 197, 94, 80),
                                    );
                                } else {
                                    icon_pill_badge(
                                        ui,
                                        VectorIcon::Warn,
                                        tr(lang, "daemon_offline"),
                                        WARN_SOFT,
                                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                                        Color32::from_rgba_unmultiplied(245, 158, 11, 95),
                                    );
                                }
                                this.draw_topbar_pills(ui);
                            }
                        } else {
                            let page_title = match this.active_tab {
                                NavTab::Dashboard => tr(lang, "nav_dashboard"),
                                NavTab::Battery => tr(lang, "nav_battery"),
                                NavTab::Fan => tr(lang, "nav_fan"),
                                NavTab::HomeAssistant => tr(lang, "nav_ha"),
                                NavTab::Devices => tr(lang, "nav_devices"),
                                NavTab::Profiles => tr(lang, "nav_profiles"),
                                NavTab::Automation => tr(lang, "nav_automation"),
                                NavTab::System => tr(lang, "nav_system"),
                            };
                            ui.label(RichText::new(page_title).size(12.5).color(TEXT_MUTED));
                            if win_w >= 680.0 {
                                this.draw_topbar_pills(ui);
                            }
                        }

                        let right_reserve = if !use_sidebar { 225.0 } else { 118.0 };
                        let drag_w = (ui.available_width() - right_reserve).max(40.0);
                        let (_drag_rect, drag_resp) =
                            ui.allocate_exact_size(Vec2::new(drag_w, title_h), Sense::click_and_drag());
                        if drag_resp.double_clicked() {
                            let is_max = outer_ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            outer_ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                            outer_ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(4.0);
                            draw_window_titlebar_controls(ui, &outer_ctx);
                            if !use_sidebar {
                                ui.add_space(6.0);
                                let master_on = this.status.as_ref().map(|s| s.master_power).unwrap_or(false);
                                let power_lbl = if master_on {
                                    tr(lang, "power_on")
                                } else {
                                    tr(lang, "power_off")
                                };
                                let power_style = if master_on {
                                    BtnStyle::PrimaryGradient
                                } else {
                                    BtnStyle::Ghost
                                };
                                if styled_icon_button(ui, Some(VectorIcon::Power), power_lbl, power_style, true)
                                    .on_hover_text(if matches!(lang, Lang::Tr) {
                                        "Tüm bağlı RGB cihazların aydınlatmasını tek tıkla açar veya kapatır."
                                    } else {
                                        "Toggle lighting ON or OFF across all connected RGB devices."
                                    })
                                    .clicked()
                                {
                                    this.worker.send(ApiCommand::SetPower(!master_on));
                                }
                            }
                        });
                    });

                    Frame::NONE
                        .inner_margin(Margin {
                            left: 14,
                            right: 6,
                            top: 2,
                            bottom: 14,
                        })
                        .show(ui, |ui| {
                            ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    Frame::NONE
                                        .inner_margin(Margin {
                                            left: 0,
                                            right: 12,
                                            top: 0,
                                            bottom: 4,
                                        })
                                        .show(ui, |ui| {
                                            let content_w = ui.available_width();
                                            ui.set_min_width(content_w);
                                            ui.set_max_width(content_w);
                                            ui.spacing_mut().item_spacing.y = 12.0;

                                            if !use_sidebar {
                                                this.draw_compact_nav(ui);
                                            }
                                            this.draw_offline_bar(ui);

                                            match this.active_tab {
                                                NavTab::Dashboard => {
                                                    let avail_w = ui.available_width();
                                                    if avail_w >= 760.0 {
                                                        let gap = 12.0;
                                                        let left_w = ((avail_w - gap) * 0.44)
                                                            .clamp(290.0, 460.0);
                                                        let right_w =
                                                            (avail_w - gap - left_w).max(330.0);
                                                        let target_stage_h =
                                                            (this.last_right_col_height - 76.0)
                                                                .max(285.0);

                                                        ui.horizontal_top(|ui| {
                                                            ui.spacing_mut().item_spacing.x = gap;
                                                            ui.allocate_ui_with_layout(
                                                                Vec2::new(left_w, 0.0),
                                                                Layout::top_down(Align::Min),
                                                                |ui| {
                                                                    ui.set_min_width(left_w);
                                                                    ui.set_max_width(left_w);
                                                                    this.draw_rig_preview_panel(
                                                                        ui,
                                                                        t_sec,
                                                                        dt,
                                                                        target_stage_h,
                                                                    );
                                                                },
                                                            );
                                                            let right_col = ui
                                                                .allocate_ui_with_layout(
                                                                    Vec2::new(right_w, 0.0),
                                                                    Layout::top_down(Align::Min),
                                                                    |ui| {
                                                                        ui.set_min_width(right_w);
                                                                        ui.set_max_width(right_w);
                                                                        ui.spacing_mut()
                                                                            .item_spacing
                                                                            .y = 12.0;
                                                                        this.draw_profiles_panel(
                                                                            ui,
                                                                        );
                                                                        this.draw_master_panel(ui);
                                                                    },
                                                                );
                                                            let h = right_col.response.rect.height();
                                                            if h > 200.0 {
                                                                this.last_right_col_height = h;
                                                            }
                                                        });
                                                    } else {
                                                        this.draw_rig_preview_panel(
                                                            ui, t_sec, dt, 285.0,
                                                        );
                                                        this.draw_profiles_panel(ui);
                                                        this.draw_master_panel(ui);
                                                    }
                                                    this.draw_history_panel(ui);
                                                    this.draw_footer(ui);
                                                }
                                                NavTab::Battery => {
                                                    this.draw_battery_page(ui);
                                                }
                                                NavTab::Fan => {
                                                    this.draw_fan_page(ui);
                                                }
                                                NavTab::HomeAssistant => {
                                                    this.draw_ha_page(ui);
                                                }
                                                NavTab::Devices => {
                                                    this.draw_devices_panel(ui, t_sec);
                                                }
                                                NavTab::Profiles => {
                                                    this.draw_profiles_panel(ui);
                                                    this.draw_master_panel(ui);
                                                }
                                                NavTab::Automation => {
                                                    this.draw_automation_panel(ui);
                                                    this.draw_history_panel(ui);
                                                }
                                                NavTab::System => {
                                                    let ctx = ui.ctx().clone();
                                                    this.draw_system_and_updates_page(ui, &ctx);
                                                    this.draw_automation_panel(ui);
                                                }
                                            }
                                        });
                                });
                        });
                };

                if use_sidebar {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.allocate_ui_with_layout(
                            Vec2::new(sidebar_w, outer_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_min_width(sidebar_w);
                                ui.set_max_width(sidebar_w);
                                ui.set_min_height(outer_h);
                                self.draw_sidebar(ui);
                            },
                        );
                        let main_w = (total_w - sidebar_w).max(320.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(main_w, outer_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_min_width(main_w);
                                ui.set_max_width(main_w);
                                draw_content(ui, self);
                            },
                        );
                    });
                } else {
                    draw_content(ui, self);
                }
            });

        self.draw_modals(ui.ctx());

        // Forward egui Copy/Cut commands to Win32 clipboard across all panels.
        let copy_texts: Vec<String> = ui.ctx().output(|o| {
            o.commands
                .iter()
                .filter_map(|cmd| match cmd {
                    egui::OutputCommand::CopyText(t) if !t.is_empty() => Some(t.clone()),
                    _ => None,
                })
                .collect()
        });
        if let Some(last) = copy_texts.last() {
            let _ = rgb_core::win_os::write_clipboard_text(last);
        }

        self.track_window_bounds(ui.ctx());
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.flush_window_bounds();
    }
}

fn draw_auto_row(
    ui: &mut Ui,
    val: &mut bool,
    title: &str,
    desc: &str,
    lang: Lang,
    enabled: bool,
) -> bool {
    let mut changed = false;
    let row_w = ui.available_width();
    let inner_w = (row_w - 22.0).max(160.0);
    let frame_resp = Frame::NONE
        .fill(SURFACE_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, 46.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if pill_toggle_switch(ui, val, enabled).changed() {
                        changed = true;
                    }
                    let text_max_w = (inner_w - 114.0).max(100.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_max_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_max_width(text_max_w);
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new(title).size(12.5).strong().color(TEXT_PRIMARY));
                            ui.label(RichText::new(desc).size(11.0).color(TEXT_MUTED));
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if *val {
                            pill_badge(
                                ui,
                                tr(lang, "on"),
                                EMERALD_SOFT,
                                Color32::from_rgba_unmultiplied(34, 197, 94, 42),
                                Color32::from_rgba_unmultiplied(34, 197, 94, 95),
                            );
                        } else {
                            pill_badge(
                                ui,
                                tr(lang, "off"),
                                TEXT_MUTED,
                                Color32::from_rgba_unmultiplied(148, 163, 184, 34),
                                BORDER_SUBTLE,
                            );
                        }
                    });
                },
            );
        });
    if enabled && !changed {
        let row_click = ui.interact(
            frame_resp.response.rect,
            ui.scope_id().with(("auto_row", title)),
            Sense::click(),
        );
        if row_click
            .on_hover_text(desc)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            *val = !*val;
            changed = true;
        }
    }
    changed
}

fn effect_primary_color(eff: &Effect) -> Option<RgbColor> {
    match eff {
        Effect::Static { color }
        | Effect::Breathing { color, .. }
        | Effect::ColorPulse { color, .. }
        | Effect::Candle { color, .. }
        | Effect::Strobe { color, .. } => Some(*color),
        _ => None,
    }
}

fn effect_or_current_color(d: &DeviceSnapshot) -> RgbColor {
    match d.state.effect {
        Effect::Static { color }
        | Effect::Breathing { color, .. }
        | Effect::ColorPulse { color, .. }
        | Effect::Candle { color, .. }
        | Effect::Strobe { color, .. } => color,
        _ => {
            if (d.current_color.r, d.current_color.g, d.current_color.b) == (0, 0, 0) {
                RgbColor::new(0, 180, 255)
            } else {
                d.current_color
            }
        }
    }
}

fn format_hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn parse_hex(raw: &str) -> Option<[u8; 3]> {
    let h = raw.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some([r, g, b])
}

fn format_ts_hhmmss(ts: &str) -> String {
    if let Some((_, time_part)) = ts.split_once('T') {
        let clean = time_part.trim_end_matches('Z');
        if clean.len() >= 8 {
            return clean[..8].to_string();
        }
    }
    ts.to_string()
}

fn history_kind_colors(kind: &str) -> (Color32, Color32) {
    match kind.to_ascii_lowercase().as_str() {
        "power" => (
            Color32::from_rgb(252, 165, 165),
            Color32::from_rgba_unmultiplied(239, 68, 68, 38),
        ),
        "profile" => (
            VIOLET_SOFT,
            Color32::from_rgba_unmultiplied(139, 92, 246, 46),
        ),
        "refresh" | "device" => (
            EMERALD_SOFT,
            Color32::from_rgba_unmultiplied(34, 197, 94, 38),
        ),
        "automation" => (
            WARN_SOFT,
            Color32::from_rgba_unmultiplied(245, 158, 11, 42),
        ),
        _ => (
            CYAN_SOFT,
            Color32::from_rgba_unmultiplied(56, 189, 248, 36),
        ),
    }
}

fn pill_button(ui: &mut Ui, label: &str, active: bool, _icon: Option<VectorIcon>) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(10.5)
            .strong()
            .color(if active {
                Color32::from_rgb(5, 17, 29)
            } else {
                TEXT_MUTED
            }),
    )
    .fill(if active { CYAN } else { SURFACE_ELEVATED })
    .corner_radius(CornerRadius::same(255));
    ui.add(btn)
}

fn brand_sort_key(b: DeviceBrand) -> u8 {
    match b {
        DeviceBrand::Logitech => 0,
        DeviceBrand::Nzxt => 1,
        DeviceBrand::Colorful => 2,
        DeviceBrand::Corsair => 3,
        DeviceBrand::Amd => 4,
        DeviceBrand::Msi => 5,
        DeviceBrand::Razer => 6,
        DeviceBrand::SteelSeries => 7,
        DeviceBrand::Sony => 8,
        DeviceBrand::QmkVia => 9,
        DeviceBrand::Microsoft => 10,
        DeviceBrand::Bluetooth => 11,
    }
}

fn brand_from_sort_key(k: u8) -> Option<DeviceBrand> {
    match k {
        0 => Some(DeviceBrand::Logitech),
        1 => Some(DeviceBrand::Nzxt),
        2 => Some(DeviceBrand::Colorful),
        3 => Some(DeviceBrand::Corsair),
        4 => Some(DeviceBrand::Amd),
        5 => Some(DeviceBrand::Msi),
        6 => Some(DeviceBrand::Razer),
        7 => Some(DeviceBrand::SteelSeries),
        8 => Some(DeviceBrand::Sony),
        9 => Some(DeviceBrand::QmkVia),
        10 => Some(DeviceBrand::Microsoft),
        11 => Some(DeviceBrand::Bluetooth),
        _ => None,
    }
}

fn default_profiles_export_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("rgb4all-profiles.json")))
        .unwrap_or_else(|| PathBuf::from("rgb4all-profiles.json"))
}

pub fn parse_profiles_json(raw: &str) -> std::result::Result<Vec<Profile>, String> {
    #[derive(serde::Deserialize)]
    struct Wrapped {
        profiles: Vec<Profile>,
    }
    if let Ok(list) = serde_json::from_str::<Vec<Profile>>(raw) {
        return Ok(list);
    }
    if let Ok(w) = serde_json::from_str::<Wrapped>(raw) {
        return Ok(w.profiles);
    }
    Err("Invalid JSON profile list".into())
}

fn default_offline_profiles() -> Vec<Profile> {
    rgb_core::AppConfig::default().profiles
}

const PRESET_BUTTON_ACTIONS: &[(&str, &str, &str)] = &[
    ("copy", "Copy (Ctrl+C)", "Kopyala (Ctrl+C)"),
    ("cut", "Cut (Ctrl+X)", "Kes (Ctrl+X)"),
    ("paste", "Paste (Ctrl+V)", "Yapıştır (Ctrl+V)"),
    ("undo", "Undo (Ctrl+Z)", "Geri Al (Ctrl+Z)"),
    ("redo", "Redo (Ctrl+Y)", "Yinele (Ctrl+Y)"),
    ("select_all", "Select All (Ctrl+A)", "Tümünü Seç (Ctrl+A)"),
    ("find", "Find (Ctrl+F)", "Bul (Ctrl+F)"),
    ("refresh_f5", "Refresh (F5)", "Sayfa Yenile (F5)"),
    ("new_tab", "New Tab (Ctrl+T)", "Yeni Sekme (Ctrl+T)"),
    ("close_tab", "Close Tab (Ctrl+W)", "Sekme Kapat (Ctrl+W)"),
    ("alt_tab", "Switch App (Alt+Tab)", "Uygulama Değiştir (Alt+Tab)"),
    ("win_tab", "Task View (Win+Tab)", "Görev Görünümü (Win+Tab)"),
    ("show_desktop", "Show Desktop (Win+D)", "Masaüstü (Win+D)"),
    ("screenshot", "Screenshot (Win+Shift+S)", "Ekran Görüntüsü (Win+Shift+S)"),
    ("lock_screen", "Lock PC (Win+L)", "Kilitle (Win+L)"),
    ("vol_mute", "Mute Audio", "Sesi Kapat"),
    ("vol_up", "Volume Up", "Ses Aç"),
    ("vol_down", "Volume Down", "Ses Kıs"),
    ("media_play_pause", "Play / Pause", "Oynat / Duraklat"),
    ("media_next", "Next Track", "Sonraki Parça"),
    ("media_prev", "Previous Track", "Önceki Parça"),
    ("cycle_audio", "Switch Audio Device", "Ses Cihazı Değiştir"),
    ("rgb_toggle_power", "RGB On / Off", "RGB Aç / Kapa"),
    ("rgb_next_profile", "Next RGB Profile", "Sonraki RGB Profili"),
];

const HW_REMAP_TARGETS: &[(u16, &str, &str)] = &[
    (0x0052, "HW: Middle Click", "Donanım: Orta Tık"),
    (0x0053, "HW: Back", "Donanım: Geri"),
    (0x0056, "HW: Forward", "Donanım: İleri"),
    (0x00C4, "HW: SmartShift Toggle", "Donanım: SmartShift Modu"),
];

const SHORTCUT_KEYS: &[(u16, &str)] = &[
    (b'A' as u16, "A"), (b'B' as u16, "B"), (b'C' as u16, "C"), (b'D' as u16, "D"),
    (b'E' as u16, "E"), (b'F' as u16, "F"), (b'G' as u16, "G"), (b'H' as u16, "H"),
    (b'I' as u16, "I"), (b'J' as u16, "J"), (b'K' as u16, "K"), (b'L' as u16, "L"),
    (b'M' as u16, "M"), (b'N' as u16, "N"), (b'O' as u16, "O"), (b'P' as u16, "P"),
    (b'Q' as u16, "Q"), (b'R' as u16, "R"), (b'S' as u16, "S"), (b'T' as u16, "T"),
    (b'U' as u16, "U"), (b'V' as u16, "V"), (b'W' as u16, "W"), (b'X' as u16, "X"),
    (b'Y' as u16, "Y"), (b'Z' as u16, "Z"),
    (0x70, "F1"), (0x71, "F2"), (0x72, "F3"), (0x73, "F4"),
    (0x74, "F5"), (0x75, "F6"), (0x76, "F7"), (0x77, "F8"),
    (0x78, "F9"), (0x79, "F10"), (0x7A, "F11"), (0x7B, "F12"),
    (0x0D, "Enter"), (0x1B, "Esc"), (0x09, "Tab"), (0x20, "Space"),
    (0x2E, "Delete"), (0x08, "Backspace"),
    (0x26, "Up"), (0x28, "Down"), (0x25, "Left"), (0x27, "Right"),
];

fn cid_label(cid: u16, is_tr: bool) -> String {
    match cid {
        0x0050 => if is_tr { "Sol Tık" } else { "Left Click" }.into(),
        0x0051 => if is_tr { "Sağ Tık" } else { "Right Click" }.into(),
        0x0052 => if is_tr { "Orta Tık" } else { "Middle Click" }.into(),
        0x0053 => if is_tr { "Geri Tuşu" } else { "Back" }.into(),
        0x0056 => if is_tr { "İleri Tuşu" } else { "Forward" }.into(),
        0x00C3 => if is_tr { "Başparmak (Gesture)" } else { "Thumb (Gesture)" }.into(),
        0x00C4 => if is_tr { "SmartShift Mod Tuşu" } else { "Mode Shift" }.into(),
        0x00D7 => if is_tr { "Yatay Teker / Kanal" } else { "Thumb Wheel / Host" }.into(),
        0x00FD => if is_tr { "DPI Döngüsü" } else { "DPI Cycle" }.into(),
        _ => if is_tr { format!("Tuş 0x{cid:04X}") } else { format!("Button 0x{cid:04X}") },
    }
}

fn action_summary(act: &rgb_core::ButtonAction, is_tr: bool) -> String {
    match act {
        rgb_core::ButtonAction::Default => if is_tr { "Varsayılan".into() } else { "Default".into() },
        rgb_core::ButtonAction::HardwareRemap { target_cid } => {
            HW_REMAP_TARGETS
                .iter()
                .find(|(c, _, _)| *c == *target_cid)
                .map(|(_, en, tr_l)| if is_tr { (*tr_l).into() } else { (*en).into() })
                .unwrap_or_else(|| format!("HW 0x{target_cid:04X}"))
        }
        rgb_core::ButtonAction::Preset { id } => {
            PRESET_BUTTON_ACTIONS
                .iter()
                .find(|(p, _, _)| *p == id.as_str())
                .map(|(_, en, tr_l)| if is_tr { (*tr_l).into() } else { (*en).into() })
                .unwrap_or_else(|| id.clone())
        }
        rgb_core::ButtonAction::Shortcut { ctrl, alt, shift, win, vk } => {
            let mut parts = Vec::new();
            if *ctrl { parts.push("Ctrl".to_string()); }
            if *alt { parts.push("Alt".to_string()); }
            if *shift { parts.push("Shift".to_string()); }
            if *win { parts.push("Win".to_string()); }
            let key = SHORTCUT_KEYS.iter().find(|(k, _)| *k == *vk).map(|(_, n)| *n).unwrap_or("Key");
            parts.push(key.to_string());
            parts.join("+")
        }
        rgb_core::ButtonAction::GShiftHold => {
            if is_tr { "G-Shift (Katman 2)".into() } else { "G-Shift (Layer 2)".into() }
        }
        rgb_core::ButtonAction::Gesture { .. } => {
            if is_tr { "Hareket (Gesture)".into() } else { "Gesture (Hold+Move)".into() }
        }
        rgb_core::ButtonAction::Macro { name, steps } => {
            let label = if name.is_empty() { "Macro" } else { name.as_str() };
            format!("{} ({})", label, steps.len())
        }
    }
}

fn egui_key_to_vk(key: egui::Key) -> Option<u16> {
    use egui::Key;
    Some(match key {
        Key::A => b'A' as u16, Key::B => b'B' as u16, Key::C => b'C' as u16, Key::D => b'D' as u16,
        Key::E => b'E' as u16, Key::F => b'F' as u16, Key::G => b'G' as u16, Key::H => b'H' as u16,
        Key::I => b'I' as u16, Key::J => b'J' as u16, Key::K => b'K' as u16, Key::L => b'L' as u16,
        Key::M => b'M' as u16, Key::N => b'N' as u16, Key::O => b'O' as u16, Key::P => b'P' as u16,
        Key::Q => b'Q' as u16, Key::R => b'R' as u16, Key::S => b'S' as u16, Key::T => b'T' as u16,
        Key::U => b'U' as u16, Key::V => b'V' as u16, Key::W => b'W' as u16, Key::X => b'X' as u16,
        Key::Y => b'Y' as u16, Key::Z => b'Z' as u16,
        Key::Num0 => b'0' as u16, Key::Num1 => b'1' as u16, Key::Num2 => b'2' as u16, Key::Num3 => b'3' as u16,
        Key::Num4 => b'4' as u16, Key::Num5 => b'5' as u16, Key::Num6 => b'6' as u16, Key::Num7 => b'7' as u16,
        Key::Num8 => b'8' as u16, Key::Num9 => b'9' as u16,
        Key::F1 => 0x70, Key::F2 => 0x71, Key::F3 => 0x72, Key::F4 => 0x73,
        Key::F5 => 0x74, Key::F6 => 0x75, Key::F7 => 0x76, Key::F8 => 0x77,
        Key::F9 => 0x78, Key::F10 => 0x79, Key::F11 => 0x7A, Key::F12 => 0x7B,
        Key::Enter => 0x0D, Key::Escape => 0x1B, Key::Tab => 0x09, Key::Space => 0x20,
        Key::Delete => 0x2E, Key::Backspace => 0x08,
        Key::ArrowUp => 0x26, Key::ArrowDown => 0x28, Key::ArrowLeft => 0x25, Key::ArrowRight => 0x27,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip_and_validation() {
        assert_eq!(parse_hex("#00B4FF"), Some([0, 180, 255]));
        assert_eq!(parse_hex("ff00aa"), Some([255, 0, 170]));
        assert_eq!(parse_hex("#12345"), None);
        assert_eq!(format_hex([0, 180, 255]), "#00B4FF");
    }

    #[test]
    fn builtin_profiles_cover_all_defaults() {
        let profs = default_offline_profiles();
        assert_eq!(profs.len(), rgb_core::BUILTIN_PROFILE_NAMES.len());
        for p in &profs {
            assert!(
                rgb_core::BUILTIN_PROFILE_NAMES.contains(&p.name.as_str()),
                "profile {} should be recognized as built-in",
                p.name
            );
        }
    }

    #[test]
    fn profiles_json_accepts_array_and_wrapped_formats() {
        let arr = r#"[{"name":"Custom","brightness":90,"effect":{"type":"Static","color":{"r":255,"g":0,"b":0}}}]"#;
        let wrapped = r#"{"profiles":[{"name":"Custom","brightness":90,"effect":{"type":"Rainbow","speed":1.0}}]}"#;
        assert_eq!(parse_profiles_json(arr).unwrap().len(), 1);
        assert_eq!(parse_profiles_json(wrapped).unwrap().len(), 1);
    }

    #[test]
    fn timestamp_formats_iso_to_hhmmss() {
        assert_eq!(format_ts_hhmmss("2026-12-19T23:45:12Z"), "23:45:12");
        assert_eq!(format_ts_hhmmss("23:45:12"), "23:45:12");
    }
}
