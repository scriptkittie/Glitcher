# Glitcher style roadmap

Glitcher is a native Rust editor for still images, GIFs, and video. Its current effect library covers 23 image effects plus temporal frame echo. Effects have editable settings, ordering, repeat counts, seeds where applicable, region selections, and content masks.

For technique definitions, art/history context, and citations, see [GLITCH_ART_RESEARCH.md](GLITCH_ART_RESEARCH.md). For current user-facing limits, see [docs/VIDEO.md](docs/VIDEO.md).

## Current foundation

- Pixel sorting and slicing, bit sorting, fractal dispersion, data-as-sound, brightness and RGB operations, channel separation, block displacement, and scanline interference.
- Wave/ripple warp, VHS artifacts, palette reduction and dithering, bitplane shift, JPEG re-encoding artifacts, decoded-pixel raster databending, spatial feedback, and previous-frame echo.
- PNG/JPEG still images, GIF animation, FFmpeg-based video import/export, output sizing, editable `.gkc` compositions, masks, and before/after frame preview.

Video preview currently scrubs individual frames. Export applies one fixed effect composition to the full clip. There is no live playback, parameter keyframing, or true compressed-video datamoshing.

## Next product priorities

1. **Video playback and time-based editing.** Add a play/pause transport and timeline keyframes for effect settings, seeds, and composition transitions. Make preview and exported timing follow the same rules.
2. **Compositions and presets.** Add editable looks such as VHS/broadcast, RGB split, corrupted signal, and retro palette. Add seed locking and reroll one effect without changing the others.
3. **Analog and optical details.** Add scanline jitter/phase motion, sync tear, phosphor persistence, slit-scan, lens warps, and repeatable material-like noise controls.
4. **Animation/export controls.** Add loop and frame-rate controls for GIF, clarify audio encoding, and benchmark long clips and large frame sizes.
5. **True codec corruption.** Treat MPEG datamoshing as a separate expert feature that operates on encoded video data. Keep it distinct from frame echo, optical-flow remapping, and other pixel-space simulations.

## Design principles

- Keep presets editable and the source media unchanged.
- Keep random effects reproducible; make reroll scope obvious.
- Label simulations honestly when they do not alter an analog signal or compressed codec data.
- Preserve recognizable image structure where an effect's purpose permits it, and give users a strength control.
- Keep the preview responsive and process video as a stream. Profile before adding complex node-graph UI.
- Document which effects can vary over time and how preview and final export resolve keyframes.
