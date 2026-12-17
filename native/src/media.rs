use crate::effects::Recipe;
use image::{
    AnimationDecoder, Delay, Frame, ImageDecoder, ImageReader, RgbaImage,
    codecs::gif::{GifDecoder, GifEncoder},
};
use std::{
    fs::File,
    io::{BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

pub const MAX_PIXELS: u64 = 100_000_000;
pub const MAX_TOTAL_PIXELS: u64 = 200_000_000;
pub const MAX_FRAMES: usize = 500;

#[derive(Clone, Debug)]
pub struct MediaFrame {
    pub pixels: RgbaImage,
    pub delay_ms: u32,
}

#[derive(Clone, Debug)]
pub struct MediaDocument {
    pub frames: Vec<MediaFrame>,
    pub video: Option<VideoSource>,
}

#[derive(Clone, Debug)]
pub struct VideoSource {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration_secs: f64,
    pub frame_count: u64,
    ffmpeg: PathBuf,
}

fn check_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("Image dimensions must be greater than zero".into());
    }
    if width as u64 * height as u64 > MAX_PIXELS {
        return Err("Image exceeds the 100 megapixel per-frame limit".into());
    }
    Ok(())
}

pub fn load_media(path: &Path) -> Result<MediaDocument, String> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("gif") => load_gif(path),
        Some(extension)
            if [
                "mp4", "mov", "mkv", "webm", "avi", "m4v", "mpg", "mpeg", "wmv",
            ]
            .contains(&extension.to_ascii_lowercase().as_str()) =>
        {
            load_video(path)
        }
        _ => load_still(path),
    }
}

fn load_still(path: &Path) -> Result<MediaDocument, String> {
    let (width, height) = ImageReader::open(path)
        .map_err(|error| error.to_string())?
        .into_dimensions()
        .map_err(|error| error.to_string())?;
    check_dimensions(width, height)?;

    let pixels = ImageReader::open(path)
        .map_err(|error| error.to_string())?
        .decode()
        .map_err(|error| error.to_string())?
        .to_rgba8();

    Ok(MediaDocument {
        frames: vec![MediaFrame {
            pixels,
            delay_ms: 100,
        }],
        video: None,
    })
}

fn load_gif(path: &Path) -> Result<MediaDocument, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let decoder = GifDecoder::new(BufReader::new(file)).map_err(|error| error.to_string())?;
    let (width, height) = decoder.dimensions();
    check_dimensions(width, height)?;

    let mut frames = Vec::new();
    let mut total_pixels = 0_u64;
    for decoded in decoder.into_frames().take(MAX_FRAMES + 1) {
        if frames.len() == MAX_FRAMES {
            return Err(format!("Animation exceeds the {MAX_FRAMES}-frame limit"));
        }

        let frame = decoded.map_err(|error| error.to_string())?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        let pixels = frame.into_buffer();
        total_pixels += pixels.width() as u64 * pixels.height() as u64;
        if total_pixels > MAX_TOTAL_PIXELS {
            return Err("Animation exceeds the 200 megapixel total-frame limit".into());
        }

        frames.push(MediaFrame {
            pixels,
            delay_ms: if denominator == 0 {
                100
            } else {
                (numerator / denominator).max(10)
            },
        });
    }

    if frames.is_empty() {
        return Err("The selected GIF contains no frames".into());
    }

    Ok(MediaDocument {
        frames,
        video: None,
    })
}

fn locate_tool(name: &str) -> Option<PathBuf> {
    let executable = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.into()
    };
    if let Ok(current) = std::env::current_exe() {
        if let Some(parent) = current.parent() {
            let local = parent.join(&executable);
            if local.is_file() {
                return Some(local);
            }
        }
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(&executable))
        .find(|candidate| candidate.is_file())
}

fn load_video(path: &Path) -> Result<MediaDocument, String> {
    let ffmpeg = locate_tool("ffmpeg").ok_or_else(|| {
        "Video support needs FFmpeg. Put ffmpeg beside Glitcher or add FFmpeg to PATH.".to_string()
    })?;
    let ffprobe = locate_tool("ffprobe").ok_or_else(|| {
        "Video support needs ffprobe. Put ffprobe beside Glitcher or add FFmpeg to PATH."
            .to_string()
    })?;
    let probe = Command::new(ffprobe)
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,avg_frame_rate,duration",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Could not inspect video: {e}"))?;
    if !probe.status.success() {
        return Err(String::from_utf8_lossy(&probe.stderr).trim().to_owned());
    }
    let fields = String::from_utf8_lossy(&probe.stdout);
    let mut width = 0;
    let mut height = 0;
    let mut fps: f64 = 30.0;
    let mut duration: f64 = 0.0;
    for line in fields.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key {
                "width" => width = value.parse().unwrap_or(0),
                "height" => height = value.parse().unwrap_or(0),
                "avg_frame_rate" => fps = parse_rate(value).unwrap_or(30.0),
                "duration" => duration = value.parse().unwrap_or(duration),
                _ => {}
            }
        }
    }
    check_dimensions(width, height)?;
    if !duration.is_finite() || duration <= 0.0 {
        return Err("Could not determine the video duration".into());
    }
    let frame_count = (duration * fps).round().max(1.0) as u64;
    let video = VideoSource {
        path: path.to_owned(),
        width,
        height,
        fps,
        duration_secs: duration,
        frame_count,
        ffmpeg,
    };
    let pixels = extract_video_frame(&video, 0)?;
    Ok(MediaDocument {
        frames: vec![MediaFrame {
            pixels,
            delay_ms: (1000.0 / fps).round().max(1.0) as u32,
        }],
        video: Some(video),
    })
}

fn parse_rate(value: &str) -> Option<f64> {
    let (a, b) = value.split_once('/')?;
    let denominator: f64 = b.parse().ok()?;
    if denominator == 0.0 {
        return None;
    }
    Some(a.parse::<f64>().ok()? / denominator)
}

pub fn extract_video_frame(video: &VideoSource, frame_index: u64) -> Result<RgbaImage, String> {
    let seconds = (frame_index as f64 / video.fps).min(video.duration_secs);
    let output = Command::new(&video.ffmpeg)
        .args(["-v", "error", "-ss"])
        .arg(format!("{seconds:.6}"))
        .arg("-i")
        .arg(&video.path)
        .args([
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "pipe:1",
        ])
        .output()
        .map_err(|e| format!("Could not read video frame: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    image::load_from_memory(&output.stdout)
        .map(|image| image.to_rgba8())
        .map_err(|e| format!("Could not decode video preview: {e}"))
}

pub fn save_processed_video(
    path: &Path,
    video: &VideoSource,
    recipe: &Recipe,
    output_size: (u32, u32),
) -> Result<(), String> {
    // H.264's common yuv420p pixel format requires even dimensions.
    let output_size = (output_size.0.max(2) & !1, output_size.1.max(2) & !1);
    check_dimensions(output_size.0, output_size.1)?;
    let mut decoder = Command::new(&video.ffmpeg)
        .args(["-v", "error", "-i"])
        .arg(&video.path)
        .args([
            "-map", "0:v:0", "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start video decoder: {e}"))?;
    let mut encoder = Command::new(&video.ffmpeg)
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgba",
            "-video_size",
        ])
        .arg(format!("{}x{}", output_size.0, output_size.1))
        .arg("-framerate")
        .arg(format!("{:.8}", video.fps))
        .args(["-i", "pipe:0", "-i"])
        .arg(&video.path)
        .args([
            "-map", "0:v:0", "-map", "1:a?", "-c:v", "libx264", "-preset", "veryfast", "-crf",
            "20", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-t",
        ])
        .arg(format!("{:.6}", video.duration_secs))
        .args(["-movflags", "+faststart"])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start video encoder: {e}"))?;
    let mut decoder_err = decoder.stderr.take().map(|mut s| {
        thread::spawn(move || {
            let mut text = String::new();
            let _ = s.read_to_string(&mut text);
            text
        })
    });
    let encoder_err = encoder.stderr.take().map(|mut s| {
        thread::spawn(move || {
            let mut text = String::new();
            let _ = s.read_to_string(&mut text);
            text
        })
    });
    let mut input = decoder
        .stdout
        .take()
        .ok_or("Video decoder did not provide frames")?;
    let mut output = encoder
        .stdin
        .take()
        .ok_or("Video encoder did not accept frames")?;
    let frame_bytes = video.width as usize * video.height as usize * 4;
    let mut buffer = vec![0; frame_bytes];
    let mut previous: Option<RgbaImage> = None;
    let mut frame_index = 0u64;
    loop {
        let mut filled = 0;
        while filled < frame_bytes {
            match input.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) => return Err(format!("Video decode failed: {e}")),
            }
        }
        if filled == 0 {
            break;
        }
        if filled != frame_bytes {
            return Err("Video decoder returned an incomplete frame".into());
        }
        let current = RgbaImage::from_raw(video.width, video.height, buffer.clone())
            .ok_or("Could not assemble video frame")?;
        let processed = recipe.apply_with_previous(&current, previous.as_ref());
        let resized = image::imageops::resize(
            &processed,
            output_size.0,
            output_size.1,
            image::imageops::FilterType::Lanczos3,
        );
        output
            .write_all(resized.as_raw())
            .map_err(|e| format!("Video encoding failed while writing frame {frame_index}: {e}"))?;
        previous = Some(current);
        frame_index += 1;
    }
    drop(output);
    let decoder_status = decoder.wait().map_err(|e| e.to_string())?;
    let encoder_status = encoder.wait().map_err(|e| e.to_string())?;
    let de = decoder_err
        .take()
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let ee = encoder_err.and_then(|h| h.join().ok()).unwrap_or_default();
    if !decoder_status.success() {
        return Err(format!("Video decoding failed: {}", de.trim()));
    }
    if !encoder_status.success() {
        return Err(format!(
            "Video export failed (FFmpeg needs H.264/AAC encoding support): {}",
            ee.trim()
        ));
    }
    Ok(())
}

pub fn save_png(path: &Path, image: &RgbaImage) -> Result<(), String> {
    image
        .save_with_format(path, image::ImageFormat::Png)
        .map_err(|error| error.to_string())
}

pub fn save_gif(path: &Path, frames: &[MediaFrame]) -> Result<(), String> {
    if frames.is_empty() {
        return Err("Cannot export an animation with no frames".into());
    }

    let encoded_frames = frames
        .iter()
        .map(|frame| to_gif_frame(frame.pixels.clone(), frame.delay_ms));
    encode_gif(path, encoded_frames)
}

pub fn save_processed_gif(
    path: &Path,
    document: &MediaDocument,
    recipe: &Recipe,
) -> Result<(), String> {
    save_processed_gif_at_size(path, document, recipe, None)
}

pub fn save_processed_gif_at_size(
    path: &Path,
    document: &MediaDocument,
    recipe: &Recipe,
    output_size: Option<(u32, u32)>,
) -> Result<(), String> {
    if document.frames.is_empty() {
        return Err("Cannot export an animation with no frames".into());
    }

    let encoded_frames = document.frames.iter().enumerate().map(|(index, frame)| {
        let previous = index
            .checked_sub(1)
            .and_then(|previous| document.frames.get(previous));
        let processed =
            recipe.apply_with_previous(&frame.pixels, previous.map(|frame| &frame.pixels));
        let processed = match output_size {
            Some((w, h)) => {
                image::imageops::resize(&processed, w, h, image::imageops::FilterType::Lanczos3)
            }
            None => processed,
        };
        to_gif_frame(processed, frame.delay_ms)
    });
    encode_gif(path, encoded_frames)
}

fn to_gif_frame(pixels: RgbaImage, delay_ms: u32) -> Frame {
    Frame::from_parts(pixels, 0, 0, Delay::from_numer_denom_ms(delay_ms, 1))
}

fn encode_gif(path: &Path, frames: impl IntoIterator<Item = Frame>) -> Result<(), String> {
    let file = File::create(path).map_err(|error| error.to_string())?;
    let mut encoder = GifEncoder::new(file);
    encoder
        .encode_frames(frames)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Effect;
    use image::Rgba;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT_FILE_ID: AtomicUsize = AtomicUsize::new(0);

    struct TemporaryFile(PathBuf);

    impl TemporaryFile {
        fn with_extension(extension: &str) -> Self {
            let id = NEXT_FILE_ID.fetch_add(1, Ordering::Relaxed);
            let name = format!("glitcher-test-{}-{id}.{extension}", std::process::id());
            Self(std::env::temp_dir().join(name))
        }
    }

    impl Drop for TemporaryFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn png_save_and_load_preserve_rgba_pixels() {
        let file = TemporaryFile::with_extension("png");
        let original = RgbaImage::from_fn(3, 2, |x, y| {
            Rgba([x as u8 * 40, y as u8 * 70, 120, x as u8 * 30 + y as u8])
        });

        save_png(&file.0, &original).expect("PNG should save");
        let loaded = load_media(&file.0).expect("PNG should load");

        assert_eq!(loaded.frames.len(), 1);
        assert_eq!(loaded.frames[0].pixels, original);
    }

    #[test]
    fn processed_gif_round_trip_keeps_frames_delays_and_effects() {
        let file = TemporaryFile::with_extension("gif");
        let media = MediaDocument {
            frames: vec![
                MediaFrame {
                    pixels: RgbaImage::from_pixel(2, 2, Rgba([20, 30, 40, 255])),
                    delay_ms: 50,
                },
                MediaFrame {
                    pixels: RgbaImage::from_pixel(2, 2, Rgba([80, 90, 100, 255])),
                    delay_ms: 80,
                },
            ],
            video: None,
        };
        let recipe = Recipe {
            effects: vec![Effect::Brightness { amount: 10 }.into()],
        };

        save_processed_gif(&file.0, &media, &recipe).expect("GIF should save");
        let loaded = load_media(&file.0).expect("GIF should load");

        assert_eq!(loaded.frames.len(), 2);
        assert_eq!(loaded.frames[0].delay_ms, 50);
        assert_eq!(loaded.frames[1].delay_ms, 80);
        assert_eq!(loaded.frames[0].pixels.get_pixel(0, 0).0, [30, 40, 50, 255]);
        assert_eq!(
            loaded.frames[1].pixels.get_pixel(0, 0).0,
            [90, 100, 110, 255]
        );
    }
}
