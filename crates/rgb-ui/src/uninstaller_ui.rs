use crate::i18n::{detect_default_lang, Lang};
use crate::installer::{is_process_elevated, perform_uninstall, relaunch_as_admin, UninstallPlan};
use crate::theme::{
    apply_theme, load_app_icon_data, load_logo_texture, paint_brand_title_sized, paint_vector_icon,
    styled_icon_button, BtnStyle, VectorIcon, BG_BASE, BORDER_HI, BORDER_SUBTLE, DANGER,
    SURFACE_DEEP, SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, WARN_SOFT,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Vec2, ViewportCommand,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

struct UninstallerApp {
    lang: Lang,
    install_dir: PathBuf,
    logo_tex: Option<TextureHandle>,
    running: bool,
    last_check: Instant,
    keep_config: bool, // UNCHECKED by default per user requirement
    status_msg: Option<String>,
}

impl UninstallerApp {
    fn new(cc: &eframe::CreationContext<'_>, install_dir: PathBuf) -> Self {
        apply_theme(&cc.egui_ctx);
        let logo_tex = load_logo_texture(&cc.egui_ctx);
        let lang = detect_default_lang();
        let running = rgb_core::win_os::is_rgb4all_running();
        Self {
            lang,
            install_dir,
            logo_tex,
            running,
            last_check: Instant::now(),
            keep_config: false,
            status_msg: None,
        }
    }

    fn execute_uninstall(&mut self) {
        let _ = rgb_core::win_os::terminate_rgb4all_processes(None, true);
        std::thread::sleep(Duration::from_millis(300));
        rgb_core::win_os::uninstall_msi_product_if_registered();
        let res = perform_uninstall(&UninstallPlan {
            target_dir: self.install_dir.clone(),
            keep_user_config: self.keep_config,
        });
        let (title, body) = match (&res, self.lang) {
            (Ok(_), Lang::Tr) => (
                "rgb4all Kaldırma Aracı",
                if self.keep_config {
                    "rgb4all kaldırıldı. config.toml ve state.json ayarlarınız korundu."
                } else {
                    "rgb4all bilgisayarınızdan tamamen kaldırıldı."
                }
                .to_string(),
            ),
            (Ok(_), Lang::En) => (
                "rgb4all Uninstaller",
                if self.keep_config {
                    "rgb4all has been removed. Your config.toml and state.json settings were preserved."
                } else {
                    "rgb4all has been completely removed from your computer."
                }
                .to_string(),
            ),
            (Err(e), Lang::Tr) => ("rgb4all Kaldırma Hatası", format!("Kaldırma tamamlanamadı:\n{e}")),
            (Err(e), Lang::En) => ("rgb4all Uninstall Error", format!("Uninstall failed:\n{e}")),
        };
        if let Err(e) = res {
            self.status_msg = Some(e.to_string());
            show_uninst_msg(title, &body);
            return;
        }
        show_uninst_msg(title, &body);
        std::process::exit(0);
    }
}

impl eframe::App for UninstallerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_check.elapsed() >= Duration::from_millis(400) {
            self.last_check = Instant::now();
            self.running = rgb_core::win_os::is_rgb4all_running();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(400));
        let ctx = ui.ctx().clone();
        let is_tr = self.lang == Lang::Tr;

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(BG_BASE)
                    .stroke(Stroke::new(1.0, BORDER_HI))
                    .inner_margin(Margin::same(16)),
            )
            .show(ui, |ui| {
                // Integrated drag bar + close button
                ui.horizontal(|ui| {
                    let drag_rect = egui::Rect::from_min_size(
                        ui.min_rect().min,
                        Vec2::new((ui.available_width() - 36.0).max(100.0), 26.0),
                    );
                    let drag_resp = ui.interact(
                        drag_rect,
                        ui.scope_id().with("uninst_drag"),
                        Sense::drag(),
                    );
                    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    ui.label(
                        RichText::new(if is_tr {
                            "rgb4all Kaldırma Aracı"
                        } else {
                            "rgb4all Uninstaller"
                        })
                        .size(12.0)
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(r, CornerRadius::same(6), DANGER);
                        }
                        let c = r.center();
                        let s = 4.2;
                        ui.painter().line_segment(
                            [egui::Pos2::new(c.x - s, c.y - s), egui::Pos2::new(c.x + s, c.y + s)],
                            Stroke::new(1.4, TEXT_PRIMARY),
                        );
                        ui.painter().line_segment(
                            [egui::Pos2::new(c.x + s, c.y - s), egui::Pos2::new(c.x - s, c.y + s)],
                            Stroke::new(1.4, TEXT_PRIMARY),
                        );
                        if resp.clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                });

                ui.add_space(10.0);
                // Brand header with full-box lightbulb-cat logo
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    let (box_rect, _) = ui.allocate_exact_size(Vec2::splat(60.0), Sense::hover());
                    ui.painter().rect(
                        box_rect,
                        CornerRadius::same(13),
                        SURFACE_ELEVATED,
                        Stroke::new(1.2, BORDER_HI),
                        StrokeKind::Inside,
                    );
                    if let Some(ref tex) = self.logo_tex {
                        ui.painter().image(
                            tex.id(),
                            box_rect.shrink(4.0),
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        paint_brand_title_sized(ui, 23.0);
                        ui.label(
                            RichText::new(self.install_dir.display().to_string())
                                .monospace()
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(16.0);
                if self.running {
                    Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 26))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(245, 158, 11, 120),
                        ))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                paint_vector_icon(ui.painter(), ir.center(), 6.5, VectorIcon::Warn, WARN_SOFT);
                                ui.label(
                                    RichText::new(if is_tr {
                                        "rgb4all şu anda çalışıyor. Kaldırmadan önce kapatılması gerekiyor."
                                    } else {
                                        "rgb4all is currently running. It must be closed before uninstalling."
                                    })
                                    .size(12.5)
                                    .color(WARN_SOFT),
                                );
                            });
                        });
                } else {
                    Frame::NONE
                        .fill(SURFACE_DEEP)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.checkbox(
                                &mut self.keep_config,
                                if is_tr {
                                    "Ayarlarımı ve profillerimi koru (config.toml & state.json)"
                                } else {
                                    "Keep my settings and profiles (config.toml & state.json)"
                                },
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(if is_tr {
                                    "İşaretlenmezse rgb4all tüm dosyaları, kısayolları ve kayıtları ile bilgisayardan tamamen temizlenir."
                                } else {
                                    "If unchecked, rgb4all will be completely removed including all files, shortcuts, and settings."
                                })
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                        });
                }

                if let Some(ref m) = self.status_msg {
                    ui.add_space(6.0);
                    ui.label(RichText::new(m).size(11.0).color(WARN_SOFT));
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if self.running {
                                if styled_icon_button(
                                    ui,
                                    Some(VectorIcon::Power),
                                    if is_tr { "rgb4all'u Kapat" } else { "Close rgb4all" },
                                    BtnStyle::PrimaryGradient,
                                    true,
                                )
                                .clicked()
                                {
                                    let _ = rgb_core::win_os::terminate_rgb4all_processes(None, true);
                                    std::thread::sleep(Duration::from_millis(300));
                                    self.running = rgb_core::win_os::is_rgb4all_running();
                                }
                            } else if styled_icon_button(
                                ui,
                                None,
                                if is_tr { "Tamamen Kaldır" } else { "Uninstall" },
                                BtnStyle::Danger,
                                true,
                            )
                            .clicked()
                            {
                                self.execute_uninstall();
                            }

                            if styled_icon_button(
                                ui,
                                None,
                                if is_tr { "İptal" } else { "Cancel" },
                                BtnStyle::Ghost,
                                true,
                            )
                            .clicked()
                            {
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        });
                    });
                });
            });
    }
}

#[cfg(windows)]
fn show_uninst_msg(title: &str, body: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
    };
    let t: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let b: Vec<u16> = OsStr::new(body).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            b.as_ptr(),
            t.as_ptr(),
            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

#[cfg(not(windows))]
fn show_uninst_msg(_title: &str, _body: &str) {}

pub fn run_uninstaller_ui(silent: bool) -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if rgb_core::win_os::run_cleanup_if_requested(&args) {
        return Ok(());
    }

    let install_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));

    if silent {
        let _ = rgb_core::win_os::terminate_rgb4all_processes(None, true);
        rgb_core::win_os::uninstall_msi_product_if_registered();
        let _ = perform_uninstall(&UninstallPlan {
            target_dir: install_dir,
            keep_user_config: false,
        });
        std::process::exit(0);
    }

    if !rgb_core::win_os::is_dir_writable(&install_dir) && !is_process_elevated() {
        if relaunch_as_admin("") {
            return Ok(());
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("rgb4all Uninstaller")
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size([490.0, 295.0]);
    if let Some(icon) = load_app_icon_data() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    eframe::run_native(
        "rgb4all Uninstaller",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(UninstallerApp::new(cc, install_dir)))),
    )
}
