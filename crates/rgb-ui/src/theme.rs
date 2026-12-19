use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Margin, Rect,
    Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let pr = ((r as u16 * a as u16 + 127) / 255) as u8;
    let pg = ((g as u16 * a as u16 + 127) / 255) as u8;
    let pb = ((b as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(pr, pg, pb, a)
}

pub const BG_BASE: Color32 = Color32::from_rgb(7, 11, 20); // #070b14
pub const SURFACE_CARD: Color32 = rgba(17, 24, 39, 228); // #111827 glass
pub const SURFACE_ELEVATED: Color32 = rgba(24, 34, 56, 235);
pub const SURFACE_DEEP: Color32 = rgba(9, 14, 26, 220);

pub const BORDER_SUBTLE: Color32 = rgba(148, 163, 184, 44);
pub const BORDER_HI: Color32 = rgba(56, 189, 248, 115);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249); // #f1f5f9
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184); // #94a3b8

pub const CYAN: Color32 = Color32::from_rgb(0, 180, 255); // #00b4ff
pub const CYAN_SOFT: Color32 = Color32::from_rgb(125, 211, 252);
pub const VIOLET_SOFT: Color32 = Color32::from_rgb(196, 181, 253);
pub const EMERALD: Color32 = Color32::from_rgb(34, 197, 94); // #22c55e
pub const EMERALD_SOFT: Color32 = Color32::from_rgb(134, 239, 172);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
pub const DANGER_BG: Color32 = rgba(153, 27, 27, 185);
pub const WARN_SOFT: Color32 = Color32::from_rgb(252, 211, 77);

pub fn apply_theme(ctx: &egui::Context) {
    install_turkish_capable_fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(11.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.slider_width = 145.0;

    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.panel_fill = BG_BASE;
    v.window_fill = Color32::from_rgb(13, 20, 34);
    v.extreme_bg_color = Color32::from_rgb(9, 14, 26);
    v.faint_bg_color = SURFACE_ELEVATED;
    v.override_text_color = Some(TEXT_PRIMARY);
    v.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);

    v.widgets.noninteractive.bg_fill = SURFACE_ELEVATED;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_MUTED);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(9);

    v.widgets.inactive.bg_fill = SURFACE_ELEVATED;
    v.widgets.inactive.weak_bg_fill = SURFACE_ELEVATED;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    v.widgets.inactive.corner_radius = CornerRadius::same(9);

    v.widgets.hovered.bg_fill = Color32::from_rgb(31, 44, 71);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(31, 44, 71);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_HI);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    v.widgets.hovered.corner_radius = CornerRadius::same(9);

    v.widgets.active.bg_fill = Color32::from_rgb(14, 65, 108);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(14, 65, 108);
    v.widgets.active.bg_stroke = Stroke::new(1.2, CYAN);
    v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.active.corner_radius = CornerRadius::same(9);

    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 180, 255, 70);
    v.selection.stroke = Stroke::new(1.0, CYAN);

    style.visuals = v;
    ctx.set_style_of(egui::Theme::Dark, style);
}

fn install_turkish_capable_fonts(ctx: &egui::Context) {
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
            if highlighted { 1.5 } else { 1.0 },
            if highlighted { CYAN } else { BORDER_SUBTLE },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
}

pub fn paint_ambient_background(painter: &egui::Painter, rect: Rect) {
    // Soft radial ambient glows matching web/style.css (.ambient-a & .ambient-b)
    let tl = rect.left_top() + Vec2::new(90.0, 40.0);
    for (r, a) in [(260.0, 9), (180.0, 14), (110.0, 18)] {
        painter.circle_filled(tl, r, Color32::from_rgba_unmultiplied(0, 180, 255, a));
    }
    let br = rect.right_bottom() - Vec2::new(90.0, 40.0);
    for (r, a) in [(280.0, 9), (190.0, 14), (115.0, 18)] {
        painter.circle_filled(br, r, Color32::from_rgba_unmultiplied(139, 92, 246, a));
    }
}

pub fn pill_badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32, border: Color32) {
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

/// Primary gradient pill/button (`#0284c7` -> `#6366f1`) matching `.btn-primary`.
pub fn gradient_button(ui: &mut Ui, label: &str) -> Response {
    let font_id = egui::FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id.clone(), Color32::WHITE);
    let desired = Vec2::new((galley.size().x + 24.0).max(74.0), 30.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let hovered = resp.hovered();
        let left_col = if hovered {
            Color32::from_rgb(14, 165, 233)
        } else {
            Color32::from_rgb(2, 132, 199)
        };
        let right_col = if hovered {
            Color32::from_rgb(139, 92, 246)
        } else {
            Color32::from_rgb(99, 102, 241)
        };
        // Smooth two-stop horizontal gradient mesh
        let mut mesh = egui::Mesh::default();
        let r = rect.shrink(1.0);
        let idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(r.left_top(), left_col);
        mesh.colored_vertex(r.right_top(), right_col);
        mesh.colored_vertex(r.right_bottom(), right_col);
        mesh.colored_vertex(r.left_bottom(), left_col);
        mesh.add_triangle(idx, idx + 1, idx + 2);
        mesh.add_triangle(idx, idx + 2, idx + 3);
        p.rect_filled(rect, CornerRadius::same(9), left_col);
        p.add(egui::Shape::mesh(mesh));
        p.rect_stroke(
            rect,
            CornerRadius::same(9),
            Stroke::new(
                1.0,
                if hovered {
                    CYAN_SOFT
                } else {
                    Color32::from_rgba_unmultiplied(125, 211, 252, 95)
                },
            ),
            StrokeKind::Inside,
        );
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font_id,
            Color32::WHITE,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(12.5)
            .strong()
            .color(Color32::from_rgb(254, 202, 202)),
    )
    .fill(DANGER_BG)
    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(239, 68, 68, 125)))
    .corner_radius(CornerRadius::same(9))
    .min_size(Vec2::new(70.0, 30.0));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draw a clean vector GitHub badge button in the footer.
pub fn github_icon_button(ui: &mut Ui, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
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
            CornerRadius::same(16),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );

        // Stylized geometric GitHub octocat emblem
        let c = rect.center();
        p.circle_filled(c + Vec2::new(0.0, 1.0), 7.5, fg);
        // Ears
        p.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(-6.8, -3.5),
                c + Vec2::new(-5.8, -8.0),
                c + Vec2::new(-2.0, -5.5),
            ],
            fg,
            Stroke::NONE,
        ));
        p.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(6.8, -3.5),
                c + Vec2::new(5.8, -8.0),
                c + Vec2::new(2.0, -5.5),
            ],
            fg,
            Stroke::NONE,
        ));
        // Face cutout
        p.rect_filled(
            Rect::from_center_size(c + Vec2::new(0.0, 1.5), Vec2::new(9.2, 6.2)),
            CornerRadius::same(3),
            bg,
        );
        // Eyes
        p.circle_filled(c + Vec2::new(-2.3, 1.5), 1.1, fg);
        p.circle_filled(c + Vec2::new(2.3, 1.5), 1.1, fg);
        // Neck stem
        p.rect_filled(
            Rect::from_center_size(c + Vec2::new(0.0, 7.2), Vec2::new(4.2, 4.0)),
            CornerRadius::same(1),
            fg,
        );
    }
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draw `rgb4all` gradient-styled title text cleanly.
pub fn paint_brand_title(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(
            egui::RichText::new("rgb")
                .size(21.0)
                .strong()
                .color(Color32::from_rgb(56, 189, 248)),
        );
        ui.label(
            egui::RichText::new("4")
                .size(21.0)
                .strong()
                .color(Color32::from_rgb(167, 139, 250)),
        );
        ui.label(
            egui::RichText::new("all")
                .size(21.0)
                .strong()
                .color(Color32::from_rgb(52, 211, 153)),
        );
    });
}

pub fn load_app_icon_data() -> Option<egui::IconData> {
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
    const TRAY_RGBA: &[u8] = include_bytes!("../../rgb-daemon/assets/tray_64.rgba");
    if TRAY_RGBA.len() != 64 * 64 * 4 {
        return None;
    }
    let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], TRAY_RGBA);
    Some(ctx.load_texture("rgb4all-logo", img, egui::TextureOptions::LINEAR))
}
