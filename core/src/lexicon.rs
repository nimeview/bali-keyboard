//! Словарный пакет в памяти и поиск по началу слова.
use crate::{
    script::aksara_key,
    translit::{EModel, latin_key},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Написание найдено в источнике.
    Attested,
    /// Написание построено по правилам и никем не проверено.
    Generated,
}

/// Слово словаря. Строки лежат в общем буфере, запись копируется свободно.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry<'a> {
    pub latin: &'a str,
    pub aksara: &'a str,
    pub status: Status,
    pub freq: u32,
    id: u32,
}

/// Кусок общего буфера.
#[derive(Clone, Copy)]
struct Span {
    at: u32,
    len: u16,
}

#[derive(Clone, Copy)]
struct Row {
    latin: Span,
    aksara: Span,
    freq: u32,
    attested: bool,
    /// Чтение `e` угадано, следующий пакет может его поправить.
    guess: bool,
}

/// Словарь целиком в памяти. Сторонней клавиатуре iPhone её дают мало, поэтому вместо отдельных
/// строк хранятся один буфер и отсортированные ссылки на него.
#[derive(Default)]
pub struct Lexicon {
    text: String,
    rows: Vec<Row>,
    /// Ключ и номер записи, по возрастанию. Записи одного слова сохраняют порядок пакета.
    latin: Vec<(Span, u32)>,
    aksara: Vec<(Span, u32)>,
    /// Текст пакета пар и начала его строк по возрастанию слова.
    pairs: String,
    pair_lines: Vec<u32>,
    model: EModel,
    /// Самые частые слова: их предлагаем, когда подсказать больше нечего.
    common: Vec<u32>,
    /// Буквы, из которых состоят ключи аксары.
    letters: Vec<char>,
}

/// Соседи на QWERTY: такая опечатка вероятнее случайной.
const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

/// Клавиши Bali QWERTY для букв ключа аксары.
const AKSARA_KEYS: [(char, char); 23] = [
    ('\u{1B02}', 'q'),
    ('\u{1B2F}', 'w'),
    ('\u{1B42}', 'e'),
    ('\u{1B3E}', 'e'),
    ('\u{1B2D}', 'r'),
    ('\u{1B22}', 't'),
    ('\u{1B2C}', 'y'),
    ('\u{1B38}', 'u'),
    ('\u{1B36}', 'i'),
    ('\u{1B40}', 'o'),
    ('\u{1B27}', 'p'),
    ('\u{1B32}', 's'),
    ('\u{1B24}', 'd'),
    ('\u{1B15}', 'g'),
    ('\u{1B17}', 'g'),
    ('\u{1B33}', 'h'),
    ('\u{1B1A}', 'j'),
    ('\u{1B13}', 'k'),
    ('\u{1B2E}', 'l'),
    ('\u{1B18}', 'c'),
    ('\u{1B29}', 'b'),
    ('\u{1B26}', 'n'),
    ('\u{1B2B}', 'm'),
];

fn neighbours(a: char, b: char) -> bool {
    let key = |c| AKSARA_KEYS.iter().find(|(l, _)| *l == c).map_or(c, |(_, k)| *k);
    let (a, b) = (key(a), key(b));
    let at = |c| ROWS.iter().enumerate().find_map(|(y, r)| r.find(c).map(|x| (x as f32 + y as f32 * 0.5, y as i32)));
    match (at(a), at(b)) {
        (Some((x1, y1)), Some((x2, y2))) => (x1 - x2).abs() <= 1.0 && (y1 - y2).abs() <= 1,
        _ => false,
    }
}

impl Lexicon {
    /// Строки `latin, aksara, a|g, freq, …` через табуляцию. Неполные строки пропускаются.
    pub fn from_tsv(tsv: &str) -> Self {
        Self::from_packs(&[tsv])
    }

    /// Несколько пакетов по старшинству. Следующий пакет добавляет новые слова и уточняет те,
    /// где чтение `e` было угадано (статус `m`); остальные слова не меняет.
    pub fn from_packs(packs: &[&str]) -> Self {
        let mut lex = Self { text: String::with_capacity(packs.iter().map(|p| p.len() * 3 / 2).sum()), ..Self::default() };
        for tsv in packs {
            lex.read_pack(tsv);
            lex.index();
        }
        lex.text.shrink_to_fit();
        let mut model = EModel::default();
        for &(key, n) in &lex.latin {
            let e = lex.entry(n);
            if e.freq > 0 && lex.str(key).contains('e') {
                model.learn(e.latin, e.aksara);
            }
        }
        lex.model = model;
        lex.common = lex.most_common(40);
        let letters: std::collections::BTreeSet<char> = lex.aksara.iter().flat_map(|(k, _)| lex.str(*k).chars()).collect();
        lex.letters = letters.into_iter().collect();
        lex
    }

    fn most_common(&self, n: usize) -> Vec<u32> {
        let mut ids: Vec<u32> = (0..self.rows.len() as u32).collect();
        ids.sort_by_key(|&i| std::cmp::Reverse(self.rows[i as usize].freq));
        let mut out: Vec<u32> = Vec::new();
        for i in ids {
            if out.len() == n {
                break;
            }
            if !out.iter().any(|&o| self.entry(o).latin == self.entry(i).latin) {
                out.push(i);
            }
        }
        out
    }

    /// Самые частые слова словаря.
    pub fn common(&self) -> impl Iterator<Item = Entry<'_>> {
        self.common.iter().map(|&n| self.entry(n))
    }

    /// Индекс ещё описывает только прежние пакеты.
    fn read_pack(&mut self, tsv: &str) {
        for line in tsv.lines() {
            let mut f = line.split('\t');
            let (Some(latin), Some(aksara), Some(st), Some(freq)) = (f.next(), f.next(), f.next(), f.next()) else {
                continue;
            };
            if latin.is_empty() || aksara.is_empty() {
                continue;
            }
            let key = latin_key(latin);
            let old: Vec<u32> = self.same(&self.latin, &key).collect();
            if !old.is_empty() {
                if let Some(&n) = old.iter().find(|n| self.rows[**n as usize].guess) {
                    let (latin, aksara) = (self.store(latin), self.store(aksara));
                    let row = &mut self.rows[n as usize];
                    (row.latin, row.aksara, row.guess) = (latin, aksara, false);
                }
                // Имена (частота 0) не мешают обычному слову.
                if old.iter().any(|n| self.rows[*n as usize].freq > 0) {
                    continue;
                }
            }
            let row = Row {
                latin: self.store(latin),
                aksara: self.store(aksara),
                freq: freq.parse().unwrap_or(0),
                attested: st == "a",
                guess: st == "m",
            };
            self.rows.push(row);
        }
    }

    fn store(&mut self, s: &str) -> Span {
        let at = self.text.len() as u32;
        self.text.push_str(s);
        Span { at, len: s.len() as u16 }
    }

    fn str(&self, s: Span) -> &str {
        &self.text[s.at as usize..s.at as usize + s.len as usize]
    }

    fn entry(&self, n: u32) -> Entry<'_> {
        let r = &self.rows[n as usize];
        let status = if r.attested { Status::Attested } else { Status::Generated };
        Entry { latin: self.str(r.latin), aksara: self.str(r.aksara), status, freq: r.freq, id: n }
    }

    fn index(&mut self) {
        let build = |lex: &mut Self, word: fn(&Row) -> Span, key: fn(&str) -> String| {
            let mut list: Vec<(Span, u32)> = Vec::with_capacity(lex.rows.len());
            for n in 0..lex.rows.len() {
                let span = word(&lex.rows[n]);
                let k = key(lex.str(span));
                // Чаще всего ключ совпадает со словом, тогда он места не занимает.
                let span = if k == lex.str(span) { span } else { lex.store(&k) };
                list.push((span, n as u32));
            }
            list.sort_unstable_by(|a, b| lex.str(a.0).cmp(lex.str(b.0)).then(a.1.cmp(&b.1)));
            list
        };
        self.latin = build(self, |r| r.latin, latin_key);
        self.aksara = build(self, |r| r.aksara, aksara_key);
    }

    /// Строки `слово\tследующее:число следующее:число …`, ключами латиницы.
    pub fn load_bigrams(&mut self, tsv: &str) {
        self.pairs = tsv.into();
        self.pair_lines = std::iter::once(0)
            .chain(tsv.match_indices('\n').map(|(i, _)| i as u32 + 1))
            .filter(|&i| tsv[i as usize..].lines().next().is_some_and(|l| l.contains('\t')))
            .collect();
        let word = |i: &u32| tsv[*i as usize..].split('\t').next();
        self.pair_lines.sort_unstable_by(|a, b| word(a).cmp(&word(b)));
    }

    /// Частые продолжения слова с числом встреч.
    fn next<'a>(&'a self, word: &str) -> impl Iterator<Item = (&'a str, u32)> {
        let split = |i: u32| self.pairs[i as usize..].lines().next().and_then(|l| l.split_once('\t')).unwrap_or_default();
        let at = self.pair_lines.binary_search_by(|i| split(*i).0.cmp(word));
        let list = at.map_or("", |i| split(self.pair_lines[i]).1);
        list.split(' ').filter_map(|x| x.split_once(':')).filter_map(|(w, n)| Some((w, n.parse().ok()?)))
    }

    pub fn e_model(&self) -> &EModel {
        &self.model
    }

    /// Лучшая запись слова по ключу латиницы.
    fn best(&self, key: &str) -> Option<Entry<'_>> {
        self.same(&self.latin, key).map(|n| self.entry(n)).reduce(|a, b| if b.freq > a.freq { b } else { a })
    }

    /// Ключ латиницы для слова, написанного аксарой.
    pub fn key_of_aksara(&self, word: &str) -> Option<String> {
        self.same(&self.aksara, &aksara_key(word))
            .map(|n| self.entry(n))
            .max_by_key(|e| (e.aksara == word, e.freq))
            .map(|e| latin_key(e.latin))
    }

    /// Запись с таким чтением и написанием.
    pub fn find(&self, key: &str, aksara: &str) -> Option<Entry<'_>> {
        self.same(&self.latin, key).map(|n| self.entry(n)).find(|e| e.aksara == aksara)
    }

    /// Записи с тем же словом аксарой, в том числе с другими историческими буквами. Частые первыми.
    pub fn same_aksara(&self, word: &str) -> Vec<Entry<'_>> {
        let key = aksara_key(word);
        let mut v: Vec<Entry> = self.same(&self.aksara, &key).map(|n| self.entry(n)).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.freq));
        v
    }

    /// Что обычно идёт после слова, с оценкой.
    pub fn following(&self, prev: &str) -> Vec<(Entry<'_>, f32)> {
        self.next(prev).filter_map(|(w, n)| Some((self.best(w)?, 3.0 * (1.0 + n as f32).ln()))).collect()
    }

    /// Насколько слово ожидаемо после `prev`.
    pub fn boost(&self, prev: Option<&str>, key: &str) -> f32 {
        let hits = prev.and_then(|p| self.next(p).find(|(w, _)| *w == key)).map_or(0, |x| x.1);
        3.0 * (1.0 + hits as f32).ln()
    }

    /// Известные слова на расстоянии одной правки, вероятные первыми.
    pub fn similar(&self, latin: &str, prev: Option<&str>) -> Vec<(Entry<'_>, f32)> {
        const LETTERS: [char; 26] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z'];
        self.one_edit(&latin_key(latin), &LETTERS, prev, |w| self.best(w))
    }

    /// То же для слова, набранного аксарой.
    pub fn similar_aksara(&self, word: &str, prev: Option<&str>) -> Vec<(Entry<'_>, f32)> {
        self.one_edit(&aksara_key(word), &self.letters, prev, |w| {
            self.same(&self.aksara, w).map(|n| self.entry(n)).reduce(|a, b| if b.freq > a.freq { b } else { a })
        })
    }

    fn one_edit<'a>(
        &'a self,
        key: &str,
        letters: &[char],
        prev: Option<&str>,
        find: impl Fn(&str) -> Option<Entry<'a>>,
    ) -> Vec<(Entry<'a>, f32)> {
        let key: Vec<char> = key.chars().collect();
        if key.len() < 4 || key.len() > 20 {
            return vec![];
        }
        let mut found: Vec<(Entry, f32)> = Vec::new();
        let mut check = |w: Vec<char>, bonus: f32| {
            let w: String = w.into_iter().collect();
            if let Some(e) = find(&w).filter(|e| e.freq > 0) {
                let score = (1.0 + e.freq as f32).ln() + bonus + self.boost(prev, &latin_key(e.latin));
                match found.iter_mut().find(|f| f.0.id == e.id) {
                    Some(f) => f.1 = f.1.max(score),
                    None => found.push((e, score)),
                }
            }
        };
        for i in 0..=key.len() {
            for &c in letters {
                let near = i > 0 && (neighbours(key[i - 1], c) || key[i - 1] == c) || i < key.len() && neighbours(key[i], c);
                let mut w = key.clone();
                w.insert(i, c);
                check(w, if near { 0.5 } else { 0.0 });
                if i < key.len() && key[i] != c {
                    let mut w = key.clone();
                    w[i] = c;
                    check(w, if neighbours(key[i], c) { 2.0 } else { -2.0 });
                }
            }
            if i < key.len() {
                let mut w = key.clone();
                w.remove(i);
                check(w, 0.5);
            }
            if i + 1 < key.len() && key[i] != key[i + 1] {
                let mut w = key.clone();
                w.swap(i, i + 1);
                check(w, 2.0);
            }
        }
        found.sort_by(|a, b| b.1.total_cmp(&a.1));
        found
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Записи, чей ключ начинается с `key`.
    fn range<'a>(&'a self, index: &'a [(Span, u32)], key: &'a str) -> impl Iterator<Item = (&'a str, u32)> {
        let from = index.partition_point(|(k, _)| self.str(*k) < key);
        index[from..].iter().map(|(k, n)| (self.str(*k), *n)).take_while(move |(k, _)| k.starts_with(key))
    }

    /// Записи, чей ключ равен `key`.
    fn same<'a>(&'a self, index: &'a [(Span, u32)], key: &'a str) -> impl Iterator<Item = u32> {
        self.range(index, key).take_while(move |(k, _)| *k == key).map(|(_, n)| n)
    }

    /// Все записи слова, написанного латиницей. `é` в запросе требует `é` в слове.
    pub fn exact(&self, latin: &str) -> Vec<Entry<'_>> {
        let mut v: Vec<Entry> = self
            .same(&self.latin, &latin_key(latin))
            .map(|n| self.entry(n))
            .filter(|e| accents_fit(latin, e.latin))
            .collect();
        // Устойчивая сортировка: порядок написаний внутри слова задан пакетом.
        v.sort_by_key(|e| std::cmp::Reverse(e.freq));
        v
    }

    /// Продолжения слова, частые первыми, по одной записи на слово.
    /// Имена (частота 0) предлагаются, только если слово начато с заглавной.
    /// `prev`: ключ предыдущего слова, его обычные продолжения поднимаются выше.
    pub fn by_latin(&self, prefix: &str, prev: Option<&str>, n: usize) -> Vec<(Entry<'_>, f32)> {
        let key = latin_key(prefix);
        if key.is_empty() {
            return vec![];
        }
        let names = prefix.starts_with(char::is_uppercase);
        let hits = self
            .range(&self.latin, &key)
            .filter(|(k, _)| k.len() > key.len())
            .map(|(_, n)| self.entry(n))
            .filter(|e| (e.freq > 0 || names) && accents_fit(prefix, e.latin))
            .collect();
        top(hits, n, |e| e.latin, |k| self.boost(prev, k))
    }

    /// Слова, чья аксара продолжает `prefix`. Точное совпадение тоже входит.
    pub fn by_aksara(&self, prefix: &str, prev: Option<&str>, n: usize) -> Vec<(Entry<'_>, f32)> {
        let key = aksara_key(prefix);
        if key.is_empty() {
            return vec![];
        }
        let hits = self.range(&self.aksara, &key).map(|(_, n)| self.entry(n)).filter(|e| e.freq > 0).collect();
        top(hits, n, |e| e.aksara, |k| self.boost(prev, k))
    }
}

fn top<'a>(
    mut v: Vec<Entry<'a>>,
    n: usize,
    id: impl Fn(&Entry<'a>) -> &'a str,
    boost: impl Fn(&str) -> f32,
) -> Vec<(Entry<'a>, f32)> {
    v.sort_by(|a, b| b.freq.cmp(&a.freq).then(a.latin.len().cmp(&b.latin.len())).then(a.latin.cmp(b.latin)));
    // Контекст проверяем только у частых слов: этого хватает, а ключи считать дорого.
    v.truncate(300);
    let mut scored: Vec<(Entry, f32)> =
        v.into_iter().map(|e| (e, (1.0 + e.freq as f32).ln() + boost(&latin_key(e.latin)))).collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut out: Vec<(Entry, f32)> = Vec::with_capacity(n);
    for (e, score) in scored {
        if out.len() == n {
            break;
        }
        if !out.iter().any(|(o, _)| id(o) == id(&e)) {
            out.push((e, score));
        }
    }
    out
}

fn accents_fit(typed: &str, word: &str) -> bool {
    let strip = |s: &str| -> Vec<char> { s.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect() };
    if !typed.contains(['é', 'è', 'É', 'È']) {
        return true;
    }
    let word = strip(word);
    strip(typed).iter().enumerate().all(|(i, c)| !matches!(c, 'é' | 'è') || matches!(word.get(i), Some('é' | 'è')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex() -> Lexicon {
        Lexicon::from_tsv(
            "sané\tᬲᬦᬾ\ta\t100\twpt\nsaking\tᬲᬓᬶᬂ\ta\t50\twpt\nsampun\tᬲᬫ᭄ᬧᬸᬦ᭄\ta\t70\twt\nSané\tx\nbali\tᬩᬮᬶ\ta\t9\nbalé\tᬩᬮᬾ\tg\t5\n\n",
        )
    }

    #[test]
    fn finds_words_without_accent_and_case() {
        assert_eq!(lex().len(), 5);
        assert_eq!(lex().exact("Sane")[0].latin, "sané");
        assert_eq!(lex().exact("sané")[0].latin, "sané");
        assert!(lex().exact("bali").iter().all(|e| e.latin == "bali"));
        assert!(lex().exact("sa").is_empty());
    }

    #[test]
    fn completes_by_frequency() {
        let l = lex();
        let got: Vec<_> = l.by_latin("sa", None, 5).iter().map(|e| e.0.latin).collect();
        assert_eq!(got, ["sané", "sampun", "saking"]);
        assert!(l.by_latin("", None, 5).is_empty());
        let names = Lexicon::from_tsv("Saneo\tᬲᬦᬾᬬᭀ\ta\t0\n");
        assert_eq!((names.by_latin("san", None, 5).len(), names.by_latin("San", None, 5).len()), (0, 1));
        assert_eq!(l.by_latin("balé", None, 5).len(), 0);
    }

    #[test]
    fn completes_aksara_while_cluster_is_unfinished() {
        let l = lex();
        for p in ["ᬲ", "ᬲᬫ", "ᬲᬫ᭄", "ᬲᬫ᭄ᬧ", "ᬲᬫ᭄ᬧᬸ"] {
            assert!(l.by_aksara(p, None, 5).iter().any(|e| e.0.latin == "sampun"), "{p}");
        }
    }

    #[test]
    fn context_lifts_usual_next_words() {
        let mut l = lex();
        l.load_bigrams("bali\tsaking:40 sané:2\n");
        assert_eq!(l.by_latin("sa", Some("bali"), 1)[0].0.latin, "saking");
        assert_eq!(l.by_latin("sa", None, 1)[0].0.latin, "sané");
        assert_eq!(l.following("bali")[0].0.latin, "saking");
        assert_eq!(l.key_of_aksara("ᬩᬮᬶ").as_deref(), Some("bali"));
        assert!(l.following("xyz").is_empty());
    }

    #[test]
    fn finds_words_one_typo_away() {
        let l = lex();
        for typo in ["sampin", "sapmun", "sampn", "sammpun", "dampun"] {
            assert_eq!(l.similar(typo, None).first().map(|x| x.0.latin), Some("sampun"), "{typo}");
        }
        assert!(l.similar("sa", None).is_empty());
        assert!(l.similar("kucing", None).is_empty());
    }

    #[test]
    fn finds_aksara_words_one_typo_away() {
        let l = lex();
        // ᬲᬫ᭄ᬧᬸᬦ᭄: соседняя гласная, пропущенная буква, лишняя буква, перестановка.
        for typo in ["\u{1B32}\u{1B2B}\u{1B44}\u{1B27}\u{1B36}\u{1B26}\u{1B44}", "\u{1B32}\u{1B2B}\u{1B44}\u{1B27}\u{1B26}\u{1B44}", "\u{1B32}\u{1B2B}\u{1B44}\u{1B27}\u{1B38}\u{1B26}\u{1B26}\u{1B44}", "\u{1B2B}\u{1B32}\u{1B44}\u{1B27}\u{1B38}\u{1B26}\u{1B44}"] {
            assert_eq!(l.similar_aksara(typo, None).first().map(|x| x.0.latin), Some("sampun"), "{typo}");
        }
        assert!(l.similar_aksara("\u{1B32}", None).is_empty());
        assert_eq!(l.same_aksara("\u{1B31}\u{1B2B}\u{1B44}\u{1B27}\u{1B38}\u{1B26}\u{1B44}")[0].latin, "sampun");
        assert_eq!(l.common().next().map(|e| e.latin), Some("sané"));
    }

    #[test]
    fn second_pack_adds_words_and_corrects_only_guesses() {
        let l = Lexicon::from_packs(&[
            "enggal\tᬳᭂᬂᬕᬮ᭄\tm\t50\nbalé\tᬩᬮᬾ\tg\t5\nSebel\tᬲᬾᬩᭂᬮ᭄\ta\t0\n",
            "énggal\tᬳᬾᬂᬕᬮ᭄\tg\t1\nbale\tᬩᬍ\tg\t1\nsebel\tᬲᭂᬩᭂᬮ᭄\tg\t1\npeteng\tᬧᭂᬢᭂᬂ\tg\t1\n",
        ]);
        let one = |w: &str| l.exact(w).iter().map(|e| (e.latin.to_string(), e.freq)).collect::<Vec<_>>();
        assert_eq!(one("enggal"), [("énggal".to_string(), 50)]);
        assert_eq!(one("bale"), [("balé".to_string(), 5)]);
        assert_eq!(one("sebel")[0], ("sebel".to_string(), 1));
        assert_eq!(one("peteng").len(), 1);
    }
}
