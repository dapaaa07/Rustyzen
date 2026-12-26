#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod locales;
mod ryzenadj;
mod storage;
mod sysinfo;
mod types;
mod ui;
mod win_os;

use app::{AppMsg, RyzenControllerApp};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon as TrayIconImg, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};
use ui::theme::{install_fonts, palette};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Icon as WindowIcon, Window, WindowAttributes, WindowId};

#[derive(Debug)]
enum UserEvent {
    Wake,
    SplashFinished,
}

struct HostState {
    app: RyzenControllerApp,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    sw_render: EguiSoftwareRender,
    window: Option<Rc<Window>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    tray_icon: Option<TrayIcon>,
    show_menu_id: MenuId,
    quit_menu_id: MenuId,
    hwnd_raw: isize,
    proxy: EventLoopProxy<UserEvent>,
    waiting_splash: bool,
    suppress_min_until: Option<Instant>,
    egui_repaint_at: Option<Instant>,
    last_surface_size: Option<(u32, u32)>,
}

impl HostState {
    fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        let p_wake = proxy.clone();
        let app = RyzenControllerApp::new(Some(std::sync::Arc::new(move || {
            let _ = p_wake.send_event(UserEvent::Wake);
        })));
        let egui_ctx = egui::Context::default();
        install_fonts(&egui_ctx, app.storage.locale);

        let show_item = MenuItem::new("Show App", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let show_menu_id = show_item.id().clone();
        let quit_menu_id = quit_item.id().clone();
        let tray_menu = Menu::new();
        let _ = tray_menu.append(&show_item);
        let _ = tray_menu.append(&quit_item);

        let tray_icon = load_tray_icon().and_then(|icon| {
            TrayIconBuilder::new()
                .with_menu(Box::new(tray_menu))
                .with_tooltip("Rustyzen")
                .with_icon(icon)
                .build()
                .ok()
        });

        let waiting_splash = !app.storage.app_context.settings.minimize_on_launch;
        if waiting_splash {
            let p_clone = proxy.clone();
            win_os::spawn_splash_window(
                include_bytes!("../assets/splash.png"),
                Box::new(move || {
                    let _ = p_clone.send_event(UserEvent::SplashFinished);
                }),
            );
        }

        Self {
            app,
            egui_ctx,
            egui_state: None,
            sw_render: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            window: None,
            surface: None,
            tray_icon,
            show_menu_id,
            quit_menu_id,
            hwnd_raw: 0,
            proxy,
            waiting_splash,
            suppress_min_until: None,
            egui_repaint_at: None,
            last_surface_size: None,
        }
    }

    fn show_main_window(&mut self) {
        self.app.window_visible = true;
        self.app.window_minimized = false;
        self.suppress_min_until = Some(Instant::now() + std::time::Duration::from_millis(250));
        if let Some(win) = &self.window {
            win.set_visible(true);
            win.set_minimized(false);
            win.focus_window();
        }
        if self.hwnd_raw != 0 {
            win_os::show_window_win32(self.hwnd_raw);
        }
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }

    fn hide_main_window(&mut self) {
        self.app.window_visible = false;
        self.app.window_minimized = true;
        if self.hwnd_raw != 0 {
            win_os::hide_window_win32(self.hwnd_raw);
        } else if let Some(win) = &self.window {
            win.set_visible(false);
        }
        // Drop software surface while hidden in tray to minimize RAM
        self.surface = None;
        self.last_surface_size = None;
    }

    fn ensure_surface(&mut self) {
        if self.surface.is_none() {
            if let Some(win) = &self.window {
                if let Ok(ctx) = softbuffer::Context::new(win.clone()) {
                    if let Ok(surf) = softbuffer::Surface::new(&ctx, win.clone()) {
                        self.surface = Some(surf);
                    }
                }
            }
        }
    }
}

impl ApplicationHandler<UserEvent> for HostState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let start_visible =
            !self.app.storage.app_context.settings.minimize_on_launch && !self.waiting_splash;
        let mut attrs = WindowAttributes::default()
            .with_title("Rustyzen")
            .with_inner_size(LogicalSize::new(900.0, 680.0))
            .with_visible(start_visible);

        if let Some(icon) = load_window_icon() {
            attrs = attrs.with_window_icon(Some(icon));
        }

        let win = Rc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create main window"),
        );

        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &*win,
            Some(win.scale_factor() as f32),
            None,
            None,
        );

        if let Ok(wh) = win.window_handle() {
            if let RawWindowHandle::Win32(h) = wh.as_raw() {
                self.hwnd_raw = h.hwnd.get();
                let (os_tx, os_rx) = std::sync::mpsc::channel();
                win_os::install_window_hooks(self.hwnd_raw, os_tx);
                let app_tx = self.app.tx.clone();
                let p_clone = self.proxy.clone();
                std::thread::spawn(move || {
                    while let Ok(ev) = os_rx.recv() {
                        let _ = app_tx.send(AppMsg::OsEvent(ev));
                        let _ = p_clone.send_event(UserEvent::Wake);
                    }
                });
            }
        }

        self.egui_state = Some(egui_state);
        self.window = Some(win);
        if start_visible {
            self.ensure_surface();
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::SplashFinished => {
                self.waiting_splash = false;
                if !self.app.storage.app_context.settings.minimize_on_launch {
                    self.show_main_window();
                }
            }
            UserEvent::Wake => {}
        }
        if self.app.should_quit {
            win_os::cleanup_system_notification();
            let _ = self.tray_icon.take();
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if !matches!(event, WindowEvent::RedrawRequested) {
            if let (Some(state), Some(win)) = (&mut self.egui_state, &self.window) {
                let resp = state.on_window_event(win, &event);
                if resp.repaint {
                    win.request_redraw();
                }
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                win_os::cleanup_system_notification();
                let _ = self.tray_icon.take();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                let is_min = self
                    .window
                    .as_ref()
                    .and_then(|w| w.is_minimized())
                    .unwrap_or(false)
                    || (size.width == 0 && size.height == 0);

                if is_min {
                    let suppressed = self
                        .suppress_min_until
                        .map(|t| Instant::now() < t)
                        .unwrap_or(false);
                    if !suppressed && self.app.storage.app_context.settings.minimize_to_tray {
                        self.hide_main_window();
                    } else {
                        self.app.window_minimized = true;
                    }
                } else {
                    self.app.window_minimized = false;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::Focused(true) => {
                self.app.window_minimized = false;
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if !self.app.window_visible || self.app.window_minimized {
                    return;
                }
                self.ensure_surface();
                let (Some(win), Some(state), Some(surf)) =
                    (&self.window, &mut self.egui_state, &mut self.surface)
                else {
                    return;
                };
                let size = win.inner_size();
                let (w, h) = (size.width as usize, size.height as usize);
                if w == 0 || h == 0 {
                    return;
                }
                if let (Some(nw), Some(nh)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    if self.last_surface_size != Some((size.width, size.height)) {
                        let _ = surf.resize(nw, nh);
                        self.last_surface_size = Some((size.width, size.height));
                    }
                }

                let raw_input = state.take_egui_input(win);
                let mut out = self.egui_ctx.run_ui(raw_input, |ui| {
                    self.app.render_ui(ui);
                });
                state.handle_platform_output(win, out.platform_output);

                let repaint_delay = out
                    .viewport_output
                    .get(&egui::ViewportId::ROOT)
                    .map(|v| v.repaint_delay)
                    .unwrap_or(std::time::Duration::MAX);
                self.egui_repaint_at = if repaint_delay < std::time::Duration::from_secs(60) {
                    Some(Instant::now() + repaint_delay)
                } else {
                    None
                };

                let primitives = self.egui_ctx.tessellate(out.shapes, out.pixels_per_point);

                if let Ok(mut buf) = surf.buffer_mut() {
                    let p = palette(self.app.storage.light_mode);
                    let bg_u32 = ((p.bg.r() as u32) << 16)
                        | ((p.bg.g() as u32) << 8)
                        | (p.bg.b() as u32);
                    buf.fill(bg_u32);

                    let byte_slice: &mut [u8] = bytemuck::cast_slice_mut(&mut buf);
                    let px_slice: &mut [[u8; 4]] = bytemuck::cast_slice_mut(byte_slice);
                    let mut buf_ref = BufferMutRef::new(px_slice, w, h);

                    self.sw_render.render(
                        &mut buf_ref,
                        &primitives,
                        &out.textures_delta,
                        out.pixels_per_point,
                    );
                    let _ = buf.present();
                }
                out.textures_delta.clear();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Poll tray icon & menu events
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                ..
            } = ev
            {
                let _ = self.app.tx.send(AppMsg::TrayShow);
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.show_menu_id {
                let _ = self.app.tx.send(AppMsg::TrayShow);
            } else if ev.id == self.quit_menu_id {
                let _ = self.app.tx.send(AppMsg::TrayQuit);
            }
        }

        let needs_repaint = self.app.tick_background();

        if self.app.should_quit {
            win_os::cleanup_system_notification();
            let _ = self.tray_icon.take();
            event_loop.exit();
            return;
        }
        if self.app.should_show_window {
            self.app.should_show_window = false;
            self.show_main_window();
        }
        if self.app.should_hide_window {
            self.app.should_hide_window = false;
            self.hide_main_window();
        }

        let egui_due = self
            .egui_repaint_at
            .map(|t| Instant::now() >= t)
            .unwrap_or(false);
        if egui_due {
            self.egui_repaint_at = None;
        }

        if (needs_repaint || egui_due) && self.app.window_visible && !self.app.window_minimized {
            if let Some(win) = &self.window {
                win.request_redraw();
            }
        }

        let mut wait = self.app.next_timer_wait();
        if let Some(t) = self.egui_repaint_at {
            let rem = t.saturating_duration_since(Instant::now());
            wait = wait.min(rem);
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + wait));
    }
}

fn load_window_icon() -> Option<WindowIcon> {
    let bytes = include_bytes!("../assets/icons/256x256.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    WindowIcon::from_rgba(img.into_raw(), w, h).ok()
}

fn load_tray_icon() -> Option<TrayIconImg> {
    let bytes = include_bytes!("../assets/icons/tray.ico");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    TrayIconImg::from_rgba(img.into_raw(), w, h).ok()
}

fn main() {
    let _guard = match win_os::acquire_single_instance_or_activate() {
        Some(g) => g,
        None => return,
    };

    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .expect("failed to create event loop");
    let proxy = event_loop.create_proxy();

    let proxy_tray = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |_| {
        let _ = proxy_tray.send_event(UserEvent::Wake);
    }));
    let proxy_menu = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |_| {
        let _ = proxy_menu.send_event(UserEvent::Wake);
    })));

    let mut host = HostState::new(proxy);
    let _ = event_loop.run_app(&mut host);
}
