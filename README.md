<h1 align="center">Domo AI Pro - AI Video Restyling Studio for Windows 10/11</h1>

<p align="center"><i>Domo AI Pro is a Windows application for generating and restyling short video clips from text prompts or uploaded footage. It is used by animators, social media editors, and indie creators who need anime, 3D, or painted-look renders without a full 3D pipeline. This page documents requirements, engine modes, configuration paths, CLI flags, and known Windows-specific fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2ea44f?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Domo AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rameshyildir1m.github.io/domo-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Domo AI Pro wraps a prompt-to-video diffusion pipeline and a video-to-video restyler in a single Windows desktop shell. Renders run locally on the GPU, or can be queued to a remote endpoint configured in the app.

### What It Does

The app accepts a text prompt or an uploaded clip and produces a restyled MP4/WebM clip using one of the bundled style engines (Anime, 3D, Painted, Clay). It also handles photo-to-animation conversion via the "Animate Still" mode, which treats a single image as a one-frame video source.

### Who It Is For

Editors who need short-form restyled clips for shorts, reels, or previsualization. The CLI and queue system make it usable in batch pipelines; the GUI targets creators who do not want to script ffmpeg or ComfyUI graphs.

### What Ships in the Build

The installer bundles the Domo render core (`domocore.exe`), the GUI client, a preset library, and the `domo-cli` helper binary. Style models are downloaded on first use from the model registry unless a local cache is pointed to during setup.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core x64, AVX2 | 8-core x64, AVX-512 |
| RAM | 8 GB | 32 GB |
| GPU / Display | DirectX 12 GPU, 4 GB VRAM | NVIDIA RTX 3060 12 GB or better |
| Storage | 15 GB free (app + base models) | 80 GB free NVMe SSD |
| Style model cache | 4 GB per engine download | Local model registry mirror |

## Key Features

* **Prompt-to-Clip Generation** , renders a 2 to 10 second clip from a text prompt using the selected style engine.
* **Video Restyling** , converts uploaded MP4, MOV, or WebM footage into anime, 3D, painted, or clay looks.
* **Animate Still** , treats a single PNG or JPG as a one-frame source and produces a short motion clip.
* **Style Engine Switcher** , swaps between bundled engines without restarting the render queue.
* **Batch Queue** , processes a folder of clips against one preset and writes outputs to a target directory.
* **Preset Export/Import** , serializes the current engine, denoise, and strength values into a portable preset file.
* **GPU Frame Cache** , caches decoded frames between passes to reduce VRAM reallocation on long clips.
* **domo-cli Helper** , exposes the render pipeline for scripting and scheduled tasks.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\DomoAIPro\config.json` | Primary user settings (engine, device, output paths) |
| `%LOCALAPPDATA%\DomoAIPro\cache\frames` | Decoded frame cache; safe to clear when the app is closed |
| `%APPDATA%\DomoAIPro\presets` | User-exported and imported style presets |
| `%APPDATA%\DomoAIPro\logs` | Rolling text logs from the GUI and `domocore.exe` |
| `%PROGRAMDATA%\DomoAIPro\models` | Shared model registry cache for all Windows users |

| Setting | Default | Notes |
| --- | --- | --- |
| `render.device` | `auto` | `auto`, `cuda:0`, `dml:0`, or `cpu` |
| `render.maxFrames` | `240` | Hard cap per clip; raise only on 16 GB+ VRAM |
| `queue.concurrency` | `1` | Set to `2` only with two GPUs or a large shared cache |
| `update.channel` | `stable` | `stable` or `beta`; beta gets engine previews first |
| `telemetry.enabled` | `true` | Aggregated crash and render-time stats only |
| `ui.startMinimized` | `false` | Starts the app in the system tray |
| `log.level` | `info` | `debug` when filing a bug with the log bundle |

## Engine Comparison

| Engine | Approx. render speed (RTX 3060, 5s clip) | VRAM peak | Styles | When to pick |
| --- | --- | --- | --- | --- |
| Anime | 55s | 6.2 GB | Cel, Ghibli-like, line-boost | Dialogue and character clips |
| 3D | 90s | 8.5 GB | Toy, isometric, CG-shaded | Product and object previews |
| Painted | 70s | 7.0 GB | Oil, watercolor, gouache | Landscape and loop backgrounds |
| Clay | 45s | 4.8 GB | Stop-motion, matte clay | Stylized shorts with flat lighting |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New render from prompt | `Ctrl+N` |
| Import footage to restyle | `Ctrl+O` |
| Start or pause queue | `Space` |
| Cancel active render | `Esc` |
| Switch style engine | `Ctrl+1` to `Ctrl+4` |
| Toggle before/after preview | `Tab` |
| Export current preset | `Ctrl+Shift+E` |
| Open log folder | `Ctrl+Shift+L` |
| Send clip to clipboard as MP4 | `Ctrl+Shift+C` |
| Minimize to system tray | `Ctrl+M` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--input` | path | Source clip or image to restyle |
| `--prompt` | string | Text prompt for generation mode |
| `--engine` | `anime\|3d\|painted\|clay` | Style engine to apply |
| `--strength` | 0.0 to 1.0 | Restyle intensity for uploaded footage |
| `--out` | path | Output file or directory |
| `--device` | `auto\|cuda:N\|dml:N\|cpu` | Render device override |
| `--preset` | path | Load a saved preset JSON |
| `--no-telemetry` | none | Disable telemetry for this run |

```
domo-cli --input "C:\clips\raw.mp4" --engine anime --strength 0.75 --out "C:\clips\out" --device cuda:0
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed and output written |
| `2` | Invalid argument or unreadable input |
| `3` | Engine model missing from registry cache |
| `4` | GPU out of memory during render |
| `5` | Render cancelled by user or queue stop |

## Troubleshooting

### Render fails immediately with exit code 4

The engine exhausted VRAM before the first frame batch finished.

1. Open `%LOCALAPPDATA%\DomoAIPro\config.json` and set `render.maxFrames` to `120`.
2. Switch `render.device` from `auto` to an explicit `cuda:0` so it does not probe DML.
3. Lower clip resolution to 720p in the export panel before retrying.
4. Close other GPU consumers (browsers with hardware acceleration, OBS preview).
5. Check `%APPDATA%\DomoAIPro\logs` for the peak VRAM line from the failed run.

### Anime engine downloads stall on first use

The model registry fetch hangs behind a proxy or corporate TLS inspection.

1. Confirm the endpoint in `%LOCALAPPDATA%\DomoAIPro\config.json` under `registry.url`.
2. Set `HTTP_PROXY` and `HTTPS_PROXY` in the system environment, then relaunch.
3. Alternatively, place the engine bundle under `%PROGRAMDATA%\DomoAIPro\models` manually.
4. Re-run with `log.level` set to `debug` and read the fetch timing in the log.

### Output clip is shorter than the source footage

The `render.maxFrames` cap or a strength mismatch is truncating the render.

1. Check the export panel summary for the effective frame count.
2. Raise `render.maxFrames` to at least the source frame count (fps times seconds).
3. Confirm `--strength` was not set low enough to trigger early stop.
4. Re-import the source and verify its actual duration in the preview strip.

### GUI launches but the queue never starts

The render core did not handshake with the GUI, usually after a partial update.

1. Quit the app fully from the system tray, not just the window close button.
2. Delete `%LOCALAPPDATA%\DomoAIPro\cache\frames` to clear stale frame locks.
3. Verify `domocore.exe` version in `%APPDATA%\DomoAIPro\logs` matches the GUI version.
4. Repair the install from Windows Settings, Apps, Domo AI Pro, Modify.
5. If it persists, run `domo-cli --no-telemetry` once to confirm the core binary works.

## FAQ

### Can I queue a folder of clips against one preset without the GUI?

Yes. `domo-cli` accepts a directory as `--input` and applies one preset to every supported file inside it, writing outputs to `--out`. Parse the exit code of each run for batch error handling.

### Does Domo AI Pro use the same model cache across Windows user accounts?

The shared cache at `%PROGRAMDATA%\DomoAIPro\models` is machine-wide, so a second account reuses downloads instead of fetching again. Per-user presets stay separate under `%APPDATA%`.

### What happens to in-progress renders when I switch style engines?

Switching via `Ctrl+1` to `Ctrl+4` mid-render does not interrupt the active job; it applies to the next queued item. To change the current render, cancel with `Esc` first, which leaves a partial file in the output folder marked `.partial`.

## Notes

Domo AI Pro is a Windows desktop product from Domo AI. Windows, DirectX, and NVIDIA CUDA are trademarks of their respective owners. Feature availability and engine behavior may differ between the stable and beta update channels.