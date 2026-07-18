<div align="center">

<img src="src-tauri/icons/128x128.png" alt="ArtWallpaper" width="96" />

# ArtWallpaper

**Une œuvre d'art en haute définition en fond d'écran, chaque jour — automatiquement.**

À la manière de *Google Arts & Culture*, ArtWallpaper choisit chaque jour une œuvre du domaine public
issue des grands musées, la télécharge en HD, l'applique comme fond d'écran et vous en présente le titre,
l'artiste, l'année et le musée. Léger, autonome, cross-platform.

[![CI](https://github.com/strubix/ArtWallpaper/actions/workflows/ci.yml/badge.svg)](https://github.com/strubix/ArtWallpaper/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-informational.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/plateformes-Windows%20·%20macOS%20·%20Linux-blueviolet)
![Rust](https://img.shields.io/badge/Rust-Tauri%202-orange)

</div>

---

## ⬇️ Téléchargement

Récupérez l'installeur de votre système sur la **[page des Releases](https://github.com/strubix/ArtWallpaper/releases/latest)** :

| Système | Fichier |
|---|---|
| **Windows 10/11** | `.msi` ou `.exe` |
| **macOS** (Apple Silicon & Intel) | `.dmg` |
| **Linux** | `.AppImage` ou `.deb` |

> Aucune installation de runtime n'est nécessaire : l'application est un binaire natif autonome.

---

## ✨ Fonctionnalités

- 🖼️ **Œuvre du jour** en HD (Full HD minimum, 4K privilégiée), toujours en **paysage**.
- 🏛️ **Plusieurs musées** via API officielles : Metropolitan Museum, Art Institute of Chicago, Cleveland Museum
  (Rijksmuseum & Harvard prêts, activables par clé API). Architecture **facilement extensible**.
- 🔔 **Notification** à chaque changement : titre, artiste, année, musée, avec miniature.
- 🧹 **Gestion automatique du stockage** : conserve les *N* dernières images, respecte un **plafond de cache** (Mo),
  purge les temporaires. Jamais de saturation du disque.
- 🔀 **Diversité** : historique des œuvres, **aucune reprise avant un an**, tirage pseudo-aléatoire.
- 🖥️ **Multi-écran** (Windows), **mode sombre**, **favoris**, écran **Découvrir** (revoir les œuvres passées).
- 🪶 **Ultra-léger et inactif au repos** : le changement quotidien est un **job headless** déclenché par le
  planificateur du système — **aucun processus résident**, 0 % de CPU en veille.

---

## ⚙️ Fonctionnement

ArtWallpaper se compose de deux exécutables issus du même code :

1. **L'application** (`artwallpaper`) — l'interface graphique (Tauri) pour piloter, configurer et parcourir.
2. **Le job quotidien** (`artwallpaper --daily`) — headless : il sélectionne l'œuvre, l'applique, notifie, purge, puis **se termine**.

Depuis les **Paramètres**, le bouton *« Installer la tâche quotidienne »* enregistre ce job auprès du planificateur natif :

| OS | Mécanisme |
|---|---|
| Windows | Planificateur de tâches (`schtasks`) |
| macOS | `launchd` (agent utilisateur) |
| Linux | timer utilisateur `systemd` |

C'est ce découplage qui garantit la légèreté : rien ne tourne en fond, l'OS réveille le job à l'heure voulue.

---

## 🏗️ Architecture

Workspace Cargo découpé pour respecter les principes **SOLID** et **isoler le code spécifique à l'OS** :

```
ArtWallpaper/
├─ crates/core/     # Cœur métier PORTABLE : musées, qualité, cache, diversité, moteur.
│                   #   Testable partout (aucune dépendance OS/UI). 35 tests unitaires.
├─ crates/cli/      # Binaire headless « artwallpaper-daily » (le job planifié).
├─ src-tauri/       # Application de bureau (Tauri 2) : commandes + interface.
└─ ui/              # Frontend (bun · Vite · TypeScript) — 4 pages, mode sombre.
```

- **Extensibilité** : ajouter un musée = implémenter le trait `MuseumProvider` (1 fichier) et l'enregistrer.
- **Testabilité** : le téléchargement et la pose du fond sont abstraits derrière des traits ; la sélection
  se teste sans réseau ni disque, les musées avec un serveur HTTP simulé (`wiremock`).
- **Une seule zone OS-spécifique** : `core::wallpaper` (pose du fond) et `core::scheduler` (planification),
  compilés par `#[cfg]` selon la cible.

---

## 🛠️ Compilation depuis les sources

### Prérequis

- [Rust](https://rustup.rs) stable et [bun](https://bun.sh)
- **Linux uniquement** : `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev`
- **Windows / macOS** : rien de plus (WebView2 / WebKit sont fournis par le système)

### Développement

```bash
# Interface + rechargement à chaud
cargo tauri dev      # (installe la CLI Tauri : cargo install tauri-cli --version '^2')

# ou séparément
cd ui && bun install && bun run dev
```

### Build de production

```bash
cargo tauri build    # génère l'installeur natif dans src-tauri/target/release/bundle/
```

### Tester le cœur métier

```bash
cargo test  -p artwallpaper-core     # 35 tests
cargo clippy -p artwallpaper-core -p artwallpaper-daily --all-targets -- -D warnings
```

### Lancer le job quotidien manuellement

```bash
cargo run -p artwallpaper-daily      # applique tout de suite l'œuvre du jour
```

---

## 🔧 Configuration

Éditable depuis l'interface (**Paramètres**) ou directement dans `config.json` :

| Emplacement | Chemin |
|---|---|
| Linux | `~/.config/ArtWallpaper/config.json` |
| macOS | `~/Library/Application Support/dev.strubix.ArtWallpaper/config.json` |
| Windows | `%APPDATA%\strubix\ArtWallpaper\config\config.json` |

| Clé | Défaut | Rôle |
|---|---|---|
| `dailyTime` | `"08:00"` | Heure du changement quotidien |
| `keepImages` | `10` | Nombre d'images conservées |
| `cacheMaxMb` | `500` | Plafond du cache (Mo) |
| `quality` | `"fullhd"` | `fullhd` ou `uhd4k` |
| `landscapeOnly` | `true` | N'accepter que le paysage |
| `noRepeatDays` | `365` | Ne pas réafficher avant N jours |
| `enabledMuseums` | `["met","aic","cleveland"]` | Musées actifs |
| `launchAtStartup` | `false` | Lancer au démarrage |

---

## 🗺️ Feuille de route

- [x] Met, Art Institute of Chicago, Cleveland (sans clé)
- [x] Gestion du cache, diversité, planification, multi-écran (Windows), favoris, mode sombre, Découvrir
- [ ] Rijksmuseum & Harvard (clés API)
- [ ] Filtres par style (Renaissance, Impressionnisme, Ukiyo-e…)
- [ ] Mode « Aujourd'hui dans l'histoire »
- [ ] Miniature enrichie dans la notification

---

## 📜 Licence

[MIT](LICENSE) © strubix

Les œuvres proviennent des programmes *Open Access* des musées cités et relèvent du **domaine public**.
