// Verdant Stream — TMDB proxy (Cloudflare Worker, free tier).
//
// Why this exists: a static GitHub Pages site cannot hide a TMDB key —
// anything in the frontend is visible to every visitor. So the key lives
// HERE, as a Worker secret, and the site talks to this Worker instead of
// calling TMDB directly. The key never reaches the browser.
//
// Setup (5 minutes, free Cloudflare account):
//   1. dash.cloudflare.com → Workers & Pages → Create → paste this file.
//   2. Settings → Variables → Add variable: TMDB_API_KEY = your free TMDB
//      v3 key (themoviedb.org → Settings → API). Or: wrangler secret put TMDB_API_KEY
//   3. Deploy. Copy the Worker URL (https://<name>.<you>.workers.dev).
//   4. On the site → Settings → Proxy URL → paste the Worker URL.
//      Live TMDB search then works for every visitor, with no key in the site.
//
// Only GET requests to an allow-list of read-only TMDB paths are proxied.
// CORS allows only the live site (and localhost for testing).

const ALLOWED_ORIGINS = [
  "https://i7m7r8.github.io",
  "http://localhost:8000",
  "http://127.0.0.1:8000",
];

// TMDB paths the site is allowed to use (read-only).
const ALLOWED_PATHS = [
  /^\/3\/search\/multi$/,
  /^\/3\/trending\/(movie|tv)\/(day|week)$/,
  /^\/3\/movie\/\d+$/,
  /^\/3\/tv\/\d+$/,
];

function corsHeaders(origin) {
  return {
    "Access-Control-Allow-Origin": ALLOWED_ORIGINS.includes(origin) ? origin : "null",
    "Access-Control-Allow-Methods": "GET, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type",
    "Vary": "Origin",
  };
}

addEventListener("fetch", (event) => {
  event.respondWith(handle(event.request));
});

async function handle(request) {
  const origin = request.headers.get("Origin") || "";
  const headers = corsHeaders(origin);

  if (request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers });
  }
  if (request.method !== "GET") {
    return new Response(JSON.stringify({ error: "GET only" }), {
      status: 405,
      headers: { ...headers, "Content-Type": "application/json" },
    });
  }

  const url = new URL(request.url);
  const path = url.pathname;
  if (!ALLOWED_PATHS.some((re) => re.test(path))) {
    return new Response(JSON.stringify({ error: "path not allowed" }), {
      status: 403,
      headers: { ...headers, "Content-Type": "application/json" },
    });
  }

  const key = TMDB_API_KEY; // Worker secret — never committed, never sent to browsers.
  if (!key) {
    return new Response(JSON.stringify({ error: "TMDB_API_KEY secret not set on this Worker" }), {
      status: 503,
      headers: { ...headers, "Content-Type": "application/json" },
    });
  }

  const upstream = new URL("https://api.themoviedb.org" + path);
  for (const [k, v] of url.searchParams) upstream.searchParams.set(k, v);
  upstream.searchParams.set("api_key", key);

  const res = await fetch(upstream.toString(), {
    headers: { Accept: "application/json" },
  });
  const body = await res.text();
  return new Response(body, {
    status: res.status,
    headers: { ...headers, "Content-Type": "application/json", "Cache-Control": "public, max-age=300" },
  });
}
