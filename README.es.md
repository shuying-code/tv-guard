<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard — protector visual infantil" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Guardián local de distancia al televisor para niños · detección de cuerpo completo YOLOv8n ONNX</b><br />
  Emite primero un aviso de voz al entrar en la zona cercana; si el niño no se aleja tras el periodo de gracia, pausa y bloquea el televisor, y reanuda la reproducción automáticamente cuando se retira.</p>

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
    <a href="#highlights"><b>Características</b></a> ·
    <a href="#preview"><b>Vista previa</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#platforms"><b>Plataformas y descargas</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#config"><b>Configuración y API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Comentarios</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Descargar última versión</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Abrir un Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Guía de despliegue</a> ·
    <a href="CHANGELOG.md">📜 Registro de cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Características</a></li>
  <li><a href="#preview">Vista previa</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#platforms">Plataformas y descargas</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#config">Configuración y API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Comentarios</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!TIP]
> **Privacidad primero · Cero subidas a la nube**  
> Sin cuentas, sin suscripciones, sin telemetría y sin envíos a la nube. Por defecto solo escucha en `127.0.0.1:47831`. Los fotogramas se procesan únicamente en memoria: sin reconocimiento facial ni perfiles de identidad.

---

<a id="highlights"></a>
## ✨ Características principales

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 Detección de cuerpo completo YOLOv8n</h3>
      <p>Detecta la clase COCO <code>person</code> en lugar de solo rostros: identifica con fiabilidad a niños de espaldas, de lado, agachados o con la cabeza baja. En Windows prioriza aceleración GPU DirectML con respaldo automático a CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Zona poligonal + máquina de estados por etapas</h3>
      <p>Marca 4–8 puntos en la vista previa del panel para definir la zona de peligro, evaluada por el centro inferior (punto de los pies). Ejecuta estrictamente <code>Monitoreo → Aviso de voz → Pausa/Bloqueo → Enfriamiento → Reanudación</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Control y bloqueo de TV multiadaptador</h3>
      <p>Compatible con Android TV / TV Box vía ADB, Roku ECP, Webhook HTTP genérico y plantillas de comandos (HDMI-CEC / IR). Permite volver al inicio, bajar el brillo a cero o mostrar una imagen local de bloqueo.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Ranura única sin latencia + recuperación ante fallos</h3>
      <p>Un búfer de un solo espacio para el fotograma más reciente evita retrasos por cola; omite la codificación MJPEG si nadie ve el panel. Guarda <code>runtime-state.json</code> antes de bloquear para restaurar el TV tras un reinicio inesperado.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Vista previa

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="Panel Web local de TV Guard" />
      <br /><sub><b>Panel Web local</b> · Vista previa MJPEG en vivo / calibración de zona / modo padre / eventos</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Ejemplo de pantalla de bloqueo" />
      <br /><sub><b>Ejemplo de pantalla de bloqueo</b> · Android Box <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> Accesible por defecto en `http://127.0.0.1:47831`. Si se configura en `0.0.0.0`, es obligatorio definir `web.auth_token` o el programa rechazará iniciarse.

---

<a id="architecture"></a>
## 🏗️ Arquitectura

**Flujo de detección y ejecución**

```mermaid
flowchart LR
    Cam["Captura de cámara (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX cuerpo completo + seguimiento IoU"]
    Det --> Zone["Comprobación de zona poligonal (pies / solapamiento)"]
    Zone --> FSM["Máquina de estados (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Recordatorio de voz (Windows SAPI)"]
    FSM --> TV["Control de TV (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Panel Web local (MJPEG / API / calibración)"]
```

**Cargo Workspace paralelo de 6 crates y arquitectura DDD en capas**

```mermaid
flowchart BT
    subgraph L0["L0: Geometría / política / config pura (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: Capa paralela de 4 vías (hardware / visión / Web)"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: Bucle principal del demonio y CLI"]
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

### Resumen del stack tecnológico

| Capa | Tecnología / Notas |
|---|---|
| Motor de inferencia | `ort 2.0.0-rc.15` (ONNX Runtime + aceleración GPU Windows `directml`), modelo `models/yolov8n.onnx` |
| Captura de cámara | `nokhwa 0.10.11` (Windows MSMF USB), subproceso `ffmpeg` (RTSP), Mock |
| Procesamiento de imagen | `image 0.25` (codificación/decodificación PNG/JPEG, superposiciones) |
| Framework Web | `axum 0.8` + `async-stream 0.3` (API REST, stream MJPEG, panel) |
| Runtime asíncrono | `tokio 1.54` (multihilo, temporizadores, procesos, red, archivos, señales) |
| HTTP / Serialización | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Integración del sistema | `windows-service 0.8.1`, `windows-sys 0.61` (audio SAPI, JobObject, mutex de instancia única) |
| Contenedor (opcional) | `Dockerfile` (imagen sin cabeza RTSP/Mock) |

<details>
<summary><b>🧩 Desglose de crates y estructura del repositorio</b></summary>

| Capa / Crate | Dependencias pesadas aisladas / frontera | Beneficio directo |
|---|---|---|
| `crates/tvg-domain` | Configuración TOML, geometría, política de zona, rastreador IoU, eventos/estados y traits | Cero dependencias de hardware/red; `cargo test -p tvg-domain` en menos de un segundo |
| `crates/tvg-infra-vision` | Detector YOLOv8n ONNX; aísla `ort`, `cfg(windows)` `directml`, `image` | Compila en paralelo con cámara, actuadores y web |
| `crates/tvg-infra-camera` | Captura MSMF/RTSP/Mock; aísla `cfg(windows)` `nokhwa` | Compilaciones limpias en Linux Docker / macOS sin deps de Windows |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, superposición, servicio Windows, instancia única | APIs del sistema limitadas estrictamente a Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, `assets/dashboard.html` embebido, stream MJPEG | Cambios web evitan recompilar ONNX y cámara |
| `crates/tv-guard-app` | Orquestación del bucle principal, CLI `clap`, `build.rs` `clang_rt.osx` en macOS | Mantiene compatibilidad de salida `DirectML.dll` y `Dockerfile` |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Dominio: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infraestructura: inferencia YOLOv8n ONNX / DirectML y NMS
│  ├─ tvg-infra-camera/       Infraestructura: captura MSMF / RTSP / Mock
│  ├─ tvg-infra-actuators/    Infraestructura: ADB / Roku / HTTP / Command, SAPI, overlay, servicio Windows, mutex
│  ├─ tvg-interfaces-web/     Interfaz: panel Web local Axum, API HTTP y vista previa MJPEG
│  └─ tv-guard-app/           Punto de entrada y orquestación (main.rs / app.rs / build.rs)
├─ models/                    Modelo YOLOv8n (yolov8n.onnx, AGPL-3.0) y MODEL_LICENSE.md
├─ assets/                    dashboard.html, captura del panel, imagen de bloqueo
├─ docs/                      Diseño, despliegue, API, plataformas, verificación, feedback y notas de versión
├─ scripts/                   Descarga del modelo, generación de bloqueo, prueba de voz, inicio y ADB
├─ .github/workflows/         Flujo unificado de publicación (release.yml)
├─ config.example.toml        Configuración de ejemplo (incluye config.demo.toml / config.docker.toml)
├─ Dockerfile                 Construcción de imagen RTSP/Mock sin interfaz
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Plataformas y artefactos compatibles

Descarga desde el [último Release](https://github.com/shuying-code/tv-guard/releases) (incluye `SHA256SUMS.txt`):

| Plataforma | Estado | Cámara | Voz / Segundo plano | Artefacto precompilado |
|---|---|---|---|---|
| **Windows x64** | ✅ Verificado en hardware (inicio de sesión) | MSMF USB (probado) / RTSP / Mock | SAPI / inicio o servicio | `tv-guard-v*-win64.zip` (incluye `DirectML.dll` y modelo) |
| **macOS (Apple Silicon arm64)** | ✅ Compilado en CI | RTSP (requiere `ffmpeg`) / Mock | Sin SAPI / sin servicio Windows | `tv-guard-v*-macos-arm64.tar.gz` (sin Intel) |
| **Linux x64** | ✅ Compilado en CI | RTSP (requiere `ffmpeg`) / Mock | Sin SAPI / compatible con systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (opcional) | Compilado en CI | RTSP / Mock | Sin audio / sin USB | `ghcr.io/shuying-code/tv-guard:latest` |

> Esta versión no añade backends USB nativos para Linux V4L2 ni macOS AVFoundation; los artefactos macOS/Linux están orientados a RTSP/Mock e integración de protocolos.

---

<a id="quick-start"></a>
## 🚀 Inicio rápido

### Paquete precompilado para Windows

```powershell
# 1. Probar la cámara USB y capturar un fotograma
.\tv-guard.exe probe-camera --grab probe.png

# 2. Copiar y editar la configuración (al menos [camera] y [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Iniciar el demonio y abrir http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. Segundo plano (para USB se recomienda inicio oculto; para RTSP puede ser servicio)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (Administrador)
# Desinstalar: .\tv-guard.exe uninstall-startup  o  .\tv-guard.exe uninstall-service
```

### Docker (RTSP / Mock sin cabeza)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Compilación desde código fuente y ejemplo de configuración Android TV ADB</b></summary>

Requiere **Rust 1.92+** (`edition = "2024"`). Si falta el modelo, ejecuta `scripts/download-model.ps1`.

```powershell
# Windows (MSVC, requiere Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, requiere macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Ejemplo de configuración para Android TV / TV Box (ADB)

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "TV Box del salón"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; si falla, prueba 85 (pausa/reproducción)
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

También admite **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **plantillas de comandos** (HDMI-CEC / IR CLI) y **Mock**. Si falla el control, reintenta automáticamente cada 10 segundos.

</details>

---

<a id="config"></a>
## ⚙️ Configuración y API

<details>
<summary><b>Secciones de configuración, variables de entorno, directorio de datos y Web API</b></summary>

### Secciones de configuración (`config.example.toml`)

| Sección | Descripción |
|---|---|
| `[app]` | Nombre de instancia, directorio de datos, armado al iniciar, nivel de log |
| `[camera]` | `msmf` / `rtsp` / `mock`, índice de dispositivo, resolución, FPS, `ffmpeg_path` |
| `[detection]` | Ruta del modelo, confianza, NMS, hilos, intervalo, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Polígono normalizado de zona cercana, comprobación de pies, umbral de solapamiento |
| `[calibration]` | Homografía del suelo, altura de cámara, FOV vertical, caja de referencia de adulto |
| `[policy]` | Modo objetivo (`any_person` / `child_height` / `child_ratio`), tiempos de disparo / gracia / despeje / enfriamiento |
| `[voice]` | Parámetros de voz SAPI y texto del aviso (fuera de Windows debe ser `enabled = false`, `engine = "none"`) |
| `[tv]` | Matriz de adaptadores de TV (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Dirección, puerto (por defecto `47831`), token de acceso |
| `[logging]` / `[privacy]` | Carpeta de logs (por defecto `logs`), nivel; `retain_days` / `save_snapshots` son reservados |

Variables de entorno habituales: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Directorio de datos: en Windows por defecto `%LOCALAPPDATA%\tv-guard`; en Linux / macOS especifica una ruta absoluta en `[app].data_dir`; en Docker es `/data/config.toml`.

### Web API (por defecto `http://127.0.0.1:47831`)

Si defines `web.auth_token`, todas las rutas salvo `/` y `/api/stream.mjpg` requieren `Authorization: Bearer <token>`; `/api/stream.mjpg` usa `?token=<token>`.

| Método | Endpoint | Descripción |
|---|---|---|
| `GET` | `/` | Panel Web (`assets/dashboard.html`) |
| `GET` | `/api/status` | Estado del sistema (máquina de estados, armado, cámara, detector, FPS, inferencia, salud del TV, zona) |
| `GET` | `/api/config` | Configuración en ejecución redactada |
| `GET` | `/api/events?limit=50` | Matriz JSON de eventos recientes |
| `GET` | `/api/stream.mjpg` | Flujo MJPEG en vivo (con zona y cajas superpuestas) |
| `POST` | `/api/arm` / `/api/disarm` | Armar / desarmar (restaura el TV si está bloqueado) |
| `POST` | `/api/parent` / `/api/parent/clear` | Activar (`{"minutes": 30}`) / salir del modo padre |
| `POST` | `/api/zone` | Guardar polígono de zona en `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Probar voz / pausa / bloqueo / reanudación |

Referencia completa en [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Verificación y privacidad

- **Verificado en Windows**: 25 pruebas unitarias aprobadas; flujo completo validado en cámara USB/MSMF real ("disparo de zona → voz → pausa/bloqueo → salida y reanudación"); inicio oculto, mutex de instancia única y reintento cada 10 s probados.
- **No verificado en hardware**: Android TV Box ADB, Roku, HTTP Webhook, HDMI-CEC y cámaras RTSP requieren pruebas con tus dispositivos reales.
- **Privacidad**: los fotogramas solo viven en memoria; sin grabación, capturas ni subidas por defecto; sin reconocimiento facial ni embeddings; escucha solo en loopback por defecto.

---

<a id="faq"></a>
## ❓ Preguntas frecuentes

<details>
<summary><b>¿Puede determinar si es un niño? ¿Por qué no usar reconocimiento facial?</b></summary>
Una sola imagen RGB no permite estimar la edad con fiabilidad, así que el modo predeterminado <code>any_person</code> es el más sólido (<code>child_height</code> / <code>child_ratio</code> son heurísticas). La detección corporal detecta niños de espaldas, de lado, agachados o cabizbajos sin guardar rasgos faciales.
</details>

<details>
<summary><b>¿Por qué el modo servicio de Windows no ve la cámara USB?</b></summary>
Los servicios de Windows se ejecutan en la Sesión 0, donde algunas cámaras USB no son accesibles entre sesiones. Usa <code>install-startup</code> para USB y el modo servicio para RTSP.
</details>

<details>
<summary><b>¿macOS / Linux pueden usar una cámara USB directamente?</b></summary>
No en esta versión. Las compilaciones macOS/Linux están enfocadas en RTSP/Mock y no incluyen MSMF, SAPI ni servicios de Windows.
</details>

<details>
<summary><b>¿Qué hago si la tecla de pausa no funciona en mi Android Box?</b></summary>
Prueba <code>pause_keycode = 85</code> o usa una plantilla de comando con <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>¿El modelo puede usarse comercialmente?</b></summary>
El código es MIT; <code>models/yolov8n.onnx</code> proviene de Ultralytics YOLOv8n bajo AGPL-3.0. Verifica la licencia o sustitúyelo por un modelo compatible antes de distribuirlo comercialmente. Consulta <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Documentación y licencia

<details>
<summary><b>Abrir índice completo de documentación</b></summary>

| Archivo | Contenido |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Arquitectura, detección/distancia, calibración de zona, adaptadores TV, máquina de estados, privacidad y recuperación |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Ubicación de cámara, ADB, calibración, segundo plano y lista de verificación |
| [docs/API.md](docs/API.md) | Referencia de la API Web |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Alcance de Windows / macOS / Linux / Docker y limitaciones conocidas |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Resultados de verificación en Windows, pruebas y límites no verificados |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de comentarios |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notas de la versión v0.1.1 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licencia del modelo YOLOv8n (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Contribuciones y comentarios

Comparte problemas o sugerencias en [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose). Lee antes la [Guía de comentarios](docs/FEEDBACK.md).

- 📜 [Registro de cambios](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de seguridad](SECURITY.md) · ⚖️ [Código de conducta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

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
  <p>⭐ Si <b>TV Guard</b> ayuda a cuidar la vista de tus hijos, ¡déjanos una Star!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
