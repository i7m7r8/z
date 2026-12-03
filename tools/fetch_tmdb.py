#!/usr/bin/env python3
"""Fetch fresh TMDB trending titles and bake them into dist/tmdb.json.

Runs in the GitHub Pages workflow after `cargo run`. Needs the TMDB_API_KEY
repo secret (free key from themoviedb.org -> Settings -> API). If the key is
missing, exits 0 quietly and the site keeps its built-in catalog.
Uses only the Python standard library.
"""
import json
import os
import sys
import urllib.request
from datetime import date

KEY = os.environ.get("TMDB_API_KEY", "").strip()
OUT = os.path.join("dist", "tmdb.json")
IMG = "https://image.tmdb.org/t/p/w500"

GENRES = {
    28: "Action", 12: "Adventure", 16: "Animation", 35: "Comedy",
    80: "Crime", 99: "Documentary", 18: "Drama", 10751: "Family",
    14: "Fantasy", 36: "History", 27: "Horror", 10402: "Music",
    9648: "Mystery", 10749: "Romance", 878: "Sci-Fi", 10770: "TV Movie",
    53: "Thriller", 10752: "War", 37: "Western",
    10759: "Action", 10762: "Kids", 10763: "News", 10764: "Reality",
    10765: "Sci-Fi", 10766: "Soap", 10767: "Talk", 10768: "War",
}


def get(path):
    url = f"https://api.themoviedb.org/3{path}?api_key={KEY}&language=en-US"
    req = urllib.request.Request(url, headers={"User-Agent": "verdant-stream/0.1"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def norm(item, kind):
    poster = item.get("poster_path") or ""
    return {
        "title": item.get("title") or item.get("name") or "",
        "kind": kind,
        "year": int((item.get("release_date") or item.get("first_air_date") or "0")[:4] or 0),
        "rating": round(item.get("vote_average") or 0, 1),
        "genre": GENRES.get((item.get("genre_ids") or [0])[0], "TMDB"),
        "overview": item.get("overview") or "",
        "poster": (IMG + poster) if poster else "",
        "tmdb": item.get("id") or 0,
        "source": "TMDB",
    }


def main():
    if not KEY:
        print("No TMDB_API_KEY — keeping built-in catalog.")
        return 0
    items = []
    try:
        for path, kind in [("/trending/movie/day", "movie"),
                           ("/trending/tv/day", "tv")]:
            data = get(path)
            for it in (data.get("results") or [])[:12]:
                n = norm(it, kind)
                if n["title"] and n["tmdb"]:
                    items.append(n)
    except Exception as e:  # noqa: BLE001 - offline/rate-limit must not fail the deploy
        print(f"TMDB fetch failed ({e}) — keeping built-in catalog.")
        return 0
    seen, out = set(), []
    for it in items:
        if it["tmdb"] not in seen:
            seen.add(it["tmdb"])
            out.append(it)
    os.makedirs("dist", exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump({"generated": str(date.today()), "items": out}, f, ensure_ascii=False)
    print(f"Wrote {OUT} with {len(out)} titles.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
