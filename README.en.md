<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard Eye-Care Monitor" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Local-first kids' TV viewing-distance guardian · YOLOv8n ONNX full-body detection</b><br />
  Plays a voice reminder when a child enters the close zone; pauses and blocks the TV if they stay past the grace period, then resumes automatically once they step back.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.92%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#preview"><b>Preview</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#platforms"><b>Platforms & Downloads</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#config"><b>Config & API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Open an Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Deployment Guide</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Preview</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#platforms">Platforms & Downloads</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#config">Config & API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Privacy-First · Zero Cloud Uploads**  
> No accounts, no subscriptions, no telemetry, and no cloud uploads. By default it binds only to `127.0.0.1:47831`. Video frames are processed strictly in memory—no face recognition and no identity profiles.

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n Full-Body Detection</h3>
      <p>Detects the COCO <code>person</code> class instead of only faces—reliably spotting children facing away, sideways, crouching, or looking down. Uses DirectML GPU acceleration first on Windows, with automatic fallback to CPU on error.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Polygon Close Zone + Staged State Machine</h3>
      <p>Click 4–8 points on the dashboard preview to draw the danger zone, evaluated by the bottom center (foot point) of each bounding box. Strictly follows <code>Monitoring → Warning → Enforcing → Cooldown → Resume</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Multi-Adapter TV Control & Blocking</h3>
      <p>Supports Android TV / TV boxes via ADB, Roku ECP, generic HTTP webhooks, and command templates (HDMI-CEC / IR). Can switch to Home, zero brightness, or display a local blocker image.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Zero-Lag Single Slot + Crash Recovery</h3>
      <p>A single-slot latest-frame buffer prevents queue buildup; MJPEG encoding is skipped when no browser is viewing. Persists <code>runtime-state.json</code> before enforcement so the TV is automatically restored after an unexpected restart.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Preview

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="TV Guard Local Web Dashboard" />
      <br /><sub><b>Local Web Dashboard</b> · Live MJPEG preview / Zone calibration / Parent mode / Event feed</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Blocker Screen Sample" />
      <br /><sub><b>Blocker Screen Sample</b> · Android TV box <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> Accessible at `http://127.0.0.1:47831` by default. If you bind to `0.0.0.0`, `web.auth_token` must be set or the program will refuse to start.

---

<a id="architecture"></a>
## 🏗️ Architecture

**Detection & Enforcement Pipeline**

```mermaid
flowchart LR
    Cam["Camera Capture (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX Full-Body Detection + IoU Tracker"]
    Det --> Zone["Close-Zone Polygon Check (Foot Point / Overlap Ratio)"]
    Zone --> FSM["State Machine (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Voice Reminder (Windows SAPI)"]
    FSM --> TV["TV Control (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Local Web Dashboard (MJPEG / API / Calibration)"]
```

**6-Crate Parallel Cargo Workspace & DDD Layered Architecture**

```mermaid
flowchart BT
    subgraph L0["L0: Pure Domain Geometry / Policy / Config (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4-Way Parallel Hardware / Vision / Web Layer"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: Daemon Main Loop & CLI Entry"]
        tv_guard_app["tv-guard-app (bin: tv-guard)"]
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

### Tech Stack Overview

| Layer | Technology / Notes |
|---|---|
| Inference Engine | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml` GPU acceleration), model `models/yolov8n.onnx` |
| Camera Capture | `nokhwa 0.10.11` (Windows MSMF USB), `ffmpeg` subprocess (RTSP), Mock |
| Image Processing | `image 0.25` (PNG/JPEG encoding/decoding, overlays) |
| Web Framework | `axum 0.8` + `async-stream 0.3` (REST API, MJPEG stream, dashboard hosting) |
| Async Runtime | `tokio 1.54` (multi-threaded, timers, processes, networking, files, signals) |
| HTTP / Serialization | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| System Integration | `windows-service 0.8.1`, `windows-sys 0.61` (SAPI audio playback, JobObject, single-instance mutex) |
| Container (optional) | `Dockerfile` (headless RTSP/Mock image) |

<details>
<summary><b>🧩 Expand for Crate Breakdown & Repository Layout</b></summary>

| Layer / Crate | Isolated Heavy Dependencies / Boundary | Direct Benefit |
|---|---|---|
| `crates/tvg-domain` | TOML config, geometry, close-zone policy, IoU tracker, event/state models and traits | Zero hardware/network dependencies; sub-second `cargo test -p tvg-domain` |
| `crates/tvg-infra-vision` | YOLOv8n ONNX detector; isolates `ort`, `cfg(windows)` `directml`, `image` | Compiles in parallel with camera, actuators, and web |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock capture; isolates `cfg(windows)` `nokhwa` | Clean Linux Docker / macOS RTSP/Mock builds without Windows deps |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, overlay, Windows service, single-instance | Platform system APIs strictly scoped to Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, embedded `assets/dashboard.html`, MJPEG stream | Web changes skip recompiling ONNX and camera crates |
| `crates/tv-guard-app` | Main loop orchestration, `clap` CLI, macOS `clang_rt.osx` `build.rs` | Preserves `DirectML.dll` output and `Dockerfile` compatibility unchanged |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Domain layer: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infrastructure: YOLOv8n ONNX / DirectML inference & NMS
│  ├─ tvg-infra-camera/       Infrastructure: MSMF / RTSP / Mock camera capture
│  ├─ tvg-infra-actuators/    Infrastructure: ADB / Roku / HTTP / Command, SAPI, overlay, Windows service, single-instance
│  ├─ tvg-interfaces-web/     Interface layer: Axum local Web dashboard, HTTP API & MJPEG preview
│  └─ tv-guard-app/           Entry point & orchestration (main.rs / app.rs / build.rs)
├─ models/                    YOLOv8n model (yolov8n.onnx, AGPL-3.0) & MODEL_LICENSE.md
├─ assets/                    dashboard.html, dashboard screenshot, blocker image
├─ docs/                      Design, deployment, API, platform boundaries, verification, feedback & release notes
├─ scripts/                   Model download, blocker image generator, voice test, startup & ADB setup scripts
├─ .github/workflows/         Unified release workflow (release.yml)
├─ config.example.toml        Sample config (also includes config.demo.toml / config.docker.toml)
├─ Dockerfile                 Headless RTSP/Mock image build
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Supported Platforms & Artifacts

Download from the [latest Release](https://github.com/shuying-code/tv-guard/releases) (includes `SHA256SUMS.txt`):

| Platform | Status | Camera | Voice / Background | Prebuilt Artifact |
|---|---|---|---|---|
| **Windows x64** | ✅ Hardware-verified (login startup) | MSMF USB (tested) / RTSP / Mock | SAPI / login startup or service | `tv-guard-v*-win64.zip` (includes `DirectML.dll` & model) |
| **macOS (Apple Silicon arm64)** | ✅ CI-built | RTSP (requires `ffmpeg`) / Mock | No SAPI / no Windows service | `tv-guard-v*-macos-arm64.tar.gz` (Intel not provided) |
| **Linux x64** | ✅ CI-built | RTSP (requires `ffmpeg`) / Mock | No SAPI / usable with systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (optional) | CI-built | RTSP / Mock | No audio / no USB | `ghcr.io/shuying-code/tv-guard:latest` |

> This release does not add native Linux V4L2 or macOS AVFoundation USB backends; macOS/Linux builds target RTSP/Mock deployments and protocol integration.

---

<a id="quick-start"></a>
## 🚀 Quick Start

### Windows Prebuilt Package

```powershell
# 1. Probe the USB camera and grab a test frame
.\tv-guard.exe probe-camera --grab probe.png

# 2. Copy and edit the config (at least update [camera] and [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Start the daemon and open http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. Run in background (login startup recommended for USB cameras; service for RTSP)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (Administrator)
# Uninstall: .\tv-guard.exe uninstall-startup  or  .\tv-guard.exe uninstall-service
```

### Docker (Headless RTSP / Mock)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Expand for Multi-Platform Source Builds & Android TV ADB Config Example</b></summary>

Requires **Rust 1.92+** (`edition = "2024"`). If the model file is missing, run `scripts/download-model.ps1`.

```powershell
# Windows (MSVC, requires Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, requires macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Android TV / TV Box (ADB) Configuration Example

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
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; try 85 (play/pause toggle) if ineffective
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Also supports **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **Command templates** (HDMI-CEC / IR CLI), and **Mock** adapters. Failed TV control calls automatically retry every 10 seconds.

</details>

---

<a id="config"></a>
## ⚙️ Config & API

<details>
<summary><b>Expand for Configuration Sections, Environment Variables, Data Dir & Web API Endpoints</b></summary>

### Configuration Sections (`config.example.toml`)

| Section | Description |
|---|---|
| `[app]` | Instance name, data directory, arm on startup, log level |
| `[camera]` | `msmf` / `rtsp` / `mock`, device index, resolution, FPS, `ffmpeg_path` |
| `[detection]` | Model path, confidence, NMS, thread count, interval, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Normalized close-zone polygon, foot-point check, overlap threshold |
| `[calibration]` | Ground homography, camera height, vertical FOV, adult reference box |
| `[policy]` | Target mode (`any_person` / `child_height` / `child_ratio`), trigger / grace / clear / cooldown durations |
| `[voice]` | SAPI voice parameters & reminder text (on non-Windows must set `enabled = false`, `engine = "none"`) |
| `[tv]` | Array of TV adapter targets (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Bind address, port (default `47831`), auth token |
| `[logging]` / `[privacy]` | Log directory (default `logs`), level; `retain_days` / `save_snapshots` are reserved fields |

Common environment variables: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Data directory: defaults to `%LOCALAPPDATA%\tv-guard` on Windows; on Linux / macOS set an explicit absolute path in `[app].data_dir`; Docker uses `/data/config.toml`.

### Web API (default `http://127.0.0.1:47831`)

When `web.auth_token` is configured, all endpoints except `/` and `/api/stream.mjpg` require `Authorization: Bearer <token>`; `/api/stream.mjpg` accepts `?token=<token>`.

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/` | Web dashboard page (`assets/dashboard.html`) |
| `GET` | `/api/status` | System status (state machine, arming, camera, detector, FPS, inference time, TV health, close zone) |
| `GET` | `/api/config` | Redacted runtime configuration |
| `GET` | `/api/events?limit=50` | JSON array of recent events |
| `GET` | `/api/stream.mjpg` | Live MJPEG stream (with close-zone and detection box overlays) |
| `POST` | `/api/arm` / `/api/disarm` | Arm / disarm (restores TV if currently enforcing) |
| `POST` | `/api/parent` / `/api/parent/clear` | Enter (`{"minutes": 30}`) / exit parent mode |
| `POST` | `/api/zone` | Save close-zone polygon to `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Test voice / pause / block / resume |

Full reference: [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Verification & Privacy

- **Windows hardware-verified**: 25 unit tests pass; end-to-end flow validated on a real USB/MSMF camera ("zone trigger → voice reminder → pause/block → leave & resume"); hidden login startup, single-instance mutex, and 10-second retry on failure verified.
- **Not hardware-verified**: Android TV box ADB, Roku, HTTP webhook, HDMI-CEC, and RTSP cameras require testing against your actual devices.
- **Privacy**: Video frames stay in memory only; no recording, snapshots, or uploads by default; no face recognition or embeddings; binds to loopback only by default.

---

<a id="faq"></a>
## ❓ FAQ

<details>
<summary><b>Can it tell whether a person is a child? Why not use face recognition?</b></summary>
A single RGB frame cannot reliably estimate age, so the default <code>any_person</code> mode is the most robust (<code>child_height</code> / <code>child_ratio</code> are heuristics). Full-body detection catches children facing away, sideways, looking down, or crouching without storing facial features.
</details>

<details>
<summary><b>Why can't Windows service mode see my USB camera?</b></summary>
Windows services run in Session 0, where some USB cameras cannot be accessed across sessions. Use <code>install-startup</code> for local USB cameras, and service mode for RTSP cameras.
</details>

<details>
<summary><b>Can macOS / Linux use a USB camera directly?</b></summary>
Not in this release. macOS/Linux builds target RTSP/Mock and do not include MSMF, SAPI, or Windows service integration.
</details>

<details>
<summary><b>What if the pause keycode doesn't work on my Android TV box?</b></summary>
Try <code>pause_keycode = 85</code>, or switch to a command template using <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>Can the model be used commercially?</b></summary>
The code is MIT-licensed; <code>models/yolov8n.onnx</code> comes from Ultralytics YOLOv8n under AGPL-3.0. Verify model licensing or replace it with a license-compatible model before commercial distribution. See <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Documentation & License

<details>
<summary><b>Expand for Full Documentation Index</b></summary>

| File | Contents |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architecture, detection/distance logic, zone calibration, TV adapters, state machine, privacy & crash recovery |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Camera placement, ADB, zone calibration, background execution & acceptance checklist |
| [docs/API.md](docs/API.md) | Web API reference |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker support boundaries & known limitations |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows verification results, test output & unverified boundaries |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 release notes |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n model license notice (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Contributing & Feedback

Issues and feedback are welcome on [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose). Please read the [Feedback Guide](docs/FEEDBACK.md) first.

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

<a href="https://github.com/shuying-code/tv-guard/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/tv-guard" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/tv-guard&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ If <b>TV Guard</b> helps protect your kids' eyesight, consider giving it a Star!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More Open Source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
