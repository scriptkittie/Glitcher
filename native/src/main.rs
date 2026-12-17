use eframe::egui;
use glitcher::{
    ContentMask, Effect, EffectStep, MAX_PIXELS, MediaDocument, Recipe, Region,
    extract_video_frame, load_java_recipe, load_media, save_png, save_processed_gif_at_size,
    save_processed_video,
};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread,
};

enum WorkerCommand {
    Load(PathBuf),
    Render {
        revision: u64,
        media: Arc<MediaDocument>,
        frame_index: usize,
        recipe: Recipe,
        original: bool,
    },
    Export {
        path: PathBuf,
        media: Arc<MediaDocument>,
        recipe: Recipe,
        output_size: (u32, u32),
    },
}

enum WorkerResult {
    MediaLoaded(Result<(PathBuf, Arc<MediaDocument>), String>),
    PreviewRendered {
        revision: u64,
        image: image::RgbaImage,
    },
    ExportFinished(Result<String, String>),
}

#[derive(serde::Deserialize)]
struct LegacyRustRecipe {
    effects: Vec<Effect>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SavedComposition {
    #[serde(default = "default_composition_name")]
    name: String,
    effects: Vec<EffectStep>,
}

fn default_composition_name() -> String {
    "Untitled composition".into()
}

fn safe_file_stem(name: &str) -> String {
    let safe = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c.is_whitespace() {
                '-'
            } else {
                '-'
            }
        })
        .collect::<String>();
    let safe = safe.trim_matches('-');
    if safe.is_empty() {
        "composition".into()
    } else {
        safe.to_owned()
    }
}

fn capture_edit_response(
    response: &egui::Response,
    changed: &mut bool,
    drag_started: &mut bool,
    drag_stopped: &mut bool,
) {
    *changed |= response.changed();
    *drag_started |= response.drag_started();
    *drag_stopped |= response.drag_stopped();
}

fn show_export_size_controls(
    ui: &mut egui::Ui,
    output_width: &mut u32,
    output_height: &mut u32,
    source_width: u32,
    source_height: u32,
) {
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt("export-resolution")
            .selected_text("Resolution presets")
            .show_ui(ui, |ui| {
                for (label, max_width, max_height) in [
                    ("Source size", source_width, source_height),
                    ("HD · 1280 × 720", 1280, 720),
                    ("Full HD · 1920 × 1080", 1920, 1080),
                    ("2K · 2560 × 1440", 2560, 1440),
                    ("4K · 3840 × 2160", 3840, 2160),
                ] {
                    if ui.selectable_label(false, label).clicked() {
                        let scale = (max_width as f64 / source_width as f64)
                            .min(max_height as f64 / source_height as f64);
                        *output_width = (source_width as f64 * scale).round().max(1.0) as u32;
                        *output_height = (source_height as f64 * scale).round().max(1.0) as u32;
                    }
                }
            });
        let width_changed = ui
            .add(
                egui::DragValue::new(output_width)
                    .range(1..=16384)
                    .prefix("W "),
            )
            .changed();
        let height_changed = ui
            .add(
                egui::DragValue::new(output_height)
                    .range(1..=16384)
                    .prefix("H "),
            )
            .changed();
        if width_changed {
            *output_width = (*output_width).min(16384);
            *output_height = ((*output_width as f64 * source_height as f64
                / source_width.max(1) as f64)
                .round() as u32)
                .clamp(1, (MAX_PIXELS / (*output_width).max(1) as u64) as u32);
        } else if height_changed {
            *output_height = (*output_height).min(16384);
            *output_width = ((*output_height as f64 * source_width as f64
                / source_height.max(1) as f64)
                .round() as u32)
                .clamp(1, 16384);
        }
        if *output_width as u64 * *output_height as u64 > MAX_PIXELS {
            *output_height = (MAX_PIXELS / (*output_width).max(1) as u64).max(1) as u32;
        }
        if ui.small_button("Reset to source").clicked() {
            *output_width = source_width;
            *output_height = source_height;
        }
        ui.label("Aspect ratio stays locked");
    });
}

struct GlitchApp {
    media: Option<Arc<MediaDocument>>,
    recipe: Recipe,
    composition_name: String,
    effect_ui_generation: u64,
    export_width: u32,
    export_height: u32,
    history: Vec<Vec<EffectStep>>,
    redo_history: Vec<Vec<EffectStep>>,
    effect_edit_snapshot: Option<Vec<EffectStep>>,
    preview: Option<egui::TextureHandle>,
    show_original: bool,
    zoom_factor: f32,
    frame_index: usize,
    status: String,
    worker_tx: Sender<WorkerCommand>,
    worker_rx: Receiver<WorkerResult>,
    preview_revision: u64,
    preview_pending: Option<u64>,
    loading: bool,
    exporting: bool,
    selection_target: Option<usize>,
    selection_drag_start: Option<(u32, u32)>,
    freehand_selection: bool,
}

impl GlitchApp {
    fn new(context: egui::Context) -> Self {
        context.set_theme(egui::Theme::Dark);
        let (worker_tx, command_rx) = mpsc::channel::<WorkerCommand>();
        let (result_tx, worker_rx) = mpsc::channel::<WorkerResult>();
        thread::Builder::new()
            .name("glitcher-media-worker".into())
            .spawn(move || worker_loop(command_rx, result_tx, context))
            .expect("could not start the media worker");

        Self {
            media: None,
            recipe: Recipe::default(),
            composition_name: default_composition_name(),
            effect_ui_generation: 0,
            export_width: 0,
            export_height: 0,
            history: Vec::new(),
            redo_history: Vec::new(),
            effect_edit_snapshot: None,
            preview: None,
            show_original: false,
            zoom_factor: 0.0,
            frame_index: 0,
            status: "Open a PNG, JPEG, or GIF to begin".into(),
            worker_tx,
            worker_rx,
            preview_revision: 0,
            preview_pending: None,
            loading: false,
            exporting: false,
            selection_target: None,
            selection_drag_start: None,
            freehand_selection: false,
        }
    }

    fn remember_effects(&mut self) {
        self.push_history(self.recipe.effects.clone());
    }

    fn push_history(&mut self, snapshot: Vec<EffectStep>) {
        self.history.push(snapshot);
        self.redo_history.clear();
        if self.history.len() > 50 {
            self.history.remove(0);
        }
    }

    fn open_media(&mut self) {
        let selected = rfd::FileDialog::new()
            .add_filter(
                "Images, GIF, and video",
                &[
                    "png", "jpg", "jpeg", "gif", "mp4", "mov", "mkv", "webm", "avi", "m4v", "mpg",
                    "mpeg", "wmv",
                ],
            )
            .pick_file();
        let Some(path) = selected else { return };

        self.loading = true;
        self.status = "Loading media…".into();
        if self.worker_tx.send(WorkerCommand::Load(path)).is_err() {
            self.loading = false;
            self.status = "Media worker stopped unexpectedly".into();
        }
    }

    fn poll_worker(&mut self, context: &egui::Context) {
        loop {
            match self.worker_rx.try_recv() {
                Ok(WorkerResult::MediaLoaded(result)) => {
                    self.loading = false;
                    match result {
                        Ok((path, media)) => {
                            self.frame_index = 0;
                            if let Some(frame) = media.frames.first() {
                                self.export_width = frame.pixels.width();
                                self.export_height = frame.pixels.height();
                            }
                            self.media = Some(media);
                            self.recipe = Recipe::default();
                            self.composition_name = path
                                .file_stem()
                                .and_then(|stem| stem.to_str())
                                .unwrap_or("Untitled composition")
                                .to_owned();
                            self.effect_ui_generation = self.effect_ui_generation.wrapping_add(1);
                            self.history.clear();
                            self.redo_history.clear();
                            self.effect_edit_snapshot = None;
                            self.invalidate_preview();
                            self.status = "Media loaded".into();
                        }
                        Err(error) => {
                            self.status = format!("Could not open media: {error}");
                        }
                    }
                }
                Ok(WorkerResult::PreviewRendered { revision, image }) => {
                    if self.preview_pending == Some(revision) {
                        self.preview_pending = None;
                    }
                    if revision == self.preview_revision {
                        let size = [image.width() as usize, image.height() as usize];
                        let color_image =
                            egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                        self.preview = Some(context.load_texture(
                            "processed-preview",
                            color_image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
                Ok(WorkerResult::ExportFinished(result)) => {
                    self.exporting = false;
                    self.status = match result {
                        Ok(message) => message,
                        Err(error) => format!("Export failed: {error}"),
                    };
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.loading = false;
                    self.exporting = false;
                    self.status = "Media worker stopped unexpectedly".into();
                    break;
                }
            }
        }
    }

    fn invalidate_preview(&mut self) {
        self.preview_revision = self.preview_revision.wrapping_add(1);
        self.preview = None;
    }

    fn request_preview(&mut self) {
        if self.preview.is_some() || self.preview_pending.is_some() || self.loading {
            return;
        }
        let Some(media) = self.media.as_ref().cloned() else {
            return;
        };
        let frame_count = media
            .video
            .as_ref()
            .map_or(media.frames.len(), |video| video.frame_count as usize);
        if self.frame_index >= frame_count {
            return;
        }

        let revision = self.preview_revision;
        let job = WorkerCommand::Render {
            revision,
            media,
            frame_index: self.frame_index,
            recipe: self.recipe.clone(),
            original: self.show_original,
        };
        match self.worker_tx.send(job) {
            Ok(()) => self.preview_pending = Some(revision),
            Err(_) => self.status = "Media worker stopped unexpectedly".into(),
        }
    }

    fn adjust_zoom(&mut self, amount: f32) {
        let current = if self.zoom_factor == 0.0 {
            1.0
        } else {
            self.zoom_factor
        };
        self.zoom_factor = (current * amount).clamp(0.1, 8.0);
    }

    fn add_effect(&mut self, effect: Effect) {
        self.remember_effects();
        self.recipe.effects.push(EffectStep::new(effect));
        self.invalidate_preview();
    }

    fn reroll_seeds(&mut self) {
        self.remember_effects();
        let base = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        for (index, step) in self.recipe.effects.iter_mut().enumerate() {
            step.effect
                .reroll_seed(base.wrapping_add(index as u64 * 0x9e3779b97f4a7c15));
        }
        self.invalidate_preview();
        self.status = "Random effect seeds regenerated".into();
    }

    fn randomize_composition(&mut self) {
        self.remember_effects();
        let mut state = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64)
            | 1;
        let count = 3 + random_value(&mut state, 6) as usize;
        self.recipe.effects = (0..count)
            .map(|_| {
                let mut step = EffectStep::new(random_effect(&mut state));
                step.iterations = 1 + random_value(&mut state, 3) as u16;
                step
            })
            .collect();
        self.effect_ui_generation = self.effect_ui_generation.wrapping_add(1);
        self.selection_target = None;
        self.invalidate_preview();
        self.status = format!("Created a random composition with {count} effects");
    }

    fn undo(&mut self) {
        if let Some(effects) = self.history.pop() {
            self.redo_history.push(self.recipe.effects.clone());
            self.recipe.effects = effects;
            self.invalidate_preview();
            self.status = "Undid the last composition change".into();
        }
    }

    fn redo(&mut self) {
        if let Some(effects) = self.redo_history.pop() {
            self.history.push(self.recipe.effects.clone());
            self.recipe.effects = effects;
            self.invalidate_preview();
            self.status = "Redid the last composition change".into();
        }
    }

    fn export(&mut self) {
        let Some(media) = self.media.as_ref().cloned() else {
            return;
        };
        let is_animation = media.frames.len() > 1;
        let dialog = rfd::FileDialog::new();
        let base = safe_file_stem(&self.composition_name);
        let selected = if media.video.is_some() {
            dialog
                .add_filter("MP4 video", &["mp4"])
                .set_file_name(format!("{base}.glitched.mp4"))
                .save_file()
        } else if is_animation {
            dialog
                .add_filter("GIF animation", &["gif"])
                .set_file_name(format!("{base}.glitched.gif"))
                .save_file()
        } else {
            dialog
                .add_filter("PNG image", &["png"])
                .set_file_name(format!("{base}.glitched.png"))
                .save_file()
        };
        let Some(path) = selected else { return };

        self.exporting = true;
        self.status = if media.video.is_some() {
            "Processing and exporting the full video clip…".into()
        } else if is_animation {
            "Rendering and exporting GIF…".into()
        } else {
            "Rendering and exporting PNG…".into()
        };
        let job = WorkerCommand::Export {
            path,
            media,
            recipe: self.recipe.clone(),
            output_size: (self.export_width.max(1), self.export_height.max(1)),
        };
        if self.worker_tx.send(job).is_err() {
            self.exporting = false;
            self.status = "Media worker stopped unexpectedly".into();
        }
    }

    fn save_recipe(&mut self) {
        let file_stem = safe_file_stem(&self.composition_name);
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Glitcher composition", &["gkc"])
            .set_file_name(format!("{file_stem}.gkc"))
            .save_file()
        else {
            return;
        };

        let saved = SavedComposition {
            name: self.composition_name.clone(),
            effects: self.recipe.effects.clone(),
        };
        self.status = match ron::to_string(&saved) {
            Ok(data) => match fs::write(&path, data) {
                Ok(()) => format!("Composition saved to {}", path.display()),
                Err(error) => format!("Could not save composition: {error}"),
            },
            Err(error) => format!("Could not encode composition: {error}"),
        };
    }

    fn load_recipe(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Compositions (.gkc, legacy .gkr, Java .gkrecipe)",
                &["gkc", "gkr", "gkrecipe"],
            )
            .pick_file()
        else {
            return;
        };

        let source_name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled composition")
            .to_owned();
        let loaded = fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|data| {
                if data.lines().any(|line| line.trim() == "recipe.version=1") {
                    load_java_recipe(&data).map(|recipe| (recipe, source_name.clone()))
                } else {
                    match ron::from_str::<SavedComposition>(&data) {
                        Ok(saved) => Ok((
                            Recipe {
                                effects: saved.effects,
                            },
                            saved.name,
                        )),
                        Err(current_error) => ron::from_str::<LegacyRustRecipe>(&data)
                            .map(|old| Recipe {
                                effects: old.effects.into_iter().map(EffectStep::from).collect(),
                            })
                            .map(|recipe| (recipe, source_name.clone()))
                            .map_err(|_| current_error.to_string()),
                    }
                }
            });
        match loaded {
            Ok((recipe, name)) => {
                self.remember_effects();
                self.recipe = recipe;
                self.composition_name = name;
                self.effect_ui_generation = self.effect_ui_generation.wrapping_add(1);
                self.invalidate_preview();
                self.status = format!("Loaded composition from {}", path.display());
            }
            Err(error) => self.status = format!("Could not load composition: {error}"),
        }
    }
}

fn random_value(state: &mut u64, upper: u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state % upper.max(1)
}

fn random_effect(state: &mut u64) -> Effect {
    let seed = random_value(state, u64::MAX);
    match random_value(state, 23) {
        0 => Effect::Brightness {
            amount: random_value(state, 97) as i16 - 48,
        },
        1 => Effect::BrightnessScale {
            amount: random_value(state, 15) as i8 - 7,
        },
        2 => Effect::ChannelShift {
            red: random_value(state, 41) as i16 - 20,
            green: random_value(state, 41) as i16 - 20,
            blue: random_value(state, 41) as i16 - 20,
        },
        3 => Effect::PixelSlice {
            amount: 1 + random_value(state, 9) as u8,
            seed,
        },
        4 => Effect::PixelSort {
            threshold: 20 + random_value(state, 221) as u8,
            descending: random_value(state, 2) != 0,
            vertical: random_value(state, 2) != 0,
        },
        5 => Effect::BitSort {
            horizontal_interval: 1 + random_value(state, 20) as u8,
            vertical_interval: 1 + random_value(state, 20) as u8,
            distortion: 5 + random_value(state, 116) as u8,
        },
        6 => Effect::VerticalPixelGlitch {
            threshold: 20 + random_value(state, 161) as u8,
        },
        7 => Effect::PixelSortV1 {
            threshold: 20 + random_value(state, 161) as u8,
            length: 1 + random_value(state, 10) as u8,
            seed,
        },
        8 => Effect::HorizontalPixelSort {
            interval: 5 + random_value(state, 116) as u8,
            seed,
        },
        9 => Effect::OffsetPixelSort {
            brightness: 1 + random_value(state, 10) as u8,
            distortion: 1 + random_value(state, 10) as u8,
            scanlines: random_value(state, 2) != 0,
            seed,
        },
        10 => Effect::FractalPixelDisperse {
            amount: 1 + random_value(state, 16) as u8,
            seed,
        },
        11 => Effect::DataAsSound {
            blend: 1 + random_value(state, 9) as u8,
            seed,
        },
        12 => Effect::RgbShiftFilter {
            mode: random_value(state, 4) as u8,
            amount: random_value(state, 61) as u8,
        },
        13 => Effect::ChromaticAberration {
            amount: 1 + random_value(state, 32) as u8,
        },
        14 => Effect::BlockDisplacement {
            block_size: 4 + random_value(state, 61) as u8,
            amount: 1 + random_value(state, 32) as u8,
            seed,
        },
        15 => Effect::ScanlineInterference {
            intensity: 10 + random_value(state, 81) as u8,
            spacing: 1 + random_value(state, 8) as u8,
            phase: random_value(state, 16) as u8,
        },
        16 => Effect::WaveWarp {
            amplitude: 2 + random_value(state, 46) as u8,
            wavelength: 16 + random_value(state, 177) as u16,
            phase: random_value(state, 16) as u8,
        },
        17 => Effect::VhsArtifacts {
            tracking: random_value(state, 80) as u8,
            jitter: random_value(state, 65) as u8,
            chroma_bleed: random_value(state, 32) as u8,
            dropout: random_value(state, 40) as u8,
            seed,
        },
        18 => Effect::PaletteDither {
            colors: 2 + random_value(state, 31) as u8,
            mode: random_value(state, 3) as u8,
        },
        19 => Effect::BitplaneShift {
            plane: random_value(state, 8) as u8,
            offset: random_value(state, 33) as i8 - 16,
            channels: 1 + random_value(state, 7) as u8,
        },
        20 => Effect::JpegArtifacts {
            quality: 5 + random_value(state, 91) as u8,
        },
        21 => Effect::RasterDatabend {
            amount: 1 + random_value(state, 100) as u8,
            seed,
        },
        _ => Effect::FeedbackEcho {
            offset_x: random_value(state, 41) as i16 - 20,
            offset_y: random_value(state, 41) as i16 - 20,
            opacity: 10 + random_value(state, 61) as u8,
        },
    }
}

fn worker_loop(
    commands: Receiver<WorkerCommand>,
    results: Sender<WorkerResult>,
    context: egui::Context,
) {
    while let Ok(command) = commands.recv() {
        let result = match command {
            WorkerCommand::Load(path) => {
                let result = load_media(&path).map(|media| (path, Arc::new(media)));
                WorkerResult::MediaLoaded(result)
            }
            WorkerCommand::Render {
                revision,
                media,
                frame_index,
                recipe,
                original,
            } => {
                let source = if let Some(video) = &media.video {
                    extract_video_frame(video, frame_index as u64).ok()
                } else {
                    media
                        .frames
                        .get(frame_index)
                        .map(|frame| frame.pixels.clone())
                };
                let Some(source) = source else { continue };
                let previous = if let Some(video) = &media.video {
                    frame_index
                        .checked_sub(1)
                        .and_then(|index| extract_video_frame(video, index as u64).ok())
                } else {
                    frame_index
                        .checked_sub(1)
                        .and_then(|index| media.frames.get(index).map(|f| f.pixels.clone()))
                };
                WorkerResult::PreviewRendered {
                    revision,
                    image: if original {
                        source
                    } else {
                        recipe.apply_with_previous(&source, previous.as_ref())
                    },
                }
            }
            WorkerCommand::Export {
                path,
                media,
                recipe,
                output_size,
            } => {
                let saved = if let Some(video) = &media.video {
                    save_processed_video(&path, video, &recipe, output_size)
                } else if media.frames.len() > 1 {
                    save_processed_gif_at_size(&path, &media, &recipe, Some(output_size))
                } else if let Some(frame) = media.frames.first() {
                    let processed = recipe.apply(&frame.pixels);
                    let resized = image::imageops::resize(
                        &processed,
                        output_size.0,
                        output_size.1,
                        image::imageops::FilterType::Lanczos3,
                    );
                    save_png(&path, &resized)
                } else {
                    Err("The selected media contains no frames".into())
                };
                WorkerResult::ExportFinished(saved.map(|()| format!("Saved {}", path.display())))
            }
        };

        if results.send(result).is_err() {
            break;
        }
        context.request_repaint();
    }
}

impl eframe::App for GlitchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_worker(ui.ctx());

        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !self.loading && !self.exporting,
                        egui::Button::new("Open image / GIF / video"),
                    )
                    .clicked()
                {
                    self.open_media();
                }
                if ui
                    .add_enabled(
                        self.media.is_some() && !self.exporting,
                        egui::Button::new("Export"),
                    )
                    .clicked()
                {
                    self.export();
                }
                if ui.button("Load composition").clicked() {
                    self.load_recipe();
                }
                if ui.button("Save composition").clicked() {
                    self.save_recipe();
                }
                ui.separator();
                ui.label("Glitcher");
            });
        });

        egui::Panel::left("effects")
            .resizable(false)
            .default_size(360.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.heading("Composition");
                        ui.horizontal(|ui| {
                            ui.label("Composition name");
                            ui.text_edit_singleline(&mut self.composition_name);
                        });
                        if ui.button("✧ Randomize composition").clicked() {
                            self.randomize_composition();
                        }
                        ui.collapsing("＋ Add effects", |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("+ Brightness").clicked() {
                                    self.add_effect(Effect::Brightness { amount: 24 });
                                }
                                if ui.button("+ Brightness filter").clicked() {
                                    self.add_effect(Effect::BrightnessScale { amount: 2 });
                                }
                                if ui.button("+ RGB shift").clicked() {
                                    self.add_effect(Effect::ChannelShift {
                                        red: 4,
                                        green: 0,
                                        blue: -4,
                                    });
                                }
                                if ui.button("+ Pixel slice").clicked() {
                                    self.add_effect(Effect::PixelSlice {
                                        amount: 6,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Pixel sort").clicked() {
                                    self.add_effect(Effect::PixelSort {
                                        threshold: 96,
                                        descending: false,
                                        vertical: false,
                                    });
                                }
                                if ui.button("+ Bit sort").clicked() {
                                    self.add_effect(Effect::BitSort {
                                        horizontal_interval: 3,
                                        vertical_interval: 1,
                                        distortion: 30,
                                    });
                                }
                                if ui.button("+ Vertical glitch").clicked() {
                                    self.add_effect(Effect::VerticalPixelGlitch { threshold: 50 });
                                }
                                if ui.button("+ Pixel sort V1").clicked() {
                                    self.add_effect(Effect::PixelSortV1 {
                                        threshold: 50,
                                        length: 5,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Horizontal sort").clicked() {
                                    self.add_effect(Effect::HorizontalPixelSort {
                                        interval: 75,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Offset sort").clicked() {
                                    self.add_effect(Effect::OffsetPixelSort {
                                        brightness: 5,
                                        distortion: 6,
                                        scanlines: false,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Fractal disperse").clicked() {
                                    self.add_effect(Effect::FractalPixelDisperse {
                                        amount: 6,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Data as sound").clicked() {
                                    self.add_effect(Effect::DataAsSound { blend: 5, seed: 42 });
                                }
                                if ui.button("+ RGB filter").clicked() {
                                    self.add_effect(Effect::RgbShiftFilter { mode: 0, amount: 5 });
                                }
                                if ui.button("+ Chromatic aberration").clicked() {
                                    self.add_effect(Effect::ChromaticAberration { amount: 8 });
                                }
                                if ui.button("+ Block displacement").clicked() {
                                    self.add_effect(Effect::BlockDisplacement {
                                        block_size: 16,
                                        amount: 12,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Scanline interference").clicked() {
                                    self.add_effect(Effect::ScanlineInterference {
                                        intensity: 35,
                                        spacing: 3,
                                        phase: 0,
                                    });
                                }
                                if ui.button("+ Wave / ripple").clicked() {
                                    self.add_effect(Effect::WaveWarp {
                                        amplitude: 18,
                                        wavelength: 90,
                                        phase: 0,
                                    });
                                }
                                if ui.button("+ VHS artifacts").clicked() {
                                    self.add_effect(Effect::VhsArtifacts {
                                        tracking: 35,
                                        jitter: 20,
                                        chroma_bleed: 16,
                                        dropout: 12,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Palette / dither").clicked() {
                                    self.add_effect(Effect::PaletteDither {
                                        colors: 12,
                                        mode: 1,
                                    });
                                }
                                if ui.button("+ Bitplane shift").clicked() {
                                    self.add_effect(Effect::BitplaneShift {
                                        plane: 5,
                                        offset: 8,
                                        channels: 5,
                                    });
                                }
                                if ui.button("+ JPEG artifacts").clicked() {
                                    self.add_effect(Effect::JpegArtifacts { quality: 28 });
                                }
                                if ui.button("+ Raster databend").clicked() {
                                    self.add_effect(Effect::RasterDatabend {
                                        amount: 30,
                                        seed: 42,
                                    });
                                }
                                if ui.button("+ Feedback echo").clicked() {
                                    self.add_effect(Effect::FeedbackEcho {
                                        offset_x: 8,
                                        offset_y: 5,
                                        opacity: 35,
                                    });
                                }
                                if self.media.as_ref().is_some_and(|media| {
                                    media.frames.len() > 1 || media.video.is_some()
                                }) && ui.button("+ Frame echo").clicked()
                                {
                                    self.add_effect(Effect::FrameEcho {
                                        shift_x: 4,
                                        shift_y: 0,
                                        opacity: 40,
                                    });
                                }
                            });
                        });

                        ui.horizontal(|ui| {
                            if ui.button("Reroll random effects").clicked() {
                                self.reroll_seeds();
                            }
                            if ui
                                .add_enabled(!self.history.is_empty(), egui::Button::new("Undo"))
                                .clicked()
                            {
                                self.undo();
                            }
                            if ui
                                .add_enabled(
                                    !self.redo_history.is_empty(),
                                    egui::Button::new("Redo"),
                                )
                                .clicked()
                            {
                                self.redo();
                            }
                            if ui
                                .add_enabled(
                                    !self.recipe.effects.is_empty(),
                                    egui::Button::new("Clear"),
                                )
                                .clicked()
                            {
                                self.remember_effects();
                                self.recipe.effects.clear();
                                self.invalidate_preview();
                            }
                        });
                        ui.separator();

                        let mut changed = false;
                        let mut drag_started = false;
                        let mut drag_stopped = false;
                        let mut remove_at = None;
                        let mut move_to = None;
                        let effects_before_edit = self.recipe.effects.clone();
                        let effects_len = self.recipe.effects.len();
                        let media_size = self
                            .media
                            .as_ref()
                            .and_then(|m| m.frames.first())
                            .map(|f| f.pixels.dimensions());
                        let effect_ui_generation = self.effect_ui_generation;
                        for (index, effect) in self.recipe.effects.iter_mut().enumerate() {
                            egui::CollapsingHeader::new(format!(
                                "{}  ·  {}×",
                                effect.effect.name(),
                                effect.iterations
                            ))
                            .id_salt(("effect-settings", effect_ui_generation, index))
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.push_id(index, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .selectable_label(
                                                self.selection_target == Some(index),
                                                effect.effect.name(),
                                            )
                                            .clicked()
                                        {
                                            self.selection_target = Some(index);
                                        }
                                        match &mut effect.effect {
                                            Effect::Brightness { amount } => {
                                                let response =
                                                    ui.add(egui::Slider::new(amount, -255..=255));
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                            }
                                            Effect::BrightnessScale { amount } => {
                                                let response = ui.add(
                                                    egui::Slider::new(amount, -10..=10)
                                                        .text("scale / 10"),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                            }
                                            Effect::ChannelShift { red, green, blue } => {
                                                let response = ui.add(
                                                    egui::DragValue::new(red)
                                                        .range(-64..=64)
                                                        .prefix("R "),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                                let response = ui.add(
                                                    egui::DragValue::new(green)
                                                        .range(-64..=64)
                                                        .prefix("G "),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                                let response = ui.add(
                                                    egui::DragValue::new(blue)
                                                        .range(-64..=64)
                                                        .prefix("B "),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                            }
                                            Effect::PixelSlice { amount, .. } => {
                                                let response = ui.add(
                                                    egui::Slider::new(amount, 1..=9).text("amount"),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                            }
                                            Effect::PixelSort {
                                                threshold,
                                                descending,
                                                vertical,
                                            } => {
                                                let response = ui.add(
                                                    egui::Slider::new(threshold, 0..=255)
                                                        .text("threshold"),
                                                );
                                                capture_edit_response(
                                                    &response,
                                                    &mut changed,
                                                    &mut drag_started,
                                                    &mut drag_stopped,
                                                );
                                                changed |=
                                                    ui.checkbox(descending, "Descending").changed();
                                                changed |=
                                                    ui.checkbox(vertical, "Vertical").changed();
                                            }
                                            Effect::BitSort {
                                                horizontal_interval,
                                                vertical_interval,
                                                distortion,
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(
                                                            horizontal_interval,
                                                            1..=100,
                                                        )
                                                        .text("X interval"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(
                                                            vertical_interval,
                                                            1..=100,
                                                        )
                                                        .text("Y interval"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(distortion, 0..=255)
                                                            .text("distortion"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::VerticalPixelGlitch { threshold } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(threshold, 0..=255)
                                                            .text("threshold"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::PixelSortV1 {
                                                threshold, length, ..
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(threshold, 0..=255)
                                                            .text("threshold"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(length, 1..=10)
                                                            .text("length"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::HorizontalPixelSort { interval, .. } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(interval, 1..=150)
                                                            .text("interval"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::OffsetPixelSort {
                                                brightness,
                                                distortion,
                                                scanlines,
                                                ..
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(brightness, 1..=10)
                                                            .text("brightness"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(distortion, 1..=10)
                                                            .text("distortion"),
                                                    )
                                                    .changed();
                                                changed |=
                                                    ui.checkbox(scanlines, "Scanlines").changed();
                                            }
                                            Effect::FractalPixelDisperse { amount, .. } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amount, 1..=20)
                                                            .text("amount"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::DataAsSound { blend, .. } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(blend, 1..=9)
                                                            .text("blend"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::RgbShiftFilter { mode, amount } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(mode, 0..=3)
                                                            .text("mode (RGB/Vibrance)"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amount, 0..=100)
                                                            .text("amount"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::ChromaticAberration { amount } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amount, 0..=64)
                                                            .text("separation px"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::BlockDisplacement {
                                                block_size,
                                                amount,
                                                ..
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(block_size, 2..=128)
                                                            .text("block px"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amount, 0..=128)
                                                            .text("max offset"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::ScanlineInterference {
                                                intensity,
                                                spacing,
                                                phase,
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(intensity, 0..=100)
                                                            .text("intensity"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(spacing, 1..=16)
                                                            .text("spacing"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(phase, 0..=15)
                                                            .text("phase"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::WaveWarp {
                                                amplitude,
                                                wavelength,
                                                phase,
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amplitude, 0..=128)
                                                            .text("wave px"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(wavelength, 2..=512)
                                                            .text("wavelength"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(phase, 0..=15)
                                                            .text("phase"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::VhsArtifacts {
                                                tracking,
                                                jitter,
                                                chroma_bleed,
                                                dropout,
                                                ..
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(tracking, 0..=100)
                                                            .text("tracking"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(jitter, 0..=100)
                                                            .text("jitter"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(chroma_bleed, 0..=64)
                                                            .text("color bleed"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(dropout, 0..=100)
                                                            .text("dropout"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::PaletteDither { colors, mode } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(colors, 2..=32)
                                                            .text("colors"),
                                                    )
                                                    .changed();
                                                egui::ComboBox::from_id_salt(("dither", index))
                                                    .selected_text(match *mode {
                                                        1 => "Bayer",
                                                        2 => "Floyd–Steinberg",
                                                        _ => "None",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        changed |= ui
                                                            .selectable_value(mode, 0, "None")
                                                            .changed();
                                                        changed |= ui
                                                            .selectable_value(mode, 1, "Bayer")
                                                            .changed();
                                                        changed |= ui
                                                            .selectable_value(
                                                                mode,
                                                                2,
                                                                "Floyd–Steinberg",
                                                            )
                                                            .changed();
                                                    });
                                            }
                                            Effect::BitplaneShift {
                                                plane,
                                                offset,
                                                channels,
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(plane, 0..=7)
                                                            .text("bit plane"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(offset, -64..=64)
                                                            .text("offset px"),
                                                    )
                                                    .changed();
                                                for (bit, label) in
                                                    [(1u8, "R"), (2u8, "G"), (4u8, "B")]
                                                {
                                                    let mut enabled = *channels & bit != 0;
                                                    if ui.checkbox(&mut enabled, label).changed() {
                                                        if enabled {
                                                            *channels |= bit;
                                                        } else {
                                                            *channels &= !bit;
                                                        }
                                                        changed = true;
                                                    }
                                                }
                                            }
                                            Effect::JpegArtifacts { quality } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(quality, 1..=100)
                                                            .text("JPEG quality"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::RasterDatabend { amount, .. } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(amount, 1..=100)
                                                            .text("corruption"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::FeedbackEcho {
                                                offset_x,
                                                offset_y,
                                                opacity,
                                            } => {
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(offset_x, -128..=128)
                                                            .text("X offset"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(offset_y, -128..=128)
                                                            .text("Y offset"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(opacity, 0..=100)
                                                            .text("opacity"),
                                                    )
                                                    .changed();
                                            }
                                            Effect::FrameEcho {
                                                shift_x,
                                                shift_y,
                                                opacity,
                                            } => {
                                                ui.label("Previous GIF frame");
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(shift_x, -64..=64)
                                                            .text("X shift"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(shift_y, -64..=64)
                                                            .text("Y shift"),
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .add(
                                                        egui::Slider::new(opacity, 0..=90)
                                                            .text("opacity"),
                                                    )
                                                    .changed();
                                            }
                                        }
                                        changed |= ui
                                            .add(
                                                egui::Slider::new(&mut effect.iterations, 1..=25)
                                                    .text("repeats"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        egui::ComboBox::from_id_salt(("content-mask", index))
                                            .selected_text(match effect.content_mask {
                                                ContentMask::None => "All pixels",
                                                ContentMask::Highlights => "Highlights mask",
                                                ContentMask::Shadows => "Shadows mask",
                                                ContentMask::Edges => "Edge mask",
                                            })
                                            .show_ui(ui, |ui| {
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut effect.content_mask,
                                                        ContentMask::None,
                                                        "All pixels",
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut effect.content_mask,
                                                        ContentMask::Highlights,
                                                        "Highlights",
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut effect.content_mask,
                                                        ContentMask::Shadows,
                                                        "Shadows",
                                                    )
                                                    .changed();
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut effect.content_mask,
                                                        ContentMask::Edges,
                                                        "Edges",
                                                    )
                                                    .changed();
                                            });
                                        let mut selected = effect.selection.is_some();
                                        if ui
                                            .checkbox(&mut selected, "Limit to rectangle")
                                            .changed()
                                        {
                                            effect.selection = if selected {
                                                Some(Region {
                                                    x: 0,
                                                    y: 0,
                                                    width: media_size
                                                        .map_or(1, |s| (s.0 / 2).max(1)),
                                                    height: media_size
                                                        .map_or(1, |s| (s.1 / 2).max(1)),
                                                    points: vec![],
                                                })
                                            } else {
                                                None
                                            };
                                            changed = true;
                                            if selected {
                                                self.selection_target = Some(index);
                                            }
                                        }
                                        if let (Some(region), Some((width, height))) =
                                            (&mut effect.selection, media_size)
                                        {
                                            ui.label("x");
                                            changed |= ui
                                                .add(
                                                    egui::DragValue::new(&mut region.x)
                                                        .range(0..=width.saturating_sub(1)),
                                                )
                                                .changed();
                                            ui.label("y");
                                            changed |= ui
                                                .add(
                                                    egui::DragValue::new(&mut region.y)
                                                        .range(0..=height.saturating_sub(1)),
                                                )
                                                .changed();
                                            changed |= ui
                                                .add(
                                                    egui::DragValue::new(&mut region.width)
                                                        .range(1..=width)
                                                        .prefix("w "),
                                                )
                                                .changed();
                                            changed |= ui
                                                .add(
                                                    egui::DragValue::new(&mut region.height)
                                                        .range(1..=height)
                                                        .prefix("h "),
                                                )
                                                .changed();
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui.small_button("↑").clicked() && index > 0 {
                                            move_to = Some((index, index - 1));
                                        }
                                        if ui.small_button("↓").clicked() && index + 1 < effects_len
                                        {
                                            move_to = Some((index, index + 1));
                                        }
                                        if ui.small_button("×").clicked() {
                                            remove_at = Some(index);
                                        }
                                    });
                                });
                            });
                        }

                        if drag_started && self.effect_edit_snapshot.is_none() {
                            self.effect_edit_snapshot = Some(effects_before_edit.clone());
                        }
                        if drag_stopped {
                            if let Some(snapshot) = self.effect_edit_snapshot.take() {
                                if snapshot != self.recipe.effects {
                                    self.push_history(snapshot);
                                    changed = true;
                                }
                            } else if changed {
                                self.push_history(effects_before_edit);
                            }
                        } else if changed && self.effect_edit_snapshot.is_none() {
                            self.push_history(effects_before_edit);
                        }

                        if let Some(index) = remove_at {
                            self.remember_effects();
                            self.recipe.effects.remove(index);
                            changed = true;
                        } else if let Some((from, to)) = move_to {
                            self.remember_effects();
                            self.recipe.effects.swap(from, to);
                            changed = true;
                        }
                        if changed {
                            self.invalidate_preview();
                        }
                    });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            if self.loading {
                ui.spinner();
            }

            if let Some(media) = self.media.clone() {
                let frame_count = media.video.as_ref().map_or(media.frames.len(), |video| {
                    video.frame_count.min(usize::MAX as u64) as usize
                });
                let (width, height) = (
                    media.frames[0].pixels.width(),
                    media.frames[0].pixels.height(),
                );
                ui.horizontal(|ui| {
                    ui.label(format!("Source · {width} × {height}"));
                    if let Some(video) = &media.video {
                        ui.label(format!(
                            "Video · {:.2} fps · {:.1} sec",
                            video.fps, video.duration_secs
                        ));
                    } else if media.frames.len() > 1 {
                        ui.label(format!("Animated GIF · {} frames", media.frames.len()));
                    }
                });
                ui.collapsing(
                    format!(
                        "Export size · {} × {}",
                        self.export_width, self.export_height
                    ),
                    |ui| {
                        show_export_size_controls(
                            ui,
                            &mut self.export_width,
                            &mut self.export_height,
                            width,
                            height,
                        );
                    },
                );
                if frame_count > 1 {
                    ui.horizontal(|ui| {
                        let changed = ui
                            .add(
                                egui::Slider::new(&mut self.frame_index, 0..=frame_count - 1)
                                    .text("Preview frame"),
                            )
                            .changed();
                        ui.label(format!("{}/{}", self.frame_index + 1, frame_count));
                        if changed {
                            self.invalidate_preview();
                        }
                    });
                }

                ui.horizontal(|ui| {
                    let mut comparison_changed = false;
                    comparison_changed |= ui
                        .selectable_value(&mut self.show_original, true, "Before")
                        .changed();
                    comparison_changed |= ui
                        .selectable_value(&mut self.show_original, false, "After")
                        .changed();
                    ui.separator();
                    if ui.button("−").on_hover_text("Zoom out").clicked() {
                        self.adjust_zoom(0.8);
                    }
                    if ui.button("+").on_hover_text("Zoom in").clicked() {
                        self.adjust_zoom(1.25);
                    }
                    if ui.button("Fit").clicked() {
                        self.zoom_factor = 0.0;
                    }
                    if ui.button("100%").clicked() {
                        self.zoom_factor = 1.0;
                    }
                    ui.label(if self.zoom_factor == 0.0 {
                        "Fit".into()
                    } else {
                        format!("{:.0}%", self.zoom_factor * 100.0)
                    });
                    ui.separator();
                    ui.selectable_value(&mut self.freehand_selection, false, "Rectangle mask");
                    ui.selectable_value(&mut self.freehand_selection, true, "Freehand mask");
                    if comparison_changed {
                        self.invalidate_preview();
                    }
                });

                self.request_preview();
                if let Some(texture) = self.preview.clone() {
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let image = egui::Image::new(&texture);
                            let image = if self.zoom_factor == 0.0 {
                                image.max_size(ui.available_size()).shrink_to_fit()
                            } else {
                                image.fit_to_original_size(self.zoom_factor)
                            };
                            let response = ui.add(image.sense(egui::Sense::click_and_drag()));
                            let image_rect = response.rect;
                            let to_pixel = |pos: egui::Pos2| -> (u32, u32) {
                                let x = ((pos.x - image_rect.left()) / image_rect.width().max(1.0)
                                    * width as f32)
                                    .floor()
                                    .clamp(0.0, width.saturating_sub(1) as f32)
                                    as u32;
                                let y = ((pos.y - image_rect.top()) / image_rect.height().max(1.0)
                                    * height as f32)
                                    .floor()
                                    .clamp(0.0, height.saturating_sub(1) as f32)
                                    as u32;
                                (x, y)
                            };
                            if let Some(index) = self
                                .selection_target
                                .filter(|i| *i < self.recipe.effects.len())
                            {
                                if response.drag_started() {
                                    if let Some(pos) = response.interact_pointer_pos() {
                                        self.remember_effects();
                                        let p = to_pixel(pos);
                                        self.selection_drag_start = Some(p);
                                        self.recipe.effects[index].selection = Some(Region {
                                            x: p.0,
                                            y: p.1,
                                            width: 1,
                                            height: 1,
                                            points: if self.freehand_selection {
                                                vec![p]
                                            } else {
                                                vec![]
                                            },
                                        });
                                    }
                                }
                                if response.dragged() {
                                    if let (Some(start), Some(pos)) =
                                        (self.selection_drag_start, response.interact_pointer_pos())
                                    {
                                        let end = to_pixel(pos);
                                        if let Some(region) =
                                            self.recipe.effects[index].selection.as_mut()
                                        {
                                            if self.freehand_selection
                                                && region.points.last().is_none_or(|last| {
                                                    last.0.abs_diff(end.0) + last.1.abs_diff(end.1)
                                                        > 2
                                                })
                                            {
                                                region.points.push(end);
                                            }
                                            let min_x = region
                                                .points
                                                .iter()
                                                .map(|p| p.0)
                                                .chain([start.0, end.0])
                                                .min()
                                                .unwrap_or(start.0);
                                            let max_x = region
                                                .points
                                                .iter()
                                                .map(|p| p.0)
                                                .chain([start.0, end.0])
                                                .max()
                                                .unwrap_or(end.0);
                                            let min_y = region
                                                .points
                                                .iter()
                                                .map(|p| p.1)
                                                .chain([start.1, end.1])
                                                .min()
                                                .unwrap_or(start.1);
                                            let max_y = region
                                                .points
                                                .iter()
                                                .map(|p| p.1)
                                                .chain([start.1, end.1])
                                                .max()
                                                .unwrap_or(end.1);
                                            region.x = min_x;
                                            region.y = min_y;
                                            region.width = max_x - min_x + 1;
                                            region.height = max_y - min_y + 1;
                                        }
                                        self.invalidate_preview();
                                    }
                                }
                                if response.drag_stopped() {
                                    self.selection_drag_start = None;
                                    self.invalidate_preview();
                                }
                                if let Some(region) = self.recipe.effects[index].selection.as_ref()
                                {
                                    let scale_x = image_rect.width() / width as f32;
                                    let scale_y = image_rect.height() / height as f32;
                                    let rect = egui::Rect::from_min_max(
                                        egui::pos2(
                                            image_rect.left() + region.x as f32 * scale_x,
                                            image_rect.top() + region.y as f32 * scale_y,
                                        ),
                                        egui::pos2(
                                            image_rect.left()
                                                + (region.x + region.width) as f32 * scale_x,
                                            image_rect.top()
                                                + (region.y + region.height) as f32 * scale_y,
                                        ),
                                    );
                                    if region.points.len() > 2 {
                                        let points = region
                                            .points
                                            .iter()
                                            .map(|p| {
                                                egui::pos2(
                                                    image_rect.left() + p.0 as f32 * scale_x,
                                                    image_rect.top() + p.1 as f32 * scale_y,
                                                )
                                            })
                                            .collect::<Vec<_>>();
                                        ui.painter().add(egui::Shape::closed_line(
                                            points,
                                            egui::Stroke::new(2.0, egui::Color32::LIGHT_RED),
                                        ));
                                    } else {
                                        ui.painter().rect_filled(
                                            rect,
                                            0.0,
                                            egui::Color32::from_rgba_unmultiplied(255, 40, 40, 35),
                                        );
                                        ui.painter().rect_stroke(
                                            rect,
                                            0.0,
                                            egui::Stroke::new(2.0, egui::Color32::LIGHT_RED),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                }
                            }
                        });
                    if self.zoom_factor != 0.0 {
                        ui.label("Pan with the scroll bars or mouse wheel.");
                    }
                } else {
                    ui.centered_and_justified(|ui| {
                        if self.loading || self.preview_pending.is_some() {
                            ui.spinner();
                        } else {
                            ui.label("Preparing preview…");
                        }
                    });
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("Open an image to start making glitches.");
                });
            }
        });

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(&self.status);
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1080.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Glitcher",
        options,
        Box::new(|creation_context| {
            Ok(Box::new(GlitchApp::new(creation_context.egui_ctx.clone())))
        }),
    )
}
