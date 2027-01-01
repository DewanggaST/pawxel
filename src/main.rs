#![windows_subsystem = "windows"]

mod animation;
mod character;
mod config;
mod input;
mod logger;
mod overlay;
mod renderer;
mod startup;

use crate::logger::log_error;
use crate::overlay::AppState;
use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MessageBoxW, TranslateMessage, MB_ICONINFORMATION, MB_OK, MSG,
};

fn main() {
    unsafe {
        // 1. Aktifkan Per-Monitor DPI v2 (tajam di scaling 100%, 125%, 150%, multi-monitor)
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // 2. Proteksi Single Instance
        let _mutex = CreateMutexW(None, true, w!("Global\\LivingDesktopCompanion_Rust_Mutex"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            MessageBoxW(
                None,
                w!("Living Desktop Companion sudah berjalan di System Tray."),
                w!("Living Desktop Companion"),
                MB_OK | MB_ICONINFORMATION,
            );
            return;
        }
    }

    // 3. Buat Transparent Overlay Window + Global Raw Input + Tray
    let _app_state = match AppState::create_overlay_window() {
        Ok(state) => state,
        Err(e) => {
            log_error("main::startup", &e);
            return;
        }
    };

    // 4. Event-Driven Message Loop (0% CPU saat menunggu pesan Windows)
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}