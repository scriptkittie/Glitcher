# Glitch art: research map and product opportunities

## What the term covers

There is no single agreed visual definition or fixed list of glitch-art styles. The term is used for work that exposes, imitates, or deliberately redirects the failures and conventions of a medium. The result can be an accidental error, a controlled operation, a performance with unstable equipment, or a simulation of one of those processes. Researchers and artists distinguish methods by where the intervention happens: capture device, signal or hardware, file/codec, decoded pixels, time, or interface. Those categories overlap; they are a working map, not a canonical taxonomy. Rosa Menkman emphasizes the role of a medium's file syntax and process, while scholarship describes glitch as a break in an expected flow of information that can expose how a medium works. [Menkman, *A Vernacular of File Formats*](https://beyondresolution.info/A-Vernacular-of-File-Formats-1), [Kemper, “Glitch, the Post-digital Aesthetic of Failure”](https://journals.sagepub.com/doi/10.1177/13675494211060537), [“Notes on Glitch,” *World Picture*](https://worldpicturejournal.com/article/notes-on-glitch/).

This distinction matters for Glitcher: an RGB split can imitate a look associated with a bad signal, but it is not the same process as corrupting a video codec or distorting a television signal. The app should label simulations clearly and preserve non-destructive, editable controls.

## Technique and style map

| Family | What is manipulated | Recognizable looks | Good Glitcher direction |
|---|---|---|---|
| **Analog signal and prepared display** | Television/video signal, magnetic field, feedback circuit, or video synthesizer | Wavy geometry, rolling sync, unstable color, feedback tunnels, abstract bands | Glitcher currently offers clearly labeled pixel-space simulations such as wave warp, VHS artifacts, scanline interference, and feedback echo. Future work could add sync tear, channel phase, and phosphor persistence. Software effects cannot reproduce a physical CRT or circuit. Nam June Paik's *Magnet TV* physically changed a television signal with a magnet. [Whitney Museum, *Magnet TV*](https://whitney.org/collection/works/6139), [Smithsonian American Art Museum, Paik archive](https://americanart.si.edu/research/paik/highlights). |
| **Point-of-capture distortion** | Scanner, camera sensor, depth camera, or other acquisition device | Stretched/duplicated subjects, sliced movement, skewed geometry, missing depth fragments | A *scanner drag / slit-scan* effect can simulate row-by-row capture and movement. A later 3-D branch could bend point clouds or meshes. Penn State's *Glitching Form* documents line-by-line scanner distortion and Kinect depth-capture experiments. [Penn State, *Glitching Form*](https://bpb-us-e1.wpmucdn.com/sites.psu.edu/dist/1/67547/files/2020/10/MAKE3D-glitching_form.pdf). |
| **File/data bending** | Bytes or structured values in an image, audio, video, font, document, or 3-D file | Strange bands, palette shifts, color leaks, malformed geometry, noise | The current raster-databend effect changes decoded pixels, not source-file bytes. A future experimental file-bending tool should operate on safe copies, expose byte ranges and operations, and preserve recovery options. [Penn State, databending definition and OBJ exercise](https://bpb-us-e1.wpmucdn.com/sites.psu.edu/dist/1/67547/files/2020/10/MAKE3D-glitching_form.pdf), [World Picture, “Notes on Glitch”](https://worldpicturejournal.com/article/notes-on-glitch/). |
| **Compression and codec corruption** | JPEG blocks/quantization, image-file format structure, or compressed video frame data | Macroblocks, ringing, color smears, block boundaries, liquid movement | Glitcher has a JPEG re-encoding artifact effect for decoded still images. True compressed-video datamoshing remains a separate codec-level feature. Menkman's work compares errors across formats to reveal their internal organizations. [Menkman, *A Vernacular of File Formats*](https://beyondresolution.info/A-Vernacular-of-File-Formats-1). |
| **Decoded pixel/raster operations** | Pixel order, channel values, rows, columns, blocks, masks, or color palettes | Pixel sorting streaks, channel separation, block shifts, scanlines, palette collapse | This is Glitcher's current core: pixel sorting, wave warp, per-channel shifts, bitplanes, palette dithering, JPEG artifacts, raster databending, and selection/content masks. These are editable pixel operations and are not source-file corruption. |
| **Temporal/video corruption** | Frame order, inter-frame prediction, motion vectors, repeated/omitted frames, or optical flow | Melting between scenes, trails, stutter, feedback, frozen motion, temporal tearing | Glitcher can preview selected video/GIF frames and apply frame echo during whole-clip export. It does not yet provide video playback or time-varying effect keyframes. True datamoshing changes compressed motion data; frame echo and optical-flow methods are pixel-space simulations. [ACM SIGGRAPH Asia 2023, *Datamoshing with Optical Flow*](https://yaksoy.github.io/papers/SIGa23p-Datamosh.pdf), [LACMA, “Datamoshing Surrealism”](https://unframed.lacma.org/node/1055). |
| **Software/interface/network glitches** | HTML/CSS rendering, fonts, interface state, text encoding, application errors, web imagery | Broken layout, ghost text, missing glyphs, duplicated UI, corrupted typography | A *web/software artifact* family could produce text ghosting, glyph substitution, baseline drift, broken-grid layout, and faux error overlays. Actual network or website glitches need a live-capture/workflow tool, not just a pixel filter. The *World Picture* essay surveys glitched fonts, wikis, operating systems, and files as related practices. [“Notes on Glitch,” *World Picture*](https://worldpicturejournal.com/article/notes-on-glitch/). |
| **Algorithmic and generative failure** | Feedback loops, recursion, sorting rules, random seeds, unstable parameters | Recursive echoes, fractal trails, repeated geometry, ordered chaos | Add feedback/echo, attractor-like displacement, and reproducible procedural fields with lockable seeds. Make it easy to save the parameter set and rerun it. |
| **Hybrid and material work** | A digital glitch translated into weaving, print, sculpture, or another physical process | Pixels as stitches/tiles, corrupted imagery as texture or object | Not an image filter, but useful product direction: add large-format export, tiling, palette constraints, and print-friendly masks. Qualeasha Wood's practice combines glitch/data-moshing with weaving and tufting, showing how the visual language can cross materials and carry meaning beyond a preset effect. [Wallpaper, profile of Qualeasha Wood](https://www.wallpaper.com/art/exhibitions-shows/qualeasha-wood-london-2025). |

## Glitch-art looks and techniques

These names describe user-facing looks and product directions; they are not a claim that every item is implemented. Glitcher currently includes wave/ripple, VHS, scanline, palette/dither, bitplane, JPEG artifact, raster-pixel, feedback, and frame-echo effects. Future items remain distinguishable from these current features in the roadmap.

### Analog / broadcast

- VHS tracking tear and head-switching noise
- Horizontal sync roll and vertical hold drift
- Chroma bleed and color-under smearing
- Composite-video dot crawl and cross-color interference
- CRT phosphor persistence, scanline mask, and subtle barrel curvature
- Tape dropout, head clogs, and intermittent snow
- Feedback echo, recursive monitor trails, and signal phase shifts

### Digital / compression

- JPEG macroblock and quantization corruption
- DCT/ringing halos and chroma subsampling bleed
- Bitplane separation, bit flips, and channel-byte shifts
- Palette collapse, indexed-color errors, and ordered/random dithering
- File-header/metadata perturbation on a duplicate, with safe bounds and recovery
- Digital block freeze, data loss bands, and buffer-repeat artifacts

### Raster / geometric

- Wave, ripple, and displacement-map warps
- Slit-scan and scanner-drag simulation
- Directional smear, row/column tear, and segment duplication
- Mosaic/tile shuffling and localized block rotation
- Kaleidoscope/mirror folding and recursive tiling
- Edge-, hue-, luminance-, or hand-mask-controlled sorting/displacement

### Temporal / motion (GIF and full-clip video processing are available; real-time playback is future work)

- Frame echo, frame blending, stutter, and hold/drop
- Optical-flow smear and motion-vector displacement
- I-frame/P-frame datamoshing (true codec mode)
- Cross-clip motion transfer (optical-flow simulation)
- Temporal channel separation and rolling scanline phase
- Loop seams, reverse fragments, and frame-order shuffles

### Typography / interface

- Ghosted or offset text layers, baseline tearing, and glyph swaps
- Font/bitmap glyph corruption and ASCII/character-map rendering
- Broken grid, missing UI panels, duplicate interface layers, faux error codes
- Poster/layout preset that keeps essential text readable while distorting a selected layer

## Recommended roadmap for Glitcher

1. **Add video playback and time-based editing.** Build a play/pause transport and timeline keyframes for effect parameters and composition transitions. Preview and export must use the same timing rules.
2. **Make compositions easier to explore.** Add editable VHS/broadcast and retro-palette presets, seed locking, and single-effect rerolling.
3. **Expand analog and capture-style controls.** Add sync tear, phosphor persistence, slit-scan, and richer tape jitter/noise controls, clearly marked as simulations where applicable.
4. **Improve animation delivery.** Add GIF loop/frame-rate controls and measure export time and working memory on long, high-resolution clips.
5. **Keep true datamoshing separate.** It requires editing compressed video data. Do not conflate it with the existing frame-echo effect or any future optical-flow simulation. [Careaga et al., 2023](https://yaksoy.github.io/papers/SIGa23p-Datamosh.pdf).

## Sources and what they support

- [Rosa Menkman, *A Vernacular of File Formats*](https://beyondresolution.info/A-Vernacular-of-File-Formats-1): artist's primary account of comparing similar errors across compressed file formats, and the project archive.
- [Whitney Museum, Nam June Paik, *Magnet TV*](https://whitney.org/collection/works/6139): institutional description of physically distorting a broadcast image with a magnet and viewer interaction.
- [Smithsonian American Art Museum, Nam June Paik archive highlights](https://americanart.si.edu/research/paik/highlights): prepared TVs, video synthesis, closed-circuit feedback, and Paik's broader media practice.
- [Penn State, *Glitching Form* (PDF)](https://bpb-us-e1.wpmucdn.com/sites.psu.edu/dist/1/67547/files/2020/10/MAKE3D-glitching_form.pdf): educational research resource on point-of-capture distortion, scanner movement, 3-D scanning, and databending.
- [“Notes on Glitch,” *World Picture*](https://worldpicturejournal.com/article/notes-on-glitch/): scholarly account of related practices including circuit bending, file alteration, sound/image cross-editing, fonts, wikis, and software.
- [Jakko Kemper, “Glitch, the Post-digital Aesthetic of Failure and Twenty-First-Century Media”](https://journals.sagepub.com/doi/10.1177/13675494211060537): scholarly context for glitch as disruption, failure, mediation, and a broader post-digital aesthetic.
- [Careaga, Reddy, and Aksoy, “Datamoshing with Optical Flow,” ACM SIGGRAPH Asia 2023](https://yaksoy.github.io/papers/SIGa23p-Datamosh.pdf): distinguishes MPEG motion-data datamoshing from an optical-flow remapping method.
- [LACMA, “Datamoshing Surrealism”](https://unframed.lacma.org/node/1055): museum interview context on datamosh artifacts and scene/keyframe manipulation.
- [Wallpaper, Qualeasha Wood profile](https://www.wallpaper.com/art/exhibitions-shows/qualeasha-wood-london-2025): contemporary example connecting code, datamoshing, identity, and textile craft.

This is a practical map for product design, not an exhaustive art-history catalogue. “Glitch” remains contested, and a style label alone does not specify a medium or process.
