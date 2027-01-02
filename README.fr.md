<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard — protection de la vue des enfants" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard</h1>

  <p><b>Gardien local de distance devant la télévision pour enfants · détection corps entier YOLOv8n ONNX</b><br />
  Émet d'abord un rappel vocal à l'entrée dans la zone proche ; si l'enfant reste après le délai de grâce, met la TV en pause et la masque, puis reprend automatiquement la lecture lorsqu'il s'éloigne.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.92%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#preview"><b>Aperçu</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#platforms"><b>Plateformes et téléchargements</b></a> ·
    <a href="#quick-start"><b>Démarrage rapide</b></a> ·
    <a href="#config"><b>Config et API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Retours</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 Télécharger la dernière version</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Ouvrir une Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 Guide de déploiement</a> ·
    <a href="CHANGELOG.md">📜 Journal des modifications</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#preview">Aperçu</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#platforms">Plateformes et téléchargements</a></li>
  <li><a href="#quick-start">Démarrage rapide</a></li>
  <li><a href="#config">Config et API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Retours</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!TIP]
> **Confidentialité avant tout · Zéro envoi vers le cloud**  
> Aucun compte, aucun abonnement, aucune télémétrie et aucun envoi cloud. Par défaut, l'écoute se fait uniquement sur `127.0.0.1:47831`. Les images sont traitées exclusivement en mémoire — sans reconnaissance faciale ni profil d'identité.

---

<a id="highlights"></a>
## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 Détection corps entier YOLOv8n</h3>
      <p>Détecte la classe COCO <code>person</code> plutôt que le seul visage : repère de façon fiable les enfants de dos, de profil, accroupis ou tête baissée. Sous Windows, privilégie l'accélération GPU DirectML avec repli automatique sur CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 Zone polygonale + machine à états graduée</h3>
      <p>Cliquez 4 à 8 points sur l'aperçu du tableau de bord pour tracer la zone de danger, évaluée via le centre inférieur (point des pieds). Suit strictement <code>Surveillance → Rappel vocal → Pause/Masquage → Refroidissement → Reprise</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 Contrôle et masquage TV multi-adaptateurs</h3>
      <p>Compatible Android TV / box TV via ADB, Roku ECP, Webhook HTTP générique et modèles de commandes (HDMI-CEC / IR). Peut revenir à l'accueil, mettre la luminosité à zéro ou afficher une image locale de masquage.</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ Emplacement unique sans latence + reprise sur incident</h3>
      <p>Un tampon d'une seule image évite toute file d'attente ; l'encodage MJPEG est désactivé sans spectateur navigateur. Sauvegarde <code>runtime-state.json</code> avant l'action forcée pour restaurer la TV après un redémarrage anormal.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ Aperçu

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="Tableau de bord Web local TV Guard" />
      <br /><sub><b>Tableau de bord Web local</b> · Aperçu MJPEG en direct / calibration de zone / mode parent / événements</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="Exemple d'écran de masquage" />
      <br /><sub><b>Exemple d'écran de masquage</b> · Box Android <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> Accessible par défaut sur `http://127.0.0.1:47831`. En cas d'écoute sur `0.0.0.0`, `web.auth_token` doit être défini sinon le programme refuse de démarrer.

---

<a id="architecture"></a>
## 🏗️ Architecture

**Pipeline de détection et d'exécution**

```mermaid
flowchart LR
    Cam["Capture caméra (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX corps entier + suivi IoU"]
    Det --> Zone["Vérification polygone zone (pieds / chevauchement)"]
    Zone --> FSM["Machine à états (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["Rappel vocal (Windows SAPI)"]
    FSM --> TV["Contrôle TV (ADB / Roku / HTTP / Command)"]
    FSM --> Web["Console Web locale (MJPEG / API / calibration)"]
```

**Cargo Workspace parallèle à 6 crates & architecture DDD en couches**

```mermaid
flowchart BT
    subgraph L0["L0 : Géométrie / politique / config pure (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1 : Couche parallèle 4 voies (matériel / vision / Web)"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2 : Boucle principale du démon et CLI"]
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

### Vue d'ensemble de la stack technique

| Couche | Technologie / Détails |
|---|---|
| Moteur d'inférence | `ort 2.0.0-rc.15` (ONNX Runtime + accélération GPU Windows `directml`), modèle `models/yolov8n.onnx` |
| Capture caméra | `nokhwa 0.10.11` (Windows MSMF USB), sous-processus `ffmpeg` (RTSP), Mock |
| Traitement d'image | `image 0.25` (encodage/décodage PNG/JPEG, incrustations) |
| Framework Web | `axum 0.8` + `async-stream 0.3` (API REST, flux MJPEG, tableau de bord) |
| Runtime asynchrone | `tokio 1.54` (multi-thread, minuteurs, processus, réseau, fichiers, signaux) |
| HTTP / Sérialisation | `reqwest 0.12` (`rustls-tls`), `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| Intégration système | `windows-service 0.8.1`, `windows-sys 0.61` (audio SAPI, JobObject, mutex instance unique) |
| Conteneur (optionnel) | `Dockerfile` (image headless RTSP/Mock) |

<details>
<summary><b>🧩 Détail des crates et arborescence du projet</b></summary>

| Couche / Crate | Dépendances lourdes isolées / frontière | Bénéfice direct |
|---|---|---|
| `crates/tvg-domain` | Configuration TOML, géométrie, politique de zone, tracker IoU, événements/états et traits | Zéro dépendance matérielle/réseau ; `cargo test -p tvg-domain` en moins d'une seconde |
| `crates/tvg-infra-vision` | Détecteur YOLOv8n ONNX ; isole `ort`, `cfg(windows)` `directml`, `image` | Compile en parallèle avec caméra, actionneurs et web |
| `crates/tvg-infra-camera` | Capture MSMF/RTSP/Mock ; isole `cfg(windows)` `nokhwa` | Builds Linux Docker / macOS RTSP/Mock propres sans deps Windows |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command, SAPI, overlay, service Windows, instance unique | APIs système strictement limitées à Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`, `async-stream`, `assets/dashboard.html` embarqué, flux MJPEG | Modifier le Web évite de recompiler ONNX et caméra |
| `crates/tv-guard-app` | Orchestration de la boucle principale, CLI `clap`, `build.rs` `clang_rt.osx` sur macOS | Conserve la compatibilité `DirectML.dll` et `Dockerfile` |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             Domaine : config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       Infrastructure : inférence YOLOv8n ONNX / DirectML et NMS
│  ├─ tvg-infra-camera/       Infrastructure : capture MSMF / RTSP / Mock
│  ├─ tvg-infra-actuators/    Infrastructure : ADB / Roku / HTTP / Command, SAPI, overlay, service Windows, mutex
│  ├─ tvg-interfaces-web/     Interface : console Web locale Axum, API HTTP et aperçu MJPEG
│  └─ tv-guard-app/           Point d'entrée et orchestration (main.rs / app.rs / build.rs)
├─ models/                    Modèle YOLOv8n (yolov8n.onnx, AGPL-3.0) et MODEL_LICENSE.md
├─ assets/                    dashboard.html, capture du tableau de bord, image de masquage
├─ docs/                      Conception, déploiement, API, plateformes, validation, retours et notes de version
├─ scripts/                   Téléchargement du modèle, génération d'image, test vocal, démarrage et ADB
├─ .github/workflows/         Workflow de publication unifié (release.yml)
├─ config.example.toml        Exemple de config (inclut aussi config.demo.toml / config.docker.toml)
├─ Dockerfile                 Build d'image headless RTSP/Mock
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 Plateformes et artefacts pris en charge

Téléchargez depuis la [dernière Release](https://github.com/shuying-code/tv-guard/releases) (inclut `SHA256SUMS.txt`) :

| Plateforme | Statut | Caméra | Voix / Arrière-plan | Artefact précompilé |
|---|---|---|---|---|
| **Windows x64** | ✅ Vérifié sur matériel (démarrage session) | MSMF USB (testé) / RTSP / Mock | SAPI / démarrage ou service | `tv-guard-v*-win64.zip` (inclut `DirectML.dll` et modèle) |
| **macOS (Apple Silicon arm64)** | ✅ Compilé en CI | RTSP (`ffmpeg` requis) / Mock | Sans SAPI / sans service Windows | `tv-guard-v*-macos-arm64.tar.gz` (pas d'Intel) |
| **Linux x64** | ✅ Compilé en CI | RTSP (`ffmpeg` requis) / Mock | Sans SAPI / compatible systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker** (optionnel) | Compilé en CI | RTSP / Mock | Sans audio / sans USB | `ghcr.io/shuying-code/tv-guard:latest` |

> Cette version n'ajoute pas de backends USB natifs Linux V4L2 ni macOS AVFoundation ; les paquets macOS/Linux ciblent les déploiements RTSP/Mock et l'intégration protocolaire.

---

<a id="quick-start"></a>
## 🚀 Démarrage rapide

### Paquet précompilé Windows

```powershell
# 1. Vérifier la caméra USB et capturer une image de test
.\tv-guard.exe probe-camera --grab probe.png

# 2. Copier et éditer la configuration (au moins [camera] et [[tv.targets]])
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. Lancer le démon et ouvrir http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. Arrière-plan (démarrage masqué recommandé pour USB ; service possible pour RTSP)
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   (Administrateur)
# Désinstaller : .\tv-guard.exe uninstall-startup  ou  .\tv-guard.exe uninstall-service
```

### Docker (RTSP / Mock sans interface)

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ Compilation multiplateforme et exemple de configuration Android TV ADB</b></summary>

Requiert **Rust 1.92+** (`edition = "2024"`). Si le modèle est absent, exécutez `scripts/download-model.ps1`.

```powershell
# Windows (MSVC, requiert Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, requiert macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Exemple de configuration Android TV / Box TV (ADB)

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "Box du salon"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE ; essayez 85 (bascule lecture/pause) si inefficace
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

Prend également en charge **Roku ECP**, **HTTP Webhook** (Home Assistant / Node-RED / ESP32), les **modèles de commandes** (HDMI-CEC / IR CLI) et **Mock**. En cas d'échec, réessaie automatiquement toutes les 10 secondes.

</details>

---

<a id="config"></a>
## ⚙️ Configuration et API

<details>
<summary><b>Sections de configuration, variables d'environnement, dossier de données et Web API</b></summary>

### Sections de configuration (`config.example.toml`)

| Section | Description |
|---|---|
| `[app]` | Nom d'instance, dossier de données, armement au démarrage, niveau de log |
| `[camera]` | `msmf` / `rtsp` / `mock`, index périphérique, résolution, FPS, `ffmpeg_path` |
| `[detection]` | Chemin modèle, confiance, NMS, threads, intervalle, `execution_provider` (`auto` / `cpu` / `directml`) |
| `[zone]` | Polygone normalisé, vérification point des pieds, seuil de chevauchement |
| `[calibration]` | Homographie sol, hauteur caméra, FOV vertical, cadre de référence adulte |
| `[policy]` | Mode cible (`any_person` / `child_height` / `child_ratio`), délais déclenchement / grâce / dégagement / refroidissement |
| `[voice]` | Paramètres SAPI et message (hors Windows : `enabled = false`, `engine = "none"` obligatoire) |
| `[tv]` | Tableau d'adaptateurs TV (`android_adb` / `http` / `command` / `roku` / `mock`) |
| `[web]` | Adresse d'écoute, port (défaut `47831`), jeton d'accès |
| `[logging]` / `[privacy]` | Dossier logs (défaut `logs`), niveau ; `retain_days` / `save_snapshots` sont réservés |

Variables d'environnement courantes : `TV_GUARD_LOG`, `TV_GUARD_BENCH_IMAGE`, `LOCALAPPDATA` / `APPDATA` / `USERPROFILE`, `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`, `CC`.

Répertoire de données : par défaut `%LOCALAPPDATA%\tv-guard` sous Windows ; sous Linux / macOS, définissez un chemin absolu dans `[app].data_dir` ; sous Docker : `/data/config.toml`.

### Web API (défaut `http://127.0.0.1:47831`)

Si `web.auth_token` est défini, toutes les routes sauf `/` et `/api/stream.mjpg` exigent `Authorization: Bearer <token>` ; `/api/stream.mjpg` utilise `?token=<token>`.

| Méthode | Point de terminaison | Description |
|---|---|---|
| `GET` | `/` | Page du tableau de bord Web (`assets/dashboard.html`) |
| `GET` | `/api/status` | État système (machine à états, armement, caméra, détecteur, FPS, inférence, santé TV, zone) |
| `GET` | `/api/config` | Configuration d'exécution expurgée |
| `GET` | `/api/events?limit=50` | Tableau JSON des événements récents |
| `GET` | `/api/stream.mjpg` | Flux MJPEG en direct (avec zone et boîtes superposées) |
| `POST` | `/api/arm` / `/api/disarm` | Armer / désarmer (restaure la TV si masquée) |
| `POST` | `/api/parent` / `/api/parent/clear` | Activer (`{"minutes": 30}`) / quitter le mode parent |
| `POST` | `/api/zone` | Enregistrer le polygone de zone dans `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | Tester voix / pause / masquage / reprise |

Documentation complète : [docs/API.md](docs/API.md).

</details>

---

<a id="verification"></a>
## 🧪 Validation et confidentialité

- **Vérifié sur Windows** : 25 tests unitaires validés ; chaîne complète testée sur vraie caméra USB/MSMF (« déclenchement zone → rappel vocal → pause/masquage → retrait et reprise ») ; démarrage masqué, mutex instance unique et nouvel essai après 10 s vérifiés.
- **Non vérifié sur matériel** : Android TV Box ADB, Roku, HTTP Webhook, HDMI-CEC et caméras RTSP nécessitent des tests sur vos appareils.
- **Confidentialité** : les images restent uniquement en mémoire ; aucun enregistrement, capture ni envoi par défaut ; pas de reconnaissance faciale ni d'embeddings ; écoute locale uniquement par défaut.

---

<a id="faq"></a>
## ❓ Questions fréquentes

<details>
<summary><b>Peut-il déterminer s'il s'agit d'un enfant ? Pourquoi ne pas utiliser la reconnaissance faciale ?</b></summary>
Une seule image RGB ne permet pas d'estimer l'âge de manière fiable ; le mode par défaut <code>any_person</code> est donc le plus robuste (<code>child_height</code> / <code>child_ratio</code> sont des heuristiques). La détection corporelle repère aussi les enfants de dos, de profil, accroupis ou tête baissée sans stocker de données faciales.
</details>

<details>
<summary><b>Pourquoi le mode service Windows ne voit-il pas ma caméra USB ?</b></summary>
Les services Windows tournent dans la Session 0, où certaines caméras USB sont inaccessibles entre sessions. Utilisez <code>install-startup</code> pour l'USB et le mode service pour RTSP.
</details>

<details>
<summary><b>macOS / Linux peuvent-ils utiliser directement une caméra USB ?</b></summary>
Pas dans cette version. Les builds macOS/Linux ciblent RTSP/Mock et n'incluent pas MSMF, SAPI ni les services Windows.
</details>

<details>
<summary><b>Que faire si la touche pause ne fonctionne pas sur ma box Android ?</b></summary>
Essayez <code>pause_keycode = 85</code> ou passez au modèle de commande <code>cmd media_session dispatch pause/play</code>.
</details>

<details>
<summary><b>Le modèle peut-il être utilisé commercialement ?</b></summary>
Le code est sous licence MIT ; <code>models/yolov8n.onnx</code> provient d'Ultralytics YOLOv8n sous AGPL-3.0. Vérifiez la licence ou remplacez-le par un modèle compatible avant toute distribution commerciale. Voir <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>.
</details>

---

<a id="docs"></a>
## 📚 Documentation et licence

<details>
<summary><b>Afficher l'index complet de la documentation</b></summary>

| Fichier | Contenu |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | Architecture, détection/distance, calibration de zone, adaptateurs TV, machine à états, confidentialité et reprise |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Placement caméra, ADB, calibration, arrière-plan et liste de vérification |
| [docs/API.md](docs/API.md) | Référence de l'API Web |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Limites de prise en charge Windows / macOS / Linux / Docker et restrictions connues |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Résultats de validation Windows, tests et périmètre non vérifié |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de retour d'expérience |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | Notes de version v0.1.1 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | Licence du modèle YOLOv8n (AGPL-3.0) |

</details>

<a id="community"></a>
## 🤝 Contribution et retours

Signalez vos bugs ou suggestions sur [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose). Veuillez lire le [Guide de retour](docs/FEEDBACK.md) au préalable.

- 📜 [Journal des modifications](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>TV Guard</b> protège la vue de vos enfants, pensez à ajouter une Star !</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Plus de projets open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Retour en haut</a>)</p>
