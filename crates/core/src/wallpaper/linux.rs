//! Pose du fond d'écran sous Linux.
//!
//! Le bureau Linux est fragmenté : on détecte l'environnement et on utilise
//! l'outil idoine (gsettings, plasma, xfconf, swaymsg), avec repli sur `feh`.

use super::{MonitorTarget, WallpaperSetter};
use crate::error::{AppError, Result};
use std::path::Path;
use std::process::Command;

/// Environnement de bureau détecté.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Desktop {
    Gnome,
    Kde,
    Xfce,
    Sway,
    /// Inconnu : on tentera `feh`.
    Unknown,
}

/// Implémentation Linux, paramétrée par le bureau détecté.
pub struct LinuxWallpaper {
    desktop: Desktop,
}

impl LinuxWallpaper {
    /// Détecte le bureau via les variables d'environnement standard.
    pub fn detect() -> Self {
        let hint = std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .unwrap_or_default()
            .to_ascii_lowercase();

        let desktop =
            if hint.contains("gnome") || hint.contains("unity") || hint.contains("cinnamon") {
                Desktop::Gnome
            } else if hint.contains("kde") || hint.contains("plasma") {
                Desktop::Kde
            } else if hint.contains("xfce") {
                Desktop::Xfce
            } else if hint.contains("sway") || std::env::var("SWAYSOCK").is_ok() {
                Desktop::Sway
            } else {
                Desktop::Unknown
            };

        Self { desktop }
    }
}

impl WallpaperSetter for LinuxWallpaper {
    fn set(&self, image: &Path, _target: MonitorTarget) -> Result<()> {
        let path = image
            .to_str()
            .ok_or_else(|| AppError::Wallpaper("chemin d'image non-UTF8".into()))?;

        match self.desktop {
            Desktop::Gnome => set_gnome(path),
            Desktop::Kde => set_kde(path),
            Desktop::Xfce => set_xfce(path),
            Desktop::Sway => set_sway(path),
            Desktop::Unknown => set_feh(path),
        }
    }
}

fn set_gnome(path: &str) -> Result<()> {
    let uri = file_uri(path);
    // Mode clair et mode sombre (bonus 6 : cohérent avec le thème système).
    for key in ["picture-uri", "picture-uri-dark"] {
        run(
            "gsettings",
            &["set", "org.gnome.desktop.background", key, &uri],
        )?;
    }
    run(
        "gsettings",
        &[
            "set",
            "org.gnome.desktop.background",
            "picture-options",
            "zoom",
        ],
    )
}

fn set_kde(path: &str) -> Result<()> {
    // Outil dédié fourni par Plasma 5.18+.
    run("plasma-apply-wallpaperimage", &[path])
}

fn set_xfce(path: &str) -> Result<()> {
    // Applique à la première propriété d'image de fond connue.
    run(
        "xfconf-query",
        &[
            "-c",
            "xfce4-desktop",
            "-p",
            "/backdrop/screen0/monitor0/workspace0/last-image",
            "-s",
            path,
        ],
    )
}

fn set_sway(path: &str) -> Result<()> {
    // '*' = toutes les sorties ; 'fill' = remplissage.
    run("swaymsg", &["output", "*", "bg", path, "fill"])
}

fn set_feh(path: &str) -> Result<()> {
    run("feh", &["--bg-fill", path])
}

/// Exécute une commande et transforme un échec en [`AppError::Wallpaper`].
fn run(program: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| AppError::Wallpaper(format!("impossible de lancer « {program} » : {e}")))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(AppError::Wallpaper(format!(
            "« {program} » a échoué : {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

/// Construit une URI `file://` en encodant a minima les espaces.
fn file_uri(path: &str) -> String {
    format!("file://{}", path.replace(' ', "%20"))
}
