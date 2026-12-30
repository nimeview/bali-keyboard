use aksara_core::{lexicon::Lexicon, session::*};
use std::time::Instant;

/// Цель: 95 % нажатий обрабатываются не дольше 5 мс. Проверяется в release на полном пакете.
#[test]
#[cfg_attr(debug_assertions, ignore = "запускать с --release")]
fn keystroke_is_fast() {
    let tsv = include_str!("../../data/packs/wiki/lexicon.tsv");
    let mut s = {
        let mut lex = Lexicon::from_packs(&[tsv, include_str!("../../data/packs/kamus/lexicon.tsv")]);
        lex.load_bigrams(include_str!("../../data/packs/wiki/bigrams.tsv"));
        Session::new(lex)
    };
    let mut t = Vec::new();
    for line in tsv.lines().step_by(40) {
        for c in line.split('\t').next().unwrap().chars() {
            let at = Instant::now();
            s.input(&c.to_string(), "");
            std::hint::black_box(s.candidates(""));
            t.push(at.elapsed());
        }
        s.space("");
    }
    t.sort();
    let p95 = t[t.len() * 95 / 100];
    println!("нажатий {} p50 {:?} p95 {:?} max {:?}", t.len(), t[t.len() / 2], p95, t.last().unwrap());
    assert!(p95.as_millis() <= 5);
}
