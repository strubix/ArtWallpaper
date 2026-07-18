//! Sélection d'une œuvre : combine musées, anti-répétition et filtre qualité.
//!
//! Le téléchargement est abstrait derrière [`ImageFetcher`] afin de tester la
//! logique de sélection sans réseau ni fichiers réels.

use crate::config::AppConfig;
use crate::download::{download_to_file, read_image_info};
use crate::error::{AppError, Result};
use crate::history::{self, HistoryStore};
use crate::model::{Artwork, ImageInfo};
use crate::museums::MuseumProvider;
use crate::quality;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rand::Rng;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Récupère une image vers un fichier et renvoie ses dimensions réelles.
#[async_trait]
pub trait ImageFetcher: Send + Sync {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<ImageInfo>;
}

/// Implémentation réelle : téléchargement HTTP puis lecture de l'en-tête image.
pub struct HttpImageFetcher {
    pub client: reqwest::Client,
}

#[async_trait]
impl ImageFetcher for HttpImageFetcher {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<ImageInfo> {
        download_to_file(&self.client, url, dest).await?;
        read_image_info(dest)
    }
}

/// Résultat d'une sélection réussie : l'œuvre, son fichier local, ses dimensions.
#[derive(Debug, Clone)]
pub struct SelectedArtwork {
    pub artwork: Artwork,
    pub path: PathBuf,
    pub info: ImageInfo,
}

/// Sélectionne une œuvre convenable et télécharge son image dans `cache_dir`.
///
/// Boucle bornée par `config.max_selection_attempts`. À chaque essai :
/// 1. tire un musée activé (aléatoire) ;
/// 2. demande une œuvre aléatoire du domaine public ;
/// 3. écarte celles vues récemment (diversité) ;
/// 4. pré-filtre sur les dimensions connues (évite un téléchargement inutile) ;
/// 5. télécharge, puis valide la résolution réelle.
///
/// Renvoie [`AppError::NoSuitableArtwork`] si aucun essai n'aboutit.
pub async fn select(
    providers: &[Arc<dyn MuseumProvider>],
    fetcher: &dyn ImageFetcher,
    history: &HistoryStore,
    config: &AppConfig,
    cache_dir: &Path,
    now: DateTime<Utc>,
) -> Result<SelectedArtwork> {
    if providers.is_empty() {
        return Err(AppError::NoMuseumEnabled);
    }

    for _ in 0..config.max_selection_attempts {
        // rng confiné à ce bloc : ThreadRng n'est pas `Send`, ne doit pas
        // franchir un `.await`.
        let provider = {
            let idx = rand::thread_rng().gen_range(0..providers.len());
            providers[idx].clone()
        };

        let artwork = match provider.random_artwork().await {
            Ok(a) => a,
            Err(e) => {
                tracing::debug!(museum = %provider.id(), error = %e, "musée injoignable, essai suivant");
                continue;
            }
        };

        // Diversité : jamais deux fois la même œuvre dans la fenêtre configurée.
        if history.was_recently_shown(&artwork.global_id(), config.no_repeat_days, now) {
            continue;
        }

        // Pré-filtre sur dimensions connues (Met ne les fournit pas => None).
        if let Some(info) = artwork.image_info {
            if !quality::is_acceptable(info, config) {
                continue;
            }
        }

        let dest = history::cache_path(cache_dir, &artwork);
        let info = match fetcher.fetch(&artwork.image_url, &dest).await {
            Ok(i) => i,
            Err(e) => {
                tracing::debug!(error = %e, "échec de téléchargement, essai suivant");
                continue;
            }
        };

        match quality::evaluate(info, config) {
            v if v.is_accepted() => {
                return Ok(SelectedArtwork {
                    artwork,
                    path: dest,
                    info,
                })
            }
            _ => {
                // Image de trop faible qualité : on la retire du cache.
                let _ = std::fs::remove_file(&dest);
                continue;
            }
        }
    }

    Err(AppError::NoSuitableArtwork {
        museum: "musées activés".to_string(),
        attempts: config.max_selection_attempts,
    })
}
