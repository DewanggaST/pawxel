use crate::config::AppConfig;
use crate::input::VisualKey;
use std::time::Instant;

// Koordinat tombol Keystrokes pada kanvas 220x220
// POV boneka menghadap kamera (mirrored seperti webcam streamer):
// Space di atas (dekat perut boneka), A-S-D di tengah, W di bawah (menghadap monitor)
pub const KEY_SPACE_POS: (f32, f32) = (62.0, 160.5);
pub const KEY_A_POS: (f32, f32) = (45.0, 173.0);
pub const KEY_S_POS: (f32, f32) = (62.0, 173.0);
pub const KEY_D_POS: (f32, f32) = (79.0, 173.0);
pub const KEY_W_POS: (f32, f32) = (62.0, 186.5);
pub const LEFT_HAND_REST: (f32, f32) = (62.0, 164.0);
pub const MOUSE_CENTER: (f32, f32) = (160.0, 174.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimState {
    Idle,
    Typing,
    MouseMoving,
    TypingAndMouse,
    Blinking,
    Sleeping,
    WakingUp,
    Happy,
    Dragging,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RigPose {
    pub body_y: f32,
    pub body_scale_y: f32,
    pub head_angle_deg: f32,
    pub head_y: f32,
    // Target telapak tangan (ujung lengan), BUKAN posisi bahu!
    pub left_hand_x: f32,
    pub left_hand_y: f32,
    pub right_hand_x: f32,
    pub right_hand_y: f32,
    // Status nyala Keystrokes
    pub key_w: bool,
    pub key_a: bool,
    pub key_s: bool,
    pub key_d: bool,
    pub key_space: bool,
    pub key_any_pulse: f32,
    pub mouse_lmb: bool,
    pub mouse_rmb: bool,
    pub eye_openness: f32,
    pub is_sleeping: bool,
    pub is_happy: bool,
    pub is_dragging: bool,
}

pub struct AnimationEngine {
    pub state: AnimState,
    pub pose: RigPose,

    last_update: Instant,
    last_activity: Instant,
    elapsed: f32,

    // Keystrokes state (ephemeral di RAM saja)
    key_w: bool,
    key_a: bool,
    key_s: bool,
    key_d: bool,
    key_space: bool,
    mouse_lmb: bool,
    mouse_rmb: bool,

    // Target & smoothing tangan kiri (keyboard)
    left_target_x: f32,
    left_target_y: f32,
    left_smooth_x: f32,
    left_smooth_y: f32,
    typing_intensity: f32,
    typing_timer: f32,
    key_pulse: f32,

    // Target & smoothing tangan kanan (mouse)
    mouse_target_x: f32,
    mouse_target_y: f32,
    mouse_smooth_x: f32,
    mouse_smooth_y: f32,
    mouse_active_timer: f32,

    // Blink, Wake, Happy, Dragging
    blink_cooldown: f32,
    blink_progress: f32,
    wake_timer: f32,
    happy_cooldown: f32,
    happy_timer: f32,
    is_dragging: bool,
}

impl AnimationEngine {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            state: AnimState::Idle,
            pose: RigPose {
                body_scale_y: 1.0,
                left_hand_x: LEFT_HAND_REST.0,
                left_hand_y: LEFT_HAND_REST.1,
                right_hand_x: MOUSE_CENTER.0,
                right_hand_y: MOUSE_CENTER.1,
                eye_openness: 1.0,
                ..Default::default()
            },
            last_update: now,
            last_activity: now,
            elapsed: 0.0,
            key_w: false,
            key_a: false,
            key_s: false,
            key_d: false,
            key_space: false,
            mouse_lmb: false,
            mouse_rmb: false,
            left_target_x: LEFT_HAND_REST.0,
            left_target_y: LEFT_HAND_REST.1,
            left_smooth_x: LEFT_HAND_REST.0,
            left_smooth_y: LEFT_HAND_REST.1,
            typing_intensity: 0.0,
            typing_timer: 0.0,
            key_pulse: 0.0,
            mouse_target_x: 0.0,
            mouse_target_y: 0.0,
            mouse_smooth_x: 0.0,
            mouse_smooth_y: 0.0,
            mouse_active_timer: 0.0,
            blink_cooldown: 3.5,
            blink_progress: 0.0,
            wake_timer: 0.0,
            happy_cooldown: 28.0,
            happy_timer: 0.0,
            is_dragging: false,
        }
    }

    pub fn on_key_activity(
        &mut self,
        is_down: bool,
        is_modifier: bool,
        visual_key: VisualKey,
        cfg: &AppConfig,
    ) {
        if !cfg.enable_keyboard {
            return;
        }
        self.register_activity();

        // Update status lampu Keystrokes
        match visual_key {
            VisualKey::W => self.key_w = is_down,
            VisualKey::A => self.key_a = is_down,
            VisualKey::S => self.key_s = is_down,
            VisualKey::D => self.key_d = is_down,
            VisualKey::Space => self.key_space = is_down,
            VisualKey::OtherLeft | VisualKey::OtherCenter | VisualKey::OtherRight => {}
        }

        if is_down {
            let (tx, ty) = match visual_key {
                VisualKey::W => KEY_W_POS,
                VisualKey::A => KEY_A_POS,
                VisualKey::S => KEY_S_POS,
                VisualKey::D => KEY_D_POS,
                VisualKey::Space => KEY_SPACE_POS,
                VisualKey::OtherLeft => (44.0, 170.0),
                VisualKey::OtherCenter => (62.0, 170.0),
                VisualKey::OtherRight => (82.0, 170.0),
            };
            self.left_target_x = tx;
            self.left_target_y = ty;

            let boost = if is_modifier { 0.25 } else { 0.65 } * cfg.keyboard_sensitivity;
            self.typing_intensity = (self.typing_intensity + boost).clamp(0.0, 1.35);
            self.typing_timer = 0.28;
            self.key_pulse = if is_modifier { 0.35 } else { 1.0 };
        }
    }

    pub fn on_mouse_activity(
        &mut self,
        norm_x: f32,
        norm_y: f32,
        lmb_change: Option<bool>,
        rmb_change: Option<bool>,
        cfg: &AppConfig,
    ) {
        if !cfg.enable_mouse {
            return;
        }
        self.register_activity();

        if let Some(down) = lmb_change {
            self.mouse_lmb = down;
        }
        if let Some(down) = rmb_change {
            self.mouse_rmb = down;
        }

        self.mouse_target_x = (norm_x * cfg.mouse_sensitivity).clamp(-1.0, 1.0);
        self.mouse_target_y = (norm_y * cfg.mouse_sensitivity).clamp(-1.0, 1.0);
        self.mouse_active_timer = 0.7;
    }

    pub fn set_dragging(&mut self, dragging: bool) {
        self.is_dragging = dragging;
        if dragging {
            self.register_activity();
        }
    }

    fn register_activity(&mut self) {
        if self.state == AnimState::Sleeping {
            self.wake_timer = 0.65;
        }
        self.last_activity = Instant::now();
    }

    pub fn update(&mut self, cfg: &AppConfig) -> bool {
        let now = Instant::now();
        let raw_dt = (now - self.last_update).as_secs_f32().clamp(0.001, 0.15);
        self.last_update = now;

        let dt = raw_dt * cfg.animation_speed.clamp(0.5, 2.0);
        self.elapsed += dt;

        // 1. Decay & smoothing
        self.typing_timer = (self.typing_timer - raw_dt).max(0.0);
        self.mouse_active_timer = (self.mouse_active_timer - raw_dt).max(0.0);
        self.wake_timer = (self.wake_timer - raw_dt).max(0.0);
        self.key_pulse = (self.key_pulse - dt * 9.0).max(0.0);

        let any_key_held = self.key_w || self.key_a || self.key_s || self.key_d || self.key_space;
        let typing_decay = if self.typing_timer > 0.0 || any_key_held { 1.4 } else { 5.0 };
        self.typing_intensity = (self.typing_intensity - dt * typing_decay).max(0.0);

        // Target tangan kiri: langsung menuju tombol yang sedang ditekan, atau kembali ke posisi istirahat
        let (desired_lx, desired_ly) = if self.key_w {
            KEY_W_POS
        } else if self.key_a {
            KEY_A_POS
        } else if self.key_s {
            KEY_S_POS
        } else if self.key_d {
            KEY_D_POS
        } else if self.key_space {
            KEY_SPACE_POS
        } else if self.typing_timer > 0.0 {
            (self.left_target_x, self.left_target_y)
        } else {
            (LEFT_HAND_REST.0, LEFT_HAND_REST.1 - 7.0) // Sedikit terangkat santai di atas keyboard saat diam
        };

        let left_smooth = 1.0 - (-22.0 * dt).exp();
        self.left_smooth_x += (desired_lx - self.left_smooth_x) * left_smooth;
        self.left_smooth_y += (desired_ly - self.left_smooth_y) * left_smooth;

        // Target tangan kanan: menggeser mouse halus di atas mousepad
        let (target_mx, target_my) = if self.mouse_active_timer > 0.0 || self.mouse_lmb || self.mouse_rmb {
            (self.mouse_target_x, self.mouse_target_y)
        } else {
            (0.0, 0.0)
        };
        let mouse_smooth = 1.0 - (-14.0 * dt).exp();
        self.mouse_smooth_x += (target_mx - self.mouse_smooth_x) * mouse_smooth;
        self.mouse_smooth_y += (target_my - self.mouse_smooth_y) * mouse_smooth;

        // 2. Idle, blink, happy
        let idle_secs = (now - self.last_activity).as_secs_f32();
        let is_sleeping = cfg.idle_sleep_seconds > 1.0
            && idle_secs >= cfg.idle_sleep_seconds
            && !self.is_dragging
            && !any_key_held;

        if !is_sleeping {
            self.blink_cooldown -= raw_dt;
            if self.blink_cooldown <= 0.0 {
                self.blink_progress += raw_dt * 6.5;
                if self.blink_progress >= 1.0 {
                    self.blink_progress = 0.0;
                    self.blink_cooldown = 2.8 + ((self.elapsed * 1.7).sin().abs() * 2.4);
                }
            }

            if self.typing_intensity > 0.4 || self.mouse_active_timer > 0.0 {
                self.happy_cooldown -= raw_dt;
                if self.happy_cooldown <= 0.0 {
                    self.happy_timer = 1.4;
                    self.happy_cooldown = 35.0 + ((self.elapsed * 0.9).cos().abs() * 25.0);
                }
            }
        }
        self.happy_timer = (self.happy_timer - raw_dt).max(0.0);

        // 3. State machine
        let is_typing = self.typing_intensity > 0.05 || any_key_held;
        let is_mouse = self.mouse_active_timer > 0.0
            || self.mouse_lmb
            || self.mouse_rmb
            || self.mouse_smooth_x.abs() > 0.03
            || self.mouse_smooth_y.abs() > 0.03;

        self.state = if self.is_dragging {
            AnimState::Dragging
        } else if is_sleeping {
            AnimState::Sleeping
        } else if self.wake_timer > 0.0 {
            AnimState::WakingUp
        } else if is_typing && is_mouse {
            AnimState::TypingAndMouse
        } else if is_typing {
            AnimState::Typing
        } else if is_mouse {
            AnimState::MouseMoving
        } else if self.happy_timer > 0.0 {
            AnimState::Happy
        } else if self.blink_progress > 0.0 {
            AnimState::Blinking
        } else {
            AnimState::Idle
        };

        // 4. Susun Pose Akhir
        let mut p = RigPose {
            body_scale_y: 1.0,
            eye_openness: 1.0,
            key_w: self.key_w,
            key_a: self.key_a,
            key_s: self.key_s,
            key_d: self.key_d,
            key_space: self.key_space,
            key_any_pulse: self.key_pulse,
            mouse_lmb: self.mouse_lmb,
            mouse_rmb: self.mouse_rmb,
            is_sleeping,
            is_happy: self.happy_timer > 0.0 && !is_sleeping,
            is_dragging: self.is_dragging,
            ..Default::default()
        };

        let breath_speed = if is_sleeping { 1.3 } else { 2.4 };
        let breath = (self.elapsed * breath_speed).sin();
        p.body_y = breath * if is_sleeping { 1.6 } else { 1.0 };
        p.body_scale_y = 1.0 + breath * 0.012;
        p.head_y = p.body_y * 1.1;

        if is_sleeping {
            p.eye_openness = 0.0;
            p.head_angle_deg = 7.5 + breath * 1.2;
            p.head_y += 4.0;
        } else if self.blink_progress > 0.0 {
            p.eye_openness = (self.blink_progress * 2.0 - 1.0).abs();
        }

        if self.wake_timer > 0.0 {
            let wake_bounce = (self.wake_timer * 12.0).sin().abs() * 4.0;
            p.body_y -= wake_bounce;
            p.head_y -= wake_bounce * 1.2;
        }

        if p.is_happy {
            let hop = (self.elapsed * 14.0).sin();
            p.body_y -= hop.abs() * 2.5;
            p.head_angle_deg += hop * 4.5;
        }

        if self.is_dragging {
            let swing = (self.elapsed * 9.0).sin();
            p.head_angle_deg = swing * 8.0;
            // Kedua tangan menggantung/terangkat saat karakter diangkat (bahu tetap nempel badan)
            p.left_hand_x = 46.0 + swing * 7.0;
            p.left_hand_y = 138.0;
            p.right_hand_x = 174.0 + swing * 7.0;
            p.right_hand_y = 138.0;
            self.pose = p;
            return true;
        }

        // Posisi Tangan Kiri: efek tekan ke bawah saat tombol ditekan
        let tap_press = if any_key_held { 2.5 } else { 0.0 } + (self.key_pulse * 3.5);
        p.left_hand_x = self.left_smooth_x;
        p.left_hand_y = self.left_smooth_y + tap_press;

        // Gerakan ritme badan & kepala tetap halus (kecil) saat mengetik
        if self.typing_intensity > 0.02 {
            let tap = self.key_pulse * self.typing_intensity.min(1.0);
            p.body_y += tap * 1.1;
            p.head_y += tap * 1.4;
            p.head_angle_deg += ((p.left_hand_x - LEFT_HAND_REST.0) / 18.0) * 2.5;
        }

        // Posisi Tangan Kanan: menempel persis di atas mouse + turun 2.5px saat klik LMB/RMB
        const MAX_MOUSE_X: f32 = 14.0;
        const MAX_MOUSE_Y: f32 = 8.0;
        let click_press = if self.mouse_lmb || self.mouse_rmb { 2.5 } else { 0.0 };
        p.right_hand_x = MOUSE_CENTER.0 + (self.mouse_smooth_x * MAX_MOUSE_X).clamp(-MAX_MOUSE_X, MAX_MOUSE_X);
        p.right_hand_y = MOUSE_CENTER.1 + (self.mouse_smooth_y * MAX_MOUSE_Y).clamp(-MAX_MOUSE_Y, MAX_MOUSE_Y) + click_press;

        // Kepala sedikit menoleh ke arah mouse
        p.head_angle_deg += self.mouse_smooth_x * 3.0;

        self.pose = p;
        true
    }

    pub fn recommended_interval_ms(&self) -> u32 {
        match self.state {
            AnimState::Typing
            | AnimState::MouseMoving
            | AnimState::TypingAndMouse
            | AnimState::Blinking
            | AnimState::WakingUp
            | AnimState::Happy
            | AnimState::Dragging => 16,
            AnimState::Idle => 80,
            AnimState::Sleeping => 250,
        }
    }
}