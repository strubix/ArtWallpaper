// Masque la console sous Windows en build release (app graphique).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod headless;

use artwallpaper_core::config::{AppConfig, AppPaths};
use tauri::Manager;
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// État partagé injecté dans les commandes Tauri.
pub struct AppState {
    pub paths: AppPaths,
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    // Mode headless déclenché par le planificateur de l'OS : on applique
    // l'œuvre du jour puis on quitte, sans jamais ouvrir de fenêtre.
    if std::env::args().skip(1).any(|a| a == "--daily") {
        headless::run_daily_and_exit();
        return;
    }

    run_gui();
}

/// Démarre l'interface graphique.
fn run_gui() {
    let paths = AppPaths::resolve().expect("résolution des chemins de l'OS");
    paths.ensure_dirs().ok();
    let cache_dir = paths.cache_dir.clone();
    let config_file = paths.config_file();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(AppState { paths })
        .setup(move |app| {
            // Autorise le protocole `asset://` à lire le cache (aperçus d'images).
            app.asset_protocol_scope()
                .allow_directory(&cache_dir, true)?;

            // Synchronise le lancement au démarrage avec la configuration.
            let cfg = AppConfig::load_from(&config_file).unwrap_or_default();
            let autolaunch = app.autolaunch();
            let _ = if cfg.launch_at_startup {
                autolaunch.enable()
            } else {
                autolaunch.disable()
            };

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::set_config,
            commands::get_current,
            commands::next_artwork,
            commands::list_history,
            commands::list_favorites,
            commands::toggle_favorite,
            commands::install_scheduler,
            commands::uninstall_scheduler,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au démarrage d'ArtWallpaper");
}
