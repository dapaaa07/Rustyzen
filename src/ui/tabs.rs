use crate::locales::tr;
use crate::types::{ActiveTab, Language, RELEASES_PAGE_URL};
use crate::ui::theme::UiKitPalette;
use crate::win_os::open_external_url;
use egui::{Sense, Stroke};

pub fn render_scene_selector(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    active: &mut ActiveTab,
    lang: Language,
) {
    let tabs: [(Option<ActiveTab>, String); 7] = [
        (Some(ActiveTab::Cpu), tr(lang, "sceneSelector.cpuTitle", "CPU")),
        (Some(ActiveTab::Gpu), tr(lang, "sceneSelector.gpuTitle", "GPU")),
        (Some(ActiveTab::Power), tr(lang, "sceneSelector.powerTitle", "Power")),
        (Some(ActiveTab::Status), tr(lang, "sceneSelector.statusTitle", "Status")),
        (Some(ActiveTab::Presets), tr(lang, "sceneSelector.presetsTitle", "Presets")),
        (Some(ActiveTab::Settings), tr(lang, "sceneSelector.settingsTitle", "Settings")),
        (
            None,
            format!("🔗 {}", tr(lang, "sceneSelector.releasesTitle", "Releases")),
        ),
    ];

    let full_rect = ui.available_rect_before_wrap();
    let bar_height = 40.0;

    ui.allocate_ui(egui::vec2(full_rect.width(), bar_height), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (tab_opt, label) in tabs {
                let is_active = tab_opt == Some(*active);
                let upper = label.to_uppercase();
                let text_color = if is_active { p.heading } else { p.muted };

                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(upper.chars().count() as f32 * 8.5 + 36.0, bar_height),
                    Sense::click(),
                );
                let hover_color = if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    p.heading
                } else {
                    text_color
                };

                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    upper,
                    egui::FontId::proportional(13.5),
                    hover_color,
                );

                if is_active {
                    let y = rect.bottom() - 1.0;
                    ui.painter().line_segment(
                        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                        Stroke::new(2.0, p.tab_active_border),
                    );
                }

                if resp.clicked() {
                    match tab_opt {
                        Some(t) => *active = t,
                        None => open_external_url(RELEASES_PAGE_URL),
                    }
                }
            }
        });

        let line_y = ui.min_rect().bottom();
        ui.painter().line_segment(
            [
                egui::pos2(full_rect.left(), line_y),
                egui::pos2(full_rect.right(), line_y),
            ],
            Stroke::new(1.0, p.border),
        );
    });
}
