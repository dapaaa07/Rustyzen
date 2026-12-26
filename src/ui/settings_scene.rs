use crate::locales::{tr, tr_vars};
use crate::types::{APP_VERSION, AppSettings, Language, ReleaseInfo, SysInfoState};
use crate::ui::theme::{
    ButtonVariant, UiKitPalette, uikit_button, uikit_card, uikit_info_icon, uikit_number_input,
};

#[derive(Debug, Clone)]
pub enum UpdateCheckState {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Error(String),
}

pub enum SettingsSceneAction {
    None,
    UpdateSettings(AppSettings),
    BrowseRyzenAdjPath,
    CheckForUpdates,
    OpenUpdateModal(ReleaseInfo),
}

pub fn render_settings_scene(
    ui: &mut egui::Ui,
    p: &UiKitPalette,
    settings: &AppSettings,
    reapply_buf: &mut String,
    interval_buf: &mut String,
    sysinfo: &SysInfoState,
    update_state: &UpdateCheckState,
    lang: Language,
) -> SettingsSceneAction {
    let mut action = SettingsSceneAction::None;

    let settings_title = tr(lang, "SettingsScene.settingsTitle", "Settings");
    let sysinfo_title = tr(lang, "SettingsScene.sysInfoTitle", "System Info");

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        ui.label(egui::RichText::new(settings_title).size(23.0).color(p.heading));
    });
    ui.add_space(12.0);

    let mut next_settings = settings.clone();
    let mut changed = false;

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(20, 0))
        .show(ui, |ui| {
            // 1. Auto start on boot
            let auto_desc = tr(
                lang,
                "appContext.autoStartOnBoot.shortDesc",
                "Launch Rustyzen on computer start.",
            );
            ui.horizontal(|ui| {
                let mut v = next_settings.auto_start_on_boot;
                if ui.checkbox(&mut v, "").changed() {
                    next_settings.auto_start_on_boot = v;
                    changed = true;
                }
                let r = ui.add(
                    egui::Label::new(egui::RichText::new(&auto_desc).size(14.5).color(p.text))
                        .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    next_settings.auto_start_on_boot = !next_settings.auto_start_on_boot;
                    changed = true;
                }
            });
            ui.add_space(8.0);

            // 2. Minimize on launch
            let min_launch_desc = tr(
                lang,
                "appContext.minimizeOnLaunch.shortDesc",
                "Launch Rustyzen minimized.",
            );
            ui.horizontal(|ui| {
                let mut v = next_settings.minimize_on_launch;
                if ui.checkbox(&mut v, "").changed() {
                    next_settings.minimize_on_launch = v;
                    changed = true;
                }
                let r = ui.add(
                    egui::Label::new(
                        egui::RichText::new(&min_launch_desc)
                            .size(14.5)
                            .color(p.text),
                    )
                    .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    next_settings.minimize_on_launch = !next_settings.minimize_on_launch;
                    changed = true;
                }
            });
            ui.add_space(8.0);

            // 3. Minimize to tray
            let min_tray_desc = tr(
                lang,
                "appContext.minimizeToTray.shortDesc",
                "Minimize Rustyzen to tray instead of taskbar.",
            );
            ui.horizontal(|ui| {
                let mut v = next_settings.minimize_to_tray;
                if ui.checkbox(&mut v, "").changed() {
                    next_settings.minimize_to_tray = v;
                    changed = true;
                }
                let r = ui.add(
                    egui::Label::new(
                        egui::RichText::new(&min_tray_desc)
                            .size(14.5)
                            .color(p.text),
                    )
                    .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    next_settings.minimize_to_tray = !next_settings.minimize_to_tray;
                    changed = true;
                }
            });
            ui.add_space(8.0);

            // 4. Auto check for updates
            let auto_upd_desc = tr(
                lang,
                "appContext.autoCheckUpdates.shortDesc",
                "Check for updates automatically.",
            );
            ui.horizontal(|ui| {
                let mut v = next_settings.auto_check_updates;
                if ui.checkbox(&mut v, "").changed() {
                    next_settings.auto_check_updates = v;
                    changed = true;
                }
                let r = ui.add(
                    egui::Label::new(
                        egui::RichText::new(&auto_upd_desc)
                            .size(14.5)
                            .color(p.text),
                    )
                    .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    next_settings.auto_check_updates = !next_settings.auto_check_updates;
                    changed = true;
                }
            });
            ui.add_space(14.0);

            // 4. Re-apply periodically
            let reapply_title = tr(
                lang,
                "appContext.reApplyPeriodically.name",
                "Re-apply periodically",
            );
            let reapply_short = tr(
                lang,
                "appContext.reApplyPeriodically.shortDesc",
                "Allow you to re-apply RyzenAdj settings periodically (every X seconds).",
            );
            let reapply_desc = tr(
                lang,
                "appContext.reApplyPeriodically.desc",
                "On some laptops, the bios sometimes reset what RyzenAdj is trying to do. You can use this to apply the settings periodically.",
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&reapply_title)
                        .size(17.5)
                        .color(p.heading),
                );
                ui.add_space(8.0);
                uikit_info_icon(ui, p, &reapply_title, &reapply_desc);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut val = next_settings.re_apply_periodically as i32;
                let changed_num = ui
                    .scope(|ui| {
                        uikit_number_input(ui, p, reapply_buf, &mut val, 0, 86400, 1, 130.0, 36.0)
                    })
                    .inner;
                if changed_num {
                    next_settings.re_apply_periodically = val.max(0) as u32;
                    changed = true;
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(&reapply_short).size(14.5).color(p.text))
                    .on_hover_text(&reapply_desc);
            });
            ui.add_space(14.0);

            // 5. Status Update Interval
            let interval_title = tr(
                lang,
                "appContext.statusUpdateInterval.name",
                "Status Update Interval",
            );
            let interval_short = tr(
                lang,
                "appContext.statusUpdateInterval.shortDesc",
                "Define how often the status page shall update (in milliseconds)",
            );
            let interval_desc = tr(
                lang,
                "appContext.statusUpdateInterval.desc",
                "The default value is 2000ms. The minimum value is 500ms",
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&interval_title)
                        .size(17.5)
                        .color(p.heading),
                );
                ui.add_space(8.0);
                uikit_info_icon(ui, p, &interval_title, &interval_desc);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut val = next_settings.status_update_interval as i32;
                let changed_num = ui
                    .scope(|ui| {
                        uikit_number_input(ui, p, interval_buf, &mut val, 500, 60000, 1, 130.0, 36.0)
                    })
                    .inner;
                if changed_num {
                    next_settings.status_update_interval = val.max(500) as u32;
                    changed = true;
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(&interval_short).size(14.5).color(p.text))
                    .on_hover_text(&interval_desc);
            });
            ui.add_space(14.0);

            // 6. RyzenAdj path
            let path_title = tr(lang, "appContext.ryzenAdjPath.name", "RyzenAdj path");
            let current_path_lbl = tr(lang, "settingForm.currentPath", "Current path:");
            let browse_lbl = tr(lang, "settingForm.browseBtn", "Browse");
            let path_short = tr(
                lang,
                "appContext.ryzenAdjPath.shortDesc",
                "The full path to ryzenadj binary.",
            );

            ui.label(egui::RichText::new(&path_title).size(17.5).color(p.heading));
            ui.add_space(6.0);
            let displayed_path = if next_settings.ryzen_adj_path.is_empty() {
                "default"
            } else {
                &next_settings.ryzen_adj_path
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&current_path_lbl).size(14.5).color(p.text));
                ui.monospace(displayed_path);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if uikit_button(ui, &browse_lbl, ButtonVariant::Default, p, false).clicked() {
                    action = SettingsSceneAction::BrowseRyzenAdjPath;
                }
                ui.add_space(10.0);
                ui.label(egui::RichText::new(&path_short).size(14.5).color(p.text));
            });
            ui.add_space(14.0);

            // 7. Updates check
            let upd_title = tr(lang, "settings.updatesTitle", "Updates");
            let check_btn = tr(lang, "settings.checkUpdatesBtn", "Check for updates");
            ui.label(egui::RichText::new(&upd_title).size(17.5).color(p.heading));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if matches!(update_state, UpdateCheckState::Checking) {
                    ui.add(egui::Spinner::new());
                    ui.add_space(8.0);
                    let checking_txt =
                        tr(lang, "settings.checkingUpdates", "Checking for updates...");
                    ui.label(egui::RichText::new(checking_txt).size(14.5).color(p.text));
                } else {
                    if uikit_button(ui, &check_btn, ButtonVariant::Default, p, false).clicked() {
                        action = SettingsSceneAction::CheckForUpdates;
                    }
                    ui.add_space(10.0);
                    match update_state {
                        UpdateCheckState::Idle => {}
                        UpdateCheckState::Checking => {}
                        UpdateCheckState::UpToDate => {
                            let up_txt = tr_vars(
                                lang,
                                "settings.upToDate",
                                "Up to date (v{version})",
                                &[("version", APP_VERSION)],
                            );
                            ui.label(egui::RichText::new(up_txt).size(14.5).color(p.success));
                        }
                        UpdateCheckState::Available(info) => {
                            let avail_txt = tr_vars(
                                lang,
                                "settings.updateAvailable",
                                "New version {version} available!",
                                &[("version", &info.tag_name)],
                            );
                            ui.label(egui::RichText::new(avail_txt).size(14.5).color(p.primary));
                            ui.add_space(8.0);
                            let view_btn =
                                tr(lang, "settings.viewUpdateBtn", "View update");
                            if uikit_button(ui, &view_btn, ButtonVariant::Primary, p, true)
                                .clicked()
                            {
                                action = SettingsSceneAction::OpenUpdateModal(info.clone());
                            }
                        }
                        UpdateCheckState::Error(err) => {
                            let fail_txt = tr(
                                lang,
                                "settings.checkFailed",
                                "Failed to check for updates",
                            );
                            ui.label(
                                egui::RichText::new(format!("{fail_txt}: {err}"))
                                    .size(13.5)
                                    .color(p.danger),
                            );
                        }
                    }
                }
            });
        });

    if changed {
        action = SettingsSceneAction::UpdateSettings(next_settings);
    }

    // System Info Section
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        ui.label(egui::RichText::new(sysinfo_title).size(23.0).color(p.heading));
    });
    ui.add_space(8.0);

    let unable_txt = tr(
        lang,
        "sysInfoCards.unableToGetSysInfo",
        "Unable to get system info:",
    );
    let basic_title = tr(lang, "sysInfoCards.basicInfoTitle", "Basic Information");
    let bios_txt = tr(lang, "sysInfoCards.biosVersion", "Bios version:");
    let cpu_title = tr(lang, "sysInfoCards.CPUInfoTitle", "CPU Information");

    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(20, 0))
        .show(ui, |ui| {
            if let Some(err) = &sysinfo.error {
                uikit_card(ui, p, "Error", false, None, |ui| {
                    ui.label(format!("{unable_txt}\n{err}"));
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(14.0, 14.0);

                    // Basic Information Card
                    uikit_card(ui, p, &basic_title, false, Some(250.0), |ui| {
                        if !sysinfo.loaded {
                            ui.add(egui::Spinner::new());
                        } else {
                            let ram_gb =
                                sysinfo.mem_total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                            let rev = if sysinfo.bios_revision.is_empty() {
                                String::new()
                            } else {
                                format!(" rev{}", sysinfo.bios_revision)
                            };
                            ui.label(format!(
                                "{} {} {}",
                                sysinfo.system_manufacturer,
                                sysinfo.system_model,
                                sysinfo.system_version
                            ));
                            ui.label(format!("{bios_txt} {}{rev}", sysinfo.bios_version));
                            ui.label(format!("{ram_gb:.2}Gb Ram"));
                        }
                    });

                    // CPU Information Card
                    uikit_card(ui, p, &cpu_title, false, Some(250.0), |ui| {
                        if !sysinfo.loaded {
                            ui.add(egui::Spinner::new());
                        } else {
                            let desc = tr_vars(
                                lang,
                                "sysInfoCards.cpuPerfDesc",
                                "{speedmax}Ghz on {physicalCores} cores, {cores} threads.",
                                &[
                                    ("speedmax", &sysinfo.cpu_speed_max),
                                    ("physicalCores", &sysinfo.cpu_physical_cores.to_string()),
                                    ("cores", &sysinfo.cpu_cores.to_string()),
                                ],
                            );
                            ui.label(format!(
                                "{} {}",
                                sysinfo.cpu_manufacturer, sysinfo.cpu_brand
                            ));
                            ui.label(desc);
                        }
                    });

                    // GPU Cards
                    if !sysinfo.loaded {
                        let g0_title = tr_vars(
                            lang,
                            "sysInfoCards.GPUInfoTitle",
                            "GPU #{index} Information",
                            &[("index", "0")],
                        );
                        uikit_card(ui, p, &g0_title, false, Some(250.0), |ui| {
                            ui.add(egui::Spinner::new());
                        });
                    } else {
                        for (idx, gpu) in sysinfo.gpu_controllers.iter().enumerate() {
                            let g_title = tr_vars(
                                lang,
                                "sysInfoCards.GPUInfoTitle",
                                "GPU #{index} Information",
                                &[("index", &idx.to_string())],
                            );
                            let g_desc = tr_vars(
                                lang,
                                "sysInfoCards.gpuPerfDesc",
                                "{ram}Mb (Dynamic vram: {dyn}).",
                                &[
                                    ("ram", &gpu.vram_mb.to_string()),
                                    ("dyn", &gpu.vram_dynamic.to_string()),
                                ],
                            );
                            uikit_card(ui, p, &g_title, false, Some(250.0), |ui| {
                                ui.label(format!("{} {}", gpu.vendor, gpu.model));
                                ui.label(g_desc);
                            });
                        }
                    }
                });
            }

            ui.add_space(12.0);
            let loading_hash = tr(lang, "SettingsScene.loadingSysHash", "Loading...");
            let hash_desc = tr(
                lang,
                "SettingsScene.systemHashDesc",
                "This will be used to ensure downloaded presets compatibility.",
            );
            let hash_line = match (&sysinfo.signature, &sysinfo.permissive_signature) {
                (Some(s), Some(ps)) => format!("System hash: {s} || {ps}"),
                _ => format!("System hash: {loading_hash}"),
            };
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(hash_line)
                        .size(12.5)
                        .italics()
                        .color(p.muted),
                );
                ui.add_space(6.0);
                uikit_info_icon(ui, p, "", &hash_desc);
            });
            ui.add_space(24.0);
        });

    action
}
