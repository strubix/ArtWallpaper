//! Fournisseur Art Institute of Chicago (API publique + IIIF, sans clé API).
//!
//! Documentation : <https://api.artic.edu/docs/>

use super::MuseumProvider;
use crate::error::{AppError, Result};
use crate::model::{Artwork, ImageInfo, MuseumId};
use async_trait::async_trait;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::Deserialize;

const DEFAULT_BASE: &str = "https://api.artic.edu/api/v1";
const DEFAULT_IIIF: &str = "https://www.artic.edu/iiif/2";
/// Champs demandés à l'API (limite le poids de la réponse).
const FIELDS: &str = "id,title,artist_display,date_display,image_id,is_public_domain,thumbnail";
/// Plage de pages échantillonnées pour la variété (100 œuvres/page).
const MAX_PAGE: u32 = 60;
/// Largeur cible maximale demandée à IIIF (évite un upscale au-delà de la 4K).
const TARGET_MAX_WIDTH: u32 = 3840;

/// Fournisseur de l'Art Institute of Chicago.
pub struct ArtInstituteChicago {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Deserialize)]
struct ArtworksResponse {
    #[serde(default)]
    data: Vec<AicArtwork>,
    #[serde(default)]
    config: AicConfig,
}

#[derive(Deserialize, Default)]
struct AicConfig {
    #[serde(default)]
    iiif_url: Option<String>,
}

#[derive(Deserialize)]
struct AicArtwork {
    id: i64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    artist_display: Option<String>,
    #[serde(default)]
    date_display: Option<String>,
    #[serde(default)]
    image_id: Option<String>,
    #[serde(default)]
    is_public_domain: bool,
    #[serde(default)]
    thumbnail: Option<AicThumbnail>,
}

#[derive(Deserialize)]
struct AicThumbnail {
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
}

impl ArtInstituteChicago {
    pub fn new(client: reqwest::Client) -> Self {
        Self {
            client,
            base_url: DEFAULT_BASE.to_string(),
        }
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }
}

#[async_trait]
impl MuseumProvider for ArtInstituteChicago {
    fn id(&self) -> MuseumId {
        MuseumId::Aic
    }

    async fn random_artwork(&self) -> Result<Artwork> {
        let page = rand::thread_rng().gen_range(1..=MAX_PAGE);
        let url = format!(
            "{}/artworks?page={}&limit=100&fields={}",
            self.base_url, page, FIELDS
        );
        let resp: ArtworksResponse = self.client.get(&url).send().await?.json().await?;
        let iiif = resp
            .config
            .iiif_url
            .unwrap_or_else(|| DEFAULT_IIIF.to_string());

        // Ne garde que les œuvres du domaine public, avec image et dimensions connues.
        let mut candidates: Vec<AicArtwork> = resp
            .data
            .into_iter()
            .filter(|a| a.is_public_domain && a.image_id.is_some() && a.thumbnail.is_some())
            .collect();
        candidates.shuffle(&mut rand::thread_rng());

        for art in candidates {
            let image_id = art.image_id.as_ref().expect("filtré ci-dessus");
            let thumb = art.thumbnail.as_ref().expect("filtré ci-dessus");
            if thumb.width == 0 || thumb.height == 0 {
                continue;
            }

            // Largeur livrée = min(source, cible) pour ne jamais suréchantillonner.
            let delivered_w = thumb.width.min(TARGET_MAX_WIDTH);
            let delivered_h = ((u64::from(delivered_w) * u64::from(thumb.height))
                / u64::from(thumb.width)) as u32;

            let image_url = format!("{}/{}/full/{},/0/default.jpg", iiif, image_id, delivered_w);

            return Ok(Artwork {
                id: art.id.to_string(),
                museum: MuseumId::Aic,
                title: art.title.unwrap_or_else(|| "Sans titre".to_string()),
                artist: art.artist_display.unwrap_or_default(),
                year: art.date_display.unwrap_or_default(),
                image_url,
                source_url: format!("https://www.artic.edu/artworks/{}", art.id),
                image_info: Some(ImageInfo::new(delivered_w, delivered_h)),
            });
        }

        Err(AppError::NoSuitableArtwork {
            museum: MuseumId::Aic.display_name().to_string(),
            attempts: 1,
        })
    }
}
