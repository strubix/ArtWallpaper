//! Configuration applicative : valeurs par défaut, (dé)sérialisation JSON,
//! chargement et sauvegarde depuis le dossier de configuration de l'utilisateur.

use crate::error::{AppError, Result};
use crate::model::{ArtStyle, MuseumId};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Profil de qualité d'image souhaité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum QualityProfile {
    /// Minimum Full HD (1920×1080).
    #[default]
    FullHd,
    /// Idéalement 4K (3840×2160).
    Uhd4k,
}

impl QualityProfile {
    /// Résolution minimale exigée `(largeur, hauteur)`.
    pub fn min_resolution(self) -> (u32, u32) {
        match self {
            QualityProfile::FullHd => (1920, 1080),
            QualityProfile::Uhd4k => (3840, 2160),
        }
    }
}

/// Clés API optionnelles pour les musées qui en exigent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiKeys {
    pub rijksmuseum: Option<String>,
    pub harvard: Option<String>,
}

/// Configuration complète de l'application, sérialisée en JSON.
///
/// Tous les champs ont une valeur par défaut (voir [`Default`]) : un fichier
/// partiel ou absent reste valide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    /// Heure de changement quotidien au format 24 h « HH:MM » (défaut : 08:00).
    pub daily_time: String,
    /// Nombre d'images conservées dans le cache (défaut : 10).
    pub keep_images: usize,
    /// Taille maximale du cache en mégaoctets (défaut : 500).
    pub cache_max_mb: u64,
    /// Profil de qualité minimal exigé.
    pub quality: QualityProfile,
    /// N'accepter que les images en orientation paysage (défaut : true).
    pub landscape_only: bool,
    /// Ne jamais réafficher une œuvre vue depuis moins de N jours (défaut : 365).
    pub no_repeat_days: i64,
    /// Musées activés pour la sélection.
    pub enabled_museums: Vec<MuseumId>,
    /// Styles artistiques à privilégier (vide = tous).
    pub styles: Vec<ArtStyle>,
    /// Lancer l'application au démarrage de la session.
    pub launch_at_startup: bool,
    /// Clés API optionnelles.
    pub api_keys: ApiKeys,
    /// Nombre maximal de tentatives de sélection avant abandon.
    pub max_selection_attempts: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            daily_time: "08:00".to_string(),
            keep_images: 10,
            cache_max_mb: 500,
            quality: QualityProfile::default(),
            landscape_only: true,
            no_repeat_days: 365,
            enabled_museums: vec![MuseumId::Met, MuseumId::Aic, MuseumId::Cleveland],
            styles: Vec::new(),
            launch_at_startup: false,
            api_keys: ApiKeys::default(),
            max_selection_attempts: 12,
        }
    }
}

impl AppConfig {
    /// Analyse [`Self::daily_time`] en `(heure, minute)`. Retombe sur 08:00 si invalide.
    pub fn parsed_daily_time(&self) -> (u32, u32) {
        parse_hh_mm(&self.daily_time).unwrap_or((8, 0))
    }

    /// Valide et normalise les champs après un chargement ou une édition UI.
    ///
    /// Corrige silencieusement les valeurs aberrantes plutôt que d'échouer,
    /// afin qu'un fichier édité à la main ne bloque jamais l'application.
    pub fn normalized(mut self) -> Self {
        if parse_hh_mm(&self.daily_time).is_none() {
            self.daily_time = "08:00".to_string();
        }
        self.keep_images = self.keep_images.clamp(1, 1000);
        self.cache_max_mb = self.cache_max_mb.max(50);
        self.no_repeat_days = self.no_repeat_days.clamp(0, 3650);
        self.max_selection_attempts = self.max_selection_attempts.clamp(1, 100);
        if self.enabled_museums.is_empty() {
            self.enabled_museums = vec![MuseumId::Met, MuseumId::Aic, MuseumId::Cleveland];
        }
        self
    }

    /// Charge la configuration depuis `path`, ou renvoie les valeurs par défaut
    /// si le fichier n'existe pas.
    pub fn load_from(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let cfg: AppConfig = serde_json::from_str(&text)?;
                Ok(cfg.normalized())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(AppConfig::default()),
            Err(e) => Err(AppError::io(path, e)),
        }
    }

    /// Écrit la configuration en JSON indenté dans `path` (crée les dossiers parents).
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
        }
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(path, text).map_err(|e| AppError::io(path, e))
    }
}

/// Emplacements standard des données de l'application, dérivés de l'OS.
#[derive(Debug, Clone)]
pub struct AppPaths {
    /// Dossier de configuration (contient `config.json`).
    pub config_dir: PathBuf,
    /// Dossier de données (historique, favoris).
    pub data_dir: PathBuf,
    /// Dossier de cache des images téléchargées.
    pub cache_dir: PathBuf,
}

impl AppPaths {
    /// Résout les chemins via [`directories::ProjectDirs`]
    /// (`~/.config/ArtWallpaper`, `~/.local/share/…`, `~/.cache/…` sous Linux).
    pub fn resolve() -> Result<Self> {
        let dirs = ProjectDirs::from("dev", "strubix", "ArtWallpaper")
            .ok_or_else(|| AppError::other("impossible de résoudre les dossiers de l'OS"))?;
        Ok(Self {
            config_dir: dirs.config_dir().to_path_buf(),
            data_dir: dirs.data_dir().to_path_buf(),
            cache_dir: dirs.cache_dir().to_path_buf(),
        })
    }

    /// Chemin du fichier de configuration.
    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.json")
    }

    /// Chemin du fichier d'historique.
    pub fn history_file(&self) -> PathBuf {
        self.data_dir.join("history.json")
    }

    /// Chemin du fichier des favoris.
    pub fn favorites_file(&self) -> PathBuf {
        self.data_dir.join("favorites.json")
    }

    /// Crée tous les dossiers nécessaires s'ils n'existent pas encore.
    pub fn ensure_dirs(&self) -> Result<()> {
        for dir in [&self.config_dir, &self.data_dir, &self.cache_dir] {
            std::fs::create_dir_all(dir).map_err(|e| AppError::io(dir, e))?;
        }
        Ok(())
    }
}

/// Analyse une chaîne « HH:MM » en `(heure, minute)` valides.
fn parse_hh_mm(s: &str) -> Option<(u32, u32)> {
    let (h, m) = s.split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}
