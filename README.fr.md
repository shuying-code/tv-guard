# TV Guard (Protection de la distance TV pour enfants)

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Système local-first de protection de la distance devant la télévision.** Une caméra détecte les personnes entrant dans la zone proche du téléviseur, émet un rappel vocal, puis met en pause et masque l'écran si elles restent après le délai de grâce, et reprend automatiquement une fois la zone dégagée.

> Sans compte, sans abonnement, sans télémétrie ni cloud. Écoute uniquement sur `127.0.0.1:47831` par défaut ; les images sont traitées exclusivement en mémoire.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![Tableau de bord local TV Guard](assets/screenshot-dashboard.png)

---

## Pourquoi choisir tv-guard

1. **Détection du corps entier** : efficace même de dos, de profil ou accroupi.
2. **Réaction progressive** : alerte vocale → délai de grâce → pause/masquage → reprise auto.
3. **Respect de la vie privée** : aucun enregistrement, aucune capture, aucun envoi cloud.
4. **Tableau de bord Web local** : aperçu MJPEG, calibrage de zone polygonale et tests TV.

---

## Fonctionnalités

- **YOLOv8n ONNX** (classe COCO `person`).
- **Zone proche polygonale + point des pieds** (4 à 8 points).
- **Machine à états** : `Monitoring → Warning → Enforcing → Cooldown → Monitoring`.
- **Contrôle TV/box** : Android TV ADB, Roku ECP, Webhook HTTP, modèles de commandes (HDMI-CEC/IR).
- **Modes de blocage** : écran d'accueil, luminosité à zéro ou image (`assets/block-screen.png`).
- **Rappels vocaux** : cache WAV via Windows SAPI, lecture asynchrone.
- **Arrière-plan et reprise** : démarrage masqué à l'ouverture de session / service Windows et `runtime-state.json`.

---

## Stack technique et architecture

| Couche | Technologies |
|---|---|
| Inférence | `ort 2.0.0-rc.15` (ONNX Runtime + Windows `directml`), `models/yolov8n.onnx` |
| Caméra | `nokhwa 0.10.11` (MSMF USB), `ffmpeg` (RTSP), Mock |
| Image / Web | `image 0.25`, `axum 0.8`, `async-stream 0.3`, `tokio 1.54`, `reqwest 0.12` |
| Config / Logs | `serde`, `toml 0.9`, `clap 4.5`, `tracing` |
| Windows | `windows-service 0.8.1`, `windows-sys 0.61` |
| Conteneur (opt.) | `Dockerfile` (RTSP/Mock sans écran) |

**Cargo Workspace parallèle à 6 Crates & DDD (4 couches)**

```text
tv-guard-app (racine de composition / orchestration / CLI)
      │
      ├──► tvg-interfaces-web   (interfaces : Axum HTTP / API / MJPEG)
      ├──► tvg-infra-vision     (infrastructure : YOLOv8n ONNX / DirectML)
      ├──► tvg-infra-camera     (infrastructure : MSMF / RTSP / Mock)
      └──► tvg-infra-actuators  (infrastructure : ADB / Roku / HTTP / Command / SAPI / service)
                    │
                    ▼
              tvg-domain (domaine : config / event / frame / geometry / policy / state / tracker / traits)
```

![Exemple d'écran de blocage](assets/block-screen.png)

### Pourquoi découper par Crate — Cargo Workspace parallèle multi-Crates

En Rust, le **parallélisme multi-Crates via Cargo Workspace** est l'approche la plus courante et la plus rentable (ROI) pour accélérer les compilations et structurer le code. L'unité de concurrence et de cache incrémental de Cargo est le **Crate** (et non le fichier `.rs`) : dans un Crate unique, le typage et le *borrow-checker* s'exécutent en mono-thread, et toute modification recompile tout le paquet. Avec un Workspace en DAG large et plat, les Crates aval compilent en parallèle dès l'émission des métadonnées `.rmeta` amont (sans attendre la génération de code LLVM). Combiné à `default-members = ["crates/tv-guard-app"]`, `[target.'cfg(...)'.dependencies]` et des profils à niveaux (`[profile.dev]` avec `debug = "line-tables-only"` et `opt-level = 2` pour les dépendances, `[profile.release-fast]` et `[profile.release]` avec `lto = "thin"` / `thin LTO`), les builds froids et incrémentaux gagnent fortement en rapidité.

Auparavant, `tv-guard` regroupait 5 piles natives/asynchrones hétérogènes (`ort` DirectML, `nokhwa` MSMF, `reqwest`, `axum 0.8`, `windows-service`/`windows-sys`) et l'ancienne dépendance inverse `domain/state.rs -> infrastructure` dans une seule unité. Les 6 membres du Workspace (`default-members = ["crates/tv-guard-app"]`) isolent clairement ces frontières :

```mermaid
flowchart BT
    subgraph L0["L0: Domaine pur : géométrie / politique / config (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: Couche parallèle 4 voies : matériel / vision / Web"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: Boucle démon & CLI (default-members)"]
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

| Couche / Crate | Dépendances lourdes isolées / frontière | Bénéfice direct |
|---|---|---|
| `crates/tvg-domain` (domaine) | Schéma TOML, `config.example.toml`, géométrie, politique de zone, tracker IoU, modèles d'événements/états, traits matériels (zéro dépendance lourde) | Supprime la dépendance inverse `domain/state.rs -> infrastructure`, émet `.rmeta` en ~1s et permet des tests unitaires hors ligne en moins d'une seconde |
| `crates/tvg-infra-vision` (infra) | Détecteur YOLOv8n ONNX ; isole `ort`, `[target.'cfg(windows)'.dependencies]` `directml` et `image` | Compile en parallèle à 4 voies avec caméra, actionneurs et Web |
| `crates/tvg-infra-camera` (infra) | Capture MSMF/RTSP/Mock ; isole `[target.'cfg(windows)'.dependencies]` `nokhwa` (`input-msmf`) | Garde les builds Linux Docker / macOS RTSP/Mock propres sans dépendances Windows |
| `crates/tvg-infra-actuators` (infra) | Contrôle TV ADB/Roku/HTTP/Command, audio SAPI, overlay, service Windows, instance unique ; isole `reqwest` et `cfg(windows)` `windows-service`/`windows-sys` | Compilation parallèle et APIs Windows strictement confinées |
| `crates/tvg-interfaces-web` (interfaces) | `axum 0.8`, `async-stream`, `assets/dashboard.html` embarqué, API REST & flux MJPEG | Compilation parallèle à 4 voies aux côtés des 3 Crates d'infrastructure |
| `crates/tv-guard-app` (pkg & bin : `tv-guard`) | Orchestration de la boucle principale, CLI `clap`, `build.rs` pour macOS `clang_rt.osx` | Compatibilité totale `DirectML.dll` et `Dockerfile` sans changement |

**Gains incrémentaux et multiplateformes**

- **Modifications Web sans recompiler les stacks natifs** : éditer `assets/dashboard.html` ou l'API Web évite de recompiler ONNX et la caméra.
- **Tests d'algorithmes ultra-rapides** : `cargo test -p tvg-domain` valide géométrie, politique et tracking hors ligne en moins d'une seconde.
- **CI multiplateforme saine** : l'isolation stricte `cfg(windows)` garde Linux Docker et macOS CI au vert.
- **Zéro rupture de workflow** : `default-members = ["crates/tv-guard-app"]` préserve l'usage par défaut, `DirectML.dll` et `Dockerfile`.

---

## Console Web

Par défaut `http://127.0.0.1:47831` (`assets/dashboard.html`). Sur `0.0.0.0`, `web.auth_token` est obligatoire.

---

## Plateformes prises en charge

| Plateforme | État | Caméra | Voix | Arrière-plan | Notes |
|---|---|---|---|---|---|
| **Windows x64** | ✅ Vérifié | MSMF USB / RTSP / Mock | SAPI | Démarrage / Service | Recommandé |
| **macOS (arm64)** | ✅ Build CI | RTSP / Mock | Non | Non | Requiert `ffmpeg` |
| **Linux x64** | ✅ Build CI | RTSP / Mock | Non | Non | Requiert `ffmpeg` |
| **Docker** (opt.) | Build CI | RTSP / Mock | Non | Conteneur | Headless uniquement |

---

## Compilation

Requiert **Rust 1.92+** (`edition = "2024"`).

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

## Binaires précompilés

- **Releases** : <https://github.com/shuying-code/tv-guard/releases>
- **Workflow unifié** : `.github/workflows/release.yml` (`Release Build`) — auto-incrément `vXX.XX.XX`, builds Windows/macOS/Linux, image GHCR et `SHA256SUMS.txt`.

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## Utilisation

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

Arrière-plan : `install-startup` (USB recommandé) / `install-service` (RTSP administrateur).

---

## Configuration et données

Exemple : `config.example.toml`. Variables : `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET`, `RUSTFLAGS`, `CC`.

| Plateforme | Dossier de données |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard` |
| Linux / macOS | Chemin absolu dans `[app].data_dir` |
| Docker | `/data/config.toml` |

---

## Aperçu de l'API

Par défaut `http://127.0.0.1:47831`. Avec `web.auth_token`, fournir `Authorization: Bearer <token>` (`?token=<token>` pour `/api/stream.mjpg`).

- `GET /`, `/api/status`, `/api/config`, `/api/events?limit=50`, `/api/stream.mjpg`
- `POST /api/arm`, `/api/disarm`, `/api/parent`, `/api/parent/clear`, `/api/zone`
- `POST /api/test/voice`, `/api/test/pause`, `/api/test/block`, `/api/test/resume`

Détails : [docs/API.md](docs/API.md).

---

## Structure du projet

**Cargo Workspace de 6 Crates** :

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
├─ assets/                dashboard.html, captures, écran de blocage
├─ docs/
├─ scripts/
├─ .github/workflows/     release.yml
├─ config.example.toml
└─ Dockerfile
```

---

## Vérification

25 tests unitaires validés sur Windows et boucle complète USB/MSMF vérifiée. Builds CI validés sur Windows, macOS et Linux.

---

## FAQ

- **Peut-il distinguer un enfant d'un adulte ?** Non de façon fiable sur une seule image RGB ; `any_person` est recommandé.
- **Pourquoi pas de reconnaissance faciale ?** Les enfants se tournent souvent dos à l'écran ou baissent la tête.
- **Le service Windows ne voit pas la caméra USB** : limite de la Session 0 ; utilisez `install-startup`.
- **Usage commercial** : code sous MIT ; modèle `models/yolov8n.onnx` sous AGPL-3.0.

---

## Retours (Issues)

<https://github.com/shuying-code/tv-guard/issues/new/choose> (voir **[docs/FEEDBACK.md](docs/FEEDBACK.md)**).

---

## Résumé des mises à jour

- **Architecture parallèle 6 Crates (v0.2.0)**, workflow unifié `.github/workflows/release.yml`, optimisations de performance, commentaires chinois dans tout le code Rust et README en 10 langues. Voir [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| Fichier | Description |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architecture |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Déploiement |
| [docs/API.md](docs/API.md) | API Web |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Plateformes |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Vérification |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de retour |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notes v0.1.1 |
| [CHANGELOG.md](CHANGELOG.md) | Journal des modifications |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution |
| [SECURITY.md](SECURITY.md) | Sécurité |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code de conduite |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licence du modèle |

---

## Licence

Code : [MIT](LICENSE). Modèle : `models/yolov8n.onnx` (Ultralytics YOLOv8n, AGPL-3.0), voir [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md).
