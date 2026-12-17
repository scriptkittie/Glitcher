# Install Glitcher

Download the archive for your operating system from the repository's **Releases** page and extract it. Glitcher does not require Rust, Maven, or a Java runtime to run.

| Package | Contents | Launch |
| --- | --- | --- |
| `Glitcher-windows-x64.zip` | Windows x64 executable, README, and license | Open `glitcher.exe` |
| `Glitcher-linux-x64.tar.gz` | Linux x64 executable, README, and license | Run `./glitcher` |
| `Glitcher-linux-arm64.tar.gz` | Linux ARM64 executable, README, and license | Run `./glitcher` |
| `Glitcher-macos-x64.zip` | macOS Intel app bundle | Open `Glitcher.app` |
| `Glitcher-macos-arm64.zip` | macOS Apple Silicon app bundle | Open `Glitcher.app` |

## Windows

Extract the ZIP, then launch `glitcher.exe`. Image and GIF editing work without additional runtimes. Video features require `ffmpeg.exe` and `ffprobe.exe` on `PATH` or alongside the executable.

## Linux

Choose the archive matching the system architecture. Extract it and run `./glitcher` from a terminal or file manager. The binaries are built on Ubuntu 22.04; other distributions need compatible glibc and desktop libraries. The application uses X11/Wayland system libraries, which may need to be installed through the distribution's package manager.

Video requires `ffmpeg` and `ffprobe` on `PATH` or beside the executable. MP4 export needs an FFmpeg build with H.264 (`libx264`) and AAC support.

## macOS

Choose Intel or Apple Silicon to match the Mac. The app is not signed or notarized. If Gatekeeper blocks it, use Finder's **Open** command from the app's context menu and review the prompt before allowing it to run. Video requires `ffmpeg` and `ffprobe` on `PATH` or in the app's executable directory.

Video support additionally requires FFmpeg and ffprobe.
