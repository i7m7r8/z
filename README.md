# Verdant Stream — static site, written in Rust

Movies, TV series and live TV channels in one dark-green, natural-vibe
catalog. Static only: no server, no database. Host it free on GitHub Pages.

Live: https://i7m7r8.github.io/z/ — repo: https://github.com/i7m7r8/z

## How it works

* `src/main.rs` is the whole site generator (Rust, std only, no crates).
  `cargo run` writes the finished site to `dist/`:
  `index.html`, `styles.css`, `app.js`.
* `dist/` is what GitHub Pages serves. The workflow in
  `.github/workflows/pages.yml` runs `cargo run` on every push to `main`
  and publishes `dist/`.
* Posters come from TMDB's public image CDN (`image.tmdb.org`, no key
  needed for images), so the built-in catalog looks real with no key.
* `tools/fetch_tmdb.py` bakes fresh trending titles into `dist/tmdb.json`
  at build time when a key is available (see below). The site loads and
  merges that file on start.

## TMDB — there is no public key

TMDB themselves say it: there is no public API key, and the API is free
for non-commercial use with a personal key. Any site using a "public" key
is using somebody else's leaked key, which can be revoked at any time.

Get a free key in 2 minutes: themoviedb.org → sign up → Settings → API
→ create a v3 API key. Then either:

* **Auto-updating site (recommended):** repo → Settings → Secrets and
  variables → Actions → New repository secret, name `TMDB_API_KEY`,
  value the key. Every push then bakes fresh trending titles into the
  site. Visitors never see a key prompt.
* **Live search in your browser:** open the site → Settings → paste the
  key. Stored only in your browser's `localStorage`, sent only to
  `api.themoviedb.org`.

Without any key the site still works: search and browsing use the
built-in catalog with real TMDB posters.

## Search — two modes

* **TMDB** — searches TMDB directly (movies + TV, `search/multi`) when a
  key is set in Settings, otherwise the built-in catalog.
* **All sources** — searches the built-in catalog *and* TMDB together,
  de-duplicated, each result labelled with its source.

## Where to watch (sources)

Each title opens a detail view with a **Where to watch** button. It links
to that title's TMDB watch page, which lists the legal streamers for it
(Netflix, Prime Video, etc., via JustWatch data). The site does not host
or embed video, and it does not wire in unlicensed sources such as
vidsrc or MovieBox-style scrapers: those streams are unlicensed, and
adding them would get this repo DMCA'd and the Pages site taken down.
New sources may only be added as legal providers, in the same shape as
the TMDB watch link.

Live TV is a channel guide only; playback is added per-channel from a
legal provider, never as an embedded unlicensed stream.

## Run locally

```sh
cargo run
# then open dist/index.html, or:
python3 -m http.server -d dist 8000
# bake fresh TMDB data locally (needs a key):
TMDB_API_KEY=<key> python3 tools/fetch_tmdb.py
```

## Deploy to GitHub Pages

Already live. The workflow deploys on every push to `main`.
Repo → Settings → Pages → Source: **GitHub Actions**.

## Rename the site

Change `SITE_NAME` in `src/main.rs`, run `cargo run` again.

## Later: the app

The same catalog + TMDB search shape is what the app will reuse:
same catalog JSON shape, same two search modes, same TMDB key
storage. Keep the site stable first, then build the app against it.
