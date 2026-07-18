//! Pose du fond d'écran sous Windows, via l'interface COM `IDesktopWallpaper`.
//!
//! `IDesktopWallpaper` (Windows 8+) gère nativement le multi-écran (bonus 5) :
//! un `monitorID` nul applique l'image à **tous** les écrans.

use super::{MonitorTarget, WallpaperSetter};
use crate::error::{AppError, Result};
use std::path::Path;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};

/// Implémentation Windows.
pub struct WindowsWallpaper;

impl WallpaperSetter for WindowsWallpaper {
    fn set(&self, image: &Path, target: MonitorTarget) -> Result<()> {
        let path = image
            .to_str()
            .ok_or_else(|| AppError::Wallpaper("chemin d'image non-UTF8".into()))?;
        let wide_path = HSTRING::from(path);

        unsafe {
            // Initialise COM pour ce thread (ignore l'erreur si déjà initialisé).
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

            let wallpaper: IDesktopWallpaper =
                CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
                    .map_err(|e| AppError::Wallpaper(format!("CoCreateInstance : {e}")))?;

            match target {
                MonitorTarget::All => {
                    // monitorID nul => tous les écrans.
                    wallpaper
                        .SetWallpaper(PCWSTR::null(), PCWSTR(wide_path.as_ptr()))
                        .map_err(|e| AppError::Wallpaper(format!("SetWallpaper : {e}")))?;
                }
                MonitorTarget::Index(i) => {
                    let count = wallpaper.GetMonitorDevicePathCount().map_err(|e| {
                        AppError::Wallpaper(format!("GetMonitorDevicePathCount : {e}"))
                    })?;
                    if i >= count {
                        return Err(AppError::Wallpaper(format!(
                            "écran {i} inexistant (total : {count})"
                        )));
                    }
                    let monitor_id = wallpaper.GetMonitorDevicePathAt(i).map_err(|e| {
                        AppError::Wallpaper(format!("GetMonitorDevicePathAt : {e}"))
                    })?;
                    wallpaper
                        .SetWallpaper(PCWSTR(monitor_id.as_ptr()), PCWSTR(wide_path.as_ptr()))
                        .map_err(|e| AppError::Wallpaper(format!("SetWallpaper : {e}")))?;
                }
            }
        }

        Ok(())
    }
}
