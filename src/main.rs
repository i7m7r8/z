//! Verdant Stream — static site generator.
//! `cargo run` writes the site to `dist/` (index.html, styles.css, app.js).
//! Rust std only. No server, no database. GitHub Pages serves `dist/`.

use std::fs;
use std::path::Path;

const SITE_NAME: &str = "Verdant Stream";

const HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Verdant Stream — Movies, TV &amp; Live TV</title>
<meta name="description" content="Movies, TV series and live TV channels in one dark-green, natural-vibe catalog. Metadata via TMDB.">
<link rel="stylesheet" href="styles.css">
</head>
<body>
<header class="top">
  <div class="brand"><span class="leaf" aria-hidden="true">&#127811;</span><div><h1>Verdant Stream</h1><p>Movies &middot; TV series &middot; Live TV</p></div></div>
  <button id="settingsBtn" class="btn ghost" type="button">Settings &middot; TMDB key</button>
</header>

<section class="hero">
  <h2>Everything to watch,<br>in one calm green place.</h2>
  <p>Browse movies, TV series and live channels. Search TMDB, or search all sources at once.</p>
  <div class="searchbar">
    <input id="q" type="search" placeholder="Search a movie, series or channel&hellip;" autocomplete="off">
    <div class="modes" role="group" aria-label="Search mode">
      <button id="modeTmdb" class="mode active" type="button">TMDB</button>
      <button id="modeAll" class="mode" type="button">All sources</button>
    </div>
    <button id="go" class="btn" type="button">Search</button>
  </div>
  <p id="searchHint" class="hint">TMDB mode: searches TMDB live when a key is set, otherwise the built-in catalog. All sources: built-in catalog + TMDB together.</p>
  <div id="keyNote" class="hint warn"></div>
</section>

<nav class="tabs" aria-label="Sections">
  <button class="tab active" data-tab="movies" type="button">Movies</button>
  <button class="tab" data-tab="tv" type="button">TV Series</button>
  <button class="tab" data-tab="live" type="button">Live TV</button>
  <button class="tab" data-tab="results" type="button">Search results</button>
</nav>

<main>
  <section id="panel-movies" class="panel"><h3>Trending movies</h3><div id="grid-movies" class="grid"></div></section>
  <section id="panel-tv" class="panel hidden"><h3>TV series</h3><div id="grid-tv" class="grid"></div></section>
  <section id="panel-live" class="panel hidden"><h3>Live TV channels</h3>
    <p class="hint">Channels are listed as a guide. Live playback is added per-channel from a legal provider only — no stream URL is embedded here yet.</p>
    <div id="grid-live" class="grid"></div></section>
  <section id="panel-results" class="panel hidden"><h3>Search results</h3><p id="resultsMeta" class="hint">Type something above and press Search.</p><div id="grid-results" class="grid"></div></section>
</main>

<footer>
  <p>Metadata &amp; posters via <a href="https://www.themoviedb.org/" rel="noopener">TMDB</a> — this product uses the TMDB API but is not endorsed or certified by TMDB. Watch-provider links go to legal providers.</p>
  <p>Built with Rust &middot; static site &middot; GitHub Pages ready.</p>
</footer>

<dialog id="settingsDlg">
  <form method="dialog">
    <h3>TMDB API key</h3>
    <p>Free from themoviedb.org &rarr; Settings &rarr; API. Stored only in this browser.</p>
    <input id="keyInput" type="password" placeholder="Paste v3 API key" autocomplete="off">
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
body{margin:0;background:radial-gradient(900px 500px at 80% -10%,#14532d55,transparent),linear-gradient(#0a1f14,#08170f);color:var(--text);font-family:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;line-height:1.5}
a{color:var(--leaf2)}
.top{display:flex;justify-content:space-between;align-items:center;gap:12px;padding:18px 22px;max-width:1100px;margin:0 auto}
.brand{display:flex;gap:12px;align-items:center}
.leaf{font-size:34px}
.brand h1{margin:0;font-size:22px;letter-spacing:.2px}
.brand p{margin:0;color:var(--muted);font-size:13px}
.hero{max-width:1100px;margin:6px auto 0;padding:10px 22px 22px}
.hero h2{font-size:clamp(28px,5vw,44px);line-height:1.1;margin:8px 0}
.hero p{color:var(--muted);max-width:640px}
.searchbar{display:flex;gap:8px;flex-wrap:wrap;margin-top:16px}
.searchbar input{flex:1;min-width:220px;padding:13px 16px;border-radius:999px;border:1px solid var(--line);background:#0c2317;color:var(--text);font-size:16px;outline:none}
.searchbar input:focus{border-color:var(--leaf)}
.modes{display:flex;background:#0c2317;border:1px solid var(--line);border-radius:999px;padding:3px}
.mode{border:0;background:transparent;color:var(--muted);padding:9px 14px;border-radius:999px;cursor:pointer;font-weight:600}
.mode.active{background:var(--moss);color:#04150a}
.btn{background:var(--moss);color:#04150a;border:0;border-radius:999px;padding:12px 20px;font-weight:700;cursor:pointer}
.btn.ghost{background:transparent;color:var(--leaf2);border:1px solid var(--line)}
.hint{color:var(--muted);font-size:13px}
.hint.warn{color:var(--gold)}
.tabs{display:flex;gap:8px;flex-wrap:wrap;max-width:1100px;margin:0 auto;padding:0 22px}
.tab{border:1px solid var(--line);background:var(--panel);color:var(--text);padding:10px 18px;border-radius:999px;cursor:pointer;font-weight:600}
.tab.active{background:var(--leaf);color:#04150a;border-color:var(--leaf)}
main{max-width:1100px;margin:0 auto;padding:10px 22px 30px}
.panel h3{font-size:20px;margin:18px 0 12px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:14px}
.card{background:linear-gradient(180deg,var(--panel2),var(--panel));border:1px solid var(--line);border-radius:var(--radius);overflow:hidden}
.cover{height:150px;display:flex;align-items:flex-end;padding:12px;background:linear-gradient(135deg,#166534,#14532d 55%,#052e16);font-size:34px}
.cover span{background:#00000055;border-radius:10px;padding:2px 8px}
.card .body{padding:12px}
.card h4{margin:0 0 4px;font-size:15px}
.meta{color:var(--muted);font-size:13px;margin:0}
.src{display:inline-block;margin-top:8px;font-size:12px;color:var(--gold);border:1px solid var(--line);border-radius:999px;padding:2px 8px}
.live-dot{color:#f87171}
.hidden{display:none}
footer{max-width:1100px;margin:0 auto;padding:0 22px 34px;color:var(--faint);font-size:13px}
dialog{background:var(--panel);color:var(--text);border:1px solid var(--line);border-radius:16px;padding:20px;max-width:420px;width:90%}
dialog input{width:100%;padding:11px;border-radius:10px;border:1px solid var(--line);background:#0c2317;color:var(--text);margin:8px 0}
.row{display:flex;gap:8px}
@media (max-width:600px){.top{flex-wrap:wrap}.cover{height:120px}}
"##;

const JS: &str = r##"// Verdant Stream — client logic. No build step, no tracker.
// CATALOG: built-in sample, so the site is stable with no key.
// TMDB: live search when a v3 key is saved in Settings (localStorage only).
const CATALOG = [
  {title:"The Green Mile", kind:"movie", year:1999, rating:8.5, genre:"Drama", source:"Catalog", tmdb:497},
  {title:"Dune: Part Two", kind:"movie", year:2024, rating:8.3, genre:"Sci-Fi", source:"Catalog", tmdb:693134},
  {title:"Interstellar", kind:"movie", year:2014, rating:8.4, genre:"Sci-Fi", source:"Catalog", tmdb:157336},
  {title:"Spirited Away", kind:"movie", year:2001, rating:8.5, genre:"Animation", source:"Catalog", tmdb:129},
  {title:"The Shawshank Redemption", kind:"movie", year:1994, rating:8.7, genre:"Drama", source:"Catalog", tmdb:278},
  {title:"Parasite", kind:"movie", year:2019, rating:8.5, genre:"Thriller", source:"Catalog", tmdb:496243},
  {title:"Planet Earth II", kind:"tv", year:2016, rating:8.9, genre:"Documentary", source:"Catalog", tmdb:67026},
  {title:"Breaking Bad", kind:"tv", year:2008, rating:8.9, genre:"Drama", source:"Catalog", tmdb:1396},
  {title:"Our Planet", kind:"tv", year:2019, rating:8.7, genre:"Documentary", source:"Catalog", tmdb:83096},
  {title:"Stranger Things", kind:"tv", year:2016, rating:8.6, genre:"Sci-Fi", source:"Catalog", tmdb:66732},
  {title:"Nature Live", kind:"live", year:0, rating:0, genre:"Documentary", source:"Guide", note:"Live nature channel — provider to be added"},
  {title:"World News 24", kind:"live", year:0, rating:0, genre:"News", source:"Guide", note:"Live news channel — provider to be added"},
  {title:"Forest Cinema", kind:"live", year:0, rating:0, genre:"Movies", source:"Guide", note:"Live movie channel — provider to be added"},
  {title:"Green Sports", kind:"live", year:0, rating:0, genre:"Sports", source:"Guide", note:"Live sports channel — provider to be added"}
];
const $ = s => document.querySelector(s);
const esc = s => String(s).replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function card(t){
  const meta = t.kind === "live" ? (t.note || t.genre) : `${t.genre} · ${t.year}${t.rating ? " · ★ " + t.rating : ""}`;
  const tmdbLink = t.tmdb ? ` <a href="https://www.themoviedb.org/${t.kind === "tv" ? "tv" : "movie"}/${t.tmdb}" target="_blank" rel="noopener">TMDB ↗</a>` : "";
  return `<article class="card"><div class="cover"><span>${esc(t.title.slice(0,1))}</span></div><div class="body"><h4>${esc(t.title)}</h4><p class="meta">${esc(meta)}${tmdbLink}</p><span class="src">${esc(t.source)}${t.kind === "live" ? ' · <span class="live-dot">● LIVE</span>' : ""}</span></div></article>`;
}
function render(list, el){ el.innerHTML = list.length ? list.map(card).join("") : "<p class='hint'>Nothing here yet.</p>"; }
render(CATALOG.filter(t => t.kind === "movie"), $("#grid-movies"));
render(CATALOG.filter(t => t.kind === "tv"), $("#grid-tv"));
render(CATALOG.filter(t => t.kind === "live"), $("#grid-live"));

let mode = "tmdb";
function setMode(m){ mode = m; $("#modeTmdb").classList.toggle("active", m === "tmdb"); $("#modeAll").classList.toggle("active", m === "all"); }
$("#modeTmdb").onclick = () => setMode("tmdb");
$("#modeAll").onclick = () => setMode("all");

function showTab(name){
  document.querySelectorAll(".tab").forEach(b => b.classList.toggle("active", b.dataset.tab === name));
  document.querySelectorAll(".panel").forEach(p => p.classList.add("hidden"));
  $("#panel-" + name).classList.remove("hidden");
}
document.querySelectorAll(".tab").forEach(b => b.onclick = () => showTab(b.dataset.tab));

function key(){ return (localStorage.getItem("tmdb_key") || "").trim(); }
function refreshKeyNote(){ $("#keyNote").textContent = key() ? "TMDB key saved in this browser — live search is on." : "No TMDB key yet — search uses the built-in catalog. Add a free key in Settings for live TMDB search."; }
refreshKeyNote();

async function tmdbSearch(q){
  const k = key(); if(!k) return [];
  const r = await fetch(`https://api.themoviedb.org/3/search/multi?api_key=${encodeURIComponent(k)}&query=${encodeURIComponent(q)}&include_adult=false`);
  if(!r.ok) throw new Error("TMDB " + r.status);
  const j = await r.json();
  return (j.results || []).filter(x => x.media_type === "movie" || x.media_type === "tv").slice(0, 12).map(x => ({
    title: x.title || x.name, kind: x.media_type === "tv" ? "tv" : "movie",
    year: parseInt((x.release_date || x.first_air_date || "0").slice(0, 4)) || 0,
    rating: x.vote_average ? Math.round(x.vote_average * 10) / 10 : 0,
    genre: "TMDB", source: "TMDB", tmdb: x.id
  }));
}
async function doSearch(){
  const q = $("#q").value.trim(); if(!q) return;
  showTab("results"); $("#resultsMeta").textContent = "Searching…";
  const local = CATALOG.filter(t => t.title.toLowerCase().includes(q.toLowerCase()));
  try{
    const live = await tmdbSearch(q);
    let out, label;
    if(mode === "all"){
      const seen = new Set(local.map(t => t.title.toLowerCase()));
      out = [...local, ...live.filter(t => !seen.has(t.title.toLowerCase()))];
      label = `All sources: ${out.length} result(s) — Catalog ${local.length} + TMDB ${live.length}.`;
    } else {
      out = live.length ? live : local;
      label = live.length ? `TMDB: ${live.length} result(s).` : "TMDB returned nothing (or no key) — showing built-in catalog matches.";
    }
    render(out, $("#grid-results")); $("#resultsMeta").textContent = label;
  }catch(e){
    render(local, $("#grid-results"));
    $("#resultsMeta").textContent = "TMDB search failed (" + e.message + ") — showing built-in catalog matches. Check the key in Settings.";
  }
}
$("#go").onclick = doSearch;
$("#q").addEventListener("keydown", e => { if(e.key === "Enter") doSearch(); });

const dlg = $("#settingsDlg");
$("#settingsBtn").onclick = () => { $("#keyInput").value = key(); $("#keyStatus").textContent = ""; dlg.showModal(); };
$("#closeDlg").onclick = () => dlg.close();
$("#saveKey").onclick = () => {
  const v = $("#keyInput").value.trim();
  if(v) localStorage.setItem("tmdb_key", v); else localStorage.removeItem("tmdb_key");
  $("#keyStatus").textContent = v ? "Saved — live TMDB search is on." : "Key removed.";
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
    println!(
        "Sections: Movies, TV Series, Live TV. Search: TMDB + All sources. Theme: dark green."
    );
}
