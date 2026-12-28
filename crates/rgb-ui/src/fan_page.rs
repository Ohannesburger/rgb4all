use crate::api::{
    is_pump_control, pct_to_rpm, rpm_to_pct, ApiCommand, ControlCardSnap, CurveSnap,
    FanControlCardConfig, FanControlUnit, FanCurveConfig, FanPluginConfig, FanPluginConfigPatch,
    FanPreset, FanTestStatus, HysteresisConfig, MixFunction,
};
use crate::app::RgbUiApp;
use crate::i18n::tr;
use crate::theme::{
    glass_frame, icon_pill_badge, pill_badge, pill_toggle_switch, styled_icon_button, BtnStyle,
    VectorIcon, BORDER_SUBTLE, CYAN, CYAN_SOFT, DANGER, EMERALD_SOFT, SURFACE_DEEP,
    SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, WARN_SOFT,
};
use eframe::egui::{self, Color32, ComboBox, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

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
                ui.horizontal_wrapped(|ui| {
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

        // Global Drag & Drop .json handling on Fan Control page
        let has_hovered = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        if has_hovered {
            glass_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(if is_tr {
                        "İçe aktarmak için FanControl .json dosyasını buraya bırakın"
                    } else {
                        "Drop FanControl .json file here to import"
                    })
                    .size(13.0)
                    .strong()
                    .color(CYAN_SOFT),
                );
            });
        }
        if !self.show_fan_import_modal {
            if let Some(txt) = read_dropped_json_in_ctx(ui.ctx()) {
                self.fan_import_pending = true;
                self.worker.send(ApiCommand::ImportFanControl(txt));
            }
        }

        let Some(mut snap) = self.fan_snap.clone() else {
            self.worker.send(ApiCommand::FetchFan);
            glass_frame().show(ui, |ui| {
                ui.label(RichText::new("Loading Fan Control...").color(TEXT_MUTED));
            });
            return;
        };

        let mut cfg = snap.config.clone();
        let mut cfg_dirty = false;

        // Top Toolbar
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
                    self.fan_import_status = None;
                    self.show_fan_import_modal = true;
                }

                if styled_icon_button(
                    ui,
                    None,
                    if is_tr {
                        "Fan Ayarlarını Dışa Aktar"
                    } else {
                        "Export Fan Config"
                    },
                    BtnStyle::Ghost,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::ExportFanConfigFile);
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
                        points: vec![(35.0, 0.0), (50.0, 30.0), (70.0, 60.0), (85.0, 100.0)],
                        hysteresis: HysteresisConfig::default(),
                    });
                    cfg.active_preset = None;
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
                    cfg.active_preset = None;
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
                .on_hover_text(if is_tr {
                    "Fan kontrol eklentisini kaldırır ve tüm kanalları BIOS/Auto moduna döndürür."
                } else {
                    "Uninstall the fan plugin and restore all headers to BIOS/Auto."
                })
                .clicked()
                {
                    self.worker.send(ApiCommand::UninstallFan);
                }

                // Unit Toggle: % (PWM) vs RPM
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if is_tr { "Birim:" } else { "Unit:" })
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                for (lbl, unit) in [("% PWM", FanControlUnit::Percent), ("RPM", FanControlUnit::Rpm)] {
                    let active = cfg.control_unit == unit;
                    let btn = egui::Button::new(
                        RichText::new(lbl).size(11.0).strong().color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui
                        .add(btn)
                        .on_hover_text(if is_tr {
                            "Fan ayarlarını % PWM veya yaklaşık RPM birimiyle görüntüler ve düzenler."
                        } else {
                            "Switch fan controls and test sliders between % PWM and estimated RPM."
                        })
                        .clicked()
                        && !active
                    {
                        cfg.control_unit = unit;
                        cfg_dirty = true;
                    }
                }
            });

            if let Some((ok, msg)) = self.fan_export_status.clone() {
                ui.add_space(6.0);
                let (fg, bg, border) = if ok {
                    (
                        EMERALD_SOFT,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 90),
                    )
                } else {
                    (
                        DANGER_SOFT,
                        Color32::from_rgba_unmultiplied(239, 68, 68, 24),
                        Color32::from_rgba_unmultiplied(239, 68, 68, 90),
                    )
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(msg).size(11.5).color(fg));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("×").clicked() {
                                        self.fan_export_status = None;
                                    }
                                },
                            );
                        });
                    });
            }

            // Backend status pills with Not Installed warnings & clickable official links
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                let b = &snap.backends;
                for (lbl, ok, installed, url, desc_tr, desc_en) in [
                    (
                        "NVAPI",
                        b.nvapi_ready,
                        b.nvapi_ready,
                        "https://www.nvidia.com/Download/index.aspx",
                        "NVIDIA GPU fan/sıcaklık/RGB arayüzü (nvapi64.dll).",
                        "NVIDIA GPU fan/temp/RGB interface (nvapi64.dll).",
                    ),
                    (
                        "NZXT HID",
                        b.nzxt_ready,
                        b.nzxt_ready,
                        "https://nzxt.com/software/cam",
                        "NZXT Kraken USB HID pompa/fan kontrolü (CAM yazılımı gerekmez).",
                        "NZXT Kraken USB HID pump/fan control (CAM software not required).",
                    ),
                    (
                        b.superio_chip_name.as_deref().unwrap_or("PawnIO Super I/O"),
                        b.pawnio_superio_ready,
                        b.pawnio_installed,
                        "https://pawnio.eu/",
                        "Anakart fanları ve Corsair RAM için imzalı PawnIO sürücüsü gerekir.",
                        "Signed PawnIO driver required for motherboard fans & Corsair RAM.",
                    ),
                    (
                        "Intel MSR",
                        b.pawnio_cpu_ready,
                        b.pawnio_installed,
                        "https://pawnio.eu/",
                        "CPU Package sıcaklığı için imzalı PawnIO sürücüsü gerekir.",
                        "Signed PawnIO driver required for CPU Package temperature.",
                    ),
                    (
                        "LHM Bridge",
                        b.lhm_bridge_ready,
                        b.lhm_installed,
                        "https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases",
                        "İsteğe bağlı yedek sensör sunucusu (:8085).",
                        "Optional fallback telemetry server (:8085).",
                    ),
                ] {
                    let pill_txt = if ok {
                        lbl.to_string()
                    } else if installed {
                        format!("{lbl} · {}", tr(lang, "installed_idle"))
                    } else if is_tr {
                        format!("{lbl} · Kurulu Değil")
                    } else {
                        format!("{lbl} · Not Installed")
                    };
                    let (fg, bg, border) = if ok {
                        (
                            EMERALD_SOFT,
                            Color32::from_rgba_unmultiplied(34, 197, 94, 22),
                            Color32::from_rgba_unmultiplied(34, 197, 94, 85),
                        )
                    } else if installed {
                        (
                            CYAN_SOFT,
                            Color32::from_rgba_unmultiplied(0, 180, 255, 20),
                            Color32::from_rgba_unmultiplied(0, 180, 255, 75),
                        )
                    } else {
                        (
                            WARN_SOFT,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                            Color32::from_rgba_unmultiplied(245, 158, 11, 90),
                        )
                    };
                    } else {
                        Color32::from_rgba_unmultiplied(245, 158, 11, 105)
                    };
                    let btn = egui::Button::new(RichText::new(pill_txt).size(11.0).color(fg))
                        .fill(bg)
                        .stroke(Stroke::new(1.0, border))
                        .corner_radius(CornerRadius::same(255));
                    let hover = if ok {
                        if is_tr {
                            format!("{desc_tr}\nDurum: Aktif")
                        } else {
                            format!("{desc_en}\nStatus: Active")
                        }
                    } else if is_tr {
                        format!("{desc_tr}\nResmi indirme sayfasını açmak için tıklayın:\n{url}")
                    } else {
                        format!("{desc_en}\nClick to open official page:\n{url}")
                    };
                    if ui.add(btn).on_hover_text(hover).clicked() && !ok {
                        crate::api::open_external_url(url);
                    }
                }
            });
        });

        // Global Fan Tester & Diagnoser Bar
        #[allow(clippy::type_complexity)]
        let mut pending_fan_test: Option<(String, Option<String>, Option<f32>, Option<u64>, bool)> = None;
        let active_test: Option<FanTestStatus> = snap.test_status.clone();
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new("Global Fan Tester:")
                        .size(12.5)
                        .strong()
                        .color(CYAN_SOFT),
                );
                if cfg.control_unit == FanControlUnit::Rpm {
                    let mut rpm_val = pct_to_rpm(self.fan_global_test_pct, &[], 2500.0);
                    if ui
                        .add(egui::Slider::new(&mut rpm_val, 0.0..=2500.0).suffix(" RPM"))
                        .on_hover_text(if is_tr {
                            "Tüm fanları test etmek için hedef RPM (kalibrasyonu olmayan fanlarda ~2500 RPM taban alınır)."
                        } else {
                            "Target RPM for testing all fans (uses ~2500 RPM linear scale when uncalibrated)."
                        })
                        .changed()
                    {
                        self.fan_global_test_pct = rpm_to_pct(rpm_val, &[], 2500.0);
                    }
                    ui.label(
                        RichText::new(format!("({:.0}%)", self.fan_global_test_pct))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                } else {
                    ui.add(
                        egui::Slider::new(&mut self.fan_global_test_pct, 0.0..=100.0)
                            .suffix("%"),
                    )
                    .on_hover_text(if is_tr {
                        "Tüm fanlara geçici olarak uygulanacak PWM yüzdesi."
                    } else {
                        "Temporary PWM percentage applied to all fans during the test."
                    });
                }
                ui.checkbox(
                    &mut self.fan_test_include_pumps,
                    if is_tr { "Pompalar dahil (min %40)" } else { "Include pumps (min 40%)" },
                )
                .on_hover_text(if is_tr {
                    "Güvenlik: Pompalar varsayılan olarak hariç tutulur; dahil edilse bile %40 altına düşürülmez."
                } else {
                    "Safety: Pumps are excluded by default and clamped to at least 40% when included."
                });
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Fan),
                    if is_tr { "Tümünü Test Et" } else { "Test All" },
                    BtnStyle::SubtleCyan,
                    self.daemon_online,
                )
                .on_hover_text(if is_tr {
                    "Tüm fanları 30 saniye boyunca seçilen hıza ayarlar, süre bitince otomatik normale döner."
                } else {
                    "Temporarily drives all fans to the selected speed for 30s, then restores automatically."
                })
                .clicked()
                {
                    pending_fan_test = Some((
                        "global".into(),
                        None,
                        Some(self.fan_global_test_pct),
                        Some(30),
                        self.fan_test_include_pumps,
                    ));
                }
                if let Some(ref ts) = active_test {
                    let lbl = format!(
                        "{}: {} ({:.0}% · {}s)",
                        if is_tr { "Aktif" } else { "Active" },
                        ts.mode,
                        ts.target_pct,
                        ts.remaining_sec
                    );
                    pill_badge(ui, &lbl, WARN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    if styled_icon_button(
                        ui,
                        None,
                        if is_tr { "Testi Durdur" } else { "Stop Test" },
                        BtnStyle::Danger,
                        self.daemon_online,
                    )
                    .clicked()
                    {
                        pending_fan_test = Some(("stop".into(), None, None, None, false));
                    }
                }
            });

            if !snap.diagnostics.conflicting_processes.is_empty() || !snap.diagnostics.notes.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    for p in &snap.diagnostics.conflicting_processes {
                        pill_badge(
                            ui,
                            &format!("Conflict: {p}"),
                            WARN_SOFT,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 28),
                            Color32::from_rgba_unmultiplied(245, 158, 11, 100),
                        );
                    }
                    for n in &snap.diagnostics.notes {
                        ui.label(RichText::new(n).size(11.0).color(TEXT_MUTED));
                    }
                });
            }
            if let Some(ref ts) = active_test {
                if ts.mode == "identify" && !ts.rpm_deltas.is_empty() {
                    let mut sorted: Vec<(&String, &f32)> = ts.rpm_deltas.iter().collect();
                    sorted.sort_by(|a, b| b.1.total_cmp(a.1));
                    if let Some((fid, delta)) = sorted.first() {
                        if **delta > 80.0 {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(if is_tr {
                                    format!("Tanımlanan Sensör: {fid} (+{delta:.0} RPM artış!)")
                                } else {
                                    format!("Detected Response: {fid} (+{delta:.0} RPM spike!)")
                                })
                                .size(11.5)
                                .strong()
                                .color(EMERALD_SOFT),
                            );
                        }
                    }
                }
            }
        });

        // Quick Pre-Configured 0-RPM Fan Profiles Bar
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new(if is_tr {
                        "Hazır Fan Profilleri (0-RPM Optimize):"
                    } else {
                        "Quick Fan Profiles (0-RPM Optimized):"
                    })
                    .size(12.5)
                    .strong()
                    .color(CYAN_SOFT),
                );
                for (preset, label, hint) in [
                    (
                        FanPreset::ExtraSilent,
                        "Extra Silent",
                        if is_tr { "0% ≤ 54°C (Senin JSON profilin)" } else { "0% ≤ 54°C (Your JSON profile)" },
                    ),
                    (
                        FanPreset::Silent,
                        "Silent",
                        if is_tr { "0% ≤ 46°C · Sessiz" } else { "0% ≤ 46°C · Quiet" },
                    ),
                    (
                        FanPreset::Medium,
                        "Medium",
                        if is_tr { "0% ≤ 38°C · Dengeli" } else { "0% ≤ 38°C · Balanced" },
                    ),
                    (
                        FanPreset::High,
                        "High",
                        if is_tr { "0% ≤ 30°C · Performans" } else { "0% ≤ 30°C · Performance" },
                    ),
                ] {
                    let active = cfg.active_preset == Some(preset);
                    let btn = egui::Button::new(
                        RichText::new(label).size(12.0).strong().color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_PRIMARY
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .stroke(Stroke::new(1.0, if active { CYAN } else { BORDER_SUBTLE }))
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).on_hover_text(hint).clicked() && self.daemon_online {
                        self.worker.send(ApiCommand::ApplyFanPreset(preset));
                    }
                }
            });
        });

        // 1. Controls Section (top_down per cell!)
        ui.label(RichText::new("Controls").size(14.0).strong().color(TEXT_PRIMARY));
        let curve_names: Vec<String> = cfg.curves.iter().map(|c| c.name().to_string()).collect();
        let avail_w = ui.available_width();
        let cols = if avail_w >= 1040.0 {
            3
        } else if avail_w >= 620.0 {
            2
        } else {
            1
        };
        let gap = 10.0;
        let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).max(240.0);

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
            for (row_idx, row) in visible_cards.chunks(cols).enumerate() {
                if row_idx > 0 {
                    ui.add_space(gap);
                }
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for card in row {
                        ui.allocate_ui_with_layout(
                            Vec2::new(card_w, 0.0),
                            Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(card_w);
                                let unit = cfg.control_unit;
                                let test_pct = self
                                    .fan_per_test_pct
                                    .entry(card.id.clone())
                                    .or_insert(70.0);
                                if draw_fan_control_card(
                                    ui,
                                    card,
                                    &mut cfg,
                                    &curve_names,
                                    card_w,
                                    is_tr,
                                    unit,
                                    test_pct,
                                    active_test.as_ref(),
                                    &mut pending_fan_test,
                                ) {
                                    cfg_dirty = true;
                                }
                            },
                        );
                    }
                });
            }
        }

        if let Some((mode, control_id, pct, duration_sec, include_pumps)) = pending_fan_test {
            self.worker.send(ApiCommand::FanTest {
                mode,
                control_id,
                pct,
                duration_sec,
                include_pumps,
            });
        }

        // 2. Curves Section (max 2 columns so 2D graph has wide interactive space)
        ui.add_space(6.0);
        ui.label(RichText::new("Curves").size(14.0).strong().color(TEXT_PRIMARY));
        let curve_cols = if avail_w >= 860.0 { 2 } else { 1 };
        let curve_card_w = ((avail_w - gap * (curve_cols as f32 - 1.0)) / curve_cols as f32).max(320.0);
        let visible_curve_indices: Vec<usize> = (0..cfg.curves.len())
            .filter(|&i| cfg.show_hidden || !cfg.curves[i].is_hidden())
            .collect();
        let mut remove_curve_idx: Option<usize> = None;

        for (row_idx, row_indices) in visible_curve_indices.chunks(curve_cols).enumerate() {
            if row_idx > 0 {
                ui.add_space(gap);
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &idx in row_indices {
                    let csnap = snap
                        .curve_snaps
                        .iter()
                        .find(|s| s.name == cfg.curves[idx].name())
                        .cloned();
                    let all_curve_names = curve_names.clone();
                    ui.allocate_ui_with_layout(
                        Vec2::new(curve_card_w, 0.0),
                        Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(curve_card_w);
                            let (changed, remove) = draw_fan_curve_card(
                                ui,
                                idx,
                                &mut cfg.curves[idx],
                                csnap.as_ref(),
                                &snap.temp_sensors,
                                &all_curve_names,
                                curve_card_w,
                                is_tr,
                                &mut self.fan_dragging_point,
                                &mut self.fan_graph_dirty_pending,
                            );
                            if changed {
                                cfg_dirty = true;
                            }
                            if remove {
                                remove_curve_idx = Some(idx);
                            }
                        },
                    );
                }
            });
        }
        if let Some(idx) = remove_curve_idx {
            cfg.curves.remove(idx);
            cfg_dirty = true;
        }

        // Flush interactive graph drag when pointer releases
        let primary_down = ui.ctx().input(|i| i.pointer.primary_down());
        if !primary_down && (self.fan_dragging_point.is_some() || self.fan_graph_dirty_pending) {
            if let Some((cidx, _)) = self.fan_dragging_point.take() {
                if let Some(FanCurveConfig::Graph { points, .. }) = cfg.curves.get_mut(cidx) {
                    points.sort_by(|a, b| a.0.total_cmp(&b.0));
                }
            }
            if self.fan_graph_dirty_pending {
                self.fan_graph_dirty_pending = false;
                cfg_dirty = true;
            }
        }

        // Keep local snapshot in sync immediately during drag so points don't jump back
        snap.config = cfg.clone();
        self.fan_snap = Some(snap);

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

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new(if is_tr { "Kontrol Birimi:" } else { "Control Unit:" })
                        .size(12.0),
                );
                for (lbl, unit) in [("% PWM", FanControlUnit::Percent), ("RPM", FanControlUnit::Rpm)] {
                    let active = cfg.control_unit == unit;
                    let btn = egui::Button::new(
                        RichText::new(lbl).size(11.0).color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui
                        .add(btn)
                        .on_hover_text(if is_tr {
                            "Fan hızlarını % PWM veya RPM olarak göster/düzenle."
                        } else {
                            "Display and adjust fan speeds in % PWM or estimated RPM."
                        })
                        .clicked()
                        && !active
                    {
                        cfg.control_unit = unit;
                        changed = true;
                    }
                }
            });
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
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
                    "NVIDIA GPU Zero-RPM Override (<30% Auto)",
                ),
                (
                    &mut cfg.exclude_storage_and_ram_sensors,
                    if is_tr {
                        "USB/NVMe Depolama ve RAM Sensör Taramasını Hariç Tut (BSOD Koruması)"
                    } else {
                        "Exclude USB/NVMe Storage & Extra RAM Sensors (BSOD Protection)"
                    },
                ),
                (&mut cfg.enable_nvapi, "NVIDIA NVAPI Backend"),
                (&mut cfg.enable_nzxt, "NZXT Kraken USB HID Backend"),
                (&mut cfg.enable_pawnio, "PawnIO Super I/O & Intel CPU MSR Backend"),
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
                control_unit: Some(cfg.control_unit),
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

        // Handle dropped files & Ctrl+V clipboard fallback while modal is open
        if let Some(txt) = read_dropped_json_in_ctx(ctx) {
            self.fan_import_buf = txt;
            self.fan_import_status = Some((
                true,
                if is_tr {
                    "Dosya sürüklendi ve yüklendi — İçe Aktar'a tıklayın."
                } else {
                    "File dropped & loaded — click Import."
                }
                .to_string(),
            ));
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::V)) {
            if let Some(clip) = rgb_core::win_os::read_clipboard_text() {
                if !clip.trim().is_empty() && self.fan_import_buf.trim().is_empty() {
                    self.fan_import_buf = clip;
                }
            }
        }

        egui::Window::new(if is_tr {
            "FanControl (.json) İçe Aktar"
        } else {
            "Import FanControl (.json)"
        })
        .open(&mut open)
        .resizable(true)
        .default_width(560.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(if is_tr {
                    "Dosya seçin, pencereye sürükleyip bırakın veya panodan yapıştırın (güvenlik için Salt Okunur modda içe aktarılır):"
                } else {
                    "Browse for userConfig.json, drag & drop it here, or paste from clipboard (imported in safe Read-Only mode):"
                })
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Folder),
                    if is_tr { "Dosya Seç (.json)..." } else { "Browse .json File..." },
                    BtnStyle::SubtleCyan,
                    true,
                )
                .clicked()
                {
                    let title = if is_tr {
                        "FanControl JSON Dosyası Seç"
                    } else {
                        "Select FanControl JSON File"
                    };
                    self.worker.send(ApiCommand::BrowseFanJsonFile(title.to_string()));
                }
                if styled_icon_button(
                    ui,
                    None,
                    if is_tr { "Panodan Yapıştır" } else { "Paste from Clipboard" },
                    BtnStyle::Ghost,
                    true,
                )
                .clicked()
                {
                    match rgb_core::win_os::read_clipboard_text() {
                        Some(txt) if !txt.trim().is_empty() => {
                            self.fan_import_buf = txt;
                            self.fan_import_status = Some((
                                true,
                                if is_tr {
                                    "Panodan yapıştırıldı."
                                } else {
                                    "Pasted from clipboard."
                                }
                                .to_string(),
                            ));
                        }
                        _ => {
                            self.fan_import_status = Some((
                                false,
                                if is_tr {
                                    "Panoda metin bulunamadı."
                                } else {
                                    "No text found in clipboard."
                                }
                                .to_string(),
                            ));
                        }
                    }
                }
            });

            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.fan_import_buf)
                        .desired_rows(11)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
            });

            if let Some((ok, ref msg)) = self.fan_import_status {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(msg)
                        .size(11.5)
                        .color(if ok { EMERALD_SOFT } else { DANGER }),
                );
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if styled_icon_button(
                    ui,
                    None,
                    if is_tr { "İçe Aktar" } else { "Import" },
                    BtnStyle::PrimaryGradient,
                    !self.fan_import_buf.trim().is_empty() && !self.fan_import_pending,
                )
                .clicked()
                {
                    let payload = self.fan_import_buf.clone();
                    self.fan_import_pending = true;
                    self.fan_import_status = None;
                    self.worker.send(ApiCommand::ImportFanControl(payload));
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

fn read_dropped_json_in_ctx(ctx: &egui::Context) -> Option<String> {
    ctx.input(|i| {
        for f in &i.raw.dropped_files {
            if let Ok(txt) = std::fs::read_to_string(f.path()) {
                return Some(txt);
            }
            if let Ok(bytes) = f.bytes() {
                return Some(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
        None
    })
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_fan_control_card(
    ui: &mut egui::Ui,
    card: &ControlCardSnap,
    cfg: &mut FanPluginConfig,
    curve_names: &[String],
    width: f32,
    is_tr: bool,
    unit: FanControlUnit,
    test_pct: &mut f32,
    active_test: Option<&FanTestStatus>,
    pending_test: &mut Option<(String, Option<String>, Option<f32>, Option<u64>, bool)>,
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
    let inner_w = (width - 26.0).max(180.0);

    egui::Frame::NONE
        .fill(fill_col)
        .stroke(Stroke::new(1.0, border_col))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.spacing_mut().item_spacing.y = 6.0;

                let entry = ensure_control_entry(cfg, card);

                // Row 1: Toggle + truncated Nickname
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if pill_toggle_switch(ui, &mut entry.enabled, true).changed() {
                        dirty = true;
                    }
                    ui.add(
                        egui::Label::new(
                            RichText::new(&entry.nickname)
                                .size(13.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        )
                        .truncate(),
                    );
                });

                // Row 2: Backend badge + PWM % + RPM
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                    pill_badge(ui, &card.backend, CYAN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    let pct = card.measured_pct.unwrap_or(card.target_pct);
                    ui.label(
                        RichText::new(format!("{pct:.0}%"))
                            .size(19.0)
                            .strong()
                            .color(CYAN_SOFT),
                    );
                    if let Some(rpm) = card.rpm {
                        ui.label(
                            RichText::new(format!("{rpm:.0} RPM"))
                                .size(12.5)
                                .color(TEXT_PRIMARY),
                        );
                    }
                });

                // Row 3: Curve ComboBox constrained strictly inside inner_w
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new("Curve:").size(11.5).color(TEXT_MUTED));
                    let sel_text = entry
                        .selected_curve
                        .clone()
                        .unwrap_or_else(|| if is_tr { "Seçilmedi" } else { "None" }.into());
                    ComboBox::from_id_salt(format!("fan_curve_{}", card.id))
                        .width((inner_w - 58.0).max(110.0))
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

                // Row 4: Tuning Collapsible with constrained slider_width
                ui.collapsing(
                    if is_tr {
                        "Ayarlar (Step / Start / Stop)"
                    } else {
                        "Tuning (Step / Start / Stop)"
                    },
                    |ui| {
                        ui.spacing_mut().slider_width = (inner_w - 130.0).clamp(65.0, 170.0);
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
                            .add(
                                egui::Slider::new(&mut entry.step_up_pct_per_sec, 1.0..=25.0)
                                    .text("Step Up %/s"),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut entry.step_down_pct_per_sec, 1.0..=25.0)
                                    .text("Step Down %/s"),
                            )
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
                        if ui
                            .checkbox(
                                &mut entry.hidden,
                                if is_tr { "Kartı Gizle" } else { "Hide Card" },
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                    },
                );

                // Row 5: Per-Fan Tester & Identifier (supports % PWM or RPM)
                let is_testing_this = active_test
                    .is_some_and(|t| t.target_control_id.as_deref() == Some(card.id.as_str()));
                let is_pump = is_pump_control(&card.id, &entry.nickname);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    let cal = entry.calibration.clone();
                    let max_rpm = cal.iter().map(|p| p.1).fold(2500.0_f32, f32::max).max(800.0);
                    if unit == FanControlUnit::Rpm {
                        let mut rpm_t = pct_to_rpm(*test_pct, &cal, max_rpm);
                        if ui
                            .add(egui::Slider::new(&mut rpm_t, 0.0..=max_rpm).suffix(" RPM"))
                            .on_hover_text(if is_tr {
                                "Bu fan kanalını tek başına test etmek için hedef RPM."
                            } else {
                                "Target RPM to test this fan channel individually."
                            })
                            .changed()
                        {
                            *test_pct = rpm_to_pct(rpm_t, &cal, max_rpm);
                        }
                    } else {
                        ui.add(egui::Slider::new(test_pct, 0.0..=100.0).suffix("%"))
                            .on_hover_text(if is_tr {
                                "Bu fan kanalını tek başına test etmek için PWM %."
                            } else {
                                "Target PWM % to test this fan channel individually."
                            });
                    }
                    if is_pump {
                        pill_badge(ui, "Pump ≥40%", EMERALD_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    }
                    let btn_lbl = if is_testing_this {
                        if is_tr { "Durdur" } else { "Stop" }
                    } else {
                        "Test"
                    };
                    if ui
                        .small_button(btn_lbl)
                        .on_hover_text(if is_tr {
                            "Bu fanı 20 saniye boyunca seçilen hızda test eder."
                        } else {
                            "Tests this fan at the selected speed for 20s."
                        })
                        .clicked()
                    {
                        if is_testing_this {
                            *pending_test = Some(("stop".into(), None, None, None, false));
                        } else {
                            let safe_pct = if is_pump { test_pct.max(40.0) } else { *test_pct };
                            *pending_test = Some((
                                "single".into(),
                                Some(card.id.clone()),
                                Some(safe_pct),
                                Some(20),
                                false,
                            ));
                        }
                    }
                    if ui
                        .small_button(if is_tr { "Bul" } else { "Identify" })
                        .on_hover_text(if is_tr {
                            "Bu kanalı 8 saniye %85 hızına çıkarıp hangi fiziksel fanın RPM'i arttığını tespit eder."
                        } else {
                            "Spins this header to 85% for 8s and measures Δ RPM to identify the physical fan."
                        })
                        .clicked()
                    {
                        *pending_test = Some((
                            "identify".into(),
                            Some(card.id.clone()),
                            Some(85.0),
                            Some(8),
                            false,
                        ));
                    }
                });

                if card.failsafe_active {
                    ui.label(
                        RichText::new("FAIL-SAFE: Sensor missing -> BIOS/Auto")
                            .size(10.5)
                            .color(DANGER),
                    );
                } else if card.overridden_external {
                    let is_vbios = cfg.zero_rpm_override
                        && card.target_pct < 30.0
                        && card.id.starts_with("NVApiWrapper");
                    let warn_text = if is_vbios {
                        if is_tr {
                            "NVIDIA VBIOS tarafından geçersiz kılındı (<%30 Zero-RPM)"
                        } else {
                            "Overridden by NVIDIA VBIOS"
                        }
                    } else if is_tr {
                        "UYARI: Harici kontrolcü tarafından geçersiz kılındı"
                    } else {
                        "WARN: Overridden by external controller"
                    };
                    ui.label(RichText::new(warn_text).size(10.5).color(WARN_SOFT));
                }
            });
        });

    dirty
}

#[allow(clippy::too_many_arguments)]
fn draw_fan_curve_card(
    ui: &mut egui::Ui,
    curve_idx: usize,
    curve: &mut FanCurveConfig,
    snap: Option<&CurveSnap>,
    temps: &[crate::api::TempSensorSnap],
    all_curves: &[String],
    width: f32,
    is_tr: bool,
    dragging_pt: &mut Option<(usize, usize)>,
    graph_dirty_pending: &mut bool,
) -> (bool, bool) {
    let mut dirty = false;
    let mut remove = false;
    let inner_w = (width - 26.0).max(240.0);

    egui::Frame::NONE
        .fill(SURFACE_DEEP)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.spacing_mut().item_spacing.y = 6.0;

                match curve {
                    FanCurveConfig::Graph {
                        name,
                        temp_source_id,
                        points,
                        hysteresis,
                        ..
                    } => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(name.as_str()).size(13.5).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").clicked() {
                                    remove = true;
                                }
                                if let Some(out) = snap.and_then(|s| s.output_pct) {
                                    ui.label(
                                        RichText::new(format!("{out:.0}%"))
                                            .size(13.5)
                                            .strong()
                                            .color(CYAN_SOFT),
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
                                    t.temp_c
                                        .map(|c| format!("{c:.0}°C"))
                                        .unwrap_or_else(|| "--".into())
                                )
                            })
                            .unwrap_or_else(|| temp_source_id.clone());
                        ComboBox::from_id_salt(format!("curve_src_{name}_{curve_idx}"))
                            .width((inner_w - 6.0).max(160.0))
                            .selected_text(src_label)
                            .show_ui(ui, |ui| {
                                for t in temps {
                                    let lbl = format!(
                                        "{} ({})",
                                        t.name,
                                        t.temp_c
                                            .map(|c| format!("{c:.0}°C"))
                                            .unwrap_or_else(|| "--".into())
                                    );
                                    if ui
                                        .selectable_label(
                                            plugin_fan::engine::match_sensor_id(
                                                &t.id,
                                                temp_source_id,
                                            ),
                                            lbl,
                                        )
                                        .clicked()
                                    {
                                        *temp_source_id = t.id.clone();
                                        dirty = true;
                                    }
                                }
                            });

                        // Interactive 2D Curve Canvas (0..100°C x 0..100%)
                        let (outer_rect, resp) = ui.allocate_exact_size(
                            Vec2::new(inner_w, 150.0),
                            Sense::click_and_drag(),
                        );
                        ui.painter().rect_filled(
                            outer_rect,
                            CornerRadius::same(8),
                            SURFACE_ELEVATED,
                        );
                        let plot = Rect::from_min_max(
                            Pos2::new(outer_rect.left() + 30.0, outer_rect.top() + 10.0),
                            Pos2::new(outer_rect.right() - 12.0, outer_rect.bottom() - 20.0),
                        );

                        let to_screen = |t: f32, d: f32| -> Pos2 {
                            let x = plot.left() + (t.clamp(0.0, 100.0) / 100.0) * plot.width();
                            let y = plot.bottom() - (d.clamp(0.0, 100.0) / 100.0) * plot.height();
                            Pos2::new(x, y)
                        };
                        let from_screen = |p: Pos2| -> (f32, f32) {
                            let t = ((p.x - plot.left()) / plot.width().max(1.0) * 100.0)
                                .clamp(0.0, 100.0)
                                .round();
                            let d = ((plot.bottom() - p.y) / plot.height().max(1.0) * 100.0)
                                .clamp(0.0, 100.0)
                                .round();
                            (t, d)
                        };

                        // Grid lines & Axis labels
                        let grid_col = Color32::from_rgba_unmultiplied(148, 163, 184, 34);
                        for pct_mark in [0.0f32, 25.0, 50.0, 75.0, 100.0] {
                            let y = to_screen(0.0, pct_mark).y;
                            ui.painter().line_segment(
                                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                                Stroke::new(1.0, grid_col),
                            );
                            if pct_mark > 0.0 && pct_mark < 100.0 {
                                ui.painter().text(
                                    Pos2::new(plot.left() - 4.0, y),
                                    egui::Align2::RIGHT_CENTER,
                                    format!("{:.0}%", pct_mark),
                                    egui::FontId::proportional(9.5),
                                    TEXT_MUTED,
                                );
                            }
                        }
                        for temp_mark in [20.0f32, 40.0, 60.0, 80.0, 100.0] {
                            let x = to_screen(temp_mark, 0.0).x;
                            ui.painter().line_segment(
                                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                                Stroke::new(1.0, grid_col),
                            );
                            ui.painter().text(
                                Pos2::new(x, plot.bottom() + 4.0),
                                egui::Align2::CENTER_TOP,
                                format!("{:.0}°", temp_mark),
                                egui::FontId::proportional(9.5),
                                TEXT_MUTED,
                            );
                        }

                        // Curve polyline & sorted points for rendering
                        let mut sorted: Vec<(usize, f32, f32)> = points
                            .iter()
                            .enumerate()
                            .map(|(i, &(t, d))| (i, t, d))
                            .collect();
                        sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
                        if sorted.len() >= 2 {
                            let line_pts: Vec<Pos2> =
                                sorted.iter().map(|&(_, t, d)| to_screen(t, d)).collect();
                            ui.painter()
                                .add(egui::Shape::line(line_pts, Stroke::new(2.0, CYAN)));
                        }

                        // Live operating temp marker
                        if let (Some(t), Some(d)) = (
                            snap.and_then(|s| s.input_temp_c),
                            snap.and_then(|s| s.output_pct),
                        ) {
                            let live_pos = to_screen(t, d);
                            ui.painter().line_segment(
                                [
                                    Pos2::new(live_pos.x, plot.top()),
                                    Pos2::new(live_pos.x, plot.bottom()),
                                ],
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(250, 204, 21, 90),
                                ),
                            );
                            ui.painter().circle_filled(live_pos, 5.0, WARN_SOFT);
                        }

                        // Interactive handle interactions
                        if resp.drag_started_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some((best_i, _)) = points
                                    .iter()
                                    .enumerate()
                                    .map(|(i, &(t, d))| (i, to_screen(t, d).distance(pos)))
                                    .min_by(|a, b| a.1.total_cmp(&b.1))
                                    .filter(|&(_, dist)| dist <= 16.0)
                                {
                                    *dragging_pt = Some((curve_idx, best_i));
                                }
                            }
                        }
                        if let Some((dc, dp)) = *dragging_pt {
                            if dc == curve_idx && resp.dragged_by(egui::PointerButton::Primary) {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    if let Some(pt) = points.get_mut(dp) {
                                        *pt = from_screen(pos);
                                        *graph_dirty_pending = true;
                                    }
                                }
                            }
                        }
                        if resp.double_clicked() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if plot.contains(pos) {
                                    points.push(from_screen(pos));
                                    points.sort_by(|a, b| a.0.total_cmp(&b.0));
                                    dirty = true;
                                }
                            }
                        }
                        if resp.secondary_clicked() && points.len() > 2 {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some((best_i, _)) = points
                                    .iter()
                                    .enumerate()
                                    .map(|(i, &(t, d))| (i, to_screen(t, d).distance(pos)))
                                    .min_by(|a, b| a.1.total_cmp(&b.1))
                                    .filter(|&(_, dist)| dist <= 14.0)
                                {
                                    points.remove(best_i);
                                    dirty = true;
                                }
                            }
                        }

                        // Draw interactive control point circles
                        let hover_pos = resp.hover_pos();
                        for (i, &(t, d)) in points.iter().enumerate() {
                            let c = to_screen(t, d);
                            let is_active = *dragging_pt == Some((curve_idx, i))
                                || hover_pos.is_some_and(|hp| hp.distance(c) <= 12.0);
                            ui.painter().circle_filled(
                                c,
                                if is_active { 6.5 } else { 4.5 },
                                if is_active { Color32::WHITE } else { CYAN_SOFT },
                            );
                            ui.painter().circle_stroke(
                                c,
                                if is_active { 6.5 } else { 4.5 },
                                Stroke::new(1.5, CYAN),
                            );
                        }

                        ui.label(
                            RichText::new(if is_tr {
                                "Noktaları sürükle · Çift tık: ekle · Sağ tık: sil"
                            } else {
                                "Drag points · Double-click: add · Right-click: remove"
                            })
                            .size(10.0)
                            .color(TEXT_MUTED),
                        );

                        ui.collapsing(
                            if is_tr {
                                "Noktalar & Histerezis"
                            } else {
                                "Points & Hysteresis"
                            },
                            |ui| {
                                ui.spacing_mut().slider_width = (inner_w - 130.0).clamp(70.0, 200.0);
                                let mut remove_pt: Option<usize> = None;
                                let pt_count = points.len();
                                for (i, pt) in points.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("#{}:", i + 1));
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut pt.0)
                                                    .range(0.0..=100.0)
                                                    .suffix("°C"),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut pt.1)
                                                    .range(0.0..=100.0)
                                                    .suffix("%"),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        if pt_count > 2 && ui.small_button("×").clicked() {
                                            remove_pt = Some(i);
                                        }
                                    });
                                }
                                if let Some(ri) = remove_pt {
                                    points.remove(ri);
                                    dirty = true;
                                }
                                if ui.small_button("+ Point").clicked() {
                                    points.push((75.0, 75.0));
                                    points.sort_by(|a, b| a.0.total_cmp(&b.0));
                                    dirty = true;
                                }
                                if ui
                                    .add(
                                        egui::Slider::new(&mut hysteresis.up_c, 0.0..=10.0)
                                            .text("Hyst Up °C"),
                                    )
                                    .changed()
                                {
                                    dirty = true;
                                }
                                if ui
                                    .add(
                                        egui::Slider::new(&mut hysteresis.down_c, 0.0..=15.0)
                                            .text("Hyst Down °C"),
                                    )
                                    .changed()
                                {
                                    dirty = true;
                                }
                            },
                        );
                    }
                    FanCurveConfig::Mix {
                        name,
                        function,
                        curve_names,
                        ..
                    } => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("Mix: {name}")).size(13.5).strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").clicked() {
                                    remove = true;
                                }
                                if let Some(out) = snap.and_then(|s| s.output_pct) {
                                    ui.label(
                                        RichText::new(format!("{out:.0}%"))
                                            .size(13.5)
                                            .strong()
                                            .color(CYAN_SOFT),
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
                        ComboBox::from_id_salt(format!("mix_add_{name}_{curve_idx}"))
                            .width((inner_w - 6.0).max(160.0))
                            .selected_text(if is_tr {
                                "Eğri ekle/çıkar..."
                            } else {
                                "Toggle member curve..."
                            })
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
        });

    (dirty, remove)
}
