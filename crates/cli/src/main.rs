//! `artwallpaper-daily` — exécute un cycle quotidien puis se termine.
//!
//! C'est le binaire léger (sans interface, sans webkit) déclenché par le
//! planificateur du système. Il n'y a aucun processus résident : le programme
//! applique l'œuvre du jour, affiche une notification et rend la main.

use artwallpaper_core::config::{AppConfig, AppPaths};
use artwallpaper_core::engine::{self, NotificationPayload};
use artwallpaper_core::wallpaper;
use chrono::Utc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let paths = AppPaths::resolve()?;
    let config = AppConfig::load_from(&paths.config_file())?;
    let setter = wallpaper::default_setter();

    tracing::info!("démarrage du cycle quotidien ArtWallpaper");
    let outcome = engine::run_daily(&paths, &config, setter.as_ref(), Utc::now()).await?;

    show_notification(&outcome.notification);

    tracing::info!(
        titre = %outcome.artwork.title,
        artiste = %outcome.artwork.artist,
        musee = %outcome.artwork.museum,
        supprimes = outcome.prune.deleted_files,
        "fond d'écran appliqué"
    );
    println!(
        "{} — {} ({})",
        outcome.artwork.title,
        outcome.artwork.subtitle(),
        outcome.artwork.museum
    );

    Ok(())
}

/// Affiche une notification système (multi-plateforme via `notify-rust`).
fn show_notification(payload: &NotificationPayload) {
    let mut notification = notify_rust::Notification::new();
    notification
        .summary(&payload.title)
        .body(&payload.body)
        .appname("ArtWallpaper");

    // Miniature : l'image du jour, lorsqu'elle est accessible.
    if let Some(path) = payload.image_path.to_str() {
        notification.image_path(path);
    }

    if let Err(e) = notification.show() {
        // Une notification indisponible ne doit jamais faire échouer le cycle.
        tracing::warn!(error = %e, "notification non affichée");
    }
}
