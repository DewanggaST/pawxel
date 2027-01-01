use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let app_dir = base.join("Pawxel");
    let legacy_app_dir = base.join("LivingDesktopCompanion");

    if !app_dir.exists() && legacy_app_dir.exists() {
        legacy_app_dir
    } else {
        app_dir
    }
}

pub fn log_error(context: &str, message: &str) {
    let log_dir = app_data_dir().join("logs");
    if fs::create_dir_all(&log_dir).is_err() {
        return;
    }
    let log_path = log_dir.join("error.log");
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) {
        let _ = writeln!(file, "[unix:{}] ERROR ({}): {}", ts, context, message);
    }
}