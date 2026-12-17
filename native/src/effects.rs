use image::RgbaImage;
use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, ImageFormat};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Effect {
    Brightness {
        amount: i16,
    },
    BrightnessScale {
        amount: i8,
    },
    ChannelShift {
        red: i16,
        green: i16,
        blue: i16,
    },
    PixelSlice {
        amount: u8,
        seed: u64,
    },
    PixelSort {
        threshold: u8,
        descending: bool,
        vertical: bool,
    },
    BitSort {
        horizontal_interval: u8,
        vertical_interval: u8,
        distortion: u8,
    },
    VerticalPixelGlitch {
        threshold: u8,
    },
    PixelSortV1 {
        threshold: u8,
        length: u8,
        seed: u64,
    },
    HorizontalPixelSort {
        interval: u8,
        seed: u64,
    },
    OffsetPixelSort {
        brightness: u8,
        distortion: u8,
        scanlines: bool,
        seed: u64,
    },
    FractalPixelDisperse {
        amount: u8,
        seed: u64,
    },
    DataAsSound {
        blend: u8,
        seed: u64,
    },
    RgbShiftFilter {
        mode: u8,
        amount: u8,
    },
    ChromaticAberration {
        amount: u8,
    },
    BlockDisplacement {
        block_size: u8,
        amount: u8,
        seed: u64,
    },
    ScanlineInterference {
        intensity: u8,
        spacing: u8,
        phase: u8,
    },
    WaveWarp {
        amplitude: u8,
        wavelength: u16,
        phase: u8,
    },
    VhsArtifacts {
        tracking: u8,
        jitter: u8,
        chroma_bleed: u8,
        dropout: u8,
        seed: u64,
    },
    PaletteDither {
        colors: u8,
        mode: u8,
    },
    BitplaneShift {
        plane: u8,
        offset: i8,
        channels: u8,
    },
    JpegArtifacts {
        quality: u8,
    },
    RasterDatabend {
        amount: u8,
        seed: u64,
    },
    FeedbackEcho {
        offset_x: i16,
        offset_y: i16,
        opacity: u8,
    },
    FrameEcho {
        shift_x: i16,
        shift_y: i16,
        opacity: u8,
    },
}

impl Effect {
    pub fn reroll_seed(&mut self, seed: u64) {
        match self {
            Self::PixelSlice { seed: value, .. }
            | Self::PixelSortV1 { seed: value, .. }
            | Self::HorizontalPixelSort { seed: value, .. }
            | Self::OffsetPixelSort { seed: value, .. }
            | Self::FractalPixelDisperse { seed: value, .. }
            | Self::DataAsSound { seed: value, .. } => *value = seed,
            Self::BlockDisplacement { seed: value, .. } => *value = seed,
            Self::VhsArtifacts { seed: value, .. } | Self::RasterDatabend { seed: value, .. } => {
                *value = seed
            }
            _ => {}
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Brightness { .. } => "Brightness",
            Self::BrightnessScale { .. } => "[Filter] Brightness",
            Self::ChannelShift { .. } => "RGB shift",
            Self::PixelSlice { .. } => "Pixel slice",
            Self::PixelSort { .. } => "Pixel sort",
            Self::BitSort { .. } => "Bit sort",
            Self::VerticalPixelGlitch { .. } => "Vertical glitch sort",
            Self::PixelSortV1 { .. } => "Pixel sort V1",
            Self::HorizontalPixelSort { .. } => "Horizontal pixel sort",
            Self::OffsetPixelSort { .. } => "Offset pixel sort",
            Self::FractalPixelDisperse { .. } => "Fractal pixel disperse",
            Self::DataAsSound { .. } => "Data as sound",
            Self::RgbShiftFilter { .. } => "RGB shift filter",
            Self::ChromaticAberration { .. } => "Chromatic aberration",
            Self::BlockDisplacement { .. } => "Block displacement",
            Self::ScanlineInterference { .. } => "Scanline interference",
            Self::WaveWarp { .. } => "Wave / ripple",
            Self::VhsArtifacts { .. } => "VHS artifacts",
            Self::PaletteDither { .. } => "Palette & dithering",
            Self::BitplaneShift { .. } => "Bitplane shift",
            Self::JpegArtifacts { .. } => "JPEG artifacts",
            Self::RasterDatabend { .. } => "Raster databend",
            Self::FeedbackEcho { .. } => "Feedback echo",
            Self::FrameEcho { .. } => "Frame echo",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Recipe {
    pub effects: Vec<EffectStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub points: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectStep {
    pub effect: Effect,
    #[serde(default = "one_iteration")]
    pub iterations: u16,
    #[serde(default)]
    pub selection: Option<Region>,
    #[serde(default)]
    pub content_mask: ContentMask,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum ContentMask {
    #[default]
    None,
    Highlights,
    Shadows,
    Edges,
}
fn one_iteration() -> u16 {
    1
}
impl From<Effect> for EffectStep {
    fn from(effect: Effect) -> Self {
        Self {
            effect,
            iterations: 1,
            selection: None,
            content_mask: ContentMask::None,
        }
    }
}
impl EffectStep {
    pub fn new(effect: Effect) -> Self {
        effect.into()
    }
}

impl Recipe {
    pub fn apply(&self, input: &RgbaImage) -> RgbaImage {
        self.apply_with_previous(input, None)
    }

    pub fn apply_with_previous(
        &self,
        input: &RgbaImage,
        previous: Option<&RgbaImage>,
    ) -> RgbaImage {
        self.effects.iter().fold(input.clone(), |image, step| {
            let before = image.clone();
            let mut result = image;
            for iteration in 0..step.iterations.clamp(1, 10_000) {
                let mut effect = step.effect.clone();
                let seed = 0x9e3779b97f4a7c15_u64.wrapping_add(iteration as u64);
                let base_seed = match &step.effect {
                    Effect::PixelSlice { seed, .. }
                    | Effect::PixelSortV1 { seed, .. }
                    | Effect::HorizontalPixelSort { seed, .. }
                    | Effect::OffsetPixelSort { seed, .. }
                    | Effect::FractalPixelDisperse { seed, .. }
                    | Effect::DataAsSound { seed, .. } => *seed,
                    Effect::BlockDisplacement { seed, .. }
                    | Effect::VhsArtifacts { seed, .. }
                    | Effect::RasterDatabend { seed, .. } => *seed,
                    _ => 0,
                };
                effect.reroll_seed(base_seed.wrapping_add(seed));
                result = if let Effect::FrameEcho {
                    shift_x,
                    shift_y,
                    opacity,
                } = &effect
                {
                    let echoed = previous.map_or(result.clone(), |previous| {
                        blend_shifted(&result, previous, *shift_x, *shift_y, *opacity)
                    });
                    if let Some(region) = &step.selection {
                        apply_region_to_processed(&result, &echoed, region)
                    } else {
                        echoed
                    }
                } else if let Some(region) = &step.selection {
                    apply_selected(&result, &effect, region)
                } else {
                    apply_effect(&result, &effect)
                };
            }
            apply_content_mask(&before, &result, step.content_mask)
        })
    }
}

fn apply_selected(input: &RgbaImage, effect: &Effect, region: &Region) -> RgbaImage {
    let (w, h) = input.dimensions();
    let x = region.x.min(w);
    let y = region.y.min(h);
    let rw = region.width.min(w - x);
    let rh = region.height.min(h - y);
    if rw == 0 || rh == 0 {
        return input.clone();
    }
    let crop = image::imageops::crop_imm(input, x, y, rw, rh).to_image();
    let processed = apply_effect(&crop, effect);
    let mut out = input.clone();
    for (px, py, p) in processed.enumerate_pixels() {
        let gx = x + px;
        let gy = y + py;
        if region.points.len() < 3 || point_in_polygon(gx, gy, &region.points) {
            out.put_pixel(gx, gy, *p);
        }
    }
    out
}

fn apply_region_to_processed(
    input: &RgbaImage,
    processed: &RgbaImage,
    region: &Region,
) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    for y in region.y.min(h)..region.y.saturating_add(region.height).min(h) {
        for x in region.x.min(w)..region.x.saturating_add(region.width).min(w) {
            if region.points.len() < 3 || point_in_polygon(x, y, &region.points) {
                out.put_pixel(x, y, *processed.get_pixel(x, y));
            }
        }
    }
    out
}

fn point_in_polygon(x: u32, y: u32, points: &[(u32, u32)]) -> bool {
    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (xi, yi) = (points[i].0 as f64, points[i].1 as f64);
        let (xj, yj) = (points[j].0 as f64, points[j].1 as f64);
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside
        }
        j = i;
    }
    inside
}

fn apply_content_mask(original: &RgbaImage, processed: &RgbaImage, mask: ContentMask) -> RgbaImage {
    if mask == ContentMask::None {
        return processed.clone();
    }
    let (w, h) = original.dimensions();
    let mut out = original.clone();
    for y in 0..h {
        for x in 0..w {
            let lum = luminance(original.get_pixel(x, y)) as i32;
            let weight = match mask {
                ContentMask::None => 255,
                ContentMask::Highlights => ((lum - 96).clamp(0, 128) * 2) as u8,
                ContentMask::Shadows => ((160 - lum).clamp(0, 128) * 2) as u8,
                ContentMask::Edges => {
                    let l = luminance(original.get_pixel(x.saturating_sub(1), y)) as i32;
                    let r =
                        luminance(original.get_pixel((x + 1).min(w.saturating_sub(1)), y)) as i32;
                    let t = luminance(original.get_pixel(x, y.saturating_sub(1))) as i32;
                    let b =
                        luminance(original.get_pixel(x, (y + 1).min(h.saturating_sub(1)))) as i32;
                    ((l - r).abs().saturating_add((t - b).abs()).clamp(0, 255)) as u8
                }
            };
            let src = processed.get_pixel(x, y);
            let dst = out.get_pixel_mut(x, y);
            for c in 0..3 {
                dst[c] = ((src[c] as u16 * weight as u16 + dst[c] as u16 * (255 - weight as u16))
                    / 255) as u8;
            }
        }
    }
    out
}

fn blend_shifted(
    base: &RgbaImage,
    overlay: &RgbaImage,
    dx: i16,
    dy: i16,
    opacity: u8,
) -> RgbaImage {
    let (w, h) = base.dimensions();
    let mut out = base.clone();
    if w == 0 || h == 0 {
        return out;
    }
    for y in 0..h {
        for x in 0..w {
            let sx = (x as i32 - dx as i32).rem_euclid(w as i32) as u32;
            let sy = (y as i32 - dy as i32).rem_euclid(h as i32) as u32;
            let src = overlay.get_pixel(sx, sy);
            let dst = out.get_pixel_mut(x, y);
            for c in 0..3 {
                dst[c] = ((dst[c] as u16 * (255 - opacity as u16) + src[c] as u16 * opacity as u16)
                    / 255) as u8;
            }
        }
    }
    out
}

pub fn apply_effect(input: &RgbaImage, effect: &Effect) -> RgbaImage {
    match effect {
        Effect::Brightness { amount } => apply_brightness(input, *amount),
        Effect::BrightnessScale { amount } => apply_brightness_scale(input, *amount),
        Effect::ChannelShift { red, green, blue } => {
            apply_channel_shift(input, [*red, *green, *blue])
        }
        Effect::PixelSlice { amount, seed } => apply_pixel_slice(input, *amount, *seed),
        Effect::PixelSort {
            threshold,
            descending,
            vertical,
        } => apply_pixel_sort(input, *threshold, *descending, *vertical),
        Effect::BitSort {
            horizontal_interval,
            vertical_interval,
            distortion,
        } => apply_bit_sort(input, *horizontal_interval, *vertical_interval, *distortion),
        Effect::VerticalPixelGlitch { threshold } => apply_vertical_glitch(input, *threshold),
        Effect::PixelSortV1 {
            threshold,
            length,
            seed,
        } => apply_sort_v1(input, *threshold, *length, *seed),
        Effect::HorizontalPixelSort { interval, seed } => apply_horizontal(input, *interval, *seed),
        Effect::OffsetPixelSort {
            brightness,
            distortion,
            scanlines,
            seed,
        } => apply_offset(input, *brightness, *distortion, *scanlines, *seed),
        Effect::FractalPixelDisperse { amount, seed } => apply_fractal(input, *amount, *seed),
        Effect::DataAsSound { blend, seed } => apply_data_sound(input, *blend, *seed),
        Effect::RgbShiftFilter { mode, amount } => apply_rgb_filter(input, *mode, *amount),
        Effect::ChromaticAberration { amount } => apply_chromatic_aberration(input, *amount),
        Effect::BlockDisplacement {
            block_size,
            amount,
            seed,
        } => apply_block_displacement(input, *block_size, *amount, *seed),
        Effect::ScanlineInterference {
            intensity,
            spacing,
            phase,
        } => apply_scanline_interference(input, *intensity, *spacing, *phase),
        Effect::WaveWarp {
            amplitude,
            wavelength,
            phase,
        } => apply_wave(input, *amplitude, *wavelength, *phase),
        Effect::VhsArtifacts {
            tracking,
            jitter,
            chroma_bleed,
            dropout,
            seed,
        } => apply_vhs(input, *tracking, *jitter, *chroma_bleed, *dropout, *seed),
        Effect::PaletteDither { colors, mode } => apply_palette(input, *colors, *mode),
        Effect::BitplaneShift {
            plane,
            offset,
            channels,
        } => apply_bitplane(input, *plane, *offset, *channels),
        Effect::JpegArtifacts { quality } => apply_jpeg(input, *quality),
        Effect::RasterDatabend { amount, seed } => apply_raster_databend(input, *amount, *seed),
        Effect::FeedbackEcho {
            offset_x,
            offset_y,
            opacity,
        } => blend_shifted(input, input, *offset_x, *offset_y, *opacity),
        Effect::FrameEcho { .. } => input.clone(),
    }
}

fn apply_wave(input: &RgbaImage, amplitude: u8, wavelength: u16, phase: u8) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    if w == 0 || h == 0 {
        return out;
    }
    let period = wavelength.max(1) as f32;
    let amp = amplitude as f32;
    for y in 0..h {
        let shift = (amp
            * ((y as f32 / period) * std::f32::consts::TAU
                + phase as f32 * std::f32::consts::TAU / 16.0)
                .sin())
        .round() as i32;
        for x in 0..w {
            let sx = (x as i32 + shift).rem_euclid(w as i32) as u32;
            out.put_pixel(x, y, *input.get_pixel(sx, y));
        }
    }
    out
}

fn apply_vhs(
    input: &RgbaImage,
    tracking: u8,
    jitter: u8,
    chroma: u8,
    dropout: u8,
    mut seed: u64,
) -> RgbaImage {
    let (w, h) = input.dimensions();
    if w == 0 || h == 0 {
        return input.clone();
    }
    let mut out = input.clone();
    let max_shift = (jitter as i32 / 4).max(1);
    for y in 0..h {
        let tear = next_random(&mut seed) % 100 < tracking as u64;
        let shift = if tear || jitter > 0 {
            (next_random(&mut seed) % (max_shift as u64 * 2 + 1)) as i32 - max_shift
        } else {
            0
        };
        for x in 0..w {
            let sx = (x as i32 + shift).rem_euclid(w as i32) as u32;
            out.put_pixel(x, y, *input.get_pixel(sx, y));
        }
    }
    if chroma > 0 {
        out = apply_chromatic_aberration(&out, chroma / 4);
    }
    let bars = if dropout == 0 {
        0
    } else {
        (dropout as u32 * 12 / 100).max(1).min(12)
    };
    for _ in 0..bars {
        let y = (next_random(&mut seed) % h as u64) as u32;
        let x = (next_random(&mut seed) % w as u64) as u32;
        let len = (1 + next_random(&mut seed) % (w as u64 / 5 + 1)) as u32;
        for xx in x..(x + len).min(w) {
            let p = out.get_pixel_mut(xx, y);
            let lum = ((p[0] as u16 + p[1] as u16 + p[2] as u16) / 3) as u8;
            for c in 0..3 {
                p[c] = p[c]
                    .saturating_add(dropout.saturating_mul(2))
                    .min(lum.saturating_add(dropout));
            }
        }
    }
    out
}

fn apply_palette(input: &RgbaImage, colors: u8, mode: u8) -> RgbaImage {
    let colors = colors.clamp(2, 32) as usize;
    let step = 255.0 / (colors - 1) as f32;
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    if mode == 2 {
        let mut work = input
            .pixels()
            .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
            .collect::<Vec<_>>();
        for y in 0..h as usize {
            for x in 0..w as usize {
                let i = y * w as usize + x;
                let old = work[i];
                let mut new = [0.0; 3];
                for c in 0..3 {
                    new[c] = (old[c] / step).round() * step;
                }
                let err = [old[0] - new[0], old[1] - new[1], old[2] - new[2]];
                for c in 0..3 {
                    out.get_pixel_mut(x as u32, y as u32)[c] = new[c].clamp(0.0, 255.0) as u8;
                }
                for (nx, ny, f) in [
                    (x + 1, y, 7.0 / 16.0),
                    (x.wrapping_sub(1), y + 1, 3.0 / 16.0),
                    (x, y + 1, 5.0 / 16.0),
                    (x + 1, y + 1, 1.0 / 16.0),
                ] {
                    if nx < w as usize && ny < h as usize {
                        let n = ny * w as usize + nx;
                        for c in 0..3 {
                            work[n][c] = (work[n][c] + err[c] * f).clamp(0.0, 255.0);
                        }
                    }
                }
            }
        }
        return out;
    }
    const BAYER: [[i16; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    for y in 0..h {
        for x in 0..w {
            let p = *input.get_pixel(x, y);
            let d = if mode == 1 {
                (BAYER[y as usize % 4][x as usize % 4] as f32 / 16.0 - 0.5) * step
            } else {
                0.0
            };
            let q = out.get_pixel_mut(x, y);
            for c in 0..3 {
                q[c] = (((p[c] as f32 + d) / step).round() * step).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn apply_bitplane(input: &RgbaImage, plane: u8, offset: i8, channels: u8) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    if w == 0 {
        return out;
    }
    let bit = 1u8 << (plane.min(7));
    for y in 0..h {
        for x in 0..w {
            let sx = (x as i32 - offset as i32).rem_euclid(w as i32) as u32;
            let src = input.get_pixel(sx, y);
            let dst = out.get_pixel_mut(x, y);
            for c in 0..3 {
                if channels & (1 << c) != 0 {
                    dst[c] = (dst[c] & !bit) | (src[c] & bit);
                }
            }
        }
    }
    out
}

fn apply_jpeg(input: &RgbaImage, quality: u8) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for p in input.pixels() {
        rgb.extend_from_slice(&p.0[..3]);
    }
    let mut bytes = Vec::new();
    let encoded = JpegEncoder::new_with_quality(&mut bytes, quality.clamp(1, 100)).encode(
        &rgb,
        w,
        h,
        ColorType::Rgb8.into(),
    );
    if encoded.is_err() {
        return input.clone();
    }
    let Ok(decoded) = image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg) else {
        return input.clone();
    };
    let mut out = decoded.to_rgba8();
    for (dst, src) in out.pixels_mut().zip(input.pixels()) {
        dst[3] = src[3];
    }
    out
}

fn apply_raster_databend(input: &RgbaImage, amount: u8, mut seed: u64) -> RgbaImage {
    let mut out = input.clone();
    let n = out.width() as usize * out.height() as usize;
    if n == 0 {
        return out;
    }
    let count = (amount as usize * 64 / 100).max(1);
    for _ in 0..count {
        let start = (next_random(&mut seed) as usize) % n;
        let len =
            (1 + next_random(&mut seed) as usize % (1 + out.width() as usize / 8)).min(n - start);
        let corruption = (next_random(&mut seed) as u8).wrapping_mul(amount.max(1)) / 100;
        for i in start..start + len {
            let x = (i % out.width() as usize) as u32;
            let y = (i / out.width() as usize) as u32;
            let p = out.get_pixel_mut(x, y);
            let channel = (next_random(&mut seed) % 3) as usize;
            p[channel] ^= corruption;
        }
    }
    out
}

fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn apply_chromatic_aberration(input: &RgbaImage, amount: u8) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    let a = amount as i32;
    for y in 0..h {
        for x in 0..w {
            let xr = (x as i32 - a).clamp(0, w.saturating_sub(1) as i32) as u32;
            let xb = (x as i32 + a).clamp(0, w.saturating_sub(1) as i32) as u32;
            out.get_pixel_mut(x, y).0[0] = input.get_pixel(xr, y).0[0];
            out.get_pixel_mut(x, y).0[2] = input.get_pixel(xb, y).0[2];
        }
    }
    out
}
fn apply_block_displacement(input: &RgbaImage, block: u8, amount: u8, mut seed: u64) -> RgbaImage {
    let (w, h) = input.dimensions();
    if w == 0 || h == 0 {
        return input.clone();
    }
    let size = (block as u32).max(1);
    let mut out = input.clone();
    for top in (0..h).step_by(size as usize) {
        for left in (0..w).step_by(size as usize) {
            let dx = (next_random(&mut seed) % (amount as u64 * 2 + 1)) as i32 - amount as i32;
            let dy = (next_random(&mut seed) % (amount as u64 * 2 + 1)) as i32 - amount as i32;
            for y in top..(top + size).min(h) {
                for x in left..(left + size).min(w) {
                    let sx = (x as i32 + dx).rem_euclid(w as i32) as u32;
                    let sy = (y as i32 + dy).rem_euclid(h as i32) as u32;
                    out.put_pixel(x, y, *input.get_pixel(sx, sy));
                }
            }
        }
    }
    out
}
fn apply_scanline_interference(
    input: &RgbaImage,
    intensity: u8,
    spacing: u8,
    phase: u8,
) -> RgbaImage {
    let (w, h) = input.dimensions();
    let mut out = input.clone();
    let gap = (spacing as u32).max(1);
    let darken = 1.0 - intensity.min(100) as f32 / 100.0;
    let mut seed = phase as u64 + 1;
    for y in 0..h {
        let line = (y + phase as u32) % gap == 0;
        let shift = if line {
            (next_random(&mut seed) % (intensity.min(100) as u64 / 8 + 1)) as i32
        } else {
            0
        };
        for x in 0..w {
            let sx = (x as i32 + shift).rem_euclid(w.max(1) as i32) as u32;
            let src = *input.get_pixel(sx, y);
            let dst = out.get_pixel_mut(x, y);
            *dst = src;
            if line {
                for c in &mut dst.0[..3] {
                    *c = (*c as f32 * darken) as u8;
                }
            }
        }
    }
    out
}
fn apply_rgb_filter(input: &RgbaImage, mode: u8, amount: u8) -> RgbaImage {
    let mut out = input.clone();
    for p in out.pixels_mut() {
        let a = amount as i16;
        match mode {
            0..=2 => {
                for channel in 0..3 {
                    let delta = if channel == mode as usize { a } else { -a };
                    p[channel] = (p[channel] as i16 + delta).clamp(0, 255) as u8;
                }
            }
            _ => {
                let m = (p[0] as u16 + p[1] as u16 + p[2] as u16) / 3;
                for c in &mut p.0[..3] {
                    *c = (*c as i16 + (m as i16 - *c as i16) * a / 100).clamp(0, 255) as u8
                }
            }
        }
    }
    out
}
fn apply_vertical_glitch(i: &RgbaImage, t: u8) -> RgbaImage {
    let (w, h) = i.dimensions();
    let mut o = i.clone();
    for x in 0..w {
        let mut y = 0;
        while y < h {
            if luminance(i.get_pixel(x, y)) <= t as u32 {
                let st = y;
                while y < h && luminance(i.get_pixel(x, y)) <= t as u32 {
                    y += 1
                }
                let mut run = (st..y).map(|r| *i.get_pixel(x, r)).collect::<Vec<_>>();
                run.sort_by_key(luminance);
                for (n, p) in run.into_iter().enumerate() {
                    o.put_pixel(x, st + n as u32, p)
                }
            } else {
                y += 1
            }
        }
    }
    o
}
fn apply_brightness_scale(i: &RgbaImage, amount: i8) -> RgbaImage {
    let factor = 1.0 + amount as f32 / 10.0;
    let mut o = i.clone();
    for p in o.pixels_mut() {
        for c in &mut p.0[..3] {
            *c = (*c as f32 * factor).clamp(0.0, 255.0) as u8
        }
    }
    o
}
fn hue(p: &image::Rgba<u8>) -> f32 {
    let r = p[0] as f32 / 255.0;
    let g = p[1] as f32 / 255.0;
    let b = p[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d * 60.0).rem_euclid(360.0)
    } else if max == g {
        (2.0 + (b - r) / d) * 60.0
    } else {
        (4.0 + (r - g) / d) * 60.0
    }
}
fn apply_bit_sort(i: &RgbaImage, hi: u8, vi: u8, d: u8) -> RgbaImage {
    let (w, h) = i.dimensions();
    let mut o = i.clone();
    for y in (0..h).step_by((vi as usize).max(1)) {
        for x in (0..w).step_by((hi as usize).max(1)) {
            let nx = (x + 1).min(w - 1);
            let a = *i.get_pixel(x, y);
            let b = *i.get_pixel(nx, y);
            if hue(&a) > hue(&b) + d as f32 {
                o.put_pixel(x, y, b);
                o.put_pixel(nx, y, a)
            }
        }
    }
    o
}
fn apply_sort_v1(i: &RgbaImage, t: u8, len: u8, mut s: u64) -> RgbaImage {
    let (w, h) = i.dimensions();
    let mut o = i.clone();
    for x in 0..w {
        for y in 1..h {
            let p = *o.get_pixel(x, y - 1);
            if luminance(&p) >= t as u32 {
                let n = (1 + next_random(&mut s) % ((len as u64).max(1) * 3)) as u32;
                for yy in y..(y + n).min(h) {
                    o.put_pixel(x, yy, p)
                }
            }
        }
    }
    o
}
fn apply_horizontal(i: &RgbaImage, interval: u8, mut s: u64) -> RgbaImage {
    let mut o = i.clone();
    let n = i.width() as u64 * i.height() as u64;
    if n < 2 {
        return o;
    }
    for _ in 0..(1 + next_random(&mut s) % ((interval as u64).max(1))) {
        let a = next_random(&mut s) % n;
        let b = next_random(&mut s) % n;
        let count = (1 + next_random(&mut s) % 200).min(n);
        for k in 0..count {
            let src = (a + k) % n;
            let dst = (b + k) % n;
            o.put_pixel(
                (dst % i.width() as u64) as u32,
                (dst / i.width() as u64) as u32,
                *i.get_pixel(
                    (src % i.width() as u64) as u32,
                    (src / i.width() as u64) as u32,
                ),
            );
        }
    }
    o
}
fn apply_offset(i: &RgbaImage, b: u8, d: u8, scan: bool, mut s: u64) -> RgbaImage {
    let (w, h) = i.dimensions();
    if w == 0 || h == 0 {
        return i.clone();
    }
    let mut o = i.clone();
    for _ in 0..d as usize * 2 {
        let y = (next_random(&mut s) % h as u64) as u32;
        let rows = (1 + next_random(&mut s) % (h as u64 / 4 + 1)).min((h - y) as u64) as u32;
        let shift = (next_random(&mut s) % (d as u64 * 2 + 1)) as i32 - d as i32;
        for yy in y..y + rows {
            for x in 0..w {
                let sx = (x as i32 - shift).rem_euclid(w as i32) as u32;
                o.put_pixel(x, yy, *i.get_pixel(sx, yy))
            }
        }
    }
    let f = 1.0 + b as f32 / 10.0;
    for (x, y, p) in o.enumerate_pixels_mut() {
        if scan && y % 2 == 0 {
            p.0[..3].fill(0)
        } else {
            for c in &mut p.0[..3] {
                *c = (*c as f32 * f).min(255.0) as u8
            }
        }
        let _ = x;
    }
    o
}
fn apply_fractal(i: &RgbaImage, a: u8, mut s: u64) -> RgbaImage {
    let (w, h) = i.dimensions();
    let mut o = i.clone();
    if w == 0 || h == 0 {
        return o;
    }
    for _ in 0..a.max(1) {
        let x = (next_random(&mut s) % w as u64) as u32;
        let y = (next_random(&mut s) % h as u64) as u32;
        let rw = (1 + next_random(&mut s) % (w as u64 / 4 + 1)) as u32;
        let rh = (1 + next_random(&mut s) % (h as u64 / 4 + 1)) as u32;
        let shift = (next_random(&mut s) % (a as u64 * 2 + 1)) as i32 - a as i32;
        for yy in y..(y + rh).min(h) {
            for xx in x..(x + rw).min(w) {
                o.put_pixel(
                    xx,
                    yy,
                    *i.get_pixel((xx as i32 + shift).rem_euclid(w as i32) as u32, yy),
                )
            }
        }
    }
    o
}
fn apply_data_sound(i: &RgbaImage, b: u8, mut s: u64) -> RgbaImage {
    let mut o = i.clone();
    let bytes = i.as_raw();
    if bytes.is_empty() {
        return o;
    }
    let blend = b.min(9) as f32 / 10.0;
    for (idx, p) in o.pixels_mut().enumerate() {
        for c in 0..3 {
            let at = (idx * 4 + c + (next_random(&mut s) as usize % bytes.len())) % bytes.len();
            let audio_sample = bytes[at] as f32;
            p[c] = (audio_sample * (1.0 - blend) + p[c] as f32 * blend)
                .round()
                .clamp(0.0, 255.0) as u8
        }
    }
    o
}

fn apply_brightness(input: &RgbaImage, amount: i16) -> RgbaImage {
    let mut output = input.clone();
    for pixel in output.pixels_mut() {
        for channel in &mut pixel.0[..3] {
            *channel = (*channel as i32 + amount as i32).clamp(0, 255) as u8;
        }
    }
    output
}

fn apply_channel_shift(input: &RgbaImage, offsets: [i16; 3]) -> RgbaImage {
    let (width, height) = input.dimensions();
    let mut output = input.clone();

    for y in 0..height {
        for x in 0..width {
            let positions = offsets.map(|offset| {
                (x as i32 - offset as i32).clamp(0, width.saturating_sub(1) as i32) as u32
            });
            let alpha = input.get_pixel(x, y).0[3];
            let target = output.get_pixel_mut(x, y);
            for (channel, source_x) in positions.into_iter().enumerate() {
                target.0[channel] = input.get_pixel(source_x, y).0[channel];
            }
            target.0[3] = alpha;
        }
    }

    output
}

fn apply_pixel_slice(input: &RgbaImage, amount: u8, seed: u64) -> RgbaImage {
    let (width, height) = input.dimensions();
    if width == 0 || height == 0 {
        return input.clone();
    }

    let mut state = seed;
    let mut output = input.clone();
    let amount = amount.clamp(1, 9) as f32 / 10.0;
    let mut row_shift = -1_i32;
    for x in 0..width {
        if next_random(&mut state) % 100 > 94 {
            row_shift = (((1.0 - amount) * (next_random(&mut state) as f32 / u64::MAX as f32)
                + amount)
                * height as f32)
                .floor() as i32;
        }
        if next_random(&mut state) % 100 > 94 {
            row_shift = 0;
        }
        for y in 0..height {
            let source = *output.get_pixel(x, y);
            let target = (y as i32 + row_shift).rem_euclid(height as i32) as u32;
            output.put_pixel(x, target, source);
        }
    }

    output
}

fn luminance(pixel: &image::Rgba<u8>) -> u32 {
    let [red, green, blue, _] = pixel.0;
    (red as u32 * 299 + green as u32 * 587 + blue as u32 * 114) / 1000
}

fn apply_pixel_sort(
    input: &RgbaImage,
    threshold: u8,
    descending: bool,
    vertical: bool,
) -> RgbaImage {
    let (width, height) = input.dimensions();
    let mut output = input.clone();
    let (line_count, line_length) = if vertical {
        (width, height)
    } else {
        (height, width)
    };

    for line in 0..line_count {
        let mut pixels = (0..line_length)
            .map(|offset| {
                let (x, y) = if vertical {
                    (line, offset)
                } else {
                    (offset, line)
                };
                *input.get_pixel(x, y)
            })
            .collect::<Vec<_>>();

        let mut cursor = 0;
        while cursor < line_length {
            while cursor < line_length && luminance(&pixels[cursor as usize]) < threshold as u32 {
                cursor += 1;
            }
            let start = cursor;
            while cursor < line_length && luminance(&pixels[cursor as usize]) >= threshold as u32 {
                cursor += 1;
            }
            let run = &mut pixels[start as usize..cursor as usize];
            if descending {
                run.sort_by_key(|pixel| std::cmp::Reverse(luminance(pixel)));
            } else {
                run.sort_by_key(luminance);
            }
        }

        for (offset, pixel) in pixels.into_iter().enumerate() {
            let (x, y) = if vertical {
                (line, offset as u32)
            } else {
                (offset as u32, line)
            };
            *output.get_pixel_mut(x, y) = pixel;
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn brightness_clamps_color_and_preserves_alpha() {
        let input = RgbaImage::from_pixel(1, 1, Rgba([250, 20, 0, 77]));
        let output = apply_effect(&input, &Effect::Brightness { amount: 20 });
        assert_eq!(output.get_pixel(0, 0).0, [255, 40, 20, 77]);
    }

    #[test]
    fn channel_shift_uses_each_offset_and_preserves_alpha() {
        let input = RgbaImage::from_fn(3, 1, |x, _| {
            Rgba([x as u8 * 10, x as u8 * 20, x as u8 * 30, 90 + x as u8])
        });
        let output = apply_effect(
            &input,
            &Effect::ChannelShift {
                red: 1,
                green: 0,
                blue: -1,
            },
        );
        assert_eq!(output.get_pixel(1, 0).0, [0, 20, 60, 91]);
    }

    #[test]
    fn pixel_slice_is_repeatable_for_a_seed() {
        let input = RgbaImage::from_fn(16, 4, |x, y| Rgba([x as u8, y as u8, 0, 255]));
        let effect = Effect::PixelSlice {
            amount: 8,
            seed: 42,
        };
        assert_eq!(apply_effect(&input, &effect), apply_effect(&input, &effect));
    }

    #[test]
    fn pixel_sort_sorts_bright_runs_and_leaves_dark_pixels_in_place() {
        let input = RgbaImage::from_fn(4, 1, |x, _| match x {
            0 => Rgba([10, 10, 10, 1]),
            1 => Rgba([220, 220, 220, 2]),
            2 => Rgba([80, 80, 80, 3]),
            _ => Rgba([5, 5, 5, 4]),
        });
        let output = apply_effect(
            &input,
            &Effect::PixelSort {
                threshold: 50,
                descending: false,
                vertical: false,
            },
        );

        assert_eq!(output.get_pixel(0, 0), input.get_pixel(0, 0));
        assert_eq!(output.get_pixel(3, 0), input.get_pixel(3, 0));
        assert_eq!(output.get_pixel(1, 0).0, [80, 80, 80, 3]);
        assert_eq!(output.get_pixel(2, 0).0, [220, 220, 220, 2]);
    }

    #[test]
    fn ported_effects_are_repeatable_and_keep_dimensions() {
        let input = RgbaImage::from_fn(12, 10, |x, y| {
            Rgba([(x * 19) as u8, (y * 23) as u8, ((x + y) * 11) as u8, 127])
        });
        let effects = [
            Effect::BitSort {
                horizontal_interval: 2,
                vertical_interval: 2,
                distortion: 20,
            },
            Effect::VerticalPixelGlitch { threshold: 50 },
            Effect::PixelSortV1 {
                threshold: 50,
                length: 4,
                seed: 42,
            },
            Effect::HorizontalPixelSort {
                interval: 12,
                seed: 42,
            },
            Effect::OffsetPixelSort {
                brightness: 3,
                distortion: 4,
                scanlines: true,
                seed: 42,
            },
            Effect::FractalPixelDisperse {
                amount: 4,
                seed: 42,
            },
            Effect::DataAsSound { blend: 5, seed: 42 },
            Effect::RgbShiftFilter {
                mode: 2,
                amount: 15,
            },
            Effect::BrightnessScale { amount: 2 },
        ];
        for effect in effects {
            let first = apply_effect(&input, &effect);
            assert_eq!(first.dimensions(), input.dimensions(), "{}", effect.name());
            assert_eq!(first, apply_effect(&input, &effect), "{}", effect.name());
        }
    }

    #[test]
    fn repeat_count_and_rectangle_selection_are_applied_per_step() {
        let input = RgbaImage::from_pixel(3, 2, Rgba([10, 20, 30, 255]));
        let recipe = Recipe {
            effects: vec![EffectStep {
                effect: Effect::Brightness { amount: 5 },
                iterations: 2,
                selection: Some(Region {
                    x: 1,
                    y: 0,
                    width: 1,
                    height: 2,
                    points: vec![],
                }),
                content_mask: ContentMask::None,
            }],
        };
        let output = recipe.apply(&input);
        assert_eq!(output.get_pixel(0, 0).0, [10, 20, 30, 255]);
        assert_eq!(output.get_pixel(1, 0).0, [20, 30, 40, 255]);
        assert_eq!(output.get_pixel(1, 1).0, [20, 30, 40, 255]);
    }

    #[test]
    fn freehand_mask_limits_effect_to_polygon_interior() {
        let input = RgbaImage::from_pixel(4, 4, Rgba([10, 20, 30, 255]));
        let recipe = Recipe {
            effects: vec![EffectStep {
                effect: Effect::Brightness { amount: 10 },
                iterations: 1,
                selection: Some(Region {
                    x: 0,
                    y: 0,
                    width: 4,
                    height: 4,
                    points: vec![(0, 0), (3, 0), (0, 3)],
                }),
                content_mask: ContentMask::None,
            }],
        };
        let output = recipe.apply(&input);
        assert_eq!(output.get_pixel(0, 0).0, [20, 30, 40, 255]);
        assert_eq!(output.get_pixel(3, 3).0, [10, 20, 30, 255]);
    }
}
