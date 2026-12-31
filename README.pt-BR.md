# TV Guard (Guardião de Distância da TV para Crianças)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Sistema local-first de proteção da distância das crianças em relação à TV.** Usa uma câmera para detectar pessoas que entram na zona próxima da TV, emite primeiro um aviso de voz; após o período de tolerância, pausa e bloqueia a tela, retomando automaticamente quando o local fica livre.

> Sem conta, sem assinatura, sem telemetria e sem nuvem. Escuta apenas em `127.0.0.1:47831` por padrão e processa os quadros somente em memória.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![Painel local TV Guard](assets/screenshot-dashboard.png)

---

## Por que escolher o tv-guard

1. **Detecção de corpo inteiro**: funciona de costas, de lado ou agachado.
2. **Reação gradual**: aviso de voz → tolerância → pausa/bloqueio → retomada automática.
3. **Privacidade total**: sem gravação, sem capturas e sem envio para a nuvem.
4. **Painel Web local**: MJPEG ao vivo, calibração de polígono e testes de controle da TV.

---

## Funcionalidades

- **YOLOv8n ONNX** (classe COCO `person`).
- **Zona próxima poligonal + ponto dos pés** (4–8 pontos).
- **Máquina de estados**: `Monitoring → Warning → Enforcing → Cooldown → Monitoring`.
- **Controle de TV/box**: Android TV ADB, Roku ECP, Webhook HTTP e templates de comando (HDMI-CEC/IR).
- **Modos de bloqueio**: tela inicial, brilho zero ou imagem (`assets/block-screen.png`).
- **Avisos de voz**: cache WAV via Windows SAPI em reprodução assíncrona.
- **Segundo plano e recuperação**: inicialização oculta / serviço Windows e `runtime-state.json`.

---

## Stack técnica e arquitetura

| Camada | Tecnologias |
|---|---|
| Inferência | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| Câmera | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| Imagem / Web | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| Config / Logs | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows | `windows-service 0.8.1`, `windows-sys 0.61` |
| Container (opc.) | `Dockerfile` (RTSP/Mock headless) |

**Cargo Workspace paralelo de 6 Crates & DDD (4 camadas)**

```text
tv-guard-app (raiz de composição / orquestração / CLI)
      │
      ├──► tvg-interfaces-web   (interfaces: Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (infraestrutura: YOLOv8n ONNX / DirectML)
      ├──► tvg-infra-camera     (infraestrutura: MSMF / RTSP / Mock)
      └──► tvg-infra-actuators  (infraestrutura: ADB / Roku / HTTP / Command / SAPI / serviço)
                    │
                    ▼
              tvg-domain (domínio: config / event / frame / geometry / policy / state / tracker / traits)
```

![Exemplo de tela de bloqueio](assets/block-screen.png)

---

## Console Web

Padrão `http://127.0.0.1:47831` (`assets/dashboard.html`). Ao escutar em `0.0.0.0`, `web.auth_token` é obrigatório.

---

## Plataformas suportadas

| Plataforma | Status | Câmera | Voz | Segundo plano | Notas |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Verificado | MSMF USB / RTSP / Mock | SAPI | Autostart / Serviço | Recomendado |
| **macOS (arm64)** | ✅ Build CI | RTSP / Mock | Não | Não | Requer `ffmpeg` |
| **Linux x64** | ✅ Build CI | RTSP / Mock | Não | Não | Requer `ffmpeg` |
| **Docker** (opc.) | Build CI | RTSP / Mock | Não | Container | Somente headless |

---

## Compilação

Requer **Rust 1.92+** (`edition = "2024"`).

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

## Artefatos pré-compilados

- **Releases**: <https://github.com/shuying-code/tv-guard/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) — auto-incremento `vXX.XX.XX`, builds Windows/macOS/Linux, imagem GHCR e `SHA256SUMS.txt`.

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

Segundo plano: `install-startup` (USB recomendado) / `install-service` (RTSP como administrador).

---

## Configuração e dados

Exemplo: `config.example.toml`. Variáveis: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| Plataforma | Caminho de dados |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | Caminho absoluto em `[app].data_dir` |
| Docker | `/data/config.toml` |

---

## Visão geral da API

Padrão `http://127.0.0.1:47831`. Com `web.auth_token`, envie `Authorization: Bearer <token>` (`?token=<token>` em `/api/stream.mjpg`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

Detalhes: [docs/API.md](docs/API.md).

---

## Estrutura do projeto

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
├─ assets/                dashboard.html, capturas, tela de bloqueio
├─ docs/
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## Verificação

25 testes unitários aprovados no Windows e fluxo completo USB/MSMF verificado. Builds CI validados em Windows, macOS e Linux.

---

## FAQ

- **Consegue distinguir crianças de adultos?** Não de forma confiável por uma única imagem RGB; `any_person` é recomendado.
- **Por que não reconhecimento facial?** Crianças costumam ficar de costas ou olhando para baixo.
- **O serviço Windows não vê a câmera USB**: limitação da Session 0; use `install-startup`.
- **Uso comercial**: o código é MIT; `models/yolov8n.onnx` é AGPL-3.0.

---

## Feedback (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (leia **[docs/FEEDBACK.md](docs/FEEDBACK.md)**).

---

## Resumo de atualizações

- **Arquitetura paralela de 6 Crates (v0.2.0)**, workflow unificado `.github/workflows/release.yml`, otimizações de desempenho, comentários em chinês em todo o código Rust e READMEs em 10 idiomas. Veja [CHANGELOG.md](CHANGELOG.md).

---

## Documentação

| Arquivo | Descrição |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Arquitetura |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Implantação |
| [docs/API.md](docs/API.md) | Web API |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Plataformas |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Verificação |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notas v0.1.1 |
| [CHANGELOG.md](CHANGELOG.md) | Histórico de alterações |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribuição |
| [SECURITY.md](SECURITY.md) | Segurança |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conduta |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licença do modelo |

---

## Licença

Código: [MIT](LICENSE). Modelo: `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0), veja [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
