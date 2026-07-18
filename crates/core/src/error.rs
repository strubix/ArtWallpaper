//! Types d'erreur partagés par tout le cœur métier.

use std::path::PathBuf;

/// Alias de résultat pour l'ensemble de la crate.
pub type Result<T> = std::result::Result<T, AppError>;

/// Erreur unifiée d'ArtWallpaper.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("erreur réseau : {0}")]
    Http(#[from] reqwest::Error),

    #[error("erreur d'entrée/sortie sur {path:?} : {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("erreur de (dé)sérialisation JSON : {0}")]
    Json(#[from] serde_json::Error),

    #[error("erreur de décodage d'image : {0}")]
    Image(#[from] image::ImageError),

    /// Le musée n'a renvoyé aucune œuvre exploitable après plusieurs essais.
    #[error("aucune œuvre convenable trouvée sur « {museum} » après {attempts} essai(s)")]
    NoSuitableArtwork { museum: String, attempts: u32 },

    /// Aucun musée n'est activé dans la configuration.
    #[error("aucun musée activé dans la configuration")]
    NoMuseumEnabled,

    /// L'image ne satisfait pas les critères de qualité.
    #[error("image rejetée par le filtre qualité : {0}")]
    QualityRejected(String),

    /// Erreur lors de la pose du fond d'écran (spécifique à l'OS).
    #[error("impossible de définir le fond d'écran : {0}")]
    Wallpaper(String),

    #[error("{0}")]
    Other(String),
}

impl AppError {
    /// Construit une [`AppError::Io`] en attachant le chemin concerné.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        AppError::Io {
            path: path.into(),
            source,
        }
    }

    pub fn other(msg: impl Into<String>) -> Self {
        AppError::Other(msg.into())
    }
}
