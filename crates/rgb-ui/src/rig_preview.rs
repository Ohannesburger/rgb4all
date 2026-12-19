use crate::api::StatusResponse;
use crate::i18n::{tr, Lang};
use crate::theme::{BORDER_SUBTLE, TEXT_MUTED};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use rgb_core::{DeviceKind, DeviceSnapshot, Effect, LhmSnapshot, RgbColor};

#[derive(Debug, Clone, Copy)]
pub struct SmoothRgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl SmoothRgb {
    pub fn cyan() -> Self {
        Self {
            r: 0.0,
            g: 180.0,
            b: 255.0,
            a: 1.0,
        }
    }

    pub fn approach(&mut self, target: Self, dt: f32) {
        let alpha = (1.0 - (-dt * 8.5).exp()).clamp(0.05, 1.0);
        self.r += (target.r - self.r) * alpha;
        self.g += (target.g - self.g) * alpha;
        self.b += (target.b - self.b) * alpha;
        self.a += (target.a - self.a) * alpha;
    }

    pub fn to_color32(self, alpha_scale: f32) -> Color32 {
        let a = ((self.a * alpha_scale).clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_unmultiplied(
            self.r.clamp(0.0, 255.0).round() as u8,
            self.g.clamp(0.0, 255.0).round() as u8,
            self.b.clamp(0.0, 255.0).round() as u8,
            a,
        )
    }
}

pub struct RigPreviewState {
    pub motherboard: SmoothRgb,
    pub cooler: SmoothRgb,
    pub memory: SmoothRgb,
    pub gpu: SmoothRgb,
    pub keyboard: SmoothRgb,
    pub mouse: SmoothRgb,
    pub master: SmoothRgb,
    pub hovered_kind: Option<DeviceKind>,
}

impl Default for RigPreviewState {
    fn default() -> Self {
        Self {
            motherboard: SmoothRgb::cyan(),
            cooler: SmoothRgb::cyan(),
            memory: SmoothRgb::cyan(),
            gpu: SmoothRgb::cyan(),
            keyboard: SmoothRgb::cyan(),
            mouse: SmoothRgb::cyan(),
            master: SmoothRgb::cyan(),
            hovered_kind: None,
        }
    }
}

pub fn compute_target_color(
    dev: Option<&DeviceSnapshot>,
    fallback_color: RgbColor,
    master_on: bool,
    t_sec: f32,
    lhm: &LhmSnapshot,
) -> SmoothRgb {
    let Some(d) = dev else {
        if !master_on {
            return SmoothRgb {
                r: 22.0,
                g: 30.0,
                b: 48.0,
                a: 0.28,
            };
        }
        return SmoothRgb {
            r: fallback_color.r as f32,
            g: fallback_color.g as f32,
            b: fallback_color.b as f32,
            a: 0.92,
        };
    };

    if !master_on || !d.state.enabled || matches!(d.state.effect, Effect::Off) {
        return SmoothRgb {
            r: 22.0,
            g: 30.0,
            b: 48.0,
            a: 0.25,
        };
    }

    let bri = (d.state.brightness.min(100) as f32) / 100.0;
    let base = match &d.state.effect {
        Effect::Rainbow { speed } => {
            let c = RgbColor::from_hsv((t_sec * (*speed).max(0.1) * 65.0) % 360.0, 0.92, 0.96);
            (c.r as f32, c.g as f32, c.b as f32)
        }
        Effect::Breathing { color, speed } => {
            let p = 0.2 + 0.8 * ((t_sec * (*speed).max(0.1) * std::f32::consts::PI).sin() + 1.0) * 0.5;
            (
                color.r as f32 * p,
                color.g as f32 * p,
                color.b as f32 * p,
            )
        }
        Effect::Wave { colors, speed } if !colors.is_empty() => {
            let pos = (t_sec * (*speed).max(0.1)) % (colors.len() as f32);
            let idx = pos.floor() as usize;
            let frac = pos - (idx as f32);
            let c1 = colors[idx % colors.len()];
            let c2 = colors[(idx + 1) % colors.len()];
            let m = c1.lerp(c2, frac);
            (m.r as f32, m.g as f32, m.b as f32)
        }
        Effect::TempReactive {
            low_c,
            high_c,
            cold_color,
            hot_color,
            ..
        } => {
            let temp = lhm.gpu_temp_c.or(lhm.cpu_temp_c).unwrap_or(52.0);
            let span = (high_c - low_c).max(1.0);
            let ratio = ((temp - low_c) / span).clamp(0.0, 1.0);
            let m = cold_color.lerp(*hot_color, ratio);
            (m.r as f32, m.g as f32, m.b as f32)
        }
        Effect::ScreenAmbience { .. } => (
            d.current_color.r as f32,
            d.current_color.g as f32,
            d.current_color.b as f32,
        ),
        Effect::Static { color } => (color.r as f32, color.g as f32, color.b as f32),
        _ => (
            d.current_color.r as f32,
            d.current_color.g as f32,
            d.current_color.b as f32,
        ),
    };

    SmoothRgb {
        r: base.0 * bri,
        g: base.1 * bri,
        b: base.2 * bri,
        a: bri.max(0.22),
    }
}

pub fn kind_label(kind: DeviceKind, lang: Lang) -> &'static str {
    match (kind, lang) {
        (DeviceKind::Cooler, Lang::Tr) => "Sıvı Soğutucu (AIO)",
        (DeviceKind::Cooler, Lang::En) => "AIO Cooler",
        (DeviceKind::Memory, Lang::Tr) => "Bellek (RAM)",
        (DeviceKind::Memory, Lang::En) => "Memory (RAM)",
        (DeviceKind::Gpu, _) => "GPU",
        (DeviceKind::Keyboard, Lang::Tr) => "Klavye",
        (DeviceKind::Keyboard, Lang::En) => "Keyboard",
        (DeviceKind::Mouse, Lang::Tr) => "Fare",
        (DeviceKind::Mouse, Lang::En) => "Mouse",
        (DeviceKind::Motherboard, Lang::Tr) => "Anakart / Kasa",
        (DeviceKind::Motherboard, Lang::En) => "Motherboard / Case",
        (DeviceKind::Other, Lang::Tr) => "Diğer",
        (DeviceKind::Other, Lang::En) => "Other",
    }
}

impl RigPreviewState {
    pub fn update_and_draw(
        &mut self,
        ui: &mut Ui,
        status: Option<&StatusResponse>,
        master_color: RgbColor,
        t_sec: f32,
        dt: f32,
        lang: Lang,
        min_stage_height: f32,
    ) -> Option<DeviceKind> {
        let master_on = status.map(|s| s.master_power).unwrap_or(true);
        let lhm = status.map(|s| s.lhm.clone()).unwrap_or_default();
        let devs = status.map(|s| s.devices.as_slice()).unwrap_or(&[]);

        let by_kind = |k: DeviceKind| devs.iter().find(|d| d.info.kind == k);
        let fallback_dev = devs.first();

        let mb_tgt = compute_target_color(
            by_kind(DeviceKind::Motherboard).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );
        let aio_tgt = compute_target_color(
            by_kind(DeviceKind::Cooler).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );
        let ram_tgt = compute_target_color(
            by_kind(DeviceKind::Memory).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );
        let gpu_tgt = compute_target_color(
            by_kind(DeviceKind::Gpu).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );
        let kb_tgt = compute_target_color(
            by_kind(DeviceKind::Keyboard).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );
        let ms_tgt = compute_target_color(
            by_kind(DeviceKind::Mouse).or(fallback_dev),
            master_color,
            master_on,
            t_sec,
            &lhm,
        );

        self.motherboard.approach(mb_tgt, dt);
        self.cooler.approach(aio_tgt, dt);
        self.memory.approach(ram_tgt, dt);
        self.gpu.approach(gpu_tgt, dt);
        self.keyboard.approach(kb_tgt, dt);
        self.mouse.approach(ms_tgt, dt);
        self.master.approach(
            compute_target_color(fallback_dev, master_color, master_on, t_sec, &lhm),
            dt,
        );

        let avail_w = ui.available_width().max(260.0);
        let stage_h = min_stage_height.max(285.0);
        let (stage_rect, resp) =
            ui.allocate_exact_size(Vec2::new(avail_w, stage_h), Sense::click());

        let cx = stage_rect.center().x;
        // Center the 285px-tall artwork vertically inside stage_rect so dynamically stretched cards look balanced
        let top = stage_rect.center().y - 142.5;

        // Hit zones (ordered small-to-large so Motherboard is fallback)
        let cooler_rect = Rect::from_center_size(Pos2::new(cx - 32.0, top + 104.0), Vec2::splat(56.0));
        let ram_rect = Rect::from_center_size(Pos2::new(cx + 30.0, top + 106.0), Vec2::new(42.0, 64.0));
        let gpu_rect = Rect::from_center_size(Pos2::new(cx - 6.0, top + 160.0), Vec2::new(172.0, 34.0));
        let kb_rect = Rect::from_center_size(Pos2::new(cx - 28.0, top + 236.0), Vec2::new(190.0, 50.0));
        let mouse_rect = Rect::from_center_size(Pos2::new(cx + 98.0, top + 236.0), Vec2::new(36.0, 52.0));
        let case_rect = Rect::from_center_size(Pos2::new(cx, top + 112.0), Vec2::new(236.0, 176.0));

        let hit_zones = [
            (DeviceKind::Cooler, cooler_rect),
            (DeviceKind::Memory, ram_rect),
            (DeviceKind::Gpu, gpu_rect),
            (DeviceKind::Keyboard, kb_rect),
            (DeviceKind::Mouse, mouse_rect),
            (DeviceKind::Motherboard, case_rect),
        ];

        self.hovered_kind = resp.hover_pos().and_then(|pos| {
            hit_zones
                .iter()
                .find(|(_, r)| r.contains(pos))
                .map(|(k, _)| *k)
        });

        let clicked_kind = if resp.clicked() {
            self.hovered_kind
        } else {
            None
        };

        if ui.is_rect_visible(stage_rect) {
            let p = ui.painter_at(stage_rect);

            // Stage backdrop
            p.rect(
                stage_rect,
                CornerRadius::same(12),
                Color32::from_rgba_unmultiplied(6, 10, 19, 245),
                Stroke::new(1.0, BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            // Ambient chassis glow
            p.circle_filled(
                Pos2::new(cx, top + 114.0),
                118.0,
                self.motherboard.to_color32(0.12),
            );

            // PC Case Chassis
            let mb_hi = self.hovered_kind == Some(DeviceKind::Motherboard);
            p.rect(
                case_rect,
                CornerRadius::same(13),
                Color32::from_rgba_unmultiplied(13, 20, 34, 240),
                Stroke::new(
                    if mb_hi { 2.0 } else { 1.4 },
                    if mb_hi {
                        self.motherboard.to_color32(0.95)
                    } else {
                        Color32::from_rgba_unmultiplied(148, 163, 184, 72)
                    },
                ),
                StrokeKind::Inside,
            );

            // Motherboard ARGB perimeter strip
            let mb_rect = Rect::from_center_size(Pos2::new(cx, top + 112.0), Vec2::new(212.0, 152.0));
            p.rect(
                mb_rect,
                CornerRadius::same(9),
                Color32::from_rgba_unmultiplied(17, 25, 42, 145),
                Stroke::new(
                    if mb_hi { 3.0 } else { 2.2 },
                    self.motherboard.to_color32(if mb_hi { 1.0 } else { 0.82 }),
                ),
                StrokeKind::Inside,
            );

            // 3 Top AIO fans
            for i in 0..3 {
                let fx = cx - 58.0 + (i as f32) * 58.0;
                let fy = top + 52.0;
                let fan_col = if i == 1 { self.cooler } else { self.motherboard };
                p.circle(
                    Pos2::new(fx, fy),
                    16.0,
                    Color32::from_rgba_unmultiplied(8, 14, 26, 230),
                    Stroke::new(3.0, fan_col.to_color32(0.88)),
                );
            }

            // Front Case ARGB Strip
            let front_strip =
                Rect::from_center_size(Pos2::new(cx + 94.0, top + 112.0), Vec2::new(6.0, 132.0));
            p.rect_filled(
                front_strip,
                CornerRadius::same(3),
                self.motherboard.to_color32(0.94),
            );

            // NZXT Kraken AIO Pump Ring
            let aio_hi = self.hovered_kind == Some(DeviceKind::Cooler);
            let aio_center = Pos2::new(cx - 32.0, top + 104.0);
            p.circle(
                aio_center,
                25.0,
                Color32::from_rgba_unmultiplied(6, 11, 20, 245),
                Stroke::new(if aio_hi { 5.5 } else { 4.2 }, self.cooler.to_color32(0.98)),
            );
            p.circle_filled(aio_center, 12.5, self.cooler.to_color32(0.36));

            // Corsair DDR5 RAM sticks
            let ram_hi = self.hovered_kind == Some(DeviceKind::Memory);
            for i in 0..2 {
                let rx = cx + 22.0 + (i as f32) * 16.0;
                let bar = Rect::from_center_size(Pos2::new(rx, top + 104.0), Vec2::new(9.0, 50.0));
                p.rect_filled(bar, CornerRadius::same(4), self.memory.to_color32(0.96));
                if ram_hi {
                    p.rect_stroke(
                        bar.expand(2.0),
                        CornerRadius::same(5),
                        Stroke::new(1.2, Color32::WHITE),
                        StrokeKind::Outside,
                    );
                }
            }

            // GPU Shroud + ARGB bar
            let gpu_hi = self.hovered_kind == Some(DeviceKind::Gpu);
            let gpu_body =
                Rect::from_center_size(Pos2::new(cx - 6.0, top + 158.0), Vec2::new(168.0, 26.0));
            p.rect(
                gpu_body,
                CornerRadius::same(6),
                Color32::from_rgba_unmultiplied(18, 25, 42, 245),
                Stroke::new(
                    if gpu_hi { 1.8 } else { 1.1 },
                    if gpu_hi {
                        self.gpu.to_color32(0.98)
                    } else {
                        Color32::from_rgba_unmultiplied(148, 163, 184, 65)
                    },
                ),
                StrokeKind::Inside,
            );
            let gpu_led =
                Rect::from_center_size(Pos2::new(cx - 6.0, top + 158.0), Vec2::new(144.0, 7.0));
            p.rect_filled(gpu_led, CornerRadius::same(3), self.gpu.to_color32(0.96));

            // Keyboard (G915 TKL)
            let kb_hi = self.hovered_kind == Some(DeviceKind::Keyboard);
            let kb_body =
                Rect::from_center_size(Pos2::new(cx - 28.0, top + 236.0), Vec2::new(186.0, 40.0));
            p.rect(
                kb_body,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(13, 20, 34, 242),
                Stroke::new(if kb_hi { 2.2 } else { 1.5 }, self.keyboard.to_color32(0.84)),
                StrokeKind::Inside,
            );
            let kb_is_rainbow = by_kind(DeviceKind::Keyboard)
                .or(fallback_dev)
                .map(|d| matches!(d.state.effect, Effect::Rainbow { .. }))
                .unwrap_or(false)
                && master_on;
            for r in 0..3 {
                for c in 0..11 {
                    let kx = cx - 103.0 + (c as f32) * 15.0;
                    let ky = top + 226.0 + (r as f32) * 10.0;
                    let key_col = if kb_is_rainbow {
                        let c_rgb = RgbColor::from_hsv((t_sec * 70.0 + (c as f32) * 20.0) % 360.0, 0.92, 0.94);
                        Color32::from_rgba_unmultiplied(c_rgb.r, c_rgb.g, c_rgb.b, 232)
                    } else {
                        self.keyboard.to_color32(0.90)
                    };
                    p.rect_filled(
                        Rect::from_center_size(Pos2::new(kx, ky), Vec2::new(11.0, 6.0)),
                        CornerRadius::same(2),
                        key_col,
                    );
                }
            }

            // Mouse (G903)
            let ms_hi = self.hovered_kind == Some(DeviceKind::Mouse);
            let ms_body =
                Rect::from_center_size(Pos2::new(cx + 98.0, top + 236.0), Vec2::new(30.0, 42.0));
            p.rect(
                ms_body,
                CornerRadius::same(12),
                Color32::from_rgba_unmultiplied(13, 20, 34, 242),
                Stroke::new(if ms_hi { 2.2 } else { 1.5 }, self.mouse.to_color32(0.88)),
                StrokeKind::Inside,
            );
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx + 98.0, top + 225.0), Vec2::new(4.0, 9.0)),
                CornerRadius::same(2),
                self.mouse.to_color32(0.96),
            );
            p.circle_filled(
                Pos2::new(cx + 98.0, top + 242.0),
                4.8,
                self.mouse.to_color32(0.96),
            );

            // Crisp monospace labels
            let lbl_font = FontId::monospace(9.5);
            let lbl_col = Color32::from_rgba_unmultiplied(148, 163, 184, 185);
            p.text(aio_center, Align2::CENTER_CENTER, "AIO", lbl_font.clone(), lbl_col);
            p.text(
                Pos2::new(cx + 30.0, top + 137.0),
                Align2::CENTER_CENTER,
                "RAM",
                lbl_font.clone(),
                lbl_col,
            );
            p.text(
                Pos2::new(cx - 6.0, top + 177.0),
                Align2::CENTER_CENTER,
                "GPU",
                lbl_font.clone(),
                lbl_col,
            );
            p.text(
                Pos2::new(cx - 28.0, top + 266.0),
                Align2::CENTER_CENTER,
                "KB",
                lbl_font.clone(),
                lbl_col,
            );
            p.text(
                Pos2::new(cx + 98.0, top + 266.0),
                Align2::CENTER_CENTER,
                "MOUSE",
                lbl_font,
                lbl_col,
            );
        }

        if self.hovered_kind.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        ui.add_space(4.0);
        let hint_text = if let Some(kind) = self.hovered_kind {
            format!("{} — {}", kind_label(kind, lang), tr(lang, "rig_hint"))
        } else {
            tr(lang, "rig_hint").to_string()
        };
        ui.label(egui::RichText::new(hint_text).size(11.5).color(TEXT_MUTED));

        clicked_kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rgb_core::{DeviceBrand, DeviceInfo, DeviceState};

    fn dummy_device(effect: Effect, enabled: bool) -> DeviceSnapshot {
        DeviceSnapshot {
            info: DeviceInfo {
                id: "dev-1".into(),
                name: "Test Device".into(),
                brand: DeviceBrand::Logitech,
                kind: DeviceKind::Keyboard,
                zones: vec![],
                connected: true,
                note: None,
            },
            state: DeviceState {
                enabled,
                brightness: 100,
                effect,
            },
            current_color: RgbColor::new(0, 180, 255),
            offloaded: false,
        }
    }

    #[test]
    fn preview_blackout_dims_devices() {
        let dev = dummy_device(
            Effect::Static {
                color: RgbColor::new(255, 0, 0),
            },
            true,
        );
        let col = compute_target_color(
            Some(&dev),
            RgbColor::new(255, 0, 0),
            false,
            1.0,
            &LhmSnapshot::default(),
        );
        assert!(col.a < 0.3);
        assert!(col.r < 30.0);
    }

    #[test]
    fn preview_temp_reactive_interpolates_between_cold_and_hot() {
        let dev = dummy_device(
            Effect::TempReactive {
                source: "GPU".into(),
                low_c: 40.0,
                high_c: 80.0,
                cold_color: RgbColor::new(0, 0, 255),
                hot_color: RgbColor::new(255, 0, 0),
            },
            true,
        );
        let lhm = LhmSnapshot {
            cpu_temp_c: Some(40.0),
            gpu_temp_c: Some(80.0),
        };
        let col = compute_target_color(Some(&dev), RgbColor::WHITE, true, 0.0, &lhm);
        assert!(col.r > 250.0);
        assert!(col.b < 5.0);
    }
}
