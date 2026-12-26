# 主要第三方组件

- [RustyFiles rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) · MIT，见 licenses/rf-glass-MIT.txt。
- [mpv](https://github.com/mpv-player/mpv/tree/afd386480c) · 本地使用的 libmpv 为含 GPL 功能的 Windows 构建。版权及 GPL 文本见 licenses。包含 FFmpeg、libplacebo、libass 等，适用各组件的许可。Windows 二进制来自 [shinchiro/mpv-winbuild-cmake 20261210](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210)，归档 SHA-256 为 9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5。
- [tao](https://github.com/tauri-apps/tao)、[wry](https://github.com/tauri-apps/wry)、[rfd](https://github.com/PolyMeilex/rfd)、[windows-rs](https://github.com/microsoft/windows-rs) 等 Rust 依赖版本见两个 Cargo.lock。窗口布局、字体枚举和玻璃参数设置沿用本地 GlassNote 工程的实现。
- [VapourSynth R82](https://github.com/vapoursynth/vapoursynth/tree/R82) 核心、基础滤镜和 C API 头文件。LGPL 2.1 或更高版本，见 licenses/VapourSynth-LGPL.txt。运行时仅使用原生 DLL，帧图由 GlassVFG.dll 提供，不执行脚本。
- NVIDIA VFG 模型和依赖为按需组件。使用 [NVIDIA VFX](https://pypi.org/project/nvidia-vfx/0.2.1.0/) 官方 Windows x64 发行包中的 Video Effects SDK 1.3.1 与 CUDA 12 运行库。许可链接见 licenses/NVIDIA-VFG.txt。用户选择下载后，随附协议保存于 Components/VFG-1.3.1。接口参见 [NVIDIA VFG 开发文档](https://docs.nvidia.com/maxine/vfx/latest/Filters/VideoFrameGeneration.html)。
- 本目录为本地使用的开发交付物，未数字签名。对外再分发前需按依赖实际构建、对应源码和许可证履行分发义务，专有运行库不在便携 ZIP 内。
