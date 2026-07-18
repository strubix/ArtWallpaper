//! Tests de l'historique : anti-répétition, persistance, tri « Découvrir ».

use artwallpaper_core::history::{cache_file_name, HistoryStore};
use artwallpaper_core::model::{Artwork, MuseumId};
use chrono::{Duration, Utc};

fn artwork(id: &str, museum: MuseumId) -> Artwork {
    Artwork {
        id: id.into(),
        museum,
        title: "Titre".into(),
        artist: "Artiste".into(),
        year: "1900".into(),
        image_url: "https://example/img.jpg".into(),
        source_url: "https://example/art".into(),
        image_info: None,
    }
}

#[test]
fn recently_shown_within_window() {
    let now = Utc::now();
    let mut hist = HistoryStore::default();
    let art = artwork("1", MuseumId::Met);
    hist.record(&art, None, now - Duration::days(10));

    assert!(hist.was_recently_shown(&art.global_id(), 365, now));
    assert!(!hist.was_recently_shown(&art.global_id(), 5, now));
    assert!(!hist.was_recently_shown("met:999", 365, now));
}

#[test]
fn no_repeat_disabled_when_zero_days() {
    let now = Utc::now();
    let mut hist = HistoryStore::default();
    let art = artwork("1", MuseumId::Met);
    hist.record(&art, None, now);
    assert!(!hist.was_recently_shown(&art.global_id(), 0, now));
}

#[test]
fn prune_removes_old_entries() {
    let now = Utc::now();
    let mut hist = HistoryStore::default();
    hist.record(
        &artwork("old", MuseumId::Met),
        None,
        now - Duration::days(800),
    );
    hist.record(
        &artwork("new", MuseumId::Aic),
        None,
        now - Duration::days(10),
    );

    hist.prune_older_than(365, now);
    assert_eq!(hist.len(), 1);
    assert_eq!(hist.recent()[0].artwork.id, "new");
}

#[test]
fn recent_is_sorted_newest_first() {
    let now = Utc::now();
    let mut hist = HistoryStore::default();
    hist.record(&artwork("a", MuseumId::Met), None, now - Duration::days(3));
    hist.record(&artwork("b", MuseumId::Aic), None, now - Duration::days(1));
    hist.record(
        &artwork("c", MuseumId::Cleveland),
        None,
        now - Duration::days(2),
    );

    let ids: Vec<_> = hist.recent().into_iter().map(|e| e.artwork.id).collect();
    assert_eq!(ids, vec!["b", "c", "a"]);
    assert_eq!(hist.last_shown_at(), Some(now - Duration::days(1)));
}

#[test]
fn persistence_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let now = Utc::now();

    let mut hist = HistoryStore::default();
    hist.record(
        &artwork("42", MuseumId::Met),
        Some("met_42.jpg".into()),
        now,
    );
    hist.save_to(&path).unwrap();

    let loaded = HistoryStore::load_from(&path).unwrap();
    assert_eq!(loaded.len(), 1);
    assert!(loaded.was_recently_shown("met:42", 365, now));
}

#[test]
fn cache_file_name_is_filesystem_safe() {
    let art = artwork("436:535", MuseumId::Met);
    let name = cache_file_name(&art);
    assert!(name.ends_with(".jpg"));
    assert!(!name.contains(':'));
}
