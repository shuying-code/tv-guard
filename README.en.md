<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard 电视护眼守卫" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# TV Guard (Children's TV Distance Guard)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**A local-first children's TV distance guardian.** Uses a camera to detect people entering the close zone in front of the TV, issues a voice reminder first, pauses and blocks the TV if they stay past the grace period, and automatically resumes playback once they step back.

> No account, no subscription, no telemetry, no cloud upload. Listens only on `127.0.0.1:47831` by default, and video frames are processed strictly in memory.

<p>
  <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard Local Dashboard](assets/screenshot-dashboard.png)

---

## Why Choose tv-guard

Children frequently creep closer to the TV while watching, which increases eye strain. TV Guard continuously monitors the area in front of the TV using a regular camera:

1. **Detects full bodies entering the close zone** (not just faces — works even when facing away, sideways, crouching, or looking down);
2. **Voice reminder first**: prompts the child in Chinese to step back from the TV;
3. **If still inside after the grace period**: pauses playback and optionally blocks the TV using Home screen, zero brightness, or an overlay image;
4. **Once clear and stable for a set duration**: automatically resumes playback;
5. **Runs silently in the background, local-first**: no account, no cloud upload; a local web dashboard lets you view the feed, calibrate the zone, and test TV controls.

### Why Not "Face Detection Only"?

Children often face away from the TV, sit sideways, crouch on the floor, or look down at toys, causing face detectors to miss heavily. TV Guard uses **full-body person detection** as its primary pipeline; only bounding boxes and zone geometry trigger rules. A single RGB frame cannot reliably determine age, so `target_mode = "any_person"` is the most reliable default; `child_height` / `child_ratio` are provided only as optional heuristics with documented limitations.

---

## Features

- **YOLOv8n ONNX full-body detection**: COCO `person` class, works when facing away/sideways/looking down; faces are not the primary detection path.
- **Polygon close zone + foot-point check**: pick 4–8 points to outline the danger zone in front of the TV and evaluate the bottom-center of each person box.
- **Staged state machine**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`, with debouncing, repeat reminders, and cooldown.
- **TV / set-top box control**: Android TV/Box ADB, Roku ECP, generic HTTP webhooks, and arbitrary command templates (HDMI-CEC/IR, etc.).
- **Screen blocking modes**: Android boxes support Home screen, zero brightness, and image overlay; HTTP/command adapters can trigger blocker APKs or smart-home scenes.
- **Chinese voice reminders**: Windows SAPI pre-generates cached WAV files played asynchronously without blocking detection.
- **Local Web dashboard**: live MJPEG preview, zone editor, status cards, event stream, test voice/pause/block/resume buttons, and parent mode.
- **Background operation**: Windows hidden login startup (Task Scheduler + Startup folder fallback, field-tested) or Windows Service (implemented, not independently field-verified); single-instance mutex prevents duplicates.
- **Crash recovery**: persists `runtime-state.json` before enforcing actions so the TV is automatically restored after an unexpected restart.
- **Privacy protection**: no recording, no disk snapshots, no uploads, and no face storage by default; dashboard binds to loopback only.

---

## Tech Stack & Architecture

| Layer | Tech / Notes |
|---|---|
| Inference Engine | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml` GPU acceleration), model `models/yolov8n.onnx` |
| Camera Capture | `nokhwa 0.10.11` (Windows MSMF USB), `ffmpeg` subprocess (RTSP), Mock |
| Image Processing | `image 0.25` (PNG/JPEG encode/decode, overlay) |
| Web Framework | `axum 0.8` + `async-stream 0.3` (REST API, MJPEG stream, dashboard hosting) |
| Async Runtime | `tokio 1.54` (multi-thread, timers, process, net, fs, signals) |
| HTTP Client | `reqwest 0.12` (`rustls-tls`, Webhook / Roku ECP) |
| Config & Serialization | `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Concurrency & Utilities | `parking_lot 0.12`, `chrono 0.4`, `rand 0.8`, `sha2 0.10`, `anyhow`, `async-trait` |
| Logging | `tracing` / `tracing-subscriber` / `tracing-appender` |
| Windows Integration | `windows-service 0.8.1`, `windows-sys 0.61` (SAPI audio playback, JobObject, single-instance mutex) |
| Container (optional) | `Dockerfile` (headless RTSP/Mock image) |

**6-Crate Parallel Cargo Workspace & DDD Four-Layer Architecture**

```text
tv-guard-app (composition root / app orchestration / CLI entry)
      │
      ├──► tvg-interfaces-web   (interfaces: Axum HTTP routes, API & MJPEG dashboard)
      ├──► tvg-infra-vision     (infrastructure: YOLOv8n ONNX / DirectML inference & NMS)
      ├──► tvg-infra-camera     (infrastructure: MSMF USB / FFmpeg RTSP / Mock capture)
      └──► tvg-infra-actuators  (infrastructure: ADB / Roku / HTTP / Command / SAPI / overlay / service / single-instance)
                    │
                    ▼
              tvg-domain (domain: config / event / frame / geometry / policy / state / tracker / traits)
```

### Processing Pipeline

```text
Camera capture (MSMF USB / FFmpeg RTSP / Mock)
        │
        ▼
YOLOv8n ONNX full-body detection → IoU track smoothing
        │
        ▼
Close-zone polygon check (foot point / overlap ratio) → debounced trigger
        │
        ▼
State machine: Monitoring → Warning → Enforcing → Cooldown → Monitoring
        │              │            │
        │              │            └─ ADB / Roku / HTTP / Command resume
        │              └─ Voice reminder (SAPI)
        └─ Web dashboard status / events / zone calibration
```

### Pause & Screen Blocking

Beyond sending a pause key, TV Guard can display a local image to prevent children from staring at the paused frame:

![Block screen example](assets/block-screen.png)

- Android box: `block_mode = "image"` opens `assets/block-screen.png` via an image viewer (requires ROM `file://` URI support; falls back to Home on failure);
- Android box: `block_mode = "home"` / `"brightness"` returns to Home or zeroes screen brightness;
- HTTP / command adapters: can invoke a blocker APK, smart-home scene, or HDMI-CEC input switch.

### Performance Design

- **Latest-frame only**: frames go into a single-slot latest-frame buffer; old frames are dropped when detection is busy to avoid queueing lag.
- **Throttled inference**: `detection.interval_ms` controls frequency (default 100ms, ~10 FPS).
- **Windows GPU acceleration**: `execution_provider = "auto"` benchmarks DirectML vs CPU at startup, preferring GPU and falling back cleanly if initialization fails or DirectML is slower.
- **On-demand MJPEG encoding**: runs on a dedicated thread; skips overlay and JPEG encoding completely when no browser is viewing.
- **Zero full-frame copy preprocessing**: reuses input buffers for letterbox + normalization.

### Why Split by Crate — Cargo Workspace Multi-Crate Parallelism

In Rust, **Cargo Workspace multi-crate parallelism** is the most common and highest-ROI engineering approach for compile speed and maintainability. Cargo's concurrency and incremental cache unit is the **Crate** (not individual `.rs` files): inside a single crate, front-end type-checking and borrow-checking run single-threaded, and editing one file rebuilds the entire crate. With a wide, flat DAG Workspace, downstream crates compile in parallel as soon as upstream `.rmeta` metadata is emitted (without waiting for LLVM codegen). Combined with `default-members = ["crates/tv-guard-app"]`, `[target.'cfg(...)'.dependencies]`, and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` and `opt-level = 2` for dependencies, `[profile.release-fast]`, and `[profile.release]` with `lto = "thin"` / `thin LTO`), both cold and incremental builds stay fast.

Previously, `tv-guard` bundled 5 heterogeneous native/async stacks (`ort` DirectML, `nokhwa` MSMF, `reqwest`, `axum 0.8`, `windows-service`/`windows-sys`) into one compilation unit alongside a legacy `domain/state.rs -> infrastructure` reverse dependency. The 6 Workspace members (`default-members = ["crates/tv-guard-app"]`) isolate those boundaries cleanly:

```mermaid
flowchart BT
    subgraph L0["L0: Pure Domain Geometry / Policy / Config (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4-Way Hardware / Vision / Web Parallel Layer"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: Daemon Loop & CLI Shell (default-members)"]
        tv_guard_app["tv-guard-app<br/>bin: tv-guard · clap + macOS build.rs"]
    end

    tvg_domain --> tvg_infra_vision
    tvg_domain --> tvg_infra_camera
    tvg_domain --> tvg_infra_actuators
    tvg_domain --> tvg_interfaces_web

    tvg_infra_vision --> tv_guard_app
    tvg_infra_camera --> tv_guard_app
    tvg_infra_actuators --> tv_guard_app
    tvg_interfaces_web --> tv_guard_app
```

| Layer / Crate | Isolated Heavy Deps or Decoupling Boundary | Direct Benefit |
|---|---|---|
| `crates/tvg-domain` (Domain) | TOML config schema, `config.example.toml`, geometry, zone policy, IoU tracker, event/state models, hardware traits; zero hardware/network heavy deps | Breaks the legacy `domain/state.rs -> infrastructure` reverse dep, emits `.rmeta` in ~1s, and enables sub-second offline algorithm unit tests |
| `crates/tvg-infra-vision` (Infra) | YOLOv8n ONNX detector; isolates `ort`, `[target.'cfg(windows)'.dependencies]` `directml`, and `image` | Compiles in 4-way parallel with camera, actuators, and web; isolates inference rebuilds |
| `crates/tvg-infra-camera` (Infra) | MSMF/RTSP/Mock camera capture; isolates `[target.'cfg(windows)'.dependencies]` `nokhwa` (`input-msmf`) | Compiles in parallel; keeps Linux Docker and macOS RTSP/Mock builds clean without Windows deps |
| `crates/tvg-infra-actuators` (Infra) | ADB/Roku/HTTP/Command TV control, SAPI audio, overlay, Windows service, single-instance; isolates `reqwest` and `cfg(windows)` `windows-service`/`windows-sys` | Compiles in parallel; confines Windows system APIs strictly to `cfg(windows)` |
| `crates/tvg-interfaces-web` (Interfaces) | Isolates `axum 0.8`, `async-stream`, embedded `assets/dashboard.html`, REST API & MJPEG stream | Compiles in 4-way parallel alongside the 3 infra crates; decouples UI/API work from hardware |
| `crates/tv-guard-app` (pkg & bin: `tv-guard`) | Main loop orchestration, `clap` CLI, `build.rs` for macOS `clang_rt.osx` | Keeps `DirectML.dll` output and `Dockerfile` zero-change compatible |

**Incremental & Cross-Platform Build Wins**

- **Web edits skip heavy native stacks**: editing `assets/dashboard.html` or the Web API rebuilds only `tvg-interfaces-web` and `tv-guard-app`, skipping ONNX and camera crates.
- **Fast pure-algorithm tests**: `cargo test -p tvg-domain` verifies geometry, zone policy, IoU tracking, and state logic offline in under a second.
- **Clean cross-platform CI**: strict `cfg(windows)` isolation keeps `directml`, `nokhwa` (`input-msmf`), and `windows-service`/`windows-sys` out of Linux Docker and macOS CI builds.
- **Zero-change workflow**: `default-members = ["crates/tv-guard-app"]` preserves default `cargo build` / `cargo run` ergonomics as well as `DirectML.dll` output and `Dockerfile` compatibility.

---

## Web Dashboard

Default `http://127.0.0.1:47831` (`assets/dashboard.html`):

- **Status cards**: arming state, camera, detector, FPS, inference latency, TV adapter health;
- **Live preview**: MJPEG stream with zone polygon and bounding box overlays;
- **Zone calibration**: drag 4–8 polygon vertices and save directly to `config.toml`;
- **Controls & self-test**: arm/disarm, parent mode, test voice/pause/block/resume;
- **Event stream**: recent state transitions and errors.

Binding to `0.0.0.0` requires `web.auth_token`, otherwise the application refuses to start.

---

## Supported Platforms

| Platform | Status | Camera | Voice | Background Mode | Notes |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Field-verified (login startup); Windows Service not independently verified | MSMF USB (tested) / RTSP (code path) / Mock | SAPI Chinese | Login startup (tested) / Windows Service (implemented) | Recommended home platform; Release includes `tv-guard.exe` + `DirectML.dll` + model |
| **macOS (Apple Silicon arm64)** | ✅ CI built | RTSP (code path) / Mock | None (SAPI is Windows-only) | No Windows Service | **No native MSMF USB, SAPI, or Windows Service**; RTSP requires `ffmpeg`; Intel x86_64 not prebuilt |
| **Linux x64** | ✅ CI built | RTSP (code path) / Mock | None (SAPI is Windows-only) | No Windows Service | **No native MSMF USB, SAPI, or Windows Service**; RTSP requires `ffmpeg`; can be managed via systemd |
| **Docker** (optional) | CI built (not field-tested) | RTSP / Mock | No audio | Container orchestration | Headless RTSP/Mock only; **no USB, no audio, no Windows Service** |

> This release does not add native Linux V4L2 or macOS AVFoundation USB backends. macOS/Linux CI artifacts target RTSP/Mock deployment and protocol testing.

---

## Build

Requires **Rust 1.92+** (`edition = "2024"`, minimum for `ort` 2.0 rc). The model is bundled at `models/yolov8n.onnx`; if missing, run `scripts/download-model.ps1` (Windows) or download from Hugging Face.

### Windows (MSVC)

```powershell
# Requires Visual Studio Build Tools (C++ and Windows SDK)
cargo build --release
```

Output: `target\release\tv-guard.exe` alongside `DirectML.dll`. Release packages also include `models/`, `config.example.toml`, `assets/`, `docs/`, and `scripts/`.

### macOS

Requires **macOS 13.4+ (Apple Silicon arm64)**:

```bash
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release
```

### Linux (Debian/Ubuntu)

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

---

## Prebuilt / Cross-Platform Artifacts

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **Windows x64**: `tv-guard-v*-win64.zip` (`tv-guard.exe`, `DirectML.dll`, model, config, docs, scripts)
- **macOS arm64**: `tv-guard-v*-macos-arm64.tar.gz` (Apple Silicon; RTSP/Mock)
- **Linux x64**: `tv-guard-v*-linux-x64.tar.gz` (RTSP/Mock)
- **SHA256SUMS**: every Release includes `SHA256SUMS.txt`
- **Unified release workflow**: `.github/workflows/release.yml` (`Release Build`) supports manual dispatch (auto-incrementing `vXX.XX.XX` tags) and `vXX.XX.XX` tag pushes, building Windows x64 / macOS arm64 / Linux x64 artifacts and GHCR images in parallel with `SHA256SUMS.txt`.

### Container Image (GHCR, optional headless RTSP)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

`config.docker.toml` defaults to Mock mode. For production, switch to RTSP with `rtsp_url` and set a strong `web.auth_token`. Containers have **no audio device, no USB camera, and no Windows Service**.

---

## Usage

### Windows Quick Start

#### 1. Probe Camera

```powershell
.\tv-guard.exe probe-camera --grab probe.png
```

Lists USB cameras and captures one frame to `probe.png`.

#### 2. Configure

```powershell
Copy-Item config.example.toml config.toml
notepad config.toml
```

Update at least `[camera]`, `[[tv.targets]]`, and verify `[web]` (default `127.0.0.1:47831`).

#### 3. Run

```powershell
.\tv-guard.exe run --config config.toml
```

Open <http://127.0.0.1:47831>, click "Edit Zone" to draw 4–8 points, click "Save Zone", and verify with the test voice/pause/block/resume buttons.

#### 4. Background Startup

For USB cameras, hidden login startup is recommended (Windows Services run in Session 0 and may not access USB devices):

```powershell
.\tv-guard.exe install-startup --config config.toml
```

For RTSP network cameras, you can install as a Windows Service (Administrator):

```powershell
.\tv-guard.exe install-service --config config.toml
```

Uninstall:

```powershell
.\tv-guard.exe uninstall-startup
.\tv-guard.exe uninstall-service
```

### macOS / Linux (RTSP / Mock)

```bash
cp config.example.toml config.toml
# Edit config.toml:
#   [camera] backend = "rtsp"
#   rtsp_url = "rtsp://user:pass@192.168.1.50:554/stream1"
#   [voice] enabled = false
cargo build --release
./target/release/tv-guard run --config config.toml
```

Use `backend = "mock"` for hardware-free testing.

### Android TV / Set-Top Box (ADB)

Enable developer options and network debugging on the box, then verify:

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "Living Room Box"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; try 85 if unsupported
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Actions: `pause` sends the pause key; `block` records foreground app then goes Home / dims brightness / shows blocker image; `resume` restores brightness, relaunches the app (optional), and sends play.

### Generic TV Adapters

- **Roku (ECP)**: `/keypress/Play`, `/keypress/Home`, `/launch/<app-id>`;
- **HTTP Webhook**: Home Assistant, Node-RED, ESP32 IR gateways;
- **Command Template**: HDMI-CEC (`cec-client`), IR CLI, vendor scripts;
- **Mock Adapter**: demos and automated testing.

Multiple adapters can coexist; failed control calls retry automatically every 10 seconds.

---

## Configuration

Full example: `config.example.toml` (also `config.demo.toml`, `config.docker.toml`).

| Section | Description |
|---|---|
| `[app]` | Instance name, data directory, arm on start, log level |
| `[camera]` | `msmf` / `rtsp` / `mock`, device index, resolution, FPS, `ffmpeg_path` |
| `[detection]` | Model path, confidence, NMS, threads, interval, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Normalized close-zone polygon, foot-point check, overlap threshold |
| `[calibration]` | Floor homography, camera height, vertical FOV, adult reference box |
| `[policy]` | Target mode (`any_person` / `child_height` / `child_ratio`), trigger/grace/clear/cooldown timers |
| `[voice]` | SAPI voice parameters and messages (set `enabled = false`, `engine = "none"` off Windows) |
| `[tv]` | Array of TV adapters (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Bind address, port (default `47831`), auth token |
| `[logging]` | Log directory (default `logs`), level; `retain_days` is reserved (not yet enforced) |
| `[privacy]` | `save_snapshots` is reserved (not yet implemented) |

**Environment Variables**:

| Variable | Description |
|---|---|
| `TV_GUARD_LOG` | Overrides `[logging].level` (e.g., `info`, `debug`) |
| `TV_GUARD_BENCH_IMAGE` | Image path for manual detector benchmark tests |
| `LOCALAPPDATA` / `APPDATA` / `USERPROFILE` | Resolves default data dir and Startup folder on Windows |
| `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS` | Specifies `13.4` deployment target on macOS builds |
| `CC` | C compiler for macOS `build.rs` helper (default `clang`) |

---

## Workspace & Data Directory

Runtime data includes `events.jsonl`, cached voice WAVs (`voice/`), and crash-recovery state (`runtime-state.json`):

| Platform | Default Path |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` (falls back to `%APPDATA%` / `%USERPROFILE%`) |
| Linux / macOS | Set an explicit absolute path in `[app].data_dir` (e.g., `/home/<user>/.local/share/tv-guard`); `%LOCALAPPDATA%` is not expanded |
| Docker | `/data/config.toml` (mounted volume) |

Application logs are written to `logs/` under the working directory by default.

---

## API Overview

Default `http://127.0.0.1:47831`. When `web.auth_token` is set, endpoints except `/` and `/api/stream.mjpg` require `Authorization: Bearer <token>`; `/api/stream.mjpg` uses `?token=<token>`.

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/` | Web dashboard (`assets/dashboard.html`) |
| `GET` | `/api/status` | System status (state, armed, camera, detector, FPS, inference ms, TV health, zone polygon) |
| `GET` | `/api/config` | Redacted runtime config (`web.auth_token` cleared) |
| `GET` | `/api/events?limit=50` | Recent events JSON array |
| `GET` | `/api/stream.mjpg` | Live MJPEG video stream with zone and box overlays |
| `POST` | `/api/arm` | Arm monitoring |
| `POST` | `/api/disarm` | Disarm (resumes TV if currently enforcing) |
| `POST` | `/api/parent` | Enter parent mode (`{"minutes": 30}`) |
| `POST` | `/api/parent/clear` | Exit parent mode |
| `POST` | `/api/zone` | Save zone polygon to `config.toml` |
| `POST` | `/api/test/voice` | Play test voice reminder |
| `POST` | `/api/test/pause` | Pause all TV adapters |
| `POST` | `/api/test/block` | Block all TV adapters |
| `POST` | `/api/test/resume` | Resume all TV adapters |

See [docs/API.md](docs/API.md) for details.

---

## Privacy & Security

- Video frames are processed only in memory; no recording, snapshots, or uploads by default;
- Event logs contain only timestamps, target counts, zone state, and action results — never faces or frames;
- No face recognition, no face embeddings, no identity profiles;
- Listens on loopback only by default; LAN access requires `auth_token`;
- Install cameras in shared family spaces and inform children that the system is active.

---

## Project Structure

Refactored into a **6-Crate Parallel Cargo Workspace** (DDD four-layer architecture + standalone app binary):

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Domain layer: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infrastructure: YOLOv8n ONNX / DirectML inference & NMS (detector.rs)
│  ├─ tvg-infra-camera/       Infrastructure: MSMF / RTSP / Mock camera capture (camera.rs)
│  ├─ tvg-infra-actuators/    Infrastructure: ADB / Roku / HTTP / Command TV control, SAPI voice, overlay, Windows service, single-instance
│  ├─ tvg-interfaces-web/     Interfaces: Axum local web dashboard, HTTP API & MJPEG preview
│  └─ tv-guard-app/           Entry & orchestration (main.rs / app.rs / build.rs): CLI, service install, main loop
├─ models/                    YOLOv8n model (yolov8n.onnx, AGPL-3.0) and MODEL_LICENSE.md
├─ assets/                    dashboard.html, dashboard screenshot, block screen image
├─ docs/                      Design, deployment, API, platforms, verification, feedback & release notes
├─ scripts/                   Model download, block screen, voice test, startup & ADB setup scripts
├─ .github/workflows/         Unified release workflow (release.yml)
├─ config.example.toml        Sample configs (plus config.demo.toml / config.docker.toml)
├─ Dockerfile                 Headless RTSP/Mock image build
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Verification

- **Windows field test**: all 25 unit tests pass (1 manual benchmark ignored by default); full USB/MSMF loop verified end-to-end.
- **Mock loop**: `monitoring → warning → enforcing → cooldown → monitoring` verified automatically.
- **Windows background features**: hidden login startup, single-instance mutex, and 10s retry on TV control failure verified.
- **Cross-platform builds**: GitHub Actions builds release artifacts and checksums for Windows x64 / macOS arm64 / Linux x64; macOS/Linux cover RTSP/Mock builds only.
- **Not yet field-tested**: Android TV ADB, Roku, Home Assistant/HTTP, HDMI-CEC templates, and real RTSP cameras require on-site device verification.

---

## FAQ

**Q: Can it tell whether a person is a child?**
No. A single RGB image cannot reliably determine age. `any_person` is the most reliable default; `child_height` / `child_ratio` are optional heuristics requiring calibration.

**Q: Why not use face recognition?**
Children frequently face away, sit sideways, crouch, or look down, causing missed detections. Full-body detection is more reliable and avoids collecting facial features.

**Q: Why can't Windows Service mode see my USB camera?**
Windows Services run in Session 0 where many USB devices are inaccessible across sessions. Use `install-startup` for USB cameras and reserve service mode for RTSP cameras.

**Q: Can macOS/Linux use USB cameras directly?**
Not in this release. macOS/Linux builds target RTSP/Mock only without MSMF/SAPI/Windows Service.

**Q: What if Android TV pause key doesn't work?**
Try `pause_keycode = 85` or switch to a `cmd media_session dispatch pause/play` command template.

**Q: Can the model be used commercially?**
The code is MIT; `models/yolov8n.onnx` is Ultralytics YOLOv8n under AGPL-3.0. Verify model licensing or substitute a permissively licensed model before commercial distribution.

---

## Feedback (Issues)

Found a bug or have a suggestion? Open an issue at <https://github.com/shuying-code/tv-guard/issues/new/choose>. Please read **[docs/FEEDBACK.md](docs/FEEDBACK.md)** first and include your version, OS, camera backend, config snippet, and logs.

- **🐞 Bug Report**: reproducible issues, crashes, errors
- **💡 Feature Request**: new features or improvements
- **❓ Question / Usage**: configuration and general questions

---

## Release Summary

- **6-Crate Parallel Architecture (v0.2.0)**: split into `tvg-domain`, `tvg-infra-vision`, `tvg-infra-camera`, `tvg-infra-actuators`, `tvg-interfaces-web`, and `tv-guard-app` for faster parallel builds and clearer DDD boundaries.
- **Unified Release Workflow**: consolidated into `.github/workflows/release.yml` (`Release Build`) with auto-incrementing `vXX.XX.XX` tags, parallel Windows x64 / macOS arm64 / Linux x64 artifacts, GHCR image, and `SHA256SUMS.txt`.
- **Performance Optimizations**: latest-frame single-slot queue, Windows DirectML GPU auto-benchmarking, zero-copy preprocessing, and on-demand MJPEG encoding.
- **Line-by-Line Chinese Comments**: added comprehensive Chinese comments across all Rust source files.
- **10-Language READMEs**: synchronized documentation across 10 languages.
- See [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| File | Description |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architecture, detection/distance logic, zone calibration, TV adapters, state machine, privacy & recovery |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Camera placement, ADB, zone calibration, background mode & acceptance checklist |
| [docs/API.md](docs/API.md) | Web API reference |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker support matrix and limitations |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows verification, test results, and unverified boundaries |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | User feedback guide |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 release notes |
| [CHANGELOG.md](CHANGELOG.md) | Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing guide |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n model license details |

---

## License

Code: [MIT](LICENSE). Model: `models/yolov8n.onnx` is Ultralytics YOLOv8n under AGPL-3.0; see [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ Back to Top</a> ·
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More by @shuying-code</a>
  </p>
</div>
