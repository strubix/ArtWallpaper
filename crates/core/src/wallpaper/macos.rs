//! Pose du fond d'écran sous macOS, via `osascript` (AppleScript).

use super::{MonitorTarget, WallpaperSetter};
use crate::error::{AppError, Result};
use std::path::Path;
use std::process::Command;

/// Implémentation macOS.
pub struct MacosWallpaper;

impl WallpaperSetter for MacosWallpaper {
    fn set(&self, image: &Path, target: MonitorTarget) -> Result<()> {
        let path = image
            .to_str()
            .ok_or_else(|| AppError::Wallpaper("chemin d'image non-UTF8".into()))?;

        // `every desktop` couvre tous les écrans ; un index cible un seul bureau.
        let selector = match target {
            MonitorTarget::All => "every desktop".to_string(),
            // AppleScript indexe les bureaux à partir de 1.
            MonitorTarget::Index(i) => format!("desktop {}", i + 1),
        };
        let script = format!(
            r#"tell application "System Events" to set picture of {selector} to POSIX file "{path}""#
        );

        let output = Command::new("osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| AppError::Wallpaper(format!("impossible de lancer osascript : {e}")))?;

        if output.status.success() {
            Ok(())
        } else {
            Err(AppError::Wallpaper(format!(
                "osascript a échoué : {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }
}
