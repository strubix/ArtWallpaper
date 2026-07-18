//! Moteur quotidien : enchaîne sélection → pose du fond → notification → purge.
//!
//! C'est le point d'entrée appelé aussi bien par l'UI (bouton « Œuvre suivante »,
//! rattrapage au démarrage) que par le mode headless (`--daily`).

use crate::cache::{self, PruneStats};
use crate::config::{AppConfig, AppPaths};
use crate::error::Result;
use crate::history::HistoryStore;
use crate::model::Artwork;
use crate::museums::{self, MuseumProvider};
use crate::selection::{self, HttpImageFetcher};
use crate::wallpaper::{MonitorTarget, WallpaperSetter};
use chrono::{DateTime, Utc};
use std::path::PathBuf;
use std::sync::Arc;

/// Contenu prêt à afficher dans une notification système.
#[derive(Debug, Clone)]
pub struct NotificationPayload {
    /// Titre fixe demandé : « Nouvelle œuvre du jour ».
    pub title: String,
    /// Corps : titre de l'œuvre + « Artiste — Année ».
    pub body: String,
    /// Chemin de l'image (miniature de la notification).
    pub image_path: PathBuf,
}

/// Bilan d'un cycle quotidien réussi.
#[derive(Debug, Clone)]
pub struct DailyOutcome {
    /// Œuvre appliquée.
    pub artwork: Artwork,
    /// Fichier image dans le cache.
    pub image_path: PathBuf,
    /// Notification à afficher.
    pub notification: NotificationPayload,
    /// Bilan de la purge de cache.
    pub prune: PruneStats,
}

/// Marge de rétention de l'historique au-delà de la fenêtre anti-répétition
/// (garantit un écran « Découvrir » fourni même si l'anti-répétition est court).
const MIN_HISTORY_DAYS: i64 = 730;

/// Exécute un cycle complet à l'instant `now`.
///
/// `setter` est injecté pour rester testable et découplé de l'OS.
pub async fn run_daily(
    paths: &AppPaths,
    config: &AppConfig,
    setter: &dyn WallpaperSetter,
    now: DateTime<Utc>,
) -> Result<DailyOutcome> {
    paths.ensure_dirs()?;

    let client = museums::http_client();
    let providers: Vec<Arc<dyn MuseumProvider>> = museums::build_providers(config, client.clone());
    let fetcher = HttpImageFetcher { client };

    let mut hist = HistoryStore::load_from(&paths.history_file())?;

    // 1. Sélection + téléchargement de l'œuvre du jour.
    let selected =
        selection::select(&providers, &fetcher, &hist, config, &paths.cache_dir, now).await?;

    // 2. Application comme fond d'écran (tous les écrans par défaut).
    setter.set(&selected.path, MonitorTarget::All)?;

    // 3. Historique : on enregistre puis on borne sa croissance.
    let image_file = selected
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string);
    hist.record(&selected.artwork, image_file, now);
    hist.prune_older_than(config.no_repeat_days.max(MIN_HISTORY_DAYS), now);
    hist.save_to(&paths.history_file())?;

    // 4. Purge du cache d'images (garde N + plafond Mo + fichiers temporaires).
    let prune = cache::prune(
        &paths.cache_dir,
        config.keep_images,
        config.cache_max_mb.saturating_mul(1024 * 1024),
    )?;

    // 5. Construction de la notification.
    let notification = NotificationPayload {
        title: "Nouvelle œuvre du jour".to_string(),
        body: format!(
            "{}\n{}",
            selected.artwork.title,
            selected.artwork.subtitle()
        ),
        image_path: selected.path.clone(),
    };

    Ok(DailyOutcome {
        artwork: selected.artwork,
        image_path: selected.path,
        notification,
        prune,
    })
}

/// Indique si un cycle a déjà eu lieu à la date (locale) de `now`.
///
/// Utilisé par le rattrapage : au lancement, si le job du jour n'a pas tourné,
/// l'UI peut l'exécuter.
pub fn already_ran_on(paths: &AppPaths, now: DateTime<Utc>) -> bool {
    HistoryStore::load_from(&paths.history_file())
        .ok()
        .and_then(|h| h.last_shown_at())
        .is_some_and(|last| last.date_naive() == now.date_naive())
}
