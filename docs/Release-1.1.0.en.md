✨ New Features

- Added RIFE AI frame interpolation (beta) with 2×, 3×, and 4× modes for Vulkan-compatible dedicated GPUs.
- Added CPU-based motion compensation with MVTools at 2×, 3×, and 4× for systems with integrated graphics or a busy GPU.
- Switch between NVIDIA VFG, RIFE, and CPU MVTools while keeping a separate multiplier for each engine.
- Choose Performance, Balanced, or High Quality independently for RIFE and CPU MVTools, with Balanced as the default.
- Added a borderless mode that hides playback controls when the pointer leaves the window or stays still for about two seconds.
- Added volume boost for playback at up to 200% volume.
- Added Ctrl + ← / → to jump 30 seconds by default, with separate forward and backward intervals for the arrow keys with and without Ctrl.

⚡ Improvements

- The video now updates as you drag the seek bar, so you can preview a scene before releasing the mouse button.
- Settings → Enhancements now includes hardware recommendations for all three interpolation engines.
- RIFE’s automatic mode now generates fewer intermediate frames under heavy load to prioritize original frames.
- GlassPlayer now restores the previous window size and position more reliably when reopened.

🐛 Bug Fixes

- Reduced flicker in stationary text and burned-in subtitles over moving backgrounds when using RIFE or CPU MVTools.
- Removed unsupported RIFE multipliers and fixed cases where selecting 3× or 4× did not apply the requested multiplier.
- Fixed blurry interface text and cases where the selected font did not take effect.
- Fixed overly fast scrolling in the font list that made individual fonts difficult to select.
