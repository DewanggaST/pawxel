use crate::animation::AnimationEngine;
use crate::character::ActiveCharacter;
use crate::config::{AppConfig, CharacterKind, InteractionMode};
use crate::input::{parse_raw_input, register_global_raw_input, GlobalInputEvent};
use crate::renderer::{CompanionRenderer, BASE_CANVAS_SIZE};
use crate::startup::set_start_with_windows;
use std::ffi::c_void;
use std::mem::size_of;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EndPaint,
    GetDC, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, PAINTSTRUCT, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW,
    LoadIconW, MessageBoxW, PostQuitMessage, RegisterClassExW, SendMessageW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu, UpdateLayeredWindow,
    GWL_EXSTYLE, GWL_USERDATA, HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW, IDI_APPLICATION,
    MB_ICONINFORMATION, MB_OK, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, SM_CXSCREEN,
    SM_CYSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOW, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_RETURNCMD, ULW_ALPHA, WM_APP, WM_DESTROY, WM_ENTERSIZEMOVE, WM_ERASEBKGND,
    WM_EXITSIZEMOVE, WM_INPUT, WM_LBUTTONDOWN, WM_NCLBUTTONDOWN, WM_PAINT, WM_RBUTTONUP, WM_TIMER,
    WNDCLASSEXW, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

const WM_TRAYICON: u32 = WM_APP + 1;
const TIMER_ID: usize = 1;
const TRAY_UID: u32 = 1001;

// ID Command Menu System Tray
const CMD_MODE_INTERACTIVE: u32 = 2001;
const CMD_MODE_CLICKTHROUGH: u32 = 2002;
const CMD_MODE_EDITMOVE: u32 = 2003;
const CMD_LIVE_STREAM_MODE: u32 = 2004;
const CMD_IMPORT_MC_CLASSIC: u32 = 2010;
const CMD_IMPORT_MC_SLIM: u32 = 2011;
const CMD_IMPORT_CUSTOM_2D: u32 = 2012;
const CMD_CHAR_BUILTIN: u32 = 2013;
const CMD_SCALE_75: u32 = 2020;
const CMD_SCALE_100: u32 = 2021;
const CMD_SCALE_125: u32 = 2022;
const CMD_SCALE_150: u32 = 2023;
const CMD_SCALE_200: u32 = 2024;
const CMD_SPEED_SLOW: u32 = 2030;
const CMD_SPEED_NORMAL: u32 = 2031;
const CMD_SPEED_FAST: u32 = 2032;
const CMD_SENS_LOW: u32 = 2035;
const CMD_SENS_NORMAL: u32 = 2036;
const CMD_SENS_HIGH: u32 = 2037;
const CMD_IDLE_30: u32 = 2040;
const CMD_IDLE_60: u32 = 2041;
const CMD_IDLE_180: u32 = 2042;
const CMD_IDLE_OFF: u32 = 2043;
const CMD_TOGGLE_KB: u32 = 2050;
const CMD_TOGGLE_MOUSE: u32 = 2051;
const CMD_TOGGLE_TOPMOST: u32 = 2052;
const CMD_TOGGLE_STARTUP: u32 = 2053;
const CMD_TOGGLE_VISIBLE: u32 = 2054;
const CMD_RESET_POS: u32 = 2055;
const CMD_SHOW_PERF: u32 = 2056;
const CMD_EXIT: u32 = 2099;

/// Buffer DIB Windows yang dipakai ulang agar 0 alokasi memori per frame.
struct LayeredSurface {
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    width: u32,
    height: u32,
}

impl LayeredSurface {
    fn new(width: u32, height: u32) -> Self {
        unsafe {
            let screen_dc = GetDC(HWND(null_mut()));
            let mem_dc = CreateCompatibleDC(screen_dc);
            ReleaseDC(HWND(null_mut()), screen_dc);

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32), // Top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            };

            let mut bits_ptr: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
                .expect("CreateDIBSection gagal");
            let old_obj = SelectObject(mem_dc, bitmap);

            Self {
                mem_dc,
                bitmap,
                old_obj,
                bits: bits_ptr as *mut u8,
                width,
                height,
            }
        }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height * 4) as usize) }
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.mem_dc, self.old_obj);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.mem_dc);
        }
    }
}

pub struct AppState {
    hwnd: HWND,
    config: AppConfig,
    character: ActiveCharacter,
    animation: AnimationEngine,
    renderer: CompanionRenderer,
    surface: LayeredSurface,
    current_timer_ms: u32,
    is_visible: bool,
    // Pengukur FPS aktual
    frames_in_second: u32,
    last_fps_check: Instant,
    measured_fps: u32,
}

impl AppState {
    pub fn toggle_live_stream_mode(&mut self) {
        self.config.live_stream_mode = !self.config.live_stream_mode;
        self.config.save();
        self.apply_live_stream_window_style();
        self.render_frame();
    }

    pub fn apply_live_stream_window_style(&mut self) {
        unsafe {
            let mut ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;

            if self.config.live_stream_mode {
                // Jendela normal (non-layered, non-toolwindow) -> terbaca 100% oleh TikTok LIVE Studio & OBS
                ex &= !(WS_EX_LAYERED.0
                    | WS_EX_TOOLWINDOW.0
                    | WS_EX_TRANSPARENT.0
                    | WS_EX_NOACTIVATE.0
                    | WS_EX_TOPMOST.0);
                ex |= WS_EX_APPWINDOW.0;
            } else {
                // Kembali ke Desktop Overlay transparan
                ex &= !WS_EX_APPWINDOW.0;
                ex |= WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;

                if self.config.mode == InteractionMode::ClickThrough {
                    ex |= WS_EX_TRANSPARENT.0;
                } else {
                    ex &= !WS_EX_TRANSPARENT.0;
                }

                if self.config.always_on_top {
                    ex |= WS_EX_TOPMOST.0;
                } else {
                    ex &= !WS_EX_TOPMOST.0;
                }
            }

            // Hide -> ubah style -> Show agar TikTok LIVE Studio langsung mendeteksi jendela
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex as isize);

            let z_order = if !self.config.live_stream_mode && self.config.always_on_top {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            let _ = SetWindowPos(
                self.hwnd,
                z_order,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED | SWP_NOACTIVATE,
            );
            if self.is_visible {
                let _ = ShowWindow(self.hwnd, SW_SHOW);
            }
        }
    }

    pub fn create_overlay_window() -> Result<Box<Self>, String> {
        let mut config = AppConfig::load();
        let px_size = ((BASE_CANVAS_SIZE * config.scale).round() as u32).clamp(110, 550);

        unsafe {
            let hmodule = GetModuleHandleW(None).map_err(|e| e.to_string())?;
            let hinstance = HINSTANCE(hmodule.0);
            let class_name = w!("LivingDesktopCompanionWindowClass");

            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(window_proc),
                hInstance: hinstance,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassExW(&wc);

            if !config.has_saved_position {
                config.pos_x = GetSystemMetrics(SM_CXSCREEN) - px_size as i32 - 28;
                config.pos_y = GetSystemMetrics(SM_CYSCREEN) - px_size as i32 - 54;
            }

            let ex_style = if config.live_stream_mode {
                WS_EX_APPWINDOW
            } else {
                let mut s = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
                if config.always_on_top {
                    s |= WS_EX_TOPMOST;
                }
                if config.mode == InteractionMode::ClickThrough {
                    s |= WS_EX_TRANSPARENT;
                }
                s
            };

            let hwnd = CreateWindowExW(
                ex_style,
                class_name,
                w!("Living Desktop Companion"),
                WS_POPUP,
                config.pos_x,
                config.pos_y,
                px_size as i32,
                px_size as i32,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW gagal: {}", e))?;

            let character = ActiveCharacter::load(&config.character);
            let mut state = Box::new(Self {
                hwnd,
                config,
                character,
                animation: AnimationEngine::new(),
                renderer: CompanionRenderer::new(px_size, px_size),
                surface: LayeredSurface::new(px_size, px_size),
                current_timer_ms: 80,
                is_visible: true,
                frames_in_second: 0,
                last_fps_check: Instant::now(),
                measured_fps: 0,
            });

            // Simpan pointer AppState pada GWL_USERDATA
            SetWindowLongPtrW(hwnd, GWL_USERDATA, (&mut *state as *mut AppState) as isize);

            // Pasang Raw Input global + System Tray + Timer adaptif
            register_global_raw_input(hwnd);
            state.add_tray_icon();
            state.clamp_position_to_virtual_screen();
            let _ = ShowWindow(hwnd, SW_SHOW);
            state.render_frame();
            SetTimer(hwnd, TIMER_ID, state.current_timer_ms, None);

            Ok(state)
        }
    }

    fn add_tray_icon(&self) {
        unsafe {
            let mut nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: TRAY_UID,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: WM_TRAYICON,
                hIcon: LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
                ..Default::default()
            };
            let tip = "Living Desktop Companion (Klik Kanan untuk Pengaturan)";
            for (i, unit) in tip.encode_utf16().take(127).enumerate() {
                nid.szTip[i] = unit;
            }
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    fn remove_tray_icon(&self) {
        unsafe {
            let nid = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: TRAY_UID,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn render_frame(&mut self) {
        if !self.is_visible {
            return;
        }

        let (w, h) = self.renderer.size();
        self.renderer.render_into_bgra(
            &self.character,
            &self.animation.pose,
            self.config.mode,
            self.config.live_stream_mode,
            self.surface.as_mut_slice(),
        );

        unsafe {
            if self.config.live_stream_mode {
                let hdc_win = GetDC(self.hwnd);
                if !hdc_win.is_invalid() {
                    let _ = BitBlt(
                        hdc_win,
                        0,
                        0,
                        w as i32,
                        h as i32,
                        self.surface.mem_dc,
                        0,
                        0,
                        SRCCOPY,
                    );
                    ReleaseDC(self.hwnd, hdc_win);
                }
            } else {
                let size = SIZE {
                    cx: w as i32,
                    cy: h as i32,
                };
                let src_pt = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let _ = UpdateLayeredWindow(
                    self.hwnd,
                    HDC(null_mut()),
                    None,
                    Some(&size),
                    self.surface.mem_dc,
                    Some(&src_pt),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                );
            }
        }

        self.frames_in_second += 1;
        if self.last_fps_check.elapsed().as_secs_f32() >= 1.0 {
            self.measured_fps = self.frames_in_second;
            self.frames_in_second = 0;
            self.last_fps_check = Instant::now();
        }
    }

    fn sync_adaptive_timer(&mut self) {
        let desired = self.animation.recommended_interval_ms();
        if desired != self.current_timer_ms {
            self.current_timer_ms = desired;
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_ID);
                SetTimer(self.hwnd, TIMER_ID, desired, None);
            }
        }
    }

    fn apply_mode(&mut self, mode: InteractionMode) {
        self.config.mode = mode;
        if !self.config.live_stream_mode {
            unsafe {
                let mut ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
                if mode == InteractionMode::ClickThrough {
                    ex |= WS_EX_TRANSPARENT.0;
                } else {
                    ex &= !WS_EX_TRANSPARENT.0;
                }
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex as isize);
            }
        }
        self.config.save();
        self.render_frame();
    }

    fn apply_scale(&mut self, scale: f32) {
        self.config.scale = scale.clamp(0.5, 2.5);
        let px = ((BASE_CANVAS_SIZE * self.config.scale).round() as u32).clamp(110, 550);
        self.renderer.resize(px, px);
        self.surface = LayeredSurface::new(px, px);
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND(null_mut()),
                0,
                0,
                px as i32,
                px as i32,
                SWP_NOMOVE | SWP_NOACTIVATE,
            );
        }
        self.clamp_position_to_virtual_screen();
        self.config.save();
        self.render_frame();
    }

    fn apply_always_on_top(&mut self, enabled: bool) {
        self.config.always_on_top = enabled;
        if !self.config.live_stream_mode {
            unsafe {
                let z = if enabled { HWND_TOPMOST } else { HWND_NOTOPMOST };
                let _ = SetWindowPos(
                    self.hwnd,
                    z,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        self.config.save();
    }

    fn clamp_position_to_virtual_screen(&mut self) {
        unsafe {
            let mut rect = RECT::default();
            if GetWindowRect(self.hwnd, &mut rect).is_err() {
                return;
            }
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vr = vx + GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vb = vy + GetSystemMetrics(SM_CYVIRTUALSCREEN);

            let mut nx = rect.left;
            let mut ny = rect.top;
            if nx + w < vx + 40 {
                nx = vx;
            }
            if nx > vr - 40 {
                nx = vr - w;
            }
            if ny + h < vy + 40 {
                ny = vy;
            }
            if ny > vb - 40 {
                ny = vb - h;
            }

            if nx != rect.left || ny != rect.top {
                let _ = SetWindowPos(
                    self.hwnd,
                    HWND(null_mut()),
                    nx,
                    ny,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            self.config.pos_x = nx;
            self.config.pos_y = ny;
            self.config.has_saved_position = true;
        }
    }

    fn show_tray_menu(&mut self) {
        unsafe {
            let menu = CreatePopupMenu().unwrap();
            let char_menu = CreatePopupMenu().unwrap();
            let scale_menu = CreatePopupMenu().unwrap();
            let speed_menu = CreatePopupMenu().unwrap();
            let sens_menu = CreatePopupMenu().unwrap();
            let idle_menu = CreatePopupMenu().unwrap();

            let check = |cond: bool| if cond { MF_STRING | MF_CHECKED } else { MF_STRING };

            // Mode
            let _ = AppendMenuW(
                menu,
                check(self.config.mode == InteractionMode::Interactive),
                CMD_MODE_INTERACTIVE as usize,
                w!("Mode: Interactive"),
            );
            let _ = AppendMenuW(
                menu,
                check(self.config.mode == InteractionMode::ClickThrough),
                CMD_MODE_CLICKTHROUGH as usize,
                w!("Mode: Click-through"),
            );
            let _ = AppendMenuW(
                menu,
                check(self.config.mode == InteractionMode::EditMove),
                CMD_MODE_EDITMOVE as usize,
                w!("Mode: Edit / Move"),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(null()));
            let _ = AppendMenuW(
                menu,
                check(self.config.live_stream_mode),
                CMD_LIVE_STREAM_MODE as usize,
                w!("Live Streaming Mode (Green Screen)"),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(null()));

            // Character Submenu
            let _ = AppendMenuW(
                char_menu,
                check(matches!(self.config.character, CharacterKind::BuiltInCompanion)),
                CMD_CHAR_BUILTIN as usize,
                w!("Built-in Companion"),
            );
            let _ = AppendMenuW(
                char_menu,
                MF_STRING,
                CMD_IMPORT_MC_CLASSIC as usize,
                w!("Import Minecraft Skin PNG (Classic 4px)..."),
            );
            let _ = AppendMenuW(
                char_menu,
                MF_STRING,
                CMD_IMPORT_MC_SLIM as usize,
                w!("Import Minecraft Skin PNG (Slim 3px)..."),
            );
            let _ = AppendMenuW(
                char_menu,
                MF_STRING,
                CMD_IMPORT_CUSTOM_2D as usize,
                w!("Import Custom 2D (Pilih head.png di folder)..."),
            );
            let _ = AppendMenuW(menu, MF_POPUP, char_menu.0 as usize, w!("Character / Import"));

            // Scale Submenu
            let _ = AppendMenuW(scale_menu, check((self.config.scale - 0.75).abs() < 0.05), CMD_SCALE_75 as usize, w!("75%"));
            let _ = AppendMenuW(scale_menu, check((self.config.scale - 1.0).abs() < 0.05), CMD_SCALE_100 as usize, w!("100% (Default)"));
            let _ = AppendMenuW(scale_menu, check((self.config.scale - 1.25).abs() < 0.05), CMD_SCALE_125 as usize, w!("125%"));
            let _ = AppendMenuW(scale_menu, check((self.config.scale - 1.5).abs() < 0.05), CMD_SCALE_150 as usize, w!("150%"));
            let _ = AppendMenuW(scale_menu, check((self.config.scale - 2.0).abs() < 0.05), CMD_SCALE_200 as usize, w!("200%"));
            let _ = AppendMenuW(menu, MF_POPUP, scale_menu.0 as usize, w!("Character Scale"));

            // Speed Submenu
            let _ = AppendMenuW(speed_menu, check(self.config.animation_speed < 0.85), CMD_SPEED_SLOW as usize, w!("Slow (0.7x)"));
            let _ = AppendMenuW(speed_menu, check((self.config.animation_speed - 1.0).abs() < 0.15), CMD_SPEED_NORMAL as usize, w!("Normal (1.0x)"));
            let _ = AppendMenuW(speed_menu, check(self.config.animation_speed > 1.2), CMD_SPEED_FAST as usize, w!("Fast (1.4x)"));
            let _ = AppendMenuW(menu, MF_POPUP, speed_menu.0 as usize, w!("Animation Speed"));

            // Sensitivity Submenu
            let _ = AppendMenuW(sens_menu, check(self.config.mouse_sensitivity < 0.85), CMD_SENS_LOW as usize, w!("Low (0.7x)"));
            let _ = AppendMenuW(sens_menu, check((self.config.mouse_sensitivity - 1.0).abs() < 0.15), CMD_SENS_NORMAL as usize, w!("Normal (1.0x)"));
            let _ = AppendMenuW(sens_menu, check(self.config.mouse_sensitivity > 1.2), CMD_SENS_HIGH as usize, w!("High (1.4x)"));
            let _ = AppendMenuW(menu, MF_POPUP, sens_menu.0 as usize, w!("Input Sensitivity"));

            // Idle Sleep Submenu
            let _ = AppendMenuW(idle_menu, check((self.config.idle_sleep_seconds - 30.0).abs() < 1.0), CMD_IDLE_30 as usize, w!("30 Detik"));
            let _ = AppendMenuW(idle_menu, check((self.config.idle_sleep_seconds - 60.0).abs() < 1.0), CMD_IDLE_60 as usize, w!("60 Detik (Default)"));
            let _ = AppendMenuW(idle_menu, check((self.config.idle_sleep_seconds - 180.0).abs() < 1.0), CMD_IDLE_180 as usize, w!("3 Menit"));
            let _ = AppendMenuW(idle_menu, check(self.config.idle_sleep_seconds <= 0.1), CMD_IDLE_OFF as usize, w!("Nonaktif"));
            let _ = AppendMenuW(menu, MF_POPUP, idle_menu.0 as usize, w!("Idle Sleep Time"));

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(null()));
            let _ = AppendMenuW(menu, check(self.config.enable_keyboard), CMD_TOGGLE_KB as usize, w!("Keyboard Reaction"));
            let _ = AppendMenuW(menu, check(self.config.enable_mouse), CMD_TOGGLE_MOUSE as usize, w!("Mouse Reaction"));
            let _ = AppendMenuW(menu, check(self.config.always_on_top), CMD_TOGGLE_TOPMOST as usize, w!("Always on Top"));
            let _ = AppendMenuW(menu, check(self.config.start_with_windows), CMD_TOGGLE_STARTUP as usize, w!("Start with Windows"));
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                CMD_TOGGLE_VISIBLE as usize,
                if self.is_visible { w!("Hide Companion") } else { w!("Show Companion") },
            );
            let _ = AppendMenuW(menu, MF_STRING, CMD_RESET_POS as usize, w!("Reset Position"));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(null()));
            let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW_PERF as usize, w!("Cek Performa (RAM & FPS Aktual)"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, w!("Exit Application"));

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(self.hwnd);

            let cmd = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                None,
            );
            let _ = DestroyMenu(menu);

            if cmd.as_bool() {
                self.handle_command(cmd.0 as u32);
            }
        }
    }

    fn handle_command(&mut self, cmd: u32) {
        match cmd {
            CMD_MODE_INTERACTIVE => self.apply_mode(InteractionMode::Interactive),
            CMD_MODE_CLICKTHROUGH => self.apply_mode(InteractionMode::ClickThrough),
            CMD_MODE_EDITMOVE => self.apply_mode(InteractionMode::EditMove),
            CMD_LIVE_STREAM_MODE => self.toggle_live_stream_mode(),
            CMD_CHAR_BUILTIN => {
                self.config.character = CharacterKind::BuiltInCompanion;
                self.character = ActiveCharacter::load(&self.config.character);
                self.config.save();
                self.render_frame();
            }
            CMD_IMPORT_MC_CLASSIC | CMD_IMPORT_MC_SLIM => {
                if let Some(path) = open_png_file_dialog(self.hwnd) {
                    let slim = cmd == CMD_IMPORT_MC_SLIM;
                    self.config.character = CharacterKind::MinecraftSkin {
                        path: path.to_string_lossy().into_owned(),
                        slim_arms: slim,
                    };
                    self.character = ActiveCharacter::load(&self.config.character);
                    self.config.save();
                    self.render_frame();
                }
            }
            CMD_IMPORT_CUSTOM_2D => {
                if let Some(file_path) = open_png_file_dialog(self.hwnd) {
                    if let Some(folder) = file_path.parent() {
                        self.config.character = CharacterKind::Custom2DFolder {
                            folder_path: folder.to_string_lossy().into_owned(),
                        };
                        self.character = ActiveCharacter::load(&self.config.character);
                        self.config.save();
                        self.render_frame();
                    }
                }
            }
            CMD_SCALE_75 => self.apply_scale(0.75),
            CMD_SCALE_100 => self.apply_scale(1.0),
            CMD_SCALE_125 => self.apply_scale(1.25),
            CMD_SCALE_150 => self.apply_scale(1.5),
            CMD_SCALE_200 => self.apply_scale(2.0),
            CMD_SPEED_SLOW => {
                self.config.animation_speed = 0.7;
                self.config.save();
            }
            CMD_SPEED_NORMAL => {
                self.config.animation_speed = 1.0;
                self.config.save();
            }
            CMD_SPEED_FAST => {
                self.config.animation_speed = 1.4;
                self.config.save();
            }
            CMD_SENS_LOW => {
                self.config.mouse_sensitivity = 0.7;
                self.config.keyboard_sensitivity = 0.7;
                self.config.save();
            }
            CMD_SENS_NORMAL => {
                self.config.mouse_sensitivity = 1.0;
                self.config.keyboard_sensitivity = 1.0;
                self.config.save();
            }
            CMD_SENS_HIGH => {
                self.config.mouse_sensitivity = 1.4;
                self.config.keyboard_sensitivity = 1.4;
                self.config.save();
            }
            CMD_IDLE_30 => {
                self.config.idle_sleep_seconds = 30.0;
                self.config.save();
            }
            CMD_IDLE_60 => {
                self.config.idle_sleep_seconds = 60.0;
                self.config.save();
            }
            CMD_IDLE_180 => {
                self.config.idle_sleep_seconds = 180.0;
                self.config.save();
            }
            CMD_IDLE_OFF => {
                self.config.idle_sleep_seconds = 0.0;
                self.config.save();
            }
            CMD_TOGGLE_KB => {
                self.config.enable_keyboard = !self.config.enable_keyboard;
                self.config.save();
            }
            CMD_TOGGLE_MOUSE => {
                self.config.enable_mouse = !self.config.enable_mouse;
                self.config.save();
            }
            CMD_TOGGLE_TOPMOST => self.apply_always_on_top(!self.config.always_on_top),
            CMD_TOGGLE_STARTUP => {
                self.config.start_with_windows = !self.config.start_with_windows;
                set_start_with_windows(self.config.start_with_windows);
                self.config.save();
            }
            CMD_TOGGLE_VISIBLE => {
                self.is_visible = !self.is_visible;
                unsafe {
                    let _ = ShowWindow(self.hwnd, if self.is_visible { SW_SHOW } else { SW_HIDE });
                }
                if self.is_visible {
                    self.render_frame();
                }
            }
            CMD_RESET_POS => {
                unsafe {
                    let (w, h) = self.renderer.size();
                    let x = GetSystemMetrics(SM_CXSCREEN) - w as i32 - 28;
                    let y = GetSystemMetrics(SM_CYSCREEN) - h as i32 - 54;
                    let _ = SetWindowPos(
                        self.hwnd,
                        HWND(null_mut()),
                        x,
                        y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
                self.clamp_position_to_virtual_screen();
                self.config.save();
            }
            CMD_SHOW_PERF => self.show_performance_dialog(),
            CMD_EXIT => unsafe {
                let _ = DestroyWindow(self.hwnd);
            },
            _ => {}
        }
    }

    fn show_performance_dialog(&self) {
        let ram_mb = get_process_ram_mb();
        let mode_label = if self.config.live_stream_mode {
            "Live Streaming (Green Screen)"
        } else {
            "Desktop Overlay"
        };
        let text = format!(
            "Mode Tampilan: {}\nState Animasi: {:?}\nFPS Aktual: {} FPS\nTimer Interval: {} ms\nRAM Proses (Working Set): {:.2} MB\n\nFile Config:\n{}",
            mode_label,
            self.animation.state,
            self.measured_fps,
            self.current_timer_ms,
            ram_mb,
            AppConfig::config_path().display()
        );
        let wide_text: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            MessageBoxW(
                HWND(null_mut()),
                PCWSTR(wide_text.as_ptr()),
                w!("Living Desktop Companion — Diagnostik Performa"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }
}

fn get_process_ram_mb() -> f64 {
    unsafe {
        let mut pmc = PROCESS_MEMORY_COUNTERS {
            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb).is_ok() {
            return pmc.WorkingSetSize as f64 / (1024.0 * 1024.0);
        }
    }
    0.0
}

fn open_png_file_dialog(owner: HWND) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 512];
    let filter: Vec<u16> = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();

    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
        ..Default::default()
    };

    unsafe {
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let path_str = String::from_utf16_lossy(&file_buf[..len]);
            return Some(PathBuf::from(path_str));
        }
    }
    None
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWL_USERDATA) as *mut AppState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_INPUT => {
            if let Some(ev) = parse_raw_input(lparam) {
                match ev {
                    GlobalInputEvent::Keyboard {
                        is_down,
                        is_modifier,
                        visual_key,
                    } => {
                        state
                            .animation
                            .on_key_activity(is_down, is_modifier, visual_key, &state.config);
                    }
                    GlobalInputEvent::Mouse {
                        norm_x,
                        norm_y,
                        lmb_change,
                        rmb_change,
                    } => {
                        state.animation.on_mouse_activity(
                            norm_x,
                            norm_y,
                            lmb_change,
                            rmb_change,
                            &state.config,
                        );
                    }
                }
                state.sync_adaptive_timer();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if state.animation.update(&state.config) {
                state.render_frame();
            }
            state.sync_adaptive_timer();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let click_x = (lparam.0 & 0xFFFF) as i16 as f32;
            let click_y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;

            // Klik tombol [● LIVE] di pojok kanan atas
            if !state.config.live_stream_mode
                && state.config.mode != InteractionMode::ClickThrough
                && CompanionRenderer::hit_test_live_button(click_x, click_y, state.renderer.size().0)
            {
                state.toggle_live_stream_mode();
                return LRESULT(0);
            }

            if state.config.live_stream_mode || state.config.mode != InteractionMode::ClickThrough {
                let _ = ReleaseCapture();
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            // Klik kanan langsung pada karakter/jendela Green Screen untuk buka menu
            state.show_tray_menu();
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if state.config.live_stream_mode && !hdc.is_invalid() {
                let (w, h) = state.renderer.size();
                let _ = BitBlt(
                    hdc,
                    0,
                    0,
                    w as i32,
                    h as i32,
                    state.surface.mem_dc,
                    0,
                    0,
                    SRCCOPY,
                );
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ENTERSIZEMOVE => {
            state.animation.set_dragging(true);
            state.sync_adaptive_timer();
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            state.animation.set_dragging(false);
            state.clamp_position_to_virtual_screen();
            state.config.save();
            LRESULT(0)
        }
        WM_TRAYICON => {
            let tray_msg = (lparam.0 & 0xFFFF) as u32;
            if tray_msg == WM_RBUTTONUP {
                state.show_tray_menu();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, TIMER_ID);
            state.remove_tray_icon();
            state.config.save();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}