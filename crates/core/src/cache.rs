//! Gestion automatique du cache d'images : conservation des N plus récentes,
//! plafond de taille en octets, et nettoyage des fichiers temporaires.

use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Extensions considérées comme des images de fond d'écran.
const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png"];
/// Extensions de fichiers temporaires à supprimer systématiquement.
const TEMP_EXTS: &[&str] = &["part", "tmp", "download"];

/// Bilan d'une passe de nettoyage du cache.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PruneStats {
    /// Nombre de fichiers supprimés.
    pub deleted_files: usize,
    /// Octets libérés.
    pub freed_bytes: u64,
}

struct CacheFile {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
}

/// Applique la politique de rétention au dossier `cache_dir` :
///
/// 1. supprime les fichiers temporaires (`*.part`, `*.tmp`…) ;
/// 2. conserve au plus `keep` images (les plus récentes) ;
/// 3. respecte le plafond `max_bytes` (supprime les plus anciennes en trop).
///
/// L'image la plus récente (fond d'écran courant) est **toujours** conservée,
/// même si elle dépasse à elle seule le plafond, pour ne pas casser le fond actif.
pub fn prune(cache_dir: &Path, keep: usize, max_bytes: u64) -> Result<PruneStats> {
    let mut stats = PruneStats::default();

    let read_dir = match std::fs::read_dir(cache_dir) {
        Ok(rd) => rd,
        // Pas de dossier de cache => rien à nettoyer.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(stats),
        Err(e) => return Err(AppError::io(cache_dir, e)),
    };

    let mut images: Vec<CacheFile> = Vec::new();
    for entry in read_dir {
        let entry = entry.map_err(|e| AppError::io(cache_dir, e))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = extension_lower(&path);

        // Fichiers temporaires : suppression immédiate.
        if TEMP_EXTS.iter().any(|t| ext.as_deref() == Some(t)) {
            stats.record(remove_file(&path)?);
            continue;
        }

        if ext.as_deref().is_some_and(|e| IMAGE_EXTS.contains(&e)) {
            let meta = entry.metadata().map_err(|e| AppError::io(&path, e))?;
            images.push(CacheFile {
                path,
                size: meta.len(),
                modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            });
        }
    }

    // Plus récent en premier.
    images.sort_by_key(|f| std::cmp::Reverse(f.modified));

    let mut cumulative: u64 = 0;
    for (i, file) in images.iter().enumerate() {
        let keep_this = if i == 0 {
            true // le fond d'écran courant est toujours conservé
        } else {
            i < keep && cumulative + file.size <= max_bytes
        };

        if keep_this {
            cumulative += file.size;
        } else {
            stats.record(remove_file(&file.path)?);
        }
    }

    Ok(stats)
}

impl PruneStats {
    fn record(&mut self, (deleted, size): (bool, u64)) {
        if deleted {
            self.deleted_files += 1;
            self.freed_bytes += size;
        }
    }
}

fn extension_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
}

/// Supprime un fichier et renvoie `(supprimé, taille)`.
fn remove_file(path: &Path) -> Result<(bool, u64)> {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    match std::fs::remove_file(path) {
        Ok(()) => Ok((true, size)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((false, 0)),
        Err(e) => Err(AppError::io(path, e)),
    }
}
