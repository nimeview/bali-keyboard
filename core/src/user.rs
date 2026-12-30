//! Слова пользователя: что он вводит, как часто и какое написание выбрал. Живут только на устройстве.
use crate::{
    script::{aksara_key, compose, is_balinese},
    translit::latin_key,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Word {
    /// Чтение латиницей.
    pub latin: String,
    /// Что вставлять. Латиница, если пользователь оставил слово латинским.
    pub text: String,
    pub count: u32,
    /// Пользователь выбрал это написание сам.
    pub chosen: bool,
    key: String,
    aksara_key: String,
}

impl Word {
    fn new(latin: &str, text: &str) -> Option<Self> {
        let text = compose(text.trim());
        let latin = latin.trim();
        let key = latin_key(latin);
        let bad = |s: &str| s.contains(['\t', '\n']);
        if key.is_empty() || text.is_empty() || bad(latin) || bad(&text) {
            return None;
        }
        let aksara_key = if text.chars().any(is_balinese) { aksara_key(&text) } else { String::new() };
        Some(Self { latin: latin.into(), text, count: 0, chosen: false, key, aksara_key })
    }

    /// Одного раза мало: так в словарь попадали бы опечатки.
    pub fn trusted(&self) -> bool {
        self.chosen || self.count >= 2
    }
    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn aksara_key(&self) -> &str {
        &self.aksara_key
    }
    /// Прибавка к оценке: своё частое слово обгоняет частое в словаре.
    pub fn bonus(&self) -> f32 {
        3.0 * (1.0 + self.count as f32).ln()
    }
}

/// Больше не храним: перебор должен оставаться незаметным, а расширению iPhone дают мало памяти.
const LIMIT: usize = 2000;

/// Давние слова первыми, недавние последними.
#[derive(Default)]
pub struct UserWords(Vec<Word>);

impl UserWords {
    /// Слово введено ещё раз.
    pub fn note(&mut self, latin: &str, text: &str, chosen: bool) {
        self.merge(latin, text, chosen, |n| n.saturating_add(1));
    }

    fn merge(&mut self, latin: &str, text: &str, chosen: bool, count: impl Fn(u32) -> u32) {
        let Some(mut word) = Word::new(latin, text) else { return };
        if let Some(i) = self.0.iter().position(|w| w.key == word.key && w.text == word.text) {
            word = self.0.remove(i);
        }
        word.count = count(word.count);
        if chosen {
            self.0.iter_mut().filter(|w| w.key == word.key).for_each(|w| w.chosen = false);
            word.chosen = true;
        }
        self.0.push(word);
        if self.0.len() > LIMIT {
            let (i, _) = self.0.iter().enumerate().min_by_key(|(_, w)| (w.chosen, w.count)).unwrap();
            self.0.remove(i);
        }
    }

    /// Последний ввод отменён.
    pub fn take_back(&mut self, text: &str) {
        if let Some(i) = self.0.iter().rposition(|w| w.text == text) {
            self.0[i].count = self.0[i].count.saturating_sub(1);
            if self.0[i].count == 0 {
                self.0.remove(i);
            }
        }
    }

    pub fn has(&self, text: &str) -> bool {
        self.0.iter().any(|w| w.text == text)
    }
    pub fn remove(&mut self, text: &str) {
        self.0.retain(|w| w.text != text);
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Слова, которым уже можно верить, недавние первыми.
    pub fn trusted(&self) -> impl Iterator<Item = &Word> {
        self.0.iter().rev().filter(|w| w.trusted())
    }

    /// Строки `чтение, написание, число, выбрано` через табуляцию.
    pub fn export(&self) -> String {
        self.0.iter().map(|w| format!("{}\t{}\t{}\t{}\n", w.latin, w.text, w.count, w.chosen as u8)).collect()
    }

    /// Дополняет список. Прежний формат из двух столбцов хранил только выбранные написания.
    pub fn import(&mut self, tsv: &str) {
        for line in tsv.lines() {
            let mut f = line.split('\t');
            let (Some(latin), Some(text)) = (f.next(), f.next()) else { continue };
            let count = f.next().and_then(|n| n.parse().ok()).unwrap_or(1).max(1);
            self.merge(latin, text, f.next().is_none_or(|c| c == "1"), |n| n.max(count));
        }
    }
}

/// Слова отличаются одной правкой: замена, вставка, пропуск или перестановка соседних букв.
pub fn one_edit(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a == b || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = |i: usize, j: usize| a[(start + i).min(a.len())..] == b[(start + j).min(b.len())..];
    end(1, 1) || end(1, 0) || end(0, 1) || {
        end(2, 2) && a.len() >= start + 2 && b.len() >= start + 2 && a[start] == b[start + 1] && a[start + 1] == b[start]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_trusted_after_two_uses_or_one_choice() {
        let mut u = UserWords::default();
        u.note("kupu", "ᬓᬸᬧᬸ", false);
        assert_eq!(u.trusted().count(), 0);
        u.note("kupu", "ᬓᬸᬧᬸ", false);
        u.note("nyoman", "ᬜᭀᬫᬦ᭄", true);
        assert_eq!(u.trusted().map(|w| w.latin.as_str()).collect::<Vec<_>>(), ["nyoman", "kupu"]);
        u.take_back("ᬓᬸᬧᬸ");
        assert_eq!(u.trusted().count(), 1);
        u.remove("ᬜᭀᬫᬦ᭄");
        assert_eq!(u.trusted().count(), 0);
    }

    #[test]
    fn only_one_spelling_of_a_word_is_chosen() {
        let mut u = UserWords::default();
        u.note("suba", "ᬰᬸᬪ", true);
        u.note("suba", "ᬲᬸᬩ", true);
        assert_eq!(u.0.iter().filter(|w| w.chosen).map(|w| w.text.as_str()).collect::<Vec<_>>(), ["ᬲᬸᬩ"]);
    }

    #[test]
    fn saves_and_reads_both_formats() {
        let mut u = UserWords::default();
        u.note("sané", "ᬲᬦᬾ", false);
        u.note("google", "google", true);
        assert_eq!(u.export(), "sané\tᬲᬦᬾ\t1\t0\ngoogle\tgoogle\t1\t1\n");
        let mut v = UserWords::default();
        v.import(&u.export());
        v.import(&u.export());
        assert_eq!(v.export(), u.export());
        v.import("suba\tᬲᬸᬩ\n\nbroken\n\t\t\n");
        assert_eq!(v.0.last().map(|w| (w.text.as_str(), w.chosen)), Some(("ᬲᬸᬩ", true)));
        assert_eq!(v.0.len(), 3);
    }

    #[test]
    fn rare_words_make_room_first() {
        let mut u = UserWords::default();
        u.note("a", "a", true);
        u.note("b", "b", false);
        for i in 0..LIMIT {
            let w: String = i.to_string().chars().map(|c| (c as u8 - b'0' + b'c') as char).collect();
            u.note(&w, &w, false);
            u.note(&w, &w, false);
        }
        assert_eq!(u.0.len(), LIMIT);
        assert!(u.0.iter().any(|w| w.text == "a") && !u.0.iter().any(|w| w.text == "b"));
    }

    #[test]
    fn one_edit_away() {
        for w in ["nyomen", "nyman", "nyooman", "ynoman", "nyomam", "nyomanx", "yoman", "nyoma"] {
            assert!(one_edit("nyoman", w), "{w}");
        }
        for w in ["nyoman", "nyo", "namoyn", "ynomen", "", "nyomanxx"] {
            assert!(!one_edit("nyoman", w), "{w}");
        }
    }
}
