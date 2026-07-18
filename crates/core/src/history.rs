//! Historique des œuvres affichées : diversité (anti-répétition) et écran « Découvrir ».

use crate::error::{AppError, Result};
use crate::model::Artwork;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Une entrée d'historique : l'œuvre affichée et sa date d'affichage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Clé globale (`"met:436535"`) pour les recherches rapides.
    pub global_id: String,
    /// Œuvre affichée (métadonnées complètes pour l'écran « Découvrir »).
    pub artwork: Artwork,
    /// Instant d'affichage (UTC).
    pub shown_at: DateTime<Utc>,
    /// Nom du fichier image dans le cache, s'il est encore présent.
    pub image_file: Option<String>,
}

/// Magasin d'historique persistant (fichier JSON).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryStore {
    entries: Vec<HistoryEntry>,
}

impl HistoryStore {
    /// Charge l'historique depuis `path`, ou un magasin vide s'il n'existe pas.
    pub fn load_from(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(AppError::io(path, e)),
        }
    }

    /// Sauvegarde l'historique en JSON indenté (crée les dossiers parents).
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?).map_err(|e| AppError::io(path, e))
    }

    /// `true` si l'œuvre a été affichée il y a moins de `within_days` jours.
    ///
    /// C'est le cœur de la règle « ne jamais réafficher avant un an ».
    pub fn was_recently_shown(
        &self,
        global_id: &str,
        within_days: i64,
        now: DateTime<Utc>,
    ) -> bool {
        if within_days <= 0 {
            return false;
        }
        let cutoff = now - Duration::days(within_days);
        self.entries
            .iter()
            .any(|e| e.global_id == global_id && e.shown_at >= cutoff)
    }

    /// Enregistre une œuvre comme affichée à l'instant `now`.
    pub fn record(&mut self, artwork: &Artwork, image_file: Option<String>, now: DateTime<Utc>) {
        self.entries.push(HistoryEntry {
            global_id: artwork.global_id(),
            artwork: artwork.clone(),
            shown_at: now,
            image_file,
        });
    }

    /// Purge les entrées plus vieilles que `keep_days` (évite un fichier sans fin).
    ///
    /// On conserve toujours une marge : l'anti-répétition a besoin de l'historique
    /// récent, donc `keep_days` doit être ≥ `no_repeat_days`.
    pub fn prune_older_than(&mut self, keep_days: i64, now: DateTime<Utc>) {
        if keep_days <= 0 {
            return;
        }
        let cutoff = now - Duration::days(keep_days);
        self.entries.retain(|e| e.shown_at >= cutoff);
    }

    /// Entrées les plus récentes d'abord (pour l'écran « Découvrir »).
    pub fn recent(&self) -> Vec<HistoryEntry> {
        let mut items = self.entries.clone();
        items.sort_by_key(|e| std::cmp::Reverse(e.shown_at));
        items
    }

    /// Date d'affichage la plus récente, s'il en existe une.
    pub fn last_shown_at(&self) -> Option<DateTime<Utc>> {
        self.entries.iter().map(|e| e.shown_at).max()
    }

    /// Nombre d'entrées.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Construit le chemin de fichier cache d'une œuvre à partir de sa clé globale.
///
/// La clé (`"met:436535"`) est assainie pour un nom de fichier valide.
pub fn cache_file_name(artwork: &Artwork) -> String {
    let safe: String = artwork
        .global_id()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("{safe}.jpg")
}

/// Chemin complet du fichier cache d'une œuvre dans `cache_dir`.
pub fn cache_path(cache_dir: &Path, artwork: &Artwork) -> PathBuf {
    cache_dir.join(cache_file_name(artwork))
}
