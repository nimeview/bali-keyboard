"""FineWeb-2 (ban_Latn, ODC-By) → data/cache/web.txt. Нужен pyarrow.

Страницы BASAbali исключены: условия использования их словаря не подтверждены.
Википедия и Викитека исключены, потому что они берутся из дампов.
"""
import collections, pathlib
from urllib.parse import urlparse

import pyarrow.parquet as pq

CACHE = pathlib.Path(__file__).resolve().parent / "cache"
SKIP = ("basabali.org", "basaibu.com", "wikipedia.org", "wikisource.org", "wiktionary.org")
sites, out = collections.Counter(), []
for part in ("train", "test"):
    for r in pq.read_table(CACHE / "fineweb" / f"data_ban_Latn_{part}_000_00000.parquet", columns=["url", "text"]).to_pylist():
        host = urlparse(r["url"]).netloc
        if not host.endswith(SKIP):
            sites[host] += len(r["text"].split())
            out.append(r["text"].replace("\x00", " "))
(CACHE / "web.txt").write_text("\x00".join(out))
print("страниц", len(out), "слов", sum(sites.values()), sites.most_common(12))
