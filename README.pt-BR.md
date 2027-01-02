<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard — protetor visual infantil" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Guardião local de distância da TV para crianças · detecção de corpo inteiro YOLOv8n ONNX</b><br />
  Emite primeiro um lembrete de voz ao entrar na zona próxima; se a criança não se afastar após o período de carência, pausa e bloqueia a TV e retoma a reprodução automaticamente ao sair.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#preview"><b>Prévia</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#platforms"><b>Plataformas e downloads</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#config"><b>Config e API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Baixar versão mais recente</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Abrir Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Guia de implantação</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#preview">Prévia</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#platforms">Plataformas e downloads</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#config">Config e API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!TIP]
> **Privacidade em primeiro lugar · Zero envio para a nuvem**  
> Sem contas, sem assinaturas, sem telemetria e sem uploads na nuvem. Por padrão escuta apenas em `127.0.0.1:47831`. Os quadros são processados somente na memória — sem reconhecimento facial nem perfis de identidade.

---

<a id="highlights"></a>
## ✨ Destaques

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 Detecção de corpo inteiro YOLOv8n</h3>
      <p>Detecta a classe COCO <code>person</code> em vez de apenas rostos — identifica com confiança crianças de costas, de lado, agachadas ou olhando para baixo. No Windows prioriza GPU DirectML com fallback automático para CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Zona poligonal + máquina de estados graduada</h3>
      <p>Clique de 4 a 8 pontos no painel para delimitar a área de perigo, avaliada pelo centro inferior (ponto dos pés). Segue rigorosamente <code>Monitoramento → Aviso de voz → Pausa/Bloqueio → Resfriamento → Retomada</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Controle e bloqueio de TV multiadaptador</h3>
      <p>Compatível com Android TV / TV Box via ADB, Roku ECP, Webhook HTTP genérico e modelos de comando (HDMI-CEC / IR). Pode voltar à tela inicial, zerar o brilho ou exibir uma imagem local de bloqueio.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Slot único sem atraso + recuperação automática</h3>
      <p>Buffer de slot único para o quadro mais recente evita filas; dispensa codificação MJPEG quando não há navegador assistindo. Grava <code>runtime-state.json</code> antes do bloqueio para restaurar a TV após reinício inesperado.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Prévia

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="Painel Web local do TV Guard" />
      <br /><sub><b>Painel Web local</b> · Prévia MJPEG ao vivo / calibração da zona / modo pais / eventos</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Exemplo de tela de bloqueio" />
      <br /><sub><b>Exemplo de tela de bloqueio</b> · Android Box <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> Acessível por padrão em `http://127.0.0.1:47831`. Se configurado para `0.0.0.0`, é obrigatório definir `web.auth_token` ou o programa se recusará a iniciar.

---

<a id="architecture"></a>
## 🏗️ Arquitetura

**Pipeline de detecção e execução**

```mermaid
flowchart LR
    Cam["Captura de câmera (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX corpo inteiro + rastreio IoU"]
    Det --> Zone["Verificação do polígono (pés / sobreposição)"]
    Zone --> FSM["Máquina de estados (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Lembrete de voz (Windows SAPI)"]
    FSM --> TV["Controle de TV (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Painel Web local (MJPEG / API / calibração)"]
```

**Cargo Workspace paralelo de 6 crates e arquitetura DDD em camadas**

```mermaid
flowchart BT
    subgraph L0["L0: Geometria / política / config pura (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: Camada paralela de 4 vias (hardware / visão / Web)"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: Loop principal do daemon e CLI"]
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

### Visão geral da stack tecnológica

| Camada | Tecnologia / Observações |
|---|---|
| Motor de inferência | `ort 2.0.0-rc.15` (ONNX Runtime + aceleração GPU Windows `directml`), modelo `models/yolov8n.onnx` |
| Captura de câmera | `nokhwa 0.10.11` (Windows MSMF USB), subprocesso `ffmpeg` (RTSP), Mock |
| Processamento de imagem | `image 0.25` (codificação/decodificação PNG/JPEG, sobreposições) |
| Framework Web | `axum 0.8` + `async-stream 0.3` (API REST, stream MJPEG, painel) |
| Runtime assíncrono | `tokio 1.54` (multithread, temporizadores, processos, rede, arquivos, sinais) |
| HTTP / Serialização | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Integração de sistema | `windows-service 0.8.1`, `windows-sys 0.61` (áudio SAPI, JobObject, mutex de instância única) |
| Contêiner (opcional) | `Dockerfile` (imagem headless RTSP/Mock) |

<details>
<summary><b>🧩 Detalhamento dos crates e estrutura do projeto</b></summary>

| Camada / Crate | Dependências pesadas isoladas / fronteira | Benefício direto |
|---|---|---|
| `crates/tvg-domain` | Config TOML, geometria, política de zona, rastreador IoU, eventos/estados e traits | Zero dependências de hardware/rede; `cargo test -p tvg-domain` em menos de 1s |
| `crates/tvg-infra-vision` | Detector YOLOv8n ONNX; isola `ort`, `cfg(windows)` `directml`, `image` | Compila em paralelo com câmera, atuadores e web |
| `crates/tvg-infra-camera` | Captura MSMF/RTSP/Mock; isola `cfg(windows)` `nokhwa` | Builds Linux Docker / macOS RTSP/Mock limpos sem deps de Windows |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, overlay, serviço Windows, instância única | APIs do sistema restritas estritamente ao Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, `assets/dashboard.html` embutido, stream MJPEG | Alterações web evitam recompilar ONNX e câmera |
| `crates/tv-guard-app` | Orquestração do loop principal, CLI `clap`, `build.rs` `clang_rt.osx` no macOS | Mantém compatibilidade de `DirectML.dll` e `Dockerfile` |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Domínio: config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infraestrutura: inferência YOLOv8n ONNX / DirectML e NMS
│  ├─ tvg-infra-camera/       Infraestrutura: captura MSMF / RTSP / Mock
│  ├─ tvg-infra-actuators/    Infraestrutura: ADB / Roku / HTTP / Command, SAPI, overlay, serviço Windows, mutex
│  ├─ tvg-interfaces-web/     Interface: painel Web local Axum, API HTTP e prévia MJPEG
│  └─ tv-guard-app/           Ponto de entrada e orquestração (main.rs / app.rs / build.rs)
├─ models/                    Modelo YOLOv8n (yolov8n.onnx, AGPL-3.0) e MODEL_LICENSE.md
├─ assets/                    dashboard.html, captura do painel, imagem de bloqueio
├─ docs/                      Design, implantação, API, plataformas, verificação, feedback e release notes
├─ scripts/                   Download do modelo, geração de bloqueio, teste de voz, inicialização e ADB
├─ .github/workflows/         Workflow unificado de release (release.yml)
├─ config.example.toml        Config de exemplo (inclui config.demo.toml / config.docker.toml)
├─ Dockerfile                 Build da imagem headless RTSP/Mock
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Plataformas e artefatos suportados

Baixe na [última Release](https://github.com/shuying-code/tv-guard/releases) (inclui `SHA256SUMS.txt`):

| Plataforma | Status | Câmera | Voz / Segundo plano | Artefato pré-compilado |
|---|---|---|---|---|
| **Windows x64** | ✅ Verificado em hardware (login startup) | MSMF USB (testado) / RTSP / Mock | SAPI / inicialização ou serviço | `tv-guard-v*-win64.zip` (inclui `DirectML.dll` e modelo) |
| **macOS (Apple Silicon arm64)** | ✅ Compilado no CI | RTSP (requer `ffmpeg`) / Mock | Sem SAPI / sem serviço Windows | `tv-guard-v*-macos-arm64.tar.gz` (sem Intel) |
| **Linux x64** | ✅ Compilado no CI | RTSP (requer `ffmpeg`) / Mock | Sem SAPI / compatível com systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (opcional) | Compilado no CI | RTSP / Mock | Sem áudio / sem USB | `ghcr.io/shuying-code/tv-guard:latest` |

> Esta versão não adiciona backends USB nativos para Linux V4L2 ou macOS AVFoundation; os pacotes macOS/Linux destinam-se a RTSP/Mock e integração de protocolos.

---

<a id="quick-start"></a>
## 🚀 Início rápido

### Pacote pré-compilado para Windows

```powershell
# 1. Testar a câmera USB e capturar um quadro
.\tv-guard.exe probe-camera --grab probe.png

# 2. Copiar e editar a configuração (ao menos [camera] e [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Iniciar o daemon e abrir http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. Segundo plano (para USB recomenda-se início oculto; para RTSP pode ser serviço)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (Administrador)
# Desinstalar: .\tv-guard.exe uninstall-startup  ou  .\tv-guard.exe uninstall-service
```

### Docker (headless RTSP / Mock)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Compilação a partir do código-fonte e exemplo de configuração Android TV ADB</b></summary>

Requer **Rust 1.92+** (`edition = "2024"`). Se o modelo estiver ausente, execute `scripts/download-model.ps1`.

```powershell
# Windows (MSVC, requer Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, requer macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Exemplo de configuração Android TV / TV Box (ADB)

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "TV Box da Sala"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE; tente 85 (alternar play/pause) se falhar
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Também suporta **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), **modelos de comando** (HDMI-CEC / IR CLI) e **Mock**. Falhas de controle são tentadas novamente a cada 10 segundos.

</details>

---

<a id="config"></a>
## ⚙️ Configuração e API

<details>
<summary><b>Seções de configuração, variáveis de ambiente, diretório de dados e Web API</b></summary>

### Seções de configuração (`config.example.toml`)

| Seção | Descrição |
|---|---|
| `[app]` | Nome da instância, diretório de dados, armar ao iniciar, nível de log |
| `[camera]` | `msmf` / `rtsp` / `mock`, índice do dispositivo, resolução, FPS, `ffmpeg_path` |
| `[detection]` | Caminho do modelo, confiança, NMS, threads, intervalo, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Polígono normalizado da zona próxima, checagem dos pés, limiar de sobreposição |
| `[calibration]` | Homografia do solo, altura da câmera, FOV vertical, caixa de referência adulto |
| `[policy]` | Modo alvo (`any_person` / `child_height` / `child_ratio`), tempos de disparo / carência / liberação / resfriamento |
| `[voice]` | Parâmetros de voz SAPI e texto (fora do Windows deve ser `enabled = false`, `engine = "none"`) |
| `[tv]` | Lista de adaptadores de TV (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Endereço, porta (padrão `47831`), token de autenticação |
| `[logging]` / `[privacy]` | Pasta de logs (padrão `logs`), nível; `retain_days` / `save_snapshots` são reservados |

Variáveis de ambiente comuns: `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Diretório de dados: padrão `%LOCALAPPDATA%\tv-guard` no Windows; no Linux / macOS informe caminho absoluto em `[app].data_dir`; no Docker é `/data/config.toml`.

### Web API (padrão `http://127.0.0.1:47831`)

Se `web.auth_token` estiver definido, todas as rotas exceto `/` e `/api/stream.mjpg` exigem `Authorization: Bearer <token>`; `/api/stream.mjpg` usa `?token=<token>`.

| Método | Endpoint | Descrição |
|---|---|---|
| `GET` | `/` | Painel Web (`assets/dashboard.html`) |
| `GET` | `/api/status` | Estado do sistema (máquina de estados, armado, câmera, detector, FPS, inferência, saúde da TV, zona) |
| `GET` | `/api/config` | Configuração de execução mascarada |
| `GET` | `/api/events?limit=50` | Array JSON de eventos recentes |
| `GET` | `/api/stream.mjpg` | Stream MJPEG ao vivo (com zona e caixas sobrepostas) |
| `POST` | `/api/arm` / `/api/disarm` | Armar / desarmar (restaura a TV se estiver bloqueada) |
| `POST` | `/api/parent` / `/api/parent/clear` | Ativar (`{"minutes": 30}`) / sair do modo pais |
| `POST` | `/api/zone` | Salvar polígono da zona em `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Testar voz / pausa / bloqueio / retomada |

Referência completa em [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Verificação e privacidade

- **Verificado no Windows**: 25 testes unitários aprovados; fluxo completo validado em câmera USB/MSMF real ("disparo de zona → voz → pausa/bloqueio → saída e retomada"); inicialização oculta, mutex de instância única e nova tentativa em 10 s testados.
- **Não verificado em hardware**: Android TV Box ADB, Roku, HTTP Webhook, HDMI-CEC e câmeras RTSP requerem teste em seus dispositivos reais.
- **Privacidade**: os quadros ficam apenas na memória; sem gravação, capturas ou uploads por padrão; sem reconhecimento facial ou embeddings; escuta apenas em loopback por padrão.

---

<a id="faq"></a>
## ❓ Perguntas frequentes

<details>
<summary><b>Consegue identificar se é uma criança? Por que não usar reconhecimento facial?</b></summary>
Uma única imagem RGB não permite estimar a idade com segurança, então o modo padrão <code>any_person</code> é o mais estável (<code>child_height</code> / <code>child_ratio</code> são heurísticas). A detecção corporal reconhece crianças de costas, de lado, olhando para baixo ou agachadas sem armazenar dados faciais.
</details>

<details>
<summary><b>Por que o modo serviço do Windows não enxerga minha câmera USB?</b></summary>
Serviços do Windows rodam na Sessão 0, onde algumas câmeras USB não ficam acessíveis entre sessões. Use <code>install-startup</code> para USB e o modo serviço para RTSP.
</details>

<details>
<summary><b>macOS / Linux podem usar câmera USB diretamente?</b></summary>
Não nesta versão. Os builds macOS/Linux focam em RTSP/Mock e não incluem MSMF, SAPI ou serviços do Windows.
</details>

<details>
<summary><b>O que fazer se o botão de pausa não funcionar na minha Android Box?</b></summary>
Tente <code>pause_keycode = 85</code> ou use o modelo de comando <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>O modelo pode ser usado comercialmente?</b></summary>
O código é MIT; <code>models/yolov8n.onnx</code> vem do Ultralytics YOLOv8n sob AGPL-3.0. Verifique a licença ou substitua por um modelo compatível antes de distribuição comercial. Veja <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Documentação e licença

<details>
<summary><b>Abrir índice completo da documentação</b></summary>

| Arquivo | Conteúdo |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Arquitetura, detecção/distância, calibração de zona, adaptadores de TV, máquina de estados, privacidade e recuperação |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Posicionamento de câmera, ADB, calibração, segundo plano e checklist |
| [docs/API.md](docs/API.md) | Referência da API Web |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Limites de suporte Windows / macOS / Linux / Docker e restrições conhecidas |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Resultados de verificação no Windows, testes e limites não verificados |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notas da versão v0.1.1 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licença do modelo YOLOv8n (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Contribuições e feedback

Relate problemas ou sugestões em [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose). Leia antes o [Guia de feedback](docs/FEEDBACK.md).

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>TV Guard</b> ajuda a cuidar da visão dos seus filhos, considere deixar uma Star!</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
