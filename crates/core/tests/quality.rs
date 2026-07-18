//! Tests du filtre qualité (paysage, résolution minimale, score).

use artwallpaper_core::config::{AppConfig, QualityProfile};
use artwallpaper_core::model::ImageInfo;
use artwallpaper_core::quality::{evaluate, is_acceptable, QualityVerdict};

fn config_fullhd() -> AppConfig {
    AppConfig {
        quality: QualityProfile::FullHd,
        landscape_only: true,
        ..AppConfig::default()
    }
}

#[test]
fn accepts_landscape_fullhd() {
    let cfg = config_fullhd();
    assert!(is_acceptable(ImageInfo::new(1920, 1080), &cfg));
    assert!(is_acceptable(ImageInfo::new(3840, 2160), &cfg));
}

#[test]
fn rejects_portrait() {
    let cfg = config_fullhd();
    match evaluate(ImageInfo::new(1080, 1920), &cfg) {
        QualityVerdict::Rejected { reason } => assert!(reason.contains("paysage")),
        other => panic!("attendu rejet portrait, obtenu {other:?}"),
    }
}

#[test]
fn rejects_below_min_resolution() {
    let cfg = config_fullhd();
    assert!(!is_acceptable(ImageInfo::new(1280, 720), &cfg));
}

#[test]
fn uhd_profile_requires_4k() {
    let cfg = AppConfig {
        quality: QualityProfile::Uhd4k,
        ..config_fullhd()
    };
    assert!(!is_acceptable(ImageInfo::new(1920, 1080), &cfg));
    assert!(is_acceptable(ImageInfo::new(3840, 2160), &cfg));
}

#[test]
fn score_prefers_higher_resolution() {
    let cfg = config_fullhd();
    let low = evaluate(ImageInfo::new(1920, 1080), &cfg);
    let high = evaluate(ImageInfo::new(3840, 2160), &cfg);
    match (low, high) {
        (QualityVerdict::Accepted { score: s_low }, QualityVerdict::Accepted { score: s_high }) => {
            assert!(s_high > s_low, "la 4K doit primer sur la Full HD");
        }
        _ => panic!("les deux doivent être acceptées"),
    }
}

#[test]
fn landscape_only_disabled_allows_portrait() {
    let cfg = AppConfig {
        landscape_only: false,
        ..config_fullhd()
    };
    // Portrait mais résolution suffisante dans les deux dimensions.
    assert!(is_acceptable(ImageInfo::new(2160, 3840), &cfg));
}
