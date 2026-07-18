//! # artwallpaper-core
//!
//! Cœur métier **portable** d'ArtWallpaper : sélection d'œuvres d'art de musées
//! publics, filtrage qualité, diversité/anti-répétition, cache auto-nettoyé et
//! moteur quotidien. Tout est indépendant de l'OS *sauf* le module
//! [`wallpaper`], seul endroit spécifique à la plateforme.
//!
//! ## Organisation
//!
//! - [`model`] — types de domaine ([`model::Artwork`]…).
//! - [`config`] — configuration JSON et chemins par OS.
//! - [`museums`] — fournisseurs (Met, AIC, Cleveland) derrière un trait extensible.
//! - [`quality`] — filtre HD/paysage.
//! - [`download`] — téléchargement en flux + lecture des dimensions.
//! - [`history`] / [`favorites`] — persistance (diversité, bonus favoris).
//! - [`cache`] — rétention automatique du disque.
//! - [`selection`] — orchestration testable de la sélection.
//! - [`wallpaper`] — pose du fond (Windows/macOS/Linux).
//! - [`engine`] — cycle quotidien de bout en bout.

pub mod cache;
pub mod config;
pub mod download;
pub mod engine;
pub mod error;
pub mod favorites;
pub mod history;
pub mod model;
pub mod museums;
pub mod quality;
pub mod scheduler;
pub mod selection;
pub mod wallpaper;

pub use error::{AppError, Result};
