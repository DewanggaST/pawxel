use crate::logger::{app_data_dir, log_error};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InteractionMode {
    Interactive,
    ClickThrough,
    EditMove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacterKind {
    BuiltInCompanion,
    MinecraftSkin { path: String, slim_arms: bool },
    Custom2DFolder { folder_path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub mode: InteractionMode,
    pub character: CharacterKind,
    pub scale: f32,
    pub pos_x: i32,
    pub pos_y: i32,
    pub has_saved_position: bool,
    pub animation_speed: f32,
    pub mouse_sensitivity: f32,
    pub keyboard_sensitivity: f32,
    pub idle_sleep_seconds: f32, // 0.0 = nonaktif
    pub enable_keyboard: bool,
    pub enable_mouse: bool,
    pub always_on_top: bool,
    pub start_with_windows: bool,
    pub show_diagnostics: bool,
    #[serde(default)]
    pub live_stream_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mode: InteractionMode::Interactive,
            character: CharacterKind::BuiltInCompanion,
            scale: 1.0,
            pos_x: 100,
            pos_y: 100,
            has_saved_position: false,
            animation_speed: 1.0,
            mouse_sensitivity: 1.0,
            keyboard_sensitivity: 1.0,
            idle_sleep_seconds: 60.0,
            enable_keyboard: true,
            enable_mouse: true,
            always_on_top: true,
            start_with_windows: false,
            show_diagnostics: false,
            live_stream_mode: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        app_data_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
                log_error("AppConfig::load", &format!("JSON tidak valid, memakai default: {}", e));
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let dir = app_data_dir();
        if let Err(e) = fs::create_dir_all(&dir) {
            log_error("AppConfig::save", &format!("Gagal membuat folder data: {}", e));
            return;
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(e) = fs::write(Self::config_path(), json) {
                    log_error("AppConfig::save", &format!("Gagal menulis config.json: {}", e));
                }
            }
            Err(e) => log_error("AppConfig::save", &format!("Gagal serialize config: {}", e)),
        }
    }
}