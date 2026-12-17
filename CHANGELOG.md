# Changelog

Not yet released. This draft records the Glitcher foundation prepared for the first revived release.

## 0.1.0 — foundation preview

- Rebuilt the active desktop application in Rust with a dark, collapsible interface.
- Added editable image effects, random compositions, selections, content masks, undo/redo, and named `.gkc` compositions.
- Added PNG and GIF import/export, GIF frame preview, and FFmpeg-based full-clip video import/export.
- Added output-resolution presets and custom sizing.
- Configured CI packaging for Windows x64, Linux x64/ARM64, and macOS Intel/Apple Silicon; published artifacts still need to be verified from a GitHub Actions run.
- Kept the former Java implementation in the repository as migration reference code.

## Known limitations

- Video preview is frame scrubbing; there is no play/pause, real-time processing, or timeline keyframing.
- A video export applies one fixed composition to the full clip. True compressed-video datamoshing is not implemented.
- Video features require external FFmpeg and ffprobe; packages do not bundle them.
- macOS app bundles are not signed or notarized. Linux packages require compatible desktop system libraries.
