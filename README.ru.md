# TV Guard (Контроль дистанции до ТВ для детей)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Локальная система контроля дистанции детей до телевизора.** Камера определяет появление человека в ближней зоне перед ТВ, сначала подает голосовое предупреждение; если человек остается после периода ожидания — ставит ТВ на паузу и блокирует экран, а после ухода автоматически возобновляет просмотр.

> Без аккаунтов, подписок, телеметрии и облачных загрузок. По умолчанию слушает только `127.0.0.1:47831`, кадры обрабатываются строго в оперативной памяти.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![Локальная панель TV Guard](assets/screenshot-dashboard.png)

---

## Почему tv-guard

1. **Детекция всего тела (не только лица)** — работает со спины, сбоку и при наклоне головы.
2. **Поэтапная реакция**: голосовое предупреждение → пауза/блокировка экрана → автовосстановление.
3. **Приватность**: нет записи, скриншотов, облачной отправки и хранения лиц.
4. **Локальная веб-панель**: MJPEG-поток, настройка полигона зоны, тесты управления ТВ.

---

## Возможности

- **YOLOv8n ONNX** (класс COCO `person`).
- **Полигон ближней зоны + точка ног** (4–8 вершин).
- **Конечный автомат**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`.
- **Управление ТВ/приставками**: Android TV ADB, Roku ECP, HTTP Webhook, шаблоны команд (HDMI-CEC/ИК).
- **Режимы блокировки**: домашний экран, нулевая яркость, изображение (`assets/block-screen.png`).
- **Голосовые напоминания**: кэш WAV через Windows SAPI с асинхронным воспроизведением.
- **Фоновый режим и восстановление**: скрытый автозапуск при входе / служба Windows, файл состояния `runtime-state.json`.

---

## Стек и архитектура

| Слой | Технологии |
|---|---|
| Инференс | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| Камера | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| Изображения / Web | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| Конфигурация / Логи | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows | `windows-service 0.8.1`, `windows-sys 0.61` |
| Контейнер (опц.) | `Dockerfile` (headless RTSP/Mock) |

**Параллельный 6-Crate Cargo Workspace & DDD (4 слоя)**

```text
tv-guard-app (композиция / оркестрация / CLI)
      │
      ├──► tvg-interfaces-web   (интерфейсы: Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (инфраструктура: YOLOv8n ONNX / DirectML)
      ├──► tvg-infra-camera     (инфраструктура: MSMF / RTSP / Mock)
      └──► tvg-infra-actuators  (инфраструктура: ADB / Roku / HTTP / Command / SAPI / служба)
                    │
                    ▼
              tvg-domain (домен: config / event / frame / geometry / policy / state / tracker / traits)
```

![Пример экрана блокировки](assets/block-screen.png)

---

## Веб-консоль

По умолчанию `http://127.0.0.1:47831` (`assets/dashboard.html`). Для прослушивания `0.0.0.0` обязателен `web.auth_token`.

---

## Поддерживаемые платформы

| Платформа | Статус | Камера | Голос | Фон | Примечания |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Проверено | MSMF USB / RTSP / Mock | SAPI | Автозапуск / служба | Рекомендуется |
| **macOS (arm64)** | ✅ Сборка CI | RTSP / Mock | Нет | Нет | Требуется `ffmpeg` |
| **Linux x64** | ✅ Сборка CI | RTSP / Mock | Нет | Нет | Требуется `ffmpeg` |
| **Docker** (опц.) | Сборка CI | RTSP / Mock | Нет | Контейнер | Только headless |

---

## Сборка

Требуется **Rust 1.92+** (`edition = "2024"`).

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

## Готовые сборки / Releases

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **Единый workflow**: `.github/workflows/release.yml` (`Release Build`) — автоинкремент тегов `vXX.XX.XX`, параллельная сборка Windows/macOS/Linux, образ GHCR и `SHA256SUMS.txt`.

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## Использование

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

Автозапуск: `install-startup` (рекомендуется для USB) / `install-service` (для RTSP от имени администратора).

---

## Конфигурация и данные

Пример: `config.example.toml`. Переменные окружения: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| Платформа | Путь к данным |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | Явный абсолютный путь в `[app].data_dir` |
| Docker | `/data/config.toml` |

---

## Обзор API

По умолчанию `http://127.0.0.1:47831`. При заданном `web.auth_token` нужен `Authorization: Bearer <token>` (для `/api/stream.mjpg` — `?token=<token>`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

Подробнее: [docs/API.md](docs/API.md).

---

## Структура проекта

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
├─ assets/                dashboard.html, скриншоты, экран блокировки
├─ docs/                  Документация
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## Проверка

На Windows пройдены 25 модульных тестов и полный цикл работы с USB/MSMF камерой. В CI проверены сборки Windows/macOS/Linux.

---

## FAQ

- **Можно ли отличить ребенка от взрослого?** По одному RGB-кадру возраст определить невозможно; по умолчанию используется `any_person`.
- **Почему не распознавание лиц?** Ребенок часто стоит спиной или смотрит вниз.
- **Служба Windows не видит USB-камеру**: ограничение Session 0, используйте `install-startup`.
- **Коммерческое использование**: код под MIT, модель `models/yolov8n.onnx` под AGPL-3.0.

---

## Обратная связь (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (см. **[docs/FEEDBACK.md](docs/FEEDBACK.md)**).

---

## Сводка изменений

- **6-Crate архитектура (v0.2.0)**, единый `.github/workflows/release.yml`, оптимизация производительности, комментарии на китайском во всех файлах Rust, README на 10 языках. См. [CHANGELOG.md](CHANGELOG.md).

---

## Документация

| Файл | Описание |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Архитектура |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Развертывание |
| [docs/API.md](docs/API.md) | Web API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Поддержка платформ |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Верификация |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Руководство по отзывам |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Примечания к v0.1.1 |
| [CHANGELOG.md](CHANGELOG.md) | Журнал изменений |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Участие в разработке |
| [SECURITY.md](SECURITY.md) | Политика безопасности |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Кодекс поведения |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Лицензия модели |

---

## Лицензия

Код: [MIT](LICENSE). Модель: `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0), см. [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
