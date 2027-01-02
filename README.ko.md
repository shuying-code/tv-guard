# TV Guard (어린이 TV 시청 거리 지킴이)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**로컬 우선 어린이 TV 시청 거리 보호 시스템.** 카메라로 TV 앞 근접 영역에 진입한 인체를 감지하여 먼저 음성으로 안내하고, 유예 시간 후에도 벗어나지 않으면 TV를 일시정지·차단하며, 멀어지면 자동으로 재생을 재개합니다.

> 계정·구독·텔레메트리·클라우드 업로드 없음. 기본값으로 `127.0.0.1:47831`에서만 대기하며 영상 프레임은 메모리에서만 처리합니다.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard 로컬 대시보드](assets/screenshot-dashboard.png)

---

## tv-guard를 선택하는 이유

1. **전신 인체 감지**: 얼굴이 보이지 않는 뒷모습·옆모습·숙인 자세도 감지
2. **단계적 알림**: 음성 경고 → 유예 시간 → 일시정지/화면 차단 → 자동 복구
3. **로컬 우선 및 개인정보 보호**: 클라우드 업로드·얼굴 저장 없음
4. **로컬 웹 대시보드**: 실시간 프리뷰, 다각형 영역 편집, TV 제어 테스트

---

## 기능

- **YOLOv8n ONNX 전신 감지** (COCO `person` 클래스)
- **다각형 근접 구역 + 발 위치 판정** (4~8개 점 지정)
- **상태 머신**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`
- **TV/셋톱박스 제어**: Android TV/Box ADB, Roku ECP, HTTP Webhook, 명령 템플릿(HDMI-CEC/IR)
- **차단 모드**: 홈 화면, 밝기 0, 차단 이미지(`assets/block-screen.png`)
- **음성 알림**: Windows SAPI WAV 캐시 비동기 재생
- **백그라운드 실행 및 장애 복구**: 로그인 숨김 시작 / Windows 서비스, `runtime-state.json` 복원

---

## 기술 스택 및 아키텍처

| 계층 | 기술 / 설명 |
|---|---|
| 추론 엔진 | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| 카메라 | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| 이미지 / 웹 | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| 설정 / 로그 | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows 연동 | `windows-service 0.8.1`, `windows-sys 0.61` |
| 컨테이너(선택) | `Dockerfile` (헤드리스 RTSP/Mock) |

**6-Crate 병렬 Cargo Workspace & DDD 4계층 아키텍처**

```text
tv-guard-app (조합 루트 / 오케스트레이션 / CLI)
      │
      ├──► tvg-interfaces-web   (인터페이스: Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (인프라: YOLOv8n ONNX / DirectML 추론)
      ├──► tvg-infra-camera     (인프라: MSMF / RTSP / Mock 캡처)
      └──► tvg-infra-actuators  (인프라: ADB / Roku / HTTP / Command / SAPI / 서비스)
                    │
                    ▼
              tvg-domain (도메인: config / event / frame / geometry / policy / state / tracker / traits)
```

![차단 화면 예시](assets/block-screen.png)

### Crate로 나눈 이유 — Cargo Workspace 멀티 Crate 병렬 빌드

Rust에서 **Cargo Workspace 멀티 Crate 병렬 빌드**는 빌드 속도와 유지보수성을 높이는 가장 보편적이고 ROI가 높은 방법입니다. Cargo의 병렬 스케줄링 및 증분 캐시 단위는 `.rs` 파일이 아닌 **Crate**입니다. 단일 Crate에서는 타입·빌림 검사가 단일 스레드로 동작하며 파일 하나만 바꿔도 전체를 다시 빌드합니다. 넓고 평평한 DAG 구조의 Workspace로 나누면 하위 Crate는 상위 `.rmeta` 메타데이터만 생성되면 LLVM 코드 생성을 기다리지 않고 바로 병렬 컴파일됩니다. 여기에 `default-members = ["crates/tv-guard-app"]`, `[target.'cfg(...)'.dependencies]`, 단계별 프로필(`[profile.dev]`의 `debug = "line-tables-only"` 및 의존성 `opt-level = 2`, `[profile.release-fast]`, `[profile.release]`의 `lto = "thin"` / `thin LTO`)을 결합했습니다.

기존 `tv-guard`는 5개의 이기종 네이티브/비동기 스택(`ort` DirectML, `nokhwa` MSMF, `reqwest`, `axum 0.8`, `windows-service`/`windows-sys`)과 `domain/state.rs -> infrastructure` 역의존을 한 단위에 묶고 있었습니다. 현재는 6개 Workspace 멤버(`default-members = ["crates/tv-guard-app"]`)로 명확히 분리했습니다.

```mermaid
flowchart BT
    subgraph L0["L0: 순수 도메인 기하 / 정책 / 설정 (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4-way 하드웨어 / 비전 / Web 병렬 계층"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: 데몬 루프 & CLI 셸 (default-members)"]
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

| 계층 / Crate | 격리된 무거운 의존성 및 경계 | 직접 이점 |
|---|---|---|
| `crates/tvg-domain` (도메인) | TOML 설정 스키마, `config.example.toml`, 기하/영역 정책/IoU 추적기/이벤트·상태 모델, 하드웨어 trait (무거운 의존성 없음) | `domain/state.rs -> infrastructure` 역의존 해소, 약 1초 내 `.rmeta` 생성 및 1초 미만 오프라인 단위 테스트 |
| `crates/tvg-infra-vision` (인프라) | YOLOv8n ONNX 감지기; `ort`, `[target.'cfg(windows)'.dependencies]` `directml`, `image` | 카메라·액추에이터·Web과 4-way 병렬 컴파일 |
| `crates/tvg-infra-camera` (인프라) | MSMF/RTSP/Mock 캡처; `[target.'cfg(windows)'.dependencies]` `nokhwa`(`input-msmf`) | Linux Docker / macOS RTSP/Mock 빌드를 깔끔하게 유지하며 병렬 빌드 |
| `crates/tvg-infra-actuators` (인프라) | ADB/Roku/HTTP/Command TV 제어, SAPI 오디오, 오버레이, Windows 서비스, 단일 인스턴스; `reqwest`, `cfg(windows)` `windows-service`/`windows-sys` | 추론·카메라·Web과 병렬 빌드, OS API를 Windows로 엄격히 제한 |
| `crates/tvg-interfaces-web` (인터페이스) | `axum 0.8`, `async-stream`, 내장 `assets/dashboard.html`, REST API 및 MJPEG 스트림 | 3개 인프라 Crate와 4-way 병렬 컴파일 |
| `crates/tv-guard-app` (pkg & bin: `tv-guard`) | 메인 루프 오케스트레이션, `clap` CLI, macOS `clang_rt.osx` `build.rs` | `DirectML.dll` 출력 및 `Dockerfile` 무변경 호환 유지 |

**증분 및 크로스 플랫폼 빌드 이점**

- **Web 수정 시 무거운 의존성 건너뜀**: `assets/dashboard.html` 또는 Web API 수정 시 ONNX와 카메라 Crate는 재빌드하지 않습니다.
- **초고속 순수 알고리즘 테스트**: `cargo test -p tvg-domain`으로 하드웨어 없이 기하·정책·추적 로직을 1초 미만으로 검증합니다.
- **깔끔한 크로스 플랫폼 CI**: 엄격한 `cfg(windows)` 격리로 Linux Docker와 macOS CI가 안정적으로 통과합니다.
- **기존 호환성 유지**: `default-members = ["crates/tv-guard-app"]`로 기본 실행 흐름, `DirectML.dll` 출력, `Dockerfile`을 그대로 유지합니다.

---

## 웹 콘솔

기본 `http://127.0.0.1:47831` (`assets/dashboard.html`). 상태 확인, MJPEG 미리보기, 4~8점 영역 보정, 부모 모드, 제어 테스트, 이벤트 스트림 제공. `0.0.0.0` 바인딩 시 `web.auth_token` 필수.

---

## 지원 플랫폼

| 플랫폼 | 상태 | 카메라 | 음성 | 백그라운드 | 비고 |
|---|---|---|---|---|---|
| **Windows x64** | ✅ 실기 검증 | MSMF USB / RTSP / Mock | SAPI | 로그인 시작 / 서비스 | 권장 환경 |
| **macOS (arm64)** | ✅ CI 빌드 | RTSP / Mock | 없음 | 없음 | `ffmpeg` 필요 |
| **Linux x64** | ✅ CI 빌드 | RTSP / Mock | 없음 | 없음 | `ffmpeg` 필요 |
| **Docker** (선택) | CI 빌드 | RTSP / Mock | 없음 | 컨테이너 | 헤드리스 전용 |

---

## 빌드

**Rust 1.92+** (`edition = "2024"`) 필요.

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

## 사전 빌드 / 크로스 플랫폼 산출물

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **통합 워크플로우**: `.github/workflows/release.yml` (`Release Build`) — `vXX.XX.XX` 자동 증가, Windows/macOS/Linux 산출물 및 GHCR 이미지, `SHA256SUMS.txt` 자동 생성.

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## 사용법

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

백그라운드: `install-startup` (USB 권장) / `install-service` (RTSP 관리자). macOS/Linux는 `backend = "rtsp"` 또는 `"mock"`, `[voice] enabled = false` 설정.

---

## 설정 및 데이터 디렉터리

설정 파일: `config.example.toml`. 주요 환경 변수: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| 플랫폼 | 기본 데이터 경로 |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | `[app].data_dir`에 절대 경로 지정 |
| Docker | `/data/config.toml` |

---

## API 개요

기본 `http://127.0.0.1:47831`. `web.auth_token` 설정 시 `Authorization: Bearer <token>` (`/api/stream.mjpg`는 `?token=<token>`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

상세: [docs/API.md](docs/API.md).

---

## 프로젝트 구조

**6-Crate 병렬 Cargo Workspace**:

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
├─ assets/                dashboard.html, 스크린샷, 차단 이미지
├─ docs/                  설계·배포·API·플랫폼·검증·피드백
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## 검증

Windows 실기에서 단위 테스트 25개 통과 및 USB/MSMF 전체 흐름 검증 완료. macOS/Linux는 CI RTSP/Mock 빌드 확인.

---

## FAQ

- **어린이 여부 판별이 가능한가요?** 단일 RGB 프레임으로 연령 판별은 불가하므로 기본 `any_person`을 권장합니다.
- **왜 얼굴 인식을 쓰지 않나요?** 뒷모습/숙인 자세 누락을 줄이고 개인정보를 보호하기 위해 전신 감지를 사용합니다.
- **Windows 서비스에서 USB 카메라가 보이지 않습니다**: Session 0 제약이므로 `install-startup`을 사용하세요.
- **상업적 이용이 가능한가요?** 코드는 MIT, 모델 `models/yolov8n.onnx`는 AGPL-3.0입니다.

---

## 피드백 (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (**[docs/FEEDBACK.md](docs/FEEDBACK.md)** 참고).

---

## 업데이트 요약

- **6-Crate 병렬 아키텍처(v0.2.0)**, 통합 `.github/workflows/release.yml`, 성능 최적화(최신 프레임 단일 슬롯/DirectML 자동 벤치마크), 전체 Rust 소스 중국어 주석 및 10개 언어 README. 상세: [CHANGELOG.md](CHANGELOG.md).

---

## 문서

| 파일 | 내용 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 아키텍처 설계 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 배포 가이드 |
| [docs/API.md](docs/API.md) | Web API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | 플랫폼 지원 범위 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | 검증 결과 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 릴리즈 노트 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 이력 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 기여 가이드 |
| [SECURITY.md](SECURITY.md) | 보안 정책 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 행동 강령 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | 모델 라이선스 |

---

## 라이선스

코드: [MIT](LICENSE). 모델: `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0) → [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
