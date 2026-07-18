//! Commandes Tauri exposées au frontend.
//!
//! Chaque commande charge/écrit les données depuis le disque via le cœur métier
//! ([`artwallpaper_core`]) ; l'état partagé ne contient que les chemins de l'OS.

use crate::AppState;
use artwallpaper_core::config::{AppConfig, AppPaths};
use artwallpaper_core::engine;
use artwallpaper_core::favorites::FavoritesStore;
use artwallpaper_core::history::{cache_path, HistoryStore};
use artwallpaper_core::model::Artwork;
use artwallpaper_core::{scheduler, wallpaper};
use chrono::{DateTime, Utc};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_notification::NotificationExt;

/// Résultat d'une commande : erreur transmise au frontend sous forme de chaîne.
type CmdResult<T> = Result<T, String>;

fn to_err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Vue enrichie d'une œuvre pour l'interface.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkView {
    /// Métadonnées de l'œuvre.
    artwork: Artwork,
    /// Chemin absolu local si l'image est présente en cache (sinon `null`).
    image_path: Option<String>,
    /// Vraie si l'œuvre est dans les favoris.
    is_favorite: bool,
    /// Date d'affichage, pour l'écran « Découvrir ».
    shown_at: Option<DateTime<Utc>>,
}

/// Assemble une [`ArtworkView`] en résolvant le chemin de cache et l'état favori.
fn build_view(
    paths: &AppPaths,
    artwork: Artwork,
    favorites: &FavoritesStore,
    shown_at: Option<DateTime<Utc>>,
) -> ArtworkView {
    let path = cache_path(&paths.cache_dir, &artwork);
    let image_path = path.exists().then(|| path.to_string_lossy().to_string());
    ArtworkView {
        is_favorite: favorites.contains(&artwork.global_id()),
        artwork,
        image_path,
        shown_at,
    }
}

/// Renvoie la configuration courante.
#[tauri::command]
pub fn get_config(state: State<AppState>) -> CmdResult<AppConfig> {
    AppConfig::load_from(&state.paths.config_file()).map_err(to_err)
}

/// Enregistre la configuration (normalisée), puis met à jour la planification.
#[tauri::command]
pub fn set_config(state: State<AppState>, config: AppConfig) -> CmdResult<()> {
    let config = config.normalized();
    config.save_to(&state.paths.config_file()).map_err(to_err)?;

    // Réaligne la tâche planifiée sur la nouvelle heure.
    if let Ok(exe) = std::env::current_exe() {
        let (h, m) = config.parsed_daily_time();
        let spec = scheduler::ScheduleSpec::daily(h, m, exe);
        if let Err(e) = scheduler::install(&spec) {
            tracing::warn!(error = %e, "planification non mise à jour");
        }
    }
    Ok(())
}

/// Renvoie l'œuvre actuellement affichée (dernière entrée d'historique).
#[tauri::command]
pub fn get_current(state: State<AppState>) -> CmdResult<Option<ArtworkView>> {
    let hist = HistoryStore::load_from(&state.paths.history_file()).map_err(to_err)?;
    let favorites = FavoritesStore::load_from(&state.paths.favorites_file()).map_err(to_err)?;
    Ok(hist
        .recent()
        .into_iter()
        .next()
        .map(|e| build_view(&state.paths, e.artwork, &favorites, Some(e.shown_at))))
}

/// Sélectionne, télécharge et applique une nouvelle œuvre (« Œuvre suivante »).
#[tauri::command]
pub async fn next_artwork(app: AppHandle, state: State<'_, AppState>) -> CmdResult<ArtworkView> {
    // On clone les données possédées avant tout `.await` (pas de `State` traversant l'await).
    let paths = state.paths.clone();
    let config = AppConfig::load_from(&paths.config_file()).map_err(to_err)?;

    let setter = wallpaper::default_setter();
    let outcome = engine::run_daily(&paths, &config, setter.as_ref(), Utc::now())
        .await
        .map_err(to_err)?;

    // Notification système (best-effort, ne bloque jamais).
    let _ = app
        .notification()
        .builder()
        .title(&outcome.notification.title)
        .body(&outcome.notification.body)
        .show();

    let favorites = FavoritesStore::load_from(&paths.favorites_file()).map_err(to_err)?;
    Ok(build_view(
        &paths,
        outcome.artwork,
        &favorites,
        Some(Utc::now()),
    ))
}

/// Liste l'historique (le plus récent d'abord) pour l'écran « Découvrir ».
#[tauri::command]
pub fn list_history(state: State<AppState>) -> CmdResult<Vec<ArtworkView>> {
    let hist = HistoryStore::load_from(&state.paths.history_file()).map_err(to_err)?;
    let favorites = FavoritesStore::load_from(&state.paths.favorites_file()).map_err(to_err)?;
    Ok(hist
        .recent()
        .into_iter()
        .map(|e| build_view(&state.paths, e.artwork, &favorites, Some(e.shown_at)))
        .collect())
}

/// Liste les favoris.
#[tauri::command]
pub fn list_favorites(state: State<AppState>) -> CmdResult<Vec<ArtworkView>> {
    let favorites = FavoritesStore::load_from(&state.paths.favorites_file()).map_err(to_err)?;
    Ok(favorites
        .items()
        .iter()
        .cloned()
        .map(|a| build_view(&state.paths, a, &favorites, None))
        .collect())
}

/// Bascule l'état favori d'une œuvre. Renvoie `true` si elle est désormais favorite.
#[tauri::command]
pub fn toggle_favorite(state: State<AppState>, artwork: Artwork) -> CmdResult<bool> {
    let mut favorites = FavoritesStore::load_from(&state.paths.favorites_file()).map_err(to_err)?;
    let now_favorite = favorites.toggle(&artwork);
    favorites
        .save_to(&state.paths.favorites_file())
        .map_err(to_err)?;
    Ok(now_favorite)
}

/// Installe/rafraîchit la tâche quotidienne du système.
#[tauri::command]
pub fn install_scheduler(state: State<AppState>) -> CmdResult<()> {
    let config = AppConfig::load_from(&state.paths.config_file()).map_err(to_err)?;
    let (h, m) = config.parsed_daily_time();
    let exe = std::env::current_exe().map_err(to_err)?;
    scheduler::install(&scheduler::ScheduleSpec::daily(h, m, exe)).map_err(to_err)
}

/// Supprime la tâche quotidienne du système.
#[tauri::command]
pub fn uninstall_scheduler() -> CmdResult<()> {
    scheduler::uninstall().map_err(to_err)
}
