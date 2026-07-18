//! Planification quotidienne du job headless, via le planificateur natif de l'OS.
//!
//! Aucune de ces fonctions ne dépend de l'interface : elles n'utilisent que
//! `std::process`/`std::fs`. Le job n'est donc pas un processus résident — il est
//! réveillé par l'OS à l'heure voulue puis se termine (contrainte de légèreté).
//!
//! - **Windows** : Planificateur de tâches (`schtasks`).
//! - **macOS** : `launchd` (agent utilisateur `~/Library/LaunchAgents`).
//! - **Linux** : timer utilisateur `systemd`.

use crate::error::{AppError, Result};
use std::path::PathBuf;

/// Nom/identifiant de la tâche planifiée (stable entre installations).
pub const TASK_NAME: &str = "ArtWallpaperDaily";
/// Identifiant inverse-DNS (launchd, systemd).
pub const TASK_ID: &str = "dev.strubix.artwallpaper";

/// Spécification d'une planification quotidienne.
#[derive(Debug, Clone)]
pub struct ScheduleSpec {
    /// Heure (0-23).
    pub hour: u32,
    /// Minute (0-59).
    pub minute: u32,
    /// Exécutable à lancer.
    pub exe: PathBuf,
    /// Arguments passés à l'exécutable (typiquement `["--daily"]`).
    pub args: Vec<String>,
}

impl ScheduleSpec {
    /// Construit une spécification à partir de l'heure et de l'exécutable courant.
    pub fn daily(hour: u32, minute: u32, exe: PathBuf) -> Self {
        Self {
            hour,
            minute,
            exe,
            args: vec!["--daily".to_string()],
        }
    }
}

/// Installe (ou remplace) la tâche planifiée pour l'utilisateur courant.
pub fn install(spec: &ScheduleSpec) -> Result<()> {
    platform::install(spec)
}

/// Supprime la tâche planifiée si elle existe.
pub fn uninstall() -> Result<()> {
    platform::uninstall()
}

// ---------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------
#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::process::Command;

    pub fn install(spec: &ScheduleSpec) -> Result<()> {
        let exe = spec.exe.to_string_lossy();
        let args = spec.args.join(" ");
        // Les guillemets protègent un chemin comportant des espaces.
        let tr = format!("\"{exe}\" {args}");
        let st = format!("{:02}:{:02}", spec.hour, spec.minute);
        run(
            "schtasks",
            &[
                "/Create", "/SC", "DAILY", "/TN", TASK_NAME, "/TR", &tr, "/ST", &st, "/F",
            ],
        )
    }

    pub fn uninstall() -> Result<()> {
        run("schtasks", &["/Delete", "/TN", TASK_NAME, "/F"])
    }

    fn run(program: &str, args: &[&str]) -> Result<()> {
        exec(Command::new(program).args(args), program)
    }
}

// ---------------------------------------------------------------------------
// macOS
// ---------------------------------------------------------------------------
#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::process::Command;

    fn plist_path() -> Result<PathBuf> {
        let home = std::env::var("HOME").map_err(|_| AppError::other("variable HOME absente"))?;
        Ok(PathBuf::from(home)
            .join("Library/LaunchAgents")
            .join(format!("{TASK_ID}.plist")))
    }

    pub fn install(spec: &ScheduleSpec) -> Result<()> {
        let path = plist_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
        }

        let program_args = std::iter::once(spec.exe.to_string_lossy().to_string())
            .chain(spec.args.iter().cloned())
            .map(|a| format!("    <string>{a}</string>"))
            .collect::<Vec<_>>()
            .join("\n");

        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{TASK_ID}</string>
  <key>ProgramArguments</key>
  <array>
{program_args}
  </array>
  <key>StartCalendarInterval</key>
  <dict>
    <key>Hour</key><integer>{hour}</integer>
    <key>Minute</key><integer>{minute}</integer>
  </dict>
  <key>RunAtLoad</key><false/>
</dict>
</plist>
"#,
            hour = spec.hour,
            minute = spec.minute,
        );

        std::fs::write(&path, plist).map_err(|e| AppError::io(&path, e))?;
        // Recharge l'agent (unload silencieux puis load).
        let p = path.to_string_lossy().to_string();
        let _ = Command::new("launchctl").args(["unload", &p]).output();
        exec(Command::new("launchctl").args(["load", &p]), "launchctl")
    }

    pub fn uninstall() -> Result<()> {
        let path = plist_path()?;
        let p = path.to_string_lossy().to_string();
        let _ = Command::new("launchctl").args(["unload", &p]).output();
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| AppError::io(&path, e))?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Linux (systemd user timer)
// ---------------------------------------------------------------------------
#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::process::Command;

    fn systemd_dir() -> Result<PathBuf> {
        let base = std::env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map_err(|_| AppError::other("ni XDG_CONFIG_HOME ni HOME définis"))?;
        Ok(base.join("systemd/user"))
    }

    pub fn install(spec: &ScheduleSpec) -> Result<()> {
        let dir = systemd_dir()?;
        std::fs::create_dir_all(&dir).map_err(|e| AppError::io(&dir, e))?;

        let exec_line = std::iter::once(quote(&spec.exe.to_string_lossy()))
            .chain(spec.args.iter().map(|a| quote(a)))
            .collect::<Vec<_>>()
            .join(" ");

        let service = format!(
            "[Unit]\nDescription=ArtWallpaper — œuvre du jour\n\n\
             [Service]\nType=oneshot\nExecStart={exec_line}\n"
        );
        let timer = format!(
            "[Unit]\nDescription=Déclenche ArtWallpaper chaque jour\n\n\
             [Timer]\nOnCalendar=*-*-* {:02}:{:02}:00\nPersistent=true\n\n\
             [Install]\nWantedBy=timers.target\n",
            spec.hour, spec.minute
        );

        let service_path = dir.join("artwallpaper.service");
        let timer_path = dir.join("artwallpaper.timer");
        std::fs::write(&service_path, service).map_err(|e| AppError::io(&service_path, e))?;
        std::fs::write(&timer_path, timer).map_err(|e| AppError::io(&timer_path, e))?;

        run("systemctl", &["--user", "daemon-reload"])?;
        run(
            "systemctl",
            &["--user", "enable", "--now", "artwallpaper.timer"],
        )
    }

    pub fn uninstall() -> Result<()> {
        let _ = Command::new("systemctl")
            .args(["--user", "disable", "--now", "artwallpaper.timer"])
            .output();
        let dir = systemd_dir()?;
        for name in ["artwallpaper.timer", "artwallpaper.service"] {
            let p = dir.join(name);
            if p.exists() {
                std::fs::remove_file(&p).map_err(|e| AppError::io(&p, e))?;
            }
        }
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        Ok(())
    }

    fn run(program: &str, args: &[&str]) -> Result<()> {
        exec(Command::new(program).args(args), program)
    }

    /// Entoure de guillemets si nécessaire (chemins avec espaces).
    fn quote(s: &str) -> String {
        if s.contains(' ') {
            format!("\"{s}\"")
        } else {
            s.to_string()
        }
    }
}

// ---------------------------------------------------------------------------
// Plateformes non prises en charge
// ---------------------------------------------------------------------------
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
mod platform {
    use super::*;
    pub fn install(_spec: &ScheduleSpec) -> Result<()> {
        Err(AppError::other(
            "planification non prise en charge sur cet OS",
        ))
    }
    pub fn uninstall() -> Result<()> {
        Ok(())
    }
}

/// Exécute une commande et transforme un échec en erreur lisible.
/// Partagé par les modules spécifiques à chaque OS.
#[allow(dead_code)]
fn exec(cmd: &mut std::process::Command, program: &str) -> Result<()> {
    let output = cmd
        .output()
        .map_err(|e| AppError::other(format!("impossible de lancer « {program} » : {e}")))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(AppError::other(format!(
            "« {program} » a échoué : {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}
