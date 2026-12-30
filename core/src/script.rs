//! Свойства знаков блока Balinese (U+1B00–U+1B7F).

pub const ADEG: char = '\u{1B44}';
pub const REREKAN: char = '\u{1B34}';
pub const TEDUNG: char = '\u{1B35}';
pub const CECEK: char = '\u{1B02}';
pub const SURANG: char = '\u{1B03}';
pub const BISAH: char = '\u{1B04}';
pub const PEPET: char = '\u{1B42}';
pub const HA: char = '\u{1B33}';
pub const ZWNJ: char = '\u{200C}';

pub fn is_balinese(c: char) -> bool {
    ('\u{1B00}'..='\u{1B7F}').contains(&c)
}
pub fn is_consonant(c: char) -> bool {
    matches!(c, '\u{1B13}'..='\u{1B33}' | '\u{1B45}'..='\u{1B4C}')
}
/// Самостоятельные гласные, включая ra repa и la lenga.
pub fn is_independent(c: char) -> bool {
    matches!(c, '\u{1B05}'..='\u{1B12}')
}
pub fn is_vowel_sign(c: char) -> bool {
    matches!(c, '\u{1B35}'..='\u{1B43}')
}
/// Конечные знаки: ulu ricem, ulu candra, cecek, surang, bisah.
pub fn is_final(c: char) -> bool {
    matches!(c, '\u{1B00}'..='\u{1B04}')
}
pub fn is_mark(c: char) -> bool {
    is_vowel_sign(c) || is_final(c) || c == ADEG || c == REREKAN
}
/// Знак, который может быть частью слова (не цифра и не пунктуация).
pub fn is_word(c: char) -> bool {
    is_consonant(c) || is_independent(c) || is_mark(c) || c == ZWNJ
}

/// Каноническая пара «основа + tedung».
fn with_tedung(c: char) -> Option<char> {
    Some(match c {
        '\u{1B05}' => '\u{1B06}',
        '\u{1B07}' => '\u{1B08}',
        '\u{1B09}' => '\u{1B0A}',
        '\u{1B0B}' => '\u{1B0C}',
        '\u{1B0D}' => '\u{1B0E}',
        '\u{1B11}' => '\u{1B12}',
        '\u{1B3A}' => '\u{1B3B}',
        '\u{1B3C}' => '\u{1B3D}',
        '\u{1B3E}' => '\u{1B40}',
        '\u{1B3F}' => '\u{1B41}',
        '\u{1B42}' => '\u{1B43}',
        _ => return None,
    })
}

/// NFC для балийского блока: сборка с tedung и порядок rerekan перед adeg-adeg.
pub fn compose(s: &str) -> String {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars() {
        match (c, out.last().copied()) {
            (TEDUNG, Some(p)) if with_tedung(p).is_some() => {
                *out.last_mut().unwrap() = with_tedung(p).unwrap();
            }
            (REREKAN, Some(ADEG)) => {
                out.pop();
                out.extend([REREKAN, ADEG]);
            }
            _ => out.push(c),
        }
    }
    out.into_iter().collect()
}

/// Ключ сравнения: сводит исторические буквы, долготу и равнозначные записи.
/// Годится и для неполного слова: ключ начала остаётся началом ключа.
pub fn aksara_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let src: Vec<char> = compose(s).chars().collect();
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        let dead = src.get(i + 1) == Some(&ADEG);
        match c {
            '\u{1B17}' if dead => {
                out.push(CECEK);
                i += 1;
            }
            '\u{1B2D}' if dead && src.get(i + 2).is_some() => {
                out.push(SURANG);
                i += 1;
            }
            '\u{1B33}' if dead => {
                out.push(BISAH);
                i += 1;
            }
            '\u{1B05}' | '\u{1B06}' => out.push(HA),
            '\u{1B07}' | '\u{1B08}' => out.push_str("\u{1B33}\u{1B36}"),
            '\u{1B09}' | '\u{1B0A}' => out.push_str("\u{1B33}\u{1B38}"),
            '\u{1B0B}' | '\u{1B0C}' => out.push_str("\u{1B2D}\u{1B42}"),
            '\u{1B0D}' | '\u{1B0E}' => out.push_str("\u{1B2E}\u{1B42}"),
            '\u{1B0F}' => out.push_str("\u{1B33}\u{1B3E}"),
            '\u{1B10}' => out.push_str("\u{1B33}\u{1B33}\u{1B36}"),
            '\u{1B11}' => out.push_str("\u{1B33}\u{1B40}"),
            '\u{1B12}' => out.push_str("\u{1B33}\u{1B33}\u{1B38}"),
            '\u{1B14}' | '\u{1B45}' | '\u{1B46}' => out.push('\u{1B13}'),
            '\u{1B16}' => out.push('\u{1B15}'),
            '\u{1B19}' => out.push('\u{1B18}'),
            '\u{1B1B}' => out.push('\u{1B1A}'),
            '\u{1B4C}' => out.push_str("\u{1B1A}\u{1B44}\u{1B1C}"),
            '\u{1B1D}' | '\u{1B1E}' | '\u{1B23}' | '\u{1B47}' => out.push('\u{1B22}'),
            '\u{1B1F}' | '\u{1B20}' | '\u{1B25}' => out.push('\u{1B24}'),
            '\u{1B21}' => out.push('\u{1B26}'),
            '\u{1B28}' | '\u{1B48}' => out.push('\u{1B27}'),
            '\u{1B2A}' => out.push('\u{1B29}'),
            '\u{1B30}' | '\u{1B31}' | '\u{1B4B}' => out.push('\u{1B32}'),
            '\u{1B49}' => out.push('\u{1B2F}'),
            '\u{1B4A}' => out.push('\u{1B1A}'),
            '\u{1B37}' => out.push('\u{1B36}'),
            '\u{1B39}' => out.push('\u{1B38}'),
            '\u{1B3A}' | '\u{1B3B}' => out.push_str("\u{1B44}\u{1B2D}\u{1B42}"),
            '\u{1B3C}' | '\u{1B3D}' => out.push_str("\u{1B44}\u{1B2E}\u{1B42}"),
            '\u{1B3F}' => out.push_str("\u{1B33}\u{1B36}"),
            '\u{1B41}' => out.push_str("\u{1B33}\u{1B38}"),
            '\u{1B43}' => out.push(PEPET),
            '\u{1B01}' => out.push(CECEK),
            REREKAN | TEDUNG | ZWNJ | '\u{200B}' => {}
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_to_nfc() {
        assert_eq!(compose("\u{1B13}\u{1B3E}\u{1B35}"), "\u{1B13}\u{1B40}");
        assert_eq!(compose("\u{1B05}\u{1B35}"), "\u{1B06}");
        assert_eq!(compose("\u{1B27}\u{1B44}\u{1B34}"), "\u{1B27}\u{1B34}\u{1B44}");
    }

    #[test]
    fn key_folds_historic_spelling() {
        // ᬅᬓ᭄ᬱᬭ и ᬳᬓ᭄ᬲᬭ, ᬩᬗ᭄ᬮᬶ и ᬩᬂᬮᬶ, ᬧᬺ и ᬧ᭄ᬭᭂ
        assert_eq!(aksara_key("ᬅᬓ᭄ᬱᬭ"), aksara_key("ᬳᬓ᭄ᬲᬭ"));
        assert_eq!(aksara_key("ᬩᬗ᭄ᬮᬶ"), aksara_key("ᬩᬂᬮᬶ"));
        assert_eq!(aksara_key("\u{1B27}\u{1B3A}"), aksara_key("\u{1B27}\u{1B44}\u{1B2D}\u{1B42}"));
    }
}
