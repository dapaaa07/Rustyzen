use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

#[cfg(windows)]
use windows::{
    Win32::Foundation::{
        COLORREF, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT,
        SIZE, WPARAM,
    },
    Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET,
        DEFAULT_PITCH, DIB_RGB_COLORS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC,
        DeleteObject, DrawTextW, FF_DONTCARE, FW_NORMAL, GetDC, OUT_DEFAULT_PRECIS,
        PROOF_QUALITY, ReleaseDC, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    },
    Win32::System::LibraryLoader::GetModuleHandleW,
    Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
    Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification},
    Win32::System::Threading::CreateMutexW,
    Win32::UI::Shell::{
        NIF_ICON, NIF_INFO, NIF_MESSAGE, NIIF_INFO, NOTIFYICONDATAW, ShellExecuteW,
        Shell_NotifyIconW, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    },
    Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        FindWindowW, GWLP_WNDPROC, GetMessageW, GetSystemMetrics, KillTimer, MSG,
        PBT_APMPOWERSTATUSCHANGE, PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN,
        SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
        ShowWindow, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow, WM_LBUTTONDOWN,
        WM_POWERBROADCAST, WM_TIMER, WM_USER, WM_WTSSESSION_CHANGE, WNDCLASSEXW, WS_EX_LAYERED,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WTS_SESSION_UNLOCK,
    },
    core::{PCWSTR, w},
};

#[derive(Debug, Clone)]
pub enum OsEvent {
    PowerPluggedIn,
    PowerPluggedOut,
    SessionUnlocked,
    RestoreWindow,
}

static OS_EVENT_TX: OnceLock<Mutex<Option<Sender<OsEvent>>>> = OnceLock::new();
static PREV_WNDPROC: OnceLock<isize> = OnceLock::new();
static LAST_AC_STATUS: OnceLock<Mutex<Option<u8>>> = OnceLock::new();
static MAIN_HWND: OnceLock<Mutex<isize>> = OnceLock::new();
static BALLOON_ADDED: OnceLock<Mutex<bool>> = OnceLock::new();

#[cfg(windows)]
const WM_TRAY_BALLOON_CB: u32 = WM_USER + 101;
#[cfg(windows)]
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;
#[cfg(windows)]
const WM_APP_SHOW_EXISTING: u32 = WM_USER + 102;

pub struct SingleInstanceGuard {
    #[cfg(windows)]
    _handle: HANDLE,
}

pub fn acquire_single_instance_or_activate() -> Option<SingleInstanceGuard> {
    #[cfg(windows)]
    unsafe {
        let handle = CreateMutexW(None, true, w!("Local\\RustyzenSingleInstance")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(hwnd) = FindWindowW(None, w!("Rustyzen")) {
                if !hwnd.0.is_null() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = SetForegroundWindow(hwnd);
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        Some(hwnd),
                        WM_APP_SHOW_EXISTING,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
            return None;
        }
        Some(SingleInstanceGuard { _handle: handle })
    }
    #[cfg(not(windows))]
    {
        Some(SingleInstanceGuard {})
    }
}

pub fn open_external_url(url: &str) {
    #[cfg(windows)]
    unsafe {
        let wide_op: Vec<u16> = "open\0".encode_utf16().collect();
        let wide_url: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = ShellExecuteW(
            None,
            PCWSTR(wide_op.as_ptr()),
            PCWSTR(wide_url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

pub fn set_autostart_on_boot(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        use winreg::RegKey;
        use winreg::enums::*;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        // Clean up legacy HKCU Run entry if present
        if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
            "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            KEY_WRITE,
        ) {
            let _ = hkcu.delete_value("Ryzen Controller");
        }

        if enabled {
            let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
            let tr_arg = format!("\"{}\"", exe_path.display());
            let out = Command::new("schtasks")
                .args([
                    "/Create",
                    "/TN",
                    "Rustyzen",
                    "/TR",
                    &tr_arg,
                    "/SC",
                    "ONLOGON",
                    "/RL",
                    "HIGHEST",
                    "/F",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Failed to schedule autostart: {e}"))?;
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr);
                return Err(format!("Autostart task error: {}", err.trim()));
            }
        } else {
            let _ = Command::new("schtasks")
                .args(["/Delete", "/TN", "Rustyzen", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
            let _ = Command::new("schtasks")
                .args(["/Delete", "/TN", "Ryzen Controller", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Rasterizes a short UI label (such as CJK language names) with Windows GDI font fallback
/// so we don't need to keep 30MB of CJK font files loaded in RAM when using non-CJK locales.
pub fn render_gdi_label_rgba(
    text: &str,
    font_name: &str,
    height_px: i32,
    width_px: i32,
    rgb: [u8; 3],
) -> Option<(usize, usize, Vec<u8>)> {
    #[cfg(windows)]
    unsafe {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width_px,
                biHeight: -height_px,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let hbm = match CreateDIBSection(
            Some(screen_dc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        ) {
            Ok(b) => b,
            Err(_) => {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                return None;
            }
        };
        let old_bmp = SelectObject(mem_dc, hbm.into());

        let face_w: Vec<u16> = font_name.encode_utf16().chain(std::iter::once(0)).collect();
        let hfont = CreateFontW(
            -(height_px - 6),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            PROOF_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face_w.as_ptr()),
        );
        let old_font = SelectObject(mem_dc, hfont.into());

        // Clear DIB to opaque sentinel background so we can derive clean alpha from luminance
        let len = (width_px * height_px * 4) as usize;
        let raw = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, len);
        raw.fill(0);

        let _ = SetBkMode(mem_dc, TRANSPARENT);
        let _ = SetTextColor(mem_dc, COLORREF(0x00FF_FFFF));
        let mut text_w: Vec<u16> = text.encode_utf16().collect();
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: width_px,
            bottom: height_px,
        };
        let _ = DrawTextW(
            mem_dc,
            &mut text_w,
            &mut rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        let mut rgba = vec![0u8; len];
        for i in 0..(width_px * height_px) as usize {
            // GDI ClearType/AA writes grayscale intensity into B/G/R channels
            let b = raw[i * 4] as u16;
            let g = raw[i * 4 + 1] as u16;
            let r = raw[i * 4 + 2] as u16;
            let a = ((r + g + b) / 3).min(255) as u8;
            rgba[i * 4] = rgb[0];
            rgba[i * 4 + 1] = rgb[1];
            rgba[i * 4 + 2] = rgb[2];
            rgba[i * 4 + 3] = a;
        }

        SelectObject(mem_dc, old_font);
        let _ = DeleteObject(hfont.into());
        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(hbm.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);

        Some((width_px as usize, height_px as usize, rgba))
    }
    #[cfg(not(windows))]
    {
        let _ = (text, font_name, height_px, width_px, rgb);
        None
    }
}

#[cfg(windows)]
unsafe extern "system" fn subclass_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_APP_SHOW_EXISTING => {
                if let Some(lock) = OS_EVENT_TX.get() {
                    if let Ok(guard) = lock.lock() {
                        if let Some(tx) = guard.as_ref() {
                            let _ = tx.send(OsEvent::RestoreWindow);
                        }
                    }
                }
            }
            WM_WTSSESSION_CHANGE => {
                if wparam.0 as u32 == WTS_SESSION_UNLOCK {
                    if let Some(lock) = OS_EVENT_TX.get() {
                        if let Ok(guard) = lock.lock() {
                            if let Some(tx) = guard.as_ref() {
                                let _ = tx.send(OsEvent::SessionUnlocked);
                            }
                        }
                    }
                }
            }
            WM_POWERBROADCAST => {
                if wparam.0 as u32 == PBT_APMPOWERSTATUSCHANGE {
                    let mut status = SYSTEM_POWER_STATUS::default();
                    if GetSystemPowerStatus(&mut status).is_ok() {
                        let cur = status.ACLineStatus;
                        if let Some(ac_lock) = LAST_AC_STATUS.get() {
                            if let Ok(mut prev) = ac_lock.lock() {
                                if let Some(old) = *prev {
                                    if old != cur && (cur == 0 || cur == 1) {
                                        if let Some(tx_lock) = OS_EVENT_TX.get() {
                                            if let Ok(guard) = tx_lock.lock() {
                                                if let Some(tx) = guard.as_ref() {
                                                    if cur == 1 {
                                                        let _ = tx.send(OsEvent::PowerPluggedIn);
                                                    } else {
                                                        let _ = tx.send(OsEvent::PowerPluggedOut);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if cur == 0 || cur == 1 {
                                    *prev = Some(cur);
                                }
                            }
                        }
                    }
                }
            }
            WM_TRAY_BALLOON_CB => {
                if lparam.0 as u32 == NIN_BALLOONUSERCLICK {
                    if let Some(lock) = OS_EVENT_TX.get() {
                        if let Ok(guard) = lock.lock() {
                            if let Some(tx) = guard.as_ref() {
                                let _ = tx.send(OsEvent::RestoreWindow);
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        let orig = *PREV_WNDPROC.get().unwrap_or(&0);
        if orig != 0 {
            let proc_fn: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                std::mem::transmute(orig);
            CallWindowProcW(Some(proc_fn), hwnd, msg, wparam, lparam)
        } else {
            LRESULT(0)
        }
    }
}

pub fn install_window_hooks(hwnd_raw: isize, tx: Sender<OsEvent>) {
    let _ = OS_EVENT_TX.get_or_init(|| Mutex::new(Some(tx)));
    let _ = MAIN_HWND.get_or_init(|| Mutex::new(hwnd_raw));

    #[cfg(windows)]
    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        let initial_ac = if GetSystemPowerStatus(&mut status).is_ok()
            && (status.ACLineStatus == 0 || status.ACLineStatus == 1)
        {
            Some(status.ACLineStatus)
        } else {
            None
        };
        let _ = LAST_AC_STATUS.get_or_init(|| Mutex::new(initial_ac));

        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);

        let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, subclass_wndproc as *const () as isize);
        let _ = PREV_WNDPROC.set(prev);
    }
}

pub fn hide_window_win32(hwnd_raw: isize) {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn show_window_win32(hwnd_raw: isize) {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub fn show_system_notification(title: &str, body: &str) {
    #[cfg(windows)]
    unsafe {
        let hwnd_raw = MAIN_HWND
            .get()
            .and_then(|m| m.lock().ok().map(|g| *g))
            .unwrap_or(0);
        if hwnd_raw == 0 {
            return;
        }
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 9001,
            uFlags: NIF_INFO | NIF_MESSAGE | NIF_ICON,
            uCallbackMessage: WM_TRAY_BALLOON_CB,
            dwInfoFlags: NIIF_INFO,
            ..Default::default()
        };

        let title_u16: Vec<u16> = title.encode_utf16().take(63).collect();
        for (i, ch) in title_u16.iter().enumerate() {
            nid.szInfoTitle[i] = *ch;
        }
        let body_u16: Vec<u16> = body.encode_utf16().take(255).collect();
        for (i, ch) in body_u16.iter().enumerate() {
            nid.szInfo[i] = *ch;
        }

        let added = BALLOON_ADDED.get_or_init(|| Mutex::new(false));
        if let Ok(mut is_added) = added.lock() {
            if !*is_added {
                let _ = Shell_NotifyIconW(NIM_ADD, &nid);
                *is_added = true;
            } else {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }
    }
}

pub fn cleanup_system_notification() {
    #[cfg(windows)]
    unsafe {
        if let Some(added) = BALLOON_ADDED.get() {
            if let Ok(mut is_added) = added.lock() {
                if *is_added {
                    let hwnd_raw = MAIN_HWND
                        .get()
                        .and_then(|m| m.lock().ok().map(|g| *g))
                        .unwrap_or(0);
                    if hwnd_raw != 0 {
                        let nid = NOTIFYICONDATAW {
                            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                            hWnd: HWND(hwnd_raw as *mut core::ffi::c_void),
                            uID: 9001,
                            ..Default::default()
                        };
                        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                    }
                    *is_added = false;
                }
            }
        }
    }
}

pub fn spawn_splash_window(png_bytes: &'static [u8], on_done: Box<dyn FnOnce() + Send>) {
    #[cfg(windows)]
    std::thread::spawn(move || unsafe {
        let Ok(img) = image::load_from_memory(png_bytes) else {
            on_done();
            return;
        };
        let rgba = img.to_rgba8();
        let w_px = rgba.width().min(900) as i32;
        let h_px = rgba.height().min(900) as i32;

        use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
        static SPLASH_TICKS: AtomicU32 = AtomicU32::new(0);
        static SPLASH_HBM_PTR: AtomicIsize = AtomicIsize::new(0);
        static SPLASH_W: AtomicIsize = AtomicIsize::new(900);
        static SPLASH_H: AtomicIsize = AtomicIsize::new(900);

        unsafe extern "system" fn splash_wndproc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            unsafe {
                match msg {
                    WM_TIMER => {
                        let ticks = SPLASH_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
                        let alpha = ((ticks * 25).min(255)) as u8;
                        let hbm_raw = SPLASH_HBM_PTR.load(Ordering::Relaxed);
                        if hbm_raw != 0 {
                            let hbm = windows::Win32::Graphics::Gdi::HBITMAP(
                                hbm_raw as *mut core::ffi::c_void,
                            );
                            let screen_dc = GetDC(None);
                            let mem_dc = CreateCompatibleDC(Some(screen_dc));
                            let old = SelectObject(mem_dc, hbm.into());
                            let pt_src = POINT { x: 0, y: 0 };
                            let sz = SIZE {
                                cx: SPLASH_W.load(Ordering::Relaxed) as i32,
                                cy: SPLASH_H.load(Ordering::Relaxed) as i32,
                            };
                            let blend = BLENDFUNCTION {
                                BlendOp: AC_SRC_OVER as u8,
                                BlendFlags: 0,
                                SourceConstantAlpha: alpha,
                                AlphaFormat: AC_SRC_ALPHA as u8,
                            };
                            let _ = UpdateLayeredWindow(
                                hwnd,
                                Some(screen_dc),
                                None,
                                Some(&sz),
                                Some(mem_dc),
                                Some(&pt_src),
                                COLORREF(0),
                                Some(&blend),
                                ULW_ALPHA,
                            );
                            SelectObject(mem_dc, old);
                            let _ = DeleteDC(mem_dc);
                            let _ = ReleaseDC(None, screen_dc);
                        }

                        if ticks >= 75 {
                            let _ = KillTimer(Some(hwnd), 1);
                            let _ = DestroyWindow(hwnd);
                            PostQuitMessage(0);
                        }
                        LRESULT(0)
                    }
                    WM_LBUTTONDOWN => {
                        let _ = KillTimer(Some(hwnd), 1);
                        let _ = DestroyWindow(hwnd);
                        PostQuitMessage(0);
                        LRESULT(0)
                    }
                    _ => DefWindowProcW(hwnd, msg, wparam, lparam),
                }
            }
        }

        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("RustyzenSplashClass");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(splash_wndproc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let sx = (GetSystemMetrics(SM_CXSCREEN) - w_px) / 2;
        let sy = (GetSystemMetrics(SM_CYSCREEN) - h_px) / 2;
        let hwnd = match CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name,
            w!("Rustyzen Splash"),
            WS_POPUP,
            sx,
            sy,
            w_px,
            h_px,
            None,
            None,
            Some(hinstance.into()),
            None,
        ) {
            Ok(h) => h,
            Err(_) => {
                on_done();
                return;
            }
        };

        // Create 32-bit premultiplied BGRA DIB
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w_px,
                biHeight: -h_px, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let screen_dc = GetDC(None);
        let hbm = match CreateDIBSection(
            Some(screen_dc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        ) {
            Ok(b) => b,
            Err(_) => {
                let _ = ReleaseDC(None, screen_dc);
                let _ = DestroyWindow(hwnd);
                on_done();
                return;
            }
        };
        let _ = ReleaseDC(None, screen_dc);

        let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (w_px * h_px * 4) as usize);
        let src = rgba.as_raw();
        for i in 0..(w_px * h_px) as usize {
            let r = src[i * 4] as u16;
            let g = src[i * 4 + 1] as u16;
            let b = src[i * 4 + 2] as u16;
            let a = src[i * 4 + 3] as u16;
            dst[i * 4] = ((b * a) / 255) as u8;
            dst[i * 4 + 1] = ((g * a) / 255) as u8;
            dst[i * 4 + 2] = ((r * a) / 255) as u8;
            dst[i * 4 + 3] = a as u8;
        }

        SPLASH_TICKS.store(0, Ordering::Relaxed);
        SPLASH_HBM_PTR.store(hbm.0 as isize, Ordering::Relaxed);
        SPLASH_W.store(w_px as isize, Ordering::Relaxed);
        SPLASH_H.store(h_px as isize, Ordering::Relaxed);

        let _ = ShowWindow(hwnd, SW_SHOW);
        SetTimer(Some(hwnd), 1, 30, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        SPLASH_HBM_PTR.store(0, Ordering::Relaxed);
        let _ = DeleteObject(hbm.into());
        on_done();
    });
}
