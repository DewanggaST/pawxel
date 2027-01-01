use crate::config::CharacterKind;
use crate::logger::log_error;
use image::RgbaImage;
use std::path::Path;
use tiny_skia::Pixmap;

pub struct CachedSpriteRig {
    pub head: Pixmap,
    pub body: Pixmap,
    pub left_arm_upper: Pixmap,
    pub left_arm_lower: Pixmap,
    pub right_arm_upper: Pixmap,
    pub right_arm_lower: Pixmap,
    pub eyes_open: Option<Pixmap>,
    pub eyes_closed: Option<Pixmap>,
    pub is_pixel_art: bool,
}

pub enum ActiveCharacter {
    BuiltInCompanion,
    SpriteRig(CachedSpriteRig),
}

impl ActiveCharacter {
    pub fn load(kind: &CharacterKind) -> Self {
        match kind {
            CharacterKind::BuiltInCompanion => Self::BuiltInCompanion,
            CharacterKind::MinecraftSkin { path, slim_arms } => {
                match slice_minecraft_skin(Path::new(path), *slim_arms) {
                    Ok(rig) => Self::SpriteRig(rig),
                    Err(e) => {
                        log_error("ActiveCharacter::MinecraftSkin", &e);
                        Self::BuiltInCompanion
                    }
                }
            }
            CharacterKind::Custom2DFolder { folder_path } => {
                match load_custom_2d_folder(Path::new(folder_path)) {
                    Ok(rig) => Self::SpriteRig(rig),
                    Err(e) => {
                        log_error("ActiveCharacter::Custom2DFolder", &e);
                        Self::BuiltInCompanion
                    }
                }
            }
        }
    }
}

fn slice_minecraft_skin(path: &Path, slim_arms: bool) -> Result<CachedSpriteRig, String> {
    let img = image::open(path)
        .map_err(|e| format!("Gagal membuka PNG skin Minecraft '{}': {}", path.display(), e))?
        .to_rgba8();

    let (w, h) = img.dimensions();
    if w != 64 || (h != 64 && h != 32) {
        return Err(format!(
            "Resolusi skin Minecraft harus 64x64 atau 64x32 (ditemukan {}x{}).",
            w, h
        ));
    }

    let is_modern_64 = h == 64;
    let arm_w = if slim_arms && is_modern_64 { 3 } else { 4 };

    // 1. Kepala + Topi/Rambut
    let mut head_rgba = crop_region(&img, 8, 8, 8, 8);
    composite_over(&mut head_rgba, &crop_region(&img, 40, 8, 8, 8));

    // 2. Badan + Jaket
    let mut body_rgba = crop_region(&img, 20, 20, 8, 12);
    if is_modern_64 {
        composite_over(&mut body_rgba, &crop_region(&img, 20, 36, 8, 12));
    }

    // 3. Lengan Kanan & Kiri (masing-masing 12px tinggi -> dibelah 6px atas + 6px bawah untuk sendi siku)
    let mut right_arm_rgba = crop_region(&img, 44, 20, arm_w, 12);
    if is_modern_64 {
        composite_over(&mut right_arm_rgba, &crop_region(&img, 44, 36, arm_w, 12));
    }

    let left_arm_rgba = if is_modern_64 {
        let mut arm = crop_region(&img, 36, 52, arm_w, 12);
        composite_over(&mut arm, &crop_region(&img, 52, 52, arm_w, 12));
        arm
    } else {
        image::imageops::flip_horizontal(&right_arm_rgba)
    };

    let (la_up, la_lo) = split_arm_two_segments(&left_arm_rgba);
    let (ra_up, ra_lo) = split_arm_two_segments(&right_arm_rgba);

    Ok(CachedSpriteRig {
        head: rgba_to_premultiplied_pixmap(&head_rgba, 8)?,
        body: rgba_to_premultiplied_pixmap(&body_rgba, 6)?,
        left_arm_upper: rgba_to_premultiplied_pixmap(&la_up, 6)?,
        left_arm_lower: rgba_to_premultiplied_pixmap(&la_lo, 6)?,
        right_arm_upper: rgba_to_premultiplied_pixmap(&ra_up, 6)?,
        right_arm_lower: rgba_to_premultiplied_pixmap(&ra_lo, 6)?,
        eyes_open: None,
        eyes_closed: None,
        is_pixel_art: true,
    })
}

fn load_custom_2d_folder(folder: &Path) -> Result<CachedSpriteRig, String> {
    let load_rgba = |filename: &str| -> Result<RgbaImage, String> {
        let full = folder.join(filename);
        Ok(image::open(&full)
            .map_err(|e| format!("Gagal memuat '{}': {}", full.display(), e))?
            .to_rgba8())
    };

    let load_optional = |filename: &str| -> Option<Pixmap> {
        let full = folder.join(filename);
        let rgba = image::open(full).ok()?.to_rgba8();
        rgba_to_premultiplied_pixmap(&rgba, 1).ok()
    };

    let head_rgba = load_rgba("head.png")?;
    let body_rgba = load_rgba("body.png")?;
    let (la_up, la_lo) = split_arm_two_segments(&load_rgba("left_arm.png")?);
    let (ra_up, ra_lo) = split_arm_two_segments(&load_rgba("right_arm.png")?);

    Ok(CachedSpriteRig {
        head: rgba_to_premultiplied_pixmap(&head_rgba, 1)?,
        body: rgba_to_premultiplied_pixmap(&body_rgba, 1)?,
        left_arm_upper: rgba_to_premultiplied_pixmap(&la_up, 1)?,
        left_arm_lower: rgba_to_premultiplied_pixmap(&la_lo, 1)?,
        right_arm_upper: rgba_to_premultiplied_pixmap(&ra_up, 1)?,
        right_arm_lower: rgba_to_premultiplied_pixmap(&ra_lo, 1)?,
        eyes_open: load_optional("eyes_open.png"),
        eyes_closed: load_optional("eyes_closed.png"),
        is_pixel_art: false,
    })
}

fn split_arm_two_segments(arm: &RgbaImage) -> (RgbaImage, RgbaImage) {
    let (w, h) = arm.dimensions();
    let half = (h / 2).max(1);
    let upper = crop_region(arm, 0, 0, w, half);
    let lower = crop_region(arm, 0, half, w, (h - half).max(1));
    (upper, lower)
}

fn crop_region(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> RgbaImage {
    let mut out = RgbaImage::new(w, h);
    for dy in 0..h {
        for dx in 0..w {
            out.put_pixel(dx, dy, *img.get_pixel(x + dx, y + dy));
        }
    }
    out
}

fn composite_over(dst: &mut RgbaImage, src: &RgbaImage) {
    let (w, h) = dst.dimensions();
    for y in 0..h {
        for x in 0..w {
            let s = src.get_pixel(x, y).0;
            let sa = s[3] as f32 / 255.0;
            if sa <= 0.001 {
                continue;
            }
            let d = dst.get_pixel(x, y).0;
            let da = d[3] as f32 / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.001 {
                continue;
            }
            let blend = |sc: u8, dc: u8| -> u8 {
                let val = ((sc as f32 * sa) + (dc as f32 * da * (1.0 - sa))) / out_a;
                val.clamp(0.0, 255.0) as u8
            };
            dst.put_pixel(
                x,
                y,
                image::Rgba([
                    blend(s[0], d[0]),
                    blend(s[1], d[1]),
                    blend(s[2], d[2]),
                    (out_a * 255.0).clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
}

fn rgba_to_premultiplied_pixmap(img: &RgbaImage, int_scale: u32) -> Result<Pixmap, String> {
    let (w, h) = img.dimensions();
    let sw = w * int_scale;
    let sh = h * int_scale;
    let mut pixmap = Pixmap::new(sw, sh).ok_or("Gagal mengalokasikan Pixmap karakter")?;
    let data = pixmap.data_mut();

    for y in 0..sh {
        let sy = y / int_scale;
        for x in 0..sw {
            let sx = x / int_scale;
            let [r, g, b, a] = img.get_pixel(sx, sy).0;
            let idx = ((y * sw + x) * 4) as usize;
            let a16 = a as u16;
            data[idx] = ((r as u16 * a16 + 127) / 255) as u8;
            data[idx + 1] = ((g as u16 * a16 + 127) / 255) as u8;
            data[idx + 2] = ((b as u16 * a16 + 127) / 255) as u8;
            data[idx + 3] = a;
        }
    }
    Ok(pixmap)
}