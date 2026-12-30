//! Сверка правил с парами из балийской Википедии. Пары содержат ошибки источника,
//! поэтому проверяется доля совпадений, а не каждая строка.
use aksara_core::translit::{EModel, agrees, latin_key, to_aksara, to_aksara_with, variants_with};

fn held_out(latin: &str) -> bool {
    // FNV-1a: деление не зависит от версии Rust и порядка строк.
    let h = latin.to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    h % 5 == 0
}

#[test]
fn matches_wikipedia_spelling() {
    let data = include_str!("data/pairs.tsv");
    let mut model = EModel::default();
    for (l, a) in data.lines().skip(1).filter_map(|x| x.split_once('\t')) {
        if !held_out(l) && agrees(l, a) {
            model.learn(l, a);
        }
    }
    for test_set in [false, true] {
        let (mut n, mut first, mut any, mut valid, mut shown) = (0, 0, 0, 0, 0);
        for line in data.lines().skip(1) {
            let (l, a) = line.split_once('\t').unwrap();
            if held_out(l) != test_set {
                continue;
            }
            n += 1;
            if !agrees(l, a) {
                continue;
            }
            valid += 1;
            let e = model.predict(l);
            let v = variants_with(l, e);
            first += (to_aksara_with(l, e).as_deref() == Some(a)) as u32;
            if v.iter().any(|x| x == a) {
                any += 1;
            } else if !test_set && shown < 25 {
                shown += 1;
                println!("{l}\t{a}\t{}", v.join(" "));
            }
        }
        let p = |x: u32| x as f64 * 100.0 / valid as f64;
        println!("отложенные={test_set} пар={n} согласованных={valid} первый={:.1}% среди вариантов={:.1}%", p(first), p(any));
        if test_set {
            assert!(p(first) >= 89.0 && p(any) >= 97.0);
        }
    }
}

/// Настоящие балийские слова из Wiktionary без диакритики. Модель учится на других источниках:
/// на словах из предложений, где авторы сами расставили é; сами проверяемые слова исключены.
#[test]
fn guesses_e_in_balinese_words() {
    let words: Vec<(String, &str)> = include_str!("data/wiktionary.tsv")
        .lines()
        .skip(1)
        .filter_map(|x| x.split_once('\t'))
        .map(|(l, a)| (latin_key(l), a))
        .filter(|(l, a)| l.contains('e') && agrees(l, a))
        .collect();
    let mut model = EModel::default();
    for (l, _) in include_str!("data/careful.tsv").lines().filter_map(|x| x.split_once('\t')) {
        if let Some(a) = to_aksara_with(l, Some(0)).filter(|_| !words.iter().any(|w| w.0 == latin_key(l))) {
            model.learn(l, &a);
        }
    }
    let key = |s: Option<String>| s.map(|s| aksara_core::script::aksara_key(&s));
    let score = |f: &dyn Fn(&str) -> Option<String>| {
        words.iter().filter(|(l, a)| key(f(l)) == key(Some(a.to_string()))).count() as f64 * 100.0 / words.len() as f64
    };
    let (rule, learned) = (score(&to_aksara), score(&|l| to_aksara_with(l, model.predict(l))));
    println!("слов с e {}: правило {rule:.1}%, модель {learned:.1}%", words.len());
    assert!(learned >= rule);
}
