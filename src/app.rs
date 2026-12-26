use crate::api;
use crate::locales::{tr, tr_vars};
use crate::ryzenadj::{
    create_ryzenadj_command_line, default_preset, execute_ryzenadj_with_retry,
    get_ryzenadj_executable_path, is_preset_valid, run_ryzenadj_process,
};
use crate::storage::{VersionStorage, load_storage, save_storage};
use crate::sysinfo::collect_system_info;
use crate::types::{
    ActiveTab, AppSettings, LightMode, NotifStatus, ReleaseInfo, RyzenAdjArg, RyzenTab,
    StatusData, StatusFetchState, SysInfoState, ToastNotification,
};
use crate::ui::modals::{
    ActiveModal, ConfirmAction, LocaleLabelTextures, ModalResult, render_modals,
    render_notifications,
};
use crate::ui::presets_scene::{PresetsSceneAction, render_presets_scene};
use crate::ui::ryzenadj_scene::{RyzenAdjSceneAction, render_ryzenadj_scene};
use crate::ui::settings_scene::{SettingsSceneAction, UpdateCheckState, render_settings_scene};
use crate::ui::status_scene::render_status_scene;
use crate::ui::tabs::render_scene_selector;
use crate::ui::theme::{apply_uikit_visuals, install_fonts, palette};
use crate::ui::topbar::{TopBarAction, render_topbar};
use crate::win_os::{self, OsEvent};
use egui::TextureHandle;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

pub type WakeFn = Option<Arc<dyn Fn() + Send + Sync>>;

pub enum AppMsg {
    SysInfoLoaded(SysInfoState),
    RyzenAdjResult {
        ok: bool,
        notify: bool,
    },
    StatusOutput(Result<String, String>),
    ReleaseCheckResult {
        manual: bool,
        res: Result<Option<ReleaseInfo>, String>,
    },
    SelfUpdateResult(Result<(), String>),
    FilePicked(Option<String>),
    OsEvent(OsEvent),
    TrayShow,
    TrayQuit,
}

pub struct RyzenControllerApp {
    pub storage: VersionStorage,
    pub active_tab: ActiveTab,
    pub sysinfo: SysInfoState,
    pub status: StatusData,
    pub notifications: Vec<ToastNotification>,
    pub active_modal: ActiveModal,
    pub locale_textures: LocaleLabelTextures,
    pub numeric_buffers: HashMap<RyzenAdjArg, String>,
    pub reapply_buf: String,
    pub interval_buf: String,
    pub logo_tex: Option<TextureHandle>,
    pub window_visible: bool,
    pub window_minimized: bool,
    pub should_show_window: bool,
    pub should_hide_window: bool,
    pub should_quit: bool,
    last_status_poll: Option<Instant>,
    status_in_flight: bool,
    last_reapply: Instant,
    last_update_check: Instant,
    pub update_state: UpdateCheckState,
    prompted_update_tag: Option<String>,
    last_visual_mode: Option<LightMode>,
    pub tx: Sender<AppMsg>,
    rx: Receiver<AppMsg>,
    wake_cb: WakeFn,
}

impl RyzenControllerApp {
    pub fn new(wake_cb: WakeFn) -> Self {
        let storage = load_storage();
        let (tx, rx) = channel();

        let mut numeric_buffers = HashMap::new();
        for (arg, val) in &storage.app_context.current_settings {
            numeric_buffers.insert(*arg, val.value.to_string());
        }

        let reapply_buf = storage.app_context.settings.re_apply_periodically.to_string();
        let interval_buf = storage
            .app_context
            .settings
            .status_update_interval
            .to_string();
        let start_visible = !storage.app_context.settings.minimize_on_launch;

        let mut app = Self {
            storage,
            active_tab: ActiveTab::Cpu,
            sysinfo: SysInfoState::default(),
            status: StatusData::default(),
            notifications: Vec::new(),
            active_modal: ActiveModal::None,
            locale_textures: LocaleLabelTextures::default(),
            numeric_buffers,
            reapply_buf,
            interval_buf,
            logo_tex: None,
            window_visible: start_visible,
            window_minimized: !start_visible,
            should_show_window: false,
            should_hide_window: false,
            should_quit: false,
            last_status_poll: None,
            status_in_flight: false,
            last_reapply: Instant::now(),
            last_update_check: Instant::now(),
            update_state: UpdateCheckState::Idle,
            prompted_update_tag: None,
            last_visual_mode: None,
            tx,
            rx,
            wake_cb,
        };

        app.startup_tasks();
        app
    }

    fn startup_tasks(&mut self) {
        // Apply startup settings (autostart, path validation, onRCStart)
        let settings = self.storage.app_context.settings.clone();
        if settings.auto_start_on_boot {
            if let Err(e) = win_os::set_autostart_on_boot(true) {
                self.notify_error(e, None);
            }
        }
        let exe_path = get_ryzenadj_executable_path(&settings.ryzen_adj_path);
        if !exe_path.exists() {
            let msg = tr(
                self.storage.locale,
                "appContext.ryzenAdjPath.wrongPath",
                "Path to ryzenadj.exe is wrong, please fix it in settings tab.",
            );
            self.notify_error(msg, None);
        }

        if !settings.on_rc_start.is_empty() {
            let name = settings.on_rc_start.clone();
            self.execute_preset_by_name(&name);
        }

        // Background sysinfo collection
        let tx_sys = self.tx.clone();
        let wake_sys = self.wake_cb.clone();
        std::thread::spawn(move || {
            let info = collect_system_info();
            let _ = tx_sys.send(AppMsg::SysInfoLoaded(info));
            if let Some(w) = wake_sys {
                w();
            }
        });

        // Background release check on startup if enabled
        if settings.auto_check_updates {
            self.trigger_update_check(false);
        }
    }

    pub fn trigger_update_check(&mut self, manual: bool) {
        self.update_state = UpdateCheckState::Checking;
        self.last_update_check = Instant::now();
        let tx_rel = self.tx.clone();
        let wake_rel = self.wake_cb.clone();
        std::thread::spawn(move || {
            let res = api::check_newer_release();
            let _ = tx_rel.send(AppMsg::ReleaseCheckResult { manual, res });
            if let Some(w) = wake_rel {
                w();
            }
        });
    }

    pub fn persist(&self) {
        let _ = save_storage(&self.storage);
    }

    pub fn notify(&mut self, mut message: String, status: NotifStatus, group: Option<&str>) {
        match status {
            NotifStatus::Success => message.push_str(" 😃"),
            NotifStatus::Warning => message.push_str(" 🙁"),
            NotifStatus::Danger => message.push_str(" 😬"),
            NotifStatus::Primary => {}
        }

        if self.window_visible && !self.window_minimized {
            if let Some(g) = group {
                self.notifications
                    .retain(|n| n.group.as_deref() != Some(g));
            }
            self.notifications.push(ToastNotification {
                message,
                status,
                group: group.map(str::to_string),
                created_at: Instant::now(),
                timeout_ms: 4000,
            });
        } else {
            win_os::show_system_notification("Rustyzen", &message);
        }
    }

    pub fn notify_success(&mut self, msg: String, group: Option<&str>) {
        self.notify(msg, NotifStatus::Success, group);
    }

    pub fn notify_talk(&mut self, msg: String, group: Option<&str>) {
        self.notify(msg, NotifStatus::Primary, group);
    }

    pub fn notify_warning(&mut self, msg: String, group: Option<&str>) {
        self.notify(msg, NotifStatus::Warning, group);
    }

    pub fn notify_error(&mut self, msg: String, group: Option<&str>) {
        self.notify(msg, NotifStatus::Danger, group);
    }

    fn execute_args(&mut self, args: Vec<String>, notify: bool) {
        if args.is_empty() {
            if notify {
                let msg = tr(
                    self.storage.locale,
                    "ryzenAdj.pleaseAddSomeOptions",
                    "Please add some options before applying ryzenAdj.",
                );
                self.notify_warning(msg, None);
            }
            return;
        }
        let exe_path = get_ryzenadj_executable_path(&self.storage.app_context.settings.ryzen_adj_path);
        let tx = self.tx.clone();
        let wake = self.wake_cb.clone();
        std::thread::spawn(move || {
            let res = execute_ryzenadj_with_retry(&exe_path, &args, 3);
            let _ = tx.send(AppMsg::RyzenAdjResult {
                ok: res.is_ok(),
                notify,
            });
            if let Some(w) = wake {
                w();
            }
        });
    }

    fn execute_preset_by_name(&mut self, name: &str) {
        let Some(preset) = self.storage.app_context.presets.get(name).cloned() else {
            return;
        };
        if !is_preset_valid(&preset) {
            let msg = tr(
                self.storage.locale,
                "appContext.invalidPreset",
                "Unable to apply invalid preset",
            );
            self.notify_warning(msg, None);
            return;
        }
        let args = create_ryzenadj_command_line(&preset);
        self.execute_args(args, true);
    }

    fn sync_numeric_buffers(&mut self) {
        for (arg, val) in &self.storage.app_context.current_settings {
            self.numeric_buffers.insert(*arg, val.value.to_string());
        }
    }

    fn apply_settings(&mut self, next: AppSettings) {
        let mut errs = Vec::new();
        if next.auto_start_on_boot != self.storage.app_context.settings.auto_start_on_boot {
            if let Err(e) = win_os::set_autostart_on_boot(next.auto_start_on_boot) {
                errs.push(e);
            }
        }
        if next.ryzen_adj_path != self.storage.app_context.settings.ryzen_adj_path {
            let p = get_ryzenadj_executable_path(&next.ryzen_adj_path);
            if !p.exists() {
                errs.push(tr(
                    self.storage.locale,
                    "appContext.ryzenAdjPath.wrongPath",
                    "Path to ryzenadj.exe is wrong, please fix it in settings tab.",
                ));
            }
        }

        if let Some(first_err) = errs.into_iter().next() {
            self.notify_error(first_err, None);
            return;
        }

        self.storage.app_context.settings = next;
        self.persist();
        let ok_msg = tr(
            self.storage.locale,
            "notification.settingsSaveSuccess",
            "Settings has been saved successfully",
        );
        self.notify_success(ok_msg, Some("settings_applied"));
    }

    pub fn tick_background(&mut self) -> bool {
        let mut needs_repaint = false;

        // Expire toast notifications
        let before = self.notifications.len();
        self.notifications
            .retain(|n| n.created_at.elapsed().as_millis() < n.timeout_ms as u128);
        if self.notifications.len() != before {
            needs_repaint = true;
        }

        // Drain messages
        while let Ok(msg) = self.rx.try_recv() {
            needs_repaint = true;
            match msg {
                AppMsg::SysInfoLoaded(info) => {
                    self.sysinfo = info;
                }
                AppMsg::RyzenAdjResult { ok, notify } => {
                    if notify {
                        if ok {
                            let m = tr(
                                self.storage.locale,
                                "ryzenAdj.applySuccess",
                                "RyzenAdj has been executed successfully.",
                            );
                            self.notify_success(m, Some("ryzenadj_applied"));
                        } else {
                            let m = tr(
                                self.storage.locale,
                                "ryzenAdj.unableToApply",
                                "Unable to apply ryzenadj",
                            );
                            self.notify_error(m, Some("ryzenadj_applied"));
                        }
                    }
                }
                AppMsg::StatusOutput(res) => {
                    self.status_in_flight = false;
                    match res {
                        Ok(out) => {
                            if out.trim().is_empty() && self.status.state != StatusFetchState::Valid
                            {
                                self.status.state = StatusFetchState::GenericError;
                            } else {
                                self.parse_status_output(&out);
                            }
                        }
                        Err(err) => {
                            if err.to_lowercase().contains("check permission") {
                                self.status.state = StatusFetchState::PermissionError;
                            } else {
                                self.status.state = StatusFetchState::GenericError;
                            }
                        }
                    }
                }
                AppMsg::ReleaseCheckResult { manual, res } => match res {
                    Ok(Some(info)) => {
                        let tag = info.tag_name.clone();
                        self.update_state = UpdateCheckState::Available(info.clone());
                        let should_prompt =
                            manual || self.prompted_update_tag.as_deref() != Some(tag.as_str());
                        if should_prompt {
                            self.prompted_update_tag = Some(tag.clone());
                            let msg = tr_vars(
                                self.storage.locale,
                                "settings.updateAvailable",
                                "New version {version} available!",
                                &[("version", &tag)],
                            );
                            self.notify_talk(msg, Some("update_check"));
                            self.active_modal = ActiveModal::UpdateAvailable {
                                info,
                                downloading: false,
                            };
                        }
                    }
                    Ok(None) => {
                        self.update_state = UpdateCheckState::UpToDate;
                        if manual {
                            let msg = tr_vars(
                                self.storage.locale,
                                "settings.upToDate",
                                "Up to date (v{version})",
                                &[("version", crate::types::APP_VERSION)],
                            );
                            self.notify_success(msg, Some("update_check"));
                        }
                    }
                    Err(e) => {
                        self.update_state = UpdateCheckState::Error(e.clone());
                        if manual {
                            let prefix = tr(
                                self.storage.locale,
                                "settings.checkFailed",
                                "Failed to check for updates",
                            );
                            self.notify_error(format!("{prefix}: {e}"), Some("update_check"));
                        }
                    }
                },
                AppMsg::SelfUpdateResult(res) => match res {
                    Ok(()) => {
                        self.should_quit = true;
                    }
                    Err(e) => {
                        if let ActiveModal::UpdateAvailable { downloading, .. } =
                            &mut self.active_modal
                        {
                            *downloading = false;
                        }
                        let prefix = tr(
                            self.storage.locale,
                            "updateModal.failed",
                            "Update failed",
                        );
                        self.notify_error(format!("{prefix}: {e}"), Some("update_check"));
                    }
                },
                AppMsg::FilePicked(Some(path)) => {
                    let mut next = self.storage.app_context.settings.clone();
                    next.ryzen_adj_path = path;
                    self.apply_settings(next);
                }
                AppMsg::FilePicked(None) => {}
                AppMsg::OsEvent(ev) => match ev {
                    OsEvent::PowerPluggedIn => {
                        let p = self.storage.app_context.settings.on_laptop_plugged_in.clone();
                        if !p.is_empty() {
                            self.execute_preset_by_name(&p);
                        }
                    }
                    OsEvent::PowerPluggedOut => {
                        let p = self.storage.app_context.settings.on_laptop_plugged_out.clone();
                        if !p.is_empty() {
                            self.execute_preset_by_name(&p);
                        }
                    }
                    OsEvent::SessionUnlocked => {
                        let p = self.storage.app_context.settings.on_session_resume.clone();
                        if !p.is_empty() {
                            self.execute_preset_by_name(&p);
                        }
                    }
                    OsEvent::RestoreWindow => {
                        self.should_show_window = true;
                    }
                },
                AppMsg::TrayShow => {
                    self.should_show_window = true;
                }
                AppMsg::TrayQuit => {
                    self.should_quit = true;
                }
            }
        }

        // Re-apply periodically timer
        let reapply_sec = self.storage.app_context.settings.re_apply_periodically;
        if reapply_sec > 0 && self.last_reapply.elapsed() >= Duration::from_secs(reapply_sec as u64)
        {
            self.last_reapply = Instant::now();
            if is_preset_valid(&self.storage.app_context.current_settings) {
                let args = create_ryzenadj_command_line(&self.storage.app_context.current_settings);
                if !args.is_empty() {
                    self.execute_args(args, false);
                }
            }
        }

        // Periodic automatic update check every 6 hours
        if self.storage.app_context.settings.auto_check_updates
            && !matches!(self.update_state, UpdateCheckState::Checking)
            && self.last_update_check.elapsed() >= Duration::from_secs(6 * 3600)
        {
            self.trigger_update_check(false);
        }

        // Status polling ONLY while Status tab is active and window visible
        if self.active_tab == ActiveTab::Status
            && self.window_visible
            && !self.window_minimized
            && !self.status_in_flight
        {
            let interval_ms = self
                .storage
                .app_context
                .settings
                .status_update_interval
                .max(500) as u64;
            let due = match self.last_status_poll {
                None => true,
                Some(t) => t.elapsed() >= Duration::from_millis(interval_ms),
            };
            if due {
                self.last_status_poll = Some(Instant::now());
                self.status_in_flight = true;
                let exe =
                    get_ryzenadj_executable_path(&self.storage.app_context.settings.ryzen_adj_path);
                let tx = self.tx.clone();
                let wake = self.wake_cb.clone();
                std::thread::spawn(move || {
                    let res = run_ryzenadj_process(&exe, &["-i".to_string()]);
                    let _ = tx.send(AppMsg::StatusOutput(res));
                    if let Some(w) = wake {
                        w();
                    }
                });
            }
        } else if self.active_tab != ActiveTab::Status {
            self.last_status_poll = None;
        }

        needs_repaint
    }

    fn parse_status_output(&mut self, output: &str) {
        for line in output.lines().skip(2) {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() == 5 {
                let key = parts[1].trim().to_string();
                if let Ok(value) = parts[2].trim().parse::<f64>() {
                    if !self.status.values.contains_key(&key) {
                        self.status.raw_order.push(key.clone());
                    }
                    let entry = self.status.values.entry(key).or_insert(value);
                    if *entry != 0.0 {
                        *entry += (value - *entry) * 0.8;
                    } else {
                        *entry = value;
                    }
                }
            }
        }
        if !self.status.values.is_empty() {
            self.status.state = StatusFetchState::Valid;
        }
    }

    pub fn next_timer_wait(&self) -> Duration {
        let mut wait = Duration::from_secs(60);
        if !self.notifications.is_empty() {
            wait = wait.min(Duration::from_millis(100));
        }
        if self.active_tab == ActiveTab::Status && self.window_visible && !self.window_minimized {
            let interval_ms = self
                .storage
                .app_context
                .settings
                .status_update_interval
                .max(500) as u64;
            wait = wait.min(Duration::from_millis(interval_ms.min(250)));
        }
        let reapply = self.storage.app_context.settings.re_apply_periodically;
        if reapply > 0 {
            wait = wait.min(Duration::from_secs(reapply as u64).min(Duration::from_millis(500)));
        }
        wait
    }

    pub fn render_ui(&mut self, root_ui: &mut egui::Ui) {
        let ctx = root_ui.ctx().clone();
        let mode = self.storage.light_mode;
        let lang = self.storage.locale;
        if self.last_visual_mode != Some(mode) {
            apply_uikit_visuals(&ctx, mode);
            self.last_visual_mode = Some(mode);
        }
        let p = palette(mode);

        // Load logo texture once
        if self.logo_tex.is_none() {
            let bytes = include_bytes!("../assets/icon.png");
            if let Ok(img) = image::load_from_memory(bytes) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_img =
                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                self.logo_tex = Some(ctx.load_texture(
                    "app_logo",
                    color_img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.bg))
            .show(root_ui, |ui| {
                // Header + Sticky Tabs
                match render_topbar(ui, &p, self.logo_tex.as_ref(), mode, lang) {
                    TopBarAction::None => {}
                    TopBarAction::ToggleLightMode => {
                        self.storage.light_mode = self.storage.light_mode.toggle();
                        self.persist();
                    }
                    TopBarAction::OpenLocaleModal => {
                        self.active_modal = ActiveModal::LocaleSelector;
                    }
                }

                render_scene_selector(ui, &p, &mut self.active_tab, lang);

                // Scrollable scene body
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.active_tab {
                            ActiveTab::Cpu | ActiveTab::Gpu | ActiveTab::Power => {
                                let tab = match self.active_tab {
                                    ActiveTab::Cpu => RyzenTab::Cpu,
                                    ActiveTab::Gpu => RyzenTab::Gpu,
                                    _ => RyzenTab::Power,
                                };
                                let act = render_ryzenadj_scene(
                                    ui,
                                    &ctx,
                                    &p,
                                    mode,
                                    tab,
                                    &mut self.storage.app_context.current_settings,
                                    &mut self.numeric_buffers,
                                    lang,
                                );
                                match act {
                                    RyzenAdjSceneAction::None => {}
                                    RyzenAdjSceneAction::Apply => {
                                        if !is_preset_valid(
                                            &self.storage.app_context.current_settings,
                                        ) {
                                            let msg = tr(
                                                lang,
                                                "ryzenAdjBottomBar.invalidPreset",
                                                "Unable to apply invalid preset",
                                            );
                                            self.notify_warning(msg, None);
                                        } else {
                                            self.storage.app_context.latest_settings =
                                                self.storage.app_context.current_settings.clone();
                                            self.persist();
                                            let args = create_ryzenadj_command_line(
                                                &self.storage.app_context.current_settings,
                                            );
                                            self.execute_args(args, true);
                                        }
                                    }
                                    RyzenAdjSceneAction::OpenCreatePresetModal => {
                                        self.active_modal = ActiveModal::NewPresetPrompt {
                                            input: String::new(),
                                        };
                                    }
                                    RyzenAdjSceneAction::Reset => {
                                        self.storage.app_context.current_settings =
                                            default_preset();
                                        self.sync_numeric_buffers();
                                        self.persist();
                                    }
                                }
                            }
                            ActiveTab::Status => {
                                render_status_scene(ui, &p, mode, &mut self.status, lang);
                            }
                            ActiveTab::Presets => {
                                let act = render_presets_scene(
                                    ui,
                                    &p,
                                    &self.storage.app_context.presets,
                                    &self.storage.app_context.settings,
                                    lang,
                                );
                                match act {
                                    PresetsSceneAction::None => {}
                                    PresetsSceneAction::GoToCpuTab => {
                                        self.active_tab = ActiveTab::Cpu;
                                    }
                                    PresetsSceneAction::ApplyLocalPreset(name) => {
                                        if let Some(pr) =
                                            self.storage.app_context.presets.get(&name).cloned()
                                        {
                                            self.storage.app_context.current_settings = pr;
                                            self.sync_numeric_buffers();
                                            self.persist();
                                            self.execute_preset_by_name(&name);
                                        }
                                    }
                                    PresetsSceneAction::LoadLocalPreset(name, preset) => {
                                        self.storage.app_context.current_settings = preset;
                                        self.sync_numeric_buffers();
                                        self.persist();
                                        let msg = tr_vars(
                                            lang,
                                            "presetButtons.loadedPreset",
                                            "Preset {preset} has been loaded.",
                                            &[("preset", &name)],
                                        );
                                        self.notify_talk(msg, None);
                                    }
                                    PresetsSceneAction::ConfirmDeletePreset(name) => {
                                        let msg = tr_vars(
                                            lang,
                                            "presetButtons.confirmDeletion",
                                            "Are you sure to delete \"{preset}\"?",
                                            &[("preset", &name)],
                                        );
                                        self.active_modal = ActiveModal::Confirm {
                                            message: msg,
                                            action: ConfirmAction::DeletePreset(name),
                                        };
                                    }
                                    PresetsSceneAction::UpdateAutoApplySettings {
                                        plugged_in,
                                        plugged_out,
                                        session_resume,
                                        rc_start,
                                    } => {
                                        let mut next = self.storage.app_context.settings.clone();
                                        next.on_laptop_plugged_in = plugged_in;
                                        next.on_laptop_plugged_out = plugged_out;
                                        next.on_session_resume = session_resume;
                                        next.on_rc_start = rc_start;
                                        self.apply_settings(next);
                                    }
                                }
                            }
                            ActiveTab::Settings => {
                                let act = render_settings_scene(
                                    ui,
                                    &p,
                                    &self.storage.app_context.settings,
                                    &mut self.reapply_buf,
                                    &mut self.interval_buf,
                                    &self.sysinfo,
                                    &self.update_state,
                                    lang,
                                );
                                match act {
                                    SettingsSceneAction::None => {}
                                    SettingsSceneAction::UpdateSettings(next) => {
                                        self.apply_settings(next);
                                    }
                                    SettingsSceneAction::BrowseRyzenAdjPath => {
                                        let filter_label = tr(
                                            lang,
                                            "settingForm.windowsBinFileType",
                                            "Windows Binary",
                                        );
                                        let tx = self.tx.clone();
                                        let wake = self.wake_cb.clone();
                                        std::thread::spawn(move || {
                                            let picked = rfd::FileDialog::new()
                                                .add_filter(&filter_label, &["exe"])
                                                .pick_file()
                                                .map(|p| p.display().to_string());
                                            let _ = tx.send(AppMsg::FilePicked(picked));
                                            if let Some(w) = wake {
                                                w();
                                            }
                                        });
                                    }
                                    SettingsSceneAction::CheckForUpdates => {
                                        self.trigger_update_check(true);
                                    }
                                    SettingsSceneAction::OpenUpdateModal(info) => {
                                        self.active_modal = ActiveModal::UpdateAvailable {
                                            info,
                                            downloading: false,
                                        };
                                    }
                                }
                            }
                        }
                    });
            });

        // Modals & Notifications
        match render_modals(
            &ctx,
            &mut self.active_modal,
            lang,
            &p,
            &mut self.locale_textures,
        ) {
            ModalResult::None => {}
            ModalResult::ChangeLanguage(new_lang) => {
                self.storage.locale = new_lang;
                self.persist();
                install_fonts(&ctx, new_lang);
            }
            ModalResult::CreatePreset(name) => {
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    let msg = tr(
                        lang,
                        "ryzenAdjBottomBar.mustProvideName",
                        "You must provide a name",
                    );
                    self.notify_warning(msg, None);
                } else if self.storage.app_context.presets.contains_key(&trimmed) {
                    let msg = tr_vars(
                        lang,
                        "ryzenAdjBottomBar.presetWithSameNameExist",
                        "A preset with the name \"{newPresetName}\" already exist",
                        &[("newPresetName", &trimmed)],
                    );
                    self.notify_warning(msg, None);
                } else {
                    self.storage.app_context.presets.insert(
                        trimmed.clone(),
                        self.storage.app_context.current_settings.clone(),
                    );
                    self.persist();
                    let msg = tr_vars(
                        lang,
                        "ryzenAdjBottomBar.presetCreated",
                        "Preset \"{newPresetName}\" created",
                        &[("newPresetName", &trimmed)],
                    );
                    self.notify_success(msg, None);
                }
            }
            ModalResult::Confirmed(ConfirmAction::DeletePreset(name)) => {
                self.storage.app_context.presets.remove(&name);
                self.persist();
            }
            ModalResult::StartSelfUpdate(dl_url) => {
                let tx = self.tx.clone();
                let wake = self.wake_cb.clone();
                std::thread::spawn(move || {
                    let res = api::download_and_apply_update(&dl_url);
                    let _ = tx.send(AppMsg::SelfUpdateResult(res));
                    if let Some(w) = wake {
                        w();
                    }
                });
            }
        }

        render_notifications(&ctx, &self.notifications, &p);
    }
}
