# Glitcher

Glitcher is a native desktop tool for creating repeatable glitch art from still images, animated GIFs, and full video clips. It runs on Windows, Linux, and macOS.

## Downloads

Tagged GitHub releases provide ready-to-run packages:

- **Windows x64:** `Glitcher-windows-x64.zip` — extract and launch `glitcher.exe`.
- **Linux x64 / ARM64:** `Glitcher-linux-*.tar.gz` — extract, then launch `./glitcher`.
- **macOS Intel / Apple Silicon:** `Glitcher-macos-*.zip` — extract and open `Glitcher.app`.

Linux binaries are built on Ubuntu 22.04 to support a broad range of distributions. Linux still needs compatible system desktop libraries (X11/Wayland and their usual dependencies). macOS packages are not signed or notarized; on first launch, use Finder’s **Open** command from the app’s context menu if Gatekeeper blocks it.

The GitHub Actions **Build Glitcher** workflow also publishes per-platform artifacts for each successful build. End users do not need Rust, Maven, or a JDK.

## Features

- Open PNG, JPEG, animated GIF, and video files (MP4, MOV, MKV, WebM, AVI, M4V, MPG/MPEG, and WMV).
- Create editable compositions from 23 image effects, including pixel sorting, RGB shifts, scanlines, wave warp, VHS artifacts, dithering, bitplane shifts, JPEG artifacts, raster databend, and feedback echo. Frame echo is an additional temporal effect for animated media.
- Randomize 3–8 effect compositions, adjust the randomized settings, and reorder, remove, clear, undo, or redo effect layers.
- Use rectangular or freehand selections and highlight, shadow, or edge masks.
- Preview GIF and video frames, toggle before/after, zoom, and pan.
- Export images as PNG, animations as GIF, and full video clips as MP4. Choose source size, HD, Full HD, 2K, 4K, or custom dimensions.
- Save and reload named compositions (`.gkc`), including ordered effects, settings, masks, and selections.
- Process video frame by frame instead of loading an entire clip into memory; include source audio in MP4 exports when present (encoded as AAC).
- Add previous-frame echo to GIFs and video. This is a temporal effect simulation; true compressed-video datamoshing is not included.

## Save, export, and share

1. Open an image, GIF, or video. The composition name starts with the media filename; edit it in the **Composition name** field.
2. Adjust the effects. **Add effects** and individual effect settings are collapsible so the preview stays in view.
3. Open **Export size** to select a preset or enter custom dimensions. The aspect ratio stays locked and the preview remains at source size.
4. Click **Export** and choose the destination. Still images save as PNG, GIFs as GIF, and video clips as MP4.
5. Click **Save composition** to save a named `.gkc` file. Share it with someone else; they can open their own media and use **Load composition** to apply the same settings. The composition does not include the source media.

Video support uses FFmpeg. Glitcher looks for `ffmpeg` and `ffprobe` on `PATH` or beside the app. Without these tools, image and GIF features remain available, but video import/export is unavailable. MP4 export needs an FFmpeg build with H.264 (`libx264`) and AAC support. The platform packages do not bundle FFmpeg.

GitHub Actions builds downloadable packages for Windows x64, Linux x64 and ARM64, and macOS Intel and Apple Silicon.

## Project layout

- `native/` — Glitcher desktop application and media processing engine.
- `docs/` — installation, editing, and video guides.
- `archive/java-legacy/` — original Java/JavaFX implementation, retained for historical reference and excluded from language statistics. It is not part of the active app or release builds.
- `CHANGELOG.md` — release history.
- `GLITCH_ART_RESEARCH.md` and `GLITCH_STYLE_ROADMAP.md` — research and ideas for future effect families.

Start with the [user guide](docs/USER_GUIDE.md), [installation guide](docs/INSTALLATION.md), or [video guide](docs/VIDEO.md).

Video uses FFmpeg as an optional external runtime so the core application bundle stays small.

Licensed under GPL-3.0-or-later. See [LICENSE](LICENSE).
