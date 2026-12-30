#!/usr/bin/env python3
"""Список смайликов из файла Unicode emoji-test.txt.

    data/emoji/build.py путь/к/emoji-test.txt

Строка: группа, версия Emoji, смайлик и через пробел его варианты с одним цветом кожи.
"""
import re
import sys
from pathlib import Path

GROUPS = {
    "Smileys & Emotion": "people",
    "People & Body": "people",
    "Animals & Nature": "nature",
    "Food & Drink": "food",
    "Activities": "activity",
    "Travel & Places": "travel",
    "Objects": "objects",
    "Symbols": "symbols",
    "Flags": "flags",
}
ORDER = list(dict.fromkeys(GROUPS.values()))
TONES = re.compile("[\U0001F3FB-\U0001F3FF]")


def plain(text):
    """Смайлик без цвета кожи. U+FE0F перед цветом исчезает, поэтому сравниваем без него."""
    return TONES.sub("", text).replace("\uFE0F", "")


group, found, variants = None, [], {}
for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
    if line.startswith("# group:"):
        group = GROUPS.get(line.split(":", 1)[1].strip())
    match = re.match(r"([0-9A-F ]+?)\s*; fully-qualified\s*# \S+ E(\S+)", line)
    if not match or not group:
        continue
    text = "".join(chr(int(c, 16)) for c in match[1].split())
    tones = TONES.findall(text)
    if not tones:
        found.append((group, match[2], text))
    elif len(set(tones)) == 1:
        variants.setdefault(plain(text), []).append(text)

found.sort(key=lambda e: ORDER.index(e[0]))
lines = ["\t".join((g, v, t, " ".join(variants.get(plain(t), [])[:5]))) for g, v, t in found]
Path(__file__).with_name("emoji.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
print(len(lines), "смайликов, с цветом кожи", sum(not l.endswith("\t") for l in lines))
