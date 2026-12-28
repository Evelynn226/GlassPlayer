<p align="center">
  <img src="assets/app.png" width="88" alt="GlassPlayer">
</p>
<h1 align="center">GlassPlayer</h1>
<p align="center">
  A local video player for Windows, written in Rust with a <strong><a href="https://github.com/gelenmedya/rf-gpui">native GPUI interface</a></strong> and the libmpv playback engine<br>
  Featuring real-time glass effects, hardware decoding, native HDR output, and Dolby Vision tone mapping<br>
  With optional NVIDIA RTX Video Super Resolution, RTX Video HDR, and VFG frame interpolation
</p>
<p align="center">
  <a href="./README.md">简体中文</a> · <strong>English</strong>
</p>
<p align="center">
  <a href="#playlists">Playlists</a> ·
  <a href="#glass-effects">Glass Effects</a> ·
  <a href="#video-and-color">Video and Color</a> ·
  <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> ·
  <a href="#building-from-source">Building from Source</a>
</p>

![GlassPlayer in dark mode, playing a video of a sailboat on a lake in the morning light, with mint-green playback controls along the bottom](docs/images/playback.webp)

Drop a video or an entire season into the window. Single-click the video to pause or resume playback, or double-click to toggle fullscreen. In fullscreen, move the pointer to the bottom edge of the screen to reveal the playback controls, and press **Esc** to exit. You can close the player halfway through a video: GlassPlayer remembers your playback position for each file, along with the window’s last size and position.

## Why I Built It

> Take image viewers, for example: I’ve never found one I was completely happy with. Open-source viewers often have incomplete support for newer formats like AVIF and JXL, and full HDR display support is especially hard to find. Some also fall short in interface design, interaction details, or animation smoothness, while packing in features I rarely need.
>
> Some closed-source commercial apps handle HDR well, but their closed ecosystems and pricing models don’t work for me. So I decided to use Rust to rebuild a few of the apps I use most, from scratch.
>
> The idea is simple: keep the features I actually use, rather than trying to do everything. That leaves more time for performance, responsive interactions, visual design, and the small details that make an app feel good to use.
>
> I want these apps to be simple, smooth, and good-looking. Fewer features I don’t need, more care in the ones I use every day.

🎉 Try [GlassImage](https://github.com/Evelynn226/GlassImage), an elegant image viewer that pairs well with GlassPlayer.

## Getting Started

1. Download the installer from [Releases](https://github.com/Evelynn226/GlassPlayer/releases).
2. Choose a folder your account can write to, such as `D:\GlassPlayer`. You don’t need administrator privileges or a separate codec pack. If you’re upgrading from 0.4.x, close the player first, then install over the existing copy in the same folder. This preserves your settings, playlists, playback history, and downloaded VFG components.
3. Press **Ctrl + O** to open a video, or drag files or folders into the window. Press **T** to switch audio tracks, select subtitles, or load a local subtitle file.

GlassPlayer supports Windows 10 version 2004 (build 19041) or later on x64. Windows 11 and a recent graphics driver are recommended. As of **1.0.0**, GlassPlayer no longer requires the WebView2 Runtime. You don’t need an NVIDIA GPU for standard playback.

> GlassPlayer has only been tested on PCs with NVIDIA GPUs so far. If you encounter a problem on another setup, please report it in [Issues](https://github.com/Evelynn226/GlassPlayer/issues).

## Playlists

GlassPlayer opens to the playlist by default. Use **History (H)** and **Playlist (L)** in the lower-right corner to switch between them at any time. Under **Settings → Appearance**, you can make playback history the startup view or pin the top toolbar. By default, the toolbar appears when you move the pointer to the top of the window.

Click **Add Videos** to append files to the current playlist, or **Add Folder** to create a tab for an entire series. You can select multiple folders at once; each gets its own tab. Scanning runs in the background, and the playlist shows how many videos have been found so far. You can cancel at any time. Click a season name to expand or collapse its nested folders. GlassPlayer remembers which folders are collapsed without changing the playback order. The thin bar below each entry shows your progress, and **Last Played** marks the most recently played video.

To open a video in a new window, right-click it or click **⋯** on its entry. Videos opened from File Explorer also open in a new window by default. To change this, go to **Settings → System → Open External Videos** and select **Current Window**. GlassPlayer restores your last playback speed when it restarts.

![Dark-mode playlist with separate tabs for Mountains and Lakes, Travel Diary, and Short Clips, showing six videos with thumbnails, durations, and codec information](docs/images/playlist.webp)

- **Find a clip.** Turn on **Thumbnails** to find videos by their previews. The playlist reads duration, resolution, frame rate, codec, and file size as needed. Closing a tab removes the folder from the playlist without deleting any files from disk.
- **Pick up where you left off.** Press **H** to open playback history. Progress is saved by file path, so moving or renaming a file makes it count as a new file. If the saved position is within about two seconds of either the beginning or the end, playback starts from the beginning.
- **Change the playback order.** Use the playback mode button on the bottom bar to switch between sequential playback, repeat playlist, repeat one, and shuffle.

During playback, the right-side panel overlays the video, so opening or closing it doesn’t resize the picture. Press **I** to open the video info card. Drag the card’s lower-right corner or the right-side panel’s lower-left corner to resize both dimensions at once. To adjust just one dimension, drag the inner edge or the bottom edge. Double-click a resize handle to restore the default size. The video info card, playlist, settings, history, audio and subtitle panel, and file browser each remember their own size.

## Glass Effects

GlassPlayer uses [rf-gpui](https://github.com/gelenmedya/rf-gpui), the RustyFiles fork of GPUI, to draw the playback controls, playlist, settings, and video info card. [rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) renders the desktop behind the window in real time. libmpv renders the video in a separate D3D11 window, so changing the glass saturation or tint intensity won’t affect the video’s colors. When the aspect ratios don’t match, black bars preserve the original picture without stretching or cropping it.

![A blue lake scene in light mode, with the settings panel on the right showing theme, font, font size, and four glass effect controls](docs/images/appearance.webp)

Press **Ctrl + ,** to open Settings. Under **Appearance**, choose a dark or light theme, a system font, and a font size. The screenshot above uses **52** for blur, **80** for refraction, **69** for saturation, and **48** for tint intensity.

| What you want | What to adjust |
| --- | --- |
| Make desktop text less distracting behind the playlist | Increase blur and raise tint intensity slightly |
| Bring out the wallpaper’s colors | Lower tint intensity and increase saturation |
| Make the edges of the glass look more refracted | Increase refraction |
| Adjust the video info card’s background independently | Adjust **Info Card Opacity** (0–100, default 50). Higher values show less of the video behind the card |
| Use a solid background | Turn off **rf-glass** to stop capturing the desktop for the glass background |

When the window is maximized, the title bar and playback controls use a translucent acrylic effect. Restoring the window brings back your chosen edge refraction.

## Seeking and Playback Speed

**Find scenes quickly or seek to an exact moment.** By default, clicking the seek bar first jumps to a nearby keyframe. If that lands more than 1.5 seconds from the target time, the player automatically performs an exact seek. Press **← / →** to seek backward or forward by exactly five seconds. If the video has widely spaced keyframes, hold **Shift** and click the seek bar to seek directly to the target time. Holding **Shift** while pressing an arrow key temporarily switches to fast seeking instead.

Under **Settings → Seeking**, you can set forward and backward seek intervals independently, from 1 to 600 seconds. For example, when watching a course, you might set backward seeking to 3 seconds and forward seeking to 15 seconds.

**Assign shortcuts to your favorite speeds.** Under **Settings → Playback Speed → Preset Speeds**, add any speed from **0.25× to 4×** in increments of 0.01. Click the button on the right to record a shortcut, press **Esc** to cancel, or press **Delete** to clear it. Pitch correction is enabled during playback. By default, **V** toggles between normal speed and 2×.

## Video and Color

Press **I** to open the video info card in the upper-left corner. Its frosted background picks up colors from the video behind it. Expand **More Details** to see audio and video parameters and active filters. Check **Decoder** to verify that hardware decoding is active, or compare **Source Frame Rate** with **Current Frame Rate** to see the effect of frame interpolation.

<p align="center">
  <img src="docs/images/info.webp" width="760" alt="Close-up of the video info card showing source and current frame rates, display output, D3D11 hardware decoding, and dropped frames">
</p>

**Current Frame Rate** is estimated from filter output timestamps and playback speed. What actually appears on screen also depends on dropped frames, display refresh rate, and system compositing.

### Supported Formats

| Type | Supported examples |
| --- | --- |
| Common containers | MP4, MKV, WebM, MOV, M4V, AVI, FLV, WMV, TS, M2TS, MPEG, VOB, OGV, RMVB |
| Video codecs | H.264 / AVC, H.265 / HEVC, VP8, VP9, AV1 |
| External subtitles | SRT, ASS, SSA, VTT, SUB, IDX, SUP. GlassPlayer can find subtitles with matching filenames automatically, or you can drag them into the player |

GlassPlayer prefers D3D11 hardware decoding by default. It can fall back to software decoding when the codec, bit depth, chroma subsampling, or resolution exceeds your GPU’s capabilities. If you encounter display issues, try **D3D11 Copy-Back** or **Software Decoding** under **Settings → Seeking → Playback & Output**.

GlassPlayer identifies `.mpv` and `.mvp` files by their contents. Some `.mvp` files are editing projects and must be exported as videos from the original application. Encrypted or DRM-protected content is not supported.

### HDR and Dolby Vision

**Match Display** is the default. To change the output mode, go to **Settings → Seeking → Playback & Output → HDR**.

- **Native HDR Output** requires Windows HDR to be enabled and HDR support across the entire output chain, including the display. The player provides the display with information about the source color space and static metadata.
- **Tone Map to SDR** is intended for standard displays. It compresses highlights into the SDR display range.
- **Dolby Vision:** FFmpeg and libplacebo read supported RPU dynamic metadata and tone map the video for the target display. This path does not pass through a Dolby Vision signal or guarantee full reconstruction of dual-layer FEL content. If preserving dynamic metadata is a priority, turn off RTX post-processing and frame interpolation.

### NVIDIA Video Enhancements

Enable these features individually under **Settings → Enhancements**. All three are off by default. Results depend on your GPU, driver settings, and source video.

| Option | What it does |
| --- | --- |
| RTX Video Super Resolution (VSR) | Requests up to 2× upscaling based on the source dimensions, capped at 3840 pixels on the long edge and 2160 on the short edge. Skips upscaling if the source is already at the limit |
| RTX Video HDR | Converts SDR video to HDR. Not needed for native HDR video |
| NVIDIA VFG Frame Interpolation | Generates intermediate frames on compatible GeForce RTX 40- and 50-series GPUs. Supports 2×–8× interpolation or automatic multiplier selection based on the display refresh rate |

> For VFG frame interpolation, **2×** is recommended. Higher multipliers substantially increase GPU rendering load and can cause dropped frames or stuttering.

<details>
<summary><strong>Download VFG on demand and configure when interpolation is applied</strong></summary>

1. Under **NVIDIA VFG Frame Interpolation**, click **Download**, review the [license terms](licenses/NVIDIA-VFG.txt), and select **Agree and Enable**. GlassPlayer downloads about **179.1 MiB** from NVIDIA’s official distribution source and verifies each file’s SHA-256 checksum. The installed components take up about **204 MiB**. Keep **500 MiB** of temporary disk space available.
2. By default, GlassPlayer applies 2× interpolation to videos up to 4K whose frame rate is no higher than half the display’s refresh rate. You can set your own frame rate and resolution limits, or let GlassPlayer choose the highest available integer multiplier based on the full or half refresh rate, up to 8×. On displays below 100 Hz, the half-refresh-rate option uses the full refresh rate instead.
3. During playback, check for **Interpolating** or look for the reason interpolation was skipped. Loading the model for the first time or performing an exact seek may cause a brief pause. Lower the multiplier if you notice dropped frames.

The components are stored in `Components\VFG-1.3.1` under the installation folder, so you don’t need to download them again when you re-enable VFG. Python, PyTorch, and the CUDA Toolkit are not required. Standard playback, VSR, and RTX Video HDR do not trigger this download.

</details>

## Keyboard Shortcuts

| Action | Default shortcut |
| --- | --- |
| Open video / Open Settings | `Ctrl + O` / `Ctrl + ,` |
| Play or pause / Stop / Mute | `Space` / `S` / `M` |
| Seek backward or forward / Adjust volume | `←` `→` / `↑` `↓` |
| Temporarily switch between fast and exact seeking | Hold `Shift` and click the seek bar or press `←` or `→` |
| Previous / Next | `Page Up` / `Page Down` |
| Previous frame / Next frame | `,` / `.` |
| Slow down / Speed up / Reset to normal speed | `[` / `]` / `Backspace` |
| Toggle between normal speed and the configured speed | `V` |
| Video info / Audio tracks and subtitles | `I` / `T` |
| Playlist / Playback history | `L` / `H` |
| Toggle fullscreen / Close a panel or exit fullscreen | Double-click the video, `F`, or `F11` / `Esc` |

## Windows Integration

- **Context menu and default apps.** After installation, right-click a video and choose **Open in GlassPlayer**. On Windows 11, this may appear under **Show more options**. To associate GlassPlayer with file extensions, click **Register and Set as Default App** under **Settings → System**, then confirm in Windows.
- **File Explorer thumbnails.** Enable **Video Thumbnails**, then switch File Explorer to **Medium icons** or **Large icons**. This setting is independent of playlist thumbnails. Turn it off before moving the installation folder to restore the previous thumbnail handler.
- **Updates and data.** By default, GlassPlayer checks for stable releases on GitHub at startup. When a new version is available, a green dot appears on the Settings button. You decide whether to download and install it. You can disable automatic checks at the bottom of Settings. Preferences, playlists, playback history, and window position are stored in `%LOCALAPPDATA%\GlassPlayer\settings.json` and are kept after uninstalling.

## 🎉 Related Lightweight Apps Rebuilt in Rust (In Development)

- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) — Versatile image viewer
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) — All-in-one PDF, Markdown, and EPUB reader
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) — Modern video player
- [GlassClip](https://github.com/Evelynn226/GlassClip) — Clipboard manager
- [GlassZip](https://github.com/Evelynn226/GlassZip) — Archive tool
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) — Performance monitoring overlay
- [GlassNote](https://github.com/Evelynn226/GlassNote) — Text and code editor

## Building from Source

You’ll need Windows x64, the stable Rust toolchain for MSVC, Visual Studio C++ Build Tools, the Windows SDK, PowerShell, curl, and a version of tar with 7z support. The first build requires an internet connection to download dependencies, including pinned versions of rf-gpui, rf-glass, libmpv, and VapourSynth. The build script verifies the downloaded binary archives.

```powershell
.\tools\build.ps1
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\GlassPlayer.exe
```

<details>
<summary><strong>Build the installer and generate SHA-256 checksum files</strong></summary>

This also requires Inno Setup 6.7 and Python 3. Update the path to `ISCC.exe` to match your installation. Build artifacts are written to `dist\`.

```powershell
.\tools\build.ps1 -Iscc 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
python tools/pack.py
```

The repository includes the PTX needed for CUDA color conversion. NVRTC 12.8 and `tools/ptx.py` are only needed if you want to rebuild the PTX.

</details>

[Project Home](https://github.com/Evelynn226/GlassPlayer) · [Third-Party Components and Licenses](THIRD-PARTY.md) · [rf-gpui License](licenses/rf-gpui-Apache.txt) · [rf-glass License](licenses/rf-glass-MIT.txt)

<sub>The screenshots show GlassPlayer 0.3.0 running with original lake-scene footage and SDR output. A background was added to the main screenshot, and the video info card is shown as a cropped screenshot. The actual glass effect varies with your desktop and settings. These screenshots are intended to showcase the interface only.</sub>