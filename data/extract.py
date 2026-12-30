"""Извлекает пары «латиница, аксара», частоты слов и пар слов из открытых источников.

Вход в data/cache/:
  banwiki-latest-pages-articles.xml.bz2, banwikisource-latest-pages-articles.xml.bz2 (dumps.wikimedia.org)
  wiktionary.json (data/fetch_wiktionary.py), web.txt (data/extract_web.py)
Выход там же: pairs.tsv, wiktionary.tsv, tokens.tsv, freq.tsv, bigrams.tsv,
careful.tsv (слова из предложений, где расставлены é), heldout.txt, heldout_web.txt.
Запуск: python3 -I data/extract.py
"""
import bz2, collections, html, json, pathlib, re, unicodedata, zlib
import xml.etree.ElementTree as ET

CACHE = pathlib.Path(__file__).resolve().parent / "cache"
AK = "\u1B00-\u1B7F"
LEAD = re.compile(rf"'''([^'\n]{{2,60}})'''[^\n{AK}]{{0,80}}?aksara bali\s*[:;,]?\s*(?:\{{\{{script\|bali\|)?([{AK}\u200b\u200c ]+)", re.I)
WORD = re.compile(r"[^\W\d_]+(?:['’-][^\W\d_]+)*")
# Служебные слова, которые отличают балийское предложение от индонезийского.
BALI = set("""ring sané sane punika puniki lan tur ané ane suba ida tusing ento teken tekén lantas sampun titiang tiang
miwah antuk saking jani ipun ené ene yén yen buin sig lakar sing dadi makejang inggih nénten nenten wénten wenten mangkin
raris apang keto kéto kone koné olih nanging né ne ka""".split())
INDO = set("""yang dan dengan tidak itu ini karena untuk dari adalah akan telah oleh juga sudah kepada dalam seorang mereka
tersebut sebagai bahwa atau kami kita saya tetapi ketika sangat lalu kemudian para dapat bisa""".split())


def nfc(s):
    return unicodedata.normalize("NFC", s)


def pages(name):
    for _, e in ET.iterparse(bz2.open(CACHE / f"{name}-latest-pages-articles.xml.bz2")):
        if e.tag.endswith("}page"):
            if e.find("{*}redirect") is None:
                yield e.find("{*}ns").text, e.find("{*}title").text, e.find("{*}revision/{*}text").text or ""
            e.clear()


def plain(x):
    x = re.sub(r"(?s)<noinclude>.*?</noinclude>|<ref.*?</ref>|<ref[^>]*/>|<!--.*?-->|<(math|gallery|timeline).*?</\1>", " ", x)
    for _ in range(5):
        x = re.sub(r"\{\{[^{}]*\}\}", " ", x)
    x = re.sub(r"(?s)\{\|.*?\|\}", " ", x)
    x = re.sub(r"\[\[[^\[\]]*?:[^\[\]]*\]\]", " ", x)
    x = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", x)
    x = re.sub(r"\[(?:https?:)?//\S+([^\]]*)\]|https?://\S+", " ", x)
    x = re.sub(r"<[^>]+>|'{2,}", "", html.unescape(x))
    return re.sub(r"(\w)-\n(\w)", r"\1\2", x)


def sentences(x):
    """Балийские предложения списком слов; заглавные буквы сохранены."""
    for s in re.split(r"(?<=[.!?;:])\s+|\n\s*\n|\n(?=[*#|=])", plain(x)):
        w = [nfc(y) for y in WORD.findall(s)]
        if len(w) < 4 or re.search(f"[{AK}]", s):
            continue
        low = [y.lower() for y in w]
        ban, ind = sum(y in BALI for y in low), sum(y in INDO for y in low)
        # Старое голландское письмо: «ipoen», «djalan».
        old = sum(bool(re.search(r"oe|dj|tj|nj[aiueo]", y)) for y in low)
        if ban > ind and old * 12 < len(w):
            yield w


def wiktionary():
    src, rows = json.loads((CACHE / "wiktionary.json").read_text()), set()
    for title, text in src.items():
        m = re.search(r"(?ms)^==\s*Balinese\s*==\s*$(.*?)(?=^==[^=]|\Z)", text)
        if not m or re.search(rf"[{AK}]", title):
            continue
        for h in re.findall(rf"\{{\{{head\|ban\|[^{{}}]*?Balinese script\|([{AK}\u200b\u200c ]+)", m[1]):
            rows.add((title, nfc(h.strip())))
    (CACHE / "wiktionary.tsv").write_text("".join(f"{a}\t{b}\n" for a, b in sorted(rows)))
    print("wiktionary", len(rows))


def main():
    wiktionary()
    pairs, tokens, token_pages = set(), collections.Counter(), collections.defaultdict(set)
    count = {"wp": collections.Counter(), "ws": collections.Counter(), "web": collections.Counter()}
    bigrams, seen, held, careful = collections.Counter(), set(), [], collections.Counter()

    def learn(source, words):
        # Заготовки Википедии отличаются только названиями: сравниваем «скелет» предложения.
        skeleton = tuple("#" if y[0].isupper() else y for y in words)
        if skeleton in seen:
            return
        seen.add(skeleton)
        low = [y.lower() for y in words]
        if zlib.crc32(" ".join(low).encode()) % 20 == 0:
            held.append(f"{source}\t{' '.join(words)}\n")
            return
        # Если автор ставит é, то и обычной e в этом предложении можно верить: это ᭂ.
        if sum("é" in y or "è" in y for y in low) * 12 >= len(low):
            careful.update(y.replace("è", "é") for y in low if "e" in y or "é" in y or "è" in y)
        # Слово с заглавной в середине предложения считаем именем.
        common = [i == 0 or words[i] == low[i] for i in range(len(low))]
        for i, y in enumerate(low):
            if common[i]:
                count[source][y] += 1
                if i + 1 < len(low) and common[i + 1]:
                    bigrams[y, low[i + 1]] += 1

    for ns, title, x in pages("banwiki"):
        if ns != "0":
            continue
        m = LEAD.search(x[:8000])
        if m:
            lat = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", m[1]).strip()
            ak = nfc(m[2].strip(" \u200b\u200c"))
            if ak:
                pairs.add((lat, ak, title))
        # Слова в связном тексте на аксаре: границы видны по пробелам, U+200B и разметке.
        for t in re.split(rf"[^{AK}]+|[\u1B50-\u1B7F]+", x[m.end():] if m else x):
            if t:
                t = nfc(t)
                tokens[t] += 1
                token_pages[t].add(title)
        for s in sentences(x):
            learn("wp", s)
    for ns, _, x in pages("banwikisource"):
        if ns in ("0", "250"):
            for s in sentences(x):
                learn("ws", s)
    for x in (CACHE / "web.txt").read_text().split("\x00"):
        for s in sentences(x):
            learn("web", s)

    def write(name, rows):
        with open(CACHE / name, "w") as f:
            f.writelines(rows)

    write("pairs.tsv", (f"{a}\t{b}\t{t}\n" for a, b, t in sorted(pairs)))
    write("tokens.tsv", (f"{t}\t{n}\t{min(token_pages[t])}\n" for t, n in sorted(tokens.items(), key=lambda z: (-z[1], z[0])) if len(token_pages[t]) >= 2))
    write("careful.tsv", (f"{w}\t{n}\n" for w, n in sorted(careful.items(), key=lambda z: (-z[1], z[0])) if n >= 2))
    # Предложения с сайтов чужие: в репозиторий идут только Википедия и Викитека (core/tests/data/heldout.txt).
    write("heldout.txt", sorted(x for x in held if not x.startswith("web\t")))
    write("heldout_web.txt", sorted(x for x in held if x.startswith("web\t")))
    size = {k: sum(c.values()) for k, c in count.items()}
    # Проза и сайты важнее энциклопедии: они ближе к тому, что пишут люди. Единица: на 10 млн слов.
    share = {"ws": 0.45, "web": 0.4, "wp": 0.15}
    rate = lambda w: round(1e7 * sum(p * count[k][w] / size[k] for k, p in share.items()))
    words = set().union(*count.values())
    write("freq.tsv", (f"{w}\t{rate(w)}\t{count['wp'][w]}\t{count['ws'][w]}\t{count['web'][w]}\n" for w in sorted(words, key=lambda w: (-rate(w), w))))
    write("bigrams.tsv", (f"{a}\t{b}\t{n}\n" for (a, b), n in sorted(bigrams.items(), key=lambda z: (-z[1], z[0])) if n >= 2))
    print("пар", len(pairs), "слов", size, "форм", len(words), "форм >=3", sum(sum(c[w] for c in count.values()) >= 3 for w in words), "пар слов", sum(n >= 2 for n in bigrams.values()), "отложено предложений", len(held))


main()
