use crate::logger::log_error;
use windows::core::w;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_SZ,
};

const RUN_SUBKEY: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APP_VALUE_NAME: windows::core::PCWSTR = w!("LivingDesktopCompanion");

pub fn set_start_with_windows(enabled: bool) {
    unsafe {
        let mut hkey = HKEY::default();
        let status = RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_SET_VALUE, &mut hkey);
        if status.is_err() {
            log_error("startup::set", &format!("RegOpenKeyExW gagal: {:?}", status));
            return;
        }

        if enabled {
            if let Ok(exe_path) = std::env::current_exe() {
                let quoted = format!("\"{}\"", exe_path.display());
                let utf16: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(
                    utf16.as_ptr() as *const u8,
                    utf16.len() * std::mem::size_of::<u16>(),
                );
                let res = RegSetValueExW(hkey, APP_VALUE_NAME, 0, REG_SZ, Some(bytes));
                if res.is_err() {
                    log_error("startup::set", &format!("RegSetValueExW gagal: {:?}", res));
                }
            }
        } else {
            let _ = RegDeleteValueW(hkey, APP_VALUE_NAME);
        }

        let _ = RegCloseKey(hkey);
    }
}