<h1 align="center">Freepik AI Pro 2026 - AI Image Generation and Editing Suite on Windows 10/11</h1>

<p align="center"><i>Freepik AI Pro 2026 is a desktop workspace for prompt-to-image generation, AI photo editing, and asset upscaling on Windows. This page documents requirements, configuration paths, comparison of generation modes, CLI flags, and fixes for common Windows 10/11 issues, aimed at designers, admins, and power users deploying the app.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1668b0?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Freepik AI Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://riverstudio29.github.io/freepik-ai-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Freepik AI Pro 2026 bundles text-to-image generation, generative photo editing, and upscaling into a single native Windows application. Models run through local GPU acceleration with optional cloud dispatch for heavier jobs.

### What It Does

Takes text prompts and reference images as input, produces raster assets up to 8K via generation and upscale pipelines, and applies masking, inpainting, background removal, and style transfer to existing photos.

### Who It Is For

Graphic designers, marketing teams, and indie studios that need a repeatable batch workflow for hero images, thumbnails, and product shots without switching between browser tabs. Also used by sysadmins who script exports through the helper CLI.

### What Ships in the Build

Installer for x64 Windows, the main `freepik-ai-pro.exe` GUI binary, a headless helper `fpp-cli.exe`, the model cache manager, and bundled starter upscale models. Cloud features require account sign-in.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core Intel/AMD, SSE4.2 | 8-core Ryzen 5 / Core i5 12th gen or better |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 12, 4 GB VRAM | NVIDIA RTX 30/40 series, 8 GB+ VRAM |
| Storage | 5 GB free (SSD) | 25 GB free on NVMe SSD for model cache |
| Model cache quota | 8 GB | 20 GB+ for full local model set |

## Key Features

* **Prompt-to-Image Generation** , renders one to eight variants per prompt with seed lock and aspect presets.
* **Generative Inpaint and Outpaint** , masks regions and fills them from a text prompt without leaving the canvas.
* **AI Upscale** , scales assets up to 4x with sharpening, denoise, and face restoration toggles.
* **Background Removal** , cuts subjects out on alpha and exports to PNG or WebP in one pass.
* **Batch Queue** , processes folders of images against a saved preset and writes results to a target directory.
* **Cloud Model Dispatch** , offloads heavy generations to Freepik cloud when local VRAM is insufficient.
* **Version History** , stores per-project snapshots with prompt and seed metadata for rollback.
* **CLI Automation** , exposes generation, upscale, and batch jobs through `fpp-cli.exe` for scheduled tasks.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\FreepikAIPro\settings.json` | User preferences, theme, and default export format |
| `%APPDATA%\FreepikAIPro\keybinds.json` | Custom keyboard shortcut overrides |
| `%LOCALAPPDATA%\FreepikAIPro\Cache\` | Thumbnail and render cache, safe to delete when app is closed |
| `%LOCALAPPDATA%\FreepikAIPro\Models\` | Downloaded model weights and LoRA packs |
| `%LOCALAPPDATA%\FreepikAIPro\Logs\` | Rolling log files, one per session |
| `%PROGRAMDATA%\FreepikAIPro\Presets\` | Machine-wide export and batch presets for all users |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Switch to Beta in Settings > Updates to receive preview builds |
| Auto-start with Windows | Off | Enables tray icon on login; useful for long batch jobs |
| GPU device index | 0 | Set to 1 or higher on multi-GPU workstations |
| Log level | Info | Bump to Debug when filing support reports |
| Telemetry | On (basic) | Set to Off in Settings > Privacy to disable usage pings |
| Cloud dispatch threshold | 8 GB VRAM | Jobs above this VRAM estimate route to cloud |
| Default export format | PNG | Options: PNG, WebP, JPEG, TIFF |

## Mode Comparison

| Generation Mode | Approx. Latency (512x512, RTX 3060) | Peak VRAM | Best For | When to Pick |
|-----------------|--------------------------------------|-----------|----------|---------------|
| Fast Local | 1.8 s | 4.2 GB | Rapid concept ideation | Drafting thumbnails and mood boards |
| Balanced Local | 4.5 s | 6.0 GB | Production stills | Client-ready hero images |
| High Quality Local | 14 s | 9.8 GB | Print and large formats | When max fidelity matters |
| Cloud Dispatch | 6 s + upload | <1 GB local | Low-VRAM laptops | GPU under 6 GB or shared machines |
| Upscale 4x Local | 22 s (1024px input) | 7.5 GB | Existing asset cleanup | Post-processing client photos |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Export current asset | `Ctrl+E` |
| Generate from prompt | `Ctrl+Enter` |
| Add mask to selection | `Shift+M` |
| Toggle before/after preview | `Ctrl+\` |
| Open batch queue | `Ctrl+B` |
| Open settings | `Ctrl+,` |
| Copy selected asset to clipboard | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | `<text>` | Text prompt for a single generation job |
| `--upscale` | `<factor>` | Upscale input by 2, 3, or 4 |
| `--input` | `<path>` | Source image or folder for batch jobs |
| `--output` | `<path>` | Destination directory for results |
| `--preset` | `<name>` | Load a saved export or batch preset |
| `--mode` | `fast\|balanced\|high\|cloud` | Force a generation mode override |
| `--seed` | `<int>` | Lock the seed for reproducible output |
| `--log-level` | `info\|debug\|error` | Override the configured log level for the run |

```bash
fpp-cli.exe --input "C:\Assets\in" --output "C:\Assets\out" --upscale 4 --mode high --log-level info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Job completed successfully |
| 2 | Invalid argument or missing input file |
| 4 | Model or preset not found |
| 8 | GPU or cloud dispatch failure |
| 16 | Output directory not writable |

## Troubleshooting

### Generation stalls at "Preparing model" for more than two minutes

Typically caused by a partial model download or a conflicting cache lock.

1. Close the app and confirm no `freepik-ai-pro.exe` process remains in Task Manager.
2. Delete the contents of `%LOCALAPPDATA%\FreepikAIPro\Models\` only if the log shows a checksum error; otherwise keep the folder.
3. Open Settings > Storage and run "Verify model cache" to re-hash files.
4. If a proxy or VPN is active, add `*.freepik.com` to the allow list before retrying.

### Canvas renders black or shows tiled artifacts on NVIDIA GPUs

Usually a driver or VRAM allocation issue on Windows 11.

1. Update to the latest NVIDIA Studio driver, not Game Ready.
2. In Settings > GPU, switch backend from Vulkan to CUDA (or vice versa) and restart.
3. Lower the "Cloud dispatch threshold" so jobs fit within VRAM.
4. If the issue persists, disable hardware acceleration under Settings > Rendering as a diagnostic step.

### Batch export writes zero files to the target directory

The most common cause is a preset that points to a missing output template.

1. Open the preset in `%PROGRAMDATA%\FreepikAIPro\Presets\` and confirm the output path field is populated.
2. Check Windows Defender Controlled Folder Access to ensure the target folder is allowed.
3. Verify the `--output` argument on any scheduled CLI job matches a folder that exists.
4. Re-run the single-file export first to confirm the preset is valid before batching.

### Account sign-in loops back to the login screen after successful auth

Often triggered by a stale token pointing to a rotated endpoint.

1. Sign out from Settings > Account.
2. Delete `%APPDATA%\FreepikAIPro\auth.bin` while the app is closed.
3. Clear the Windows Credential Manager entry named "Freepik AI Pro".
4. Re-launch the app and sign in again over a direct connection.

## FAQ

### Can I run generation with no network connection?

Yes, in Fast, Balanced, and High Quality local modes, provided the required models are already downloaded. Cloud dispatch and account verification require an internet connection on first use.

### Where do downloaded models live and how much space do they take?

Models live in `%LOCALAPPDATA%\FreepikAIPro\Models\`. The starter set is roughly 4 GB, and full packs push the folder past 20 GB, so plan for an NVMe or a roomy SSD.

### Does the helper CLI share presets with the GUI?

Yes. CLI jobs load the same JSON presets the GUI stores under `%PROGRAMDATA%\FreepikAIPro\Presets\`, so an admin can define a batch preset once and reuse it across scheduled tasks.

## Notes

Freepik AI Pro 2026 is a commercial product of Freepik Company S.L. Windows is a trademark of Microsoft Corporation. Model licensing and cloud usage terms are governed by the Freepik account agreement; this document is an independent technical reference.