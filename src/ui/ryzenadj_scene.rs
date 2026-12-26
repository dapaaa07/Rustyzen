use crate::locales::tr;
use crate::ryzenadj::RYZEN_ADJ_OPTIONS;
use crate::types::{Language, LightMode, RyzenAdjArg, RyzenAdjOptionList, RyzenTab};
use crate::ui::theme::{
    ButtonVariant, UiKitPalette, uikit_button, uikit_info_icon, uikit_number_input,
    uikit_range_slider,
};
use egui::{Shadow, Stroke};
use std::collections::HashMap;

pub enum RyzenAdjSceneAction {
    None,
    Apply,
    OpenCreatePresetModal,
    Reset,
}

pub fn render_ryzenadj_scene(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &UiKitPalette,
    light_mode: LightMode,
    tab: RyzenTab,
    current_settings: &mut RyzenAdjOptionList,
    numeric_buffers: &mut HashMap<RyzenAdjArg, String>,
    lang: Language,
) -> RyzenAdjSceneAction {
    let mut action = RyzenAdjSceneAction::None;

    ui.add_space(12.0);
    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(24, 0))
        .show(ui, |ui| {
            for def in RYZEN_ADJ_OPTIONS.iter().filter(|d| d.tab == tab) {
                let Some(opt_val) = current_settings.get_mut(&def.arg) else {
                    continue;
                };

                let label = tr(lang, def.label_key, def.label_fallback);
                let desc = tr(lang, def.desc_key, def.desc_fallback);

                // Row 1: Checkbox + 130% label + (i) info icon with tooltip
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    let mut checked = opt_val.enabled;
                    let cb = ui.checkbox(&mut checked, "");
                    if cb.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.add_space(6.0);

                    let lbl_resp = ui.add(
                        egui::Label::new(egui::RichText::new(&label).size(19.5).color(p.heading))
                            .sense(egui::Sense::click()),
                    );
                    if lbl_resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if lbl_resp.clicked() {
                        checked = !checked;
                    }
                    if checked != opt_val.enabled {
                        opt_val.enabled = checked;
                        numeric_buffers.insert(def.arg, opt_val.value.to_string());
                    }

                    ui.add_space(10.0);
                    uikit_info_icon(ui, p, &label, &desc);
                });

                // Row 2: 1/6 numeric input (with +/-1 up/down buttons) + 5/6 range slider
                if opt_val.enabled {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let avail = ui.available_width();
                        let num_w = (avail * 0.16).max(96.0);
                        let slider_w = (avail - num_w - 44.0).max(120.0);

                        ui.add_space(20.0);
                        let buf = numeric_buffers
                            .entry(def.arg)
                            .or_insert_with(|| opt_val.value.to_string());

                        uikit_number_input(
                            ui,
                            p,
                            buf,
                            &mut opt_val.value,
                            def.min,
                            def.max,
                            def.step,
                            num_w,
                            38.0,
                        );

                        ui.add_space(20.0);
                        if uikit_range_slider(
                            ui,
                            p,
                            &mut opt_val.value,
                            def.min,
                            def.max,
                            slider_w,
                            38.0,
                        ) {
                            *buf = opt_val.value.to_string();
                        }
                    });
                }

                ui.add_space(18.0);
            }
            // Extra bottom space so floating bar never overlaps last item
            ui.add_space(70.0);
        });

    // Fixed bottom-right bar (RyzenAdjBottomBar.tsx)
    let bar_bg = match light_mode {
        LightMode::Light => p.card_bg,
        LightMode::Dark => p.primary,
    };
    egui::Area::new(egui::Id::unique("ryzenadj_bottom_bar"))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(bar_bg)
                .stroke(Stroke::new(1.0, p.card_border))
                .inner_margin(egui::Margin::same(15))
                .shadow(Shadow {
                    offset: [0, -2],
                    blur: 14,
                    spread: 0,
                    color: p.shadow_color,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let apply_text = tr(lang, "ryzenAdjBottomBar.apply", "Apply");
                        let create_text =
                            tr(lang, "ryzenAdjBottomBar.createPreset", "Create preset");
                        let reset_text = tr(lang, "ryzenAdjBottomBar.reset", "Reset");

                        if uikit_button(ui, &apply_text, ButtonVariant::Primary, p, false)
                            .clicked()
                        {
                            action = RyzenAdjSceneAction::Apply;
                        }
                        ui.add_space(15.0);
                        if uikit_button(ui, &create_text, ButtonVariant::Default, p, false)
                            .clicked()
                        {
                            action = RyzenAdjSceneAction::OpenCreatePresetModal;
                        }
                        ui.add_space(15.0);
                        if uikit_button(ui, &reset_text, ButtonVariant::Default, p, false)
                            .clicked()
                        {
                            action = RyzenAdjSceneAction::Reset;
                        }
                    });
                });
        });

    action
}
