use crate::logger::log_error;
use std::cell::RefCell;
use std::mem::size_of;
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, RI_KEY_BREAK, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

struct RelativeMouseState {
    virt_x: f32,
    virt_y: f32,
    last_time: Instant,
}

thread_local! {
    static REL_MOUSE: RefCell<RelativeMouseState> = RefCell::new(RelativeMouseState {
        virt_x: 0.0,
        virt_y: 0.0,
        last_time: Instant::now(),
    });
}

// Konstanta standar Win32 untuk klik mouse Raw Input
const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
const RI_MOUSE_LEFT_BUTTON_UP: u16 = 0x0002;
const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;
const RI_MOUSE_RIGHT_BUTTON_UP: u16 = 0x0008;

/// Pemetaan zona visual untuk animasi Keystrokes (tanpa menyimpan atau mencatat teks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualKey {
    W,
    A,
    S,
    D,
    Space,
    OtherLeft,
    OtherCenter,
    OtherRight,
}

pub enum GlobalInputEvent {
    Keyboard {
        is_down: bool,
        is_modifier: bool,
        visual_key: VisualKey,
    },
    Mouse {
        norm_x: f32,
        norm_y: f32,
        lmb_change: Option<bool>,
        rmb_change: Option<bool>,
    },
}

pub fn register_global_raw_input(hwnd: HWND) {
    let devices = [
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
    ];

    unsafe {
        if let Err(e) = RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32) {
            log_error(
                "input::register_global_raw_input",
                &format!("Gagal registrasi Raw Input: {}", e),
            );
        }
    }
}

pub fn parse_raw_input(lparam: LPARAM) -> Option<GlobalInputEvent> {
    let mut buffer = [0u8; 64];
    let mut size = buffer.len() as u32;

    unsafe {
        let res = GetRawInputData(
            HRAWINPUT(lparam.0 as _),
            RID_INPUT,
            Some(buffer.as_mut_ptr() as _),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if res == u32::MAX || (res as usize) < size_of::<RAWINPUTHEADER>() {
            return None;
        }

        let raw = &*(buffer.as_ptr() as *const RAWINPUT);

        if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
            let kb = raw.data.keyboard;
            let is_down = (kb.Flags & (RI_KEY_BREAK as u16)) == 0;
            let is_modifier = is_modifier_vk(kb.VKey);
            let visual_key = map_visual_key(kb.VKey);
            return Some(GlobalInputEvent::Keyboard {
                is_down,
                is_modifier,
                visual_key,
            });
        }

        if raw.header.dwType == RIM_TYPEMOUSE.0 {
            let mouse = raw.data.mouse;

            // Low 16-bit dari ulButtons adalah usButtonFlags pada Windows little-endian
            let btn_flags = (mouse.Anonymous.ulButtons & 0xFFFF) as u16;
            let lmb_change = if (btn_flags & RI_MOUSE_LEFT_BUTTON_DOWN) != 0 {
                Some(true)
            } else if (btn_flags & RI_MOUSE_LEFT_BUTTON_UP) != 0 {
                Some(false)
            } else {
                None
            };
            let rmb_change = if (btn_flags & RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                Some(true)
            } else if (btn_flags & RI_MOUSE_RIGHT_BUTTON_UP) != 0 {
                Some(false)
            } else {
                None
            };

            let dx = mouse.lLastX;
            let dy = mouse.lLastY;

            // Jika angka delta sangat besar, itu input absolut (pen tablet/touchscreen) -> pakai GetCursorPos.
            // Untuk mouse normal & game Fullscreen (kursor dikunci), pakai delta relatif lLastX/lLastY.
            let (norm_x, norm_y) = if dx.abs() > 2000 || dy.abs() > 2000 {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt).is_ok() {
                    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN) as f32;
                    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN) as f32;
                    let vw = (GetSystemMetrics(SM_CXVIRTUALSCREEN) as f32).max(1.0);
                    let vh = (GetSystemMetrics(SM_CYVIRTUALSCREEN) as f32).max(1.0);
                    (
                        (((pt.x as f32 - vx) / vw) * 2.0 - 1.0).clamp(-1.0, 1.0),
                        (((pt.y as f32 - vy) / vh) * 2.0 - 1.0).clamp(-1.0, 1.0),
                    )
                } else {
                    (0.0, 0.0)
                }
            } else {
                REL_MOUSE.with(|cell| {
                    let mut st = cell.borrow_mut();
                    let now = Instant::now();
                    let dt = now.duration_since(st.last_time).as_secs_f32().clamp(0.0, 1.0);
                    st.last_time = now;

                    // Perlahan kembali ke tengah mousepad saat berhenti geser (seperti angkat mouse)
                    let decay = (-dt * 2.5).exp();
                    st.virt_x *= decay;
                    st.virt_y *= decay;

                    if dx != 0 || dy != 0 {
                        st.virt_x = (st.virt_x + dx as f32 / 220.0).clamp(-1.0, 1.0);
                        st.virt_y = (st.virt_y + dy as f32 / 180.0).clamp(-1.0, 1.0);
                    }

                    (st.virt_x, st.virt_y)
                })
            };

            return Some(GlobalInputEvent::Mouse {
                norm_x,
                norm_y,
                lmb_change,
                rmb_change,
            });
        }
    }
    None
}

fn map_visual_key(vk: u16) -> VisualKey {
    match vk {
        0x57 => VisualKey::W,     // W
        0x41 => VisualKey::A,     // A
        0x53 => VisualKey::S,     // S
        0x44 => VisualKey::D,     // D
        0x20 => VisualKey::Space, // Spacebar
        // Tombol lain dipetakan kasar ke zona kiri/tengah/kanan keyboard agar tangan ikut mengetuk
        0x51 | 0x5A | 0x58 | 0x09 | 0x10 | 0xA0 | 0x11 | 0xA2 => VisualKey::OtherLeft,
        0x45 | 0x52 | 0x54 | 0x46 | 0x47 | 0x43 | 0x56 | 0x42 => VisualKey::OtherCenter,
        _ => VisualKey::OtherRight,
    }
}

fn is_modifier_vk(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0x5B..=0x5C | 0xA0..=0xA5)
}