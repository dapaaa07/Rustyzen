use crate::locales::tr;
use crate::ryzenadj::create_ryzenadj_command_line;
use crate::types::{AppSettings, Language, PresetMap, RyzenAdjOptionList};
use crate::ui::theme::{ButtonVariant, UiKitPalette, uikit_button, uikit_card};
use egui::Stroke;

pub enum PresetsSceneAction {
    None,
    GoToCpuTab,
    ApplyLocalPreset(String),
    LoadLocalPreset(String, RyzenAdjOptionList),
    ConfirmDeletePreset(String),
    UpdateAutoApplySettings {
        plugged_in: String,
        plugged_out: String,
        session_resume: String,
        rc_start: String,
    },
}

fn scene_title(ui: &mut egui::Ui, p: &UiKitPalette, title: &str) {
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.label(egui::RichText::new(title).size(23.0).color(p.heading));
    });
    ui.add_space(10.0);
}

fn preset_summary(ui: &mut egui::Ui, p: &UiKitPalette, preset: &RyzenAdjOptionList) {
    let args = create_ryzenadj_command_line(preset);
    let one_line = args.join(" ");
    let tooltip = args.join("\n");
    let resp = ui.add(
        egui::Label::new(
            egui::RichText::new(one_line)
                .size(13.0)
                .italics()
                .color(p.muted),
        )
        .truncate(),
    );
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip);
    }
}

pub fn render_presets_scene(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    presets: &PresetMap,
    settings: &AppSettings,
    lang: Language,
) -> PresetsSceneAction {
    let mut action = PresetsSceneAction::None;

    let local_title = tr(lang, "PresetsScene.localPresetTitle", "Local Presets");
    let auto_apply_title = tr(lang, "PresetsScene.autoApplyTitle", "Auto apply preset");

    if presets.is_empty() {
        let empty_title = tr(
            lang,
            "presetListEmpty.youDontHaveAny",
            "You don't have any preset yet",
        );
        let part1 = tr(
            lang,
            "presetListEmpty.sentencePart1",
            "You can create one by using the",
        );
        let create_btn = tr(lang, "presetListEmpty.createPresetBtn", "Create preset");
        let part2 = tr(
            lang,
            "presetListEmpty.sentencePart2",
            "button available on Ryzen Adj settings tabs (CPU, GPU, ...).",
        );

        let card_w = 540.0_f32.min((ui.available_width() - 48.0).max(320.0));

        ui.add_space(24.0);
        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(24, 0))
            .show(ui, |ui| {
                uikit_card(ui, p, &empty_title, false, Some(card_w - 52.0), |ui| {
                    ui.set_max_width(card_w - 52.0);
                    let sentence = format!("{part1} \"{create_btn}\" {part2}");
                    ui.add(egui::Label::new(egui::RichText::new(sentence).size(14.5)).wrap());
                    ui.add_space(16.0);
                    if uikit_button(ui, &create_btn, ButtonVariant::Default, p, false).clicked() {
                        action = PresetsSceneAction::GoToCpuTab;
                    }
                });
            });
        return action;
    }

    // Local presets striped list
    scene_title(ui, p, &local_title);
    let apply_btn_txt = tr(lang, "presetButtons.apply", "Apply");
    let delete_btn_txt = tr(lang, "presetButtons.delete", "Delete");
    let load_btn_txt = tr(lang, "presetButtons.load", "Load");
    let apply_tip = tr(
        lang,
        "presetButtons.applyPresetTooltip",
        "The preset will be loaded in RyzenAdj's tabs and applied.",
    );
    let load_tip = tr(
        lang,
        "presetButtons.loadPresetTooltip",
        "The preset will be loaded in RyzenAdj's tabs but not applied.",
    );

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(24, 0))
        .show(ui, |ui| {
            for (idx, (name, preset)) in presets.iter().enumerate() {
                let row_bg = if idx % 2 == 0 { p.stripe_bg } else { p.bg };
                egui::Frame::NONE
                    .fill(row_bg)
                    .stroke(Stroke::new(0.5, p.border))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let btn_area_w = 240.0;
                            let left_w = (ui.available_width() - btn_area_w).max(180.0);
                            ui.allocate_ui(egui::vec2(left_w, 0.0), |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(name)
                                            .size(16.0)
                                            .strong()
                                            .color(p.heading),
                                    );
                                    ui.add_space(2.0);
                                    preset_summary(ui, p, preset);
                                });
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if uikit_button(
                                        ui,
                                        &delete_btn_txt,
                                        ButtonVariant::Danger,
                                        p,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        action =
                                            PresetsSceneAction::ConfirmDeletePreset(name.clone());
                                    }

                                    ui.add_space(8.0);
                                    let load_r = uikit_button(
                                        ui,
                                        &load_btn_txt,
                                        ButtonVariant::Default,
                                        p,
                                        true,
                                    )
                                    .on_hover_text(&load_tip);
                                    if load_r.clicked() {
                                        action = PresetsSceneAction::LoadLocalPreset(
                                            name.clone(),
                                            preset.clone(),
                                        );
                                    }

                                    ui.add_space(8.0);
                                    let apply_r = uikit_button(
                                        ui,
                                        &apply_btn_txt,
                                        ButtonVariant::Primary,
                                        p,
                                        true,
                                    )
                                    .on_hover_text(&apply_tip);
                                    if apply_r.clicked() {
                                        action =
                                            PresetsSceneAction::ApplyLocalPreset(name.clone());
                                    }
                                },
                            );
                        });
                    });
            }
        });

    // Auto apply preset cards (clean symmetrical 2x2 grid)
    scene_title(ui, p, &auto_apply_title);
    let none_txt = tr(lang, "presetAutoApply.nonePreset", "None");
    let plugged_in_title = tr(
        lang,
        "presetAutoApply.whenLaptopPluggedIn",
        "When laptop plugged in",
    );
    let plugged_out_title = tr(
        lang,
        "presetAutoApply.whenLaptopPluggedOut",
        "When laptop plugged out",
    );
    let session_resume_title = tr(
        lang,
        "presetAutoApply.whenSessionResume",
        "When session resume",
    );
    let rc_start_title = tr(
        lang,
        "presetAutoApply.whenRCStart",
        "When Rustyzen starts",
    );

    let mut plugged_in = settings.on_laptop_plugged_in.clone();
    let mut plugged_out = settings.on_laptop_plugged_out.clone();
    let mut session_resume = settings.on_session_resume.clone();
    let mut rc_start = settings.on_rc_start.clone();
    let mut changed = false;

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(24, 0))
        .show(ui, |ui| {
            let gap = 16.0;
            let avail = ui.available_width();
            let card_outer_w = ((avail - gap) * 0.5).max(240.0);
            let card_inner_w = (card_outer_w - 32.0).max(200.0);

            egui::Grid::new("auto_apply_cards_grid")
                .num_columns(2)
                .spacing([gap, gap])
                .show(ui, |ui| {
                    changed |= auto_apply_card(
                        ui,
                        p,
                        "auto_plugged_in",
                        &plugged_in_title,
                        &mut plugged_in,
                        &none_txt,
                        presets,
                        card_inner_w,
                    );
                    changed |= auto_apply_card(
                        ui,
                        p,
                        "auto_plugged_out",
                        &plugged_out_title,
                        &mut plugged_out,
                        &none_txt,
                        presets,
                        card_inner_w,
                    );
                    ui.end_row();

                    changed |= auto_apply_card(
                        ui,
                        p,
                        "auto_session_resume",
                        &session_resume_title,
                        &mut session_resume,
                        &none_txt,
                        presets,
                        card_inner_w,
                    );
                    changed |= auto_apply_card(
                        ui,
                        p,
                        "auto_rc_start",
                        &rc_start_title,
                        &mut rc_start,
                        &none_txt,
                        presets,
                        card_inner_w,
                    );
                    ui.end_row();
                });
        });

    if changed {
        action = PresetsSceneAction::UpdateAutoApplySettings {
            plugged_in,
            plugged_out,
            session_resume,
            rc_start,
        };
    }

    ui.add_space(28.0);
    action
}

#[allow(clippy::too_many_arguments)]
fn auto_apply_card(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    id: &str,
    title: &str,
    value: &mut String,
    none_label: &str,
    presets: &PresetMap,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    uikit_card(ui, p, title, true, Some(inner_w), |ui| {
        let selected_label = if value.is_empty() {
            none_label.to_string()
        } else {
            value.clone()
        };
        egui::ComboBox::from_id_salt(id)
            .width(inner_w)
            .selected_text(selected_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_value(value, String::new(), none_label)
                    .clicked()
                {
                    changed = true;
                }
                for name in presets.keys() {
                    if ui.selectable_value(value, name.clone(), name).clicked() {
                        changed = true;
                    }
                }
            });
    });
    changed
}
