//! Латиница ↔ Aksara Bali.
//!
//! Правила и их источники: `docs/research/transliteration.md`.
use crate::script::*;
use std::collections::HashMap;

/// Как читать `e` без диакритики.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum E {
    Pepet,
    Taling,
}

/// Выбор в местах, где одно латинское написание допускает несколько записей.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Choice {
    /// Бит i = 1: i-я неоднозначная `e` читается как taling.
    taling: u32,
    /// Гласная в начале слова своей буквой (ᬅ), а не через ᬳ.
    independent: bool,
    /// `ng` перед согласной как ᬗ᭄, а не ᬂ.
    nga_adeg: bool,
    /// `ks` как ᬓ᭄ᬱ.
    ks_sapa: bool,
    /// `re` после согласной знаком ᬺ, а не ᭄ᬭᭂ.
    ra_repa_sign: bool,
    /// `ai`, `au` знаками ᬿ, ᭁ, а не через ᬳ.
    diphthong: bool,
    /// `f v z` с rerekan.
    rerekan: bool,
}

const DEFAULT: Choice = Choice {
    taling: 0,
    independent: false,
    nga_adeg: false,
    ks_sapa: false,
    ra_repa_sign: true,
    diphthong: true,
    rerekan: true,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum P {
    /// Согласная: основная буква и признак буквы для чужого звука.
    C(char, bool),
    V(V),
    Break,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum V {
    A,
    I,
    U,
    O,
    /// Неоднозначная `e` с номером.
    E(u8),
    Pepet,
    Taling,
}

/// Ключ поиска: нижний регистр, без диакритики над `e`, без дефиса и апострофа.
pub fn latin_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ĕ' | 'ē' | 'ə' => out.push('e'),
            'á' | 'à' | 'â' | 'ā' => out.push('a'),
            '\'' | '’' | '‘' | '-' | '\u{300}'..='\u{36F}' => {}
            _ => out.push(c),
        }
    }
    out
}

fn parse(latin: &str) -> Option<Vec<P>> {
    let mut s: Vec<char> = Vec::new();
    for c in latin.chars().flat_map(char::to_lowercase) {
        match (c, s.last()) {
            ('\u{301}' | '\u{300}', Some('e')) => *s.last_mut().unwrap() = 'é',
            ('\u{302}' | '\u{306}', Some('e')) => *s.last_mut().unwrap() = 'ê',
            _ => s.push(c),
        }
    }
    let (mut out, mut i, mut e_no) = (Vec::new(), 0, 0u8);
    while i < s.len() {
        let next = s.get(i + 1).copied().unwrap_or(' ');
        let vowel_after = |k: usize| s.get(k).is_some_and(|c| "aiueoéèêĕ".contains(*c));
        let (p, n) = match (s[i], next) {
            ('n', 'g') => (P::C('ᬗ', false), 2),
            ('n', 'y') => (P::C('ᬜ', false), 2),
            ('s', 'y') if vowel_after(i + 2) => (P::C('ᬲ', false), 2),
            ('k', 'h') => (P::C('ᬔ', false), 2),
            ('g', 'h') => (P::C('ᬖ', false), 2),
            ('t', 'h') => (P::C('ᬣ', false), 2),
            ('d', 'h') => (P::C('ᬥ', false), 2),
            ('b', 'h') => (P::C('ᬪ', false), 2),
            ('p', 'h') => (P::C('ᬨ', false), 2),
            ('h', _) => (P::C('ᬳ', false), 1),
            ('n', _) => (P::C('ᬦ', false), 1),
            ('c', _) => (P::C('ᬘ', false), 1),
            ('r', _) => (P::C('ᬭ', false), 1),
            ('k' | 'q', _) => (P::C('ᬓ', false), 1),
            ('d', _) => (P::C('ᬤ', false), 1),
            ('t', _) => (P::C('ᬢ', false), 1),
            ('s', _) => (P::C('ᬲ', false), 1),
            ('w', _) => (P::C('ᬯ', false), 1),
            ('l', _) => (P::C('ᬮ', false), 1),
            ('m', _) => (P::C('ᬫ', false), 1),
            ('g', _) => (P::C('ᬕ', false), 1),
            ('b', _) => (P::C('ᬩ', false), 1),
            ('p', _) => (P::C('ᬧ', false), 1),
            ('j', _) => (P::C('ᬚ', false), 1),
            ('y', _) => (P::C('ᬬ', false), 1),
            ('f', _) => (P::C('ᬧ', true), 1),
            ('v', _) => (P::C('ᬯ', true), 1),
            ('z', _) => (P::C('ᬚ', true), 1),
            ('x', _) => {
                out.push(P::C('ᬓ', false));
                (P::C('ᬲ', false), 1)
            }
            ('a' | 'á' | 'à' | 'â' | 'ā', _) => (P::V(V::A), 1),
            ('i' | 'ī', _) => (P::V(V::I), 1),
            ('u' | 'ū', _) => (P::V(V::U), 1),
            ('o', _) => (P::V(V::O), 1),
            ('é' | 'è', _) => (P::V(V::Taling), 1),
            ('ê' | 'ë' | 'ě' | 'ĕ' | 'ə', _) => (P::V(V::Pepet), 1),
            ('e', _) => {
                e_no += 1;
                (P::V(V::E(e_no - 1)), 1)
            }
            ('-' | '\'' | '’' | '‘', _) => (P::Break, 1),
            _ => return None,
        };
        out.push(p);
        i += n;
    }
    out.iter().any(|p| !matches!(p, P::Break)).then_some(out)
}

fn render(ph: &[P], ch: Choice) -> String {
    let mut o = String::new();
    // Предыдущая фонема: гласная ли, и не закрыт ли слог конечным знаком.
    let mut open_vowel = false;
    let mut dead = false; // последней стоит согласная, ещё без гласной и adeg-adeg
    let mut start = true;
    let mut i = 0;
    while i < ph.len() {
        match ph[i] {
            P::Break => {
                if dead {
                    o.push(ADEG);
                }
                (dead, open_vowel, start) = (false, false, true);
            }
            P::C(c, foreign) => {
                let next = ph.get(i + 1).copied();
                let before_vowel = matches!(next, Some(P::V(_)));
                let coda = open_vowel && !before_vowel;
                let at_end = matches!(next, None | Some(P::Break));
                let coda_sign = match c {
                    'ᬗ' if at_end || !ch.nga_adeg => Some(CECEK),
                    'ᬭ' => Some(SURANG),
                    'ᬳ' => Some(BISAH),
                    _ => None,
                };
                if let Some(sign) = coda_sign.filter(|_| coda) {
                    o.push(sign);
                    (dead, open_vowel) = (false, false);
                } else {
                    let prev = o.chars().last();
                    if dead {
                        o.push(ADEG);
                    }
                    let letter = match (c, next, prev) {
                        ('ᬦ', Some(P::C('ᬘ' | 'ᬚ', _)), _) => 'ᬜ',
                        ('ᬦ', _, Some('ᬚ')) if dead => 'ᬜ',
                        ('ᬲ', _, Some('ᬓ')) if dead && ch.ks_sapa => 'ᬱ',
                        _ => c,
                    };
                    o.push(letter);
                    if foreign && ch.rerekan {
                        o.push(REREKAN);
                    }
                    (dead, open_vowel) = (true, false);
                }
                start = false;
            }
            P::V(v) => {
                let v = match v {
                    V::E(n) if ch.taling >> n & 1 == 1 => V::Taling,
                    V::E(_) => V::Pepet,
                    v => v,
                };
                let mut v = v;
                let mut diph = None;
                if v == V::A && ch.diphthong {
                    diph = match ph.get(i + 1) {
                        Some(P::V(V::I)) => Some(('\u{1B3F}', '\u{1B10}')),
                        Some(P::V(V::U)) => Some(('\u{1B41}', '\u{1B12}')),
                        _ => None,
                    };
                }
                if !dead {
                    let glide = match o.chars().last() {
                        _ if start => None,
                        Some('\u{1B36}' | '\u{1B3E}' | '\u{1B3F}' | '\u{1B07}' | '\u{1B0F}' | '\u{1B10}') => Some('ᬬ'),
                        Some('\u{1B38}' | '\u{1B40}' | '\u{1B41}' | '\u{1B09}' | '\u{1B11}' | '\u{1B12}') => Some('ᬯ'),
                        _ => None,
                    };
                    // Одинаковые гласные подряд разделяет ᬳ: Sooko → ᬲᭀᬳᭀᬓᭀ.
                    let same = matches!(
                        (o.chars().last(), v),
                        (Some('\u{1B36}'), V::I) | (Some('\u{1B38}'), V::U) | (Some('\u{1B40}'), V::O)
                    );
                    let own = match (diph, v) {
                        (Some((_, big)), _) => Some(big),
                        (_, V::A) => Some('\u{1B05}'),
                        (_, V::I) => Some('\u{1B07}'),
                        (_, V::U) => Some('\u{1B09}'),
                        (_, V::O) => Some('\u{1B11}'),
                        (_, V::Taling) => Some('\u{1B0F}'),
                        _ => None,
                    };
                    if let Some(own) = own.filter(|_| start && ch.independent) {
                        o.push(own);
                        if diph.is_some() {
                            i += 1;
                        }
                        (dead, open_vowel, start) = (false, true, false);
                        i += 1;
                        continue;
                    }
                    o.push(if same { HA } else { glide.unwrap_or(HA) });
                }
                if let Some((sign, _)) = diph {
                    o.push(sign);
                    i += 1;
                    (dead, open_vowel, start) = (false, true, false);
                    i += 1;
                    continue;
                }
                let last = o.chars().last();
                let clustered = o.chars().rev().nth(1) == Some(ADEG);
                if v == V::Pepet && last == Some('ᬭ') {
                    if !clustered {
                        o.pop();
                        o.push('\u{1B0B}');
                        v = V::A;
                    } else if ch.ra_repa_sign {
                        o.pop();
                        o.pop();
                        o.push('\u{1B3A}');
                        v = V::A;
                    }
                } else if v == V::Pepet && last == Some('ᬮ') && !clustered {
                    o.pop();
                    o.push('\u{1B0D}');
                    v = V::A;
                }
                match v {
                    V::A | V::E(_) => {}
                    V::I => o.push('\u{1B36}'),
                    V::U => o.push('\u{1B38}'),
                    V::O => o.push('\u{1B40}'),
                    V::Pepet => o.push(PEPET),
                    V::Taling => o.push('\u{1B3E}'),
                }
                (dead, open_vowel, start) = (false, true, false);
            }
        }
        i += 1;
    }
    if dead {
        o.push(ADEG);
    }
    compose(&o)
}

fn ambiguous_e(ph: &[P]) -> u32 {
    ph.iter().filter(|p| matches!(p, P::V(V::E(_)))).count().min(5) as u32
}

/// Имена и заимствования обычно начинают самостоятельной гласной, балийские слова через ᬳ.
/// Открытая `e` в конце слова обычно taling (`sane` → sané).
fn base_choice(latin: &str, ph: &[P]) -> Choice {
    let named = latin.chars().next().is_some_and(char::is_uppercase);
    let taling = match ph.last() {
        Some(P::V(V::E(n))) if *n < 5 => 1 << n,
        _ => 0,
    };
    Choice { independent: named, taling, ..DEFAULT }
}

/// Основной вариант. `None`, если в слове есть знак вне балийской латиницы.
pub fn to_aksara(latin: &str) -> Option<String> {
    to_aksara_with(latin, None)
}
/// `e`: биты неоднозначных `e`, которые читаются как taling, например из [`EModel`].
pub fn to_aksara_with(latin: &str, e: Option<u32>) -> Option<String> {
    let ph = parse(latin)?;
    let b = base_choice(latin, &ph);
    Some(render(&ph, Choice { taling: e.unwrap_or(b.taling), ..b }))
}

/// До четырёх разных вариантов, основной первым.
pub fn variants(latin: &str) -> Vec<String> {
    variants_with(latin, None)
}
pub fn variants_with(latin: &str, e: Option<u32>) -> Vec<String> {
    let Some(ph) = parse(latin) else { return vec![] };
    let b = base_choice(latin, &ph);
    let b = Choice { taling: e.unwrap_or(b.taling), ..b };
    let all = (1u32 << ambiguous_e(&ph)) - 1;
    let mut order = vec![b];
    order.extend([all, 0].into_iter().chain(1..all).filter(|t| *t != b.taling).map(|taling| Choice { taling, ..b }));
    order.dedup();
    order.truncate(3);
    order.push(Choice { ks_sapa: true, ..b });
    order.push(Choice { independent: !b.independent, ..b });
    order.push(Choice { nga_adeg: true, ..b });
    order.push(Choice { ra_repa_sign: false, ..b });
    order.push(Choice { rerekan: false, ..b });
    order.push(Choice { diphthong: false, ..b });
    let mut out: Vec<String> = Vec::new();
    for c in order {
        let s = render(&ph, c);
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out.truncate(4);
    out
}

/// Как читаются неоднозначные `e` в слове с известной аксарой: бит 1 это taling.
pub fn read_e(latin: &str, aksara: &str) -> Option<u32> {
    let ph = parse(latin)?;
    let want = aksara_key(aksara);
    (0..1u32 << ambiguous_e(&ph)).find(|&taling| {
        [true, false].iter().any(|&diphthong| aksara_key(&render(&ph, Choice { taling, diphthong, ..DEFAULT })) == want)
    })
}

/// Угадывает чтение `e` по соседним буквам. Учится на словах с известной аксарой.
#[derive(Default)]
pub struct EModel {
    /// Окружение → (taling, всего).
    seen: HashMap<u64, (u32, u32)>,
}

impl EModel {
    pub fn learn(&mut self, latin: &str, aksara: &str) {
        let key = latin_key(latin);
        // Диакритику снимаем: учимся ровно на том, что увидим при наборе.
        let Some(mask) = read_e(&key, aksara) else { return };
        for (n, at) in e_positions(&key).into_iter().take(5).enumerate() {
            for c in contexts(&key, at) {
                let s = self.seen.entry(c).or_default();
                s.0 += mask >> n & 1;
                s.1 += 1;
            }
        }
    }

    /// Биты taling для неоднозначных `e`. `None`, если учиться было не на чем.
    pub fn predict(&self, latin: &str) -> Option<u32> {
        if self.seen.is_empty() {
            return None;
        }
        let plain: String = latin.to_lowercase();
        // Буквы с диакритикой в окружении сводим к обычным, но считаем только обычные `e`.
        let key: Vec<char> = plain.chars().filter(|c| c.is_alphabetic()).collect();
        let folded = latin_key(&key.iter().collect::<String>());
        let mut mask = 0;
        let ambiguous = e_positions(&folded).into_iter().filter(|&p| key.get(p) == Some(&'e'));
        for (n, at) in ambiguous.take(5).enumerate() {
            // От общего окружения к частному: частное важнее, если встречалось достаточно раз.
            let p = contexts(&folded, at).iter().fold(0.3, |p, c| match self.seen.get(c) {
                Some(&(t, all)) => (t as f64 + 2.0 * p) / (all as f64 + 2.0),
                None => p,
            });
            mask |= ((p > 0.5) as u32) << n;
        }
        Some(mask)
    }
}

fn e_positions(key: &str) -> Vec<usize> {
    key.chars().enumerate().filter(|(_, c)| *c == 'e').map(|(i, _)| i).collect()
}

fn contexts(key: &str, at: usize) -> [u64; 7] {
    let k: Vec<char> = key.chars().collect();
    let g = |i: isize| usize::try_from(i).ok().and_then(|i| k.get(i)).copied().unwrap_or('#');
    let i = at as isize;
    let (l2, l1, r1, r2, r3) = (g(i - 2), g(i - 1), g(i + 1), g(i + 2), g(i + 3));
    let next_vowel = k[at + 1..].iter().copied().find(|c| "aiueo".contains(*c)).unwrap_or('#');
    // FNV-1a: строки ключей заняли бы в памяти в несколько раз больше.
    let hash = |tag: u64, around: &[char]| {
        around.iter().fold(0xcbf29ce484222325 ^ tag, |h: u64, c| (h ^ *c as u64).wrapping_mul(0x100000001b3))
    };
    [
        hash(1, &[r1]),
        hash(2, &[r1, next_vowel]),
        hash(3, &[l1, r1]),
        hash(4, &[r1, r2]),
        hash(5, &[l1, r1, r2]),
        hash(6, &[l2, l1, r1, r2]),
        hash(7, &[l2, l1, r1, r2, r3]),
    ]
}

/// Может ли `aksara` быть записью `latin` с точностью до исторических букв и долготы.
pub fn agrees(latin: &str, aksara: &str) -> bool {
    read_e(latin, aksara).is_some()
}

/// Бытовая латиница: ᭂ → `e`, ᬾ → `é`, начальная ᬳ не читается.
pub fn to_latin(aksara: &str) -> String {
    let s: Vec<char> = compose(aksara).chars().collect();
    let mut o = String::new();
    for (i, &c) in s.iter().enumerate() {
        let word_start = i == 0 || !is_word(s[i - 1]);
        let letter = match c {
            'ᬳ' if word_start => "",
            'ᬳ' => "h",
            'ᬦ' | 'ᬡ' => "n",
            'ᬜ' if s.get(i + 1) == Some(&ADEG) => "n",
            'ᬜ' => "ny",
            'ᬗ' => "ng",
            'ᬘ' | 'ᬙ' => "c",
            'ᬭ' => "r",
            'ᬓ' | 'ᬔ' | '\u{1B45}' | '\u{1B46}' => "k",
            'ᬤ' | 'ᬥ' | 'ᬟ' | 'ᬠ' => "d",
            'ᬢ' | 'ᬣ' | 'ᬝ' | 'ᬞ' | '\u{1B47}' => "t",
            'ᬲ' | 'ᬰ' | 'ᬱ' | '\u{1B4B}' => "s",
            'ᬯ' => "w",
            'ᬮ' => "l",
            'ᬫ' => "m",
            'ᬕ' | 'ᬖ' => "g",
            'ᬩ' | 'ᬪ' => "b",
            'ᬧ' | 'ᬨ' => "p",
            'ᬚ' | 'ᬛ' => "j",
            'ᬬ' => "y",
            '\u{1B48}' => "f",
            '\u{1B49}' => "v",
            '\u{1B4A}' => "z",
            '\u{1B4C}' => "jny",
            _ => "\0",
        };
        if letter != "\0" {
            o.push_str(letter);
            let next = s.get(i + 1).copied().unwrap_or(' ');
            let next = if next == REREKAN { s.get(i + 2).copied().unwrap_or(' ') } else { next };
            if !is_vowel_sign(next) && next != ADEG {
                o.push('a');
            }
            continue;
        }
        let sound = match c {
            '\u{1B05}' | '\u{1B06}' | TEDUNG => "a",
            '\u{1B07}' | '\u{1B08}' | '\u{1B36}' | '\u{1B37}' => "i",
            '\u{1B09}' | '\u{1B0A}' | '\u{1B38}' | '\u{1B39}' => "u",
            '\u{1B0F}' | '\u{1B3E}' => "é",
            '\u{1B10}' | '\u{1B3F}' => "ai",
            '\u{1B11}' | '\u{1B40}' => "o",
            '\u{1B12}' | '\u{1B41}' => "au",
            '\u{1B0B}' | '\u{1B0C}' | '\u{1B3A}' | '\u{1B3B}' => "re",
            '\u{1B0D}' | '\u{1B0E}' | '\u{1B3C}' | '\u{1B3D}' => "le",
            PEPET | '\u{1B43}' => "e",
            CECEK | '\u{1B01}' => "ng",
            '\u{1B00}' => "m",
            SURANG => "r",
            BISAH => "h",
            ADEG | REREKAN | ZWNJ | '\u{200B}' => "",
            other => {
                o.push(other);
                ""
            }
        };
        o.push_str(sound);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_words() {
        for (l, a) in [
            ("bali", "\u{1B29}\u{1B2E}\u{1B36}"),
            ("basa", "\u{1B29}\u{1B32}"),
            ("sané", "\u{1B32}\u{1B26}\u{1B3E}"),
            ("bé", "\u{1B29}\u{1B3E}"),
            ("inggih", "\u{1B33}\u{1B36}\u{1B02}\u{1B15}\u{1B36}\u{1B04}"),
            ("panca", "\u{1B27}\u{1B1C}\u{1B44}\u{1B18}"),
            ("surya", "\u{1B32}\u{1B38}\u{1B03}\u{1B2C}"),
            ("kerta", "\u{1B13}\u{1B42}\u{1B03}\u{1B22}"),
            ("becik", "\u{1B29}\u{1B42}\u{1B18}\u{1B36}\u{1B13}\u{1B44}"),
            ("dua", "\u{1B24}\u{1B38}\u{1B2F}"),
            ("siap", "\u{1B32}\u{1B36}\u{1B2C}\u{1B27}\u{1B44}"),
            ("rejeki", "\u{1B0B}\u{1B1A}\u{1B42}\u{1B13}\u{1B36}"),
            ("kauh", "\u{1B13}\u{1B41}\u{1B04}"),
            ("Indonésia", "\u{1B07}\u{1B26}\u{1B44}\u{1B24}\u{1B40}\u{1B26}\u{1B3E}\u{1B32}\u{1B36}\u{1B2C}"),
            ("antuk", "\u{1B33}\u{1B26}\u{1B44}\u{1B22}\u{1B38}\u{1B13}\u{1B44}"),
            ("krama", "\u{1B13}\u{1B44}\u{1B2D}\u{1B2B}"),
            ("céng-céng", "\u{1B18}\u{1B3E}\u{1B02}\u{1B18}\u{1B3E}\u{1B02}"),
            ("Sooko", "\u{1B32}\u{1B40}\u{1B33}\u{1B40}\u{1B13}\u{1B40}"),
            ("foto", "\u{1B27}\u{1B34}\u{1B40}\u{1B22}\u{1B40}"),
        ] {
            assert_eq!(to_aksara(l).unwrap(), a, "{l}: {}", to_aksara(l).unwrap());
        }
    }

    #[test]
    fn offers_both_readings_of_e() {
        let v = variants("sane");
        assert_eq!(v[0], "\u{1B32}\u{1B26}\u{1B3E}");
        assert!(v.contains(&"\u{1B32}\u{1B26}\u{1B42}".to_string()));
        assert!(variants("aksara").contains(&"\u{1B33}\u{1B13}\u{1B44}\u{1B31}\u{1B2D}".to_string()));
        assert!(variants("dua kata").is_empty());
    }

    #[test]
    fn rejects_foreign_script_and_empty() {
        assert_eq!(to_aksara("日本"), None);
        assert_eq!(to_aksara(""), None);
        assert_eq!(to_aksara("-"), None);
    }

    #[test]
    fn keys_ignore_case_accent_and_apostrophe() {
        assert_eq!(latin_key("Sané"), "sane");
        assert_eq!(latin_key("sane\u{301}"), "sane");
        assert_eq!(latin_key("cening-cening"), "ceningcening");
        assert_eq!(latin_key("Jum’at"), "jumat");
    }

    #[test]
    fn agreement_allows_historic_letters_but_not_errors() {
        assert!(agrees("aksara", "ᬅᬓ᭄ᬱᬭ"));
        assert!(agrees("bangli", "ᬩᬗ᭄ᬮᬶ"));
        // Частая ошибка Википедии: лишняя ᬭ в «nj».
        assert!(!agrees("banjaran", "ᬩᬜ᭄ᬚ᭄ᬭᬭᬦ᭄"));
    }

    #[test]
    fn reads_back() {
        for w in ["bali", "basa", "sané", "becik", "surya", "krama", "panca", "kauh", "antuk", "rejeki"] {
            assert_eq!(to_latin(&to_aksara(w).unwrap()), w);
        }
    }
}
