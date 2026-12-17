# Video support

Glitcher imports a video as a lightweight source descriptor plus a preview frame. FFmpeg probes the clip and decodes frames as needed. Export decodes a frame stream, applies the current ordered `Recipe` to each frame, resizes it, and feeds the results to FFmpeg's MP4 encoder. The whole video is not retained in memory.

## Requirements and output

- Both `ffmpeg` and `ffprobe` must be discoverable on `PATH` or beside the Glitcher executable.
- FFmpeg must decode the source's container and video/audio codecs.
- MP4 export uses H.264 through `libx264`, `yuv420p`, and AAC audio when the source has audio. Audio is encoded as AAC rather than copied bit-for-bit.
- Output dimensions are taken from the UI's source/preset/custom size. H.264 `yuv420p` requires even dimensions, so an odd width or height is lowered by one pixel.
- The source clip is read-only; export writes a separate MP4.

## Current editing model

The preview is a frame scrubber: it extracts and displays the selected frame with the current composition applied. There is no in-app play/pause transport, real-time effect playback, timeline, parameter keyframing, or clip-to-clip transition editor yet. Export applies one fixed composition uniformly across the clip.

`Frame echo` can blend the prior frame into the current frame. It is a temporal pixel effect; it does not modify compressed codec data and should not be described as true datamoshing.

## Performance notes

Export processes decoded frames sequentially. Runtime depends on source resolution, duration, effect count, FFmpeg build, and CPU. Use the export-size control to render a smaller result. Selected-frame preview currently launches an FFmpeg frame extraction for each requested preview frame, so scrubbing can be slower than a dedicated playback decoder.
