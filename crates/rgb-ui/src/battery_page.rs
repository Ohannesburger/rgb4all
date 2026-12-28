use crate::api::{ApiCommand, BatteryChargeState, BatteryDeviceCard, BatteryPluginConfigPatch};
use crate::app::RgbUiApp;
use crate::i18n::tr;
use crate::theme::{
    glass_frame, icon_pill_badge, pill_badge, styled_icon_button, BtnStyle, VectorIcon,
    BORDER_SUBTLE, CYAN, CYAN_SOFT, DANGER, EMERALD, EMERALD_SOFT, SURFACE_DEEP,
    SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, WARN_SOFT,
};
use eframe::egui::{self, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};

impl RgbUiApp {
    pub fn draw_battery_page(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let is_tr = matches!(lang, crate::i18n::Lang::Tr);
        let installed = self
            .battery_snap
            .as_ref()
            .map(|s| s.config.installed)
            .unwrap_or_else(|| {
                self.status
                    .as_ref()
                    .is_some_and(|st| st.plugins.battery_installed)
            });

        if !installed {
            glass_frame().show(ui, |ui| {
                let w = ui.available_width();
                ui.set_min_width(w);
                ui.set_max_width(w);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr(lang, "bat_title")).size(16.0).strong());
                    pill_badge(
                        ui,
                        tr(lang, "plugin_needs_install"),
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 100),
                    );
                });
                ui.add_space(6.0);
                ui.label(RichText::new(tr(lang, "bat_desc")).size(12.5).color(TEXT_MUTED));
                ui.add_space(10.0);
                for bullet in [
                    if is_tr {
                        "• Logitech HID++ (G915 TKL, G903, Superlight, MX Master, Bolt/Unifying) + Razer kablosuz pil okuma"
                    } else {
                        "• Logitech HID++ (G915 TKL, G903, Superlight, MX Master, Bolt/Unifying) + Razer wireless battery monitoring"
                    },
                    if is_tr {
                        "• Akıllı Uyku Algılama: uyuyan fareyi uyandırmaz, son bilinen % değerini korur"
                    } else {
                        "• Smart Sleep Detection: never force-wakes sleeping mice; retains last known %"
                    },
                    if is_tr {
                        "• 24 saatlik tüketim grafiği, saatlik düşüş oranı (%/saat), kalan süre tahmini ve sistem tepsisi özeti"
                    } else {
                        "• 24h drain sparkline, %/hr drain rate, estimated hours remaining & tray tooltip summary"
                    },
                    if is_tr {
                        "• Kurulmadığı sürece arka planda %0 CPU / %0 RAM tüketir"
                    } else {
                        "• 0% CPU / 0% RAM background overhead until installed"
                    },
                ] {
                    ui.label(RichText::new(bullet).size(12.0).color(TEXT_PRIMARY));
                }
                ui.add_space(12.0);
                if styled_icon_button(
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
            return;
        }

        let Some(snap) = self.battery_snap.clone() else {
            self.worker.send(ApiCommand::FetchBattery);
            glass_frame().show(ui, |ui| {
                ui.label(RichText::new("Loading Battery Dashboard...").color(TEXT_MUTED));
            });
            return;
        };

        // Summary Header
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new(tr(lang, "bat_title")).size(15.0).strong());
                if let Some(low) = snap.lowest_percent {
                    let col = battery_color(low);
                    pill_badge(ui, &format!("Min: {low}%"), col, SURFACE_ELEVATED, BORDER_SUBTLE);
                }
                if snap.charging_count > 0 {
                    icon_pill_badge(
                        ui,
                        VectorIcon::Bolt,
                        &format!("Charging: {}", snap.charging_count),
                        EMERALD_SOFT,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 80),
                    );
                }
                let t_sec = ui.input(|i| i.time as f32);
                let spin_angle = self.spin_millirad(t_sec);
                if self.refreshing_devices {
                    ui.ctx().request_repaint();
                }
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Refresh { spin_angle }),
                    tr(lang, "refresh"),
                    BtnStyle::Ghost,
                    self.daemon_online && !self.refreshing_devices,
                )
                .clicked()
                {
                    self.refreshing_devices = true;
                    self.worker.send(ApiCommand::RefreshBattery);
                }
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
            });
            ui.add_space(4.0);
            let poll_sec = snap.config.poll_interval_sec;
            ui.label(
                RichText::new(if is_tr {
                    format!("Not: Cihaz pil durumları yaklaşık {poll_sec} saniyede bir otomatik güncellenir. (Logitech HID++, PRO X Kulaklık, MX Master, Sony DualSense)")
                } else {
                    format!("Note: Device battery states update automatically approximately every {poll_sec} seconds. (Logitech HID++, PRO X Headset, MX Master, Sony DualSense)")
                })
                .size(11.0)
                .color(TEXT_MUTED),
            );
        });

        if snap.devices.is_empty() {
            glass_frame().show(ui, |ui| {
                let w = ui.available_width();
                ui.set_min_width(w);
                ui.set_max_width(w);
                ui.label(RichText::new(tr(lang, "bat_empty")).size(12.5).color(TEXT_MUTED));
            });
            return;
        }

        let now_epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let (active_devices, passive_devices): (Vec<_>, Vec<_>) =
            snap.devices.iter().cloned().partition(|card| {
                card.state != BatteryChargeState::Offline
                    && (card.last_seen_epoch_sec == 0
                        || now_epoch.saturating_sub(card.last_seen_epoch_sec) <= 86_400)
            });

        // Responsive Grid of Battery Cards (strictly top_down per cell so cards never overflow)
        let avail_w = ui.available_width();
        let cols = if avail_w >= 1020.0 {
            3
        } else if avail_w >= 620.0 {
            2
        } else {
            1
        };
        let gap = 10.0;
        let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).max(220.0);

        if active_devices.is_empty() {
            glass_frame().show(ui, |ui| {
                let w = ui.available_width();
                ui.set_min_width(w);
                ui.set_max_width(w);
                ui.label(
                    RichText::new(if is_tr {
                        "Şu anda aktif veya son 24 saatte bağlı kablosuz cihaz yok."
                    } else {
                        "No wireless devices active or seen in the last 24 hours."
                    })
                    .size(12.5)
                    .color(TEXT_MUTED),
                );
            });
        } else {
            for (row_idx, row) in active_devices.chunks(cols).enumerate() {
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
                                draw_battery_card(ui, card, card_w, is_tr);
                            },
                        );
                    }
                });
            }
        }

        if !passive_devices.is_empty() {
            ui.add_space(10.0);
            let hdr = format!(
                "{} ({})",
                if is_tr {
                    "Pasif Cihazlar (24 saatten eski / çevrimdışı)"
                } else {
                    "Passive Devices (>24h / Offline)"
                },
                passive_devices.len()
            );
            egui::CollapsingHeader::new(RichText::new(hdr).size(12.5).color(TEXT_MUTED))
                .id_salt("passive_battery_devices_section")
                .default_open(false)
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    for (row_idx, row) in passive_devices.chunks(cols).enumerate() {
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
                                        draw_battery_card(ui, card, card_w, is_tr);
                                    },
                                );
                            }
                        });
                    }
                });
        }
    }

    pub fn draw_battery_settings_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let is_tr = matches!(lang, crate::i18n::Lang::Tr);
        let Some(snap) = self.battery_snap.clone() else {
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
                RichText::new(tr(lang, "bat_settings_title"))
                    .size(13.5)
                    .strong()
                    .color(CYAN_SOFT),
            );
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new(if is_tr { "Tarama Aralığı:" } else { "Poll Interval:" })
                        .size(12.0),
                );
                for sec in [30u32, 60, 120, 300] {
                    let active = cfg.poll_interval_sec == sec;
                    let btn = egui::Button::new(
                        RichText::new(format!("{sec}s")).size(11.0).color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() && !active {
                        cfg.poll_interval_sec = sec;
                        changed = true;
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new(if is_tr {
                        "Düşük Pil Eşiği:"
                    } else {
                        "Low Battery Alert:"
                    })
                    .size(12.0),
                );
                if ui
                    .add(egui::Slider::new(&mut cfg.low_battery_threshold, 5..=50).suffix("%"))
                    .changed()
                {
                    changed = true;
                }
            });

            for (val, label) in [
                (
                    &mut cfg.smart_sleep_detection,
                    if is_tr {
                        "Akıllı Uyku Algılama (uyuyan fareyi uyandırma)"
                    } else {
                        "Smart Sleep Detection (preserve last % without waking mouse)"
                    },
                ),
                (
                    &mut cfg.show_in_tray_tooltip,
                    if is_tr {
                        "Sistem Tepsisi İpucunda Pil Özeti Göster"
                    } else {
                        "Show Battery Summary in System Tray Tooltip"
                    },
                ),
                (
                    &mut cfg.hide_wired_devices,
                    if is_tr {
                        "Kablolu Bağlı Cihazları Gizle"
                    } else {
                        "Hide Wired Devices"
                    },
                ),
            ] {
                if ui
                    .checkbox(val, label)
                    .on_hover_text(if is_tr {
                        "Pil izleme davranışını ve tepsi bildirim tercihini ayarlar."
                    } else {
                        "Controls battery polling behavior and system tray visibility."
                    })
                    .changed()
                {
                    changed = true;
                }
            }
        });

        if changed {
            self.worker.send(ApiCommand::UpdateBatteryConfig(BatteryPluginConfigPatch {
                poll_interval_sec: Some(cfg.poll_interval_sec),
                low_battery_threshold: Some(cfg.low_battery_threshold),
                smart_sleep_detection: Some(cfg.smart_sleep_detection),
                show_in_tray_tooltip: Some(cfg.show_in_tray_tooltip),
                hide_wired_devices: Some(cfg.hide_wired_devices),
                ..Default::default()
            }));
        }
    }
}

fn draw_battery_card(ui: &mut egui::Ui, card: &BatteryDeviceCard, width: f32, is_tr: bool) {
    let border_col = if card.low_battery_alert {
        DANGER
    } else if matches!(card.state, BatteryChargeState::Charging | BatteryChargeState::Full) {
        EMERALD
    } else {
        BORDER_SUBTLE
    };
    let inner_w = (width - 26.0).max(170.0);

    egui::Frame::NONE
        .fill(SURFACE_DEEP)
        .stroke(Stroke::new(1.0, border_col))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.spacing_mut().item_spacing.y = 6.0;

                // Row 1: Device Name (truncated cleanly)
                ui.add(
                    egui::Label::new(
                        RichText::new(&card.name)
                            .size(13.5)
                            .strong()
                            .color(TEXT_PRIMARY),
                    )
                    .truncate(),
                );

                // Row 2: Connection + State pills
                let st_txt = match card.state {
                    BatteryChargeState::Charging => {
                        if is_tr { "Şarj Oluyor" } else { "Charging" }
                    }
                    BatteryChargeState::Full => {
                        if is_tr { "Tam Dolu" } else { "Full" }
                    }
                    BatteryChargeState::Sleeping => {
                        if is_tr { "Uykuda (Son Bilinen)" } else { "Sleeping (Last Known)" }
                    }
                    BatteryChargeState::Wired => {
                        if is_tr { "Kablolu" } else { "Wired" }
                    }
                    BatteryChargeState::Offline => {
                        if is_tr { "Çevrimdışı" } else { "Offline" }
                    }
                    BatteryChargeState::Discharging => {
                        if is_tr { "Pilde" } else { "Discharging" }
                    }
                };
                let st_col = match card.state {
                    BatteryChargeState::Charging | BatteryChargeState::Full => EMERALD_SOFT,
                    BatteryChargeState::Sleeping => WARN_SOFT,
                    _ => TEXT_MUTED,
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    pill_badge(ui, &card.connection, CYAN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    pill_badge(ui, st_txt, st_col, SURFACE_ELEVATED, BORDER_SUBTLE);
                });

                // Row 3: Big Percentage + Voltage
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let pct_txt = card
                        .percent
                        .map(|p| format!("{p}%"))
                        .unwrap_or_else(|| "--%".into());
                    let pct_col = card.percent.map(battery_color).unwrap_or(TEXT_MUTED);
                    ui.label(RichText::new(pct_txt).size(26.0).strong().color(pct_col));
                    if let Some(mv) = card.voltage_mv {
                        ui.label(RichText::new(format!("{mv} mV")).size(12.0).color(TEXT_MUTED));
                    }
                });

                // Row 4: Segmented Battery Progress Bar
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(inner_w, 8.0), Sense::hover());
                let pct_f = card.percent.unwrap_or(0) as f32 / 100.0;
                ui.painter()
                    .rect_filled(bar_rect, CornerRadius::same(4), SURFACE_ELEVATED);
                let fill_rect = Rect::from_min_size(
                    bar_rect.min,
                    Vec2::new(bar_rect.width() * pct_f.clamp(0.0, 1.0), bar_rect.height()),
                );
                ui.painter().rect_filled(
                    fill_rect,
                    CornerRadius::same(4),
                    card.percent.map(battery_color).unwrap_or(TEXT_MUTED),
                );

                // Row 5: 24h Drain Sparkline
                let (spark_rect, _) =
                    ui.allocate_exact_size(Vec2::new(inner_w, 32.0), Sense::hover());
                ui.painter()
                    .rect_filled(spark_rect, CornerRadius::same(6), SURFACE_ELEVATED);
                if card.history.len() >= 2 {
                    let n = card.history.len();
                    let mut pts = Vec::with_capacity(n);
                    for (i, &(_, p)) in card.history.iter().enumerate() {
                        let x = spark_rect.left()
                            + 5.0
                            + (i as f32 / (n - 1) as f32) * (spark_rect.width() - 10.0);
                        let y = spark_rect.bottom()
                            - 5.0
                            - (p as f32 / 100.0) * (spark_rect.height() - 10.0);
                        pts.push(Pos2::new(x, y));
                    }
                    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.6, CYAN)));
                } else {
                    ui.painter().text(
                        spark_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        if is_tr {
                            "24s pil geçmişi toplanıyor..."
                        } else {
                            "Collecting 24h battery history..."
                        },
                        egui::FontId::proportional(10.5),
                        TEXT_MUTED,
                    );
                }

                if let (Some(rate), Some(hrs)) = (card.drain_pct_per_hr, card.est_hours_left) {
                    ui.label(
                        RichText::new(if is_tr {
                            format!("Tüketim: ~{rate:.1}%/saat · Kalan: ~{hrs:.1} saat")
                        } else {
                            format!("Drain: ~{rate:.1}%/hr · Est. left: ~{hrs:.1}h")
                        })
                        .size(10.5)
                        .color(TEXT_MUTED),
                    );
                }
            });
        });
}

fn battery_color(pct: u8) -> Color32 {
    if pct <= 15 {
        DANGER
    } else if pct <= 35 {
        WARN_SOFT
    } else {
        EMERALD
    }
}
