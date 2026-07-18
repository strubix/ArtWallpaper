//! Fournisseur Cleveland Museum of Art (Open Access, sans clé API).
//!
//! Documentation : <https://openaccess-api.clevelandart.org/>

use super::MuseumProvider;
use crate::error::{AppError, Result};
use crate::model::{Artwork, ImageInfo, MuseumId};
use async_trait::async_trait;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Deserializer};

const DEFAULT_BASE: &str = "https://openaccess-api.clevelandart.org/api";
/// Fenêtre de décalage aléatoire pour varier les œuvres échantillonnées.
const MAX_SKIP: u32 = 5000;

/// Fournisseur du Cleveland Museum of Art.
pub struct ClevelandMuseum {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Deserialize)]
struct ClevelandResponse {
    #[serde(default)]
    data: Vec<ClevelandArtwork>,
}

#[derive(Deserialize)]
struct ClevelandArtwork {
    id: i64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creation_date: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    creators: Vec<ClevelandCreator>,
    #[serde(default)]
    images: Option<ClevelandImages>,
}

#[derive(Deserialize)]
struct ClevelandCreator {
    #[serde(default)]
    description: Option<String>,
}

#[derive(Deserialize)]
struct ClevelandImages {
    /// Version imprimable (grande résolution) — préférée pour un fond d'écran.
    #[serde(default)]
    print: Option<ClevelandImage>,
    /// Version « full » (résolution maximale disponible).
    #[serde(default)]
    full: Option<ClevelandImage>,
    /// Version web (repli si les autres manquent).
    #[serde(default)]
    web: Option<ClevelandImage>,
}

#[derive(Deserialize)]
struct ClevelandImage {
    url: String,
    #[serde(default, deserialize_with = "de_u32_flexible")]
    width: u32,
    #[serde(default, deserialize_with = "de_u32_flexible")]
    height: u32,
}

impl ClevelandImages {
    /// Choisit la meilleure image disponible : full > print > web.
    fn best(&self) -> Option<&ClevelandImage> {
        self.full
            .as_ref()
            .or(self.print.as_ref())
            .or(self.web.as_ref())
    }
}

impl ClevelandMuseum {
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
impl MuseumProvider for ClevelandMuseum {
    fn id(&self) -> MuseumId {
        MuseumId::Cleveland
    }

    async fn random_artwork(&self) -> Result<Artwork> {
        let skip = rand::thread_rng().gen_range(0..MAX_SKIP);
        // cc0=1 → uniquement le domaine public ; has_image=1 → avec image.
        let url = format!(
            "{}/artworks/?cc0=1&has_image=1&limit=100&skip={}",
            self.base_url, skip
        );
        let resp: ClevelandResponse = self.client.get(&url).send().await?.json().await?;

        let mut candidates: Vec<ClevelandArtwork> = resp
            .data
            .into_iter()
            .filter(|a| a.images.is_some())
            .collect();
        candidates.shuffle(&mut rand::thread_rng());

        for art in candidates {
            let images = art.images.as_ref().expect("filtré ci-dessus");
            let Some(img) = images.best() else { continue };
            if img.width == 0 || img.height == 0 {
                continue;
            }
            let artist = art
                .creators
                .first()
                .and_then(|c| c.description.clone())
                .unwrap_or_default();

            return Ok(Artwork {
                id: art.id.to_string(),
                museum: MuseumId::Cleveland,
                title: art.title.unwrap_or_else(|| "Sans titre".to_string()),
                artist: clean_artist(&artist),
                year: art.creation_date.unwrap_or_default(),
                image_url: img.url.clone(),
                source_url: art
                    .url
                    .unwrap_or_else(|| format!("https://www.clevelandart.org/art/{}", art.id)),
                image_info: Some(ImageInfo::new(img.width, img.height)),
            });
        }

        Err(AppError::NoSuitableArtwork {
            museum: MuseumId::Cleveland.display_name().to_string(),
            attempts: 1,
        })
    }
}

/// Retire la parenthèse descriptive de Cleveland : « Van Gogh (Dutch, 1853–1890) » → « Van Gogh ».
fn clean_artist(raw: &str) -> String {
    match raw.split_once('(') {
        Some((name, _)) => name.trim().to_string(),
        None => raw.trim().to_string(),
    }
}

/// Désérialise un `u32` accepté aussi bien en nombre qu'en chaîne
/// (l'API Cleveland encode parfois les dimensions comme des chaînes).
fn de_u32_flexible<'de, D>(deserializer: D) -> std::result::Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::Number(n) => n
            .as_u64()
            .map(|v| v as u32)
            .ok_or_else(|| D::Error::custom("nombre non entier positif")),
        serde_json::Value::String(s) => s.trim().parse::<u32>().map_err(D::Error::custom),
        serde_json::Value::Null => Ok(0),
        other => Err(D::Error::custom(format!("type inattendu : {other}"))),
    }
}
