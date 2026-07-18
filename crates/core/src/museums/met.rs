//! Fournisseur Metropolitan Museum of Art (Open Access, sans clé API).
//!
//! Documentation : <https://metmuseum.github.io/>

use super::MuseumProvider;
use crate::error::{AppError, Result};
use crate::model::{Artwork, MuseumId};
use async_trait::async_trait;
use rand::seq::SliceRandom;
use serde::Deserialize;

const DEFAULT_BASE: &str = "https://collectionapi.metmuseum.org/public/collection/v1";
/// Nombre de tirages internes avant d'abandonner (la plupart des objets ne sont
/// pas dans le domaine public ou n'ont pas d'image).
const MAX_PICKS: u32 = 10;

/// Fournisseur du Metropolitan Museum of Art.
pub struct MetMuseum {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Deserialize)]
struct ObjectList {
    // Casse non standard côté API (« IDs »), rename explicite requis.
    #[serde(rename = "objectIDs", default)]
    object_ids: Vec<i64>,
}

// La réponse du Met est en camelCase (`objectIDs`, `primaryImage`…).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MetObject {
    // « objectID » / « objectURL » : casse non standard, renames explicites.
    #[serde(rename = "objectID")]
    object_id: i64,
    #[serde(default)]
    is_public_domain: bool,
    #[serde(default)]
    primary_image: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artist_display_name: String,
    #[serde(default)]
    object_date: String,
    #[serde(rename = "objectURL", default)]
    object_url: String,
}

impl MetMuseum {
    pub fn new(client: reqwest::Client) -> Self {
        Self {
            client,
            base_url: DEFAULT_BASE.to_string(),
        }
    }

    /// Remplace l'URL de base (utilisé par les tests pour cibler un serveur mock).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    async fn object_ids(&self) -> Result<Vec<i64>> {
        let url = format!("{}/objects", self.base_url);
        let list: ObjectList = self.client.get(&url).send().await?.json().await?;
        Ok(list.object_ids)
    }

    async fn object(&self, id: i64) -> Result<MetObject> {
        let url = format!("{}/objects/{}", self.base_url, id);
        Ok(self.client.get(&url).send().await?.json().await?)
    }
}

#[async_trait]
impl MuseumProvider for MetMuseum {
    fn id(&self) -> MuseumId {
        MuseumId::Met
    }

    async fn random_artwork(&self) -> Result<Artwork> {
        let ids = self.object_ids().await?;
        if ids.is_empty() {
            return Err(AppError::NoSuitableArtwork {
                museum: MuseumId::Met.display_name().to_string(),
                attempts: 0,
            });
        }

        // On mélange une copie et on tente plusieurs objets : la majorité n'est
        // pas dans le domaine public ou n'a pas d'image en haute définition.
        let mut candidates = ids.clone();
        candidates.shuffle(&mut rand::thread_rng());

        for id in candidates.into_iter().take(MAX_PICKS as usize) {
            let obj = match self.object(id).await {
                Ok(o) => o,
                Err(_) => continue, // objet indisponible : on essaie le suivant
            };
            if obj.is_public_domain && !obj.primary_image.is_empty() {
                return Ok(Artwork {
                    id: obj.object_id.to_string(),
                    museum: MuseumId::Met,
                    title: fallback(obj.title, "Sans titre"),
                    artist: obj.artist_display_name,
                    year: obj.object_date,
                    image_url: obj.primary_image,
                    source_url: obj.object_url,
                    image_info: None, // dimensions en pixels inconnues avant téléchargement
                });
            }
        }

        Err(AppError::NoSuitableArtwork {
            museum: MuseumId::Met.display_name().to_string(),
            attempts: MAX_PICKS,
        })
    }
}

/// Renvoie `value` si non vide, sinon `default`.
fn fallback(value: String, default: &str) -> String {
    if value.trim().is_empty() {
        default.to_string()
    } else {
        value
    }
}
