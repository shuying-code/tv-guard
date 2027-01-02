# TV Guard (TV-Abstandswächter für Kinder)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Local-First-System zur Überwachung des Fernsehabstands von Kindern.** Eine Kamera erkennt Personen in der Nahzone vor dem Fernseher, gibt zuerst eine Sprachwarnung aus, pausiert und blockiert den TV nach Ablauf der Schonfrist und setzt die Wiedergabe automatisch fort, sobald der Bereich frei ist.

> Kein Konto, kein Abo, keine Telemetrie, kein Cloud-Upload. Lauscht standardmäßig nur auf `127.0.0.1:47831`; Videobilder werden ausschließlich im Arbeitsspeicher verarbeitet.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard lokales Dashboard](assets/screenshot-dashboard.png)

---

## Warum tv-guard

1. **Ganzkörpererkennung**: zuverlässig auch von hinten, seitlich oder in der Hocke.
2. **Stufenweise Reaktion**: Sprachwarnung → Schonfrist → Pause/Blockierung → automatische Fortsetzung.
3. **Datenschutz**: keine Aufzeichnung, keine Screenshots, keine Cloud.
4. **Lokales Web-Dashboard**: Live-MJPEG, Polygon-Zonenkalibrierung und Steuerungstests.

---

## Funktionen

- **YOLOv8n ONNX** (COCO-Klasse `person`).
- **Polygon-Nahzone + Fußpunktprüfung** (4–8 Punkte).
- **Zustandsautomat**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`.
- **TV-/Box-Steuerung**: Android TV ADB, Roku ECP, HTTP-Webhook, Befehlsvorlagen (HDMI-CEC/IR).
- **Blockiermodi**: Startbildschirm, Helligkeit Null oder Bild (`assets/block-screen.png`).
- **Sprachhinweise**: asynchroner WAV-Cache via Windows SAPI.
- **Hintergrundbetrieb & Wiederherstellung**: versteckter Anmelde-Autostart / Windows-Dienst, `runtime-state.json`.

---

## Tech-Stack & Architektur

| Schicht | Technologien |
|---|---|
| Inferenz | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| Kamera | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| Bild / Web | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| Config / Logs | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows | `windows-service 0.8.1`, `windows-sys 0.61` |
| Container (opt.) | `Dockerfile` (Headless RTSP/Mock) |

**Paralleler 6-Crate Cargo Workspace & DDD (4 Schichten)**

```text
tv-guard-app (Kompositionswurzel / Orchestrierung / CLI)
      │
      ├──► tvg-interfaces-web   (Schnittstellen: Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (Infrastruktur: YOLOv8n ONNX / DirectML)
      ├──► tvg-infra-camera     (Infrastruktur: MSMF / RTSP / Mock)
      └──► tvg-infra-actuators  (Infrastruktur: ADB / Roku / HTTP / Command / SAPI / Dienst)
                    │
                    ▼
              tvg-domain (Domäne: config / event / frame / geometry / policy / state / tracker / traits)
```

![Beispiel Blockbildschirm](assets/block-screen.png)

### Warum nach Crate aufteilen — Paralleler Multi-Crate Cargo Workspace

In Rust ist ein **paralleler Multi-Crate Cargo Workspace** der gängigste Ansatz mit dem höchsten ROI für Build-Geschwindigkeit und Wartbarkeit. Die Parallelisierungs- und inkrementelle Cache-Einheit von Cargo ist das **Crate** (nicht einzelne `.rs`-Dateien): innerhalb eines einzelnen Crates laufen Typ- und Borrow-Checking single-threaded, und jede Änderung baut das gesamte Crate neu. In einem breiten, flachen DAG-Workspace kompilieren nachgelagerte Crates parallel, sobald die vorgelagerten `.rmeta`-Metadaten erzeugt sind (ohne auf LLVM-Codegen zu warten). Zusammen mit `default-members = ["crates/tv-guard-app"]`, `[target.'cfg(...)'.dependencies]` und gestuften Profilen (`[profile.dev]` mit `debug = "line-tables-only"` und `opt-level = 2` für Abhängigkeiten, `[profile.release-fast]` sowie `[profile.release]` mit `lto = "thin"` / `thin LTO`) beschleunigt das sowohl Cold- als auch Incremental-Builds.

Zuvor bündelte `tv-guard` 5 heterogene native/asynchrone Stacks (`ort` DirectML, `nokhwa` MSMF, `reqwest`, `axum 0.8`, `windows-service`/`windows-sys`) sowie die Alt-Rückwärtsabhängigkeit `domain/state.rs -> infrastructure` in einer Kompiliereinheit. Die 6 Workspace-Mitglieder (`default-members = ["crates/tv-guard-app"]`) trennen diese Grenzen sauber:

```mermaid
flowchart BT
    subgraph L0["L0: Reine Domäne: Geometrie / Richtlinie / Config (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4-fach parallele Hardware- / Vision- / Web-Schicht"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: Daemon-Schleife & CLI-Shell (default-members)"]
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

| Schicht / Crate | Isolierte Abhängigkeiten / Entkopplungsgrenze | Direkter Nutzen |
|---|---|---|
| `crates/tvg-domain` (Domäne) | TOML-Konfigschema, `config.example.toml`, Geometrie, Zonenrichtlinie, IoU-Tracker, Event-/Zustandsmodelle, Hardware-Traits (keine schweren Deps) | Bricht `domain/state.rs -> infrastructure` auf, liefert `.rmeta` in ~1s und ermöglicht Offline-Unit-Tests unter einer Sekunde |
| `crates/tvg-infra-vision` (Infra) | YOLOv8n-ONNX-Detektor; isoliert `ort`, `[target.'cfg(windows)'.dependencies]` `directml` und `image` | Kompiliert 4-fach parallel mit Kamera, Aktoren und Web |
| `crates/tvg-infra-camera` (Infra) | MSMF/RTSP/Mock-Aufnahme; isoliert `[target.'cfg(windows)'.dependencies]` `nokhwa` (`input-msmf`) | Hält Linux-Docker- / macOS-RTSP/Mock-Builds frei von Windows-Abhängigkeiten |
| `crates/tvg-infra-actuators` (Infra) | ADB/Roku/HTTP/Command-Steuerung, SAPI-Audio, Overlay, Windows-Dienst, Single-Instance; isoliert `reqwest` und `cfg(windows)` `windows-service`/`windows-sys` | Parallele Builds und strikt auf Windows begrenzte System-APIs |
| `crates/tvg-interfaces-web` (Schnittstellen) | `axum 0.8`, `async-stream`, eingebettetes `assets/dashboard.html`, REST-API & MJPEG-Stream | Kompiliert 4-fach parallel neben den 3 Infra-Crates |
| `crates/tv-guard-app` (pkg & bin: `tv-guard`) | Hauptschleifen-Orchestrierung, `clap`-CLI, `build.rs` für macOS `clang_rt.osx` | Hält `DirectML.dll`-Ausgabe und `Dockerfile` unverändert kompatibel |

**Vorteile bei inkrementellen & plattformübergreifenden Builds**

- **Web-Änderungen überspringen schwere Stacks**: Änderungen an `assets/dashboard.html` oder der Web-API lassen ONNX und Kamera unangetastet.
- **Schnelle reine Algorithmustests**: `cargo test -p tvg-domain` prüft Geometrie, Richtlinie und Tracker offline in unter einer Sekunde.
- **Saubere Cross-Platform-CI**: strikte `cfg(windows)`-Isolation hält Linux Docker und macOS CI zuverlässig grün.
- **Kein Bruch bestehender Abläufe**: `default-members = ["crates/tv-guard-app"]` bewahrt Standard-Builds, `DirectML.dll` und `Dockerfile`.

---

## Web-Konsole

Standard `http://127.0.0.1:47831` (`assets/dashboard.html`). Bei Bindung an `0.0.0.0` ist `web.auth_token` Pflicht.

---

## Unterstützte Plattformen

| Plattform | Status | Kamera | Sprache | Hintergrund | Hinweise |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Getestet | MSMF USB / RTSP / Mock | SAPI | Autostart / Dienst | Empfohlen |
| **macOS (arm64)** | ✅ CI-Build | RTSP / Mock | Nein | Nein | Benötigt `ffmpeg` |
| **Linux x64** | ✅ CI-Build | RTSP / Mock | Nein | Nein | Benötigt `ffmpeg` |
| **Docker** (opt.) | CI-Build | RTSP / Mock | Nein | Container | Nur Headless |

---

## Build

Erfordert **Rust 1.92+** (`edition = "2024"`).

```powershell
# Windows
cargo build --release
```

```bash
# macOS (arm64, 13.4+)
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian/Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

---

## Vorkompilierte Artefakte

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **Einheitlicher Workflow**: `.github/workflows/release.yml` (`Release Build`) — Auto-Inkrement `vXX.XX.XX`, parallele Builds Windows/macOS/Linux, GHCR-Image & `SHA256SUMS.txt`.

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## Verwendung

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

Hintergrund: `install-startup` (USB empfohlen) / `install-service` (RTSP als Administrator).

---

## Konfiguration & Daten

Beispiel: `config.example.toml`. Umgebungsvariablen: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| Plattform | Datenpfad |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | Absoluter Pfad in `[app].data_dir` |
| Docker | `/data/config.toml` |

---

## API-Übersicht

Standard `http://127.0.0.1:47831`. Mit `web.auth_token` ist `Authorization: Bearer <token>` erforderlich (`?token=<token>` für `/api/stream.mjpg`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

Details: [docs/API.md](docs/API.md).

---

## Projektstruktur

**6-Crate Cargo Workspace**:

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/
│  ├─ tvg-infra-vision/
│  ├─ tvg-infra-camera/
│  ├─ tvg-infra-actuators/
│  ├─ tvg-interfaces-web/
│  └─ tv-guard-app/
├─ models/                yolov8n.onnx (AGPL-3.0) & MODEL_LICENSE.md
├─ assets/                dashboard.html, Screenshots, Blockbild
├─ docs/
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## Verifizierung

25 Unit-Tests unter Windows bestanden und vollständiger USB/MSMF-Ablauf geprüft. CI-Builds auf Windows, macOS und Linux erfolgreich.

---

## FAQ

- **Erkennt es Kinder zuverlässig?** Nein, ein einzelnes RGB-Bild erlaubt keine sichere Altersschätzung; `any_person` ist empfohlen.
- **Warum keine Gesichtserkennung?** Kinder drehen sich häufig weg oder schauen nach unten.
- **Windows-Dienst sieht keine USB-Kamera**: Session-0-Einschränkung; `install-startup` nutzen.
- **Kommerzielle Nutzung**: Code ist MIT; `models/yolov8n.onnx` ist AGPL-3.0.

---

## Feedback (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (siehe **[docs/FEEDBACK.md](docs/FEEDBACK.md)**).

---

## Update-Zusammenfassung

- **Parallele 6-Crate-Architektur (v0.2.0)**, einheitlicher `.github/workflows/release.yml`, Leistungsoptimierungen, chinesische Zeilenkommentare im Rust-Code und READMEs in 10 Sprachen. Siehe [CHANGELOG.md](CHANGELOG.md).

---

## Dokumentation

| Datei | Beschreibung |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architektur |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Bereitstellung |
| [docs/API.md](docs/API.md) | Web-API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Plattformen |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Verifizierung |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Release Notes v0.1.1 |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Mitwirken |
| [SECURITY.md](SECURITY.md) | Sicherheit |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Verhaltenskodex |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Modelllizenz |

---

## Lizenz

Code: [MIT](LICENSE). Modell: `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0), siehe [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
