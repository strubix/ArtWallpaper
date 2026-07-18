//! Tests de la configuration (défauts, normalisation, (dé)sérialisation).

use artwallpaper_core::config::AppConfig;
use artwallpaper_core::model::MuseumId;

#[test]
fn defaults_are_sensible() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.daily_time, "08:00");
    assert_eq!(cfg.keep_images, 10);
    assert_eq!(cfg.cache_max_mb, 500);
    assert_eq!(cfg.no_repeat_days, 365);
    assert_eq!(
        cfg.enabled_museums,
        vec![MuseumId::Met, MuseumId::Aic, MuseumId::Cleveland]
    );
    assert_eq!(cfg.parsed_daily_time(), (8, 0));
}

#[test]
fn parses_custom_time() {
    let cfg = AppConfig {
        daily_time: "21:45".into(),
        ..AppConfig::default()
    };
    assert_eq!(cfg.parsed_daily_time(), (21, 45));
}

#[test]
fn normalization_fixes_bad_values() {
    let cfg = AppConfig {
        daily_time: "99:99".into(),
        keep_images: 0,
        cache_max_mb: 1,
        no_repeat_days: -5,
        max_selection_attempts: 0,
        enabled_museums: vec![],
        ..AppConfig::default()
    }
    .normalized();

    assert_eq!(cfg.daily_time, "08:00"); // heure invalide corrigée
    assert_eq!(cfg.keep_images, 1); // borné à ≥ 1
    assert_eq!(cfg.cache_max_mb, 50); // plancher
    assert_eq!(cfg.no_repeat_days, 0); // borné à ≥ 0
    assert_eq!(cfg.max_selection_attempts, 1);
    assert!(!cfg.enabled_museums.is_empty()); // repli sur les 3 par défaut
}

#[test]
fn json_roundtrip_via_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");

    let original = AppConfig {
        daily_time: "07:30".into(),
        keep_images: 20,
        cache_max_mb: 250,
        ..AppConfig::default()
    };
    original.save_to(&path).unwrap();

    let loaded = AppConfig::load_from(&path).unwrap();
    assert_eq!(original, loaded);
}

#[test]
fn missing_file_yields_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("absent.json");
    let cfg = AppConfig::load_from(&path).unwrap();
    assert_eq!(cfg, AppConfig::default());
}

#[test]
fn partial_json_fills_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("partial.json");
    std::fs::write(&path, r#"{ "keepImages": 3 }"#).unwrap();

    let cfg = AppConfig::load_from(&path).unwrap();
    assert_eq!(cfg.keep_images, 3);
    assert_eq!(cfg.daily_time, "08:00"); // le reste = défauts
}
