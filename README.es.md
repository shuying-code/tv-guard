# TV Guard (Protector de distancia al televisor)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Sistema local-first de control de distancia infantil frente al televisor.** Detecta con cámara a las personas que entran en la zona cercana al TV, emite primero un aviso de voz; si no se alejan tras el periodo de gracia, pausa y bloquea la pantalla, y reanuda automáticamente al despejarse.

> Sin cuentas, sin suscripciones, sin telemetría ni subida a la nube. Escucha solo en `127.0.0.1:47831` por defecto y procesa los fotogramas únicamente en memoria.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![Panel local de TV Guard](assets/screenshot-dashboard.png)

---

## Por qué elegir tv-guard

1. **Detección de cuerpo completo**: funciona de espaldas, de lado o agachado (no solo caras).
2. **Respuesta escalonada**: aviso por voz → periodo de gracia → pausa/bloqueo → recuperación automática.
3. **Privacidad total**: sin grabaciones, capturas ni nube.
4. **Panel Web local**: vista MJPEG en vivo, calibración de zona poligonal y pruebas de control.

---

## Funcionalidades

- **YOLOv8n ONNX** (clase COCO `person`).
- **Zona cercana poligonal + punto de apoyo** (4–8 puntos).
- **Máquina de estados**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`.
- **Control de TV/decodificador**: Android TV ADB, Roku ECP, HTTP Webhook y plantillas de comandos (HDMI-CEC/IR).
- **Modos de bloqueo**: pantalla de inicio, brillo cero o imagen (`assets/block-screen.png`).
- **Avisos de voz**: caché WAV vía Windows SAPI en reproducción asíncrona.
- **Segundo plano y recuperación**: inicio oculto al iniciar sesión / servicio Windows y `runtime-state.json`.

---

## Stack técnico y arquitectura

| Capa | Tecnología |
|---|---|
| Inferencia | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| Cámara | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| Imagen / Web | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| Config / Logs | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows | `windows-service 0.8.1`, `windows-sys 0.61` |
| Contenedor (opc.) | `Dockerfile` (RTSP/Mock sin interfaz) |

**Cargo Workspace paralelo de 6 Crates & DDD (4 capas)**

```text
tv-guard-app (raíz de composición / orquestación / CLI)
      │
      ├──► tvg-interfaces-web   (interfaces: Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (infraestructura: YOLOv8n ONNX / DirectML)
      ├──► tvg-infra-camera     (infraestructura: MSMF / RTSP / Mock)
      └──► tvg-infra-actuators  (infraestructura: ADB / Roku / HTTP / Command / SAPI / servicio)
                    │
                    ▼
              tvg-domain (dominio: config / event / frame / geometry / policy / state / tracker / traits)
```

![Ejemplo de pantalla de bloqueo](assets/block-screen.png)

### Por qué dividir por Crate — Cargo Workspace paralelo de múltiples Crates

En Rust, el **paralelismo multi-Crate mediante Cargo Workspace** es el enfoque más común y con mayor ROI para acelerar compilaciones y mantener el código limpio. La unidad de concurrencia y caché incremental de Cargo es el **Crate** (no cada archivo `.rs`): dentro de un único Crate, el chequeo de tipos y el *borrow-checker* se ejecutan en un solo hilo y cualquier edición recompila todo el paquete. Con un Workspace en DAG ancho y plano, los Crates dependientes compilan en paralelo en cuanto se emiten los metadatos `.rmeta` de sus dependencias (sin esperar la generación de código LLVM). Junto con `default-members = ["crates/tv-guard-app"]`, `[target.'cfg(...)'.dependencies]` y perfiles escalonados (`[profile.dev]` con `debug = "line-tables-only"` y `opt-level = 2` en dependencias, `[profile.release-fast]` y `[profile.release]` con `lto = "thin"` / `thin LTO`), mejora tanto la compilación en frío como la incremental.

Anteriormente, `tv-guard` mezclaba 5 stacks nativos/asíncronos heterogéneos (`ort` DirectML, `nokhwa` MSMF, `reqwest`, `axum 0.8`, `windows-service`/`windows-sys`) y la dependencia inversa heredada `domain/state.rs -> infrastructure` en una sola unidad. Ahora los 6 miembros del Workspace (`default-members = ["crates/tv-guard-app"]`) separan esas fronteras:

```mermaid
flowchart BT
    subgraph L0["L0: Dominio puro: geometría / política / config (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: Capa paralela de 4 vías: hardware / visión / Web"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: Bucle del demonio y CLI (default-members)"]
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

| Capa / Crate | Dependencias pesadas aisladas / frontera | Beneficio directo |
|---|---|---|
| `crates/tvg-domain` (dominio) | Esquema TOML, `config.example.toml`, geometría, política de zona, tracker IoU, modelos de eventos/estado y traits de hardware (sin deps pesadas) | Rompe la dependencia inversa `domain/state.rs -> infrastructure`, emite `.rmeta` en ~1s y habilita tests unitarios offline sub-segundo |
| `crates/tvg-infra-vision` (infra) | Detector YOLOv8n ONNX; aísla `ort`, `[target.'cfg(windows)'.dependencies]` `directml` e `image` | Compila en paralelo de 4 vías con cámara, actuadores y Web |
| `crates/tvg-infra-camera` (infra) | Captura MSMF/RTSP/Mock; aísla `[target.'cfg(windows)'.dependencies]` `nokhwa` (`input-msmf`) | Mantiene limpias las compilaciones Linux Docker / macOS RTSP/Mock sin dependencias de Windows |
| `crates/tvg-infra-actuators` (infra) | Control ADB/Roku/HTTP/Command, audio SAPI, overlay, servicio de Windows, instancia única; aísla `reqwest` y `cfg(windows)` `windows-service`/`windows-sys` | Compilación paralela y APIs de Windows estrictamente acotadas |
| `crates/tvg-interfaces-web` (interfaces) | `axum 0.8`, `async-stream`, `assets/dashboard.html` embebido, API REST y stream MJPEG | Compilación paralela de 4 vías junto con los 3 Crates de infra |
| `crates/tv-guard-app` (pkg & bin: `tv-guard`) | Orquestación del bucle principal, CLI `clap`, `build.rs` para macOS `clang_rt.osx` | Mantiene la salida `DirectML.dll` y `Dockerfile` compatibles sin cambios |

**Ventajas incrementales y multiplataforma**

- **Cambios Web sin recompilar nativos**: editar `assets/dashboard.html` o la API Web omite ONNX y cámara.
- **Tests puros ultra rápidos**: `cargo test -p tvg-domain` valida geometría, política y tracking offline en menos de un segundo.
- **CI multiplataforma limpia**: el aislamiento estricto con `cfg(windows)` mantiene en verde Linux Docker y macOS CI.
- **Flujo existente intacto**: `default-members = ["crates/tv-guard-app"]` conserva la compatibilidad con `DirectML.dll` y `Dockerfile`.

---

## Consola Web

Por defecto `http://127.0.0.1:47831` (`assets/dashboard.html`). Si se vincula a `0.0.0.0`, `web.auth_token` es obligatorio.

---

## Plataformas soportadas

| Plataforma | Estado | Cámara | Voz | Segundo plano | Notas |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Verificado | MSMF USB / RTSP / Mock | SAPI | Inicio / Servicio | Recomendado |
| **macOS (arm64)** | ✅ Build CI | RTSP / Mock | No | No | Requiere `ffmpeg` |
| **Linux x64** | ✅ Build CI | RTSP / Mock | No | No | Requiere `ffmpeg` |
| **Docker** (opc.) | Build CI | RTSP / Mock | No | Contenedor | Solo headless |

---

## Compilación

Requiere **Rust 1.92+** (`edition = "2024"`).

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

## Artefactos precompilados

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) con auto-incremento `vXX.XX.XX`, builds paralelos Windows/macOS/Linux, imagen GHCR y `SHA256SUMS.txt`.

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## Uso

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

Segundo plano: `install-startup` (USB recomendado) / `install-service` (RTSP con permisos de administrador).

---

## Configuración y datos

Ejemplo: `config.example.toml`. Variables: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| Plataforma | Ruta de datos |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | Ruta absoluta en `[app].data_dir` |
| Docker | `/data/config.toml` |

---

## Resumen de API

Por defecto `http://127.0.0.1:47831`. Con `web.auth_token`, usar `Authorization: Bearer <token>` (y `?token=<token>` en `/api/stream.mjpg`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

Más detalles en [docs/API.md](docs/API.md).

---

## Estructura del proyecto

**Cargo Workspace de 6 Crates**:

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
├─ assets/                dashboard.html, capturas, pantalla de bloqueo
├─ docs/
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## Verificación

25 pruebas unitarias aprobadas en Windows y flujo completo USB/MSMF verificado. Compilación CI verificada en Windows, macOS y Linux.

---

## Preguntas frecuentes (FAQ)

- **¿Distingue niños de adultos?** Una sola imagen RGB no permite estimar la edad de forma fiable; `any_person` es el modo recomendado.
- **¿Por qué no reconocimiento facial?** Los niños suelen mirar hacia otro lado o estar agachados.
- **El servicio Windows no detecta la cámara USB**: limitación de Session 0; use `install-startup`.
- **Uso comercial**: el código es MIT; `models/yolov8n.onnx` es AGPL-3.0.

---

## Comentarios (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (consulte **[docs/FEEDBACK.md](docs/FEEDBACK.md)**).

---

## Resumen de cambios

- **Arquitectura paralela de 6 Crates (v0.2.0)**, flujo unificado `.github/workflows/release.yml`, optimizaciones de rendimiento, comentarios en chino en todo el código Rust y README en 10 idiomas. Ver [CHANGELOG.md](CHANGELOG.md).

---

## Documentación

| Archivo | Descripción |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Arquitectura |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Despliegue |
| [docs/API.md](docs/API.md) | Web API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Plataformas |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Verificación |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de reportes |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notas v0.1.1 |
| [CHANGELOG.md](CHANGELOG.md) | Registro de cambios |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribución |
| [SECURITY.md](SECURITY.md) | Seguridad |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conducta |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licencia del modelo |

---

## Licencia

Código: [MIT](LICENSE). Modelo: `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0), ver [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
