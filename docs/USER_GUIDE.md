# Glitcher user guide

Glitcher turns images, GIFs, and video clips into editable glitch-art compositions. The original media is not overwritten: exports are new files.

## Start a composition

1. Click **Open image / GIF / video** and select supported media.
2. Edit **Composition name**. It starts from the file name and is used in suggested save names.
3. Click **Randomize composition** for a starting point, or expand **Add effects** to choose effects yourself.
4. Expand an effect row to edit its settings. Use the arrows to change its place in the effect order. Effects are applied from top to bottom.
5. Use **Undo**, **Redo**, **Reroll random effects**, and **Clear** as needed.

Randomize creates 3–8 effects from the 23 image-effect types. Frame echo is available separately for animated media.

## Preview and selections

- **Before / After** compares the source frame with the current effect result.
- **Fit**, **100%**, and the zoom buttons adjust the preview. Scroll bars or the mouse wheel pan a zoomed image.
- GIFs and video use the **Preview frame** slider to inspect individual frames.
- The current video preview is frame-by-frame scrubbing. Glitcher does not yet play video in real time, animate effect parameters, or use timeline keyframes. Video export renders the selected effect composition across the entire clip.
- **Rectangle mask** and **Freehand mask** let you draw effect regions on the preview. Each effect can have its own region.
- In an effect row, choose **Highlights**, **Shadows**, or **Edges** to blend that effect according to the source frame's content.
- The **repeats** setting applies the effect more than once.

## Export

Open **Export size** to use source size, an HD / Full HD / 2K / 4K preset, or custom width and height. Editing either dimension keeps the source aspect ratio; **Reset to source** restores the original dimensions. The preview is not resized by these controls.

Click **Export**, choose a destination, and save the suggested file:

- Still images export as PNG.
- Animated GIFs export as GIF with their frame delays retained.
- Video exports as MP4. Every decoded frame is processed in sequence, and source audio is included when present (encoded as AAC). H.264's common 4:2:0 output needs even dimensions, so odd dimensions are rounded down by one pixel for MP4.

Exporting a video uses the current composition for every frame. There are not yet keyframes or effect transitions. The source file stays unchanged.

## Save and share effect settings

Click **Save composition** to save a `.gkc` file. It contains the name, effect order, parameters, masks, and selections; it does not include the media file. Another person can open their own media and choose **Load composition** to apply the same settings.

Legacy `.gkr` Rust compositions and Java `.gkrecipe` files can also be loaded where their effects are supported.

## Supported media and limits

Still images: PNG and JPEG. Animated images: GIF. Video extensions recognized by the file picker: MP4, MOV, MKV, WebM, AVI, M4V, MPG, MPEG, and WMV. Actual video codec support depends on the FFmpeg build available on the computer.

Still images and video frames are limited to 100 megapixels per frame. GIFs are limited to 500 frames and 200 megapixels total across all frames. Video is decoded as a stream rather than loaded fully into memory; very large resolutions and long exports can still take substantial time and working memory.

## Video requirements

Install or provide `ffmpeg` and `ffprobe` on the system `PATH`, or place both executables beside Glitcher. The app packages do not bundle FFmpeg. MP4 export also requires FFmpeg to include the `libx264` H.264 encoder and AAC support. See [Installation](INSTALLATION.md) for platform notes.
