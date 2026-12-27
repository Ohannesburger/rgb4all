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
    pub headset: SmoothRgb,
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
            headset: SmoothRgb::cyan(),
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
            let p =
                0.2 + 0.8 * ((t_sec * (*speed).max(0.1) * std::f32::consts::PI).sin() + 1.0) * 0.5;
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
        other => {
            let m = rgb_core::engine::eval_effect(other, t_sec, lhm);
            (m.r as f32, m.g as f32, m.b as f32)
        }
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
        (DeviceKind::Headset, Lang::Tr) => "Kulaklık",
        (DeviceKind::Headset, Lang::En) => "Headset",
        (DeviceKind::Gamepad, Lang::Tr) => "Oyun Kolu",
        (DeviceKind::Gamepad, Lang::En) => "Gamepad",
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

fn paint_white_rect_highlight(
    p: &egui::Painter,
    rect: Rect,
    radius: u8,
    hovered: bool,
    selected: bool,
) {
    if !hovered && !selected {
        return;
    }
    if hovered {
        p.rect_stroke(
            rect.expand(3.5),
            CornerRadius::same(radius.saturating_add(3)),
            Stroke::new(3.5, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
            StrokeKind::Outside,
        );
    }
    p.rect_stroke(
        rect.expand(2.0),
        CornerRadius::same(radius.saturating_add(2)),
        Stroke::new(
            if hovered { 2.2 } else { 1.8 },
            if hovered {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 230)
            },
        ),
        StrokeKind::Outside,
    );
}

fn paint_white_circle_highlight(
    p: &egui::Painter,
    center: Pos2,
    r: f32,
    hovered: bool,
    selected: bool,
) {
    if !hovered && !selected {
        return;
    }
    if hovered {
        p.circle_stroke(
            center,
            r + 4.5,
            Stroke::new(3.5, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
        );
    }
    p.circle_stroke(
        center,
        r + 3.0,
        Stroke::new(
            if hovered { 2.2 } else { 1.8 },
            if hovered {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 230)
            },
        ),
    );
}

impl RigPreviewState {
    #[allow(clippy::too_many_arguments)]
    pub fn update_and_draw(
        &mut self,
        ui: &mut Ui,
        status: Option<&StatusResponse>,
        master_color: RgbColor,
        t_sec: f32,
        dt: f32,
        lang: Lang,
        min_stage_height: f32,
        selected_kind: Option<DeviceKind>,
    ) -> (Option<DeviceKind>, Option<DeviceKind>) {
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
        let hs_tgt = compute_target_color(
            by_kind(DeviceKind::Headset).or(fallback_dev),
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
        self.headset.approach(hs_tgt, dt);
        self.keyboard.approach(kb_tgt, dt);
        self.mouse.approach(ms_tgt, dt);
        self.master.approach(
            compute_target_color(fallback_dev, master_color, master_on, t_sec, &lhm),
            dt,
        );

        let avail_w = ui.available_width().max(300.0);
        let stage_h = min_stage_height.max(336.0);
        let (stage_rect, resp) =
            ui.allocate_exact_size(Vec2::new(avail_w, stage_h), Sense::click());

        let cx = stage_rect.center().x;
        // Expanded spacious layout: 314px total height centered smoothly in stage_rect
        let top = stage_rect.center().y - 157.0;

        // Spacious non-overlapping component geometry
        let case_rect = Rect::from_center_size(Pos2::new(cx, top + 114.0), Vec2::new(286.0, 214.0));
        let mb_rect = Rect::from_center_size(Pos2::new(cx, top + 114.0), Vec2::new(256.0, 184.0));
        let aio_center = Pos2::new(cx - 42.0, top + 110.0);
        let cooler_hit = Rect::from_center_size(aio_center, Vec2::splat(62.0));
        let ram_group = Rect::from_center_size(Pos2::new(cx + 37.0, top + 106.0), Vec2::new(34.0, 56.0));
        let ram_hit = ram_group.expand(8.0);
        let gpu_body = Rect::from_center_size(Pos2::new(cx - 12.0, top + 171.0), Vec2::new(192.0, 28.0));
        let gpu_hit = gpu_body.expand(6.0);
        let hs_body = Rect::from_center_size(Pos2::new(cx - 116.0, top + 266.0), Vec2::new(48.0, 44.0));
        let hs_hit = hs_body.expand(5.0);
        let kb_body = Rect::from_center_size(Pos2::new(cx + 4.0, top + 266.0), Vec2::new(166.0, 44.0));
        let kb_hit = kb_body.expand(5.0);
        let ms_body = Rect::from_center_size(Pos2::new(cx + 120.0, top + 266.0), Vec2::new(34.0, 44.0));
        let ms_hit = ms_body.expand(6.0);

        // Hit zones ordered inner-to-outer so Motherboard/Case catches remaining chassis area
        let hit_zones = [
            (DeviceKind::Cooler, cooler_hit),
            (DeviceKind::Memory, ram_hit),
            (DeviceKind::Gpu, gpu_hit),
            (DeviceKind::Headset, hs_hit),
            (DeviceKind::Keyboard, kb_hit),
            (DeviceKind::Mouse, ms_hit),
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
        let double_clicked_kind = if resp.double_clicked() {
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
                Color32::from_rgba_unmultiplied(6, 10, 19, 246),
                Stroke::new(1.0, BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            // Ambient chassis glow
            p.circle_filled(
                Pos2::new(cx, top + 120.0),
                134.0,
                self.motherboard.to_color32(0.12),
            );

            let mb_hov = self.hovered_kind == Some(DeviceKind::Motherboard);
            let mb_sel = selected_kind == Some(DeviceKind::Motherboard);

            // PC Case Outer Chassis (spacious 286 x 214)
            p.rect(
                case_rect,
                CornerRadius::same(15),
                Color32::from_rgba_unmultiplied(13, 20, 34, 242),
                Stroke::new(1.5, Color32::from_rgba_unmultiplied(148, 163, 184, 78)),
                StrokeKind::Inside,
            );
            paint_white_rect_highlight(&p, case_rect, 15, mb_hov, mb_sel);

            // Motherboard ARGB perimeter strip (15px inset from outer case, zero overlap with fans)
            p.rect(
                mb_rect,
                CornerRadius::same(11),
                Color32::from_rgba_unmultiplied(17, 25, 42, 145),
                Stroke::new(
                    if mb_hov || mb_sel { 2.8 } else { 2.2 },
                    if mb_hov {
                        Color32::WHITE
                    } else {
                        self.motherboard.to_color32(0.86)
                    },
                ),
                StrokeKind::Inside,
            );

            // 3 Top AIO fans (cleanly inside mb_rect: top edge = top + 37, mb_rect top = top + 22)
            for i in 0..3 {
                let fx = cx - 64.0 + (i as f32) * 64.0;
                let fy = top + 52.0;
                let fan_col = if i == 1 { self.cooler } else { self.motherboard };
                p.circle(
                    Pos2::new(fx, fy),
                    15.0,
                    Color32::from_rgba_unmultiplied(8, 14, 26, 232),
                    Stroke::new(2.8, fan_col.to_color32(0.88)),
                );
            }

            // Front Case Vertical ARGB Strip (spacious right margin)
            let front_strip =
                Rect::from_center_size(Pos2::new(cx + 110.0, top + 114.0), Vec2::new(6.0, 146.0));
            p.rect_filled(
                front_strip,
                CornerRadius::same(3),
                self.motherboard.to_color32(0.94),
            );

            // NZXT Kraken AIO Pump Ring
            let aio_hov = self.hovered_kind == Some(DeviceKind::Cooler);
            let aio_sel = selected_kind == Some(DeviceKind::Cooler);
            p.circle(
                aio_center,
                25.0,
                Color32::from_rgba_unmultiplied(6, 11, 20, 245),
                Stroke::new(4.4, self.cooler.to_color32(0.98)),
            );
            p.circle_filled(aio_center, 12.5, self.cooler.to_color32(0.36));
            paint_white_circle_highlight(&p, aio_center, 26.0, aio_hov, aio_sel);

            // Corsair DDR5 RAM sticks
            let ram_hov = self.hovered_kind == Some(DeviceKind::Memory);
            let ram_sel = selected_kind == Some(DeviceKind::Memory);
            for i in 0..2 {
                let rx = cx + 28.0 + (i as f32) * 18.0;
                let bar = Rect::from_center_size(Pos2::new(rx, top + 106.0), Vec2::new(9.5, 50.0));
                p.rect_filled(bar, CornerRadius::same(4), self.memory.to_color32(0.96));
            }
            paint_white_rect_highlight(&p, ram_group.expand(2.0), 6, ram_hov, ram_sel);

            // GPU Shroud + ARGB bar
            let gpu_hov = self.hovered_kind == Some(DeviceKind::Gpu);
            let gpu_sel = selected_kind == Some(DeviceKind::Gpu);
            p.rect(
                gpu_body,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(18, 25, 42, 246),
                Stroke::new(1.2, Color32::from_rgba_unmultiplied(148, 163, 184, 70)),
                StrokeKind::Inside,
            );
            let gpu_led =
                Rect::from_center_size(Pos2::new(cx - 12.0, top + 171.0), Vec2::new(162.0, 7.5));
            p.rect_filled(gpu_led, CornerRadius::same(4), self.gpu.to_color32(0.96));
            paint_white_rect_highlight(&p, gpu_body, 7, gpu_hov, gpu_sel);

            // Headset (RGB headband arc + dual glowing earcups)
            let hs_hov = self.hovered_kind == Some(DeviceKind::Headset);
            let hs_sel = selected_kind == Some(DeviceKind::Headset);
            let hs_center = Pos2::new(cx - 116.0, top + 264.0);
            let arc_pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = std::f32::consts::PI + (i as f32 / 14.0) * std::f32::consts::PI;
                    Pos2::new(hs_center.x + 17.0 * a.cos(), hs_center.y + 15.0 * a.sin())
                })
                .collect();
            p.add(egui::Shape::line(
                arc_pts,
                Stroke::new(3.0, self.headset.to_color32(0.92)),
            ));
            for dx in [-17.0_f32, 17.0_f32] {
                let cup = Rect::from_center_size(
                    Pos2::new(hs_center.x + dx, top + 271.0),
                    Vec2::new(9.5, 20.0),
                );
                p.rect(
                    cup,
                    CornerRadius::same(4),
                    Color32::from_rgba_unmultiplied(13, 20, 34, 246),
                    Stroke::new(1.5, self.headset.to_color32(0.96)),
                    StrokeKind::Inside,
                );
                p.rect_filled(
                    Rect::from_center_size(cup.center(), Vec2::new(3.5, 11.0)),
                    CornerRadius::same(2),
                    self.headset.to_color32(0.96),
                );
            }
            paint_white_rect_highlight(&p, hs_body, 10, hs_hov, hs_sel);

            // Keyboard (G915 TKL — spacious gap below case)
            let kb_hov = self.hovered_kind == Some(DeviceKind::Keyboard);
            let kb_sel = selected_kind == Some(DeviceKind::Keyboard);
            p.rect(
                kb_body,
                CornerRadius::same(9),
                Color32::from_rgba_unmultiplied(13, 20, 34, 244),
                Stroke::new(1.6, self.keyboard.to_color32(0.86)),
                StrokeKind::Inside,
            );
            let kb_is_rainbow = by_kind(DeviceKind::Keyboard)
                .or(fallback_dev)
                .map(|d| matches!(d.state.effect, Effect::Rainbow { .. }))
                .unwrap_or(false)
                && master_on;
            for r in 0..3 {
                for c in 0..10 {
                    let kx = cx - 63.5 + (c as f32) * 15.0;
                    let ky = top + 256.0 + (r as f32) * 10.0;
                    let key_col = if kb_is_rainbow {
                        let c_rgb = RgbColor::from_hsv(
                            (t_sec * 70.0 + (c as f32) * 20.0) % 360.0,
                            0.92,
                            0.94,
                        );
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
            paint_white_rect_highlight(&p, kb_body, 9, kb_hov, kb_sel);

            // Mouse (G903 — spacious gap right of KB)
            let ms_hov = self.hovered_kind == Some(DeviceKind::Mouse);
            let ms_sel = selected_kind == Some(DeviceKind::Mouse);
            p.rect(
                ms_body,
                CornerRadius::same(13),
                Color32::from_rgba_unmultiplied(13, 20, 34, 244),
                Stroke::new(1.6, self.mouse.to_color32(0.88)),
                StrokeKind::Inside,
            );
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx + 120.0, top + 255.0), Vec2::new(4.2, 9.5)),
                CornerRadius::same(2),
                self.mouse.to_color32(0.96),
            );
            p.circle_filled(
                Pos2::new(cx + 120.0, top + 273.0),
                5.0,
                self.mouse.to_color32(0.96),
            );
            paint_white_rect_highlight(&p, ms_body, 13, ms_hov, ms_sel);

            // Crisp monospace labels (bright white when hovered or selected!)
            let lbl_font = FontId::monospace(9.5);
            let lbl_col = |active: bool| {
                if active {
                    Color32::WHITE
                } else {
                    Color32::from_rgba_unmultiplied(148, 163, 184, 195)
                }
            };
            p.text(
                aio_center,
                Align2::CENTER_CENTER,
                "AIO",
                lbl_font.clone(),
                lbl_col(aio_hov || aio_sel),
            );
            p.text(
                Pos2::new(cx + 37.0, top + 141.0),
                Align2::CENTER_CENTER,
                "RAM",
                lbl_font.clone(),
                lbl_col(ram_hov || ram_sel),
            );
            p.text(
                Pos2::new(cx - 12.0, top + 194.0),
                Align2::CENTER_CENTER,
                "GPU",
                lbl_font.clone(),
                lbl_col(gpu_hov || gpu_sel),
            );
            p.text(
                Pos2::new(cx - 116.0, top + 298.0),
                Align2::CENTER_CENTER,
                "HEADSET",
                lbl_font.clone(),
                lbl_col(hs_hov || hs_sel),
            );
            p.text(
                Pos2::new(cx + 4.0, top + 298.0),
                Align2::CENTER_CENTER,
                "KB",
                lbl_font.clone(),
                lbl_col(kb_hov || kb_sel),
            );
            p.text(
                Pos2::new(cx + 120.0, top + 298.0),
                Align2::CENTER_CENTER,
                "MOUSE",
                lbl_font,
                lbl_col(ms_hov || ms_sel),
            );

            // Selected / hovered indicator pill inside top-left of canvas
            if let Some(active_k) = self.hovered_kind.or(selected_kind) {
                let tag = format!("● {}", kind_label(active_k, lang));
                let tag_font = FontId::proportional(11.0);
                let galley = p.layout_no_wrap(tag, tag_font, Color32::WHITE);
                let pill_r = Rect::from_min_size(
                    stage_rect.left_top() + Vec2::new(10.0, 10.0),
                    Vec2::new(galley.size().x + 16.0, 22.0),
                );
                p.rect(
                    pill_r,
                    CornerRadius::same(255),
                    Color32::from_rgba_unmultiplied(15, 23, 42, 235),
                    Stroke::new(1.2, Color32::WHITE),
                    StrokeKind::Inside,
                );
                p.galley(
                    Pos2::new(
                        pill_r.left() + 8.0,
                        pill_r.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    Color32::WHITE,
                );
            }
        }

        if self.hovered_kind.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        ui.add_space(4.0);
        let hint_text = if let Some(kind) = self.hovered_kind.or(selected_kind) {
            let grp_tip = if lang == Lang::Tr {
                "çift tıkla: grup oluştur"
            } else {
                "double-click: create group"
            };
            format!("{} — {} ({grp_tip})", kind_label(kind, lang), tr(lang, "rig_hint"))
        } else {
            tr(lang, "rig_hint").to_string()
        };
        ui.label(egui::RichText::new(hint_text).size(11.5).color(TEXT_MUTED));

        (clicked_kind, double_clicked_kind)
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
            ..Default::default()
        };
        let col = compute_target_color(Some(&dev), RgbColor::WHITE, true, 0.0, &lhm);
        assert!(col.r > 250.0);
        assert!(col.b < 5.0);
    }
}
