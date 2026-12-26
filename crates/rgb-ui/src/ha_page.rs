use crate::api::{ApiCommand, HaEntityCard, HaPluginConfigPatch, HaProfileRule};
use crate::app::RgbUiApp;
use crate::i18n::tr;
use crate::theme::{
    glass_frame, icon_pill_badge, pill_badge, styled_icon_button, BtnStyle, VectorIcon,
    BORDER_SUBTLE, CYAN, CYAN_SOFT, EMERALD_SOFT, SURFACE_DEEP, SURFACE_ELEVATED, TEXT_MUTED,
    TEXT_PRIMARY, WARN_SOFT,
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
                        "Çift yönlü Home Assistant entegrasyonu: oda/ev RGB ışıklarını PC ile eşitleyin, PC sıcaklıklarını, fan profillerini ve kablosuz pil durumlarını MQTT Auto-Discovery ile HA paneline açın."
                    } else {
                        "Bidirectional Home Assistant bridge: sync room/home RGB lights with your PC, and expose PC temps, fan presets, RGB profiles & wireless batteries to HA via MQTT Auto-Discovery."
                    })
                    .size(12.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(10.0);
                for bullet in [
                    if is_tr {
                        "• REST API: HA'daki RGB ışıkları, prizleri, fanları ve sahneleri çeker; seçili ışıkları PC ile eşitler"
                    } else {
                        "• REST API: Pulls HA RGB lights, switches, fans & scenes; mirrors PC color/power to synced lights"
                    },
                    if is_tr {
                        "• MQTT Auto-Discovery: Tek satır YAML olmadan HA'da 'PC (rgb4all)' cihazını oluşturur"
                    } else {
                        "• MQTT Auto-Discovery: Creates a native 'PC (rgb4all)' device in HA with zero YAML"
                    },
                    if is_tr {
                        "• Profil → HA Otomasyonu: Cinema/Gaming gibi profiller açıldığında oda ışıklarını/sahneleri tetikler"
                    } else {
                        "• Profile → HA Rules: Trigger HA scenes or lights automatically when switching RGB profiles"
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
                    let lbl = if snap.mqtt_connected {
                        "MQTT Active"
                    } else {
                        "MQTT Offline"
                    };
                    let col = if snap.mqtt_connected {
                        EMERALD_SOFT
                    } else {
                        WARN_SOFT
                    };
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
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new("HA URL:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_url_input)
                        .desired_width(220.0)
                        .hint_text("http://192.168.31.17:8123"),
                );
                ui.label(RichText::new("Token:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_token_input)
                        .password(true)
                        .desired_width(210.0)
                        .hint_text(if snap.has_token {
                            "(Saved — leave blank to keep)"
                        } else {
                            "Long-Lived Access Token"
                        }),
                );
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.checkbox(&mut self.ha_mqtt_enabled_draft, "MQTT Auto-Discovery");
                ui.label(RichText::new("Broker:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_host_input)
                        .desired_width(140.0)
                        .hint_text("192.168.31.17"),
                );
                ui.label(RichText::new("Port:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_port_input)
                        .desired_width(55.0)
                        .hint_text("1883"),
                );
                ui.label(RichText::new("User:").size(12.0));
                ui.add(egui::TextEdit::singleline(&mut self.ha_mqtt_user_input).desired_width(90.0));
                ui.label(RichText::new("Pass:").size(12.0));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ha_mqtt_pass_input)
                        .password(true)
                        .desired_width(95.0)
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
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 4.0);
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
            });
        });

        // 2. HA Entities Grid
        glass_frame().show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(
                    RichText::new(format!(
                        "{} ({})",
                        if is_tr { "Home Assistant Cihazları" } else { "Home Assistant Entities" },
                        snap.entities.len()
                    ))
                    .size(13.5)
                    .strong()
                    .color(CYAN_SOFT),
                );
                for (code, lbl) in [
                    (0u8, "All"),
                    (1u8, "RGB Lights"),
                    (2u8, "Switches / Fans"),
                    (3u8, "Scenes"),
                ] {
                    let active = self.ha_entity_filter == code;
                    let btn = egui::Button::new(
                        RichText::new(lbl).size(11.0).color(if active {
                            Color32::from_rgb(5, 17, 29)
                        } else {
                            TEXT_MUTED
                        }),
                    )
                    .fill(if active { CYAN } else { SURFACE_ELEVATED })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() {
                        self.ha_entity_filter = code;
                    }
                }
            });
            ui.add_space(6.0);

            let filtered: Vec<HaEntityCard> = snap
                .entities
                .iter()
                .filter(|e| match self.ha_entity_filter {
                    1 => e.domain == "light" && e.supports_rgb,
                    2 => e.domain == "switch" || e.domain == "fan",
                    3 => e.domain == "scene",
                    _ => true,
                })
                .cloned()
                .collect();

            if filtered.is_empty() {
                ui.label(
                    RichText::new(if is_tr {
                        "Henüz cihaz çekilmedi. Yukarıdan HA URL ve Token girip 'Kaydet & Bağlan' tıklayın."
                    } else {
                        "No entities loaded yet. Enter your HA URL and Long-Lived Token above, then click Save & Connect."
                    })
                    .size(12.0)
                    .color(TEXT_MUTED),
                );
            } else {
                let cols = if w >= 980.0 { 3 } else if w >= 620.0 { 2 } else { 1 };
                let gap = 10.0;
                let card_w = ((w - gap * (cols as f32 - 1.0)) / cols as f32).max(210.0);
                let mut next_synced = snap.config.synced_entity_ids.clone();
                let mut sync_dirty = false;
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
                                    let border = if ent.synced {
                                        CYAN
                                    } else {
                                        BORDER_SUBTLE
                                    };
                                    egui::Frame::NONE
                                        .fill(SURFACE_DEEP)
                                        .stroke(Stroke::new(1.0, border))
                                        .corner_radius(CornerRadius::same(12))
                                        .inner_margin(egui::Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.set_min_width((card_w - 22.0).max(160.0));
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&ent.friendly_name)
                                                        .size(12.5)
                                                        .strong(),
                                                )
                                                .truncate(),
                                            );
                                            ui.label(
                                                RichText::new(&ent.entity_id)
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
                                                if ent.domain == "light" && ent.supports_rgb {
                                                    let mut chk = ent.synced;
                                                    if ui.checkbox(&mut chk, "Sync PC").changed() {
                                                        if chk {
                                                            if !next_synced.contains(&ent.entity_id) {
                                                                next_synced.push(ent.entity_id.clone());
                                                            }
                                                        } else {
                                                            next_synced.retain(|x| x != &ent.entity_id);
                                                        }
                                                        sync_dirty = true;
                                                    }
                                                }
                                            });
                                        });
                                },
                            );
                        }
                    });
                }
                if sync_dirty {
                    self.worker.send(ApiCommand::UpdateHaConfig(HaPluginConfigPatch {
                        synced_entity_ids: Some(next_synced),
                        ..Default::default()
                    }));
                }
            }
        });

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
