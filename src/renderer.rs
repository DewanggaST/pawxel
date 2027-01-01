use crate::animation::{RigPose, KEY_A_POS, KEY_D_POS, KEY_SPACE_POS, KEY_S_POS, KEY_W_POS};
use crate::character::{ActiveCharacter, CachedSpriteRig};
use crate::config::InteractionMode;
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pixmap, PixmapPaint,
    Rect, Stroke, Transform,
};

pub const BASE_CANVAS_SIZE: f32 = 220.0;

pub struct CompanionRenderer {
    pixmap: Pixmap,
    width: u32,
    height: u32,
}

impl CompanionRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(64);
        let h = height.max(64);
        Self {
            pixmap: Pixmap::new(w, h).expect("Gagal membuat buffer canvas"),
            width: w,
            height: h,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(64);
        let h = height.max(64);
        if self.width != w || self.height != h {
            self.width = w;
            self.height = h;
            self.pixmap = Pixmap::new(w, h).expect("Gagal resize buffer canvas");
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn render_into_bgra(
        &mut self,
        character: &ActiveCharacter,
        pose: &RigPose,
        mode: InteractionMode,
        live_stream_mode: bool,
        bgra_out: &mut [u8],
    ) {
        if live_stream_mode {
            // Green Screen solid (#00FF00) untuk Chroma Key TikTok LIVE / OBS
            self.pixmap.fill(Color::from_rgba8(0, 255, 0, 255));
        } else {
            self.pixmap.fill(Color::TRANSPARENT);
        }

        let scale = self.width as f32 / BASE_CANVAS_SIZE;
        let root = Transform::from_scale(scale, scale);

        if !live_stream_mode && mode == InteractionMode::EditMove {
            self.draw_edit_border(root);
        }

        // 1. Gambar badan & kepala
        match character {
            ActiveCharacter::BuiltInCompanion => self.draw_builtin_torso_and_head(pose, root),
            ActiveCharacter::SpriteRig(rig) => self.draw_sprite_torso_and_head(rig, pose, root),
        }

        // 2. Gambar meja + Keystrokes Pad + Mouse
        if !pose.is_dragging {
            self.draw_keystrokes_desk(pose, root);
        }

        // 3. Gambar kedua lengan dengan 2-Bone IK
        match character {
            ActiveCharacter::BuiltInCompanion => self.draw_builtin_arms_ik(pose, root),
            ActiveCharacter::SpriteRig(rig) => self.draw_sprite_arms_ik(rig, pose, root),
        }

        if pose.is_sleeping {
            self.draw_sleep_indicator(root);
        } else if pose.is_happy {
            self.draw_happy_sparkles(root);
        }

        // 4. Tombol khusus [● LIVE] hanya muncul saat Desktop Mode (tidak Click-Through)
        if !live_stream_mode && mode != InteractionMode::ClickThrough {
            self.draw_live_button(root);
        }

        // Konversi premultiplied RGBA -> premultiplied BGRA
        let src = self.pixmap.data();
        let pixel_count = (self.width * self.height) as usize;
        for i in 0..pixel_count {
            let o = i * 4;
            bgra_out[o] = src[o + 2];
            bgra_out[o + 1] = src[o + 1];
            bgra_out[o + 2] = src[o];
            bgra_out[o + 3] = src[o + 3];
        }
    }

    /// Menghitung posisi sendi SIKU agar bahu tetap diam di badan dan telapak tangan mencapai target.
    /// `bend_sign`: +1.0 menekuk siku ke kiri (lengan kiri), -1.0 menekuk siku ke kanan (lengan kanan).
    fn solve_two_bone_ik(
        shoulder: (f32, f32),
        target: (f32, f32),
        l1: f32,
        l2: f32,
        bend_sign: f32,
    ) -> (f32, f32) {
        let dx = target.0 - shoulder.0;
        let dy = target.1 - shoulder.1;
        let min_d = (l1 - l2).abs() + 1.0;
        let max_d = (l1 + l2) - 0.5;
        let d = dx.hypot(dy).clamp(min_d, max_d);

        let base_angle = dy.atan2(dx);
        let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
        let elbow_offset = cos_a.acos();
        let upper_angle = base_angle + bend_sign * elbow_offset;

        (
            shoulder.0 + l1 * upper_angle.cos(),
            shoulder.1 + l1 * upper_angle.sin(),
        )
    }

    fn draw_keystrokes_desk(&mut self, pose: &RigPose, root: Transform) {
        // Permukaan meja
        let mut pb = PathBuilder::new();
        pb.move_to(18.0, 152.0);
        pb.line_to(202.0, 152.0);
        pb.line_to(210.0, 204.0);
        pb.line_to(10.0, 204.0);
        pb.close();
        if let Some(path) = pb.finish() {
            let mut fill = Paint::default();
            fill.set_color_rgba8(15, 23, 42, 235);
            self.pixmap.fill_path(&path, &fill, FillRule::Winding, root, None);

            let mut stroke_p = Paint::default();
            stroke_p.set_color_rgba8(71, 85, 105, 230);
            self.pixmap.stroke_path(
                &path,
                &stroke_p,
                &Stroke { width: 1.8, ..Default::default() },
                root,
                None,
            );
        }

        // --- KEYSTROKES PAD (Sisi Kiri: W, A, S, D, SPACE) ---
        let any_glow = pose.key_any_pulse > 0.25 && !pose.key_w && !pose.key_a && !pose.key_s && !pose.key_d && !pose.key_space;
        self.draw_keycap(KEY_W_POS.0 - 7.0, KEY_W_POS.1 - 5.5, 14.0, 11.0, pose.key_w || any_glow, root);
        self.draw_keycap(KEY_A_POS.0 - 7.0, KEY_A_POS.1 - 5.5, 14.0, 11.0, pose.key_a, root);
        self.draw_keycap(KEY_S_POS.0 - 7.0, KEY_S_POS.1 - 5.5, 14.0, 11.0, pose.key_s, root);
        self.draw_keycap(KEY_D_POS.0 - 7.0, KEY_D_POS.1 - 5.5, 14.0, 11.0, pose.key_d, root);
        self.draw_keycap(KEY_SPACE_POS.0 - 24.0, KEY_SPACE_POS.1 - 4.0, 48.0, 8.0, pose.key_space, root);

        // --- MOUSEPAD & MOUSE (Sisi Kanan: Bergerak + LMB / RMB menyala) ---
        self.fill_rect_outline(
            132.0,
            158.0,
            56.0,
            38.0,
            (30, 41, 59, 255),
            (51, 65, 85, 255),
            root,
        );

        let mx = pose.right_hand_x;
        let my = pose.right_hand_y;
        // Bodi mouse
        self.fill_rect_outline(
            mx - 10.0,
            my - 11.0,
            20.0,
            24.0,
            (203, 213, 225, 255),
            (71, 85, 105, 255),
            root,
        );
        // Tombol LMB (ujung depan kiri mouse, menjauhi badan boneka)
        let lmb_col = if pose.mouse_lmb { (56, 189, 248, 255) } else { (148, 163, 184, 255) };
        self.fill_rect(mx - 8.5, my + 2.5, 7.5, 9.0, lmb_col, root);
        // Tombol RMB (ujung depan kanan mouse, menjauhi badan boneka)
        let rmb_col = if pose.mouse_rmb { (251, 146, 60, 255) } else { (148, 163, 184, 255) };
        self.fill_rect(mx + 1.0, my + 2.5, 7.5, 9.0, rmb_col, root);
    }

    fn draw_keycap(&mut self, x: f32, y: f32, w: f32, h: f32, pressed: bool, root: Transform) {
        let press_y = if pressed { y + 1.5 } else { y };
        let fill = if pressed {
            (56, 189, 248, 255) // Menyala biru terang saat ditekan
        } else {
            (51, 65, 85, 255)
        };
        let border = if pressed {
            (224, 242, 254, 255)
        } else {
            (100, 116, 139, 255)
        };
        self.fill_rect_outline(x, press_y, w, h, fill, border, root);
    }

    fn draw_builtin_torso_and_head(&mut self, pose: &RigPose, root: Transform) {
        let body_tf = Transform::from_translate(0.0, pose.body_y)
            .post_scale(1.0, pose.body_scale_y)
            .post_concat(root);

        // Badan
        self.fill_rect_outline(
            74.0,
            114.0,
            72.0,
            56.0,
            (59, 130, 246, 255),
            (30, 58, 138, 255),
            body_tf,
        );
        let mut pb = PathBuilder::new();
        pb.move_to(96.0, 114.0);
        pb.line_to(110.0, 130.0);
        pb.line_to(124.0, 114.0);
        pb.close();
        if let Some(collar) = pb.finish() {
            let mut p = Paint::default();
            p.set_color_rgba8(219, 234, 254, 255);
            self.pixmap.fill_path(&collar, &p, FillRule::Winding, body_tf, None);
        }

        // Kepala
        let head_tf = Transform::from_translate(-110.0, -108.0)
            .post_rotate(pose.head_angle_deg)
            .post_translate(110.0, 108.0 + pose.head_y)
            .post_concat(root);

        self.draw_triangle((70.0, 58.0), (80.0, 32.0), (94.0, 52.0), (253, 230, 138, 255), (180, 83, 9, 255), head_tf);
        self.draw_triangle((150.0, 58.0), (140.0, 32.0), (126.0, 52.0), (253, 230, 138, 255), (180, 83, 9, 255), head_tf);
        self.fill_rect_outline(66.0, 48.0, 88.0, 70.0, (254, 243, 199, 255), (180, 83, 9, 255), head_tf);

        // Mata
        let eye_h = (13.0 * pose.eye_openness).max(2.2);
        let eye_y = 76.0 + (13.0 - eye_h) * 0.5;
        self.fill_rect(84.0, eye_y, 10.0, eye_h, (30, 41, 59, 255), head_tf);
        self.fill_rect(126.0, eye_y, 10.0, eye_h, (30, 41, 59, 255), head_tf);
        if pose.eye_openness > 0.45 {
            self.fill_rect(87.0, eye_y + 2.0, 3.5, 3.5, (255, 255, 255, 255), head_tf);
            self.fill_rect(129.0, eye_y + 2.0, 3.5, 3.5, (255, 255, 255, 255), head_tf);
        }

        // Pipi
        self.fill_circle(78.0, 95.0, 5.5, (252, 165, 165, 175), head_tf);
        self.fill_circle(142.0, 95.0, 5.5, (252, 165, 165, 175), head_tf);

        // Mulut
        if pose.is_dragging {
            self.fill_circle(110.0, 99.0, 3.8, (120, 53, 15, 255), head_tf);
        } else {
            let mut mb = PathBuilder::new();
            mb.move_to(103.0, 96.0);
            mb.quad_to(110.0, if pose.is_happy { 105.0 } else { 101.0 }, 117.0, 96.0);
            if let Some(mouth) = mb.finish() {
                let mut mp = Paint::default();
                mp.set_color_rgba8(120, 53, 15, 255);
                self.pixmap.stroke_path(
                    &mouth,
                    &mp,
                    &Stroke { width: 2.2, ..Default::default() },
                    head_tf,
                    None,
                );
            }
        }
    }

    fn draw_builtin_arms_ik(&mut self, pose: &RigPose, root: Transform) {
        // Bahu kiri & kanan DIPAKU ke sisi torso (hanya ikut naik-turun napas badan)
        let left_shoulder = (76.0, 124.0 + pose.body_y);
        let left_hand = (pose.left_hand_x, pose.left_hand_y);
        let left_elbow = Self::solve_two_bone_ik(left_shoulder, left_hand, 34.0, 36.0, 1.0);

        let right_shoulder = (144.0, 124.0 + pose.body_y);
        let right_hand = (pose.right_hand_x, pose.right_hand_y);
        let right_elbow = Self::solve_two_bone_ik(right_shoulder, right_hand, 34.0, 36.0, -1.0);

        // Gambar lengan kiri: Bahu -> Siku -> Telapak Tangan
        self.draw_arm_capsule(left_shoulder, left_elbow, 15.0, (59, 130, 246, 255), (30, 58, 138, 255), root);
        self.draw_arm_capsule(left_elbow, left_hand, 13.0, (254, 243, 199, 255), (180, 83, 9, 255), root);
        self.fill_circle(left_hand.0, left_hand.1, 8.5, (254, 243, 199, 255), root);

        // Gambar lengan kanan: Bahu -> Siku -> Telapak Tangan di atas mouse
        self.draw_arm_capsule(right_shoulder, right_elbow, 15.0, (59, 130, 246, 255), (30, 58, 138, 255), root);
        self.draw_arm_capsule(right_elbow, right_hand, 13.0, (254, 243, 199, 255), (180, 83, 9, 255), root);
        self.fill_circle(right_hand.0, right_hand.1, 8.5, (254, 243, 199, 255), root);
    }

    fn draw_sprite_torso_and_head(&mut self, rig: &CachedSpriteRig, pose: &RigPose, root: Transform) {
        let paint = PixmapPaint {
            opacity: 1.0,
            blend_mode: BlendMode::SourceOver,
            quality: if rig.is_pixel_art { FilterQuality::Nearest } else { FilterQuality::Bilinear },
        };

        // Badan
        let bw = rig.body.width() as f32;
        let bh = rig.body.height() as f32;
        let body_scale = 64.0 / bh.max(1.0);
        let body_tf = Transform::from_scale(body_scale, body_scale * pose.body_scale_y)
            .post_translate(110.0 - (bw * body_scale) * 0.5, 110.0 + pose.body_y)
            .post_concat(root);
        self.pixmap.draw_pixmap(0, 0, rig.body.as_ref(), &paint, body_tf, None);

        // Kepala
        let hw = rig.head.width() as f32;
        let hh = rig.head.height() as f32;
        let head_scale = 66.0 / hh.max(1.0);
        let head_tf = Transform::from_scale(head_scale, head_scale)
            .post_translate(-(hw * head_scale) * 0.5, -(hh * head_scale))
            .post_rotate(pose.head_angle_deg)
            .post_translate(110.0, 112.0 + pose.head_y)
            .post_concat(root);
        self.pixmap.draw_pixmap(0, 0, rig.head.as_ref(), &paint, head_tf, None);

        let eyes_tex = if pose.eye_openness < 0.35 {
            rig.eyes_closed.as_ref()
        } else {
            rig.eyes_open.as_ref()
        };
        if let Some(eyes) = eyes_tex {
            self.pixmap.draw_pixmap(0, 0, eyes.as_ref(), &paint, head_tf, None);
        }
    }

    fn draw_sprite_arms_ik(&mut self, rig: &CachedSpriteRig, pose: &RigPose, root: Transform) {
        let paint = PixmapPaint {
            opacity: 1.0,
            blend_mode: BlendMode::SourceOver,
            quality: if rig.is_pixel_art { FilterQuality::Nearest } else { FilterQuality::Bilinear },
        };

        // Bahu tetap menempel di sisi torso Minecraft/2D
        let left_shoulder = (82.0, 118.0 + pose.body_y);
        let left_hand = (pose.left_hand_x, pose.left_hand_y);
        let left_elbow = Self::solve_two_bone_ik(left_shoulder, left_hand, 33.0, 35.0, 1.0);

        let right_shoulder = (138.0, 118.0 + pose.body_y);
        let right_hand = (pose.right_hand_x, pose.right_hand_y);
        let right_elbow = Self::solve_two_bone_ik(right_shoulder, right_hand, 33.0, 35.0, -1.0);

        let arm_thickness = 19.0;
        self.draw_sprite_segment(&rig.left_arm_upper, left_shoulder, left_elbow, arm_thickness, &paint, root);
        self.draw_sprite_segment(&rig.left_arm_lower, left_elbow, left_hand, arm_thickness, &paint, root);

        self.draw_sprite_segment(&rig.right_arm_upper, right_shoulder, right_elbow, arm_thickness, &paint, root);
        self.draw_sprite_segment(&rig.right_arm_lower, right_elbow, right_hand, arm_thickness, &paint, root);
    }

    fn draw_sprite_segment(
        &mut self,
        sprite: &Pixmap,
        p1: (f32, f32),
        p2: (f32, f32),
        target_width: f32,
        paint: &PixmapPaint,
        root: Transform,
    ) {
        let sw = sprite.width() as f32;
        let sh = sprite.height() as f32;
        let dx = p2.0 - p1.0;
        let dy = p2.1 - p1.1;
        let seg_len = dx.hypot(dy).max(4.0);
        let angle_deg = dy.atan2(dx).to_degrees();

        let tf = Transform::from_translate(-sw * 0.5, 0.0)
            .post_scale(target_width / sw.max(1.0), (seg_len + 2.5) / sh.max(1.0))
            .post_rotate(angle_deg - 90.0)
            .post_translate(p1.0, p1.1)
            .post_concat(root);

        self.pixmap.draw_pixmap(0, 0, sprite.as_ref(), paint, tf, None);
    }

    fn draw_arm_capsule(
        &mut self,
        p1: (f32, f32),
        p2: (f32, f32),
        thickness: f32,
        fill_rgba: (u8, u8, u8, u8),
        outline_rgba: (u8, u8, u8, u8),
        root: Transform,
    ) {
        let mut pb = PathBuilder::new();
        pb.move_to(p1.0, p1.1);
        pb.line_to(p2.0, p2.1);
        if let Some(path) = pb.finish() {
            let mut out_paint = Paint::default();
            out_paint.set_color_rgba8(outline_rgba.0, outline_rgba.1, outline_rgba.2, outline_rgba.3);
            let out_stroke = Stroke {
                width: thickness + 3.6,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            self.pixmap.stroke_path(&path, &out_paint, &out_stroke, root, None);

            let mut fill_paint = Paint::default();
            fill_paint.set_color_rgba8(fill_rgba.0, fill_rgba.1, fill_rgba.2, fill_rgba.3);
            let fill_stroke = Stroke {
                width: thickness,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            self.pixmap.stroke_path(&path, &fill_paint, &fill_stroke, root, None);
        }
    }

    fn draw_edit_border(&mut self, root: Transform) {
        if let Some(rect) = Rect::from_xywh(6.0, 6.0, BASE_CANVAS_SIZE - 12.0, BASE_CANVAS_SIZE - 12.0) {
            let path = PathBuilder::from_rect(rect);
            let mut fill_paint = Paint::default();
            fill_paint.set_color_rgba8(56, 189, 248, 28);
            self.pixmap.fill_path(&path, &fill_paint, FillRule::Winding, root, None);

            let mut stroke_paint = Paint::default();
            stroke_paint.set_color_rgba8(56, 189, 248, 200);
            self.pixmap.stroke_path(&path, &stroke_paint, &Stroke { width: 2.5, ..Default::default() }, root, None);
        }
    }
    /// Mengecek apakah koordinat klik mouse mengenai tombol [● LIVE] di pojok kanan atas.
    pub fn hit_test_live_button(click_x: f32, click_y: f32, canvas_width: u32) -> bool {
        let scale = (canvas_width as f32 / BASE_CANVAS_SIZE).max(0.1);
        let bx = click_x / scale;
        let by = click_y / scale;
        bx >= 152.0 && bx <= 212.0 && by >= 5.0 && by <= 31.0
    }

    fn draw_live_button(&mut self, root: Transform) {
        // Kotak tombol merah
        self.fill_rect_outline(
            156.0,
            9.0,
            52.0,
            18.0,
            (220, 38, 38, 230),
            (254, 202, 202, 240),
            root,
        );

        // Titik indikator putih
        self.fill_circle(164.0, 18.0, 3.0, (255, 255, 255, 245), root);

        // Teks vektor "LIVE"
        let mut pb = PathBuilder::new();
        // L
        pb.move_to(172.0, 14.0);
        pb.line_to(172.0, 22.0);
        pb.line_to(177.0, 22.0);
        // I
        pb.move_to(181.0, 14.0);
        pb.line_to(181.0, 22.0);
        // V
        pb.move_to(185.0, 14.0);
        pb.line_to(188.5, 22.0);
        pb.line_to(192.0, 14.0);
        // E
        pb.move_to(201.0, 14.0);
        pb.line_to(196.0, 14.0);
        pb.line_to(196.0, 22.0);
        pb.line_to(201.0, 22.0);
        pb.move_to(196.0, 18.0);
        pb.line_to(200.0, 18.0);

        if let Some(path) = pb.finish() {
            let mut p = Paint::default();
            p.set_color_rgba8(255, 255, 255, 245);
            self.pixmap.stroke_path(
                &path,
                &p,
                &Stroke {
                    width: 1.7,
                    line_cap: LineCap::Round,
                    ..Default::default()
                },
                root,
                None,
            );
        }
    }

    fn draw_sleep_indicator(&mut self, root: Transform) {
        let mut pb = PathBuilder::new();
        pb.move_to(164.0, 42.0);
        pb.line_to(178.0, 42.0);
        pb.line_to(164.0, 56.0);
        pb.line_to(178.0, 56.0);
        if let Some(path) = pb.finish() {
            let mut p = Paint::default();
            p.set_color_rgba8(147, 197, 253, 235);
            self.pixmap.stroke_path(&path, &p, &Stroke { width: 2.6, ..Default::default() }, root, None);
        }
    }

    fn draw_happy_sparkles(&mut self, root: Transform) {
        self.fill_circle(48.0, 54.0, 4.5, (250, 204, 21, 235), root);
        self.fill_circle(172.0, 48.0, 5.5, (250, 204, 21, 235), root);
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgba: (u8, u8, u8, u8), tf: Transform) {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            let path = PathBuilder::from_rect(r);
            let mut p = Paint::default();
            p.set_color_rgba8(rgba.0, rgba.1, rgba.2, rgba.3);
            self.pixmap.fill_path(&path, &p, FillRule::Winding, tf, None);
        }
    }

    fn fill_rect_outline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill_rgba: (u8, u8, u8, u8),
        stroke_rgba: (u8, u8, u8, u8),
        tf: Transform,
    ) {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            let path = PathBuilder::from_rect(r);
            let mut p = Paint::default();
            p.set_color_rgba8(fill_rgba.0, fill_rgba.1, fill_rgba.2, fill_rgba.3);
            self.pixmap.fill_path(&path, &p, FillRule::Winding, tf, None);

            let mut sp = Paint::default();
            sp.set_color_rgba8(stroke_rgba.0, stroke_rgba.1, stroke_rgba.2, stroke_rgba.3);
            self.pixmap.stroke_path(&path, &sp, &Stroke { width: 2.0, ..Default::default() }, tf, None);
        }
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, rgba: (u8, u8, u8, u8), tf: Transform) {
        if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
            let mut p = Paint::default();
            p.set_color_rgba8(rgba.0, rgba.1, rgba.2, rgba.3);
            self.pixmap.fill_path(&path, &p, FillRule::Winding, tf, None);
        }
    }

    fn draw_triangle(
        &mut self,
        a: (f32, f32),
        b: (f32, f32),
        c: (f32, f32),
        fill_rgba: (u8, u8, u8, u8),
        stroke_rgba: (u8, u8, u8, u8),
        tf: Transform,
    ) {
        let mut pb = PathBuilder::new();
        pb.move_to(a.0, a.1);
        pb.line_to(b.0, b.1);
        pb.line_to(c.0, c.1);
        pb.close();
        if let Some(path) = pb.finish() {
            let mut p = Paint::default();
            p.set_color_rgba8(fill_rgba.0, fill_rgba.1, fill_rgba.2, fill_rgba.3);
            self.pixmap.fill_path(&path, &p, FillRule::Winding, tf, None);

            let mut sp = Paint::default();
            sp.set_color_rgba8(stroke_rgba.0, stroke_rgba.1, stroke_rgba.2, stroke_rgba.3);
            self.pixmap.stroke_path(&path, &sp, &Stroke { width: 2.0, ..Default::default() }, tf, None);
        }
    }
}