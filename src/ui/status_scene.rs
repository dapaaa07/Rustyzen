use crate::locales::tr;
use crate::types::{Language, LightMode, StatusData, StatusFetchState};
use crate::ui::theme::{ButtonVariant, UiKitPalette, uikit_button};
use egui::{Color32, CornerRadius, Pos2, Shadow, Stroke};
use std::f32::consts::PI;

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
    )
}

/// Draws a 10-segment semicircular gauge matching `react-gauge-chart` (`nrOfLevels={10}`)
fn draw_gauge_chart(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    percent: f32,
    value_text: &str,
    label_text: &str,
    text_color: Color32,
    card_w: f32,
) {
    let inner_w = card_w - 32.0;
    ui.allocate_ui(egui::vec2(card_w, 224.0), |ui| {
        egui::Frame::NONE
            .fill(p.bg)
            .stroke(Stroke::new(1.0, p.border))
            .inner_margin(egui::Margin::same(16))
            .shadow(Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: p.shadow_color,
            })
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.vertical(|ui| {
                    let gauge_h = 148.0;
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(inner_w, gauge_h),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter_at(rect);

                    let center = Pos2::new(rect.center().x, rect.bottom() - 26.0);
                    let outer_r = 104.0;
                    let inner_r = 76.0;
                    let levels = 10usize;
                    let gap_rad = 0.035_f32;
                    let total_arc = PI;
                    let seg_span =
                        (total_arc - gap_rad * (levels as f32 - 1.0)) / levels as f32;

                    let green = Color32::from_rgb(0, 255, 0);
                    let red = Color32::from_rgb(255, 0, 0);

                    for i in 0..levels {
                        let t_col = i as f32 / (levels - 1) as f32;
                        let seg_color = lerp_color(green, red, t_col);

                        let a_start = PI - (i as f32) * (seg_span + gap_rad);
                        let a_end = a_start - seg_span;
                        let steps = 10usize;
                        let mut points = Vec::with_capacity((steps + 1) * 2);
                        for s in 0..=steps {
                            let a = a_start + (a_end - a_start) * (s as f32 / steps as f32);
                            points.push(Pos2::new(
                                center.x + outer_r * a.cos(),
                                center.y - outer_r * a.sin(),
                            ));
                        }
                        for s in (0..=steps).rev() {
                            let a = a_start + (a_end - a_start) * (s as f32 / steps as f32);
                            points.push(Pos2::new(
                                center.x + inner_r * a.cos(),
                                center.y - inner_r * a.sin(),
                            ));
                        }
                        painter.add(egui::Shape::convex_polygon(
                            points,
                            seg_color,
                            Stroke::NONE,
                        ));
                    }

                    // Needle
                    let pct = percent.clamp(0.0, 1.0);
                    let needle_angle = PI * (1.0 - pct);
                    let needle_len = inner_r - 6.0;
                    let tip = Pos2::new(
                        center.x + needle_len * needle_angle.cos(),
                        center.y - needle_len * needle_angle.sin(),
                    );
                    let perp = needle_angle + PI * 0.5;
                    let base_r = 6.0;
                    let b1 =
                        Pos2::new(center.x + base_r * perp.cos(), center.y - base_r * perp.sin());
                    let b2 =
                        Pos2::new(center.x - base_r * perp.cos(), center.y + base_r * perp.sin());
                    let needle_color = Color32::from_rgb(0x46, 0x4A, 0x4F);
                    painter.add(egui::Shape::convex_polygon(
                        vec![b1, tip, b2],
                        needle_color,
                        Stroke::NONE,
                    ));
                    painter.circle_filled(center, 8.0, needle_color);

                    // Centered value text below needle pivot
                    painter.text(
                        Pos2::new(center.x, center.y + 16.0),
                        egui::Align2::CENTER_CENTER,
                        value_text,
                        egui::FontId::proportional(20.0),
                        text_color,
                    );

                    ui.add_space(6.0);
                    // Compact centered UIkit uk-label
                    ui.horizontal(|ui| {
                        let est_w = (label_text.chars().count() as f32 * 7.6 + 22.0).min(inner_w);
                        let pad = ((inner_w - est_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        egui::Frame::NONE
                            .fill(p.label_bg)
                            .corner_radius(CornerRadius::same(2))
                            .inner_margin(egui::Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(label_text.to_uppercase())
                                        .size(11.5)
                                        .color(p.label_text),
                                );
                            });
                    });
                });
            });
    });
}

pub fn render_status_scene(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    light_mode: LightMode,
    status: &mut StatusData,
    lang: Language,
) {
    ui.add_space(24.0);

    match status.state {
        StatusFetchState::GenericError => {
            let msg = tr(
                lang,
                "statusScene.failed",
                "Failed to fetch data from ryzenadj. Please check your settings",
            );
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(msg).size(22.0).color(p.heading));
            });
            return;
        }
        StatusFetchState::PermissionError => {
            let msg = tr(
                lang,
                "statusScene.permissions",
                "Error accessing data. Make sure Rustyzen is running as Administrator",
            );
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(msg).size(22.0).color(p.heading));
            });
            return;
        }
        StatusFetchState::Init | StatusFetchState::Valid if status.values.is_empty() => {
            let msg = tr(lang, "statusScene.noData", "No data to show");
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(msg).size(22.0).color(p.heading));
            });
            return;
        }
        _ => {}
    }

    let text_color = match light_mode {
        LightMode::Light => Color32::BLACK,
        LightMode::Dark => Color32::WHITE,
    };

    let thm_val = status.values.get("THM VALUE CORE").copied().unwrap_or(0.0);
    let thm_lim = status
        .values
        .get("THM LIMIT CORE")
        .copied()
        .unwrap_or(100.0)
        .max(1.0);
    let temp_pct = (thm_val / thm_lim) as f32 - 0.2;
    let temp_text = format!("{} °c", thm_val.round() as i64);
    let temp_label = tr(lang, "statusScene.thmValueCore", "Core Temperature");

    let ppt_val = status.values.get("PPT VALUE APU").copied().unwrap_or(0.0);
    let ppt_lim = status
        .values
        .get("PPT LIMIT APU")
        .copied()
        .unwrap_or(1.0)
        .max(0.001);
    let has_ppt = ppt_val != 0.0;
    let ppt_pct = (ppt_val / ppt_lim) as f32;
    let ppt_text = format!("{} w", (ppt_val * 10.0).round() / 10.0);
    let ppt_label = tr(lang, "statusScene.pptValueApu", "Package Power Consumption");

    let avail_w = ui.available_width();
    let card_w = 300.0_f32.min(((avail_w - 80.0) * 0.5).max(240.0));
    let gap = 40.0;
    let total_w = if has_ppt {
        card_w * 2.0 + gap
    } else {
        card_w
    };
    let left_pad = ((avail_w - total_w) * 0.5).max(16.0);

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.add_space(left_pad);
        draw_gauge_chart(
            ui,
            p,
            temp_pct,
            &temp_text,
            &temp_label,
            text_color,
            card_w,
        );
        if has_ppt {
            ui.add_space(gap);
            draw_gauge_chart(
                ui,
                p,
                ppt_pct,
                &ppt_text,
                &ppt_label,
                text_color,
                card_w,
            );
        }
    });

    ui.add_space(28.0);
    let raw_btn_text = format!(
        "{}  {}",
        tr(lang, "statusScene.showRawData", "Show raw data"),
        if status.show_raw_data { "▲" } else { "▼" }
    );
    ui.vertical_centered(|ui| {
        if uikit_button(ui, &raw_btn_text, ButtonVariant::Default, p, false).clicked() {
            status.show_raw_data = !status.show_raw_data;
        }
    });

    if status.show_raw_data {
        ui.add_space(20.0);
        let param_h = tr(lang, "statusScene.tableParameter", "Parameter");
        let val_h = tr(lang, "statusScene.tableValue", "Current value");
        let max_h = tr(lang, "statusScene.tableMaxValue", "Max. value");

        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(36, 0))
            .show(ui, |ui| {
                let col_w = ((ui.available_width() - 32.0) / 3.0).max(120.0);
                egui::Grid::new("status_raw_table")
                    .num_columns(3)
                    .min_col_width(col_w)
                    .spacing([12.0, 10.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(param_h.to_uppercase())
                                .size(12.0)
                                .color(p.muted),
                        );
                        ui.label(
                            egui::RichText::new(val_h.to_uppercase())
                                .size(12.0)
                                .color(p.muted),
                        );
                        ui.label(
                            egui::RichText::new(max_h.to_uppercase())
                                .size(12.0)
                                .color(p.muted),
                        );
                        ui.end_row();

                        for key in &status.raw_order {
                            if !key.contains("VALUE") {
                                continue;
                            }
                            let cur = status.values.get(key).copied().unwrap_or(0.0);
                            let lim_key = key.replace("VALUE", "LIMIT");
                            let lim = status.values.get(&lim_key).copied();
                            let cur_s = format!("{}", (cur * 100.0).round() / 100.0);
                            let lim_s = match lim {
                                Some(v) => format!("{}", (v * 100.0).round() / 100.0),
                                None => "NaN".to_string(),
                            };

                            ui.label(egui::RichText::new(key).size(14.0).color(p.text));
                            ui.label(egui::RichText::new(cur_s).size(14.0).color(p.text));
                            ui.label(egui::RichText::new(lim_s).size(14.0).color(p.text));
                            ui.end_row();
                        }
                    });
            });
        ui.add_space(24.0);
    }
}
