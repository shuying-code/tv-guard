<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard — защита зрения детей у телевизора" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Локальная система контроля дистанции до телевизора для детей · детекция всего тела YOLOv8n ONNX</b><br />
  При входе в близкую зону сначала звучит голосовое напоминание; если ребёнок не отойдёт за время отсрочки, ТВ ставится на паузу и блокируется, а после отхода воспроизведение автоматически возобновляется.</p>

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
    <a href="#highlights"><b>Особенности</b></a> ·
    <a href="#preview"><b>Превью</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#platforms"><b>Платформы и загрузки</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#config"><b>Настройка и API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Обратная связь</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Скачать последнюю версию</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Создать Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Руководство по развёртыванию</a> ·
    <a href="CHANGELOG.md">📜 Журнал изменений</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Особенности</a></li>
  <li><a href="#preview">Превью</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#platforms">Платформы и загрузки</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#config">Настройка и API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Обратная связь</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!TIP]
> **Приватность прежде всего · без отправки в облако**  
> Никаких аккаунтов, подписок, телеметрии и загрузок в облако. По умолчанию слушается только `127.0.0.1:47831`. Кадры обрабатываются строго в оперативной памяти — без распознавания лиц и профилей личности.

---

<a id="highlights"></a>
## ✨ Особенности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 Детекция всего тела YOLOv8n</h3>
      <p>Распознаёт класс COCO <code>person</code>, а не только лица — надёжно определяет детей спиной, боком, на корточках или с опущенной головой. На Windows приоритетно использует GPU DirectML с автоматическим откатом на CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Полигональная зона + пошаговый конечный автомат</h3>
      <p>Задайте 4–8 точек опасной зоны прямо в консоли; попадание проверяется по нижней центральной точке рамки (стопам). Строгий цикл: <code>Мониторинг → Голосовое предупреждение → Пауза/Блокировка → Пауза ожидания → Восстановление</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Мультиадаптерное управление ТВ и блокировка</h3>
      <p>Поддерживает Android TV / приставки по ADB, Roku ECP, HTTP Webhook и шаблоны команд (HDMI-CEC / ИК). Может переходить на главный экран, снижать яркость в ноль или показывать локальное изображение-заглушку.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Нулевая задержка (1 слот) + автовосстановление</h3>
      <p>Однослотовый буфер последнего кадра исключает очередь; без зрителей в браузере кодирование MJPEG не выполняется. Перед блокировкой сохраняется <code>runtime-state.json</code>, чтобы ТВ восстановился после сбоя.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Превью

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="Локальная веб-консоль TV Guard" />
      <br /><sub><b>Локальная веб-консоль</b> · Живое MJPEG-превью / калибровка зоны / режим родителя / лента событий</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Пример экрана блокировки" />
      <br /><sub><b>Пример экрана блокировки</b> · Android-приставка <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> По умолчанию консоль доступна по адресу `http://127.0.0.1:47831`. При прослушивании `0.0.0.0` необходимо задать `web.auth_token`, иначе приложение откажется запускаться.

---

<a id="architecture"></a>
## 🏗️ Архитектура

**Конвейер детекции и управления**

```mermaid
flowchart LR
    Cam["Захват камеры (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX детекция тела + трекинг IoU"]
    Det --> Zone["Проверка полигона зоны (точка стоп / перекрытие)"]
    Zone --> FSM["Конечный автомат (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Голосовое напоминание (Windows SAPI)"]
    FSM --> TV["Управление ТВ (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Локальная веб-консоль (MJPEG / API / калибровка)"]
```

**Параллельный 6-Crate Cargo Workspace и слоистая DDD-архитектура**

```mermaid
flowchart BT
    subgraph L0["L0: Чистая доменная геометрия / политики / конфиг (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4 параллельных слоя (железо / зрение / Web)"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: Основной цикл демона и CLI"]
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

### Обзор стека технологий

| Слой | Технологии / описание |
|---|---|
| Движок инференса | `ort 2.0.0-rc.15` (ONNX Runtime + GPU-ускорение Windows `directml`), модель `models/yolov8n.onnx` |
| Захват камеры | `nokhwa 0.10.11` (Windows MSMF USB), подпроцесс `ffmpeg` (RTSP), Mock |
| Обработка изображений | `image 0.25` (кодирование/декодирование PNG/JPEG, наложение) |
| Веб-фреймворк | `axum 0.8` + `async-stream 0.3` (REST API, поток MJPEG, хостинг консоли) |
| Асинхронный рантайм | `tokio 1.54` (многопоточность, таймеры, процессы, сеть, файлы, сигналы) |
| HTTP / сериализация | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Системная интеграция | `windows-service 0.8.1`, `windows-sys 0.61` (воспроизведение SAPI, JobObject, мьютекс одного экземпляра) |
| Контейнер (опционально) | `Dockerfile` (headless-образ RTSP/Mock) |

<details>
<summary><b>🧩 Разбиение на Crate и структура каталогов проекта</b></summary>

| Слой / Crate | Изолированные тяжёлые зависимости / границы | Преимущество |
|---|---|---|
| `crates/tvg-domain` | Конфигурация TOML, геометрия, политика зоны, трекер IoU, модели событий/состояний и трейты | Нет зависимостей от железа и сети; `cargo test -p tvg-domain` менее секунды |
| `crates/tvg-infra-vision` | Детектор YOLOv8n ONNX; изолирует `ort`, `cfg(windows)` `directml`, `image` | Компилируется параллельно с камерой, актуаторами и вебом |
| `crates/tvg-infra-camera` | Захват MSMF/RTSP/Mock; изолирует `cfg(windows)` `nokhwa` | Чистые сборки Linux Docker / macOS RTSP/Mock без Windows-зависимостей |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, оверлей, служба Windows, одиночный экземпляр | Системные API строго ограничены Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, встроенный `assets/dashboard.html`, поток MJPEG | Правки веба не пересобирают ONNX и камеру |
| `crates/tv-guard-app` | Оркестрация главного цикла, CLI `clap`, `build.rs` для `clang_rt.osx` на macOS | Сохраняет совместимость вывода `DirectML.dll` и `Dockerfile` |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Домен: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Инфраструктура: инференс YOLOv8n ONNX / DirectML и NMS
│  ├─ tvg-infra-camera/       Инфраструктура: захват камер MSMF / RTSP / Mock
│  ├─ tvg-infra-actuators/    Инфраструктура: ADB / Roku / HTTP / Command, SAPI, оверлей, служба Windows, мьютекс
│  ├─ tvg-interfaces-web/     Интерфейсы: локальная веб-консоль Axum, HTTP API и MJPEG
│  └─ tv-guard-app/           Точка входа и оркестрация (main.rs / app.rs / build.rs)
├─ models/                    Модель YOLOv8n (yolov8n.onnx, AGPL-3.0) и MODEL_LICENSE.md
├─ assets/                    dashboard.html, скриншот консоли, изображение блокировки
├─ docs/                      Дизайн, развёртывание, API, платформы, проверка, обратная связь и релизы
├─ scripts/                   Загрузка модели, генерация заглушки, тест голоса, автозапуск и настройка ADB
├─ .github/workflows/         Единый рабочий процесс релизов (release.yml)
├─ config.example.toml        Пример конфига (также есть config.demo.toml / config.docker.toml)
├─ Dockerfile                 Сборка headless-образа RTSP/Mock
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Поддерживаемые платформы и артефакты

Загрузка доступна в [последнем Release](https://github.com/shuying-code/tv-guard/releases) (с `SHA256SUMS.txt`):

| Платформа | Статус | Камера | Голос / фон | Готовый артефакт |
|---|---|---|---|---|
| **Windows x64** | ✅ Проверено на железе (автозапуск при входе) | MSMF USB (проверено) / RTSP / Mock | SAPI / автозапуск или служба | `tv-guard-v*-win64.zip` (с `DirectML.dll` и моделью) |
| **macOS (Apple Silicon arm64)** | ✅ Сборка CI | RTSP (нужен `ffmpeg`) / Mock | Без SAPI / без службы Windows | `tv-guard-v*-macos-arm64.tar.gz` (Intel нет) |
| **Linux x64** | ✅ Сборка CI | RTSP (нужен `ffmpeg`) / Mock | Без SAPI / можно через systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (опционально) | Сборка CI | RTSP / Mock | Без звука / без USB | `ghcr.io/shuying-code/tv-guard:latest` |

> В этом релизе нет нативных USB-бэкендов Linux V4L2 и macOS AVFoundation; сборки macOS/Linux предназначены для RTSP/Mock и интеграции протоколов.

---

<a id="quick-start"></a>
## 🚀 Быстрый старт

### Готовая сборка для Windows

```powershell
# 1. Проверить USB-камеру и сохранить тестовый кадр
.\tv-guard.exe probe-camera --grab probe.png

# 2. Скопировать и отредактировать конфиг (минимум [camera] и [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Запустить демон и открыть http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. Фоновый режим (для USB рекомендован скрытый автозапуск; для RTSP можно службу)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (от администратора)
# Удаление: .\tv-guard.exe uninstall-startup  или  .\tv-guard.exe uninstall-service
```

### Docker (headless RTSP / Mock)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Сборка из исходников на разных платформах и пример настройки Android TV ADB</b></summary>

Требуется **Rust 1.92+** (`edition = "2024"`). Если модель отсутствует, запустите `scripts/download-model.ps1`.

```powershell
# Windows (MSVC, требуются Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, требуется macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Пример настройки Android TV / ТВ-приставки (ADB)

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "Приставка в гостиной"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; если не работает, попробуйте 85 (пауза/пуск)
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Также поддерживаются **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **шаблоны команд** (HDMI-CEC / ИК CLI) и **Mock**. При сбое управления повторная попытка выполняется каждые 10 секунд.

</details>

---

<a id="config"></a>
## ⚙️ Настройка и API

<details>
<summary><b>Секции конфигурации, переменные окружения, каталог данных и Web API</b></summary>

### Секции конфигурации (`config.example.toml`)

| Секция | Описание |
|---|---|
| `[app]` | Имя экземпляра, каталог данных, постановка на охрану при старте, уровень логов |
| `[camera]` | `msmf` / `rtsp` / `mock`, индекс устройства, разрешение, FPS, `ffmpeg_path` |
| `[detection]` | Путь к модели, порог уверенности, NMS, потоки, интервал, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Нормализованный полигон зоны, проверка по стопам, порог перекрытия |
| `[calibration]` | Гомография пола, высота камеры, вертикальный угол обзора, эталонная рамка взрослого |
| `[policy]` | Режим цели (`any_person` / `child_height` / `child_ratio`), тайминги срабатывания / отсрочки / сброса / паузы |
| `[voice]` | Параметры речи SAPI и текст напоминаний (вне Windows нужно `enabled = false`, `engine = "none"`) |
| `[tv]` | Массив целевых адаптеров ТВ (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Адрес, порт (по умолчанию `47831`), токен доступа |
| `[logging]` / `[privacy]` | Каталог логов (по умолчанию `logs`), уровень; `retain_days` / `save_snapshots` — зарезервированы |

Основные переменные окружения: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Каталог данных: на Windows по умолчанию `%LOCALAPPDATA%\tv-guard`; на Linux / macOS задайте абсолютный путь в `[app].data_dir`; в Docker — `/data/config.toml`.

### Web API (по умолчанию `http://127.0.0.1:47831`)

Если задан `web.auth_token`, все запросы, кроме `/` и `/api/stream.mjpg`, требуют `Authorization: Bearer <token>`; для `/api/stream.mjpg` используется `?token=<token>`.

| Метод | Эндпоинт | Описание |
|---|---|---|
| `GET` | `/` | Веб-консоль (`assets/dashboard.html`) |
| `GET` | `/api/status` | Состояние системы (автомат, охрана, камера, детектор, FPS, время инференса, здоровье ТВ, зона) |
| `GET` | `/api/config` | Обезличенная текущая конфигурация |
| `GET` | `/api/events?limit=50` | JSON-массив последних событий |
| `GET` | `/api/stream.mjpg` | Живой поток MJPEG (с наложением зоны и рамок детекции) |
| `POST` | `/api/arm` / `/api/disarm` | Включить / снять охрану (при блокировке восстанавливает ТВ) |
| `POST` | `/api/parent` / `/api/parent/clear` | Включить (`{"minutes": 30}`) / выключить режим родителя |
| `POST` | `/api/zone` | Сохранить полигон зоны в `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Тест голоса / паузы / блокировки / восстановления |

Подробности см. в [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Проверка и приватность

- **Проверено на Windows**: 25 модульных тестов проходят; на реальной USB/MSMF-камере проверена цепочка «триггер зоны → голос → пауза/блокировка → отход и восстановление»; проверены скрытый автозапуск, мьютекс одного экземпляра и повтор каждые 10 секунд.
- **Не проверялось на реальном железе**: Android TV ADB, Roku, HTTP Webhook, HDMI-CEC и RTSP-камеры требуют проверки на вашем оборудовании.
- **Приватность**: кадры остаются только в памяти; по умолчанию нет записи, снимков и загрузок; нет распознавания лиц и embedding; по умолчанию слушается только loopback.

---

<a id="faq"></a>
## ❓ Частые вопросы

<details>
<summary><b>Может ли система определить, что перед ТВ именно ребёнок? Почему без распознавания лиц?</b></summary>
По одному RGB-кадру возраст надёжно определить нельзя, поэтому режим по умолчанию <code>any_person</code> самый стабильный (<code>child_height</code> / <code>child_ratio</code> — эвристики). Детекция всего тела ловит детей спиной, боком, с опущенной головой и на корточках без хранения биометрии лица.
</details>

<details>
<summary><b>Почему в режиме службы Windows не видна USB-камера?</b></summary>
Службы Windows работают в Session 0, где часть USB-камер недоступна между сессиями. Для USB используйте <code>install-startup</code>, для RTSP — режим службы.
</details>

<details>
<summary><b>Можно ли напрямую подключить USB-камеру на macOS / Linux?</b></summary>
В этой версии — нет. Сборки macOS/Linux ориентированы на RTSP/Mock и не включают MSMF, SAPI и службу Windows.
</details>

<details>
<summary><b>Что делать, если кнопка паузы не работает на Android-приставке?</b></summary>
Попробуйте <code>pause_keycode = 85</code> или перейдите на шаблон команды <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>Можно ли использовать модель в коммерческих проектах?</b></summary>
Код распространяется под MIT; <code>models/yolov8n.onnx</code> основана на Ultralytics YOLOv8n под AGPL-3.0. Перед коммерческим распространением проверьте лицензию модели или замените её на совместимую. См. <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Документация и лицензия

<details>
<summary><b>Открыть полный список документов</b></summary>

| Файл | Содержание |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Архитектура, детекция/дистанция, калибровка зоны, адаптеры ТВ, автомат, приватность и восстановление |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Размещение камеры, ADB, калибровка зоны, фоновый запуск и чек-лист проверки |
| [docs/API.md](docs/API.md) | Спецификация Web API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Границы поддержки Windows / macOS / Linux / Docker и известные ограничения |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Результаты проверки на Windows, тесты и непроверенные области |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Руководство по обратной связи |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Примечания к релизу v0.1.1 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Лицензия модели YOLOv8n (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Участие и обратная связь

Сообщайте об ошибках и идеях в [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose). Перед отправкой ознакомьтесь с [руководством по обратной связи](docs/FEEDBACK.md).

- 📜 [Журнал изменений](CHANGELOG.md) · 🤝 [Участие](CONTRIBUTING.md) · 🔐 [Безопасность](SECURITY.md) · ⚖️ [Кодекс поведения](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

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
  <p>⭐ Если <b>TV Guard</b> помогает беречь зрение ваших детей, поставьте Star!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
