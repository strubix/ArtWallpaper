//! Modèles de domaine : œuvres, images, identités de musées, styles artistiques.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Identifiant stable d'un musée / fournisseur d'œuvres.
///
/// Sérialisé en minuscules (`"met"`, `"aic"`…) afin d'être stable dans la
/// configuration et l'historique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MuseumId {
    /// Metropolitan Museum of Art (New York).
    Met,
    /// Art Institute of Chicago.
    Aic,
    /// Cleveland Museum of Art.
    Cleveland,
    /// Rijksmuseum (nécessite une clé API).
    Rijksmuseum,
    /// Harvard Art Museums (nécessite une clé API).
    Harvard,
}

impl MuseumId {
    /// Libellé lisible pour l'interface et les notifications.
    pub fn display_name(self) -> &'static str {
        match self {
            MuseumId::Met => "The Metropolitan Museum of Art",
            MuseumId::Aic => "Art Institute of Chicago",
            MuseumId::Cleveland => "Cleveland Museum of Art",
            MuseumId::Rijksmuseum => "Rijksmuseum",
            MuseumId::Harvard => "Harvard Art Museums",
        }
    }

    /// Ensemble des musées connus (utile pour l'UI et les valeurs par défaut).
    pub fn all() -> &'static [MuseumId] {
        &[
            MuseumId::Met,
            MuseumId::Aic,
            MuseumId::Cleveland,
            MuseumId::Rijksmuseum,
            MuseumId::Harvard,
        ]
    }
}

impl fmt::Display for MuseumId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

/// Style / mouvement artistique, pour le filtrage optionnel (extensible).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtStyle {
    Renaissance,
    Impressionism,
    ArtNouveau,
    Ukiyoe,
    Surrealism,
    Contemporary,
}

/// Dimensions et format d'une image téléchargée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
}

impl ImageInfo {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// `true` si l'image est en orientation paysage (largeur > hauteur).
    pub fn is_landscape(self) -> bool {
        self.width > self.height
    }

    /// Nombre total de pixels (mégapixels approximés via ce produit).
    pub fn pixels(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    /// `true` si l'image atteint au moins la résolution `(min_w, min_h)`.
    pub fn at_least(self, min_w: u32, min_h: u32) -> bool {
        self.width >= min_w && self.height >= min_h
    }
}

/// Une œuvre d'art prête à être appliquée comme fond d'écran.
///
/// C'est le type pivot renvoyé par tous les [`crate::museums::MuseumProvider`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artwork {
    /// Identité stable, unique au sein d'un musée (ex. l'`objectID` du Met).
    pub id: String,
    /// Musée d'origine.
    pub museum: MuseumId,
    /// Titre de l'œuvre.
    pub title: String,
    /// Nom de l'artiste (peut être vide si inconnu).
    pub artist: String,
    /// Année ou période telle que fournie par le musée (ex. "1889").
    pub year: String,
    /// URL de l'image en haute définition à télécharger.
    pub image_url: String,
    /// Page officielle de l'œuvre sur le site du musée (bouton « En savoir plus »).
    pub source_url: String,
    /// Dimensions connues *avant* téléchargement, si le musée les expose.
    pub image_info: Option<ImageInfo>,
}

impl Artwork {
    /// Clé globale unique (`"met:436535"`), utilisée par l'historique et les favoris.
    pub fn global_id(&self) -> String {
        format!("{}:{}", serde_museum_key(self.museum), self.id)
    }

    /// Ligne de sous-titre pour la notification : « Vincent van Gogh — 1889 ».
    pub fn subtitle(&self) -> String {
        match (self.artist.is_empty(), self.year.is_empty()) {
            (false, false) => format!("{} — {}", self.artist, self.year),
            (false, true) => self.artist.clone(),
            (true, false) => self.year.clone(),
            (true, true) => self.museum.display_name().to_string(),
        }
    }
}

/// Renvoie la clé courte d'un musée telle que sérialisée (`"met"`, `"aic"`…).
fn serde_museum_key(m: MuseumId) -> &'static str {
    match m {
        MuseumId::Met => "met",
        MuseumId::Aic => "aic",
        MuseumId::Cleveland => "cleveland",
        MuseumId::Rijksmuseum => "rijksmuseum",
        MuseumId::Harvard => "harvard",
    }
}
