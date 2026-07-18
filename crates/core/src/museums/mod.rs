//! Fournisseurs d'œuvres (musées) et registre extensible.
//!
//! Ajouter un musée = créer un fichier implémentant [`MuseumProvider`] puis
//! l'enregistrer dans [`build_providers`]. Aucun autre code n'a besoin de changer.

mod aic;
mod cleveland;
mod met;

pub use aic::ArtInstituteChicago;
pub use cleveland::ClevelandMuseum;
pub use met::MetMuseum;

use crate::config::AppConfig;
use crate::error::Result;
use crate::model::{Artwork, MuseumId};
use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;

/// Contrat commun à tous les musées.
///
/// Un fournisseur sait produire une œuvre candidate aléatoire, du domaine
/// public et pourvue d'une image haute définition. Le filtrage qualité et
/// l'anti-répétition sont assurés en amont par [`crate::selection`].
#[async_trait]
pub trait MuseumProvider: Send + Sync {
    /// Identité stable du musée.
    fn id(&self) -> MuseumId;

    /// Renvoie une œuvre aléatoire du domaine public possédant une image.
    ///
    /// L'implémentation ne garantit pas la résolution : c'est le rôle du filtre
    /// qualité, appliqué après téléchargement (ou via [`Artwork::image_info`]
    /// lorsque le musée expose les dimensions).
    async fn random_artwork(&self) -> Result<Artwork>;
}

/// Construit un client HTTP partagé, configuré avec un user-agent et des délais.
pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("ArtWallpaper/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .build()
        .expect("configuration du client HTTP invalide")
}

/// Instancie les fournisseurs activés dans `config`.
///
/// Les musées à clé API ne sont inclus que si la clé correspondante est
/// présente ; les autres sont silencieusement ignorés.
pub fn build_providers(
    config: &AppConfig,
    client: reqwest::Client,
) -> Vec<Arc<dyn MuseumProvider>> {
    let mut providers: Vec<Arc<dyn MuseumProvider>> = Vec::new();
    for id in &config.enabled_museums {
        match id {
            MuseumId::Met => providers.push(Arc::new(MetMuseum::new(client.clone()))),
            MuseumId::Aic => providers.push(Arc::new(ArtInstituteChicago::new(client.clone()))),
            MuseumId::Cleveland => providers.push(Arc::new(ClevelandMuseum::new(client.clone()))),
            // Musées à clé API : activés en itération 2, ignorés sans clé.
            MuseumId::Rijksmuseum | MuseumId::Harvard => {
                tracing::debug!(museum = %id, "musée à clé API non encore implémenté, ignoré");
            }
        }
    }
    providers
}
