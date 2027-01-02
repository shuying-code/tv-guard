<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard TV 시청 거리 지킴이" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard TV 시청 거리 지킴이</h1>

  <p><b>로컬 우선 어린이 TV 시청 거리 보호 시스템 · YOLOv8n ONNX 전신 감지</b><br />
  TV 근접 구역에 들어가면 먼저 음성으로 알리고, 유예 시간 이후에도 벗어나지 않으면 TV를 일시정지·차단한 뒤 멀어지면 자동으로 재생을 복구합니다.</p>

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
    <a href="#highlights"><b>핵심 장점</b></a> ·
    <a href="#preview"><b>화면 미리보기</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#platforms"><b>지원 플랫폼</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#config"><b>설정 및 API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>피드백</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Issue 등록</a> ·
    <a href="docs/DEPLOYMENT.md">📖 배포 가이드</a> ·
    <a href="CHANGELOG.md">📜 변경 로그</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 장점</a></li>
  <li><a href="#preview">화면 미리보기</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#platforms">지원 플랫폼</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#config">설정 및 API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">피드백</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!TIP]
> **개인정보 보호 우선 · 클라우드 업로드 없음**  
> 계정, 구독, 원격 측정, 클라우드 업로드가 전혀 없습니다. 기본값은 `127.0.0.1:47831`에서만 수신하며, 영상 프레임은 메모리에서만 처리합니다. 얼굴 인식이나 신원 프로필 생성은 수행하지 않습니다.

---

<a id="highlights"></a>
## ✨ 핵심 장점

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n 전신 감지</h3>
      <p>얼굴이 아닌 COCO <code>person</code> 클래스를 감지하여 뒤돌아보거나 옆모습, 쪼그려 앉거나 고개를 숙인 아이도 안정적으로 식별합니다. Windows에서는 DirectML GPU 가속을 우선 사용하며 오류 시 CPU로 자동 전환합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 다각형 근접 구역 + 단계별 상태 머신</h3>
      <p>대시보드에서 4~8개 점을 클릭해 위험 구역을 설정하고 바운딩 박스 하단 중앙(발 위치)으로 판정합니다. <code>모니터링 → 음성 알림 → 일시정지/차단 → 쿨다운 → 복구</code> 순서를 엄격히 따릅니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 멀티 어댑터 TV 제어 및 차단</h3>
      <p>Android TV / 셋톱박스 ADB, Roku ECP, 범용 HTTP Webhook, 명령 템플릿(HDMI-CEC / IR)을 지원합니다. 홈 이동, 밝기 0 설정, 로컬 차단 이미지 표시가 가능합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ 무지연 단일 슬롯 + 장애 자동 복구</h3>
      <p>단일 슬롯 최신 프레임 버퍼로 큐 지연을 방지하며 브라우저 시청자가 없으면 MJPEG 인코딩을 생략합니다. 강제 조치 전 <code>runtime-state.json</code>을 저장해 비정상 재시작 후 TV를 자동 복구합니다.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ 화면 미리보기

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="TV Guard 로컬 웹 대시보드" />
      <br /><sub><b>로컬 웹 대시보드</b> · 실시간 MJPEG 미리보기 / 근접 구역 보정 / 부모 모드 / 이벤트 피드</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="차단 화면 예시" />
      <br /><sub><b>차단 화면 예시</b> · Android 박스 <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> 기본 접속 주소는 `http://127.0.0.1:47831`입니다. `0.0.0.0`으로 바인딩할 경우 `web.auth_token`을 반드시 설정해야 하며, 미설정 시 실행이 거부됩니다.

---

<a id="architecture"></a>
## 🏗️ 아키텍처

**감지 및 실행 파이프라인**

```mermaid
flowchart LR
    Cam["카메라 수집 (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX 전신 감지 + IoU 추적"]
    Det --> Zone["근접 구역 다각형 판정 (발 위치 / 겹침 비율)"]
    Zone --> FSM["상태 머신 (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["음성 알림 (Windows SAPI)"]
    FSM --> TV["TV 제어 (ADB / Roku / HTTP / Command)"]
    FSM --> Web["로컬 웹 대시보드 (MJPEG / API / 보정)"]
```

**6-Crate 병렬 Cargo Workspace & DDD 계층 아키텍처**

```mermaid
flowchart BT
    subgraph L0["L0: 순수 도메인 기하 / 정책 / 설정 (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4방향 병렬 하드웨어 / 비전 / Web 계층"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: 데몬 메인 루프 및 CLI 진입점"]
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

### 기술 스택 요약

| 계층 | 기술 / 설명 |
|---|---|
| 추론 엔진 | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml` GPU 가속), 모델 `models/yolov8n.onnx` |
| 카메라 수집 | `nokhwa 0.10.11` (Windows MSMF USB), `ffmpeg` 서브프로세스 (RTSP), Mock |
| 이미지 처리 | `image 0.25` (PNG/JPEG 인코딩·디코딩, 오버레이) |
| 웹 프레임워크 | `axum 0.8` + `async-stream 0.3` (REST API, MJPEG 스트림, 대시보드 제공) |
| 비동기 런타임 | `tokio 1.54` (멀티스레드, 타이머, 프로세스, 네트워크, 파일, 시그널) |
| HTTP / 직렬화 | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| 시스템 통합 | `windows-service 0.8.1`, `windows-sys 0.61` (SAPI 오디오 재생, JobObject, 단일 인스턴스 뮤텍스) |
| 컨테이너 (선택) | `Dockerfile` (헤드리스 RTSP/Mock 이미지) |

<details>
<summary><b>🧩 Crate 분리 구조 및 저장소 디렉터리 트리 펼치기</b></summary>

| 계층 / Crate | 분리된 무거운 의존성 / 경계 | 직접적 이점 |
|---|---|---|
| `crates/tvg-domain` | TOML 설정, 기하, 근접 정책, IoU 트래커, 이벤트/상태 모델과 trait | 하드웨어/네트워크 의존성 제로, 초고속 `cargo test -p tvg-domain` |
| `crates/tvg-infra-vision` | YOLOv8n ONNX 감지기; `ort`, `cfg(windows)` `directml`, `image` 격리 | 카메라·액추에이터·Web과 4방향 병렬 컴파일 |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock 수집; `cfg(windows)` `nokhwa` 격리 | Windows 의존성 없는 깔끔한 Linux Docker / macOS 빌드 |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, 오버레이, Windows 서비스, 단일 인스턴스 | 플랫폼 시스템 API를 Windows로 엄격히 제한 |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, 내장 `assets/dashboard.html`, MJPEG 스트림 | Web 수정 시 ONNX 및 카메라 재컴파일 생략 |
| `crates/tv-guard-app` | 메인 루프 오케스트레이션, `clap` CLI, macOS `clang_rt.osx` `build.rs` | `DirectML.dll` 출력 및 `Dockerfile` 호환성 유지 |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             도메인 계층: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       인프라 계층: YOLOv8n ONNX / DirectML 추론 및 NMS
│  ├─ tvg-infra-camera/       인프라 계층: MSMF / RTSP / Mock 카메라 수집
│  ├─ tvg-infra-actuators/    인프라 계층: ADB / Roku / HTTP / Command, SAPI, 오버레이, Windows 서비스, 단일 인스턴스
│  ├─ tvg-interfaces-web/     인터페이스 계층: Axum 로컬 웹 대시보드, HTTP API 및 MJPEG 미리보기
│  └─ tv-guard-app/           진입점 및 오케스트레이션 (main.rs / app.rs / build.rs)
├─ models/                    YOLOv8n 모델 (yolov8n.onnx, AGPL-3.0) 및 MODEL_LICENSE.md
├─ assets/                    dashboard.html, 대시보드 스크린샷, 차단 화면
├─ docs/                      설계, 배포, API, 플랫폼 경계, 검증, 피드백, 릴리스 노트
├─ scripts/                   모델 다운로드, 차단 이미지 생성, 음성 테스트, 시작 프로그램·ADB 설정 스크립트
├─ .github/workflows/         통합 릴리스 워크플로 (release.yml)
├─ config.example.toml        설정 예제 (config.demo.toml / config.docker.toml 포함)
├─ Dockerfile                 헤드리스 RTSP/Mock 이미지 빌드
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 지원 플랫폼 및 산출물

[최신 Release](https://github.com/shuying-code/tv-guard/releases)에서 다운로드할 수 있습니다 (`SHA256SUMS.txt` 포함):

| 플랫폼 | 상태 | 카메라 | 음성 / 백그라운드 | 사전 빌드 산출물 |
|---|---|---|---|---|
| **Windows x64** | ✅ 실기 검증 완료 (로그인 시작) | MSMF USB (실기) / RTSP / Mock | SAPI / 로그인 시작 또는 서비스 | `tv-guard-v*-win64.zip` (`DirectML.dll` 및 모델 포함) |
| **macOS (Apple Silicon arm64)** | ✅ CI 빌드 | RTSP (`ffmpeg` 필요) / Mock | SAPI 없음 / Windows 서비스 없음 | `tv-guard-v*-macos-arm64.tar.gz` (Intel 미제공) |
| **Linux x64** | ✅ CI 빌드 | RTSP (`ffmpeg` 필요) / Mock | SAPI 없음 / systemd 사용 가능 | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (선택) | CI 빌드 | RTSP / Mock | 오디오 없음 / USB 없음 | `ghcr.io/shuying-code/tv-guard:latest` |

> 이번 버전에는 Linux V4L2 / macOS AVFoundation 네이티브 USB 백엔드가 추가되지 않았으며, macOS/Linux 빌드는 RTSP/Mock 배포 및 프로토콜 연동용입니다.

---

<a id="quick-start"></a>
## 🚀 빠른 시작

### Windows 사전 빌드 패키지

```powershell
# 1. USB 카메라 점검 및 테스트 프레임 캡처
.\tv-guard.exe probe-camera --grab probe.png

# 2. 설정 복사 및 편집 (최소 [camera]와 [[tv.targets]] 수정)
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. 데몬 실행 후 http://127.0.0.1:47831 열기
.\tv-guard.exe run --config config.toml

# 4. 백그라운드 실행 (USB 카메라는 로그인 숨김 시작 권장, RTSP는 서비스 가능)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (관리자 권한)
# 제거: .\tv-guard.exe uninstall-startup  또는  .\tv-guard.exe uninstall-service
```

### Docker (헤드리스 RTSP / Mock)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ 멀티 플랫폼 소스 빌드 및 Android TV ADB 설정 예제 펼치기</b></summary>

**Rust 1.92+**(`edition = "2024"`)가 필요합니다. 모델이 없으면 `scripts/download-model.ps1`을 실행하세요.

```powershell
# Windows (MSVC, Visual Studio Build Tools 필요)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, macOS 13.4+ 필요)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Android TV / 셋톱박스 (ADB) 설정 예제

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "거실 TV 박스"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; 미동작 시 85(재생/일시정지 토글)
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

**Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **명령 템플릿** (HDMI-CEC / IR CLI), **Mock** 어댑터도 지원하며, 제어 실패 시 10초마다 자동 재시도합니다.

</details>

---

<a id="config"></a>
## ⚙️ 설정 및 API

<details>
<summary><b>설정 섹션, 환경 변수, 데이터 디렉터리 및 Web API 엔드포인트 펼치기</b></summary>

### 설정 섹션 (`config.example.toml`)

| 섹션 | 설명 |
|---|---|
| `[app]` | 인스턴스 이름, 데이터 디렉터리, 시작 시 즉시 감시, 로그 레벨 |
| `[camera]` | `msmf` / `rtsp` / `mock`, 장치 번호, 해상도, FPS, `ffmpeg_path` |
| `[detection]` | 모델 경로, 신뢰도, NMS, 스레드 수, 감지 간격, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | 정규화 근접 구역 다각형, 발 위치 판정, 겹침 임계값 |
| `[calibration]` | 지면 호모그래피, 카메라 높이, 수직 시야각, 성인 참조 박스 |
| `[policy]` | 대상 모드 (`any_person` / `child_height` / `child_ratio`), 트리거/유예/해제/쿨다운 시간 |
| `[voice]` | SAPI 음성 매개변수 및 안내 문구 (비 Windows 환경에서는 `enabled = false`, `engine = "none"` 필수) |
| `[tv]` | 다중 TV 어댑터 배열 (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | 바인드 주소, 포트 (기본 `47831`), 인증 토큰 |
| `[logging]` / `[privacy]` | 로그 디렉터리 (기본 `logs`), 레벨; `retain_days` / `save_snapshots`는 예약 필드 |

주요 환경 변수: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

데이터 디렉터리: Windows 기본값은 `%LOCALAPPDATA%\tv-guard`이며, Linux / macOS에서는 `[app].data_dir`에 절대 경로를 명시해야 합니다. Docker는 `/data/config.toml`입니다.

### Web API (기본 `http://127.0.0.1:47831`)

`web.auth_token`이 설정되어 있으면 `/` 및 `/api/stream.mjpg`를 제외한 요청에 `Authorization: Bearer <token>` 헤더가 필요하며, `/api/stream.mjpg`는 `?token=<token>`을 사용합니다.

| 메서드 | 엔드포인트 | 설명 |
|---|---|---|
| `GET` | `/` | 웹 대시보드 페이지 (`assets/dashboard.html`) |
| `GET` | `/api/status` | 시스템 상태 (상태 머신, 감시 여부, 카메라, 감지기, FPS, 추론 시간, TV 상태, 근접 구역) |
| `GET` | `/api/config` | 마스킹된 실행 설정 |
| `GET` | `/api/events?limit=50` | 최근 이벤트 JSON 배열 |
| `GET` | `/api/stream.mjpg` | 실시간 MJPEG 스트림 (근접 구역 및 감지 박스 오버레이) |
| `POST` | `/api/arm` / `/api/disarm` | 감시 시작 / 해제 (강제 실행 중이면 TV 복구) |
| `POST` | `/api/parent` / `/api/parent/clear` | 부모 모드 진입 (`{"minutes": 30}`) / 종료 |
| `POST` | `/api/zone` | 근접 구역 다각형을 `config.toml`에 저장 |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | 음성 / 일시정지 / 차단 / 복구 테스트 |

전체 명세는 [docs/API.md](docs/API.md)를 참고하세요.

</details>

---

<a id="verification"></a>
## 🧪 검증 및 개인정보 보호

- **Windows 실기 검증**: 단위 테스트 25개 통과. 실제 USB/MSMF 카메라에서 "근접 트리거 → 음성 알림 → 일시정지/차단 → 이탈 후 복구" 전 구간 확인. 로그인 숨김 시작, 단일 인스턴스 뮤텍스, 실패 시 10초 재시도 검증 완료.
- **미검증 범위**: Android TV 박스 ADB, Roku, HTTP Webhook, HDMI-CEC, RTSP 카메라는 실제 기기와 연동 테스트가 필요합니다.
- **개인정보 보호**: 프레임은 메모리에서만 처리되며 기본값으로 녹화·스크린샷·업로드를 하지 않습니다. 얼굴 인식 및 embedding 저장을 하지 않으며 기본으로 루프백 주소만 수신합니다.

---

<a id="faq"></a>
## ❓ 자주 묻는 질문

<details>
<summary><b>"어린이인지 여부"를 판별할 수 있나요? 왜 얼굴 인식을 쓰지 않나요?</b></summary>
단일 RGB 이미지로는 나이를 신뢰성 있게 추정하기 어려우므로 기본 <code>any_person</code> 모드가 가장 안정적입니다(<code>child_height</code> / <code>child_ratio</code>는 휴리스틱). 전신 감지는 뒤돌아 있거나 옆모습, 고개를 숙이거나 쪼그려 앉은 아이도 잘 인식하며 얼굴 특징을 저장하지 않습니다.
</details>

<details>
<summary><b>Windows 서비스 모드에서 USB 카메라가 보이지 않는 이유는 무엇인가요?</b></summary>
Windows 서비스는 Session 0에서 실행되어 일부 USB 카메라는 세션 간 접근이 불가능합니다. 가정용 USB에는 <code>install-startup</code>, RTSP에는 서비스 모드를 사용하세요.
</details>

<details>
<summary><b>macOS / Linux에서 USB 카메라를 바로 사용할 수 있나요?</b></summary>
이번 버전에서는 불가능합니다. macOS/Linux 빌드는 RTSP/Mock 전용이며 MSMF/SAPI/Windows 서비스를 포함하지 않습니다.
</details>

<details>
<summary><b>Android 박스에서 일시정지 키가 동작하지 않으면 어떻게 하나요?</b></summary>
<code>pause_keycode = 85</code>를 시도하거나 <code>cmd media_session dispatch pause/play</code> 명령 템플릿을 사용해 보세요.
</details>

<details>
<summary><b>모델을 상업적으로 이용할 수 있나요?</b></summary>
코드는 MIT 라이선스이지만 <code>models/yolov8n.onnx</code>는 Ultralytics YOLOv8n 기반의 AGPL-3.0입니다. 상업 배포 전 모델 라이선스를 확인하거나 호환 모델로 교체하세요. 자세한 내용은 <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>를 확인하세요.
</details>

---

<a id="docs"></a>
## 📚 문서 및 라이선스

<details>
<summary><b>전체 문서 목록 펼치기</b></summary>

| 파일 | 내용 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 전체 아키텍처, 감지/거리 판정, 구역 보정, TV 어댑터, 상태 머신, 개인정보 보호 및 장애 복구 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 카메라 설치, ADB, 구역 보정, 백그라운드 실행 및 검증 체크리스트 |
| [docs/API.md](docs/API.md) | Web API 인터페이스 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker 지원 경계 및 알려진 제한 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 실기 검증 결과, 테스트 결과 및 미검증 범위 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 릴리스 노트 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n 모델 라이선스 안내 (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 기여 및 피드백

문제 제보나 제안은 [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose)로 남겨 주세요. 작성 전에 [피드백 가이드](docs/FEEDBACK.md)를 먼저 읽어 주세요.

- 📜 [변경 로그](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>TV Guard</b>가 우리 아이의 눈 건강에 도움이 되었다면 Star를 눌러 응원해 주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 오픈소스 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로 돌아가기</a>)</p>
