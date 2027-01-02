use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Margin, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let pr = ((r as u16 * a as u16 + 127) / 255) as u8;
    let pg = ((g as u16 * a as u16 + 127) / 255) as u8;
    let pb = ((b as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(pr, pg, pb, a)
}

pub const BG_BASE: Color32 = Color32::from_rgb(7, 11, 20); // #070b14
pub const SURFACE_CARD: Color32 = rgba(17, 24, 39, 232); // #111827 glass
pub const SURFACE_ELEVATED: Color32 = rgba(24, 34, 56, 238);
pub const SURFACE_DEEP: Color32 = rgba(9, 14, 26, 235);
pub const SURFACE_INPUT: Color32 = Color32::from_rgb(10, 15, 28);

pub const BORDER_SUBTLE: Color32 = rgba(148, 163, 184, 58);
pub const BORDER_HI: Color32 = rgba(56, 189, 248, 125);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249); // #f1f5f9
pub const TEXT_MUTED: Color32 = Color32::from_rgb(156, 163, 175); // #9ca3af >= 5.2:1 on #111827

pub const CYAN: Color32 = Color32::from_rgb(0, 180, 255); // #00b4ff
pub const CYAN_SOFT: Color32 = Color32::from_rgb(125, 211, 252);
pub const VIOLET_SOFT: Color32 = Color32::from_rgb(196, 181, 253);
pub const EMERALD: Color32 = Color32::from_rgb(34, 197, 94); // #22c55e
pub const EMERALD_SOFT: Color32 = Color32::from_rgb(134, 239, 172);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
pub const DANGER_BG: Color32 = rgba(153, 27, 27, 195);
pub const WARN_SOFT: Color32 = Color32::from_rgb(252, 211, 77);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorIcon {
    Refresh { spin_angle: i32 }, // milliradians so Eq/Copy is trivial
    Power,
    Moon,
    Check,
    Warn,
    Setup,
    Gear,
    Dashboard,
    Devices,
    Sliders,
    Bolt,
    Folder,
    Menu,
    Battery,
    Fan,
    Home,
    Heart { filled: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnStyle {
    Ghost,
    PrimaryGradient,
    Danger,
    SubtleCyan,
}

pub fn apply_theme(ctx: &egui::Context) {
    install_turkish_and_symbol_fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(11.0, 4.5);
    style.spacing.interact_size.y = 26.0;
    style.spacing.slider_width = 150.0;
    style.spacing.slider_rail_height = 6.0;

    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.panel_fill = BG_BASE;
    v.window_fill = Color32::from_rgb(13, 20, 34);
    v.extreme_bg_color = SURFACE_INPUT;
    v.faint_bg_color = SURFACE_ELEVATED;
    v.override_text_color = Some(TEXT_PRIMARY);
    v.window_stroke = Stroke::new(1.0, BORDER_HI);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.slider_trailing_fill = true;

    v.widgets.noninteractive.bg_fill = SURFACE_INPUT;
    v.widgets.noninteractive.weak_bg_fill = SURFACE_ELEVATED;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_MUTED);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(255);

    // Distinct dark bg_fill for slider rails/checkboxes/inputs; unified pill corners for buttons
    v.widgets.inactive.bg_fill = SURFACE_INPUT;
    v.widgets.inactive.weak_bg_fill = SURFACE_ELEVATED;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, rgba(148, 163, 184, 70));
    v.widgets.inactive.fg_stroke = Stroke::new(1.2, TEXT_PRIMARY);
    v.widgets.inactive.corner_radius = CornerRadius::same(255);

    v.widgets.hovered.bg_fill = Color32::from_rgb(20, 32, 56);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(31, 44, 71);
    v.widgets.hovered.bg_stroke = Stroke::new(1.2, BORDER_HI);
    v.widgets.hovered.fg_stroke = Stroke::new(1.3, Color32::WHITE);
    v.widgets.hovered.corner_radius = CornerRadius::same(255);

    v.widgets.active.bg_fill = Color32::from_rgb(14, 65, 108);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(14, 65, 108);
    v.widgets.active.bg_stroke = Stroke::new(1.4, CYAN);
    v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.active.corner_radius = CornerRadius::same(255);

    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 180, 255, 110);
    v.selection.stroke = Stroke::new(1.2, CYAN);

    style.visuals = v;
    ctx.set_style_of(egui::Theme::Dark, style);
}

fn install_turkish_and_symbol_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let prop_candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    ];
    for path in prop_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("os_sans".into(), std::sync::Arc::new(FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "os_sans".into());
            }
            break;
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("os_mono".into(), std::sync::Arc::new(FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
                fam.insert(0, "os_mono".into());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}

pub fn glass_frame() -> Frame {
    Frame::NONE
        .fill(SURFACE_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(14))
}

pub fn glass_subcard(highlighted: bool) -> Frame {
    Frame::NONE
        .fill(SURFACE_ELEVATED)
        .stroke(Stroke::new(
            if highlighted { 2.0 } else { 1.0 },
            if highlighted { Color32::WHITE } else { BORDER_SUBTLE },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
}

pub fn paint_ambient_background(painter: &egui::Painter, rect: Rect) {
    let tl = rect.left_top() + Vec2::new(90.0, 40.0);
    for (r, a) in [(260.0, 9), (180.0, 14), (110.0, 18)] {
        painter.circle_filled(tl, r, Color32::from_rgba_unmultiplied(0, 180, 255, a));
    }
    let br = rect.right_bottom() - Vec2::new(90.0, 40.0);
    for (r, a) in [(280.0, 9), (190.0, 14), (115.0, 18)] {
        painter.circle_filled(br, r, Color32::from_rgba_unmultiplied(139, 92, 246, a));
    }
}

pub fn paint_vector_icon(painter: &egui::Painter, center: Pos2, r: f32, icon: VectorIcon, col: Color32) {
    match icon {
        VectorIcon::Refresh { spin_angle } => {
            let base = (spin_angle as f32) / 1000.0;
            let start = base - 2.35;
            let sweep = 4.65; // ~266 degrees
            let steps = 16usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let a = start + sweep * (i as f32 / steps as f32);
                pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.55, col)));

            // Arrowhead at end of arc
            let end_a = start + sweep;
            let tip = Pos2::new(center.x + r * end_a.cos(), center.y + r * end_a.sin());
            let tangent = end_a + std::f32::consts::FRAC_PI_2;
            let back = tangent + std::f32::consts::PI;
            let head_len = (r * 0.68).max(3.2);
            let p1 = Pos2::new(
                tip.x + head_len * (back + 0.55).cos(),
                tip.y + head_len * (back + 0.55).sin(),
            );
            let p2 = Pos2::new(
                tip.x + head_len * (back - 0.55).cos(),
                tip.y + head_len * (back - 0.55).sin(),
            );
            painter.add(egui::Shape::convex_polygon(vec![tip, p1, p2], col, Stroke::NONE));
        }
        VectorIcon::Power => {
            // Broken circle open at top + vertical power bar
            let start = -1.02;
            let end = std::f32::consts::PI + 1.02;
            let steps = 16usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let a = start + (end - start) * (i as f32 / steps as f32);
                pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.6, col)));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r - 0.8),
                    Pos2::new(center.x, center.y - 0.4),
                ],
                Stroke::new(1.7, col),
            );
        }
        VectorIcon::Moon => {
            // Crisp crescent moon via outer + inner arc polygon
            let mut pts = Vec::with_capacity(24);
            for i in 0..=12 {
                let a = 0.65 + 4.35 * (i as f32 / 12.0);
                pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            let c2 = Pos2::new(center.x + r * 0.42, center.y - r * 0.24);
            let r2 = r * 0.82;
            for i in (0..=10).rev() {
                let a = 0.95 + 3.75 * (i as f32 / 10.0);
                pts.push(Pos2::new(c2.x + r2 * a.cos(), c2.y + r2 * a.sin()));
            }
            painter.add(egui::Shape::line(
                {
                    let mut closed = pts;
                    if let Some(first) = closed.first().copied() {
                        closed.push(first);
                    }
                    closed
                },
                Stroke::new(1.4, col),
            ));
        }
        VectorIcon::Check => {
            let p1 = Pos2::new(center.x - r * 0.78, center.y + r * 0.05);
            let p2 = Pos2::new(center.x - r * 0.18, center.y + r * 0.68);
            let p3 = Pos2::new(center.x + r * 0.85, center.y - r * 0.62);
            painter.add(egui::Shape::line(vec![p1, p2, p3], Stroke::new(1.85, col)));
        }
        VectorIcon::Warn => {
            let top = Pos2::new(center.x, center.y - r * 0.92);
            let br = Pos2::new(center.x + r * 0.95, center.y + r * 0.82);
            let bl = Pos2::new(center.x - r * 0.95, center.y + r * 0.82);
            painter.add(egui::Shape::line(
                vec![top, br, bl, top],
                Stroke::new(1.45, col),
            ));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r * 0.28),
                    Pos2::new(center.x, center.y + r * 0.25),
                ],
                Stroke::new(1.5, col),
            );
            painter.circle_filled(Pos2::new(center.x, center.y + r * 0.56), 1.0, col);
        }
        VectorIcon::Setup => {
            // Installer tray + downward arrow
            let tray_y = center.y + r * 0.75;
            let tray_pts = vec![
                Pos2::new(center.x - r * 0.85, center.y + r * 0.20),
                Pos2::new(center.x - r * 0.85, tray_y),
                Pos2::new(center.x + r * 0.85, tray_y),
                Pos2::new(center.x + r * 0.85, center.y + r * 0.20),
            ];
            painter.add(egui::Shape::line(tray_pts, Stroke::new(1.45, col)));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r * 0.88),
                    Pos2::new(center.x, center.y + r * 0.32),
                ],
                Stroke::new(1.55, col),
            );
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(center.x - r * 0.45, center.y - r * 0.12),
                    Pos2::new(center.x, center.y + r * 0.36),
                    Pos2::new(center.x + r * 0.45, center.y - r * 0.12),
                ],
                Stroke::new(1.55, col),
            ));
        }
        VectorIcon::Gear => {
            // Crisp 8-tooth settings gear + inner hub ring
            let inner_r = r * 0.62;
            let outer_r = r * 0.96;
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = Pos2::new(center.x + inner_r * a.cos(), center.y + inner_r * a.sin());
                let p1 = Pos2::new(center.x + outer_r * a.cos(), center.y + outer_r * a.sin());
                painter.line_segment([p0, p1], Stroke::new(1.75, col));
            }
            painter.circle_stroke(center, inner_r, Stroke::new(1.5, col));
            painter.circle_filled(center, r * 0.22, SURFACE_ELEVATED);
        }
        VectorIcon::Dashboard => {
            let s = r * 0.44;
            let g = r * 0.14;
            for (dx, dy) in [(-s - g, -s - g), (g, -s - g), (-s - g, g), (g, g)] {
                let rect = Rect::from_min_size(
                    Pos2::new(center.x + dx, center.y + dy),
                    Vec2::splat(s),
                );
                painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.3, col), StrokeKind::Inside);
            }
        }
        VectorIcon::Devices => {
            let mon = Rect::from_center_size(Pos2::new(center.x, center.y - r * 0.12), Vec2::new(r * 1.65, r * 1.12));
            painter.rect_stroke(mon, CornerRadius::same(2), Stroke::new(1.4, col), StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(center.x, mon.bottom()), Pos2::new(center.x, center.y + r * 0.80)],
                Stroke::new(1.4, col),
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.45, center.y + r * 0.80), Pos2::new(center.x + r * 0.45, center.y + r * 0.80)],
                Stroke::new(1.5, col),
            );
        }
        VectorIcon::Sliders => {
            for (y_off, kx) in [(-0.55, 0.35), (0.0, -0.35), (0.55, 0.20)] {
                let y = center.y + r * y_off;
                painter.line_segment(
                    [Pos2::new(center.x - r * 0.85, y), Pos2::new(center.x + r * 0.85, y)],
                    Stroke::new(1.35, col),
                );
                painter.circle_filled(Pos2::new(center.x + r * kx, y), r * 0.24, col);
            }
        }
        VectorIcon::Bolt => {
            let pts = vec![
                Pos2::new(center.x + r * 0.18, center.y - r * 0.90),
                Pos2::new(center.x - r * 0.65, center.y + r * 0.08),
                Pos2::new(center.x - r * 0.02, center.y + r * 0.08),
                Pos2::new(center.x - r * 0.22, center.y + r * 0.90),
                Pos2::new(center.x + r * 0.65, center.y - r * 0.12),
                Pos2::new(center.x + r * 0.02, center.y - r * 0.12),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
        }
        VectorIcon::Folder => {
            let top = center.y - r * 0.62;
            let bot = center.y + r * 0.66;
            let left = center.x - r * 0.86;
            let right = center.x + r * 0.86;
            let pts = vec![
                Pos2::new(left, bot),
                Pos2::new(left, top),
                Pos2::new(center.x - r * 0.15, top),
                Pos2::new(center.x + r * 0.05, top + r * 0.26),
                Pos2::new(right, top + r * 0.26),
                Pos2::new(right, bot),
                Pos2::new(left, bot),
            ];
            painter.add(egui::Shape::line(pts, Stroke::new(1.4, col)));
        }
        VectorIcon::Menu => {
            for dy in [-0.55f32, 0.0, 0.55] {
                let y = center.y + r * dy;
                painter.line_segment(
                    [Pos2::new(center.x - r * 0.85, y), Pos2::new(center.x + r * 0.85, y)],
                    Stroke::new(1.6, col),
                );
            }
        }
        VectorIcon::Battery => {
            let body = Rect::from_center_size(
                Pos2::new(center.x - r * 0.08, center.y),
                Vec2::new(r * 1.45, r * 0.95),
            );
            painter.rect_stroke(body, CornerRadius::same(2), Stroke::new(1.4, col), StrokeKind::Inside);
            let nub = Rect::from_min_size(
                Pos2::new(body.right(), center.y - r * 0.24),
                Vec2::new(r * 0.22, r * 0.48),
            );
            painter.rect_filled(nub, CornerRadius::same(1), col);
            let fill = Rect::from_min_size(
                Pos2::new(body.left() + 2.2, body.top() + 2.2),
                Vec2::new((body.width() - 4.4) * 0.65, body.height() - 4.4),
            );
            painter.rect_filled(fill, CornerRadius::same(1), col);
        }
        VectorIcon::Fan => {
            painter.circle_stroke(center, r * 0.82, Stroke::new(1.2, col));
            painter.circle_filled(center, r * 0.22, col);
            for ang in [0.0f32, std::f32::consts::TAU / 3.0, 2.0 * std::f32::consts::TAU / 3.0] {
                let tip = Pos2::new(center.x + r * 0.68 * ang.cos(), center.y + r * 0.68 * ang.sin());
                painter.line_segment([center, tip], Stroke::new(2.0, col));
            }
        }
        VectorIcon::Home => {
            let roof = vec![
                Pos2::new(center.x - r * 0.9, center.y - r * 0.05),
                Pos2::new(center.x, center.y - r * 0.85),
                Pos2::new(center.x + r * 0.9, center.y - r * 0.05),
            ];
            painter.add(egui::Shape::line(roof, Stroke::new(1.5, col)));
            let body = Rect::from_min_max(
                Pos2::new(center.x - r * 0.62, center.y - r * 0.1),
                Pos2::new(center.x + r * 0.62, center.y + r * 0.82),
            );
            painter.rect_stroke(body, CornerRadius::same(1), Stroke::new(1.4, col), StrokeKind::Inside);
        }
        VectorIcon::Heart { filled } => {
            if filled {
                let lobe_r = r * 0.44;
                painter.circle_filled(Pos2::new(center.x - r * 0.36, center.y - r * 0.22), lobe_r, col);
                painter.circle_filled(Pos2::new(center.x + r * 0.36, center.y - r * 0.22), lobe_r, col);
                let body = vec![
                    Pos2::new(center.x - r * 0.77, center.y - r * 0.04),
                    Pos2::new(center.x, center.y - r * 0.38),
                    Pos2::new(center.x + r * 0.77, center.y - r * 0.04),
                    Pos2::new(center.x, center.y + r * 0.84),
                ];
                painter.add(egui::Shape::convex_polygon(body, col, Stroke::NONE));
            } else {
                let n = 24;
                let scale = r / 16.5;
                let cy = center.y - r * 0.08;
                let pts: Vec<Pos2> = (0..n)
                    .map(|i| {
                        let t = (i as f32 / n as f32) * std::f32::consts::TAU;
                        let hx = 16.0 * t.sin().powi(3);
                        let hy = -(13.0 * t.cos()
                            - 5.0 * (2.0 * t).cos()
                            - 2.0 * (3.0 * t).cos()
                            - (4.0 * t).cos());
                        Pos2::new(center.x + hx * scale, cy + hy * scale)
                    })
                    .collect();
                painter.add(egui::Shape::closed_line(pts, Stroke::new(1.5, col)));
            }
        }
    }
}

/// Compact clickable vector heart toggle button for favorites.
pub fn heart_icon_button(ui: &mut Ui, filled: bool, tooltip: &str) -> Response {
    let desired = Vec2::new(22.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(255),
                Color32::from_rgba_unmultiplied(239, 68, 68, 32),
            );
        }
        let col = if filled {
            Color32::from_rgb(239, 68, 68)
        } else if resp.hovered() {
            Color32::from_rgb(248, 113, 113)
        } else {
            TEXT_MUTED
        };
        paint_vector_icon(
            ui.painter(),
            rect.center(),
            6.5,
            VectorIcon::Heart { filled },
            col,
        );
    }
    resp.on_hover_text(tooltip)
}

/// Windows 11-style rounded pill toggle switch.
pub fn pill_toggle_switch(ui: &mut Ui, on: &mut bool, enabled: bool) -> Response {
    let desired = Vec2::new(38.0, 20.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut resp) = ui.allocate_exact_size(desired, sense);
    if enabled && resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let bg = if !enabled {
            SURFACE_INPUT
        } else if *on {
            CYAN
        } else {
            Color32::from_rgb(28, 36, 54)
        };
        let border = if *on && enabled {
            CYAN
        } else if resp.hovered() && enabled {
            BORDER_HI
        } else {
            rgba(148, 163, 184, 90)
        };
        p.rect(
            rect,
            CornerRadius::same(255),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let knob_r = 6.5;
        let knob_x = if *on {
            rect.right() - knob_r - 3.5
        } else {
            rect.left() + knob_r + 3.5
        };
        let knob_col = if !enabled {
            TEXT_MUTED
        } else if *on {
            Color32::from_rgb(8, 18, 30)
        } else {
            TEXT_PRIMARY
        };
        p.circle_filled(Pos2::new(knob_x, rect.center().y), knob_r, knob_col);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn pill_badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32, border: Color32) {
    let font_id = egui::FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id, fg);
    let desired = Vec2::new(galley.size().x + 20.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(255),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let text_pos = Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        p.galley(text_pos, galley, fg);
    }
}

pub fn icon_pill_badge(
    ui: &mut Ui,
    icon: VectorIcon,
    text: &str,
    fg: Color32,
    bg: Color32,
    border: Color32,
) {
    let font_id = egui::FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id, fg);
    let desired = Vec2::new(galley.size().x + 20.0 + 15.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(255),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let start_x = rect.left() + 9.0;
        let ico_center = Pos2::new(start_x + 5.5, rect.center().y);
        paint_vector_icon(p, ico_center, 4.8, icon, fg);
        let text_pos = Pos2::new(
            start_x + 16.0,
            rect.center().y - galley.size().y * 0.5,
        );
        p.galley(text_pos, galley, fg);
    }
}

/// Atomic wrapping profile chip with optional custom-profile delete (`×`) hit region.
/// Returns `(apply_clicked, delete_clicked)`.
pub fn profile_chip_button(
    ui: &mut Ui,
    label: &str,
    is_active: bool,
    removable: bool,
    enabled: bool,
) -> (bool, bool) {
    let font_id = egui::FontId::proportional(12.5);
    let fg = if enabled { TEXT_PRIMARY } else { TEXT_MUTED };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id, fg);
    let del_w = if removable { 18.0 } else { 0.0 };
    let desired = Vec2::new(galley.size().x + 22.0 + del_w, 26.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let del_rect = Rect::from_min_max(
        Pos2::new(rect.right() - del_w - 2.0, rect.top()),
        rect.right_bottom(),
    );
    let pointer_pos = resp.interact_pointer_pos().or_else(|| resp.hover_pos());
    let over_del = removable && pointer_pos.is_some_and(|pt| del_rect.contains(pt));

    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let bg = if is_active {
            Color32::from_rgba_unmultiplied(0, 180, 255, 58)
        } else if hovered {
            Color32::from_rgb(31, 44, 71)
        } else {
            SURFACE_ELEVATED
        };
        let border = if is_active {
            CYAN
        } else if hovered {
            BORDER_HI
        } else {
            BORDER_SUBTLE
        };
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(255),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let text_pos = Pos2::new(
            rect.left() + 11.0,
            rect.center().y - galley.size().y * 0.5,
        );
        p.galley(text_pos, galley, fg);

        if removable {
            let x_col = if over_del { DANGER } else { TEXT_MUTED };
            let c = Pos2::new(rect.right() - 10.0, rect.center().y);
            let s = 3.2;
            p.line_segment([Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)], Stroke::new(1.4, x_col));
            p.line_segment([Pos2::new(c.x + s, c.y - s), Pos2::new(c.x - s, c.y + s)], Stroke::new(1.4, x_col));
        }
    }

    if enabled {
        let clicked = resp.clicked();
        let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if clicked {
            if over_del {
                return (false, true);
            }
            return (true, false);
        }
    }
    (false, false)
}

pub fn styled_icon_button(
    ui: &mut Ui,
    icon: Option<VectorIcon>,
    label: &str,
    style: BtnStyle,
    enabled: bool,
) -> Response {
    let fg = if !enabled {
        Color32::from_rgba_unmultiplied(148, 163, 184, 110)
    } else {
        match style {
            BtnStyle::PrimaryGradient => Color32::WHITE,
            BtnStyle::Danger => Color32::from_rgb(254, 202, 202),
            BtnStyle::SubtleCyan => CYAN_SOFT,
            BtnStyle::Ghost => TEXT_PRIMARY,
        }
    };

    let font_id = egui::FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id.clone(), fg);
    let icon_space = if icon.is_some() { 16.0 } else { 0.0 };
    let desired = Vec2::new((galley.size().x + 22.0 + icon_space).max(58.0), 26.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let p = ui.painter();
        match style {
            BtnStyle::PrimaryGradient => {
                let fill_col = if !enabled {
                    Color32::from_rgb(28, 48, 72)
                } else if hovered {
                    Color32::from_rgb(28, 152, 232)
                } else {
                    Color32::from_rgb(14, 130, 212)
                };
                p.rect(
                    rect,
                    CornerRadius::same(255),
                    fill_col,
                    Stroke::new(
                        1.0,
                        if hovered {
                            CYAN_SOFT
                        } else {
                            Color32::from_rgba_unmultiplied(125, 211, 252, 110)
                        },
                    ),
                    StrokeKind::Inside,
                );
            }
            BtnStyle::Danger => {
                let bg = if hovered {
                    DANGER
                } else {
                    DANGER_BG
                };
                p.rect(
                    rect,
                    CornerRadius::same(255),
                    bg,
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(239, 68, 68, 145)),
                    StrokeKind::Inside,
                );
            }
            BtnStyle::SubtleCyan => {
                let bg = if hovered {
                    Color32::from_rgba_unmultiplied(0, 180, 255, 48)
                } else {
                    Color32::from_rgba_unmultiplied(0, 180, 255, 26)
                };
                p.rect(
                    rect,
                    CornerRadius::same(255),
                    bg,
                    Stroke::new(1.0, if hovered { CYAN } else { BORDER_HI }),
                    StrokeKind::Inside,
                );
            }
            BtnStyle::Ghost => {
                let bg = if hovered {
                    Color32::from_rgb(31, 44, 71)
                } else {
                    SURFACE_ELEVATED
                };
                p.rect(
                    rect,
                    CornerRadius::same(255),
                    bg,
                    Stroke::new(1.0, if hovered { BORDER_HI } else { BORDER_SUBTLE }),
                    StrokeKind::Inside,
                );
            }
        }

        if let Some(ico) = icon {
            let total_w = 13.0 + 6.0 + galley.size().x;
            let start_x = rect.center().x - total_w * 0.5;
            let ico_center = Pos2::new(start_x + 6.5, rect.center().y);
            paint_vector_icon(p, ico_center, 5.2, ico, fg);
            p.text(
                Pos2::new(start_x + 19.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                font_id,
                fg,
            );
        } else {
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                font_id,
                fg,
            );
        }
    }

    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn gradient_button(ui: &mut Ui, label: &str) -> Response {
    styled_icon_button(ui, None, label, BtnStyle::PrimaryGradient, true)
}

pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    styled_icon_button(ui, Some(VectorIcon::Moon), label, BtnStyle::Danger, true)
}

pub fn github_icon_button(ui: &mut Ui, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = if hovered {
            Color32::from_rgba_unmultiplied(0, 180, 255, 32)
        } else {
            SURFACE_ELEVATED
        };
        let border = if hovered { CYAN } else { BORDER_SUBTLE };
        let fg = if hovered { CYAN } else { TEXT_PRIMARY };
        let p = ui.painter();
        p.rect(
            rect,
            CornerRadius::same(15),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );

        let c = rect.center();
        p.circle_filled(c + Vec2::new(0.0, 0.8), 7.0, fg);
        p.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(-6.4, -3.2),
                c + Vec2::new(-5.4, -7.5),
                c + Vec2::new(-1.8, -5.0),
            ],
            fg,
            Stroke::NONE,
        ));
        p.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(6.4, -3.2),
                c + Vec2::new(5.4, -7.5),
                c + Vec2::new(1.8, -5.0),
            ],
            fg,
            Stroke::NONE,
        ));
        p.rect_filled(
            Rect::from_center_size(c + Vec2::new(0.0, 1.3), Vec2::new(8.6, 5.8)),
            CornerRadius::same(3),
            bg,
        );
        p.circle_filled(c + Vec2::new(-2.1, 1.3), 1.0, fg);
        p.circle_filled(c + Vec2::new(2.1, 1.3), 1.0, fg);
        p.rect_filled(
            Rect::from_center_size(c + Vec2::new(0.0, 6.6), Vec2::new(3.8, 3.6)),
            CornerRadius::same(1),
            fg,
        );
    }
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn paint_brand_title_sized(ui: &mut Ui, size: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(
            egui::RichText::new("rgb")
                .size(size)
                .strong()
                .color(Color32::from_rgb(56, 189, 248)),
        );
        ui.label(
            egui::RichText::new("4")
                .size(size)
                .strong()
                .color(Color32::from_rgb(167, 139, 250)),
        );
        ui.label(
            egui::RichText::new("all")
                .size(size)
                .strong()
                .color(Color32::from_rgb(52, 211, 153)),
        );
    });
}

pub fn paint_brand_title(ui: &mut Ui) {
    paint_brand_title_sized(ui, 21.0);
}

/// Enable native 8-direction edge/corner resizing on frameless windows.
pub fn handle_frameless_resize(ctx: &egui::Context, ui: &mut Ui) {
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_max {
        return;
    }
    let rect = ctx.content_rect();
    let m = 5.0;
    let c = 12.0;
    let zones = [
        ("rnw", Rect::from_min_max(rect.min, rect.min + Vec2::splat(c)), egui::ResizeDirection::NorthWest, egui::CursorIcon::ResizeNwSe),
        ("rne", Rect::from_min_max(Pos2::new(rect.right() - c, rect.top()), Pos2::new(rect.right(), rect.top() + c)), egui::ResizeDirection::NorthEast, egui::CursorIcon::ResizeNeSw),
        ("rsw", Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - c), Pos2::new(rect.left() + c, rect.bottom())), egui::ResizeDirection::SouthWest, egui::CursorIcon::ResizeNeSw),
        ("rse", Rect::from_min_max(rect.max - Vec2::splat(c), rect.max), egui::ResizeDirection::SouthEast, egui::CursorIcon::ResizeNwSe),
        ("rn", Rect::from_min_max(Pos2::new(rect.left() + c, rect.top()), Pos2::new(rect.right() - c, rect.top() + m)), egui::ResizeDirection::North, egui::CursorIcon::ResizeVertical),
        ("rs", Rect::from_min_max(Pos2::new(rect.left() + c, rect.bottom() - m), Pos2::new(rect.right() - c, rect.bottom())), egui::ResizeDirection::South, egui::CursorIcon::ResizeVertical),
        ("rw", Rect::from_min_max(Pos2::new(rect.left(), rect.top() + c), Pos2::new(rect.left() + m, rect.bottom() - c)), egui::ResizeDirection::West, egui::CursorIcon::ResizeHorizontal),
        ("re", Rect::from_min_max(Pos2::new(rect.right() - m, rect.top() + c), Pos2::new(rect.right(), rect.bottom() - c)), egui::ResizeDirection::East, egui::CursorIcon::ResizeHorizontal),
    ];
    for (id, zrect, dir, cursor) in zones {
        let resp = ui.interact(zrect, ui.scope_id().with(id), Sense::drag());
        if resp.hovered() {
            ctx.set_cursor_icon(cursor);
        }
        if resp.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
    }
}

/// Integrated Windows 11-style Minimize / Maximize / Close buttons for frameless windows.
pub fn draw_window_titlebar_controls(ui: &mut Ui, ctx: &egui::Context) {
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ui.spacing_mut().item_spacing.x = 2.0;

    // Close
    let (cr, cresp) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
    if cresp.hovered() {
        ui.painter().rect_filled(cr, CornerRadius::same(6), DANGER);
    }
    let cc = cr.center();
    let s = 4.2;
    let c_col = if cresp.hovered() { Color32::WHITE } else { TEXT_MUTED };
    ui.painter().line_segment([Pos2::new(cc.x - s, cc.y - s), Pos2::new(cc.x + s, cc.y + s)], Stroke::new(1.35, c_col));
    ui.painter().line_segment([Pos2::new(cc.x + s, cc.y - s), Pos2::new(cc.x - s, cc.y + s)], Stroke::new(1.35, c_col));
    if cresp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    // Maximize / Restore
    let (mr, mresp) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
    if mresp.hovered() {
        ui.painter().rect_filled(mr, CornerRadius::same(6), Color32::from_rgba_unmultiplied(148, 163, 184, 38));
    }
    let mc = mr.center();
    let m_col = if mresp.hovered() { TEXT_PRIMARY } else { TEXT_MUTED };
    ui.painter().rect_stroke(
        Rect::from_center_size(mc, Vec2::splat(8.5)),
        CornerRadius::same(1),
        Stroke::new(1.25, m_col),
        StrokeKind::Inside,
    );
    if mresp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    }

    // Minimize
    let (nr, nresp) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
    if nresp.hovered() {
        ui.painter().rect_filled(nr, CornerRadius::same(6), Color32::from_rgba_unmultiplied(148, 163, 184, 38));
    }
    let nc = nr.center();
    let n_col = if nresp.hovered() { TEXT_PRIMARY } else { TEXT_MUTED };
    ui.painter().line_segment(
        [Pos2::new(nc.x - 4.8, nc.y + 1.0), Pos2::new(nc.x + 4.8, nc.y + 1.0)],
        Stroke::new(1.35, n_col),
    );
    if nresp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
}

pub fn load_app_icon_data() -> Option<egui::IconData> {
    const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo-icon.png");
    if let Ok(img) = image::load_from_memory(LOGO_PNG) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        return Some(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        });
    }
    const TRAY_RGBA: &[u8] = include_bytes!("../../rgb-daemon/assets/tray_64.rgba");
    if TRAY_RGBA.len() == 64 * 64 * 4 {
        Some(egui::IconData {
            rgba: TRAY_RGBA.to_vec(),
            width: 64,
            height: 64,
        })
    } else {
        None
    }
}

pub fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo-icon.png");
    if let Ok(img) = image::load_from_memory(LOGO_PNG) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let cimg = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        return Some(ctx.load_texture("rgb4all-logo-hd", cimg, egui::TextureOptions::LINEAR));
    }
    const TRAY_RGBA: &[u8] = include_bytes!("../../rgb-daemon/assets/tray_64.rgba");
    if TRAY_RGBA.len() == 64 * 64 * 4 {
        let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], TRAY_RGBA);
        return Some(ctx.load_texture("rgb4all-logo", img, egui::TextureOptions::LINEAR));
    }
    None
}
