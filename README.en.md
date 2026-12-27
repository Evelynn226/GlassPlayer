<p align="center">
  <img src="assets/app.png" width="88" alt="GlassPlayer">
</p>
<h1 align="center">GlassPlayer</h1>
<p align="center">
  A local video player for Windows built with Rust and libmpv.<br>
  Your desktop colors show through the glass controls. Your video plays edge to edge.
</p>
<p align="center">
  <a href="./README.md">简体中文</a> · <strong>English</strong>
</p>
<p align="center">
  <a href="https://github.com/Evelynn226/GlassPlayer/releases"><strong>Download for Windows x64</strong></a> ·
  <a href="#playlists">Playlists</a> ·
  <a href="#glass-effects">Glass effects</a> ·
  <a href="#video-and-color">Video and color</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

![GlassPlayer in dark mode playing a sunrise over a lake, with a sailboat and mint-green playback controls](docs/images/playback.webp)

Drop a video or a whole season into the window. Click the picture to pause or resume. Double-click to go full screen, move the pointer to the bottom edge to reveal the controls, and press **Esc** to leave. GlassPlayer remembers where you left off in each file, along with the size and position of your window.

## Why I started this project

> Take image viewers, for example. I’ve never found one that really works for me.
Open-source viewers often have gaps in their support for newer formats like AVIF and JXL, especially when it comes to displaying HDR images properly. Some could also use more attention to interface design, everyday interactions and smooth animations, yet come packed with features I rarely need.
Some commercial viewers handle HDR well, but I find their closed ecosystems and pricing models hard to accept.
So I decided to try rebuilding a whole series of apps I use every day, from scratch, in Rust.
My approach is simple. Keep the features that earn their place in everyday use, resist the temptation to cover every possible use case, and spend more time on performance, interaction design, visuals and the little details.
I want these apps to feel simple, smooth and beautiful.
Fewer unnecessary features. More of the little things that feel just right.

🎉 My latest project is ready! Try GlassReader, a three-in-one reader for PDF, Markdown and EPUB. https://github.com/Evelynn226/GlassReader

## Getting started

1. Get the installer from [Releases](https://github.com/Evelynn226/GlassPlayer/releases). For version 0.4.0, look for `GlassPlayer-0.4.0-Setup-x64.exe`.
2. Choose a folder your Windows account can write to, such as `D:\GlassPlayer`. Installation requires no administrator privileges or separate codec packs.
3. Press **Ctrl + O** to open a video, or drag in files and folders. Press **T** to switch audio tracks, select subtitles or load an external subtitle file.

GlassPlayer runs on Windows 10 version 2004 (build 19041) or later, x64. Windows 11 is recommended. Make sure the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) and a recent graphics driver are installed. Standard playback works without an NVIDIA GPU.

The installer and player currently use Simplified Chinese. The steps below include the Chinese labels for key controls.

## Playlists

GlassPlayer opens to the playlist by default. Use the adjacent history (**H**) and playlist (**L**) buttons at the bottom right to switch views. In **Settings → Appearance** (外观), you can start on history instead or keep the top toolbar visible. By default, move the pointer to the top of the window to reveal it.

Choose **添加视频** to append files to the current list or **添加文件夹** to give a series its own tab. Click a season to expand or collapse it. GlassPlayer remembers the expanded folders and keeps playing in episode order even when a folder is collapsed. A thin line marks your progress and **上次** identifies the most recently played video.

Right-click an entry or click **⋯** to open it in a new window. File Explorer also opens videos in a new window by default. To reuse the current window, select **当前窗口** under **设置 → 系统 → 外部视频打开方式**. Your playback speed carries over between sessions.

![Dark playlist with three folder tabs and six videos showing thumbnails, durations and codec details](docs/images/playlist.webp)

- **Find a scene.** Turn on thumbnails (缩略图) to browse by frame. GlassPlayer reads the duration, resolution, frame rate, codec and file size as needed. Closing a tab leaves its files on disk.
- **Resume playback.** Press **H** for history. Positions are saved by path, so moving or renaming a file gives it a fresh start. A video also starts from the beginning if you stopped within about two seconds of either end.
- **Choose what plays next.** Use the playback mode button on the bottom bar to switch between sequential play, repeat all, repeat one and shuffle.

During playback, the right panel floats over the video without resizing it. Press **I** to show the information card. Drag the bottom-right corner of the card or the bottom-left corner of the panel to resize both dimensions. Drag the inner side or bottom edge to adjust one dimension. Double-click a resize handle to restore the default size. The card, playlist, settings, history, track selector and file browser each remember their own size.

## Glass effects

[rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) renders the desktop behind the window in real time. libmpv draws the video in a separate D3D11 window, so changing the glass saturation or tint leaves the video colors untouched. When aspect ratios differ, black bars preserve the full frame without stretching or cropping.

![A blue lake in light mode with the right-hand settings panel showing the theme, font, text size and four glass controls](docs/images/appearance.webp)

Press **Ctrl + ,** to open Settings. Under Appearance (外观), choose a light or dark theme, a system font and a text size. The screenshot uses **52** for frost, **80** for refraction, **69** for saturation and **48** for tint strength.

| To get this effect | Try this |
| --- | --- |
| Make text behind the playlist less distracting | Increase frost (磨砂度) and raise tint strength slightly |
| Bring out wallpaper colors | Lower tint strength (色调浓度) and increase saturation (饱和度) |
| Make the glass bend light more visibly at the edges | Increase refraction (折射度) |
| Adjust the video information card independently | Drag the card tint slider (信息卡浓度, 0–100, default 50). Higher values show less of the video through the card |
| Use a solid background | Turn off rf-glass to stop desktop capture for the glass effect |

When you maximize the window, the title bar and playback controls use translucent acrylic. Restoring the window brings back your chosen edge refraction.

## Seeking and playback speed

**Find a scene, then fine-tune the position.** By default, clicking the timeline seeks to a nearby keyframe. **← / →** seek precisely by five seconds. For videos with widely spaced keyframes, hold **Shift** while clicking the timeline to seek to a specific time. **Shift** with the arrow keys temporarily switches to fast seeking.

In **Settings → Seeking** (跳转), set backward and forward jumps independently from 1 to 600 seconds. For lectures, try going back 3 seconds to catch a phrase and forward 15 seconds to skip a pause.

**Assign keys to your favorite speeds.** Under **Settings → Speed → Fixed speeds** (倍速 → 固定倍速), add a speed from **0.25× to 4×** in steps of 0.01. Click the button next to the speed and press a key combination. **Esc** cancels and **Delete** clears the binding. Pitch correction stays on. By default, **V** toggles between normal speed and 2×.

## Video and color

Press **I** to open the video information card in the upper left. Its frosted background samples the video underneath it. Expand **More details** (更多参数) for audio, video and filter information. Check the decoder (解码器) to see whether hardware decoding is active. Compare the source and current frame rates to see how interpolation affects playback.

<p align="center">
  <img src="docs/images/info.webp" width="760" alt="Detail of the information card showing source and current frame rates, display output, D3D11 decoding and dropped frames">
</p>

The current frame rate is an estimate based on filter output timestamps and playback speed. Dropped frames, display refresh rate and the Windows compositor also affect what reaches the screen.

### Supported formats

| Type | Examples |
| --- | --- |
| Containers | MP4, MKV, WebM, MOV, M4V, AVI, FLV, WMV, TS, M2TS, MPEG, VOB, OGV, RMVB |
| Video codecs | H.264 / AVC, H.265 / HEVC, VP8, VP9, AV1 |
| External subtitles | SRT, ASS, SSA, VTT, SUB, IDX, SUP. Drop a file into the player or use a matching filename for automatic loading. |

GlassPlayer prefers D3D11 hardware decoding and can fall back to software when a GPU cannot handle the codec, bit depth, chroma subsampling or resolution. For playback issues, try D3D11 copy-back (D3D11 回读) or software decoding (软件解码) under **Settings → Playback and output** (播放与输出).

GlassPlayer probes `.mpv` and `.mvp` files by content. Some `.mvp` files are editing projects that must be exported from the original editor first. Encrypted and DRM-protected content is unsupported.

### HDR and Dolby Vision

The default setting adapts to your display. Choose an output mode under **Settings → Playback and output → HDR**.

- **Native HDR output** (原生 HDR 输出) requires Windows HDR and an HDR-capable display chain. The player provides hints about the source color space and static metadata.
- **Map to SDR** (映射到 SDR) brings highlights into range for standard displays.
- **Dolby Vision** uses FFmpeg and libplacebo to read supported RPU dynamic metadata and map the image to the target display. This path does not pass through a Dolby Vision signal or guarantee full dual-layer FEL reconstruction. Turn off RTX post-processing and frame generation when preserving dynamic metadata takes priority.

### NVIDIA video enhancements

Under **Settings → Enhancements** (增强), each feature has its own switch. All three are off by default. Results depend on the GPU, driver settings and source material.

| Option | What it does |
| --- | --- |
| Video Super Resolution · VSR | Upscales by up to 2×, capped at 3840 pixels on the long side and 2160 on the short side. Sources at or above either limit skip upscaling. |
| RTX Video HDR | Converts SDR video to HDR. Native HDR sources do not need this option. |
| NVIDIA Video Frame Generation · VFG | Generates intermediate frames on compatible RTX 40 and 50 series GPUs, with fixed 2×–8× or automatic multipliers |

<details>
<summary><strong>Download VFG on demand and set interpolation rules</strong></summary>

1. Under NVIDIA VFG 插帧, click **Download** (下载), review the [license terms](licenses/NVIDIA-VFG.txt) and select **Agree and enable** (同意并启用). GlassPlayer downloads about **179.1 MiB** from NVIDIA’s official distribution and verifies each file with SHA-256. The component uses about **204 MiB** once installed. Allow 500 MiB of temporary space.
2. By default, 2× interpolation applies to videos up to 4K with a frame rate at or below half the display refresh rate. You can set your own frame rate and resolution limits. Automatic modes use the largest integer multiplier up to 8× that fits the full or half refresh rate. Below 100 Hz, the half-rate option uses the full refresh rate.
3. During playback, look for **正在插帧** to confirm that frames are being generated. If interpolation is skipped, the panel shows why. Loading the model for the first time or making precise seeks can cause a short pause. Lower the multiplier if frames drop.

Components are stored in `Components\VFG-1.3.1` under the installation folder. Enabling VFG again uses the local copy. No Python, PyTorch or CUDA Toolkit setup is required. Standard playback, VSR and RTX Video HDR never trigger this download.

</details>

## Keyboard shortcuts

| Action | Default keys |
| --- | --- |
| Open video / Settings | `Ctrl + O` / `Ctrl + ,` |
| Play or pause / Stop / Mute | `Space` / `S` / `M` |
| Seek backward or forward / Adjust volume | `←` `→` / `↑` `↓` |
| Temporarily switch between fast and precise seeking | Hold `Shift` and click the timeline or press `←` `→` |
| Previous / Next video | `Page Up` / `Page Down` |
| Previous / Next frame | `,` / `.` |
| Slower / Faster / Normal speed | `[` / `]` / `Backspace` |
| Toggle between normal and preferred speed | `V` |
| Video information / Audio and subtitles | `I` / `T` |
| Playlist / History | `L` / `H` |
| Toggle full screen / Dismiss a panel or leave full screen | Double-click the video, `F` or `F11` / `Esc` |

## Windows integration

- **Context menu and file associations.** Right-click a video and select **在 GlassPlayer 中打开**. On Windows 11, check **Show more options**. To associate file types, go to **Settings → System** (系统), click **注册并设置默认应用**, then confirm the extensions in Windows.
- **File Explorer thumbnails.** Enable **视频缩略图** and choose medium or large icons in Explorer. This setting is independent of playlist thumbnails. Turn it off before moving the installation folder to restore the previous thumbnail handler.
- **Updates and data.** By default, GlassPlayer checks for stable GitHub releases at startup. A green dot on Settings signals an update. You decide whether to download and install it. Automatic checks can be disabled at the bottom of Settings. Preferences, playlists, history and window placement are saved in `%LOCALAPPDATA%\GlassPlayer\settings.json` and kept after uninstalling.

## 🎉 Related lightweight apps rewritten in Rust (work in progress)

- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) Versatile image viewer
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) Three-in-one PDF, Markdown and EPUB reader
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) Modern video player
- [GlassClip](https://github.com/Evelynn226/GlassClip) Clipboard manager
- [GlassZip](https://github.com/Evelynn226/GlassZip) Archive manager
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) Floating performance monitor
- [GlassNote](https://github.com/Evelynn226/GlassNote) Text and code editor

## Build from source

Use Windows x64, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, the Windows SDK, PowerShell, curl and a version of tar with 7z support. The first build needs internet access to fetch dependencies, including pinned versions of rf-glass, libmpv and VapourSynth. The build script verifies the downloaded binary archives.

```powershell
.\tools\build.ps1
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\GlassPlayer.exe
```

<details>
<summary><strong>Create the installer and SHA-256 checksum</strong></summary>

Install Inno Setup 6.7 and Python 3. Adjust the path to `ISCC.exe` as needed. The output goes to `dist\`.

```powershell
.\tools\build.ps1 -Iscc 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
python tools/pack.py
```

The project includes precompiled PTX for CUDA color conversion. NVRTC 12.8 and `tools/ptx.py` are only needed to rebuild it.

</details>

[Project home](https://github.com/Evelynn226/GlassPlayer) · [Third-party components and licenses](THIRD-PARTY.md) · [rf-glass license](licenses/rf-glass-MIT.txt)

<sub>Screenshots show GlassPlayer 0.3.0 playing original landscape clips in SDR. The hero image adds a backdrop and the information card is a crop. Glass effects vary with the desktop and settings. These SDR screenshots cannot show HDR brightness.</sub>

