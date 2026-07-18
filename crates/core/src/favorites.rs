//! Système de favoris (bonus 4) : magasin JSON simple d'œuvres épinglées.

use crate::error::{AppError, Result};
use crate::model::Artwork;
use std::path::Path;

/// Magasin de favoris persistant (fichier JSON).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FavoritesStore {
    items: Vec<Artwork>,
}

impl FavoritesStore {
    /// Charge les favoris depuis `path`, ou un magasin vide s'il n'existe pas.
    pub fn load_from(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(AppError::io(path, e)),
        }
    }

    /// Sauvegarde les favoris en JSON indenté (crée les dossiers parents).
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?).map_err(|e| AppError::io(path, e))
    }

    /// `true` si l'œuvre est déjà dans les favoris.
    pub fn contains(&self, global_id: &str) -> bool {
        self.items.iter().any(|a| a.global_id() == global_id)
    }

    /// Ajoute une œuvre si elle n'y est pas déjà.
    pub fn add(&mut self, artwork: &Artwork) {
        if !self.contains(&artwork.global_id()) {
            self.items.push(artwork.clone());
        }
    }

    /// Retire une œuvre par sa clé globale. Renvoie `true` si retirée.
    pub fn remove(&mut self, global_id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|a| a.global_id() != global_id);
        self.items.len() != before
    }

    /// Bascule l'état favori d'une œuvre. Renvoie `true` si elle est désormais favorite.
    pub fn toggle(&mut self, artwork: &Artwork) -> bool {
        if self.remove(&artwork.global_id()) {
            false
        } else {
            self.items.push(artwork.clone());
            true
        }
    }

    /// Liste des œuvres favorites.
    pub fn items(&self) -> &[Artwork] {
        &self.items
    }
}
