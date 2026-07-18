//! Téléchargement d'images en flux et lecture de leurs dimensions.

use crate::error::{AppError, Result};
use crate::model::ImageInfo;
use futures_util::StreamExt;
use std::path::Path;
use tokio::io::AsyncWriteExt;

/// Télécharge `url` vers `dest` en écrivant les octets au fil de l'eau
/// (empreinte mémoire minimale, même pour une image 4K).
///
/// Le fichier parent est créé si nécessaire. En cas d'erreur en cours de route,
/// le fichier partiel est supprimé pour ne pas polluer le cache.
pub async fn download_to_file(client: &reqwest::Client, url: &str, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| AppError::io(parent, e))?;
    }

    let response = client.get(url).send().await?.error_for_status()?;
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| AppError::io(dest, e))?;

    let mut stream = response.bytes_stream();
    let result = async {
        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            file.write_all(&bytes)
                .await
                .map_err(|e| AppError::io(dest, e))?;
        }
        file.flush().await.map_err(|e| AppError::io(dest, e))?;
        Ok::<(), AppError>(())
    }
    .await;

    if result.is_err() {
        // Nettoie le fichier partiel ; on ignore l'erreur de suppression.
        let _ = tokio::fs::remove_file(dest).await;
    }
    result
}

/// Lit les dimensions d'une image sans la décoder entièrement (lecture d'en-tête).
pub fn read_image_info(path: &Path) -> Result<ImageInfo> {
    let (w, h) = image::image_dimensions(path)?;
    Ok(ImageInfo::new(w, h))
}
