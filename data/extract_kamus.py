"""Kamus Bali–Indonesia, изд. 3 (Balai Bahasa Bali, 2016, CC BY-NC 4.0) → data/cache/kamus.tsv.

Берутся только балийские формы, их слоги и уровень речи. Толкования и переводы не извлекаются.
Распознанный текст теряет часть é: они восстанавливаются по соседним формам того же корня.
Нужен pdftotext. Запуск: python3 -I data/extract_kamus.py
"""
import collections, pathlib, re, subprocess

CACHE = pathlib.Path(__file__).resolve().parent / "cache"
PDF = CACHE / "kamus" / "kamus.pdf"
FIRST, LAST = 18, 848
CLASS = r"(?:(Ami|Asi|Aso|Ks|Mid|Hor)\s+)?(?:n|v|V|a|p|adv|num|pron)"
FORM = r"[a-z\^£€é6][a-z\^£€é6.\-]*[a-z\^£€é6]"
# Форма стоит в начале строки или после точки с запятой, за ней помета части речи.
ITEM = re.compile(rf"(?:^|;)[ \t]*[\^'’‘\"*°!1-9]{{0,2}}[ \t]*({FORM})(?:[ \t]*\(({FORM})\))?(?:,[ \t]*({FORM}))?[ \t]+{CLASS}(?=[ \t:,;\d])", re.M)
ONSET = "|".join(["", "b", "c", "d", "g", "h", "j", "k", "l", "m", "n", "ng", "ny", "p", "r", "s", "t", "w", "y",
                  "[bcdgkpst][rl]", "[bcdgjklmnprst][wy]", "[bcdgkpst][rl][wy]", "ng[rlwy]", "m[brlp][rl]?", "n[dtcj]r?", "ng[gk][rl]?", "s[tkp][rl]?", "ny[w]?"])
SYLLABLE = re.compile(rf"(?:{ONSET})[aiueoé](?:ng|[bcdghjklmnprstwy])?")
# Подобрано по согласию с формами из текстов, где é расставлены авторами.
NEAR, VOTES, SHARE = 5, 1, 0.5
MARK = str.maketrans({"^": "é", "£": "é", "€": "é", "6": "é"})


def well_formed(w):
    """В слоге ровно одна гласная: так отсеиваются ошибки распознавания («a.pei»)."""
    parts = [p for x in w.split("-") for p in x.split(".")]
    return all(not re.search("[aiueoé]{2}", p) and re.fullmatch(f"(?:{SYLLABLE.pattern})+", p) for p in parts)


def read_items():
    items = []
    for page in range(FIRST, LAST + 1):
        text = subprocess.run(["pdftotext", "-f", str(page), "-l", str(page), str(PDF), "-"], capture_output=True, text=True).stdout
        # Перенос формы на другую строку: «ka.a.\npal.in».
        text = re.sub(r"([a-z.])\.\n(?=[a-z])", r"\1.", text)
        for m in ITEM.finditer(text):
            for form in (m[1], m[2], m[3]):
                if form:
                    items.append((form.translate(MARK), m[4] or "", page))

    return items


def restore(items, near_by, votes, share):
    # Голосование: e в том же окружении у соседних форм (один корень) читается одинаково.
    def around(w):
        s = f"#{w.replace('.', '')}#"
        for i, c in enumerate(s):
            if c in "eé":
                yield i, c, re.sub("é", "e", s[max(0, i - 1):i] + s[i + 1:i + 3])

    fixed, restored = [], 0
    for n, (w, reg, page) in enumerate(items):
        near = collections.defaultdict(lambda: [0, 0])
        for v, _, _ in items[max(0, n - near_by):n + near_by + 1]:
            for _, c, ctx in around(v):
                near[ctx][c == "é"] += 1
        flat = list(w.replace(".", ""))
        for i, c, ctx in around(w):
            plain, marked = near[ctx]
            last = i == len(flat)
            # Безударный ə в конце слова не пишут: открытая e там всегда é.
            if c == "e" and (last or marked >= votes and marked >= share * (plain + marked)):
                flat[i - 1] = "é"
                restored += 1
        it = iter(flat)
        fixed.append(("".join(ch if ch == "." else next(it) for ch in w), reg, page))
    return fixed, restored


def main():
    items = read_items()
    fixed, restored = restore(items, NEAR, VOTES, SHARE)

    good, bad = {}, collections.Counter()
    for w, reg, page in fixed:
        ok = well_formed(w)
        if ok and len(w.replace(".", "")) >= 2:
            good.setdefault((w, reg), page)
        else:
            bad[w] += 1
    rows = sorted((w.replace(".", ""), w, reg, page) for (w, reg), page in good.items())
    with open(CACHE / "kamus.tsv", "w") as f:
        f.writelines(f"{a}\t{b}\t{c}\t{d}\n" for a, b, c, d in rows)
    print("найдено", len(items), "принято форм", len({r[0] for r in rows}), "отброшено", sum(bad.values()), "é восстановлено", restored)
    print("с уровнем речи", sum(bool(r[2]) for r in rows), "примеры брака", [b for b, _ in bad.most_common(25)])


if __name__ == "__main__":
    main()
