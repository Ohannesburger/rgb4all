use crate::i18n::{detect_default_lang, Lang};
use crate::installer::{is_process_elevated, perform_uninstall, relaunch_as_admin, UninstallPlan};
use crate::theme::{
    apply_theme, load_app_icon_data, load_logo_texture, paint_brand_title_sized, paint_vector_icon,
    styled_icon_button, BtnStyle, VectorIcon, BG_BASE, BORDER_HI, BORDER_SUBTLE, CYAN_SOFT,
    DANGER, EMERALD_SOFT, SURFACE_DEEP, SURFACE_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, WARN_SOFT,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Vec2, ViewportCommand,
};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

struct UninstallerApp {
    lang: Lang,
    install_dir: PathBuf,
    logo_tex: Option<TextureHandle>,
    running: bool,
    last_check: Instant,
    keep_config: bool, // UNCHECKED by default per user requirement
    in_progress: bool,
    completed: Option<Result<String, String>>,
    rx: Option<Receiver<Result<String, String>>>,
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
            in_progress: false,
            completed: None,
            rx: None,
            status_msg: None,
        }
    }

    fn start_uninstall(&mut self) {
        if self.in_progress {
            return;
        }
        self.in_progress = true;
        self.status_msg = None;
        let install_dir = self.install_dir.clone();
        let keep_config = self.keep_config;
        let lang = self.lang;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);

        std::thread::spawn(move || {
            let outcome = run_uninstall_steps(&install_dir, keep_config);
            let msg = match outcome {
                Ok(()) => Ok(match (lang, keep_config) {
                    (Lang::Tr, true) => {
                        "rgb4all kaldırıldı. config.toml ve state.json ayarlarınız korundu."
                            .to_string()
                    }
                    (Lang::Tr, false) => {
                        "rgb4all bilgisayarınızdan tamamen kaldırıldı.".to_string()
                    }
                    (Lang::En, true) => {
                        "rgb4all has been removed. Your config.toml and state.json settings were preserved."
                            .to_string()
                    }
                    (Lang::En, false) => {
                        "rgb4all has been completely removed from your computer.".to_string()
                    }
                }),
                Err(e) => Err(match lang {
                    Lang::Tr => format!("Kaldırma tamamlanamadı:\n{e}"),
                    Lang::En => format!("Uninstall failed:\n{e}"),
                }),
            };
            let _ = tx.send(msg);
        });
    }
}

fn run_uninstall_steps(install_dir: &Path, keep_config: bool) -> anyhow::Result<()> {
    let saved_cfg = if keep_config {
        std::fs::read(install_dir.join("config.toml")).ok()
    } else {
        None
    };
    let saved_state = if keep_config {
        std::fs::read(install_dir.join("state.json")).ok()
    } else {
        None
    };
    let saved_bat = if keep_config {
        std::fs::read(install_dir.join("plugins").join("battery.json")).ok()
    } else {
        None
    };
    let saved_fan = if keep_config {
        std::fs::read(install_dir.join("plugins").join("fan.json")).ok()
    } else {
        None
    };

    let _ = rgb_core::win_os::terminate_rgb4all_processes(None, true);
    std::thread::sleep(Duration::from_millis(250));
    rgb_core::win_os::uninstall_msi_product_if_registered();
    perform_uninstall(&UninstallPlan {
        target_dir: install_dir.to_path_buf(),
        keep_user_config: keep_config,
    })?;

    if keep_config && (saved_cfg.is_some() || saved_state.is_some() || saved_bat.is_some() || saved_fan.is_some()) {
        let _ = std::fs::create_dir_all(install_dir);
        if let Some(bytes) = saved_cfg {
            let _ = std::fs::write(install_dir.join("config.toml"), bytes);
        }
        if let Some(bytes) = saved_state {
            let _ = std::fs::write(install_dir.join("state.json"), bytes);
        }
        if saved_bat.is_some() || saved_fan.is_some() {
            let _ = std::fs::create_dir_all(install_dir.join("plugins"));
            if let Some(bytes) = saved_bat {
                let _ = std::fs::write(install_dir.join("plugins").join("battery.json"), bytes);
            }
            if let Some(bytes) = saved_fan {
                let _ = std::fs::write(install_dir.join("plugins").join("fan.json"), bytes);
            }
        }
    }
    Ok(())
}

impl eframe::App for UninstallerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Some(ref rx) = self.rx {
            if let Ok(res) = rx.try_recv() {
                self.in_progress = false;
                self.rx = None;
                match res {
                    Ok(msg) => {
                        self.completed = Some(Ok(msg));
                    }
                    Err(e) => {
                        self.status_msg = Some(e.clone());
                        self.completed = Some(Err(e));
                    }
                }
            }
        }
        if !self.in_progress && self.completed.is_none() && self.last_check.elapsed() >= Duration::from_millis(400) {
            self.last_check = Instant::now();
            self.running = rgb_core::win_os::is_rgb4all_running();
        }
        if self.in_progress {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        } else {
            ui.ctx().request_repaint_after(Duration::from_millis(400));
        }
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
                if let Some(Ok(ref done_msg)) = self.completed {
                    Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(34, 197, 94, 24))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(34, 197, 94, 110),
                        ))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                paint_vector_icon(ui.painter(), ir.center(), 6.5, VectorIcon::Check, EMERALD_SOFT);
                                ui.label(RichText::new(done_msg).size(12.5).color(EMERALD_SOFT));
                            });
                        });
                } else if self.in_progress {
                    Frame::NONE
                        .fill(SURFACE_DEEP)
                        .stroke(Stroke::new(1.0, BORDER_HI))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(if is_tr {
                                        "rgb4all kaldırılıyor, lütfen bekleyin..."
                                    } else {
                                        "Uninstalling rgb4all, please wait..."
                                    })
                                    .size(12.5)
                                    .color(CYAN_SOFT),
                                );
                            });
                        });
                } else if self.running {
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
                            if matches!(self.completed, Some(Ok(_))) {
                                if styled_icon_button(
                                    ui,
                                    None,
                                    if is_tr { "Kapat" } else { "Close" },
                                    BtnStyle::PrimaryGradient,
                                    true,
                                )
                                .clicked()
                                {
                                    ctx.send_viewport_cmd(ViewportCommand::Close);
                                }
                            } else if self.in_progress {
                                let _ = styled_icon_button(
                                    ui,
                                    None,
                                    if is_tr { "Kaldırılıyor..." } else { "Uninstalling..." },
                                    BtnStyle::Ghost,
                                    false,
                                );
                            } else if self.running {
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
                            } else {
                                if styled_icon_button(
                                    ui,
                                    None,
                                    if is_tr { "Tamamen Kaldır" } else { "Uninstall" },
                                    BtnStyle::Danger,
                                    true,
                                )
                                .clicked()
                                {
                                    self.start_uninstall();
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
                            }
                        });
                    });
                });
            });
    }
}

pub fn run_uninstaller_ui(silent: bool) -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if rgb_core::win_os::run_cleanup_if_requested(&args) {
        return Ok(());
    }

    let from_temp = args.iter().any(|a| a == "--from-temp");
    let mut target_dir: Option<PathBuf> = None;
    let mut i = 1usize;
    while i < args.len() {
        if args[i] == "--target-dir" {
            if let Some(val) = args.get(i + 1) {
                target_dir = Some(PathBuf::from(val));
                i += 1;
            }
        }
        i += 1;
    }

    let install_dir = target_dir.unwrap_or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    });

    if from_temp {
        if let Ok(cur) = std::env::current_exe() {
            rgb_core::win_os::schedule_delete_on_reboot_or_temp_sweep(&cur);
        }
    }

    if !rgb_core::win_os::is_dir_writable(&install_dir) && !is_process_elevated() {
        let admin_arg = if silent {
            "--uninstall-silent"
        } else {
            "--uninstall"
        };
        if relaunch_as_admin(admin_arg) {
            return Ok(());
        }
    }

    #[cfg(windows)]
    if !from_temp && !silent {
        if let Ok(cur) = std::env::current_exe() {
            let temp_exe = std::env::temp_dir()
                .join(format!("rgb4all-uninstaller-{}.exe", std::process::id()));
            if std::fs::copy(&cur, &temp_exe).is_ok() {
                let mut cmd = std::process::Command::new(&temp_exe);
                cmd.args([
                    "--uninstall",
                    "--from-temp",
                    "--target-dir",
                    &install_dir.display().to_string(),
                ])
                .current_dir(std::env::temp_dir());
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
    }

    if silent {
        let _ = run_uninstall_steps(&install_dir, false);
        std::process::exit(0);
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
