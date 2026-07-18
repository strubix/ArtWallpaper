//! Pose du fond d'écran : la **seule** partie spécifique à l'OS.
//!
//! Le reste du cœur métier est agnostique ; ici on abstrait la pose derrière le
//! trait [`WallpaperSetter`] et on fournit une implémentation par système via
//! [`default_setter`]. Ajouter/adapter un bureau = toucher un seul fichier.

use crate::error::Result;
use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// Écran(s) cible(s) pour la pose du fond (bonus 5 : multi-écran).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MonitorTarget {
    /// Tous les écrans (comportement par défaut).
    #[default]
    All,
    /// Un écran précis, par index (0-based). Support selon l'OS.
    Index(u32),
}

/// Contrat de pose du fond d'écran.
pub trait WallpaperSetter: Send + Sync {
    /// Applique l'image `image` (chemin absolu) au(x) écran(s) `target`.
    fn set(&self, image: &Path, target: MonitorTarget) -> Result<()>;
}

/// Renvoie l'implémentation adaptée au système courant.
pub fn default_setter() -> Box<dyn WallpaperSetter> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxWallpaper::detect())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacosWallpaper)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsWallpaper)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Box::new(UnsupportedWallpaper)
    }
}

/// Repli pour les plateformes non prises en charge : échoue proprement.
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
struct UnsupportedWallpaper;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
impl WallpaperSetter for UnsupportedWallpaper {
    fn set(&self, _image: &Path, _target: MonitorTarget) -> Result<()> {
        Err(crate::error::AppError::Wallpaper(
            "système d'exploitation non pris en charge".into(),
        ))
    }
}
