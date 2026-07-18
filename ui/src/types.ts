// Types miroir des structures Rust sérialisées (camelCase).

export type MuseumId = "met" | "aic" | "cleveland" | "rijksmuseum" | "harvard";
export type QualityProfile = "fullhd" | "uhd4k";

export interface ImageInfo {
  width: number;
  height: number;
}

export interface Artwork {
  id: string;
  museum: MuseumId;
  title: string;
  artist: string;
  year: string;
  imageUrl: string;
  sourceUrl: string;
  imageInfo: ImageInfo | null;
}

export interface ArtworkView {
  artwork: Artwork;
  imagePath: string | null;
  isFavorite: boolean;
  shownAt: string | null;
}

export interface ApiKeys {
  rijksmuseum: string | null;
  harvard: string | null;
}

export interface AppConfig {
  dailyTime: string;
  keepImages: number;
  cacheMaxMb: number;
  quality: QualityProfile;
  landscapeOnly: boolean;
  noRepeatDays: number;
  enabledMuseums: MuseumId[];
  styles: string[];
  launchAtStartup: boolean;
  apiKeys: ApiKeys;
  maxSelectionAttempts: number;
}

/** Libellés lisibles des musées. */
export const MUSEUM_LABELS: Record<MuseumId, string> = {
  met: "The Metropolitan Museum of Art",
  aic: "Art Institute of Chicago",
  cleveland: "Cleveland Museum of Art",
  rijksmuseum: "Rijksmuseum (clé requise)",
  harvard: "Harvard Art Museums (clé requise)",
};

/** Musées disponibles sans clé API (activables immédiatement). */
export const KEYLESS_MUSEUMS: MuseumId[] = ["met", "aic", "cleveland"];
