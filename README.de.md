<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard — Augen- und Abstandsschutz am Fernseher" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Lokal betriebener TV-Abstandswächter für Kinder · YOLOv8n-ONNX-Ganzkörpererkennung</b><br />
  Gibt beim Betreten der Nahzone zuerst eine Sprachwarnung aus; bleibt das Kind nach der Kulanzzeit dort, wird der Fernseher pausiert und verdeckt und nach dem Zurücktreten automatisch fortgesetzt.</p>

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
    <a href="#preview"><b>Vorschau</b></a> ·
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#platforms"><b>Plattformen & Downloads</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#config"><b>Konfig & API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Neueste Version laden</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Issue melden</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Bereitstellungsleitfaden</a> ·
    <a href="CHANGELOG.md">📜 Änderungsprotokoll</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Vorschau</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#platforms">Plattformen & Downloads</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#config">Konfig & API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Datenschutz zuerst · Kein Cloud-Upload**  
> Keine Konten, keine Abos, keine Telemetrie und keine Cloud-Uploads. Standardmäßig wird nur `127.0.0.1:47831` gebunden. Videobilder werden ausschließlich im Arbeitsspeicher verarbeitet — ohne Gesichtserkennung oder Identitätsprofile.

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n-Ganzkörpererkennung</h3>
      <p>Erkennt die COCO-Klasse <code>person</code> statt nur Gesichter — erkennt Kinder zuverlässig auch von hinten, seitlich, hockend oder mit gesenktem Kopf. Unter Windows bevorzugt per DirectML-GPU mit automatischem CPU-Fallback.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Polygon-Nahzone + gestufte Zustandsmaschine</h3>
      <p>Im Dashboard 4–8 Punkte für die Gefahrenzone anklicken; Prüfung erfolgt über den unteren Mittelpunkt (Fußpunkt). Strenge Abfolge: <code>Überwachung → Sprachwarnung → Pause/Sperre → Abkühlzeit → Fortsetzen</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Multi-Adapter-TV-Steuerung & Sperre</h3>
      <p>Unterstützt Android TV / TV-Boxen per ADB, Roku ECP, generische HTTP-Webhooks und Befehlsvorlagen (HDMI-CEC / IR). Kann zum Startbildschirm wechseln, die Helligkeit auf null setzen oder ein lokales Sperrbild anzeigen.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Verzögerungsfreier Einzelslot + Absturzwiederherstellung</h3>
      <p>Ein Einzelslot-Puffer für das neueste Bild verhindert Warteschlangen; ohne Browser-Zuschauer entfällt das MJPEG-Encoding. Speichert <code>runtime-state.json</code> vor Zwangsmaßnahmen, sodass der TV nach einem Neustart automatisch wiederhergestellt wird.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Vorschau

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="Lokales TV Guard Web-Dashboard" />
      <br /><sub><b>Lokales Web-Dashboard</b> · Live-MJPEG-Vorschau / Zonenkalibrierung / Elternmodus / Ereignisstream</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Beispiel eines Sperrbildschirms" />
      <br /><sub><b>Beispiel-Sperrbildschirm</b> · Android-Box <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> Standardmäßig erreichbar unter `http://127.0.0.1:47831`. Bei Bindung an `0.0.0.0` muss `web.auth_token` gesetzt sein, sonst verweigert das Programm den Start.

---

<a id="architecture"></a>
## 🏗️ Architektur

**Erkennungs- und Durchsetzungspipeline**

```mermaid
flowchart LR
    Cam["Kameraaufnahme (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX Ganzkörpererkennung + IoU-Tracking"]
    Det --> Zone["Polygon-Zonenprüfung (Fußpunkt / Überlappung)"]
    Zone --> FSM["Zustandsmaschine (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Sprachwarnung (Windows SAPI)"]
    FSM --> TV["TV-Steuerung (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Lokales Web-Dashboard (MJPEG / API / Kalibrierung)"]
```

**Paralleler 6-Crate Cargo Workspace & DDD-Schichtenarchitektur**

```mermaid
flowchart BT
    subgraph L0["L0: Reine Domänengeometrie / Policy / Konfig (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4-fach parallele Hardware- / Vision- / Web-Schicht"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: Daemon-Hauptschleife & CLI-Einstieg"]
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

### Technologie-Stack im Überblick

| Schicht | Technologie / Hinweise |
|---|---|
| Inferenz-Engine | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml` GPU-Beschleunigung), Modell `models/yolov8n.onnx` |
| Kameraaufnahme | `nokhwa 0.10.11` (Windows MSMF USB), `ffmpeg`-Subprozess (RTSP), Mock |
| Bildverarbeitung | `image 0.25` (PNG/JPEG De-/Encoding, Overlays) |
| Web-Framework | `axum 0.8` + `async-stream 0.3` (REST-API, MJPEG-Stream, Dashboard) |
| Async-Runtime | `tokio 1.54` (Multithreading, Timer, Prozesse, Netzwerk, Dateien, Signale) |
| HTTP / Serialisierung | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Systemintegration | `windows-service 0.8.1`, `windows-sys 0.61` (SAPI-Audio, JobObject, Einzelinstanz-Mutex) |
| Container (optional) | `Dockerfile` (Headless-RTSP/Mock-Image) |

<details>
<summary><b>🧩 Crate-Aufteilung und Projektstruktur anzeigen</b></summary>

| Schicht / Crate | Isolierte Abhängigkeiten / Grenze | Direkter Nutzen |
|---|---|---|
| `crates/tvg-domain` | TOML-Konfig, Geometrie, Zonen-Policy, IoU-Tracker, Event-/Statusmodelle und Traits | Null Hardware-/Netzwerkabhängigkeiten; `cargo test -p tvg-domain` unter einer Sekunde |
| `crates/tvg-infra-vision` | YOLOv8n-ONNX-Detektor; isoliert `ort`, `cfg(windows)` `directml`, `image` | Kompiliert parallel zu Kamera, Aktoren und Web |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock-Aufnahme; isoliert `cfg(windows)` `nokhwa` | Saubere Linux-Docker-/macOS-Builds ohne Windows-Abhängigkeiten |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, Overlay, Windows-Dienst, Einzelinstanz | Plattform-APIs strikt auf Windows begrenzt |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, eingebettetes `assets/dashboard.html`, MJPEG-Stream | Web-Änderungen vermeiden Neukompilierung von ONNX und Kamera |
| `crates/tv-guard-app` | Hauptschleifen-Orchestrierung, `clap`-CLI, macOS `clang_rt.osx` `build.rs` | Bewahrt `DirectML.dll`-Ausgabe und `Dockerfile`-Kompatibilität |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Domäne: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infrastruktur: YOLOv8n ONNX / DirectML-Inferenz & NMS
│  ├─ tvg-infra-camera/       Infrastruktur: MSMF / RTSP / Mock-Kameraaufnahme
│  ├─ tvg-infra-actuators/    Infrastruktur: ADB / Roku / HTTP / Command, SAPI, Overlay, Windows-Dienst, Mutex
│  ├─ tvg-interfaces-web/     Schnittstelle: lokales Axum-Web-Dashboard, HTTP-API & MJPEG-Vorschau
│  └─ tv-guard-app/           Einstiegspunkt & Orchestrierung (main.rs / app.rs / build.rs)
├─ models/                    YOLOv8n-Modell (yolov8n.onnx, AGPL-3.0) & MODEL_LICENSE.md
├─ assets/                    dashboard.html, Dashboard-Screenshot, Sperrbild
├─ docs/                      Design, Bereitstellung, API, Plattformen, Prüfung, Feedback & Release-Notes
├─ scripts/                   Modell-Download, Sperrbild-Generator, Sprachtest, Autostart & ADB-Skripte
├─ .github/workflows/         Einheitlicher Release-Workflow (release.yml)
├─ config.example.toml        Beispielkonfig (inkl. config.demo.toml / config.docker.toml)
├─ Dockerfile                 Headless-RTSP/Mock-Image-Build
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Unterstützte Plattformen & Artefakte

Download im [aktuellen Release](https://github.com/shuying-code/tv-guard/releases) (inkl. `SHA256SUMS.txt`):

| Plattform | Status | Kamera | Sprache / Hintergrund | Vorkompiliertes Artefakt |
|---|---|---|---|---|
| **Windows x64** | ✅ Hardware-geprüft (Anmelde-Autostart) | MSMF USB (getestet) / RTSP / Mock | SAPI / Autostart oder Dienst | `tv-guard-v*-win64.zip` (inkl. `DirectML.dll` & Modell) |
| **macOS (Apple Silicon arm64)** | ✅ CI-Build | RTSP (`ffmpeg` nötig) / Mock | Kein SAPI / kein Windows-Dienst | `tv-guard-v*-macos-arm64.tar.gz` (kein Intel) |
| **Linux x64** | ✅ CI-Build | RTSP (`ffmpeg` nötig) / Mock | Kein SAPI / mit systemd nutzbar | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (optional) | CI-Build | RTSP / Mock | Kein Audio / kein USB | `ghcr.io/shuying-code/tv-guard:latest` |

> Diese Version fügt keine nativen USB-Backends für Linux V4L2 oder macOS AVFoundation hinzu; macOS/Linux-Builds richten sich an RTSP/Mock-Bereitstellungen und Protokolltests.

---

<a id="quick-start"></a>
## 🚀 Schnellstart

### Vorkompiliertes Windows-Paket

```powershell
# 1. USB-Kamera prüfen und Testbild speichern
.\tv-guard.exe probe-camera --grab probe.png

# 2. Konfiguration kopieren und bearbeiten (mindestens [camera] und [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Daemon starten und http://127.0.0.1:47831 öffnen
.\tv-guard.exe run --config config.toml

# 4. Hintergrundbetrieb (für USB versteckter Anmelde-Autostart; für RTSP auch Dienst)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (Administrator)
# Deinstallieren: .\tv-guard.exe uninstall-startup  oder  .\tv-guard.exe uninstall-service
```

### Docker (Headless RTSP / Mock)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Plattformübergreifender Quellcode-Build & Android-TV-ADB-Beispiel</b></summary>

Erfordert **Rust 1.92+** (`edition = "2024"`). Falls das Modell fehlt, führe `scripts/download-model.ps1` aus.

```powershell
# Windows (MSVC, Visual Studio Build Tools erforderlich)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, macOS 13.4+ erforderlich)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Beispielkonfiguration Android TV / TV-Box (ADB)

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "Wohnzimmer-Box"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; bei Problemen 85 (Wiedergabe/Pause) testen
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Unterstützt außerdem **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **Befehlsvorlagen** (HDMI-CEC / IR-CLI) und **Mock**. Bei Steuerungsfehlern wird alle 10 Sekunden automatisch wiederholt.

</details>

---

<a id="config"></a>
## ⚙️ Konfiguration & API

<details>
<summary><b>Konfigurationsabschnitte, Umgebungsvariablen, Datenverzeichnis & Web-API</b></summary>

### Konfigurationsabschnitte (`config.example.toml`)

| Abschnitt | Beschreibung |
|---|---|
| `[app]` | Instanzname, Datenverzeichnis, beim Start scharfschalten, Log-Level |
| `[camera]` | `msmf` / `rtsp` / `mock`, Geräteindex, Auflösung, FPS, `ffmpeg_path` |
| `[detection]` | Modellpfad, Konfidenz, NMS, Threads, Intervall, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Normalisiertes Nahzonen-Polygon, Fußpunktprüfung, Überlappungsschwelle |
| `[calibration]` | Boden-Homografie, Kamerahöhe, vertikales Sichtfeld, Erwachsenen-Referenzbox |
| `[policy]` | Zielmodus (`any_person` / `child_height` / `child_ratio`), Auslöse-/Kulanz-/Freigabe-/Abkühlzeit |
| `[voice]` | SAPI-Sprachparameter und Ansagetext (außerhalb von Windows: `enabled = false`, `engine = "none"`) |
| `[tv]` | Array der TV-Adapterziele (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Bind-Adresse, Port (Standard `47831`), Auth-Token |
| `[logging]` / `[privacy]` | Log-Ordner (Standard `logs`), Level; `retain_days` / `save_snapshots` sind reserviert |

Übliche Umgebungsvariablen: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Datenverzeichnis: unter Windows standardmäßig `%LOCALAPPDATA%\tv-guard`; unter Linux / macOS einen absoluten Pfad in `[app].data_dir` angeben; in Docker `/data/config.toml`.

### Web-API (Standard `http://127.0.0.1:47831`)

Ist `web.auth_token` gesetzt, erfordern alle Endpunkte außer `/` und `/api/stream.mjpg` den Header `Authorization: Bearer <token>`; `/api/stream.mjpg` nutzt `?token=<token>`.

| Methode | Endpunkt | Beschreibung |
|---|---|---|
| `GET` | `/` | Web-Dashboard (`assets/dashboard.html`) |
| `GET` | `/api/status` | Systemstatus (Zustandsmaschine, Scharfschaltung, Kamera, Detektor, FPS, Inferenzzeit, TV-Status, Zone) |
| `GET` | `/api/config` | Bereinigte Laufzeitkonfiguration |
| `GET` | `/api/events?limit=50` | JSON-Array der letzten Ereignisse |
| `GET` | `/api/stream.mjpg` | Live-MJPEG-Stream (mit Zonen- und Box-Overlays) |
| `POST` | `/api/arm` / `/api/disarm` | Scharfschalten / entschärfen (stellt TV bei Sperre wieder her) |
| `POST` | `/api/parent` / `/api/parent/clear` | Elternmodus starten (`{"minutes": 30}`) / beenden |
| `POST` | `/api/zone` | Nahzonen-Polygon in `config.toml` speichern |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Sprache / Pause / Sperre / Fortsetzen testen |

Vollständige Referenz: [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Prüfung & Datenschutz

- **Auf Windows verifiziert**: 25 Unittests bestanden; vollständige Kette auf realer USB/MSMF-Kamera geprüft („Zonenauslösung → Sprachwarnung → Pause/Sperre → Rücktritt & Fortsetzen“); versteckter Autostart, Einzelinstanz-Mutex und 10-Sekunden-Wiederholung getestet.
- **Nicht auf Hardware geprüft**: Android-TV-Box ADB, Roku, HTTP-Webhook, HDMI-CEC und RTSP-Kameras müssen mit eigenen Geräten getestet werden.
- **Datenschutz**: Bilder verbleiben nur im Arbeitsspeicher; standardmäßig keine Aufnahmen, Schnappschüsse oder Uploads; keine Gesichtserkennung oder Embeddings; bindet standardmäßig nur an Loopback.

---

<a id="faq"></a>
## ❓ Häufige Fragen

<details>
<summary><b>Kann erkannt werden, ob es ein Kind ist? Warum keine Gesichtserkennung?</b></summary>
Aus einem einzelnen RGB-Bild lässt sich das Alter nicht zuverlässig schätzen; der Standardmodus <code>any_person</code> ist am stabilsten (<code>child_height</code> / <code>child_ratio</code> sind Heuristiken). Ganzkörpererkennung erfasst Kinder auch von hinten, seitlich, gebückt oder hockend, ohne Gesichtsmerkmale zu speichern.
</details>

<details>
<summary><b>Warum sieht der Windows-Dienstmodus meine USB-Kamera nicht?</b></summary>
Windows-Dienste laufen in Sitzung 0, wo manche USB-Kameras sitzungsübergreifend nicht zugänglich sind. Nutze <code>install-startup</code> für USB und den Dienstmodus für RTSP.
</details>

<details>
<summary><b>Können macOS / Linux eine USB-Kamera direkt nutzen?</b></summary>
Nicht in dieser Version. Die Builds für macOS/Linux zielen auf RTSP/Mock und enthalten kein MSMF, SAPI oder Windows-Dienste.
</details>

<details>
<summary><b>Was tun, wenn die Pause-Taste auf meiner Android-Box nicht funktioniert?</b></summary>
Teste <code>pause_keycode = 85</code> oder wechsle zur Befehlsvorlage <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>Darf das Modell kommerziell genutzt werden?</b></summary>
Der Code steht unter MIT; <code>models/yolov8n.onnx</code> stammt von Ultralytics YOLOv8n unter AGPL-3.0. Prüfe vor kommerzieller Weitergabe die Lizenz oder tausche das Modell gegen ein kompatibles aus. Details in <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Dokumentation & Lizenz

<details>
<summary><b>Vollständiges Dokumentationsverzeichnis anzeigen</b></summary>

| Datei | Inhalt |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architektur, Erkennung/Abstand, Zonenkalibrierung, TV-Adapter, Zustandsmaschine, Datenschutz & Wiederherstellung |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Kamerapositionierung, ADB, Kalibrierung, Hintergrundbetrieb & Checkliste |
| [docs/API.md](docs/API.md) | Web-API-Referenz |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Unterstützte Plattformen (Windows / macOS / Linux / Docker) & bekannte Grenzen |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows-Prüfergebnisse, Tests & ungeprüfte Bereiche |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Release-Notes v0.1.1 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Lizenzhinweis zum YOLOv8n-Modell (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Mitwirken & Feedback

Fehler und Vorschläge sind in [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose) willkommen. Bitte lies vorher den [Feedback-Leitfaden](docs/FEEDBACK.md).

- 📜 [Änderungsprotokoll](CHANGELOG.md) · 🤝 [Mitwirken](CONTRIBUTING.md) · 🔐 [Sicherheitsrichtlinie](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn <b>TV Guard</b> die Augen deiner Kinder schützt, freuen wir uns über einen Star!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Open-Source-Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
