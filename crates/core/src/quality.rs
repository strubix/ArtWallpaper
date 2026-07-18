//! Filtre qualité : garantit des images HD, paysage, adaptées à un fond d'écran.

use crate::config::AppConfig;
use crate::model::ImageInfo;

/// Résultat de l'évaluation d'une image par le filtre qualité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QualityVerdict {
    /// Image acceptée, avec un score (plus grand = mieux) pour départager.
    Accepted { score: u64 },
    /// Image rejetée, avec la raison lisible.
    Rejected { reason: String },
}

impl QualityVerdict {
    pub fn is_accepted(&self) -> bool {
        matches!(self, QualityVerdict::Accepted { .. })
    }
}

/// Évalue une image vis-à-vis des exigences de `config`.
///
/// Règles (dans l'ordre) :
/// 1. orientation paysage si `config.landscape_only` ;
/// 2. résolution ≥ minimum du profil de qualité.
///
/// Le score récompense les grandes résolutions afin de privilégier la 4K
/// lorsque plusieurs candidates passent le filtre.
pub fn evaluate(info: ImageInfo, config: &AppConfig) -> QualityVerdict {
    if config.landscape_only && !info.is_landscape() {
        return QualityVerdict::Rejected {
            reason: format!(
                "orientation portrait/carré ({}×{}), paysage exigé",
                info.width, info.height
            ),
        };
    }

    let (min_w, min_h) = config.quality.min_resolution();
    if !info.at_least(min_w, min_h) {
        return QualityVerdict::Rejected {
            reason: format!(
                "résolution {}×{} < minimum {}×{}",
                info.width, info.height, min_w, min_h
            ),
        };
    }

    QualityVerdict::Accepted {
        // Le nombre de pixels fait un score naturel : la 4K bat la Full HD.
        score: info.pixels(),
    }
}

/// Raccourci booléen : l'image satisfait-elle les critères ?
pub fn is_acceptable(info: ImageInfo, config: &AppConfig) -> bool {
    evaluate(info, config).is_accepted()
}
