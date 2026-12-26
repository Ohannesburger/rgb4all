use crate::api::{
    ApiCommand, ControlCardSnap, CurveSnap, FanControlCardConfig, FanCurveConfig,
    FanPluginConfig, FanPluginConfigPatch, HysteresisConfig, MixFunction,
};
use crate::app::RgbUiApp;
use crate::i18n::tr;
use crate::theme::{
    glass_frame, icon_pill_badge, pill_badge, pill_toggle_switch, styled_icon_button, BtnStyle,
    VectorIcon, BORDER_SUBTLE, CYAN, CYAN_SOFT, DANGER, EMERALD_SOFT, SURFACE_DEEP,
    SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, WARN_SOFT,
};
use eframe::egui::{self, Color32, ComboBox, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Vec2};

impl RgbUiApp {
    pub fn draw_fan_page(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let is_tr = matches!(lang, crate::i18n::Lang::Tr);
        let installed = self
            .fan_snap
            .as_ref()
            .map(|s| s.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|st| st.plugins.fan_installed));

        if !installed {
            glass_frame().show(ui, |ui| {
                let w = ui.available_width();
                ui.set_min_width(w);
                ui.set_max_width(w);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr(lang, "fan_title")).size(16.0).strong());
                    pill_badge(
                        ui,
                        tr(lang, "plugin_needs_install"),
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 100),
                    );
                });
                ui.add_space(6.0);
                ui.label(RichText::new(tr(lang, "fan_desc")).size(12.5).color(TEXT_MUTED));
                ui.add_space(10.0);
                for bullet in [
                    if is_tr {
                        "• NVIDIA GPU (NVAPI), NZXT Kraken (USB HID), Anakart Super I/O & CPU (imzalı PawnIO) + LHM Bridge"
                    } else {
                        "• NVIDIA GPU (NVAPI), NZXT Kraken (USB HID), Motherboard Super I/O & CPU (signed PawnIO) + LHM Bridge"
                    },
                    if is_tr {
                        "• Graph & Mix (Max/Avg/Min) eğrileri, asimetrik Histerezis, Step Up/Down, Start/Stop % ve FanControl .json içe aktarma"
                    } else {
                        "• Graph & Mix (Max/Avg/Min) curves, asymmetric Hysteresis, Step Up/Down, Start/Stop % & FanControl .json import"
                    },
                    if is_tr {
                        "• Güvenlik Kuralı: Kurulumda Salt Okunur modda başlar; çıkışta, uykuda veya sensör kaybında BIOS/Auto'ya döner"
                    } else {
                        "• Safety First: Starts in Read-Only mode; automatically restores BIOS/Auto on exit, sleep, or sensor loss"
                    },
                ] {
                    ui.label(RichText::new(bullet).size(12.0).color(TEXT_PRIMARY));
                }
                ui.add_space(12.0);
                if styled_icon_button(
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
            return;
        }

        let Some(snap) = self.fan_snap.clone() else {
            self.worker.send(ApiCommand::FetchFan);
            glass_frame().show(ui, |ui| {
                ui.label(RichText::new("Loading Fan Control...").color(TEXT_MUTED));
            });
            return;
        };

        let mut cfg = snap.config.clone();
        let mut cfg_dirty = false;

        // Top Toolbar (modeled after FanControl)
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new(tr(lang, "fan_title")).size(15.0).strong());

                if cfg.active_control {
                    icon_pill_badge(
                        ui,
                        VectorIcon::Fan,
                        tr(lang, "fan_active_badge"),
                        EMERALD_SOFT,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 80),
                    );
                } else {
                    icon_pill_badge(
                        ui,
                        VectorIcon::Warn,
                        tr(lang, "fan_readonly_badge"),
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 100),
                    );
                }

                let toggle_lbl = if cfg.active_control {
                    if is_tr { "Salt Okunur Yap" } else { "Switch to Read-Only" }
                } else if is_tr {
                    "Aktif Kontrolü Aç"
                } else {
                    "Enable Active Control"
                };
                if styled_icon_button(
                    ui,
                    None,
                    toggle_lbl,
                    if cfg.active_control { BtnStyle::Ghost } else { BtnStyle::PrimaryGradient },
                    self.daemon_online,
                )
                .clicked()
                {
                    cfg.active_control = !cfg.active_control;
                    cfg_dirty = true;
                }

                if styled_icon_button(
                    ui,
                    None,
                    tr(lang, "fan_reset_auto"),
                    BtnStyle::Danger,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::ResetFanAuto);
                }

                if styled_icon_button(
                    ui,
                    None,
                    tr(lang, "fan_import_btn"),
                    BtnStyle::SubtleCyan,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.show_fan_import_modal = true;
                }

                if ui
                    .button(if is_tr { "+ Grafik Eğri" } else { "+ Graph Curve" })
                    .clicked()
                {
                    let idx = cfg.curves.len() + 1;
                    let src = snap
                        .temp_sensors
                        .first()
                        .map(|t| t.id.clone())
                        .unwrap_or_default();
                    cfg.curves.push(FanCurveConfig::Graph {
                        name: format!("Curve {idx}"),
                        hidden: false,
                        temp_source_id: src,
                        points: vec![(40.0, 25.0), (65.0, 55.0), (85.0, 100.0)],
                        hysteresis: HysteresisConfig::default(),
                    });
                    cfg_dirty = true;
                }

                if ui
                    .button(if is_tr { "+ Mix Eğri" } else { "+ Mix Curve" })
                    .clicked()
                {
                    let idx = cfg.curves.len() + 1;
                    let first_curve = cfg
                        .curves
                        .first()
                        .map(|c| vec![c.name().to_string()])
                        .unwrap_or_default();
                    cfg.curves.push(FanCurveConfig::Mix {
                        name: format!("Mix {idx}"),
                        hidden: false,
                        function: MixFunction::Max,
                        curve_names: first_curve,
                    });
                    cfg_dirty = true;
                }

                if ui
                    .checkbox(
                        &mut cfg.show_hidden,
                        if is_tr { "Gizlileri Göster" } else { "Show Hidden" },
                    )
                    .changed()
                {
                    cfg_dirty = true;
                }

                if styled_icon_button(
                    ui,
                    None,
                    tr(lang, "plugin_uninstall_btn"),
                    BtnStyle::Ghost,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::UninstallFan);
                }
            });

            // Backend status pills
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                let b = &snap.backends;
                for (lbl, ok) in [
                    ("NVAPI", b.nvapi_ready),
                    ("NZXT HID", b.nzxt_ready),
                    (
                        b.superio_chip_name.as_deref().unwrap_or("PawnIO Super I/O"),
                        b.pawnio_superio_ready,
                    ),
                    ("Intel MSR", b.pawnio_cpu_ready),
                    ("LHM Bridge", b.lhm_bridge_ready),
                ] {
                    pill_badge(
                        ui,
                        lbl,
                        if ok { EMERALD_SOFT } else { TEXT_MUTED },
                        SURFACE_ELEVATED,
                        BORDER_SUBTLE,
                    );
                }
            });
        });

        // 1. Controls Section
        ui.label(RichText::new("Controls").size(14.0).strong().color(TEXT_PRIMARY));
        let curve_names: Vec<String> = cfg.curves.iter().map(|c| c.name().to_string()).collect();
        let avail_w = ui.available_width();
        let cols = if avail_w >= 960.0 {
            3
        } else if avail_w >= 620.0 {
            2
        } else {
            1
        };
        let gap = 10.0;
        let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).max(260.0);

        let visible_cards: Vec<ControlCardSnap> = snap
            .control_cards
            .iter()
            .filter(|c| cfg.show_hidden || !c.hidden)
            .cloned()
            .collect();

        if visible_cards.is_empty() {
            glass_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(if is_tr {
                        "Kontrol edilebilir fan/pompa kanalı algılanmadı."
                    } else {
                        "No controllable fan/pump channels detected yet."
                    })
                    .color(TEXT_MUTED),
                );
            });
        } else {
            for row in visible_cards.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for card in row {
                        if draw_fan_control_card(
                            ui,
                            card,
                            &mut cfg,
                            &curve_names,
                            card_w,
                            is_tr,
                        ) {
                            cfg_dirty = true;
                        }
                    }
                });
            }
        }

        // 2. Curves Section
        ui.add_space(6.0);
        ui.label(RichText::new("Curves").size(14.0).strong().color(TEXT_PRIMARY));
        let mut remove_curve_idx: Option<usize> = None;
        for row_indices in (0..cfg.curves.len())
            .filter(|&i| cfg.show_hidden || !cfg.curves[i].is_hidden())
            .collect::<Vec<_>>()
            .chunks(cols)
        {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &idx in row_indices {
                    let csnap = snap
                        .curve_snaps
                        .iter()
                        .find(|s| s.name == cfg.curves[idx].name())
                        .cloned();
                    let all_curve_names = curve_names.clone();
                    let (changed, remove) = draw_fan_curve_card(
                        ui,
                        &mut cfg.curves[idx],
                        csnap.as_ref(),
                        &snap.temp_sensors,
                        &all_curve_names,
                        card_w,
                        is_tr,
                    );
                    if changed {
                        cfg_dirty = true;
                    }
                    if remove {
                        remove_curve_idx = Some(idx);
                    }
                }
            });
        }
        if let Some(idx) = remove_curve_idx {
            cfg.curves.remove(idx);
            cfg_dirty = true;
        }

        if cfg_dirty {
            self.worker.send(ApiCommand::UpdateFanConfig(FanPluginConfigPatch {
                active_control: Some(cfg.active_control),
                show_hidden: Some(cfg.show_hidden),
                controls: Some(cfg.controls),
                curves: Some(cfg.curves),
                custom_sensors: Some(cfg.custom_sensors),
                ..Default::default()
            }));
        }
    }

    pub fn draw_fan_settings_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let is_tr = matches!(lang, crate::i18n::Lang::Tr);
        let Some(snap) = self.fan_snap.clone() else {
            return;
        };
        if !snap.config.installed {
            return;
        }
        let mut cfg = snap.config;
        let mut changed = false;

        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(tr(lang, "fan_settings_title"))
                    .size(13.5)
                    .strong()
                    .color(CYAN_SOFT),
            );
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if is_tr {
                        "Uyku Sonrası Gecikme:"
                    } else {
                        "Wake Resume Delay:"
                    })
                    .size(12.0),
                );
                if ui
                    .add(egui::Slider::new(&mut cfg.wake_resume_delay_sec, 1..=15).suffix("s"))
                    .changed()
                {
                    changed = true;
                }
            });

            for (val, label) in [
                (
                    &mut cfg.restore_auto_on_exit,
                    if is_tr {
                        "Çıkışta ve Uykuda BIOS/Auto Kontrolüne Döndür (Fail-Safe)"
                    } else {
                        "Restore BIOS/Auto Control on Exit & Sleep (Fail-Safe)"
                    },
                ),
                (
                    &mut cfg.zero_rpm_override,
                    if is_tr {
                        "NVIDIA GPU Zero-RPM Override (<30% Auto)"
                    } else {
                        "NVIDIA GPU Zero-RPM Override (<30% Auto)"
                    },
                ),
                (
                    &mut cfg.exclude_storage_and_ram_sensors,
                    if is_tr {
                        "USB/NVMe Depolama ve RAM Sensör Taramasını Hariç Tut (BSOD Koruması)"
                    } else {
                        "Exclude USB/NVMe Storage & Extra RAM Sensors (BSOD Protection)"
                    },
                ),
                (
                    &mut cfg.enable_nvapi,
                    "NVIDIA NVAPI Backend",
                ),
                (
                    &mut cfg.enable_nzxt,
                    "NZXT Kraken USB HID Backend",
                ),
                (
                    &mut cfg.enable_pawnio,
                    if is_tr {
                        "PawnIO Super I/O & Intel CPU MSR Backend"
                    } else {
                        "PawnIO Super I/O & Intel CPU MSR Backend"
                    },
                ),
            ] {
                if ui.checkbox(val, label).changed() {
                    changed = true;
                }
            }
        });

        if changed {
            self.worker.send(ApiCommand::UpdateFanConfig(FanPluginConfigPatch {
                wake_resume_delay_sec: Some(cfg.wake_resume_delay_sec),
                restore_auto_on_exit: Some(cfg.restore_auto_on_exit),
                zero_rpm_override: Some(cfg.zero_rpm_override),
                exclude_storage_and_ram_sensors: Some(cfg.exclude_storage_and_ram_sensors),
                enable_nvapi: Some(cfg.enable_nvapi),
                enable_nzxt: Some(cfg.enable_nzxt),
                enable_pawnio: Some(cfg.enable_pawnio),
                ..Default::default()
            }));
        }
    }

    pub fn draw_fan_import_modal(&mut self, ctx: &egui::Context) {
        if !self.show_fan_import_modal {
            return;
        }
        let is_tr = matches!(self.lang, crate::i18n::Lang::Tr);
        let mut open = true;
        egui::Window::new(if is_tr {
            "FanControl (.json) İçe Aktar"
        } else {
            "Import FanControl (.json)"
        })
        .open(&mut open)
        .resizable(true)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(if is_tr {
                    "FanControl userConfig.json içeriğini aşağıya yapıştırın (güvenlik için Salt Okunur modda içe aktarılır):"
                } else {
                    "Paste your FanControl userConfig.json below (imported in safe Read-Only mode):"
                })
                .size(11.5)
                .color(TEXT_MUTED),
            );
            egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.fan_import_buf)
                        .desired_rows(12)
                        .desired_width(f32::INFINITY),
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if styled_icon_button(
                    ui,
                    None,
                    if is_tr { "İçe Aktar" } else { "Import" },
                    BtnStyle::PrimaryGradient,
                    !self.fan_import_buf.trim().is_empty(),
                )
                .clicked()
                {
                    let payload = std::mem::take(&mut self.fan_import_buf);
                    self.worker.send(ApiCommand::ImportFanControl(payload));
                    self.show_fan_import_modal = false;
                }
                if ui.button(if is_tr { "İptal" } else { "Cancel" }).clicked() {
                    self.show_fan_import_modal = false;
                }
            });
        });
        if !open {
            self.show_fan_import_modal = false;
        }
    }
}

fn ensure_control_entry<'a>(
    cfg: &'a mut FanPluginConfig,
    card: &ControlCardSnap,
) -> &'a mut FanControlCardConfig {
    if let Some(pos) = cfg
        .controls
        .iter()
        .position(|c| plugin_fan::engine::match_sensor_id(&c.id, &card.id))
    {
        return &mut cfg.controls[pos];
    }
    cfg.controls.push(FanControlCardConfig {
        id: card.id.clone(),
        nickname: card.nickname.clone(),
        enabled: card.enabled,
        hidden: card.hidden,
        selected_curve: card.selected_curve.clone(),
        paired_fan_sensor_id: None,
        manual_control: card.manual_control,
        manual_pct: card.manual_pct,
        offset_pct: 0.0,
        start_pct: 0.0,
        stop_pct: 0.0,
        min_pct: 0.0,
        max_pct: 100.0,
        step_up_pct_per_sec: 5.0,
        step_down_pct_per_sec: 5.0,
        force_apply: false,
        calibration: Vec::new(),
    });
    cfg.controls.last_mut().unwrap()
}

fn draw_fan_control_card(
    ui: &mut egui::Ui,
    card: &ControlCardSnap,
    cfg: &mut FanPluginConfig,
    curve_names: &[String],
    width: f32,
    is_tr: bool,
) -> bool {
    let mut dirty = false;
    let border_col = if card.failsafe_active || card.overridden_external {
        WARN_SOFT
    } else if card.enabled {
        Color32::from_rgba_unmultiplied(59, 130, 246, 135)
    } else {
        BORDER_SUBTLE
    };
    let fill_col = if card.enabled {
        Color32::from_rgb(18, 34, 62)
    } else {
        SURFACE_DEEP
    };

    egui::Frame::NONE
        .fill(fill_col)
        .stroke(Stroke::new(1.0, border_col))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(width - 26.0);
            ui.set_max_width(width - 26.0);

            let entry = ensure_control_entry(cfg, card);
            ui.horizontal(|ui| {
                if pill_toggle_switch(ui, &mut entry.enabled, true).changed() {
                    dirty = true;
                }
                ui.label(RichText::new(&entry.nickname).size(13.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(ui, &card.backend, CYAN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                });
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let pct = card.measured_pct.unwrap_or(card.target_pct);
                ui.label(RichText::new(format!("{pct:.0}%")).size(20.0).strong().color(CYAN_SOFT));
                if let Some(rpm) = card.rpm {
                    ui.label(RichText::new(format!("{rpm:.0} RPM")).size(13.0).color(TEXT_MUTED));
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Curve:").size(11.5).color(TEXT_MUTED));
                let sel_text = entry
                    .selected_curve
                    .clone()
                    .unwrap_or_else(|| if is_tr { "Seçilmedi" } else { "None" }.into());
                ComboBox::from_id_salt(format!("fan_curve_{}", card.id))
                    .width(150.0)
                    .selected_text(sel_text)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(entry.selected_curve.is_none(), "None")
                            .clicked()
                        {
                            entry.selected_curve = None;
                            dirty = true;
                        }
                        for cn in curve_names {
                            if ui
                                .selectable_label(
                                    entry.selected_curve.as_deref() == Some(cn.as_str()),
                                    cn,
                                )
                                .clicked()
                            {
                                entry.selected_curve = Some(cn.clone());
                                dirty = true;
                            }
                        }
                    });
            });

            ui.collapsing(if is_tr { "Ayarlar (Step / Start / Stop)" } else { "Tuning (Step / Start / Stop)" }, |ui| {
                if ui.checkbox(&mut entry.manual_control, "Manual %").changed() {
                    dirty = true;
                }
                if entry.manual_control
                    && ui
                        .add(egui::Slider::new(&mut entry.manual_pct, 0.0..=100.0).suffix("%"))
                        .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.step_up_pct_per_sec, 1.0..=25.0).text("Step Up %/s"))
                    .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.step_down_pct_per_sec, 1.0..=25.0).text("Step Down %/s"))
                    .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.start_pct, 0.0..=60.0).text("Start %"))
                    .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.stop_pct, 0.0..=50.0).text("Stop %"))
                    .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.min_pct, 0.0..=80.0).text("Min %"))
                    .changed()
                {
                    dirty = true;
                }
                if ui
                    .add(egui::Slider::new(&mut entry.max_pct, 20.0..=100.0).text("Max %"))
                    .changed()
                {
                    dirty = true;
                }
                if ui.checkbox(&mut entry.hidden, if is_tr { "Kartı Gizle" } else { "Hide Card" }).changed() {
                    dirty = true;
                }
            });

            if card.failsafe_active {
                ui.label(
                    RichText::new("FAIL-SAFE: Sensor missing -> BIOS/Auto")
                        .size(10.5)
                        .color(DANGER),
                );
            } else if card.overridden_external {
                ui.label(
                    RichText::new("WARN: Overridden by external controller")
                        .size(10.5)
                        .color(WARN_SOFT),
                );
            }
        });

    dirty
}

fn draw_fan_curve_card(
    ui: &mut egui::Ui,
    curve: &mut FanCurveConfig,
    snap: Option<&CurveSnap>,
    temps: &[crate::api::TempSensorSnap],
    all_curves: &[String],
    width: f32,
    is_tr: bool,
) -> (bool, bool) {
    let mut dirty = false;
    let mut remove = false;

    egui::Frame::NONE
        .fill(SURFACE_DEEP)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(width - 26.0);
            ui.set_max_width(width - 26.0);

            match curve {
                FanCurveConfig::Graph {
                    name,
                    temp_source_id,
                    points,
                    hysteresis,
                    ..
                } => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name.as_str()).size(13.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                remove = true;
                            }
                            if let Some(out) = snap.and_then(|s| s.output_pct) {
                                ui.label(
                                    RichText::new(format!("{out:.0}%")).size(13.0).strong().color(CYAN_SOFT),
                                );
                            }
                        });
                    });

                    // Temp source dropdown
                    let src_label = temps
                        .iter()
                        .find(|t| plugin_fan::engine::match_sensor_id(&t.id, temp_source_id))
                        .map(|t| {
                            format!(
                                "{} ({})",
                                t.name,
                                t.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "--".into())
                            )
                        })
                        .unwrap_or_else(|| temp_source_id.clone());
                    ComboBox::from_id_salt(format!("curve_src_{name}"))
                        .width(width - 52.0)
                        .selected_text(src_label)
                        .show_ui(ui, |ui| {
                            for t in temps {
                                let lbl = format!(
                                    "{} ({})",
                                    t.name,
                                    t.temp_c.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "--".into())
                                );
                                if ui
                                    .selectable_label(
                                        plugin_fan::engine::match_sensor_id(&t.id, temp_source_id),
                                        lbl,
                                    )
                                    .clicked()
                                {
                                    *temp_source_id = t.id.clone();
                                    dirty = true;
                                }
                            }
                        });

                    // Curve Plot (0..100°C x 0..100%)
                    ui.add_space(6.0);
                    let (plot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 68.0), Sense::hover());
                    ui.painter()
                        .rect_filled(plot_rect, CornerRadius::same(8), SURFACE_ELEVATED);
                    let mut sorted = points.clone();
                    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
                    if sorted.len() >= 2 {
                        let pts: Vec<Pos2> = sorted
                            .iter()
                            .map(|&(t, d)| {
                                let x = plot_rect.left()
                                    + 6.0
                                    + (t.clamp(0.0, 100.0) / 100.0) * (plot_rect.width() - 12.0);
                                let y = plot_rect.bottom()
                                    - 6.0
                                    - (d.clamp(0.0, 100.0) / 100.0) * (plot_rect.height() - 12.0);
                                Pos2::new(x, y)
                            })
                            .collect();
                        ui.painter().add(egui::Shape::line(pts, Stroke::new(1.8, CYAN)));
                    }
                    if let (Some(t), Some(d)) = (
                        snap.and_then(|s| s.input_temp_c),
                        snap.and_then(|s| s.output_pct),
                    ) {
                        let dx = plot_rect.left()
                            + 6.0
                            + (t.clamp(0.0, 100.0) / 100.0) * (plot_rect.width() - 12.0);
                        let dy = plot_rect.bottom()
                            - 6.0
                            - (d.clamp(0.0, 100.0) / 100.0) * (plot_rect.height() - 12.0);
                        ui.painter().circle_filled(Pos2::new(dx, dy), 4.0, WARN_SOFT);
                    }

                    ui.collapsing(if is_tr { "Noktalar & Histerezis" } else { "Points & Hysteresis" }, |ui| {
                        for (i, pt) in points.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("#{}:", i + 1));
                                if ui.add(egui::DragValue::new(&mut pt.0).range(0.0..=100.0).suffix("°C")).changed() {
                                    dirty = true;
                                }
                                if ui.add(egui::DragValue::new(&mut pt.1).range(0.0..=100.0).suffix("%")).changed() {
                                    dirty = true;
                                }
                            });
                        }
                        if ui.small_button("+ Point").clicked() {
                            points.push((75.0, 75.0));
                            dirty = true;
                        }
                        if ui
                            .add(egui::Slider::new(&mut hysteresis.up_c, 0.0..=10.0).text("Hyst Up °C"))
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui
                            .add(egui::Slider::new(&mut hysteresis.down_c, 0.0..=15.0).text("Hyst Down °C"))
                            .changed()
                        {
                            dirty = true;
                        }
                    });
                }
                FanCurveConfig::Mix {
                    name,
                    function,
                    curve_names,
                    ..
                } => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Mix: {name}")).size(13.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                remove = true;
                            }
                            if let Some(out) = snap.and_then(|s| s.output_pct) {
                                ui.label(
                                    RichText::new(format!("{out:.0}%")).size(13.0).strong().color(CYAN_SOFT),
                                );
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        for (f, lbl) in [
                            (MixFunction::Max, "Max"),
                            (MixFunction::Average, "Avg"),
                            (MixFunction::Min, "Min"),
                        ] {
                            let active = *function == f;
                            if ui.selectable_label(active, lbl).clicked() && !active {
                                *function = f;
                                dirty = true;
                            }
                        }
                    });
                    let winner = snap.and_then(|s| s.active_member.as_deref());
                    for member in curve_names.iter() {
                        let is_win = winner == Some(member.as_str());
                        ui.label(
                            RichText::new(format!("• {member}"))
                                .size(11.5)
                                .color(if is_win { WARN_SOFT } else { TEXT_MUTED }),
                        );
                    }
                    ComboBox::from_id_salt(format!("mix_add_{name}"))
                        .width(width - 52.0)
                        .selected_text(if is_tr { "Eğri ekle/çıkar..." } else { "Toggle member curve..." })
                        .show_ui(ui, |ui| {
                            for cn in all_curves {
                                if cn == name {
                                    continue;
                                }
                                let present = curve_names.iter().any(|x| x == cn);
                                if ui.selectable_label(present, cn).clicked() {
                                    if present {
                                        curve_names.retain(|x| x != cn);
                                    } else {
                                        curve_names.push(cn.clone());
                                    }
                                    dirty = true;
                                }
                            }
                        });
                }
            }
        });

    (dirty, remove)
}
