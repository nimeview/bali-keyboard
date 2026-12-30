"""Скачивает балийские статьи en.wiktionary.org в data/cache/wiktionary.json (CC BY-SA 4.0)."""
import json, pathlib, time, urllib.error, urllib.parse, urllib.request

OUT = pathlib.Path(__file__).resolve().parent / "cache" / "wiktionary.json"


def get(**p):
    url = "https://en.wiktionary.org/w/api.php?" + urllib.parse.urlencode({**p, "format": "json", "formatversion": 2, "maxlag": 5})
    for wait in (0, 30, 90):
        time.sleep(wait)
        try:
            r = urllib.request.Request(url, headers={"User-Agent": "aksara-bali-data/0.1 (offline keyboard dictionary build)"})
            d = json.load(urllib.request.urlopen(r, timeout=90))
            if "error" not in d:
                return d
        except urllib.error.HTTPError as e:
            if e.code != 429:
                raise
    raise SystemExit("Wiktionary просит подождать, попробуйте позже")


out, c = {}, {}
while True:
    d = get(action="query", generator="categorymembers", gcmtitle="Category:Balinese lemmas", gcmlimit=50,
            prop="revisions", rvprop="content|ids", rvslots="main", **c)
    for p in d.get("query", {}).get("pages", []):
        if "revisions" in p:
            out[p["title"]] = p["revisions"][0]["slots"]["main"]["content"]
    if "continue" not in d:
        break
    c = d["continue"]
    time.sleep(3)
OUT.write_text(json.dumps(out, ensure_ascii=False))
print(len(out))
