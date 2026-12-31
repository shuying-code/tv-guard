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
