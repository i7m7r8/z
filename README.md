# Verdant Stream — static site, written in Rust

Movies, TV series and live TV channels in one dark-green, natural-vibe
catalog. Static only: no server, no database. Host it free on GitHub Pages.

## How it works

* `src/main.rs` is the whole site generator (Rust, std only, no crates).
  `cargo run` writes the finished site to `dist/`:
  `index.html`, `styles.css`, `app.js`.
* `dist/` is what GitHub Pages serves. The workflow in
  `.github/workflows/pages.yml` runs `cargo run` on every push to `main`
  and publishes `dist/`.
* Posters and metadata come from **TMDB** (the legal metadata API).
  The site ships with a small built-in sample catalog so it looks and
  works with no key at all. With a TMDB key it searches TMDB live.

## Search — two modes

* **TMDB** — searches TMDB directly (movies + TV, `search/multi`).
* **All sources** — searches the local catalog *and* TMDB together,
  de-duplicated, each result labelled with its source. This is the
  plug-in point for more sources later: add a new source only as a
  `Source` in `app.js` that returns `{ title, kind, year, source }`.
  Only legal sources belong here (TMDB, and the watch-provider links
  TMDB returns). No scraped pirate / MovieBox-style source is wired
  in, and none should be added — it would get the repo and the Pages
  site taken down.

## TMDB key (free)

1. Create an account at https://www.themoviedb.org/ , Settings → API →
   create an API key (v3 auth).
2. Open the site → **Settings** → paste the key. It is stored only in
   your browser's `localStorage`, never sent anywhere except
   `api.themoviedb.org`.
3. Without a key, search still works on the built-in catalog.

## Run locally

```sh
cargo run
# then open dist/index.html, or:
python3 -m http.server -d dist 8000
```

## Deploy to GitHub Pages

1. Create a repo (suggested name: `verdant-stream`), push this folder.
2. Repo → Settings → Pages → Source: **GitHub Actions**.
3. Push to `main` — the workflow builds and publishes.
   Your site will be at `https://<you>.github.io/verdant-stream/`

## Rename the site

Change `SITE_NAME` in `src/main.rs`, run `cargo run` again.

## Later: the app

The same catalog + TMDB search shape is what the app will reuse:
same `CATALOG` JSON shape, same two search modes, same TMDB key
storage. Keep the site stable first, then build the app against it.
