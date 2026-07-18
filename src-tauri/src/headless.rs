//! Mode headless (`--daily`) : exécute un cycle quotidien puis quitte le processus.
//!
//! Invoqué par la tâche planifiée. Aucune fenêtre n'est créée ; la notification
//! passe par `notify-rust` (indépendant de l'interface).

use artwallpaper_core::config::{AppConfig, AppPaths};
use artwallpaper_core::engine::{self, NotificationPayload};
use artwallpaper_core::wallpaper;
use chrono::Utc;

/// Exécute le cycle quotidien et termine le processus avec un code de sortie.
pub fn run_daily_and_exit() -> ! {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime tokio");

    let code = match runtime.block_on(daily()) {
        Ok(()) => 0,
        Err(e) => {
            tracing::error!(error = %e, "échec du cycle quotidien");
            1
        }
    };
    std::process::exit(code);
}

async fn daily() -> artwallpaper_core::Result<()> {
    let paths = AppPaths::resolve()?;
    let config = AppConfig::load_from(&paths.config_file())?;
    let setter = wallpaper::default_setter();

    let outcome = engine::run_daily(&paths, &config, setter.as_ref(), Utc::now()).await?;
    show_notification(&outcome.notification);

    tracing::info!(
        titre = %outcome.artwork.title,
        musee = %outcome.artwork.museum,
        "fond d'écran appliqué"
    );
    Ok(())
}

/// Affiche une notification système (best-effort).
fn show_notification(payload: &NotificationPayload) {
    let mut notification = notify_rust::Notification::new();
    notification
        .summary(&payload.title)
        .body(&payload.body)
        .appname("ArtWallpaper");
    if let Some(path) = payload.image_path.to_str() {
        notification.image_path(path);
    }
    if let Err(e) = notification.show() {
        tracing::warn!(error = %e, "notification non affichée");
    }
}
