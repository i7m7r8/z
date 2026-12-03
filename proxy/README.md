# TMDB proxy — Cloudflare Worker (free)

A static GitHub Pages site cannot hide a TMDB key: anything in the
frontend is visible to every visitor. So the key lives in this Worker
as a secret, and the site calls the Worker instead of TMDB directly.

## Deploy (free Cloudflare account, ~5 minutes)

Dashboard way (no terminal):

1. Sign up / sign in at https://dash.cloudflare.com/
2. Workers & Pages → Create → Worker → paste the contents of
   `worker.js` → Deploy.
3. Worker → Settings → Variables → Add variable:
   name `TMDB_API_KEY`, value your free TMDB v3 key
   (themoviedb.org → Settings → API). Save and redeploy.
4. Copy the Worker URL, e.g. `https://verdant-tmdb-proxy.<you>.workers.dev`

CLI way:

```sh
npm i -g wrangler
wrangler secret put TMDB_API_KEY   # paste the key when asked
wrangler deploy
```

## Connect the site

Open https://i7m7r8.github.io/z/ → Settings → Proxy URL → paste the
Worker URL → Save. Live TMDB search then works for every visitor, and
the key is nowhere in the site or the repo.

## What the Worker allows

* Only `GET` requests, only read-only TMDB paths: search/multi,
  trending movie/tv, movie and TV details.
* CORS only for `https://i7m7r8.github.io` (and localhost for testing).
* The key is read from the Worker secret `TMDB_API_KEY` at runtime.
  It is never committed and never sent to browsers.

If the secret is missing, the Worker answers 503 with a plain error
telling you so — the site then falls back to its built-in catalog.
