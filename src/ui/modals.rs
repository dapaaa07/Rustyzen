use crate::locales::tr;
use crate::types::{APP_VERSION, Language, NotifStatus, ReleaseInfo, ToastNotification};
use crate::ui::theme::{ButtonVariant, UiKitPalette, uikit_button};
use crate::win_os::{open_external_url, render_gdi_label_rgba};
use egui::{Align2, Color32, CornerRadius, Frame, Shadow, Stroke, TextureHandle};

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    DeletePreset(String),
}

#[derive(Debug, Clone)]
pub enum ActiveModal {
    None,
    LocaleSelector,
    NewPresetPrompt { input: String },
    Confirm { message: String, action: ConfirmAction },
    UpdateAvailable { info: ReleaseInfo, downloading: bool },
}

pub enum ModalResult {
    None,
    ChangeLanguage(Language),
    CreatePreset(String),
    Confirmed(ConfirmAction),
    StartSelfUpdate(String),
}

#[derive(Default)]
pub struct LocaleLabelTextures {
    pub ch: Option<TextureHandle>,
    pub ko: Option<TextureHandle>,
}

impl LocaleLabelTextures {
    fn get_or_load(&mut self, ctx: &egui::Context, lang: Language) -> Option<&TextureHandle> {
        let slot = match lang {
            Language::Ch => &mut self.ch,
            Language::Ko => &mut self.ko,
            _ => return None,
        };
        if slot.is_none() {
            let (font, label) = match lang {
                Language::Ch => ("Microsoft YaHei", "简体中文"),
                Language::Ko => ("Malgun Gothic", "한국어"),
                _ => return None,
            };
            if let Some((w, h, rgba)) = render_gdi_label_rgba(label, font, 22, 96, [255, 255, 255]) {
                let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
                let id = format!("locale_lbl_{}", lang.code());
                *slot = Some(ctx.load_texture(id, img, egui::TextureOptions::LINEAR));
            }
        }
        slot.as_ref()
    }
}

pub fn render_modals(
    ctx: &egui::Context,
    modal: &mut ActiveModal,
    current_lang: Language,
    p: &UiKitPalette,
    locale_tex: &mut LocaleLabelTextures,
) -> ModalResult {
    let mut result = ModalResult::None;
    if matches!(modal, ActiveModal::None) {
        return result;
    }

    let screen = ctx.content_rect();
    // Backdrop rgba(0,0,0,0.75) matching src/index.scss line 53
    egui::Area::new(egui::Id::unique("uikit_modal_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 191));
            if resp.clicked() {
                *modal = ActiveModal::None;
            }
        });

    let mut close_modal = false;
    egui::Window::new("uikit_modal_dialog")
        .order(egui::Order::Tooltip)
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(420.0, 0.0))
        .frame(
            Frame::NONE
                .fill(Color32::from_rgb(0x1e, 0x87, 0xf0)) // exact src/index.scss #1e87f0
                .inner_margin(egui::Margin::same(26))
                .shadow(Shadow {
                    offset: [0, 10],
                    blur: 30,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 120),
                }),
        )
        .show(ctx, |ui| {
            ui.style_mut().visuals.override_text_color = Some(Color32::WHITE);
            match modal {
                ActiveModal::None => {}
                ActiveModal::LocaleSelector => {
                    let title = tr(
                        current_lang,
                        "app.localeSelectorModalTitle",
                        "Change language",
                    );
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(title).size(22.0).color(Color32::WHITE));
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let close_btn = egui::Button::new(
                                    egui::RichText::new("✕").size(15.0).color(Color32::WHITE),
                                )
                                .frame(false);
                                let r = ui.add(close_btn);
                                if r.hovered() {
                                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if r.clicked() {
                                    close_modal = true;
                                }
                            },
                        );
                    });
                    ui.add_space(12.0);

                    // Clean embedded language list inside the modal (no Z-order clipping)
                    let list_bg = Color32::from_rgb(28, 30, 34);
                    let row_hover = Color32::from_rgb(46, 52, 62);
                    let row_active = Color32::from_rgb(16, 106, 196);
                    Frame::NONE
                        .fill(list_bg)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55)))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for &lang_opt in Language::all() {
                                let is_cur = lang_opt == current_lang;
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), 30.0),
                                    egui::Sense::click(),
                                );
                                if resp.hovered() {
                                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let bg = if is_cur {
                                    row_active
                                } else if resp.hovered() {
                                    row_hover
                                } else {
                                    Color32::TRANSPARENT
                                };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter()
                                        .rect_filled(rect, CornerRadius::same(2), bg);
                                }

                                // Use GDI-rasterized texture for Ch/Ko when not active font
                                if matches!(lang_opt, Language::Ch | Language::Ko)
                                    && current_lang != lang_opt
                                {
                                    if let Some(tex) = locale_tex.get_or_load(ctx, lang_opt) {
                                        let img_rect = egui::Rect::from_min_size(
                                            egui::pos2(rect.left() + 10.0, rect.center().y - 11.0),
                                            egui::vec2(96.0, 22.0),
                                        );
                                        ui.painter().image(
                                            tex.id(),
                                            img_rect,
                                            egui::Rect::from_min_max(
                                                egui::pos2(0.0, 0.0),
                                                egui::pos2(1.0, 1.0),
                                            ),
                                            Color32::WHITE,
                                        );
                                    }
                                } else {
                                    ui.painter().text(
                                        egui::pos2(rect.left() + 12.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        lang_opt.native_name(),
                                        egui::FontId::proportional(14.5),
                                        Color32::WHITE,
                                    );
                                }

                                if is_cur {
                                    ui.painter().text(
                                        egui::pos2(rect.right() - 12.0, rect.center().y),
                                        egui::Align2::RIGHT_CENTER,
                                        "✓",
                                        egui::FontId::proportional(14.0),
                                        Color32::WHITE,
                                    );
                                }

                                if resp.clicked() {
                                    result = ModalResult::ChangeLanguage(lang_opt);
                                    close_modal = true;
                                }
                            }
                        });

                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        close_modal = true;
                    }
                }
                ActiveModal::NewPresetPrompt { input } => {
                    let prompt_msg = tr(
                        current_lang,
                        "ryzenAdjBottomBar.prompt",
                        "New preset name",
                    );
                    ui.label(egui::RichText::new(prompt_msg).size(18.0).color(Color32::WHITE));
                    ui.add_space(12.0);
                    let te = egui::TextEdit::singleline(input)
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(10, 8));
                    let resp = ui.add(te);
                    resp.request_focus();
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ok_clicked = uikit_button(ui, "Ok", ButtonVariant::Default, p, false).clicked()
                                || ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if ok_clicked {
                                result = ModalResult::CreatePreset(input.clone());
                                close_modal = true;
                            }
                            ui.add_space(10.0);
                            if uikit_button(ui, "Cancel", ButtonVariant::Default, p, false).clicked()
                                || ui.input(|i| i.key_pressed(egui::Key::Escape))
                            {
                                close_modal = true;
                            }
                        });
                    });
                }
                ActiveModal::Confirm { message, action } => {
                    ui.label(egui::RichText::new(message.as_str()).size(16.0).color(Color32::WHITE));
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if uikit_button(ui, "Ok", ButtonVariant::Default, p, false).clicked()
                                || ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                result = ModalResult::Confirmed(action.clone());
                                close_modal = true;
                            }
                            ui.add_space(10.0);
                            if uikit_button(ui, "Cancel", ButtonVariant::Default, p, false).clicked()
                                || ui.input(|i| i.key_pressed(egui::Key::Escape))
                            {
                                close_modal = true;
                            }
                        });
                    });
                }
                ActiveModal::UpdateAvailable { info, downloading } => {
                    let title = tr(current_lang, "updateModal.title", "Update Available");
                    ui.label(egui::RichText::new(title).size(22.0).color(Color32::WHITE));
                    ui.add_space(6.0);
                    let ver_line = format!(
                        "v{APP_VERSION} -> {}  ({})",
                        info.tag_name,
                        if info.name.is_empty() {
                            &info.tag_name
                        } else {
                            &info.name
                        }
                    );
                    ui.label(egui::RichText::new(ver_line).size(14.5).strong().color(Color32::WHITE));
                    ui.add_space(10.0);

                    if !info.body.trim().is_empty() {
                        Frame::NONE
                            .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 45))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .max_height(150.0)
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(info.body.trim())
                                                    .size(13.0)
                                                    .color(Color32::WHITE),
                                            )
                                            .wrap(),
                                        );
                                    });
                            });
                        ui.add_space(14.0);
                    }

                    if *downloading {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().color(Color32::WHITE));
                            ui.add_space(8.0);
                            let dl_txt = tr(
                                current_lang,
                                "updateModal.downloading",
                                "Downloading and installing update...",
                            );
                            ui.label(egui::RichText::new(dl_txt).size(14.5).color(Color32::WHITE));
                        });
                    } else {
                        ui.horizontal(|ui| {
                            if let Some(dl_url) = &info.download_url {
                                let dl_btn = tr(
                                    current_lang,
                                    "updateModal.downloadAndUpdate",
                                    "Download & Update",
                                );
                                if uikit_button(ui, &dl_btn, ButtonVariant::Default, p, false)
                                    .clicked()
                                {
                                    *downloading = true;
                                    result = ModalResult::StartSelfUpdate(dl_url.clone());
                                }
                                ui.add_space(8.0);
                            }

                            let open_btn = tr(
                                current_lang,
                                "updateModal.openReleasePage",
                                "Open Release Page",
                            );
                            if uikit_button(ui, &open_btn, ButtonVariant::Default, p, false)
                                .clicked()
                            {
                                open_external_url(&info.html_url);
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let later_btn =
                                        tr(current_lang, "updateModal.later", "Later");
                                    if uikit_button(
                                        ui,
                                        &later_btn,
                                        ButtonVariant::Default,
                                        p,
                                        false,
                                    )
                                    .clicked()
                                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                                    {
                                        close_modal = true;
                                    }
                                },
                            );
                        });
                    }
                }
            }
        });

    if close_modal {
        *modal = ActiveModal::None;
    }
    result
}

pub fn render_notifications(ctx: &egui::Context, notifications: &[ToastNotification], p: &UiKitPalette) {
    if notifications.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::unique("uikit_notifications_top_center"))
        .order(egui::Order::Tooltip)
        .anchor(Align2::CENTER_TOP, egui::vec2(0.0, 14.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for n in notifications {
                    let fg = match n.status {
                        NotifStatus::Primary => p.primary,
                        NotifStatus::Success => p.success,
                        NotifStatus::Warning => p.warning,
                        NotifStatus::Danger => p.danger,
                    };
                    Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(229, 229, 229)))
                        .corner_radius(CornerRadius::same(2))
                        .inner_margin(egui::Margin::symmetric(18, 12))
                        .shadow(Shadow {
                            offset: [0, 5],
                            blur: 15,
                            spread: 0,
                            color: Color32::from_rgba_unmultiplied(0, 0, 0, 40),
                        })
                        .show(ui, |ui| {
                            ui.set_min_width(320.0);
                            ui.set_max_width(480.0);
                            ui.label(egui::RichText::new(&n.message).size(15.0).color(fg));
                        });
                    ui.add_space(6.0);
                }
            });
        });
}
