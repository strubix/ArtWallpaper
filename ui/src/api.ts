// Fine couche d'accès aux commandes Tauri + résolution des sources d'image.

import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { AppConfig, Artwork, ArtworkView } from "./types";

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),
  setConfig: (config: AppConfig) => invoke<void>("set_config", { config }),
  getCurrent: () => invoke<ArtworkView | null>("get_current"),
  nextArtwork: () => invoke<ArtworkView>("next_artwork"),
  listHistory: () => invoke<ArtworkView[]>("list_history"),
  listFavorites: () => invoke<ArtworkView[]>("list_favorites"),
  toggleFavorite: (artwork: Artwork) =>
    invoke<boolean>("toggle_favorite", { artwork }),
  installScheduler: () => invoke<void>("install_scheduler"),
  uninstallScheduler: () => invoke<void>("uninstall_scheduler"),
  openExternal: (url: string) => openUrl(url),
};

/**
 * Source affichable pour l'`<img>` : fichier local du cache converti en URL
 * `asset://` si présent, sinon repli sur l'URL distante haute définition.
 */
export function imageSrc(view: ArtworkView): string {
  if (view.imagePath) {
    return convertFileSrc(view.imagePath);
  }
  return view.artwork.imageUrl;
}
