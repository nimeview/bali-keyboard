//! Собирает словарный пакет из data/cache/*.tsv.
//!
//! Запуск из корня проекта: cargo run --release -p aksara-packer
use aksara_core::{
    script::{aksara_key, compose, is_independent},
    translit::{EModel, agrees, latin_key, read_e, to_aksara, to_aksara_with, variants_with},
};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
};

struct Attested {
    latin: String,
    aksara: String,
    source: &'static str,
    reference: String,
}

const MIN_TIMES: u32 = 3;

fn clean(w: &str) -> &str {
    w.trim_matches(|c: char| !c.is_alphabetic())
}

/// Если чтение `e` известно из текста, написание с другим чтением это другое слово.
fn reads_as(latin: &str, aksara: &str, sure: bool) -> bool {
    match read_e(latin, aksara) {
        Some(mask) => !sure || mask == 0,
        None => false,
    }
}

fn main() -> io::Result<()> {
    let (mut ok, mut rejected) = (Vec::<Attested>::new(), [0u32; 2]);
    let mut add = |latin: &str, aksara: &str, source: &'static str, reference: &str, bad: &mut u32| {
        let latin = clean(latin);
        let roman = latin.len() > 1 && latin.chars().all(|c| "IVXLC".contains(c));
        if latin.chars().count() < 2 || roman || !latin.chars().all(|c| c.is_alphabetic() || "-'’".contains(c)) {
            return;
        }
        if agrees(latin, aksara) {
            ok.push(Attested { latin: latin.into(), aksara: compose(aksara), source, reference: reference.into() });
        } else {
            *bad += 1;
        }
    };
    for line in fs::read_to_string("data/cache/wiktionary.tsv")?.lines() {
        let (l, a) = line.split_once('\t').unwrap();
        if !l.contains(' ') {
            add(l, a, "wt", l, &mut rejected[0]);
        }
    }
    for line in fs::read_to_string("data/cache/pairs.tsv")?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let latin: Vec<&str> = f[0].split_whitespace().collect();
        let aksara: Vec<&str> = f[1].split([' ', '\u{200B}', '\u{200C}']).filter(|x| !x.is_empty()).collect();
        if latin.len() == aksara.len() {
            for (l, a) in latin.iter().zip(aksara) {
                add(l, a, "wp", f[2], &mut rejected[1]);
            }
        }
    }

    // Написание слова с é берём из предложений, где авторы расставляют диакритику.
    let mut careful: HashMap<String, Vec<(String, u32)>> = HashMap::new();
    let mut model = EModel::default();
    for line in fs::read_to_string("data/cache/careful.tsv")?.lines() {
        let (w, n) = line.split_once('\t').unwrap();
        careful.entry(latin_key(w)).or_default().push((w.to_string(), n.parse().unwrap()));
        if let Some(a) = to_aksara_with(w, Some(0)) {
            model.learn(w, &a);
        }
    }
    // Частоты форм. Формы одного слова с é и без неё складываются.
    let mut groups: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    for line in fs::read_to_string("data/cache/freq.tsv")?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let (w, rate) = (f[0], f[1].parse::<u32>().unwrap());
        let times: u32 = f[2..5].iter().map(|n| n.parse::<u32>().unwrap()).sum();
        let key = latin_key(w);
        let known = times >= MIN_TIMES || careful.contains_key(&key);
        if known && w.chars().count() >= 2 && key.contains(['a', 'e', 'i', 'o', 'u']) && to_aksara(w).is_some() {
            groups.entry(key).or_default().push((w.replace('è', "é"), rate.max(1)));
        }
    }
    let mut words: Vec<(String, u32)> = Vec::new();
    for (key, forms) in groups {
        let total: u32 = forms.iter().map(|f| f.1).sum();
        let sure = careful.get(&key).into_iter().flatten();
        let all: u32 = sure.clone().map(|f| f.1).sum();
        // Разные слова могут отличаться только буквой é: держим все обычные формы.
        let mut kept: Vec<(String, u32)> = sure
            .filter(|f| f.1 * 5 >= all && f.0.chars().count() == forms[0].0.chars().count())
            .map(|f| (f.0.clone(), (total as u64 * f.1 as u64 / all as u64).max(1) as u32))
            .collect();
        if kept.is_empty() {
            let best = forms.iter().max_by_key(|f| (f.1, std::cmp::Reverse(&f.0))).unwrap();
            kept.push((best.0.clone(), total));
        }
        words.extend(kept);
    }
    for a in &ok {
        if a.source == "wt" && !words.iter().any(|w| latin_key(&w.0) == latin_key(&a.latin)) {
            words.push((a.latin.clone(), 1));
        }
    }

    let spell = |w: &str| {
        let sure = w.contains('é') || careful.contains_key(&latin_key(w));
        if sure { Some(0) } else { model.predict(w) }
    };
    // Слова, которые встречаются в связном тексте Википедии на аксаре.
    let mut running: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for line in fs::read_to_string("data/cache/tokens.tsv")?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        running.entry(aksara_key(f[0])).or_default().push((f[0].into(), f[2].into()));
    }
    for (w, _) in &words {
        // Чтение `e` берём из латинской формы: в этих текстах ᬾ и ᭂ часто путают.
        let own_key = aksara_key(&to_aksara_with(w, spell(w)).unwrap());
        for v in variants_with(w, spell(w)).into_iter().filter(|v| aksara_key(v) == own_key) {
            for (a, page) in running.get(&aksara_key(&v)).into_iter().flatten() {
                if *a == v && !ok.iter().rev().take(4).any(|o| o.latin == *w && o.aksara == v) {
                    ok.push(Attested { latin: w.clone(), aksara: v.clone(), source: "wpt", reference: page.clone() });
                }
            }
        }
    }

    let overrides: Vec<(String, String)> = fs::read_to_string("data/overrides.tsv")?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .map(|f| (f[0].to_string(), compose(f[1])))
        .collect();
    let mut by_key: BTreeMap<String, Vec<&Attested>> = BTreeMap::new();
    for a in &ok {
        by_key.entry(latin_key(&a.latin)).or_default().push(a);
    }
    let dictionary: std::collections::BTreeSet<String> =
        ok.iter().filter(|a| a.source == "wt").map(|a| latin_key(&a.latin)).collect();
    let mut rows: BTreeMap<(String, u8, String), String> = BTreeMap::new();
    let (mut attested, mut generated, mut names) = (0, 0, 0);
    let mut used = std::collections::BTreeSet::new();
    for (w, n) in &words {
        let key = latin_key(w);
        used.insert(key.clone());
        let mut seen: Vec<&str> = Vec::new();
        let mut found: Vec<&&Attested> =
            by_key.get(&key).into_iter().flatten().filter(|a| reads_as(w, &a.aksara, careful.contains_key(&key)) && (a.source != "wpt" || a.latin == *w)).collect();
        let own = to_aksara_with(w, spell(w)).unwrap();
        // Сначала написание в тексте, совпавшее с правилом, затем словарь, текст, имена.
        found.sort_by_key(|a| {
            let rank = match a.source {
                _ if overrides.iter().any(|o| o.0 == *w && o.1 == a.aksara) => 0,
                "wt" if a.aksara == own => 0,
                "wt" => 2,
                "wpt" if a.aksara == own && !dictionary.contains(&latin_key(w)) => 1,
                "wpt" => 3,
                _ => 4,
            };
            (rank, &a.reference, &a.aksara)
        });
        // Имя собственное пишется с ᬅ, а обычное слово с ᬳ: написание имени не переносим на слово.
        let only_name = found.iter().all(|a| a.source == "wp" && a.aksara.starts_with(is_independent));
        if found.is_empty() || only_name {
            // `m`: чтение e угадано, словарь или текст с é может его поправить.
            let status = if spell(w) == Some(0) || !key.contains('e') { 'g' } else { 'm' };
            rows.insert((w.clone(), 0, own.clone()), format!("{status}\t{n}\trule\t"));
            generated += 1;
        } else {
            attested += 1;
        }
        for a in found {
            if !seen.contains(&a.aksara.as_str()) && seen.len() < 3 {
                seen.push(&a.aksara);
                rows.insert((w.clone(), seen.len() as u8, a.aksara.clone()), format!("a\t{n}\t{}\t{}", a.source, a.reference));
            }
        }
    }
    for (key, list) in &by_key {
        if !used.contains(key) {
            names += 1;
            let mut seen: Vec<&str> = Vec::new();
            for a in list {
                if !seen.contains(&a.aksara.as_str()) && seen.len() < 3 {
                    seen.push(&a.aksara);
                    rows.insert(
                        (list[0].latin.clone(), seen.len() as u8, a.aksara.clone()),
                        format!("a\t0\t{}\t{}", a.source, a.reference),
                    );
                }
            }
        }
    }
    let mut out = String::new();
    for ((latin, _, aksara), rest) in &rows {
        out += &format!("{latin}\t{aksara}\t{rest}\n");
    }
    fs::create_dir_all("data/packs/wiki")?;
    fs::write("data/packs/wiki/lexicon.tsv", &out)?;
    // Следующие слова: до десяти самых частых продолжений, только слова из пакета.
    let mut next: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    for line in fs::read_to_string("data/cache/bigrams.tsv")?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let (a, b, n) = (latin_key(f[0]), latin_key(f[1]), f[2].parse::<u32>().unwrap());
        if used.contains(&a) && used.contains(&b) {
            let list = next.entry(a).or_default();
            match list.iter_mut().find(|x| x.0 == b) {
                Some(x) => x.1 += n,
                None => list.push((b, n)),
            }
        }
    }
    let mut pairs = String::new();
    for (a, mut list) in next {
        list.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
        list.truncate(10);
        let list: Vec<String> = list.iter().map(|(b, n)| format!("{b}:{n}")).collect();
        pairs += &format!("{a}\t{}\n", list.join(" "));
    }
    fs::write("data/packs/wiki/bigrams.tsv", pairs)?;
    fs::write(
        "data/packs/wiki/manifest.json",
        format!(
            r#"{{
  "name": "wiki",
  "version": "0.3.0",
  "license": "CC-BY-SA-4.0",
  "columns": ["latin", "aksara", "status: a=attested g=generated m=generated with a guessed e", "frequency per 10M words", "source", "reference"],
  "sources": [
    {{ "id": "wp", "name": "Balinese Wikipedia", "url": "https://ban.wikipedia.org", "license": "CC-BY-SA-4.0", "retrieved": "2026-12-19" }},
    {{ "id": "wpt", "name": "Balinese Wikipedia, running text in Balinese script", "url": "https://ban.wikipedia.org", "license": "CC-BY-SA-4.0", "retrieved": "2026-12-19" }},
    {{ "id": "ws", "name": "Balinese Wikisource, word frequencies and word pairs", "url": "https://ban.wikisource.org", "license": "CC-BY-SA-4.0", "retrieved": "2026-12-19" }},
    {{ "id": "web", "name": "FineWeb-2 ban_Latn without basabali.org, word frequencies and word pairs", "url": "https://huggingface.co/datasets/HuggingFaceFW/fineweb-2", "license": "ODC-By-1.0", "retrieved": "2026-12-19" }},
    {{ "id": "wt", "name": "English Wiktionary, Balinese entries", "url": "https://en.wiktionary.org/wiki/Category:Balinese_lemmas", "license": "CC-BY-SA-4.0", "retrieved": "2026-12-19" }},
    {{ "id": "rule", "name": "Generated by aksara-core rules, not verified" }}
  ],
  "counts": {{ "rows": {}, "words_attested": {attested}, "words_generated": {generated}, "names": {names}, "rejected_wt": {}, "rejected_wp": {} }}
}}
"#,
            rows.len(), rejected[0], rejected[1]
        ),
    )?;
    println!("строк {} | слова: найдено {attested}, по правилам {generated} | имена {names} | отброшено wt {} wp {}", rows.len(), rejected[0], rejected[1]);
    kamus()
}

/// Отдельный пакет: лицензия CC BY-NC не совместима с CC BY-SA, поэтому данные не смешиваются.
/// Частот здесь нет, их подставит ядро из других пакетов.
fn kamus() -> io::Result<()> {
    let (mut out, mut n) = (String::new(), 0);
    let mut last = String::new();
    for line in fs::read_to_string("data/cache/kamus.tsv")?.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == last {
            continue;
        }
        last = f[0].to_string();
        if let Some(a) = to_aksara_with(f[0], Some(0)) {
            out += &format!("{}\t{a}\tg\t1\tkamus\tp. {}\t{}\t{}\n", f[0], f[3], f[1], f[2]);
            n += 1;
        }
    }
    fs::create_dir_all("data/packs/kamus")?;
    fs::write("data/packs/kamus/lexicon.tsv", out)?;
    fs::write(
        "data/packs/kamus/manifest.json",
        format!(
            r#"{{
  "name": "kamus",
  "version": "0.1.0",
  "license": "CC-BY-NC-4.0",
  "columns": ["latin", "aksara", "status: g=generated by rules from the dictionary spelling", "frequency: always 1", "source", "PDF page", "syllables", "speech level"],
  "attribution": "Ni Luh Partami, I Made Sudiana, I Nengah Sukayana, Ida Ayu Mirah Purwiati. Kamus Bali-Indonesia, edisi ke-3. Balai Bahasa Bali, 2016.",
  "changes": "Only Balinese word forms, syllables and speech levels were extracted by a program from the scanned text. Definitions are not included. Balinese script was generated. Recognition errors are possible.",
  "sources": [
    {{ "id": "kamus", "name": "Kamus Bali-Indonesia, edisi ke-3", "url": "https://repositori.kemendikdasmen.go.id/16215/", "license": "CC-BY-NC-4.0", "retrieved": "2026-12-19" }}
  ],
  "counts": {{ "rows": {n} }}
}}
"#
        ),
    )?;
    println!("kamus: форм {n}");
    Ok(())
}
