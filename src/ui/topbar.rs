use crate::types::{APP_VERSION, Language, LightMode, PATREON_URL, RELEASES_PAGE_URL};
use crate::ui::theme::UiKitPalette;
use crate::win_os::open_external_url;
use egui::{Color32, CornerRadius, TextureHandle};

pub enum TopBarAction {
    None,
    ToggleLightMode,
    OpenLocaleModal,
}

fn draw_badge(ui: &mut egui::Ui, text: &str, bg: Color32) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).size(14.0).color(Color32::WHITE))
        .fill(bg)
        .corner_radius(CornerRadius::same(5))
        .min_size(egui::vec2(0.0, 35.0));
    let resp = ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);
        ui.add(btn)
    });
    if resp.inner.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.inner
}

pub fn render_topbar(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    logo_tex: Option<&TextureHandle>,
    light_mode: LightMode,
    _lang: Language,
) -> TopBarAction {
    let mut action = TopBarAction::None;

    egui::Frame::NONE
        .fill(p.header_bg)
        .inner_margin(egui::Margin::symmetric(0, 0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(96.0);
            ui.horizontal_centered(|ui| {
                // 96x96 logo box with 10px padding => 76x76 image
                ui.allocate_ui_with_layout(
                    egui::vec2(96.0, 96.0),
                    egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        if let Some(tex) = logo_tex {
                            ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(76.0, 76.0)));
                        }
                    },
                );

                ui.add_space(12.0);
                let version_label = format!("v{APP_VERSION}");
                if draw_badge(ui, &version_label, p.badge_red).clicked() {
                    open_external_url(RELEASES_PAGE_URL);
                }

                ui.add_space(14.0);
                if draw_badge(ui, "Donate (for ryzen controller team)", p.badge_gray).clicked() {
                    open_external_url(PATREON_URL);
                }

                ui.add_space(14.0);
                let mode_text = match light_mode {
                    LightMode::Dark => "🌙 Dark",
                    LightMode::Light => "☀️ Light",
                };
                if draw_badge(ui, mode_text, p.badge_gray).clicked() {
                    action = TopBarAction::ToggleLightMode;
                }

                ui.add_space(14.0);
                if draw_badge(ui, "🌐 Language", p.badge_gray).clicked() {
                    action = TopBarAction::OpenLocaleModal;
                }
            });
        });

    action
}
