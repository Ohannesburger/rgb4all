use crate::api::{ApiCommand, HaEntityCard, HaPluginConfigPatch, HaProfileRule};
use crate::app::RgbUiApp;
use crate::i18n::tr;
use crate::theme::{
    glass_frame, heart_icon_button, icon_pill_badge, pill_badge, styled_icon_button, BtnStyle,
    VectorIcon, BORDER_SUBTLE, CYAN, CYAN_SOFT, EMERALD_SOFT, SURFACE_DEEP, SURFACE_ELEVATED,
    TEXT_MUTED, WARN_SOFT,
};
use eframe::egui::{self, Color32, ComboBox, CornerRadius, Layout, RichText, Stroke, Vec2};

impl RgbUiApp {
    pub fn draw_ha_page(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let is_tr = matches!(lang, crate::i18n::Lang::Tr);
        let installed = self
            .ha_snap
            .as_ref()
            .map(|s| s.config.installed)
            .unwrap_or_else(|| self.status.as_ref().is_some_and(|st| st.plugins.ha_installed));

        if !installed {
            glass_frame().show(ui, |ui| {
                let w = ui.available_width();
                ui.set_min_width(w);
                ui.set_max_width(w);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Home Assistant").size(16.0).strong());
                    pill_badge(
                        ui,
                        tr(lang, "plugin_needs_install"),
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 100),
                    );
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(if is_tr {
                        "Çift yönlü Home Assistant entegrasyonu: favori ışıklarınızı PC ile eşitleyin, PC sıcaklıklarını, fan profillerini ve pil durumlarını MQTT Auto-Discovery ile HA paneline açın."
                    } else {
                        "Bidirectional Home Assistant bridge: sync favorite lights with your PC, and expose PC temps, fan presets, RGB profiles & batteries to HA via MQTT Auto-Discovery."
                    })
                    .size(12.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(12.0);
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Home),
                    tr(lang, "plugin_install_btn"),
                    BtnStyle::PrimaryGradient,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::InstallHa);
                }
            });
            return;
        }

        let Some(snap) = self.ha_snap.clone() else {
            self.worker.send(ApiCommand::FetchHa);
            glass_frame().show(ui, |ui| {
                ui.label(RichText::new("Loading Home Assistant...").color(TEXT_MUTED));
            });
            return;
        };

        let should_poll = self.daemon_online
            && snap.config.installed
            && !snap.config.ha_token.trim().is_empty()
            && self
                .last_ha_poll
                .is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(4));
        if should_poll {
            self.last_ha_poll = Some(std::time::Instant::now());
            if snap.entities.is_empty() {
                self.worker.send(ApiCommand::RefreshHa);
            } else {
                self.worker.send(ApiCommand::FetchHa);
            }
        }

        // 1. Connection & MQTT Bridge Card
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new("Home Assistant Bridge").size(15.0).strong());
                if snap.ha_connected {
                    icon_pill_badge(
                        ui,
                        VectorIcon::Check,
                        "HA Connected",
                        EMERALD_SOFT,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 24),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 80),
                    );
                } else {
                    pill_badge(
                        ui,
                        "HA Disconnected",
                        WARN_SOFT,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 24),
                        Color32::from_rgba_unmultiplied(245, 158, 11, 95),
                    );
                }
                if snap.config.mqtt_enabled {
                    let lbl = if snap.mqtt_connected { "MQTT Active" } else { "MQTT Offline" };
                    let col = if snap.mqtt_connected { EMERALD_SOFT } else { WARN_SOFT };
                    pill_badge(ui, lbl, col, SURFACE_ELEVATED, BORDER_SUBTLE);
                }
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Refresh { spin_angle: 0 }),
                    tr(lang, "refresh"),
                    BtnStyle::Ghost,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::RefreshHa);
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
                    self.worker.send(ApiCommand::UninstallHa);
                }
            });

            if let Some(ref err) = snap.last_error {
                ui.add_space(4.0);
                ui.label(RichText::new(err).size(11.5).color(WARN_SOFT));
            }

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                ui.label(RichText::new("HA URL:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_url_input)
                        .desired_width(210.0)
                        .hint_text("http://192.168.31.17:8123"),
                );
                if ui.small_button(if is_tr { "Yapıştır" } else { "Paste" }).clicked() {
                    if let Some(clip) = rgb_core::win_os::read_clipboard_text() {
                        self.ha_url_input = clip.trim().to_string();
                    }
                }
                ui.label(RichText::new("Token:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_token_input)
                        .password(true)
                        .desired_width(200.0)
                        .hint_text(if snap.has_token {
                            "(Saved — blank to keep)"
                        } else {
                            "Long-Lived Access Token"
                        }),
                );
                if ui.small_button(if is_tr { "Yapıştır" } else { "Paste" }).clicked() {
                    if let Some(clip) = rgb_core::win_os::read_clipboard_text() {
                        self.ha_token_input = clip.trim().to_string();
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.checkbox(&mut self.ha_mqtt_enabled_draft, "MQTT Auto-Discovery");
                ui.label(RichText::new("Broker:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_host_input)
                        .desired_width(135.0)
                        .hint_text("192.168.31.17"),
                );
                ui.label(RichText::new("Port:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_port_input)
                        .desired_width(55.0)
                        .hint_text("1883"),
                );
                ui.label(RichText::new("User:").size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.ha_mqtt_user_input).desired_width(85.0));
                ui.label(RichText::new("Pass:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_pass_input)
                        .password(true)
                        .desired_width(90.0)
                        .hint_text(if snap.has_mqtt_pass { "(Saved)" } else { "" }),
                );
            });

            ui.add_space(8.0);
            let mut expose_rgb = snap.config.expose_rgb;
            let mut expose_fan = snap.config.expose_fan;
            let mut expose_temps = snap.config.expose_temps;
            let mut expose_battery = snap.config.expose_battery;
            let mut sync_lights = snap.config.sync_lights_enabled;
            let mut exp_changed = false;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 4.0);
                if ui.checkbox(&mut sync_lights, if is_tr { "Oda Işıklarını Eşitle" } else { "Sync Room Lights" }).changed() {
                    exp_changed = true;
                }
                if ui.checkbox(&mut expose_rgb, "Expose RGB").changed() { exp_changed = true; }
                if ui.checkbox(&mut expose_fan, "Expose Fans").changed() { exp_changed = true; }
                if ui.checkbox(&mut expose_temps, "Expose Temps").changed() { exp_changed = true; }
                if ui.checkbox(&mut expose_battery, "Expose Batteries").changed() { exp_changed = true; }
                if styled_icon_button(
                    ui,
                    Some(VectorIcon::Check),
                    if is_tr { "Kaydet & Bağlan" } else { "Save & Connect" },
                    BtnStyle::PrimaryGradient,
                    self.daemon_online,
                )
                .clicked()
                    || exp_changed
                {
                    let port = self.ha_mqtt_port_input.trim().parse::<u16>().unwrap_or(1883);
                    self.worker.send(ApiCommand::UpdateHaConfig(HaPluginConfigPatch {
                        ha_url: Some(self.ha_url_input.clone()),
                        ha_token: if self.ha_token_input.trim().is_empty() {
                            None
                        } else {
                            Some(self.ha_token_input.clone())
                        },
                        sync_lights_enabled: Some(sync_lights),
                        mqtt_enabled: Some(self.ha_mqtt_enabled_draft),
                        mqtt_host: Some(self.ha_mqtt_host_input.clone()),
                        mqtt_port: Some(port),
                        mqtt_user: Some(self.ha_mqtt_user_input.clone()),
                        mqtt_pass: if self.ha_mqtt_pass_input.trim().is_empty() {
                            None
                        } else {
                            Some(self.ha_mqtt_pass_input.clone())
                        },
                        expose_rgb: Some(expose_rgb),
                        expose_fan: Some(expose_fan),
                        expose_temps: Some(expose_temps),
                        expose_battery: Some(expose_battery),
                        ..Default::default()
                    }));
                    self.ha_token_input.clear();
                    self.ha_mqtt_pass_input.clear();
                }
                if styled_icon_button(
                    ui,
                    None,
                    if is_tr {
                        "HA Ayarlarını Dışa Aktar"
                    } else {
                        "Export HA Config"
                    },
                    BtnStyle::Ghost,
                    self.daemon_online,
                )
                .clicked()
                {
                    self.worker.send(ApiCommand::ExportHaConfigFile);
                }
            });
            if let Some((ok, ref msg)) = self.ha_export_status {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(msg).size(11.0).color(if ok {
                        EMERALD_SOFT
                    } else {
                        crate::theme::DANGER
                    }),
                );
            }
        });

        // 2. Curated HA Entities Panel (Favorites / RGB Lights / Switches & Fans / Scenes / Browse All)
        let mut next_favs = snap.config.favorite_entity_ids.clone();
        let mut next_rgb = snap.config.rgb_light_entity_ids.clone();
        let mut next_sw = snap.config.switch_fan_entity_ids.clone();
        let mut next_synced = snap.config.synced_entity_ids.clone();
        let mut lists_dirty = false;

        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for (code, lbl) in [
                    (0u8, format!("Favorites ({})", next_favs.len())),
                    (1u8, format!("RGB Lights ({})", if next_rgb.is_empty() { snap.entities.iter().filter(|e| e.domain == "light" && e.supports_rgb).count() } else { next_rgb.len() })),
                    (2u8, format!("Switches & Fans ({})", next_sw.len())),
                    (3u8, "Scenes".to_string()),
                    (4u8, format!("Browse All ({})", snap.entities.len())),
                ] {
                    let active = self.ha_entity_filter == code;
                    let clicked = if code == 0 {
                        styled_icon_button(
                            ui,
                            Some(VectorIcon::Heart { filled: true }),
                            &lbl,
                            if active {
                                BtnStyle::PrimaryGradient
                            } else {
                                BtnStyle::Ghost
                            },
                            true,
                        )
                        .clicked()
                    } else {
                        let btn = egui::Button::new(
                            RichText::new(lbl).size(11.0).color(if active {
                                Color32::from_rgb(5, 17, 29)
                            } else {
                                TEXT_MUTED
                            }),
                        )
                        .fill(if active { CYAN } else { SURFACE_ELEVATED })
                        .corner_radius(CornerRadius::same(255));
                        ui.add(btn).clicked()
                    };
                    if clicked {
                        self.ha_entity_filter = code;
                        self.ha_add_picker_target = None;
                    }
                }

                // Context-aware "+ Add Device" button for curated tabs
                let add_target = match self.ha_entity_filter {
                    0 => Some("fav"),
                    1 => Some("rgb"),
                    2 => Some("switch_fan"),
                    _ => None,
                };
                if let Some(t) = add_target {
                    if styled_icon_button(
                        ui,
                        None,
                        if is_tr { "+ Cihaz Ekle" } else { "+ Add Device" },
                        BtnStyle::SubtleCyan,
                        !snap.entities.is_empty(),
                    )
                    .on_hover_text(if is_tr {
                        "Tüm HA cihazlarından (RGB olmasa bile) bu panele cihaz seçip ekleyin."
                    } else {
                        "Pick any Home Assistant entity (including non-RGB lights & switches) to add here."
                    })
                    .clicked()
                    {
                        self.ha_add_picker_target = if self.ha_add_picker_target.as_deref() == Some(t) {
                            None
                        } else {
                            Some(t.to_string())
                        };
                    }
                }
            });

            // Search bar when in "Browse All" or when "+ Add Device" picker is open
            let show_picker = self.ha_add_picker_target.is_some();
            if show_picker || self.ha_entity_filter == 4 {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(if is_tr { "Ara:" } else { "Search:" }).size(12.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.ha_search_query)
                            .desired_width(240.0)
                            .hint_text("hall, bedroom, h60b0, ambilight..."),
                    );
                    if show_picker && ui.small_button(if is_tr { "Kapat" } else { "Close Picker" }).clicked() {
                        self.ha_add_picker_target = None;
                    }
                });
            }

            // Inline searchable "+ Add Device" picker panel
            if let Some(ref target) = self.ha_add_picker_target.clone() {
                ui.add_space(6.0);
                let q = self.ha_search_query.trim().to_ascii_lowercase();
                let list_ref = match target.as_str() {
                    "fav" => &mut next_favs,
                    "rgb" => &mut next_rgb,
                    _ => &mut next_sw,
                };
                egui::Frame::NONE
                    .fill(SURFACE_DEEP)
                    .stroke(Stroke::new(1.0, CYAN))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} → {}",
                                if is_tr { "Cihaz Seç" } else { "Add Entity" },
                                match target.as_str() {
                                    "fav" => "Favorites",
                                    "rgb" => "RGB Lights",
                                    _ => "Switches & Fans",
                                }
                            ))
                            .size(12.0)
                            .strong()
                            .color(CYAN_SOFT),
                        );
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("ha_add_picker_scroll")
                            .max_height(210.0)
                            .show(ui, |ui| {
                                let matches: Vec<&HaEntityCard> = snap
                                    .entities
                                    .iter()
                                    .filter(|e| {
                                        q.is_empty()
                                            || e.friendly_name.to_ascii_lowercase().contains(&q)
                                            || e.entity_id.to_ascii_lowercase().contains(&q)
                                    })
                                    .take(40)
                                    .collect();
                                for ent in matches {
                                    let added = list_ref.contains(&ent.entity_id);
                                    ui.horizontal_wrapped(|ui| {
                                        let lbl = if added { "✓ Added" } else { "+ Add" };
                                        let btn = egui::Button::new(
                                            RichText::new(lbl).size(10.5).color(if added {
                                                Color32::from_rgb(5, 17, 29)
                                            } else {
                                                CYAN_SOFT
                                            }),
                                        )
                                        .fill(if added { EMERALD_SOFT } else { SURFACE_ELEVATED })
                                        .corner_radius(CornerRadius::same(255));
                                        if ui.add(btn).clicked() {
                                            if added {
                                                list_ref.retain(|x| x != &ent.entity_id);
                                            } else {
                                                list_ref.push(ent.entity_id.clone());
                                            }
                                            lists_dirty = true;
                                        }
                                        ui.label(RichText::new(&ent.friendly_name).size(12.0).strong());
                                        ui.label(
                                            RichText::new(format!("({})", ent.entity_id))
                                                .size(10.5)
                                                .color(TEXT_MUTED),
                                        );
                                    });
                                }
                            });
                    });
            }

            ui.add_space(8.0);
            let q = self.ha_search_query.trim().to_ascii_lowercase();
            let filtered: Vec<HaEntityCard> = snap
                .entities
                .iter()
                .filter(|e| match self.ha_entity_filter {
                    0 => next_favs.contains(&e.entity_id),
                    1 => {
                        if next_rgb.is_empty() {
                            e.domain == "light" && e.supports_rgb
                        } else {
                            next_rgb.contains(&e.entity_id)
                        }
                    }
                    2 => next_sw.contains(&e.entity_id),
                    3 => e.domain == "scene",
                    _ => {
                        q.is_empty()
                            || e.friendly_name.to_ascii_lowercase().contains(&q)
                            || e.entity_id.to_ascii_lowercase().contains(&q)
                    }
                })
                .cloned()
                .collect();

            if filtered.is_empty() {
                ui.label(
                    RichText::new(if is_tr {
                        "Bu panel boş. Yukarıdaki '+ Cihaz Ekle' butonuyla istediğiniz HA cihazını ekleyebilirsiniz."
                    } else {
                        "This panel is empty. Click '+ Add Device' above to pick any Home Assistant entity."
                    })
                    .size(12.0)
                    .color(TEXT_MUTED),
                );
            } else {
                let cols = if w >= 980.0 { 3 } else if w >= 620.0 { 2 } else { 1 };
                let gap = 10.0;
                let card_w = ((w - gap * (cols as f32 - 1.0)) / cols as f32).max(210.0);
                for (r_idx, row) in filtered.chunks(cols).enumerate() {
                    if r_idx > 0 {
                        ui.add_space(gap);
                    }
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for ent in row {
                            ui.allocate_ui_with_layout(
                                Vec2::new(card_w, 0.0),
                                Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(card_w);
                                    let is_on = ent.state == "on";
                                    let is_fav = next_favs.contains(&ent.entity_id);
                                    let border = if ent.synced { CYAN } else { BORDER_SUBTLE };
                                    egui::Frame::NONE
                                        .fill(SURFACE_DEEP)
                                        .stroke(Stroke::new(1.0, border))
                                        .corner_radius(CornerRadius::same(12))
                                        .inner_margin(egui::Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.set_min_width((card_w - 22.0).max(160.0));
                                            ui.horizontal(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&ent.friendly_name)
                                                            .size(12.5)
                                                            .strong(),
                                                    )
                                                    .truncate(),
                                                );
                                                if heart_icon_button(
                                                    ui,
                                                    is_fav,
                                                    if is_tr {
                                                        "Favorilere Ekle / Çıkar"
                                                    } else {
                                                        "Toggle Favorite"
                                                    },
                                                )
                                                .clicked()
                                                {
                                                    if is_fav {
                                                        next_favs.retain(|x| x != &ent.entity_id);
                                                    } else {
                                                        next_favs.push(ent.entity_id.clone());
                                                    }
                                                    lists_dirty = true;
                                                }
                                            });
                                            let mode_hint = if ent.has_manual_effect {
                                                " · Ambilight HS"
                                            } else if ent.supports_rgb {
                                                " · RGB"
                                            } else {
                                                ""
                                            };
                                            ui.label(
                                                RichText::new(format!("{}{}", ent.entity_id, mode_hint))
                                                    .size(10.5)
                                                    .color(TEXT_MUTED),
                                            );
                                            ui.add_space(4.0);
                                            ui.horizontal_wrapped(|ui| {
                                                pill_badge(
                                                    ui,
                                                    &ent.state.to_uppercase(),
                                                    if is_on { EMERALD_SOFT } else { TEXT_MUTED },
                                                    SURFACE_ELEVATED,
                                                    BORDER_SUBTLE,
                                                );
                                                let lbl = if ent.domain == "scene" {
                                                    "Activate"
                                                } else if is_on {
                                                    "Off"
                                                } else {
                                                    "On"
                                                };
                                                if ui.small_button(lbl).clicked() {
                                                    self.worker.send(ApiCommand::ControlHaEntity {
                                                        entity_id: ent.entity_id.clone(),
                                                        domain: ent.domain.clone(),
                                                        turn_on: ent.domain == "scene" || !is_on,
                                                        rgb_color: None,
                                                        brightness: None,
                                                    });
                                                }
                                                if matches!(ent.domain.as_str(), "light" | "switch") {
                                                    let mut chk = ent.synced;
                                                    if ui
                                                        .checkbox(&mut chk, "Sync PC")
                                                        .on_hover_text("Mirror PC RGB color/power changes to this HA entity.")
                                                        .changed()
                                                    {
                                                        if chk {
                                                            if !next_synced.contains(&ent.entity_id) {
                                                                next_synced.push(ent.entity_id.clone());
                                                            }
                                                        } else {
                                                            next_synced.retain(|x| x != &ent.entity_id);
                                                        }
                                                        lists_dirty = true;
                                                    }
                                                }
                                                if matches!(self.ha_entity_filter, 1 | 2)
                                                    && ui.small_button("×").on_hover_text("Remove from this tab").clicked()
                                                {
                                                    if self.ha_entity_filter == 1 {
                                                        next_rgb.retain(|x| x != &ent.entity_id);
                                                    } else {
                                                        next_sw.retain(|x| x != &ent.entity_id);
                                                    }
                                                    lists_dirty = true;
                                                }
                                            });
                                        });
                                },
                            );
                        }
                    });
                }
            }
        });

        if lists_dirty {
            self.worker.send(ApiCommand::UpdateHaConfig(HaPluginConfigPatch {
                synced_entity_ids: Some(next_synced),
                favorite_entity_ids: Some(next_favs),
                rgb_light_entity_ids: Some(next_rgb),
                switch_fan_entity_ids: Some(next_sw),
                ..Default::default()
            }));
        }

        // 3. Profile -> HA Automation Rules Card
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.label(
                RichText::new(if is_tr {
                    "RGB Profil → Home Assistant Kuralları"
                } else {
                    "RGB Profile → Home Assistant Rules"
                })
                .size(13.5)
                .strong()
                .color(CYAN_SOFT),
            );
            ui.add_space(4.0);
            let mut rules = snap.config.profile_rules.clone();
            let mut rules_dirty = false;
            let mut remove_idx: Option<usize> = None;
            for (i, r) in rules.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, &r.rgb_profile, CYAN_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    ui.label("→");
                    pill_badge(ui, &r.action, EMERALD_SOFT, SURFACE_ELEVATED, BORDER_SUBTLE);
                    ui.label(RichText::new(&r.entity_id).size(12.0));
                    if ui.small_button("×").clicked() {
                        remove_idx = Some(i);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                rules.remove(idx);
                rules_dirty = true;
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Profile:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_rule_profile)
                        .desired_width(110.0)
                        .hint_text("Cinema"),
                );
                ComboBox::from_id_salt("ha_rule_action")
                    .selected_text(&self.ha_rule_action)
                    .show_ui(ui, |ui| {
                        for act in ["turn_on", "turn_off", "activate_scene"] {
                            ui.selectable_value(&mut self.ha_rule_action, act.to_string(), act);
                        }
                    });
                ui.label("Entity:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_rule_entity)
                        .desired_width(170.0)
                        .hint_text("light.h60b0"),
                );
                if ui.button(if is_tr { "+ Kural Ekle" } else { "+ Add Rule" }).clicked()
                    && !self.ha_rule_profile.trim().is_empty()
                    && !self.ha_rule_entity.trim().is_empty()
                {
                    rules.push(HaProfileRule {
                        rgb_profile: self.ha_rule_profile.trim().to_string(),
                        entity_id: self.ha_rule_entity.trim().to_string(),
                        action: self.ha_rule_action.clone(),
                        rgb_color: None,
                        brightness: None,
                    });
                    self.ha_rule_entity.clear();
                    rules_dirty = true;
                }
            });
            if rules_dirty {
                self.worker.send(ApiCommand::UpdateHaConfig(HaPluginConfigPatch {
                    profile_rules: Some(rules),
                    ..Default::default()
                }));
            }
        });
    }
}
