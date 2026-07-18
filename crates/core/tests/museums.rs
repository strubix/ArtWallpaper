//! Tests des fournisseurs de musées avec un serveur HTTP simulé (wiremock).

use artwallpaper_core::model::MuseumId;
use artwallpaper_core::museums::{ArtInstituteChicago, ClevelandMuseum, MetMuseum, MuseumProvider};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn met_returns_public_domain_artwork() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "objectIDs": [42] })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/objects/42"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "objectID": 42,
            "isPublicDomain": true,
            "primaryImage": "https://images.example/met/42.jpg",
            "title": "La Nuit étoilée",
            "artistDisplayName": "Vincent van Gogh",
            "objectDate": "1889",
            "objectURL": "https://www.metmuseum.org/art/collection/search/42"
        })))
        .mount(&server)
        .await;

    let provider = MetMuseum::new(reqwest::Client::new()).with_base_url(server.uri());
    let art = provider.random_artwork().await.expect("œuvre attendue");

    assert_eq!(art.museum, MuseumId::Met);
    assert_eq!(art.id, "42");
    assert_eq!(art.title, "La Nuit étoilée");
    assert_eq!(art.artist, "Vincent van Gogh");
    assert_eq!(art.year, "1889");
    assert_eq!(art.image_url, "https://images.example/met/42.jpg");
    assert_eq!(art.global_id(), "met:42");
}

#[tokio::test]
async fn met_skips_non_public_domain() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "objectIDs": [7] })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/objects/7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "objectID": 7,
            "isPublicDomain": false,
            "primaryImage": "",
            "title": "Sous droits"
        })))
        .mount(&server)
        .await;

    let provider = MetMuseum::new(reqwest::Client::new()).with_base_url(server.uri());
    assert!(provider.random_artwork().await.is_err());
}

#[tokio::test]
async fn aic_builds_iiif_url_and_dimensions() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/artworks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": 100,
                "title": "Paris Street; Rainy Day",
                "artist_display": "Gustave Caillebotte",
                "date_display": "1877",
                "image_id": "abc-123",
                "is_public_domain": true,
                "thumbnail": { "width": 6000, "height": 4000 }
            }],
            "config": { "iiif_url": "https://iiif.example/2" }
        })))
        .mount(&server)
        .await;

    let provider = ArtInstituteChicago::new(reqwest::Client::new()).with_base_url(server.uri());
    let art = provider.random_artwork().await.expect("œuvre attendue");

    assert_eq!(art.museum, MuseumId::Aic);
    // Largeur bornée à 3840 (pas de suréchantillonnage), hauteur proportionnelle.
    assert_eq!(
        art.image_url,
        "https://iiif.example/2/abc-123/full/3840,/0/default.jpg"
    );
    let info = art.image_info.expect("dimensions attendues");
    assert_eq!(info.width, 3840);
    assert_eq!(info.height, 2560);
}

#[tokio::test]
async fn cleveland_picks_best_image_and_cleans_artist() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/artworks/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": 555,
                "title": "The Large Plane Trees",
                "creation_date": "1889",
                "url": "https://www.clevelandart.org/art/1947.209",
                "creators": [{ "description": "Vincent van Gogh (Dutch, 1853–1890)" }],
                "images": {
                    "web": { "url": "https://img.example/web.jpg", "width": "1338", "height": "1024" },
                    "full": { "url": "https://img.example/full.tif", "width": "4000", "height": "3000" }
                }
            }]
        })))
        .mount(&server)
        .await;

    let provider = ClevelandMuseum::new(reqwest::Client::new()).with_base_url(server.uri());
    let art = provider.random_artwork().await.expect("œuvre attendue");

    assert_eq!(art.museum, MuseumId::Cleveland);
    assert_eq!(art.artist, "Vincent van Gogh"); // parenthèse retirée
    assert_eq!(art.image_url, "https://img.example/full.tif"); // « full » préféré
    let info = art.image_info.expect("dimensions attendues");
    assert_eq!(info.width, 4000);
    assert_eq!(info.height, 3000);
}
