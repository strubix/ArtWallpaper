import "./styles.css";
import { api, imageSrc } from "./api";
import {
  type AppConfig,
  type ArtworkView,
  type MuseumId,
  MUSEUM_LABELS,
  KEYLESS_MUSEUMS,
} from "./types";

// --------------------------------------------------------------------------
// Utilitaires
// --------------------------------------------------------------------------

type Route = "home" | "discover" | "favorites" | "settings";

const NAV: { route: Route; label: string; icon: string }[] = [
  { route: "home", label: "Accueil", icon: "🖼️" },
  { route: "discover", label: "Découvrir", icon: "🧭" },
  { route: "favorites", label: "Favoris", icon: "♥" },
  { route: "settings", label: "Paramètres", icon: "⚙️" },
];

/** Échappe le texte pour une insertion HTML sûre. */
function esc(s: string): string {
  const div = document.createElement("div");
  div.textContent = s;
  return div.innerHTML;
}

/** Ligne « Artiste — Année » (repli sur le musée). */
function subtitle(v: ArtworkView): string {
  const a = v.artwork;
  if (a.artist && a.year) return `${a.artist} — ${a.year}`;
  if (a.artist) return a.artist;
  if (a.year) return a.year;
  return MUSEUM_LABELS[a.museum];
}

function setContent(html: string): HTMLElement {
  const c = document.querySelector<HTMLElement>("#content")!;
  c.innerHTML = html;
  return c;
}

function toast(message: string, kind: "info" | "error" = "info") {
  const t = document.createElement("div");
  t.className = `toast toast--${kind}`;
  t.textContent = message;
  document.body.appendChild(t);
  requestAnimationFrame(() => t.classList.add("toast--show"));
  setTimeout(() => {
    t.classList.remove("toast--show");
    setTimeout(() => t.remove(), 300);
  }, 3200);
}

// --------------------------------------------------------------------------
// Thème (mode sombre)
// --------------------------------------------------------------------------

function applyTheme(theme: "dark" | "light") {
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("theme", theme);
  const btn = document.querySelector<HTMLElement>("#theme-toggle");
  if (btn) btn.textContent = theme === "dark" ? "☀️" : "🌙";
}

function initTheme() {
  const saved = localStorage.getItem("theme") as "dark" | "light" | null;
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  applyTheme(saved ?? (prefersDark ? "dark" : "light"));
}

// --------------------------------------------------------------------------
// Vue : Accueil
// --------------------------------------------------------------------------

async function renderHome() {
  setContent(`<div class="loading">Chargement…</div>`);
  let current: ArtworkView | null = null;
  try {
    current = await api.getCurrent();
  } catch (e) {
    toast(`Erreur : ${e}`, "error");
  }

  if (!current) {
    setContent(`
      <section class="empty">
        <div class="empty__art">🖼️</div>
        <h2>Aucune œuvre pour l'instant</h2>
        <p>Découvrez votre première œuvre du jour et appliquez-la en fond d'écran.</p>
        <button class="btn btn--primary" id="fetch-first">Découvrir une œuvre</button>
      </section>`);
    document
      .querySelector("#fetch-first")!
      .addEventListener("click", () => fetchNext());
    return;
  }

  paintHome(current);
}

function paintHome(v: ArtworkView) {
  const a = v.artwork;
  const dims = a.imageInfo ? `${a.imageInfo.width} × ${a.imageInfo.height}` : "";
  setContent(`
    <section class="hero">
      <div class="hero__frame">
        <img class="hero__img" src="${esc(imageSrc(v))}" alt="${esc(a.title)}" />
      </div>
      <div class="hero__info">
        <span class="badge">${esc(MUSEUM_LABELS[a.museum])}</span>
        <h1 class="hero__title">${esc(a.title)}</h1>
        <p class="hero__subtitle">${esc(subtitle(v))}</p>
        ${dims ? `<p class="hero__dims">${esc(dims)} px</p>` : ""}
        <div class="hero__actions">
          <button class="btn btn--primary" id="next">Œuvre suivante</button>
          <button class="btn" id="download">Télécharger en HD</button>
          <button class="btn ${v.isFavorite ? "btn--fav-on" : ""}" id="fav">
            ${v.isFavorite ? "♥ Favori" : "♡ Ajouter aux favoris"}
          </button>
          <button class="btn btn--link" id="more">En savoir plus</button>
        </div>
      </div>
    </section>`);

  document.querySelector("#next")!.addEventListener("click", () => fetchNext());
  document
    .querySelector("#download")!
    .addEventListener("click", () => api.openExternal(a.imageUrl));
  document
    .querySelector("#more")!
    .addEventListener("click", () => api.openExternal(a.sourceUrl));
  document.querySelector("#fav")!.addEventListener("click", async () => {
    try {
      v.isFavorite = await api.toggleFavorite(a);
      paintHome(v);
    } catch (e) {
      toast(`Erreur : ${e}`, "error");
    }
  });
}

async function fetchNext() {
  const btn = document.querySelector<HTMLButtonElement>("#next, #fetch-first");
  if (btn) {
    btn.disabled = true;
    btn.textContent = "Recherche d'une œuvre…";
  }
  try {
    const v = await api.nextArtwork();
    paintHome(v);
    toast("Nouveau fond d'écran appliqué ✓");
  } catch (e) {
    toast(`Impossible de trouver une œuvre : ${e}`, "error");
    if (btn) {
      btn.disabled = false;
      btn.textContent = "Réessayer";
    }
  }
}

// --------------------------------------------------------------------------
// Vues : Découvrir & Favoris (galeries)
// --------------------------------------------------------------------------

function galleryCard(v: ArtworkView): string {
  const a = v.artwork;
  return `
    <article class="card" data-id="${esc(a.id)}">
      <div class="card__thumb">
        <img loading="lazy" src="${esc(imageSrc(v))}" alt="${esc(a.title)}" />
      </div>
      <div class="card__body">
        <h3 class="card__title">${esc(a.title)}</h3>
        <p class="card__sub">${esc(subtitle(v))}</p>
        <div class="card__actions">
          <button class="chip" data-act="more">En savoir plus</button>
          <button class="chip ${v.isFavorite ? "chip--fav" : ""}" data-act="fav">
            ${v.isFavorite ? "♥" : "♡"}
          </button>
        </div>
      </div>
    </article>`;
}

async function renderGallery(kind: "discover" | "favorites") {
  setContent(`<div class="loading">Chargement…</div>`);
  try {
    const items =
      kind === "discover" ? await api.listHistory() : await api.listFavorites();
    if (items.length === 0) {
      setContent(`
        <section class="empty">
          <div class="empty__art">${kind === "discover" ? "🧭" : "♥"}</div>
          <h2>${kind === "discover" ? "Historique vide" : "Aucun favori"}</h2>
          <p>${
            kind === "discover"
              ? "Les œuvres déjà affichées apparaîtront ici."
              : "Ajoutez des œuvres à vos favoris depuis l'accueil."
          }</p>
        </section>`);
      return;
    }
    const c = setContent(
      `<div class="grid">${items.map(galleryCard).join("")}</div>`,
    );
    wireGallery(c, items);
  } catch (e) {
    toast(`Erreur : ${e}`, "error");
  }
}

function wireGallery(container: HTMLElement, items: ArtworkView[]) {
  container.querySelectorAll<HTMLElement>(".card").forEach((card, i) => {
    const v = items[i];
    card.querySelectorAll<HTMLElement>("[data-act]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const act = btn.dataset.act;
        if (act === "more") {
          api.openExternal(v.artwork.sourceUrl);
        } else if (act === "fav") {
          try {
            v.isFavorite = await api.toggleFavorite(v.artwork);
            btn.classList.toggle("chip--fav", v.isFavorite);
            btn.textContent = v.isFavorite ? "♥" : "♡";
          } catch (e) {
            toast(`Erreur : ${e}`, "error");
          }
        }
      });
    });
  });
}

// --------------------------------------------------------------------------
// Vue : Paramètres
// --------------------------------------------------------------------------

async function renderSettings() {
  setContent(`<div class="loading">Chargement…</div>`);
  let cfg: AppConfig;
  try {
    cfg = await api.getConfig();
  } catch (e) {
    toast(`Erreur : ${e}`, "error");
    return;
  }

  const museumRows = (Object.keys(MUSEUM_LABELS) as MuseumId[])
    .map((id) => {
      const disabled = !KEYLESS_MUSEUMS.includes(id);
      const checked = cfg.enabledMuseums.includes(id);
      return `
        <label class="switch ${disabled ? "switch--disabled" : ""}">
          <input type="checkbox" data-museum="${id}" ${checked ? "checked" : ""} ${
            disabled ? "disabled" : ""
          }/>
          <span>${esc(MUSEUM_LABELS[id])}</span>
        </label>`;
    })
    .join("");

  setContent(`
    <section class="settings">
      <h1>Paramètres</h1>

      <fieldset class="panel">
        <legend>Changement quotidien</legend>
        <div class="field">
          <label for="dailyTime">Heure du changement</label>
          <input type="time" id="dailyTime" value="${esc(cfg.dailyTime)}" />
        </div>
        <label class="switch">
          <input type="checkbox" id="launchAtStartup" ${cfg.launchAtStartup ? "checked" : ""} />
          <span>Lancer ArtWallpaper au démarrage de la session</span>
        </label>
      </fieldset>

      <fieldset class="panel">
        <legend>Qualité des images</legend>
        <div class="field">
          <label for="quality">Résolution minimale</label>
          <select id="quality">
            <option value="fullhd" ${cfg.quality === "fullhd" ? "selected" : ""}>Full HD (1920 × 1080)</option>
            <option value="uhd4k" ${cfg.quality === "uhd4k" ? "selected" : ""}>4K (3840 × 2160)</option>
          </select>
        </div>
        <label class="switch">
          <input type="checkbox" id="landscapeOnly" ${cfg.landscapeOnly ? "checked" : ""} />
          <span>N'accepter que les images en paysage</span>
        </label>
      </fieldset>

      <fieldset class="panel">
        <legend>Stockage</legend>
        <div class="field">
          <label for="keepImages">Nombre d'images conservées</label>
          <input type="number" id="keepImages" min="1" max="1000" value="${cfg.keepImages}" />
        </div>
        <div class="field">
          <label for="cacheMaxMb">Taille maximale du cache (Mo)</label>
          <input type="number" id="cacheMaxMb" min="50" step="50" value="${cfg.cacheMaxMb}" />
        </div>
      </fieldset>

      <fieldset class="panel">
        <legend>Diversité</legend>
        <div class="field">
          <label for="noRepeatDays">Ne pas réafficher avant (jours)</label>
          <input type="number" id="noRepeatDays" min="0" max="3650" value="${cfg.noRepeatDays}" />
        </div>
      </fieldset>

      <fieldset class="panel">
        <legend>Musées activés</legend>
        ${museumRows}
      </fieldset>

      <div class="settings__actions">
        <button class="btn btn--primary" id="save">Enregistrer</button>
        <button class="btn" id="install-sched">Installer la tâche quotidienne</button>
      </div>
    </section>`);

  document.querySelector("#save")!.addEventListener("click", () => saveSettings(cfg));
  document.querySelector("#install-sched")!.addEventListener("click", async () => {
    try {
      await api.installScheduler();
      toast("Tâche quotidienne installée ✓");
    } catch (e) {
      toast(`Échec : ${e}`, "error");
    }
  });
}

async function saveSettings(prev: AppConfig) {
  const val = <T extends HTMLElement>(sel: string) =>
    document.querySelector<T>(sel)!;
  const museums: MuseumId[] = [];
  document
    .querySelectorAll<HTMLInputElement>("[data-museum]")
    .forEach((cb) => {
      if (cb.checked) museums.push(cb.dataset.museum as MuseumId);
    });

  const cfg: AppConfig = {
    ...prev,
    dailyTime: val<HTMLInputElement>("#dailyTime").value || "08:00",
    launchAtStartup: val<HTMLInputElement>("#launchAtStartup").checked,
    quality: val<HTMLSelectElement>("#quality").value as AppConfig["quality"],
    landscapeOnly: val<HTMLInputElement>("#landscapeOnly").checked,
    keepImages: Number(val<HTMLInputElement>("#keepImages").value),
    cacheMaxMb: Number(val<HTMLInputElement>("#cacheMaxMb").value),
    noRepeatDays: Number(val<HTMLInputElement>("#noRepeatDays").value),
    enabledMuseums: museums.length ? museums : KEYLESS_MUSEUMS,
  };

  try {
    await api.setConfig(cfg);
    toast("Paramètres enregistrés ✓");
  } catch (e) {
    toast(`Erreur : ${e}`, "error");
  }
}

// --------------------------------------------------------------------------
// Coquille & routage
// --------------------------------------------------------------------------

function navigate(route: Route) {
  document
    .querySelectorAll<HTMLElement>(".nav__item")
    .forEach((el) => el.classList.toggle("nav__item--active", el.dataset.route === route));

  switch (route) {
    case "home":
      renderHome();
      break;
    case "discover":
      renderGallery("discover");
      break;
    case "favorites":
      renderGallery("favorites");
      break;
    case "settings":
      renderSettings();
      break;
  }
}

function renderShell() {
  const app = document.querySelector<HTMLElement>("#app")!;
  app.innerHTML = `
    <aside class="nav">
      <div class="nav__brand">
        <span class="nav__logo">🎨</span>
        <span class="nav__name">ArtWallpaper</span>
      </div>
      <nav class="nav__list">
        ${NAV.map(
          (n) => `
          <button class="nav__item" data-route="${n.route}">
            <span class="nav__icon">${n.icon}</span>
            <span>${n.label}</span>
          </button>`,
        ).join("")}
      </nav>
      <button class="nav__theme" id="theme-toggle" title="Basculer le thème">🌙</button>
    </aside>
    <main id="content" class="content"></main>`;

  app.querySelectorAll<HTMLElement>(".nav__item").forEach((btn) => {
    btn.addEventListener("click", () => navigate(btn.dataset.route as Route));
  });
  app.querySelector("#theme-toggle")!.addEventListener("click", () => {
    const current = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
    applyTheme(current);
  });
}

// Point d'entrée.
renderShell();
initTheme();
navigate("home");
