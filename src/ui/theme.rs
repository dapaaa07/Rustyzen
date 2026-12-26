use crate::types::LightMode;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke, Visuals};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct UiKitPalette {
    pub bg: Color32,
    pub header_bg: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub text: Color32,
    pub heading: Color32,
    pub muted: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub danger: Color32,
    pub danger_hover: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub border: Color32,
    pub input_bg: Color32,
    pub input_text: Color32,
    pub stripe_bg: Color32,
    pub label_bg: Color32,
    pub label_text: Color32,
    pub btn_default_bg: Color32,
    pub btn_default_hover: Color32,
    pub btn_default_text: Color32,
    pub btn_default_border: Color32,
    pub badge_red: Color32,
    pub badge_gray: Color32,
    pub tab_active_border: Color32,
    pub shadow_color: Color32,
}

pub fn palette(mode: LightMode) -> UiKitPalette {
    match mode {
        LightMode::Light => UiKitPalette {
            bg: Color32::WHITE,
            header_bg: Color32::from_rgba_unmultiplied(128, 128, 128, 38),
            card_bg: Color32::WHITE,
            card_border: Color32::from_rgb(229, 229, 229),
            text: Color32::from_rgb(102, 102, 102),
            heading: Color32::from_rgb(51, 51, 51),
            muted: Color32::from_rgb(153, 153, 153),
            primary: Color32::from_rgb(0x1e, 0x87, 0xf0),
            primary_hover: Color32::from_rgb(0x0f, 0x7a, 0xe5),
            danger: Color32::from_rgb(0xf0, 0x50, 0x6e),
            danger_hover: Color32::from_rgb(0xee, 0x39, 0x5b),
            success: Color32::from_rgb(0x32, 0xd2, 0x96),
            warning: Color32::from_rgb(0xfa, 0xa0, 0x5a),
            border: Color32::from_rgb(229, 229, 229),
            input_bg: Color32::WHITE,
            input_text: Color32::from_rgb(102, 102, 102),
            stripe_bg: Color32::from_rgb(248, 248, 248),
            label_bg: Color32::from_rgb(0x1e, 0x87, 0xf0),
            label_text: Color32::WHITE,
            btn_default_bg: Color32::WHITE,
            btn_default_hover: Color32::from_rgb(245, 245, 245),
            btn_default_text: Color32::from_rgb(51, 51, 51),
            btn_default_border: Color32::from_rgb(229, 229, 229),
            badge_red: Color32::from_rgb(0xEE, 0x00, 0x00),
            badge_gray: Color32::from_rgb(0x88, 0x88, 0x88),
            tab_active_border: Color32::from_rgb(0x1e, 0x87, 0xf0),
            shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 22),
        },
        LightMode::Dark => UiKitPalette {
            bg: Color32::from_rgb(0x22, 0x22, 0x22),
            header_bg: Color32::from_rgba_unmultiplied(128, 128, 128, 38),
            card_bg: Color32::from_rgb(0x1e, 0x87, 0xf0),
            card_border: Color32::from_rgba_unmultiplied(255, 255, 255, 45),
            text: Color32::from_rgba_unmultiplied(255, 255, 255, 195),
            heading: Color32::WHITE,
            muted: Color32::from_rgba_unmultiplied(255, 255, 255, 150),
            primary: Color32::from_rgb(0x1e, 0x87, 0xf0),
            primary_hover: Color32::from_rgb(0x0f, 0x7a, 0xe5),
            danger: Color32::from_rgb(0xf0, 0x50, 0x6e),
            danger_hover: Color32::from_rgb(0xee, 0x39, 0x5b),
            success: Color32::from_rgb(0x32, 0xd2, 0x96),
            warning: Color32::from_rgb(0xfa, 0xa0, 0x5a),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 35),
            input_bg: Color32::from_rgb(48, 48, 48),
            input_text: Color32::WHITE,
            stripe_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            label_bg: Color32::WHITE,
            label_text: Color32::from_rgb(102, 102, 102),
            btn_default_bg: Color32::TRANSPARENT,
            btn_default_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 25),
            btn_default_text: Color32::WHITE,
            btn_default_border: Color32::from_rgba_unmultiplied(255, 255, 255, 80),
            badge_red: Color32::from_rgb(0xEE, 0x00, 0x00),
            badge_gray: Color32::from_rgb(0x88, 0x88, 0x88),
            tab_active_border: Color32::WHITE,
            shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 60),
        },
    }
}

pub fn install_fonts(ctx: &egui::Context, lang: crate::types::Language) {
    let mut fonts = FontDefinitions::default();
    let mut order: Vec<String> = Vec::new();

    // Load Arial (exact match for src/index.scss font-family: Arial, Helvetica, sans-serif)
    // Load heavy CJK fonts only when Ch/Ko locale is active to keep RAM < 50MB.
    let mut candidates: Vec<(&str, &str)> = vec![
        ("arial", "C:\\Windows\\Fonts\\arial.ttf"),
        ("segoe_emoji", "C:\\Windows\\Fonts\\seguiemj.ttf"),
    ];
    match lang {
        crate::types::Language::Ch => candidates.push(("msyh", "C:\\Windows\\Fonts\\msyh.ttc")),
        crate::types::Language::Ko => candidates.push(("malgun", "C:\\Windows\\Fonts\\malgun.ttf")),
        _ => {}
    }

    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            order.push(name.to_string());
        }
    }

    if !order.is_empty() {
        fonts.families.insert(FontFamily::Proportional, order.clone());
        fonts.families.insert(FontFamily::Monospace, order);
    }
    ctx.set_fonts(fonts);
}

pub fn apply_uikit_visuals(ctx: &egui::Context, mode: LightMode) {
    let p = palette(mode);
    let mut visuals = match mode {
        LightMode::Light => Visuals::light(),
        LightMode::Dark => Visuals::dark(),
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = if mode == LightMode::Light {
        Color32::from_rgb(252, 252, 253)
    } else {
        Color32::from_rgb(44, 46, 52)
    };
    visuals.window_stroke = Stroke::new(
        1.0,
        if mode == LightMode::Light {
            Color32::from_rgb(210, 214, 220)
        } else {
            Color32::from_rgb(80, 84, 94)
        },
    );
    visuals.window_corner_radius = CornerRadius::same(4);
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.stripe_bg;
    visuals.override_text_color = Some(p.text);
    visuals.widgets.noninteractive.bg_fill = p.bg;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.input_text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.heading);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(185, 185, 185));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(2);
    visuals.widgets.hovered.bg_fill = p.btn_default_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.heading);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(2);
    visuals.widgets.active.bg_fill = p.primary;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(2);
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: p.shadow_color,
    };
    ctx.set_visuals(visuals);
    ctx.global_style_mut(|style| {
        style.interaction.tooltip_delay = 0.05;
        style.interaction.show_tooltips_only_when_still = false;
    });
}

pub fn uikit_button(
    ui: &mut egui::Ui,
    text: &str,
    variant: ButtonVariant,
    p: &UiKitPalette,
    small: bool,
) -> egui::Response {
    let (bg, hover_bg, fg, border) = match variant {
        ButtonVariant::Primary => (p.primary, p.primary_hover, Color32::WHITE, p.primary),
        ButtonVariant::Danger => (p.danger, p.danger_hover, Color32::WHITE, p.danger),
        ButtonVariant::Default => (
            p.btn_default_bg,
            p.btn_default_hover,
            p.btn_default_text,
            p.btn_default_border,
        ),
    };
    let pad = if small {
        egui::vec2(15.0, 5.0)
    } else {
        egui::vec2(26.0, 9.0)
    };
    let font_size = if small { 12.0 } else { 14.0 };
    let rich = egui::RichText::new(text.to_uppercase())
        .size(font_size)
        .color(fg);

    let resp = ui.scope(|ui| {
        ui.spacing_mut().button_padding = pad;
        ui.visuals_mut().widgets.hovered.weak_bg_fill = hover_bg;
        ui.visuals_mut().widgets.hovered.bg_fill = hover_bg;
        let btn = egui::Button::new(rich)
            .fill(bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(CornerRadius::same(0))
            .min_size(egui::vec2(0.0, if small { 28.0 } else { 38.0 }))
            .frame(true);
        ui.add(btn)
    });
    if resp.inner.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.inner
}

#[derive(Clone, Copy)]
pub enum ButtonVariant {
    Primary,
    Default,
    Danger,
}

pub fn uikit_card(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    title: &str,
    small_padding: bool,
    min_width: Option<f32>,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let pad = if small_padding { 15.0 } else { 26.0 };
    let frame = egui::Frame::NONE
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0, p.card_border))
        .inner_margin(egui::Margin::same(pad as i8))
        .shadow(Shadow {
            offset: [0, 5],
            blur: 15,
            spread: 0,
            color: p.shadow_color,
        });

    frame.show(ui, |ui| {
        if let Some(w) = min_width {
            ui.set_min_width(w);
        }
        let title_color = if p.card_bg == p.primary {
            Color32::WHITE
        } else {
            p.heading
        };
        let body_color = if p.card_bg == p.primary {
            Color32::from_rgba_unmultiplied(255, 255, 255, 225)
        } else {
            p.text
        };
        ui.style_mut().visuals.override_text_color = Some(body_color);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(20.0)
                    .strong()
                    .color(title_color),
            );
            ui.add_space(10.0);
            add_contents(ui);
        });
    });
}

/// UIkit-style `<input type="number">` with stacked up/down spinner buttons on the right.
pub fn uikit_number_input(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    buf: &mut String,
    value: &mut i32,
    min: i32,
    max: i32,
    step: i32,
    width: f32,
    height: f32,
) -> bool {
    let mut changed = false;
    let stepper_w = 22.0;
    let frame_stroke = Stroke::new(1.0, p.border);

    egui::Frame::NONE
        .fill(p.input_bg)
        .stroke(frame_stroke)
        .corner_radius(CornerRadius::ZERO)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_height(height);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

                let text_w = (width - stepper_w).max(36.0);
                let te_resp = ui.add_sized(
                    egui::vec2(text_w, height),
                    egui::TextEdit::singleline(buf)
                        .frame(egui::Frame::NONE)
                        .text_color(p.input_text)
                        .align(egui::Align2::LEFT_CENTER)
                        .margin(egui::Margin::symmetric(10, 0)),
                );
                if te_resp.changed() {
                    if let Ok(parsed) = buf.trim().parse::<i32>() {
                        let clamped = parsed.clamp(min, max);
                        if clamped != *value {
                            *value = clamped;
                            changed = true;
                        }
                    }
                }
                if te_resp.has_focus() {
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                        let next = (*value + step).clamp(min, max);
                        if next != *value {
                            *value = next;
                            *buf = next.to_string();
                            changed = true;
                        }
                    } else if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        let next = (*value - step).clamp(min, max);
                        if next != *value {
                            *value = next;
                            *buf = next.to_string();
                            changed = true;
                        }
                    }
                }
                if te_resp.lost_focus() {
                    *buf = value.to_string();
                }

                // Vertical divider + stacked Up/Down stepper buttons
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    let half_h = height * 0.5;

                    if draw_stepper_half(ui, p, stepper_w, half_h, true).clicked() {
                        let next = (*value + step).clamp(min, max);
                        if next != *value {
                            *value = next;
                            *buf = next.to_string();
                            changed = true;
                        }
                    }
                    if draw_stepper_half(ui, p, stepper_w, half_h, false).clicked() {
                        let next = (*value - step).clamp(min, max);
                        if next != *value {
                            *value = next;
                            *buf = next.to_string();
                            changed = true;
                        }
                    }
                });
            });
        });

    changed
}

fn draw_stepper_half(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    w: f32,
    h: f32,
    is_up: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let bg = if resp.is_pointer_button_down_on() {
        p.primary
    } else if resp.hovered() {
        p.btn_default_hover
    } else {
        p.stripe_bg
    };
    let fg = if resp.is_pointer_button_down_on() {
        Color32::WHITE
    } else {
        p.heading
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, bg);
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(1.0, p.border),
    );
    if is_up {
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(0.5, p.border),
        );
    }

    // Crisp triangle arrow
    let c = rect.center();
    let dx = 4.0;
    let dy = 2.5;
    let pts = if is_up {
        vec![
            egui::pos2(c.x, c.y - dy),
            egui::pos2(c.x - dx, c.y + dy),
            egui::pos2(c.x + dx, c.y + dy),
        ]
    } else {
        vec![
            egui::pos2(c.x - dx, c.y - dy),
            egui::pos2(c.x + dx, c.y - dy),
            egui::pos2(c.x, c.y + dy),
        ]
    };
    painter.add(egui::Shape::convex_polygon(pts, fg, Stroke::NONE));

    resp
}

/// UIkit-style `.uk-range` slider: visible horizontal track + circular thumb, vertically centered.
pub fn uikit_range_slider(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    value: &mut i32,
    min: i32,
    max: i32,
    width: f32,
    height: f32,
) -> bool {
    let thumb_r = 7.5_f32;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(width, height),
        egui::Sense::click_and_drag(),
    );
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let track_left = rect.left() + thumb_r;
    let track_right = (rect.right() - thumb_r).max(track_left + 1.0);
    let track_span = track_right - track_left;
    let cy = rect.center().y;

    let mut changed = false;
    if (resp.clicked() || resp.dragged()) && max > min {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_left) / track_span).clamp(0.0, 1.0);
            let new_val = (min as f32 + t * (max - min) as f32).round() as i32;
            let clamped = new_val.clamp(min, max);
            if clamped != *value {
                *value = clamped;
                changed = true;
            }
        }
    }

    let t = if max > min {
        ((*value - min) as f32 / (max - min) as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_x = track_left + t * track_span;

    let painter = ui.painter();
    let track_rect = egui::Rect::from_min_max(
        egui::pos2(track_left, cy - 2.0),
        egui::pos2(track_right, cy + 2.0),
    );
    let track_bg = if p.bg == Color32::WHITE {
        Color32::from_rgb(220, 220, 220)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 65)
    };
    painter.rect_filled(track_rect, CornerRadius::same(2), track_bg);

    // Subtle primary fill up to thumb
    let active_rect = egui::Rect::from_min_max(
        egui::pos2(track_left, cy - 2.0),
        egui::pos2(thumb_x.max(track_left), cy + 2.0),
    );
    painter.rect_filled(active_rect, CornerRadius::same(2), p.primary);

    // Circular UIkit thumb
    let thumb_center = egui::pos2(thumb_x, cy);
    let thumb_fill = Color32::WHITE;
    let thumb_border = if resp.hovered() || resp.dragged() {
        p.primary
    } else {
        Color32::from_rgb(175, 175, 175)
    };
    painter.circle_filled(thumb_center, thumb_r, thumb_fill);
    painter.circle_stroke(thumb_center, thumb_r, Stroke::new(1.5, thumb_border));

    changed
}

/// UIkit-style `(i)` info circle that pops up a small explanation card on hover.
pub fn uikit_info_icon(ui: &mut egui::Ui, p: &UiKitPalette, title: &str, desc: &str) {
    let (icon_rect, icon_resp) =
        ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
    let hovered = icon_resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Help);
    }

    let c = icon_rect.center();
    let icon_color = if hovered { p.primary } else { p.muted };
    ui.painter()
        .circle_stroke(c, 8.5, Stroke::new(1.4, icon_color));
    ui.painter().text(
        c,
        egui::Align2::CENTER_CENTER,
        "i",
        egui::FontId::proportional(12.0),
        icon_color,
    );

    if !desc.is_empty() {
        icon_resp.on_hover_ui(|ui| {
            ui.set_max_width(290.0);
            if !title.is_empty() {
                ui.label(
                    egui::RichText::new(title)
                        .size(13.0)
                        .strong()
                        .color(p.heading),
                );
                ui.add_space(4.0);
            }
            ui.add(
                egui::Label::new(egui::RichText::new(desc).size(12.5).color(p.text)).wrap(),
            );
        });
    }
}
