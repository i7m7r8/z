//! Verdant Stream — static site generator.
//! `cargo run` writes the site to `dist/` (index.html, styles.css, app.js).
//! Rust std only. No server, no database. GitHub Pages serves `dist/`.
//!
//! Data: a built-in catalog with real TMDB posters (image.tmdb.org, public
//! CDN, no key needed for images) so the site looks real with no key at all.
//! With a free TMDB key, two more things switch on:
//!   * build time (Solution 2): the Pages workflow runs tools/fetch_tmdb.py
//!     with the TMDB_API_KEY repo secret and bakes fresh trending titles
//!     into dist/tmdb.json, which the site loads and merges in.
//!   * live (Solution 1): proxy/worker.js is a free Cloudflare Worker that
//!     holds the key as a secret; paste its URL in Settings → Proxy URL and
//!     live TMDB search works for every visitor, key nowhere in the site.
//!   * in the browser: paste a key in Settings for direct live TMDB search.
//! There is no public TMDB key (TMDB says so themselves) — any site using
//! one is using somebody else's leaked key. A free key takes 2 minutes:
//! themoviedb.org → Settings → API.
//! Keyless live search: TVmaze (api.tvmaze.com, free, no key, CORS-enabled)
//! powers live TV search in All-sources mode with no key at all.
//!
//! Playback: this site lists WHERE to watch (TMDB watch-provider pages,
//! i.e. legal streamers) — it does not embed unlicensed streams. vidsrc /
//! MovieBox-style sources are unlicensed; wiring them in would get the repo
//! DMCA'd and the Pages site taken down.

use std::fs;
use std::path::Path;

const SITE_NAME: &str = "Verdant Stream";

const HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Verdant Stream — Movies, TV &amp; Live TV</title>
<meta name="description" content="Movies, TV series and live TV channels in one dark-green, natural-vibe catalog. Metadata and posters via TMDB.">
<link rel="stylesheet" href="styles.css">
</head>
<body>
<header class="top">
  <div class="brand"><span class="leaf" aria-hidden="true">&#127811;</span><div><h1>Verdant Stream</h1><p>Movies &middot; TV series &middot; Live TV</p></div></div>
  <button id="settingsBtn" class="btn ghost" type="button">Settings &middot; TMDB key</button>
</header>

<section class="hero">
  <div class="hero-body">
    <span class="badge">Featured</span>
    <h2>Dune: Part Two</h2>
    <p class="hero-meta">2024 &middot; Sci-Fi &middot; ★ 8.3</p>
    <p class="hero-ov">Paul Atreides unites with the Fremen and walks the path toward revenge against the houses that destroyed his family.</p>
    <div class="hero-actions">
      <button class="btn" type="button" data-detail="693134">Details</button>
      <a class="btn ghost" href="https://www.themoviedb.org/movie/693134/watch" target="_blank" rel="noopener">Where to watch</a>
    </div>
  </div>
</section>

<section class="searchwrap">
  <div class="searchbar">
    <input id="q" type="search" placeholder="Search a movie, series or channel&hellip;" autocomplete="off">
    <div class="modes" role="group" aria-label="Search mode">
      <button id="modeTmdb" class="mode active" type="button">TMDB</button>
      <button id="modeAll" class="mode" type="button">All sources</button>
    </div>
    <button id="go" class="btn" type="button">Search</button>
  </div>
  <p id="searchHint" class="hint">Search works with no key — it searches the built-in catalog, and TV search also goes live to TVmaze (keyless). Add a free TMDB key, or a proxy URL, in Settings for live TMDB search. All sources searches the catalog, TMDB and TVmaze together.</p>
  <p id="keyNote" class="hint warn"></p>
  <p id="tmdbNote" class="hint"></p>
</section>

<nav class="tabs" aria-label="Sections">
  <button class="tab active" data-tab="movies" type="button">Movies</button>
  <button class="tab" data-tab="tv" type="button">TV Series</button>
  <button class="tab" data-tab="live" type="button">Live TV</button>
  <button class="tab" data-tab="mylist" type="button">My List</button>
  <button class="tab" data-tab="results" type="button">Search results</button>
</nav>

<main>
  <section id="panel-movies" class="panel">
    <h3>Trending movies</h3>
    <div id="chips-movies" class="chips"></div>
    <div id="grid-movies" class="grid"></div>
  </section>
  <section id="panel-tv" class="panel hidden"><h3>TV series</h3><div id="grid-tv" class="grid"></div></section>
  <section id="panel-live" class="panel hidden"><h3>Live TV channels</h3>
    <p class="hint">Channels are listed as a guide. Live playback is added per-channel from a legal provider only — no stream URL is embedded here yet.</p>
    <div id="grid-live" class="grid"></div></section>
  <section id="panel-mylist" class="panel hidden"><h3>My List</h3><p class="hint">Saved on this device only. Tap a title, then Save to My List.</p><div id="grid-mylist" class="grid"></div></section>
  <section id="panel-results" class="panel hidden"><h3>Search results</h3><p id="resultsMeta" class="hint">Type something above and press Search.</p><div id="grid-results" class="grid"></div></section>
</main>

<footer>
  <p>Metadata &amp; posters via <a href="https://www.themoviedb.org/" rel="noopener">TMDB</a> — this product uses the TMDB API but is not endorsed or certified by TMDB. “Where to watch” links go to legal providers listed by TMDB.</p>
  <p>Built with Rust &middot; static site &middot; GitHub Pages ready.</p>
</footer>

<dialog id="detailDlg"><div id="detailBody"></div></dialog>

<dialog id="settingsDlg">
  <form method="dialog">
    <h3>TMDB API key</h3>
    <p>Free from themoviedb.org &rarr; Settings &rarr; API. Stored only in this browser. There is no public TMDB key — a free personal key is the way.</p>
    <input id="keyInput" type="password" placeholder="Paste v3 API key" autocomplete="off">
    <h3>Proxy URL (optional)</h3>
    <p>If the Cloudflare Worker proxy (see proxy/) is deployed, paste its URL here instead of a key — live TMDB search then works with no key in the browser.</p>
    <input id="proxyInput" type="url" placeholder="https://verdant-tmdb-proxy.<you>.workers.dev" autocomplete="off">
    <div class="row"><button id="saveKey" class="btn" type="button">Save key</button><button class="btn ghost" type="button" id="closeDlg">Close</button></div>
    <p id="keyStatus" class="hint"></p>
  </form>
</dialog>

<script src="app.js"></script>
</body>
</html>
"##;

const CSS: &str = r##"/* Verdant Stream — dark green, natural vibe */
:root{
  --bg:#0a1f14; --bg2:#0d2718; --panel:#12291d; --panel2:#163423;
  --line:#1e4630; --text:#e9f5ec; --muted:#a7bfae; --faint:#7fa08a;
  --leaf:#4ade80; --leaf2:#86efac; --moss:#22c55e; --gold:#d9f99d;
  --radius:16px;
}
*{box-sizing:border-box}
body{margin:0;background:linear-gradient(#0a1f14,#08170f);color:var(--text);font-family:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;line-height:1.5}
a{color:var(--leaf2)}
.top{display:flex;justify-content:space-between;align-items:center;gap:12px;padding:18px 22px;max-width:1100px;margin:0 auto}
.brand{display:flex;gap:12px;align-items:center}
.leaf{font-size:34px}
.brand h1{margin:0;font-size:22px}
.brand p{margin:0;color:var(--muted);font-size:13px}
.hero{max-width:1100px;margin:0 auto;padding:0 22px}
.hero-body{position:relative;border-radius:20px;overflow:hidden;padding:56px 28px 28px;min-height:300px;display:flex;flex-direction:column;justify-content:flex-end;background:linear-gradient(0deg,#08170f 8%,#08170f88 55%,#08170f33),url("https://image.tmdb.org/t/p/w1280/xOMo8BRK7PfcJv9JCnx7s5hj0PX.jpg") center/cover}
.hero h2{font-size:clamp(30px,5vw,46px);line-height:1.05;margin:10px 0 4px}
.hero-meta{color:var(--leaf2);font-weight:600;margin:0}
.hero-ov{color:#d6e8da;max-width:560px;margin:8px 0 16px}
.hero-actions{display:flex;gap:10px;flex-wrap:wrap}
.badge{align-self:flex-start;background:var(--moss);color:#04150a;font-weight:700;font-size:12px;border-radius:999px;padding:4px 12px}
.searchwrap{max-width:1100px;margin:0 auto;padding:18px 22px 0}
.searchbar{display:flex;gap:8px;flex-wrap:wrap}
.searchbar input{flex:1;min-width:220px;padding:13px 16px;border-radius:999px;border:1px solid var(--line);background:#0c2317;color:var(--text);font-size:16px;outline:none}
.searchbar input:focus{border-color:var(--leaf)}
.modes{display:flex;background:#0c2317;border:1px solid var(--line);border-radius:999px;padding:3px}
.mode{border:0;background:transparent;color:var(--muted);padding:9px 14px;border-radius:999px;cursor:pointer;font-weight:600}
.mode.active{background:var(--moss);color:#04150a}
.btn{background:var(--moss);color:#04150a;border:0;border-radius:999px;padding:12px 20px;font-weight:700;cursor:pointer;text-decoration:none;display:inline-block}
.btn.ghost{background:#0c2317cc;color:var(--leaf2);border:1px solid var(--line)}
.hint{color:var(--muted);font-size:13px}
.hint.warn{color:var(--gold)}
.tabs{display:flex;gap:8px;flex-wrap:wrap;max-width:1100px;margin:0 auto;padding:14px 22px 0}
.tab{border:1px solid var(--line);background:var(--panel);color:var(--text);padding:10px 18px;border-radius:999px;cursor:pointer;font-weight:600}
.tab.active{background:var(--leaf);color:#04150a;border-color:var(--leaf)}
main{max-width:1100px;margin:0 auto;padding:10px 22px 30px}
.panel h3{font-size:20px;margin:18px 0 12px}
.chips{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:14px}
.chip{border:1px solid var(--line);background:var(--panel);color:var(--text);padding:6px 14px;border-radius:999px;cursor:pointer;font-size:13px;font-weight:600}
.chip.active{background:var(--leaf);color:#04150a;border-color:var(--leaf)}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(160px,1fr));gap:14px}
.card{background:linear-gradient(180deg,var(--panel2),var(--panel));border:1px solid var(--line);border-radius:var(--radius);overflow:hidden;cursor:pointer;text-align:left;padding:0;color:var(--text);font:inherit}
.card img{width:100%;aspect-ratio:2/3;object-fit:cover;display:block;background:#0c2317}
.card .body{padding:10px 12px 12px}
.card h4{margin:0 0 4px;font-size:15px}
.meta{color:var(--muted);font-size:13px;margin:0}
.rate{position:absolute;top:8px;left:8px;background:#04150acc;color:var(--gold);font-weight:700;font-size:13px;border-radius:999px;padding:3px 9px}
.poster-wrap{position:relative}
.src{display:inline-block;margin-top:8px;font-size:12px;color:var(--gold);border:1px solid var(--line);border-radius:999px;padding:2px 8px}
.cover{height:150px;display:flex;align-items:flex-end;padding:12px;background:linear-gradient(135deg,#166534,#14532d 55%,#052e16);font-size:34px}
.cover span{background:#00000055;border-radius:10px;padding:2px 8px}
.live-dot{color:#f87171}
.hidden{display:none}
footer{max-width:1100px;margin:0 auto;padding:0 22px 34px;color:var(--faint);font-size:13px}
dialog{background:var(--panel);color:var(--text);border:1px solid var(--line);border-radius:16px;padding:0;max-width:640px;width:92%}
dialog::backdrop{background:#000000aa}
.detail{display:flex;gap:18px;padding:20px;flex-wrap:wrap}
.detail img{width:180px;border-radius:12px}
.detail .info{flex:1;min-width:220px}
.detail h3{margin:0 0 6px;font-size:22px}
.detail .ov{color:#d6e8da}
.detail .row{display:flex;gap:8px;flex-wrap:wrap;margin-top:14px}
#settingsDlg{padding:20px;max-width:420px}
#settingsDlg input{width:100%;padding:11px;border-radius:10px;border:1px solid var(--line);background:#0c2317;color:var(--text);margin:8px 0}
.row{display:flex;gap:8px}
@media (max-width:600px){.top{flex-wrap:wrap}.hero-body{min-height:260px;padding:40px 18px 18px}.detail img{width:130px}}
"##;

const JS: &str = r##"// Verdant Stream — client logic. No build step, no tracker.
// CATALOG: built-in titles with real TMDB posters (image.tmdb.org is a
// public CDN, no key needed for images), so the site looks real with no key.
// Optional: dist/tmdb.json, baked at build time by tools/fetch_tmdb.py when
// the TMDB_API_KEY repo secret exists, is merged in on load (fresh trending).
// Live TMDB search needs a free personal key in Settings (localStorage only).
const IMG = "https://image.tmdb.org/t/p/w500";
const CATALOG = [
  {title:"Dune: Part Two", kind:"movie", year:2024, rating:8.3, genre:"Sci-Fi", overview:"Paul Atreides unites with the Fremen and walks the path toward revenge against the houses that destroyed his family.", poster:IMG+"/1pdfLvkbY9ohJlCjQH2CZjjYVvJ.jpg", tmdb:693134, source:"Catalog"},
  {title:"Interstellar", kind:"movie", year:2014, rating:8.4, genre:"Sci-Fi", overview:"Explorers travel through a wormhole in search of a new home for humanity as Earth dies.", poster:IMG+"/gEU2QniE6E77NI6lCU6MxlNBvIx.jpg", tmdb:157336, source:"Catalog"},
  {title:"The Shawshank Redemption", kind:"movie", year:1994, rating:8.7, genre:"Drama", overview:"A banker sentenced to life at Shawshank prison forms an unlikely friendship and holds onto hope.", poster:IMG+"/9cqNxx0GxF0bflZmeSMuL5tnGzr.jpg", tmdb:278, source:"Catalog"},
  {title:"Parasite", kind:"movie", year:2019, rating:8.5, genre:"Thriller", overview:"A poor family cons its way into the home of a wealthy household, with consequences nobody planned.", poster:IMG+"/7IiTTgloJzvGI1TAYymCfbfl3vT.jpg", tmdb:496243, source:"Catalog"},
  {title:"Spirited Away", kind:"movie", year:2001, rating:8.5, genre:"Animation", overview:"A girl wanders into a bathhouse for spirits and must work there to free her transformed parents.", poster:IMG+"/39wmItIWsg5sZMyRUHLkWBcuVCM.jpg", tmdb:129, source:"Catalog"},
  {title:"Inception", kind:"movie", year:2010, rating:8.4, genre:"Sci-Fi", overview:"A thief who steals secrets from dreams is offered one last job: plant an idea instead.", poster:IMG+"/9gk7adHYeDvHkCSEqAvQNLV5Uge.jpg", tmdb:27205, source:"Catalog"},
  {title:"The Dark Knight", kind:"movie", year:2008, rating:8.5, genre:"Action", overview:"Batman faces the Joker, a criminal who wants to plunge Gotham into anarchy.", poster:IMG+"/qJ2tW6WMUDux911r6m7haRef0WH.jpg", tmdb:155, source:"Catalog"},
  {title:"Avengers: Endgame", kind:"movie", year:2019, rating:8.3, genre:"Action", overview:"The surviving Avengers assemble for a final stand to undo Thanos and restore the vanished.", poster:IMG+"/or06FN3Dka5tukK1e9sl16pB3iy.jpg", tmdb:299534, source:"Catalog"},
  {title:"Joker", kind:"movie", year:2019, rating:8.1, genre:"Drama", overview:"A failed comedian's isolation and contempt push him down a path toward infamy in Gotham.", poster:IMG+"/udDclJoHjfjb8Ekgsd4FDteOkCU.jpg", tmdb:475557, source:"Catalog"},
  {title:"Titanic", kind:"movie", year:1997, rating:7.9, genre:"Romance", overview:"A penniless artist and an engaged aristocrat fall in love aboard the ill-fated RMS Titanic.", poster:IMG+"/9xjZS2rlVxm8SFx8kPC3aIGCOYQ.jpg", tmdb:597, source:"Catalog"},
  {title:"Avatar", kind:"movie", year:2009, rating:7.6, genre:"Sci-Fi", overview:"A paraplegic Marine on Pandora is torn between his mission and the Na'vi world he comes to love.", poster:IMG+"/jRXYjXNq0Cs2TcJjLkki24MLp7u.jpg", tmdb:19995, source:"Catalog"},
  {title:"Coco", kind:"movie", year:2017, rating:8.2, genre:"Animation", overview:"Miguel journeys to the Land of the Dead to unlock his family's history and his musical dream.", poster:IMG+"/gGEsBPAijhVUFoiNpgZXqRVWJt2.jpg", tmdb:354912, source:"Catalog"},
  {title:"Toy Story", kind:"movie", year:1995, rating:8.0, genre:"Animation", overview:"Woody the cowboy feels threatened when flashy new toy Buzz Lightyear arrives in Andy's room.", poster:IMG+"/uXDfjJbdP4ijW5hWSBrPrlKpxab.jpg", tmdb:862, source:"Catalog"},
  {title:"Pulp Fiction", kind:"movie", year:1994, rating:8.5, genre:"Crime", overview:"The lives of two hitmen, a boxer and a gangster's wife intertwine in tales of violence and redemption.", poster:IMG+"/d5iIlFn5s0ImszYzBPb8JPIfbXD.jpg", tmdb:680, source:"Catalog"},
  {title:"Forrest Gump", kind:"movie", year:1994, rating:8.5, genre:"Drama", overview:"A kind-hearted man with a low IQ drifts through decades of American history, changing lives as he goes.", poster:IMG+"/arw2vcBveWOVZr6pxd9XTd1TdQa.jpg", tmdb:13, source:"Catalog"},
  {title:"Gladiator", kind:"movie", year:2000, rating:8.2, genre:"Action", overview:"A betrayed Roman general fights his way through the arena toward vengeance.", poster:IMG+"/ty8TGRuvJLPUmAR1H1nRIsgwvim.jpg", tmdb:98, source:"Catalog"},
  {title:"The Matrix", kind:"movie", year:1999, rating:8.2, genre:"Sci-Fi", overview:"A hacker discovers reality is a simulation and joins the rebellion against its machine rulers.", poster:IMG+"/f89U3ADr1oiB1s9GkdPOEpXUk5H.jpg", tmdb:603, source:"Catalog"},
  {title:"Oppenheimer", kind:"movie", year:2023, rating:8.1, genre:"Drama", overview:"The story of J. Robert Oppenheimer and the creation of the atomic bomb.", poster:IMG+"/8Gxv8gSFCU0XGDykEGv7zR1n2ua.jpg", tmdb:872585, source:"Catalog"},
  {title:"John Wick: Chapter 4", kind:"movie", year:2023, rating:7.7, genre:"Action", overview:"John Wick fights his way out from under the High Table with a price on his head.", poster:IMG+"/vZloFAK7NmvMGKE7VkF5UHaz0I.jpg", tmdb:603692, source:"Catalog"},
  {title:"Spider-Man: Across the Spider-Verse", kind:"movie", year:2023, rating:8.4, genre:"Animation", overview:"Miles Morales catapults across the Multiverse and clashes with a society of Spider-People.", poster:IMG+"/8Vt6mWEReuy4Of61Lnj5Xj704m8.jpg", tmdb:569094, source:"Catalog"},
  {title:"Dune", kind:"movie", year:2021, rating:7.8, genre:"Sci-Fi", overview:"Paul Atreides, a gifted young man, must travel to the desert planet Arrakis to ensure his family's future.", poster:IMG+"/d5NXSklXo0qyIYkgV94XAgMIckC.jpg", tmdb:438631, source:"Catalog"},
  {title:"Breaking Bad", kind:"tv", year:2008, rating:8.9, genre:"Drama", overview:"A chemistry teacher turned meth cook descends into the criminal underworld to secure his family.", poster:IMG+"/ggFHVNu6YYI5L9pCfOacjizRGt.jpg", tmdb:1396, source:"Catalog"},
  {title:"Stranger Things", kind:"tv", year:2016, rating:8.6, genre:"Sci-Fi", overview:"A boy's disappearance in a small town exposes secret experiments and a parallel dimension.", poster:IMG+"/49WJfeN0moxb9IPfGn8AIqMGskD.jpg", tmdb:66732, source:"Catalog"},
  {title:"The Witcher", kind:"tv", year:2019, rating:8.1, genre:"Fantasy", overview:"Geralt of Rivia, a monster hunter for hire, struggles to find his place in a brutal world.", poster:IMG+"/7vjaCdMw15FEbXyLQTVa04URsPm.jpg", tmdb:71912, source:"Catalog"},
  {title:"Money Heist", kind:"tv", year:2017, rating:8.2, genre:"Crime", overview:"A criminal mastermind known as the Professor plans the biggest heist in recorded history.", poster:IMG+"/reEMJA1uzscCbkpeRJeTT2bjqUp.jpg", tmdb:71446, source:"Catalog"},
  {title:"The Office", kind:"tv", year:2005, rating:8.7, genre:"Comedy", overview:"A mockumentary on the everyday lives of office employees in Scranton, Pennsylvania.", poster:IMG+"/qWnJzyZhyy74gjpSjIXWmuk0ifX.jpg", tmdb:2316, source:"Catalog"},
  {title:"Friends", kind:"tv", year:1994, rating:8.8, genre:"Comedy", overview:"Six friends navigate work, love and life in Manhattan through ten seasons of laughs.", poster:IMG+"/f496cm9enuEsZkSPzCwnTESEK5s.jpg", tmdb:1668, source:"Catalog"},
  {title:"Squid Game", kind:"tv", year:2021, rating:8.0, genre:"Drama", overview:"Hundreds of debt-ridden players risk their lives in children's games for a huge cash prize.", poster:IMG+"/dDlEmu3EZ0Pgg93K2SVNLCjCSvE.jpg", tmdb:93405, source:"Catalog"},
  {title:"The Last of Us", kind:"tv", year:2023, rating:8.8, genre:"Drama", overview:"Twenty years after a fungal outbreak, a smuggler escorts a girl who may be humanity's cure.", poster:IMG+"/uKvVjHNqB5VmOrdxqAt2F7J78ED.jpg", tmdb:100088, source:"Catalog"},
  {title:"Wednesday", kind:"tv", year:2022, rating:8.5, genre:"Fantasy", overview:"Wednesday Addams investigates a mystery at Nevermore Academy while mastering her psychic ability.", poster:IMG+"/9PFonBhy4cQy7Jz20NpMygczOkv.jpg", tmdb:119051, source:"Catalog"},
  {title:"Loki", kind:"tv", year:2021, rating:8.2, genre:"Sci-Fi", overview:"The God of Mischief steps out of his brother's shadow into a time-bending adventure.", poster:IMG+"/voHUmluYmKyleFkTu3lOXQG702u.jpg", tmdb:84958, source:"Catalog"},
  {title:"Nature Live", kind:"live", year:0, rating:0, genre:"Documentary", overview:"Live nature channel — provider to be added.", poster:"", tmdb:0, source:"Guide"},
  {title:"World News 24", kind:"live", year:0, rating:0, genre:"News", overview:"Live news channel — provider to be added.", poster:"", tmdb:0, source:"Guide"},
  {title:"Forest Cinema", kind:"live", year:0, rating:0, genre:"Movies", overview:"Live movie channel — provider to be added.", poster:"", tmdb:0, source:"Guide"},
  {title:"Green Sports", kind:"live", year:0, rating:0, genre:"Sports", overview:"Live sports channel — provider to be added.", poster:"", tmdb:0, source:"Guide"}
];
let ALL = [...CATALOG];
const $ = s => document.querySelector(s);
const esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
const watchUrl = t => t.tmdb ? `https://www.themoviedb.org/${t.kind === "tv" ? "tv" : "movie"}/${t.tmdb}/watch` : "";
const tmdbUrl = t => t.tmdb ? `https://www.themoviedb.org/${t.kind === "tv" ? "tv" : "movie"}/${t.tmdb}` : "";
function posterOf(t){ return t.poster && t.poster.startsWith("http") ? t.poster : (t.poster ? IMG + t.poster : ""); }
function card(t){
  const meta = t.kind === "live" ? esc(t.overview) : `${esc(t.genre)} · ${t.year}${t.rating ? " · ★ " + t.rating : ""}`;
  const img = posterOf(t);
  const visual = img
    ? `<div class="poster-wrap"><img src="${esc(img)}" alt="${esc(t.title)} poster" loading="lazy"><span class="rate">★ ${t.rating || "–"}</span></div>`
    : `<div class="cover"><span>${esc(t.title.slice(0,1))}</span></div>`;
  return `<button class="card" type="button" data-detail="${t.tmdb || 0}" data-title="${esc(t.title)}">${visual}<div class="body"><h4>${esc(t.title)}</h4><p class="meta">${meta}</p><span class="src">${esc(t.source)}${t.kind === "live" ? ' · <span class="live-dot">● LIVE</span>' : ""}</span></div></button>`;
}
let movieGenre = "All";
function renderMovies(){
  const list = ALL.filter(t => t.kind === "movie" && (movieGenre === "All" || t.genre === movieGenre));
  render(list, $("#grid-movies"));
  const genres = ["All", ...new Set(ALL.filter(t => t.kind === "movie").map(t => t.genre))];
  $("#chips-movies").innerHTML = genres.map(g => `<button class="chip${g === movieGenre ? " active" : ""}" type="button" data-g="${esc(g)}">${esc(g)}</button>`).join("");
  document.querySelectorAll("#chips-movies .chip").forEach(c => c.onclick = () => { movieGenre = c.dataset.g; renderMovies(); });
}
function render(list, el){ el.innerHTML = list.length ? list.map(card).join("") : "<p class='hint'>Nothing here yet.</p>"; }
function renderAll(){
  renderMovies();
  render(ALL.filter(t => t.kind === "tv"), $("#grid-tv"));
  render(ALL.filter(t => t.kind === "live"), $("#grid-live"));
  const saved = JSON.parse(localStorage.getItem("mylist") || "[]");
  render(ALL.filter(t => t.tmdb && saved.includes(t.tmdb)), $("#grid-mylist"));
}
renderAll();

// Fresh TMDB data baked at build time (dist/tmdb.json) merges in, no key needed.
fetch("tmdb.json").then(r => r.ok ? r.json() : null).then(j => {
  if(!j || !Array.isArray(j.items)) return;
  const seen = new Set(ALL.map(t => t.tmdb));
  const fresh = j.items.filter(t => t.tmdb && !seen.has(t.tmdb));
  if(fresh.length){ ALL.push(...fresh); renderAll(); $("#tmdbNote").textContent = `Fresh from TMDB: ${fresh.length} trending titles baked in at build time (${j.generated || ""}).`; }
}).catch(() => {});

let mode = "tmdb";
function setMode(m){ mode = m; $("#modeTmdb").classList.toggle("active", m === "tmdb"); $("#modeAll").classList.toggle("active", m === "all"); }
$("#modeTmdb").onclick = () => setMode("tmdb");
$("#modeAll").onclick = () => setMode("all");

function showTab(name){
  document.querySelectorAll(".tab").forEach(b => b.classList.toggle("active", b.dataset.tab === name));
  document.querySelectorAll(".panel").forEach(p => p.classList.add("hidden"));
  $("#panel-" + name).classList.remove("hidden");
  if(name === "mylist") renderAll();
}
document.querySelectorAll(".tab").forEach(b => b.onclick = () => showTab(b.dataset.tab));

function key(){ return (localStorage.getItem("tmdb_key") || "").trim(); }
function proxyUrl(){ return (localStorage.getItem("tmdb_proxy") || "").trim().replace(/\/$/, ""); }
function refreshKeyNote(){
  if(proxyUrl()) $("#keyNote").textContent = "Proxy set — live TMDB search runs through your Worker, no key in this browser.";
  else if(key()) $("#keyNote").textContent = "TMDB key saved in this browser — live search is on.";
  else $("#keyNote").textContent = "No TMDB key or proxy yet — search uses the built-in catalog + live TVmaze TV search. Add a key or a proxy URL in Settings for live TMDB search.";
}
refreshKeyNote();

// TMDB search: via the Cloudflare Worker proxy when set (key stays on the
// Worker), else direct with a personal key, else no live TMDB results.
async function tmdbSearch(q){
  const p = proxyUrl(), k = key();
  let url;
  if(p) url = `${p}/3/search/multi?query=${encodeURIComponent(q)}&include_adult=false`;
  else if(k) url = `https://api.themoviedb.org/3/search/multi?api_key=${encodeURIComponent(k)}&query=${encodeURIComponent(q)}&include_adult=false`;
  else return [];
  const r = await fetch(url);
  if(!r.ok) throw new Error("TMDB " + r.status);
  const j = await r.json();
  return (j.results || []).filter(x => x.media_type === "movie" || x.media_type === "tv").slice(0, 12).map(x => ({
    title: x.title || x.name, kind: x.media_type === "tv" ? "tv" : "movie",
    year: parseInt((x.release_date || x.first_air_date || "0").slice(0, 4)) || 0,
    rating: x.vote_average ? Math.round(x.vote_average * 10) / 10 : 0,
    genre: "TMDB", overview: x.overview || "", poster: x.poster_path || "",
    source: "TMDB", tmdb: x.id
  }));
}

// TVmaze: free, keyless, CORS-enabled — live TV search with no key at all.
async function tvmazeSearch(q){
  const r = await fetch(`https://api.tvmaze.com/search/shows?q=${encodeURIComponent(q)}`);
  if(!r.ok) return [];
  const j = await r.json();
  return (j || []).slice(0, 8).map(x => {
    const s = x.show || {};
    return {
      title: s.name || "", kind: "tv",
      year: parseInt((s.premiered || "0").slice(0, 4)) || 0,
      rating: s.rating && s.rating.average ? Math.round(s.rating.average * 10) / 10 : 0,
      genre: (s.genres && s.genres[0]) || "TV",
      overview: (s.summary || "").replace(/<[^>]+>/g, ""),
      poster: s.image && s.image.medium ? s.image.medium : "",
      source: "TVmaze", tmdb: 0, url: s.url || ""
    };
  }).filter(t => t.title);
}
async function doSearch(){
  const q = $("#q").value.trim(); if(!q) return;
  showTab("results"); $("#resultsMeta").textContent = "Searching…";
  const local = ALL.filter(t => t.title.toLowerCase().includes(q.toLowerCase()));
  try{
    const [live, maze] = await Promise.all([
      tmdbSearch(q).catch(e => { throw e; }),
      mode === "all" ? tvmazeSearch(q).catch(() => []) : Promise.resolve([])
    ]);
    let out, label;
    if(mode === "all"){
      const seen = new Set(local.map(t => t.title.toLowerCase()));
      const add = arr => arr.filter(t => {
        if(!t.title) return false;
        const k = t.title.toLowerCase();
        if(seen.has(k)) return false;
        seen.add(k);
        return true;
      });
      out = [...local, ...add(live), ...add(maze)];
      label = `All sources: ${out.length} result(s) — Catalog ${local.length} + TMDB ${live.length} + TVmaze ${maze.length}.`;
    } else {
      out = live.length ? live : local;
      label = live.length ? `TMDB: ${live.length} result(s).` : "TMDB returned nothing (or no key/proxy) — showing built-in catalog matches.";
    }
    render(out, $("#grid-results")); $("#resultsMeta").textContent = label;
  }catch(e){
    render(local, $("#grid-results"));
    $("#resultsMeta").textContent = "TMDB search failed (" + e.message + ") — showing built-in catalog matches. Check the key or proxy URL in Settings.";
  }
}
$("#go").onclick = doSearch;
$("#q").addEventListener("keydown", e => { if(e.key === "Enter") doSearch(); });

// Detail modal
const dlg = $("#detailDlg");
function openDetail(id, title){
  const t = ALL.find(x => x.tmdb === id) || ALL.find(x => x.title === title);
  if(!t) return;
  const saved = JSON.parse(localStorage.getItem("mylist") || "[]");
  const inList = t.tmdb && saved.includes(t.tmdb);
  const img = posterOf(t);
  $("#detailBody").innerHTML = `<div class="detail">${img ? `<img src="${esc(img)}" alt="${esc(t.title)} poster">` : ""}
    <div class="info"><h3>${esc(t.title)}</h3>
    <p class="meta">${esc(t.genre)} · ${t.year || "—"}${t.rating ? " · ★ " + t.rating : ""} · ${esc(t.source)}</p>
    <p class="ov">${esc(t.overview || "No overview yet.")}</p>
    <div class="row">
      ${t.tmdb ? `<a class="btn" href="${watchUrl(t)}" target="_blank" rel="noopener">Where to watch</a><a class="btn ghost" href="${tmdbUrl(t)}" target="_blank" rel="noopener">TMDB ↗</a>` : ""}
      ${t.url ? `<a class="btn ghost" href="${esc(t.url)}" target="_blank" rel="noopener">TVmaze ↗</a>` : ""}
      ${t.tmdb ? `<button class="btn ghost" type="button" id="saveBtn">${inList ? "Saved ✓ — tap to remove" : "Save to My List"}</button>` : ""}
      <button class="btn ghost" type="button" id="closeDetail">Close</button>
    </div></div></div>`;
  dlg.showModal();
  $("#closeDetail").onclick = () => dlg.close();
  const sb = $("#saveBtn");
  if(sb) sb.onclick = () => {
    let s = JSON.parse(localStorage.getItem("mylist") || "[]");
    s = s.includes(t.tmdb) ? s.filter(x => x !== t.tmdb) : [...s, t.tmdb];
    localStorage.setItem("mylist", JSON.stringify(s));
    dlg.close(); renderAll();
  };
}
document.addEventListener("click", e => {
  const el = e.target.closest("[data-detail]");
  if(el && el.dataset.detail !== "0") openDetail(Number(el.dataset.detail), el.dataset.title || "");
});
dlg.addEventListener("click", e => { if(e.target === dlg) dlg.close(); });

const sDlg = $("#settingsDlg");
$("#settingsBtn").onclick = () => { $("#keyInput").value = key(); $("#proxyInput").value = proxyUrl(); $("#keyStatus").textContent = ""; sDlg.showModal(); };
$("#closeDlg").onclick = () => sDlg.close();
$("#saveKey").onclick = () => {
  const v = $("#keyInput").value.trim();
  const p = $("#proxyInput").value.trim().replace(/\/$/, "");
  if(v) localStorage.setItem("tmdb_key", v); else localStorage.removeItem("tmdb_key");
  if(p) localStorage.setItem("tmdb_proxy", p); else localStorage.removeItem("tmdb_proxy");
  $("#keyStatus").textContent = p ? "Proxy saved — live TMDB search runs through your Worker." : (v ? "Saved — live TMDB search is on." : "Key and proxy removed.");
  refreshKeyNote();
};
"##;

const WORKFLOW: &str = r##"name: Deploy to GitHub Pages
on:
  push:
    branches: [main]
  workflow_dispatch:
permissions:
  contents: read
  pages: write
  id-token: write
concurrency:
  group: pages
  cancel-in-progress: false
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo run --release
      - name: Fetch fresh TMDB trending (optional, needs TMDB_API_KEY secret)
        env:
          TMDB_API_KEY: ${{ secrets.TMDB_API_KEY }}
        run: python3 tools/fetch_tmdb.py
      - uses: actions/upload-pages-artifact@v3
        with:
          path: dist
  deploy:
    needs: build
    runs-on: ubuntu-latest
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - id: deployment
        uses: actions/deploy-pages@v4
"##;

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create dir");
    }
    fs::write(path, content).expect("write file");
    println!("wrote {}", path.display());
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dist = root.join("dist");
    fs::create_dir_all(&dist).expect("create dist");
    write(
        &dist.join("index.html"),
        &HTML.replace("Verdant Stream", SITE_NAME),
    );
    write(&dist.join("styles.css"), CSS);
    write(&dist.join("app.js"), JS);
    let gh = root.join(".github/workflows");
    fs::create_dir_all(&gh).expect("create workflow dir");
    write(&gh.join("pages.yml"), WORKFLOW);
    println!("Site built in {} — open dist/index.html", dist.display());
    println!("Sections: Movies, TV Series, Live TV, My List. Search: TMDB + All sources. Theme: dark green.");
}
