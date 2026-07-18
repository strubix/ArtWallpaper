//! Tests du système de favoris (ajout, retrait, bascule, persistance).

use artwallpaper_core::favorites::FavoritesStore;
use artwallpaper_core::model::{Artwork, MuseumId};

fn artwork(id: &str) -> Artwork {
    Artwork {
        id: id.into(),
        museum: MuseumId::Met,
        title: "Titre".into(),
        artist: "Artiste".into(),
        year: "1900".into(),
        image_url: "https://example/img.jpg".into(),
        source_url: "https://example/art".into(),
        image_info: None,
    }
}

#[test]
fn add_is_idempotent() {
    let mut fav = FavoritesStore::default();
    let art = artwork("1");
    fav.add(&art);
    fav.add(&art);
    assert_eq!(fav.items().len(), 1);
    assert!(fav.contains("met:1"));
}

#[test]
fn toggle_adds_then_removes() {
    let mut fav = FavoritesStore::default();
    let art = artwork("1");
    assert!(fav.toggle(&art)); // ajouté
    assert!(fav.contains("met:1"));
    assert!(!fav.toggle(&art)); // retiré
    assert!(!fav.contains("met:1"));
}

#[test]
fn remove_reports_presence() {
    let mut fav = FavoritesStore::default();
    fav.add(&artwork("1"));
    assert!(fav.remove("met:1"));
    assert!(!fav.remove("met:1"));
}

#[test]
fn persistence_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("favorites.json");

    let mut fav = FavoritesStore::default();
    fav.add(&artwork("1"));
    fav.add(&artwork("2"));
    fav.save_to(&path).unwrap();

    let loaded = FavoritesStore::load_from(&path).unwrap();
    assert_eq!(loaded.items().len(), 2);
    assert!(loaded.contains("met:2"));
}
