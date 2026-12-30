//! Имитация набора на предложениях, которых не было в обучении.
//! Запуск: cargo test --release -p aksara-core --test typing -- --nocapture
use aksara_core::{
    lexicon::Lexicon,
    script::aksara_key,
    session::*,
    translit::{latin_key, to_aksara},
};

/// Другой пакет для сравнения: OLD_WORDS=путь OLD_PAIRS=путь, тогда второй пакет не читается.
fn session() -> Session {
    let old = std::env::var("OLD_WORDS").ok().zip(std::env::var("OLD_PAIRS").ok());
    let (words, pairs, extra) = match &old {
        Some((w, p)) => (std::fs::read_to_string(w).unwrap(), std::fs::read_to_string(p).unwrap(), ""),
        None => (
            include_str!("../../data/packs/wiki/lexicon.tsv").into(),
            include_str!("../../data/packs/wiki/bigrams.tsv").into(),
            include_str!("../../data/packs/kamus/lexicon.tsv"),
        ),
    };
    let mut lex = Lexicon::from_packs(&[&words, extra]);
    lex.load_bigrams(&pairs);
    Session::new(lex)
}

fn rest(s: &mut Session, word: &str, before: &str) {
    for c in word.chars() {
        s.input(&c.to_string(), before);
    }
}

/// Каждый источник отдельно: проверки идут одновременно.
macro_rules! sources {
    ($($test:ident: $check:ident($source:literal, $step:literal);)*) => {$(
        #[test]
        #[cfg_attr(debug_assertions, ignore = "запускать с --release")]
        fn $test() {
            $check($source, $step);
        }
    )*};
}
sources! {
    latin_wikisource: latin_sentences("ws", 4);
    latin_wikipedia: latin_sentences("wp", 16);
    latin_web: latin_sentences("web", 4);
    aksara_wikisource: aksara_sentences("ws", 8);
    aksara_wikipedia: aksara_sentences("wp", 40);
}

fn latin_sentences(source: &str, step: usize) {
    // Предложения с сайтов не публикуем: проверяем на них, только если они собраны на этом компьютере.
    let web = std::fs::read_to_string("../data/cache/heldout_web.txt").unwrap_or_default();
    let text = format!("{}{web}", include_str!("data/heldout.txt"));
    let mut x = 11u64;
    let mut rnd = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize % n
    };
    let mut s = session();
    let (mut words, mut known, mut spoiled, mut top, mut keys, mut pressed) = (0, 0, 0, [0; 3], 0, 0);
    let (mut typos, mut fixed, mut offered) = (0, 0, 0);
    for line in text.lines().filter(|l| l.split('\t').next() == Some(source)).step_by(step) {
        let mut before = String::new();
        for word in line.split_once('\t').unwrap().1.split(' ').filter(|w| w.chars().all(|c| c.is_lowercase())) {
            let key = latin_key(word);
            words += 1;
            keys += key.len() + 1;
            let mut hit = None;
            for (i, c) in key.chars().enumerate() {
                s.input(&c.to_string(), &before);
                let shown: Vec<_> = s.candidates(&before);
                let found = shown.iter().filter(|c| c.kind != Kind::Literal).take(3).any(|c| latin_key(&c.reading) == key);
                if i < 3 && found {
                    top[i] += 1;
                }
                if found && hit.is_none() {
                    hit = Some(i + 2);
                }
            }
            pressed += hit.unwrap_or(key.len() + 1).min(key.len() + 1);
            let first = s.candidates(&before).remove(0);
            known += (first.kind == Kind::Exact) as usize;
            spoiled += (first.kind == Kind::Correction) as usize;
            let committed = s.space(&before);
            // Та же буква рядом на клавиатуре: самая частая ошибка пальца.
            if key.len() >= 4 && first.kind == Kind::Exact {
                let mut t: Vec<char> = key.chars().collect();
                let i = rnd(t.len() - 1);
                if rnd(2) == 0 {
                    t.swap(i, i + 1);
                } else {
                    let row = ["qwertyuiop", "asdfghjkl", "zxcvbnm"].into_iter().find(|r| r.contains(t[i])).unwrap();
                    let p = row.find(t[i]).unwrap();
                    t[i] = row.as_bytes()[if p == 0 { 1 } else { p - 1 }] as char;
                }
                let t: String = t.into_iter().collect();
                if t != key {
                    rest(&mut s, &t, &before);
                    let c = s.candidates(&before);
                    typos += 1;
                    fixed += (latin_key(&c[0].reading) == key) as usize;
                    offered += c.iter().take(4).any(|c| latin_key(&c.reading) == key) as usize;
                    s.space(&before);
                }
            }
            before.clear();
            for a in committed {
                if let Action::Commit(t) = a {
                    before.push_str(&t);
                }
            }
        }
    }
    if words == 0 {
        return;
    }
    let p = |a: usize, b: usize| a as f64 * 100.0 / b as f64;
    println!(
        "{source}: слов {words} | известных {:.1}% | испорчено автоисправлением {:.2}% | слово среди трёх после 1/2/3 букв {:.0}/{:.0}/{:.0}% | нажатий {:.0}% | опечатки: исправлено {:.0}%, предложено {:.0}%",
        p(known, words), p(spoiled, words), p(top[0], words), p(top[1], words), p(top[2], words), p(pressed, keys), p(fixed, typos), p(offered, typos)
    );
    assert!(p(spoiled, words) < 1.5);
}

/// Bali QWERTY: слова набраны аксарой, часть с опечатками.
fn aksara_sentences(source: &str, step: usize) {
    const ROWS: [&str; 3] = ["ᬂᬯᭂᬭᬢᬬᬸᬶᭀᬧ", "ᬅᬲᬤᬖᬕᬳᬚᬓᬮᬃ", "ᬜᬡᬘᬪᬩᬦᬫ"];
    let mut x = 5u64;
    let mut rnd = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize % n
    };
    let mut s = session();
    s.set_mode(Mode::Aksara, "");
    // Измеряем словарь, а не память о проверочном тексте.
    s.set_options(Options { learn: false, ..Options::default() });
    let (mut words, mut unknown, mut spoiled, mut typos, mut fixed, mut wrong, mut offered) = (0, 0, 0, 0, 0, 0, 0);
    for line in include_str!("data/heldout.txt").lines().filter(|l| l.split('\t').next() == Some(source)).step_by(step) {
        let mut before = String::new();
        for word in line.split_once('\t').unwrap().1.split(' ').filter(|w| w.chars().all(|c| c.is_lowercase())) {
            s.set_mode(Mode::Latin, "");
            s.input(word, &before);
            let right = s.candidates(&before).remove(0);
            word.chars().for_each(|_| assert!(!s.backspace(&before).is_empty()));
            s.set_mode(Mode::Aksara, "");
            let known = right.kind == Kind::Exact;
            let Some(right) = Some(right.text).filter(|_| known).or_else(|| to_aksara(word)) else { continue };
            words += 1;
            unknown += !known as usize;
            let text = |s: &mut Session, typed: &str| {
                let mut now = format!("{before}{typed}");
                let acts = s.space(&now);
                for a in acts {
                    match a {
                        Action::Delete(n) => now = now.chars().take(now.chars().count() - n).collect(),
                        Action::Commit(t) => now.push_str(&t),
                        Action::Compose(_) => {}
                    }
                }
                now
            };
            let after = format!("{before}{right} ");
            spoiled += (text(&mut s, &right) != after) as usize;
            let mut t: Vec<char> = right.chars().collect();
            if known && t.len() >= 4 {
                let i = rnd(t.len() - 1);
                if rnd(2) == 0 {
                    t.swap(i, i + 1);
                } else if let Some(row) = ROWS.iter().find(|r| r.contains(t[i])) {
                    let row: Vec<char> = row.chars().collect();
                    let p = row.iter().position(|c| *c == t[i]).unwrap();
                    t[i] = row[if p == 0 { 1 } else { p - 1 }];
                }
                let t: String = t.into_iter().collect();
                if aksara_key(&t) != aksara_key(&right) {
                    typos += 1;
                    let got = text(&mut s, &t);
                    fixed += (got == after) as usize;
                    wrong += (got != after && got != format!("{before}{t} ")) as usize;
                    offered += s.candidates(&format!("{before}{t}")).iter().take(4).any(|c| c.text == right) as usize;
                }
            }
            before = after;
        }
    }
    let p = |a: usize, b: usize| a as f64 * 100.0 / b as f64;
    println!(
        "{source}, аксара: слов {words}, незнакомых {:.1}% | испорчено {:.2}% | опечатки: исправлено {:.0}%, исправлено неверно {:.1}%, предложено {:.0}%",
        p(unknown, words), p(spoiled, words), p(fixed, typos), p(wrong, typos), p(offered, typos)
    );
    assert!(p(spoiled, words) < 1.0);
}
