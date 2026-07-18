//! Tests de l'orchestration de sélection, avec musée et téléchargeur factices.

use artwallpaper_core::config::AppConfig;
use artwallpaper_core::error::{AppError, Result};
use artwallpaper_core::history::HistoryStore;
use artwallpaper_core::model::{Artwork, ImageInfo, MuseumId};
use artwallpaper_core::museums::MuseumProvider;
use artwallpaper_core::selection::{select, ImageFetcher};
use async_trait::async_trait;
use chrono::Utc;
use std::path::Path;
use std::sync::Arc;

/// Musée factice qui renvoie toujours la même œuvre (ou une erreur).
struct FakeProvider {
    artwork: Artwork,
    fail: bool,
}

#[async_trait]
impl MuseumProvider for FakeProvider {
    fn id(&self) -> MuseumId {
        self.artwork.museum
    }
    async fn random_artwork(&self) -> Result<Artwork> {
        if self.fail {
            Err(AppError::other("panne simulée"))
        } else {
            Ok(self.artwork.clone())
        }
    }
}

/// Téléchargeur factice : renvoie des dimensions fixes, sans toucher au disque.
struct FakeFetcher {
    info: ImageInfo,
}

#[async_trait]
impl ImageFetcher for FakeFetcher {
    async fn fetch(&self, _url: &str, _dest: &Path) -> Result<ImageInfo> {
        Ok(self.info)
    }
}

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

fn providers(p: FakeProvider) -> Vec<Arc<dyn MuseumProvider>> {
    vec![Arc::new(p)]
}

#[tokio::test]
async fn selects_acceptable_artwork() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let hist = HistoryStore::default();
    let provs = providers(FakeProvider {
        artwork: artwork("1"),
        fail: false,
    });
    let fetcher = FakeFetcher {
        info: ImageInfo::new(3840, 2160),
    };

    let selected = select(&provs, &fetcher, &hist, &cfg, dir.path(), Utc::now())
        .await
        .expect("une œuvre doit être sélectionnée");
    assert_eq!(selected.artwork.id, "1");
    assert_eq!(selected.info.width, 3840);
}

#[tokio::test]
async fn rejects_when_only_low_quality() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig {
        max_selection_attempts: 5,
        ..AppConfig::default()
    };
    let hist = HistoryStore::default();
    let provs = providers(FakeProvider {
        artwork: artwork("1"),
        fail: false,
    });
    // 800×600 : sous Full HD => toujours rejeté.
    let fetcher = FakeFetcher {
        info: ImageInfo::new(800, 600),
    };

    let err = select(&provs, &fetcher, &hist, &cfg, dir.path(), Utc::now())
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::NoSuitableArtwork { .. }));
}

#[tokio::test]
async fn skips_recently_shown() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig {
        max_selection_attempts: 5,
        no_repeat_days: 365,
        ..AppConfig::default()
    };
    let now = Utc::now();
    let art = artwork("1");
    let mut hist = HistoryStore::default();
    hist.record(&art, None, now); // déjà vue aujourd'hui

    let provs = providers(FakeProvider {
        artwork: art,
        fail: false,
    });
    let fetcher = FakeFetcher {
        info: ImageInfo::new(3840, 2160),
    };

    let err = select(&provs, &fetcher, &hist, &cfg, dir.path(), now)
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::NoSuitableArtwork { .. }));
}

#[tokio::test]
async fn empty_providers_errors() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let hist = HistoryStore::default();
    let provs: Vec<Arc<dyn MuseumProvider>> = vec![];
    let fetcher = FakeFetcher {
        info: ImageInfo::new(3840, 2160),
    };

    let err = select(&provs, &fetcher, &hist, &cfg, dir.path(), Utc::now())
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::NoMuseumEnabled));
}
