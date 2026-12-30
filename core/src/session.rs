//! Состояние ввода. Оболочка сообщает событие и текст перед курсором, ядро возвращает действия.
use crate::{
    lexicon::{Entry, Lexicon, Status},
    script::*,
    translit::{latin_key, to_latin, variants_with},
    user::{UserWords, Word, one_edit},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    /// Латиница превращается в аксару.
    #[default]
    Latin,
    /// Клавиши сразу вводят балийские знаки.
    Aksara,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Options {
    /// В режиме `Latin` оставлять латиницу, а подсказывать латинские слова.
    pub keep_latin: bool,
    /// Пробел вставляет и написания, построенные по правилам. Backspace сразу после вставки
    /// возвращает латиницу.
    pub accept_generated: bool,
    /// Пробел исправляет вероятные опечатки.
    pub autocorrect: bool,
    /// Запоминать слова пользователя и выбранные написания.
    pub learn: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { keep_latin: false, accept_generated: true, autocorrect: true, learn: true }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Заменить черновик. Пустая строка убирает его.
    Compose(String),
    /// Вставить текст; черновик, если он был, уже убран.
    Commit(String),
    /// Удалить столько code points перед курсором.
    Delete(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Exact,
    /// Похожее известное слово.
    Correction,
    Rule,
    Completion,
    Literal,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    pub text: String,
    /// Чтение латиницей.
    pub reading: String,
    pub kind: Kind,
    pub attested: bool,
    /// Слово из списка пользователя: его можно забыть.
    pub mine: bool,
}

/// Последняя замена: что вставили и что вернуть по Backspace.
struct Undo {
    committed: String,
    original: String,
    /// Что при этом записали в слова пользователя.
    noted: Option<String>,
}

#[derive(Default)]
pub struct Session {
    lex: Lexicon,
    mode: Mode,
    options: Options,
    draft: String,
    /// Пользователь отменил замену: пробел оставит черновик как есть.
    keep_draft: bool,
    undo: Option<Undo>,
    user: UserWords,
    /// Слово аксарой, исправление которого пользователь отменил.
    kept: String,
}

/// Сколько слов показывать, не считая исходной латиницы.
const SHOWN: usize = 8;
/// Длиннее бывает только текст без пробелов, а не слово.
const LONGEST: usize = 32;

/// Порог автоисправления. Подобран на отложенных предложениях: `core/tests/typing.rs`.
const SURE: f32 = 8.5;

fn is_latin_word(c: char) -> bool {
    (c.is_alphabetic() && !is_balinese(c)) || matches!(c, '-' | '\'' | '’' | '\u{300}'..='\u{36F}')
}

impl Session {
    pub fn new(lex: Lexicon) -> Self {
        Self { lex, ..Self::default() }
    }

    /// Смена режима завершает черновик так же, как пробел, но без пробела.
    pub fn set_mode(&mut self, mode: Mode, before: &str) -> Vec<Action> {
        let out = self.finish_auto("", before).0;
        self.mode = mode;
        self.undo = None;
        out
    }
    pub fn set_options(&mut self, options: Options) {
        self.options = options;
    }
    /// Курсор переставили или текст изменился снаружи.
    pub fn moved(&mut self, before: &str) -> Vec<Action> {
        let out = self.finish_auto("", before).0;
        self.undo = None;
        out
    }
    /// Новое поле ввода: черновик забывается, и слово не считается введённым.
    pub fn reset(&mut self) {
        self.draft.clear();
        self.keep_draft = false;
        self.undo = None;
        self.kept.clear();
    }
    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn input(&mut self, text: &str, before: &str) -> Vec<Action> {
        if text.is_empty() {
            return vec![];
        }
        if self.mode == Mode::Aksara {
            let mut chars = text.chars();
            if let (Some(c), None) = (chars.next(), chars.next())
                && is_mark(c)
            {
                self.undo = None;
                return place_mark(before, c);
            }
            if text.chars().any(is_word) {
                self.undo = None;
                return vec![Action::Commit(text.into())];
            }
            return self.finish_aksara(text, before);
        }
        if text.chars().all(is_latin_word) && !(self.draft.is_empty() && text.chars().all(|c| !c.is_alphabetic())) {
            self.undo = None;
            self.keep_draft = false;
            self.draft.push_str(text);
            return vec![Action::Compose(self.draft.clone())];
        }
        let (mut out, done) = self.finish_auto("", before);
        let prev = done.chars().last().or_else(|| before.chars().last());
        let aksara = prev.is_some_and(is_balinese) && !self.options.keep_latin;
        out.push(Action::Commit(match (text, aksara) {
            (",", true) => "᭞".into(),
            (".", true) => "᭟".into(),
            (":", true) => "᭝".into(),
            _ => text.into(),
        }));
        self.undo = None;
        out
    }

    /// Завершает черновик так, как это делает пробел. Возвращает действия и вставленный текст.
    fn finish_auto(&mut self, tail: &str, before: &str) -> (Vec<Action>, String) {
        if self.draft.is_empty() {
            return (if tail.is_empty() { vec![] } else { vec![Action::Commit(tail.into())] }, String::new());
        }
        let literal = self.draft.clone();
        let auto = !self.keep_draft && !self.options.keep_latin;
        let chosen = self
            .candidates(before)
            .into_iter()
            .next()
            .filter(|c| auto && c.kind != Kind::Completion && (c.attested || self.options.accept_generated));
        // Настоял на латинице: незнакомое слово запоминаем таким, у знакомого это разовый случай.
        let insisted = self.keep_draft && !self.known(&literal);
        self.draft.clear();
        self.keep_draft = false;
        let (reading, text) = chosen.map_or_else(|| (literal.clone(), literal.clone()), |c| (c.reading, c.text));
        let noted = (auto || insisted).then(|| self.note(&reading, &text, insisted)).flatten();
        let committed = format!("{text}{tail}");
        self.undo = (text != literal).then(|| Undo { committed: committed.clone(), original: literal, noted });
        (vec![Action::Compose(String::new()), Action::Commit(committed)], text)
    }

    /// Завершает слово, набранное аксарой, и запоминает его. Явную опечатку исправляет только пробел:
    /// после него Backspace возвращает набранное.
    fn finish_aksara(&mut self, tail: &str, before: &str) -> Vec<Action> {
        self.undo = None;
        let word = last_word(before);
        if word.is_empty() {
            return vec![Action::Commit(tail.into())];
        }
        let prev = self.previous(&before[..before.len() - word.len()]);
        let fix = if tail == " " { self.fixes(word, prev.as_deref()).1 } else { None };
        if let Some(c) = fix {
            let noted = self.note(&c.reading, &c.text, false);
            let committed = format!("{}{tail}", c.text);
            self.undo = Some(Undo { committed: committed.clone(), original: word.into(), noted });
            return vec![Action::Delete(word.chars().count()), Action::Commit(committed)];
        }
        self.note_aksara(word, false);
        vec![Action::Commit(tail.into())]
    }

    fn note_aksara(&mut self, word: &str, chosen: bool) {
        if (2..=LONGEST).contains(&word.chars().count()) && !word.starts_with(is_mark) {
            let known = self.lex.same_aksara(word).into_iter().find(|e| e.aksara == word);
            let reading = known.map_or_else(|| to_latin(word), |e| e.latin.into());
            self.note(&reading, word, chosen);
        }
    }

    /// Запоминает слово. Однобуквенные не нужны: их быстрее набрать.
    fn note(&mut self, reading: &str, text: &str, chosen: bool) -> Option<String> {
        if !self.options.learn || self.options.keep_latin || latin_key(reading).len() < 2 {
            return None;
        }
        self.user.note(reading, text, chosen);
        Some(text.into())
    }

    /// Слова пользователя, которым можно верить.
    fn own(&self) -> impl Iterator<Item = &Word> {
        self.user.trusted()
    }

    /// Слово есть в словаре или у пользователя.
    fn known(&self, latin: &str) -> bool {
        let key = latin_key(latin);
        !self.lex.exact(latin).is_empty() || self.own().any(|w| w.key() == key)
    }

    pub fn space(&mut self, before: &str) -> Vec<Action> {
        if self.mode == Mode::Aksara {
            return self.finish_aksara(" ", before);
        }
        if self.draft.is_empty() {
            self.undo = None;
        }
        self.finish_auto(" ", before).0
    }

    pub fn enter(&mut self, before: &str) -> Vec<Action> {
        if self.mode == Mode::Aksara {
            return self.finish_aksara("\n", before);
        }
        let (mut out, _) = self.finish_auto("", before);
        out.push(Action::Commit("\n".into()));
        self.undo = None;
        out
    }

    pub fn backspace(&mut self, before: &str) -> Vec<Action> {
        if self.draft.pop().is_some() {
            self.keep_draft = false;
            return vec![Action::Compose(self.draft.clone())];
        }
        if let Some(u) = self.undo.take()
            && before.ends_with(&u.committed)
        {
            let del = Action::Delete(u.committed.chars().count());
            if let Some(text) = &u.noted {
                self.user.take_back(text);
            }
            if self.mode == Mode::Aksara {
                self.kept = u.original.clone();
                return vec![del, Action::Commit(u.original)];
            }
            self.draft = u.original;
            self.keep_draft = true;
            return vec![del, Action::Compose(self.draft.clone())];
        }
        let mut back = before.chars().rev();
        match (back.next(), back.next()) {
            (None, _) => vec![],
            // Подписная согласная удаляется вместе со своим adeg-adeg.
            (Some(c), Some(ADEG)) if is_consonant(c) || is_independent(c) => vec![Action::Delete(2)],
            _ => vec![Action::Delete(1)],
        }
    }

    pub fn pick(&mut self, i: usize, before: &str) -> Vec<Action> {
        let Some(c) = self.candidates(before).into_iter().nth(i) else { return vec![] };
        let committed = format!("{} ", c.text);
        // Выбор написания, а не слова: дальше пробел вставляет его сразу.
        let choice = self.mode == Mode::Latin
            && match c.kind {
                Kind::Exact | Kind::Rule => true,
                Kind::Literal => !self.known(&self.draft),
                Kind::Correction | Kind::Completion => false,
            };
        let noted = (choice || c.kind != Kind::Literal).then(|| self.note(&c.reading, &c.text, choice)).flatten();
        let (original, first) = match self.mode {
            Mode::Latin => (std::mem::take(&mut self.draft), Action::Compose(String::new())),
            Mode::Aksara => {
                let word = last_word(before);
                (word.into(), Action::Delete(word.chars().count()))
            }
        };
        self.keep_draft = false;
        self.undo = (c.text != original).then(|| Undo { committed: committed.clone(), original, noted });
        vec![first, Action::Commit(committed)]
    }

    /// Ключ слова, которое стоит перед текущим. Пунктуация обрывает контекст.
    fn previous(&self, before: &str) -> Option<String> {
        let before = before.strip_suffix(' ')?;
        let word = last_word(before);
        if !word.is_empty() {
            return self.lex.key_of_aksara(word);
        }
        let start = before.char_indices().rev().take_while(|(_, c)| is_latin_word(*c)).last().map(|(i, _)| i)?;
        Some(latin_key(&before[start..]))
    }

    /// Похожие слова для незнакомого слова и то из них, которому можно довериться без вопроса.
    fn fixes(&self, word: &str, prev: Option<&str>) -> (Vec<Candidate>, Option<Candidate>) {
        let aksara = self.mode == Mode::Aksara;
        let key = if aksara { aksara_key(word) } else { latin_key(word) };
        let own = |w: &Word| if aksara { w.aksara_key() == key } else { w.key() == key };
        if self.own().any(own) || aksara && (word == self.kept || !self.lex.same_aksara(word).is_empty()) {
            return (vec![], None);
        }
        let found = if aksara { self.lex.similar_aksara(word, prev) } else { self.lex.similar(word, prev) };
        let mine: Vec<&Word> = self
            .own()
            .filter(|w| key.chars().count() >= 4 && one_edit(&key, if aksara { w.aksara_key() } else { w.key() }))
            .collect();
        let found = self.rank(found, &mine, prev, Kind::Correction);
        let clear = found.get(1).is_none_or(|second| found[0].1 - second.1 >= 1.5);
        // Набранную аксару меняем сами только на написание из источника, а не на построенное по правилам.
        let sure = found.first().filter(|(c, score)| self.options.autocorrect && *score >= SURE && clear && (!aksara || c.attested));
        let sure = sure.map(|(c, _)| c.clone());
        (found.into_iter().take(2).map(|x| x.0).collect(), sure)
    }

    /// Словарные слова вместе со словами пользователя, лучшие первыми.
    fn rank(&self, found: Vec<(Entry, f32)>, mine: &[&Word], prev: Option<&str>, kind: Kind) -> Vec<(Candidate, f32)> {
        let mut out: Vec<(Candidate, f32)> = Vec::with_capacity(found.len() + mine.len());
        for (e, score) in found {
            let own = mine.iter().find(|w| w.text == e.aksara);
            out.push((candidate(e, kind, own.is_some()), score + own.map_or(0.0, |w| w.bonus())));
        }
        for w in mine {
            if out.iter().any(|(c, _)| c.text == w.text) {
                continue;
            }
            let entry = self.lex.find(w.key(), &w.text);
            let freq = entry.map_or(1, |e| e.freq);
            let attested = w.chosen || entry.is_some_and(|e| e.status == Status::Attested);
            let mine = self.user.has(&w.text);
            let c = Candidate { text: w.text.clone(), reading: w.latin.clone(), kind, attested, mine };
            // Опечатка в своём частом слове вероятнее, чем в чужом.
            let close = if kind == Kind::Correction { 2.0 } else { 0.0 };
            out.push((c, (1.0 + freq as f32).ln() + self.lex.boost(prev, w.key()) + w.bonus() + close));
        }
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// Следующее слово: обычное продолжение, а дальше просто частые слова.
    fn next_words(&self, prev: Option<&str>) -> Vec<Candidate> {
        let mine: Vec<&Word> = self.own().collect();
        let usual = prev.map(|p| self.lex.following(p)).unwrap_or_default();
        let used: Vec<&Word> = mine.iter().copied().filter(|w| usual.iter().any(|(e, _)| e.aksara == w.text)).collect();
        let mut out = self.rank(usual, &used, prev, Kind::Completion);
        out.truncate(SHOWN);
        let common = self.lex.common().map(|e| (e, (1.0 + e.freq as f32).ln())).collect();
        out.extend(self.rank(common, &mine, None, Kind::Completion));
        out.into_iter().map(|x| x.0).filter(|c| prev.is_none_or(|p| latin_key(&c.reading) != p)).collect()
    }

    pub fn candidates(&self, before: &str) -> Vec<Candidate> {
        let mut out: Vec<Candidate> = Vec::new();
        let mut push = |c: Candidate| {
            if !out.iter().any(|o| o.text == c.text) {
                out.push(c);
            }
        };
        let aksara = self.mode == Mode::Aksara;
        let latin_out = !aksara && self.options.keep_latin;
        let d = &self.draft;
        let word = if aksara { last_word(before) } else { d };
        let prev = self.previous(&before[..before.len() - if aksara { word.len() } else { 0 }]);
        let prev = prev.as_deref();
        if word.is_empty() {
            // Сразу после слова без пробела предлагать нечего: новое слово прилипло бы к нему.
            if before.is_empty() || before.ends_with(char::is_whitespace) {
                for c in self.next_words(prev) {
                    push(if latin_out { Candidate { text: c.reading.clone(), attested: true, mine: false, ..c } } else { c });
                }
                out.truncate(SHOWN);
            }
            return out;
        }
        if aksara {
            let key = aksara_key(word);
            let (similar, sure) = self.fixes(word, prev);
            sure.into_iter().for_each(&mut push);
            let same = self.lex.same_aksara(word);
            if !same.iter().any(|e| e.aksara == word) && !self.own().any(|w| w.text == word) {
                // То же слово с другими историческими буквами.
                same.into_iter().filter(|e| e.freq > 0).for_each(|e| push(candidate(e, Kind::Correction, false)));
            }
            let mine: Vec<&Word> = self.own().filter(|w| w.aksara_key().starts_with(&key)).collect();
            let more = self.rank(self.lex.by_aksara(word, prev, SHOWN + 1), &mine, prev, Kind::Completion);
            more.into_iter().map(|x| x.0).filter(|c| c.text != word).take(SHOWN).for_each(&mut push);
            similar.into_iter().for_each(&mut push);
            return out;
        }
        let key = latin_key(d);
        let exact = self.lex.exact(d);
        let mine: Vec<&Word> = self.own().filter(|w| w.key().starts_with(&key) && w.key() != key).collect();
        let more = || self.rank(self.lex.by_latin(d, prev, SHOWN), &mine, prev, Kind::Completion).into_iter().take(SHOWN).map(|x| x.0);
        if latin_out {
            push(literal(d));
            let typos = if exact.is_empty() { self.fixes(d, prev).0 } else { vec![] };
            for c in exact.into_iter().map(|e| candidate(e, Kind::Completion, false)).chain(typos).chain(more()) {
                push(Candidate { kind: Kind::Completion, ..literal(&match_case(d, &c.reading)) });
            }
            return out;
        }
        let own: Vec<Candidate> = self
            .own()
            .filter(|w| w.key() == key)
            .map(|w| {
                let known = exact.iter().any(|e| e.aksara == w.text && e.status == Status::Attested);
                Candidate { text: w.text.clone(), reading: w.latin.clone(), kind: Kind::Exact, attested: w.chosen || known, mine: self.user.has(&w.text) }
            })
            .collect();
        let unknown = exact.is_empty() && own.is_empty();
        let chosen = self.own().find(|w| w.key() == key && w.chosen).map(|w| w.text.as_str());
        own.iter().filter(|c| Some(c.text.as_str()) == chosen).cloned().for_each(&mut push);
        for e in exact {
            let used = own.iter().any(|c| c.text == e.aksara);
            push(candidate(e, Kind::Exact, used));
        }
        own.into_iter().for_each(&mut push);
        let (similar, sure) = if unknown { self.fixes(d, prev) } else { (vec![], None) };
        sure.into_iter().for_each(&mut push);
        // Сокращения без гласных (`km`, `wa`) по правилам не превращаем: читать нечего.
        if key.contains(['a', 'e', 'i', 'o', 'u']) {
            for v in variants_with(d, self.lex.e_model().predict(d)).into_iter().take(if unknown { 2 } else { 1 }) {
                push(Candidate { text: v, reading: d.clone(), kind: Kind::Rule, attested: false, mine: false });
            }
        }
        similar.into_iter().for_each(&mut push);
        more().for_each(&mut push);
        push(literal(d));
        out
    }

    /// Слова пользователя в виде строк `чтение, написание, число, выбрано` через табуляцию.
    pub fn export_learned(&self) -> String {
        self.user.export()
    }
    pub fn forget_learned(&mut self) {
        self.user.clear();
    }
    /// Дополняет слова пользователя сохранёнными. Понимает и прежний формат `ключ, аксара`.
    pub fn import_learned(&mut self, tsv: &str) {
        self.user.import(tsv);
    }
    /// Убирает одно слово пользователя.
    pub fn forget_word(&mut self, text: &str) {
        self.user.remove(text);
    }
}

fn candidate(e: Entry, kind: Kind, mine: bool) -> Candidate {
    Candidate { text: e.aksara.into(), reading: e.latin.into(), kind, attested: e.status == Status::Attested, mine }
}
fn literal(d: &str) -> Candidate {
    Candidate { text: d.into(), reading: d.into(), kind: Kind::Literal, attested: true, mine: false }
}

fn match_case(typed: &str, word: &str) -> String {
    if !typed.starts_with(char::is_uppercase) {
        return word.into();
    }
    let mut c = word.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Балийское слово, которое заканчивается у курсора.
pub fn last_word(before: &str) -> &str {
    let start = before.char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(before.len(), |(i, _)| i);
    &before[start..]
}

/// Ставит знак к последней букве в правильном порядке: rerekan, гласная, конечный знак.
/// Новый знак заменяет прежний того же рода.
fn place_mark(before: &str, mark: char) -> Vec<Action> {
    let tail: Vec<char> = before.chars().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect();
    let cut = tail.iter().rposition(|c| !is_mark(*c)).map_or(0, |i| i + 1);
    let (head, marks) = tail.split_at(cut);
    // Без буквы знаку не к чему присоединиться, но порядок всё равно соблюдаем.
    let base = head.last().copied().filter(|c| is_consonant(*c) || is_independent(*c));
    let find = |f: fn(char) -> bool| marks.iter().copied().find(|c| f(*c));
    let mut nukta = marks.contains(&REREKAN);
    let mut vowel = find(is_vowel_sign).map(String::from);
    let mut last = find(is_final);
    let mut adeg = marks.contains(&ADEG);
    match mark {
        REREKAN => nukta = true,
        ADEG if vowel.is_some() || last.is_some() => return vec![],
        ADEG => adeg = true,
        m if is_vowel_sign(m) => {
            adeg = false;
            let joined = vowel.take().map(|v| compose(&format!("{v}{m}"))).filter(|j| j.chars().count() == 1);
            vowel = Some(joined.unwrap_or_else(|| m.into()));
        }
        m => {
            adeg = false;
            last = Some(m);
        }
    }
    let mut want = String::from_iter(base);
    want.extend(nukta.then_some(REREKAN));
    want.push_str(vowel.as_deref().unwrap_or(""));
    want.extend(last);
    want.extend(adeg.then_some(ADEG));
    let want: Vec<char> = compose(&want).chars().collect();
    let have: Vec<char> = base.into_iter().chain(marks.iter().copied()).collect();
    let same = want.iter().zip(&have).take_while(|(a, b)| a == b).count();
    let mut out = Vec::new();
    if have.len() > same {
        out.push(Action::Delete(have.len() - same));
    }
    if want.len() > same {
        out.push(Action::Commit(want[same..].iter().collect()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Простое поле ввода: текст перед курсором и черновик.
    struct Field {
        s: Session,
        text: String,
        draft: String,
    }
    impl Field {
        fn new(mode: Mode) -> Self {
            let lex = Lexicon::from_tsv(
                "sané\tᬲᬦᬾ\ta\t100\nsaking\tᬲᬓᬶᬂ\ta\t50\nbali\tᬩᬮᬶ\ta\t40\nbalian\tᬩᬮᬶᬬᬦ᭄\tg\t30\nsuksma\tᬲᬸᬓ᭄ᬲ᭄ᬫ\tg\t20\nsuba\tᬰᬸᬪ\ta\t9\nsuba\tᬲᬸᬩ\ta\t9\n",
            );
            let mut s = Session::new(lex);
            s.set_mode(mode, "");
            Field { s, text: String::new(), draft: String::new() }
        }
        fn run(&mut self, acts: Vec<Action>) -> &mut Self {
            for a in acts {
                match a {
                    Action::Compose(d) => self.draft = d,
                    Action::Commit(t) => self.text.push_str(&t),
                    Action::Delete(n) => (0..n).for_each(|_| assert!(self.text.pop().is_some())),
                }
            }
            self
        }
        fn typed(&mut self, s: &str) -> &mut Self {
            for c in s.chars() {
                let b = self.text.clone();
                let a = match c {
                    ' ' => self.s.space(&b),
                    '\n' => self.s.enter(&b),
                    '<' => self.s.backspace(&b),
                    c => self.s.input(&c.to_string(), &b),
                };
                self.run(a);
            }
            self
        }
        fn pick(&mut self, text: &str) -> &mut Self {
            let b = self.text.clone();
            let i = self.s.candidates(&b).iter().position(|c| c.text == text).expect(text);
            let a = self.s.pick(i, &b);
            self.run(a)
        }
    }

    #[test]
    fn space_turns_every_word_into_aksara() {
        assert_eq!(Field::new(Mode::Latin).typed("sane bali ").text, "ᬲᬦᬾ ᬩᬮᬶ ");
        assert_eq!(Field::new(Mode::Latin).typed("suksma ").text, "ᬲᬸᬓ᭄ᬲ᭄ᬫ ");
        assert_eq!(Field::new(Mode::Latin).typed("kupu ").text, "ᬓᬸᬧᬸ ");
        assert_eq!(Field::new(Mode::Latin).typed("xyz ").text, "xyz ");
        let mut f = Field::new(Mode::Latin);
        f.s.set_options(Options { accept_generated: false, ..Options::default() });
        assert_eq!(f.typed("suksma bali ").text, "suksma ᬩᬮᬶ ");
    }

    #[test]
    fn moving_away_finishes_the_word_in_aksara() {
        for leave in [|s: &mut Session| s.moved(""), |s: &mut Session| s.set_mode(Mode::Aksara, "")] {
            let mut f = Field::new(Mode::Latin);
            f.typed("bali");
            let a = leave(&mut f.s);
            f.run(a);
            assert_eq!((f.text.as_str(), f.draft.as_str()), ("ᬩᬮᬶ", ""));
        }
    }

    #[test]
    fn offers_next_word_and_takes_it_back() {
        let mut f = Field::new(Mode::Latin);
        f.s.lex.load_bigrams("bali\tsaking:9 sane:5\n");
        f.typed("bali ");
        assert_eq!(f.s.candidates(&f.text)[0].text, "ᬲᬓᬶᬂ");
        assert_eq!(f.pick("ᬲᬓᬶᬂ").text, "ᬩᬮᬶ ᬲᬓᬶᬂ ");
        assert_eq!(f.typed("<").text, "ᬩᬮᬶ ");
        assert_ne!(f.s.candidates("ᬩᬮᬶ᭟ ")[0].text, "ᬲᬓᬶᬂ");
        let mut g = Field::new(Mode::Aksara);
        g.s.lex.load_bigrams("bali\tsaking:9 sane:5\n");
        assert_eq!(g.typed("ᬩᬮᬶ ᬲ").s.candidates("ᬩᬮᬶ ᬲ")[0].text, "ᬲᬓᬶᬂ");
        assert_eq!(g.s.candidates("ᬲ")[0].text, "ᬲᬦᬾ");
    }

    #[test]
    fn literal_is_always_last_and_keeps_case() {
        let mut f = Field::new(Mode::Latin);
        f.typed("Sané");
        let c = f.s.candidates("");
        assert_eq!(c[0].text, "ᬲᬦᬾ");
        assert_eq!((c.last().unwrap().kind, c.last().unwrap().text.as_str()), (Kind::Literal, "Sané"));
        assert_eq!(f.pick("Sané").text, "Sané ");
    }

    #[test]
    fn backspace_after_commit_restores_latin() {
        let mut f = Field::new(Mode::Latin);
        f.typed("bali <");
        assert_eq!((f.text.as_str(), f.draft.as_str()), ("", "bali"));
        // Отменённую замену пробел не повторяет.
        assert_eq!(f.typed(" ").text, "bali ");
        assert_eq!(Field::new(Mode::Latin).typed("bali <<k ").text, "ᬩᬮ᭄ᬓ᭄ ");
    }

    #[test]
    fn punctuation_follows_script() {
        assert_eq!(Field::new(Mode::Latin).typed("bali, sane.").text, "ᬩᬮᬶ᭞ ᬲᬦᬾ᭟");
        assert_eq!(Field::new(Mode::Latin).typed("xyz, 12.").text, "xyz, 12.");
        assert_eq!(Field::new(Mode::Latin).typed("bali\n").text, "ᬩᬮᬶ\n");
    }

    #[test]
    fn remembers_choice() {
        let mut f = Field::new(Mode::Latin);
        assert_eq!(f.typed("suba").pick("ᬲᬸᬩ").typed("suba ").text, "ᬲᬸᬩ ᬲᬸᬩ ");
        let saved = f.s.export_learned();
        assert_eq!(saved, "suba\tᬲᬸᬩ\t2\t1\n");
        let mut g = Field::new(Mode::Latin);
        g.s.import_learned(&saved);
        assert_eq!(g.typed("suba ").text, "ᬲᬸᬩ ");
        g.s.forget_learned();
        g.s.set_options(Options { learn: false, ..Options::default() });
        g.typed("suba").pick("ᬲᬸᬩ");
        assert_eq!(g.s.export_learned(), "");
    }

    #[test]
    fn frequent_words_are_offered_before_typing() {
        for mode in [Mode::Latin, Mode::Aksara] {
            let mut f = Field::new(mode);
            f.s.lex.load_bigrams("bali\tsuksma:9\n");
            let shown = |f: &Field, before: &str| f.s.candidates(before).into_iter().map(|c| c.reading).collect::<Vec<_>>();
            assert_eq!(shown(&f, "")[..3], ["sané", "saking", "bali"]);
            assert_eq!(shown(&f, "ᬩᬮᬶ ")[..2], ["suksma", "sané"]);
            assert!(!shown(&f, "ᬩᬮᬶ ").contains(&"bali".to_string()));
            // Курсор вплотную к слову.
            if mode == Mode::Latin {
                assert!(f.s.candidates("ᬩᬮᬶ").is_empty());
            }
            // Своё частое слово обгоняет словарные.
            for _ in 0..9 {
                f.s.user.note("kupu", "ᬓᬸᬧᬸ", false);
            }
            assert_eq!(shown(&f, "")[0], "kupu");
        }
    }

    #[test]
    fn learns_words_typed_twice() {
        let mut f = Field::new(Mode::Latin);
        f.typed("kupu ku");
        assert!(!f.s.candidates("").iter().any(|c| c.kind == Kind::Completion && c.text == "ᬓᬸᬧᬸ"));
        f.typed("pu ku");
        let c = f.s.candidates("").into_iter().find(|c| c.kind == Kind::Completion && c.text == "ᬓᬸᬧᬸ").unwrap();
        // Слово своё, но написание по-прежнему построено по правилам.
        assert!(c.mine && !c.attested);
        f.s.forget_word("ᬓᬸᬧᬸ");
        assert!(!f.s.candidates("").iter().any(|c| c.text == "ᬓᬸᬧᬸ"));
        // Брошенное и отменённое не считается.
        let mut g = Field::new(Mode::Latin);
        g.typed("kupu");
        g.s.reset();
        g.draft.clear();
        assert_eq!((g.s.draft(), g.s.export_learned().as_str()), ("", ""));
        g.typed("kupu <");
        assert_eq!(g.s.export_learned(), "");
    }

    #[test]
    fn unknown_word_left_in_latin_stays_latin() {
        let mut f = Field::new(Mode::Latin);
        f.typed("google < google ");
        assert_eq!(f.text, "google google ");
        // Известное слово оставлено латиницей только один раз.
        assert_eq!(Field::new(Mode::Latin).typed("bali < bali ").text, "bali ᬩᬮᬶ ");
        let mut g = Field::new(Mode::Latin);
        assert_eq!(g.typed("google").pick("google").typed("google ").text, "google google ");
    }

    #[test]
    fn private_fields_teach_nothing() {
        for options in [Options { learn: false, ..Options::default() }, Options { keep_latin: true, ..Options::default() }] {
            let mut f = Field::new(Mode::Latin);
            f.s.set_options(options);
            f.typed("kupu bali kupu ").typed("sane");
            let b = f.text.clone();
            let a = f.s.pick(0, &b);
            f.run(a);
            assert_eq!(f.s.export_learned(), "");
        }
    }

    #[test]
    fn own_words_correct_typos() {
        let mut f = Field::new(Mode::Latin);
        for _ in 0..12 {
            f.typed("nyoman ");
        }
        let right = last_word(f.text.trim_end()).to_string();
        f.text.clear();
        assert_eq!(f.typed("nyomam ").text, format!("{right} "));
    }

    #[test]
    fn aksara_typo_is_fixed_and_taken_back() {
        let lex = || Lexicon::from_tsv("saking\tᬲᬓᬶᬂ\ta\t60000\nsampun\tᬲᬫ᭄ᬧᬸᬦ᭄\ta\t70000\nsubali\tᬲᬸᬩᬮᬶ\tg\t60000\n");
        let mut f = Field::new(Mode::Aksara);
        f.s.lex = lex();
        let wrong = "\u{1B32}\u{1B2B}\u{1B44}\u{1B27}\u{1B36}\u{1B26}\u{1B44}";
        f.typed(wrong);
        assert_eq!(f.s.candidates(&f.text)[0].reading, "sampun");
        assert_eq!(f.typed(" ").text, "ᬲᬫ᭄ᬧᬸᬦ᭄ ");
        // Backspace возвращает набранное, и второй раз слово не меняется.
        assert_eq!(f.typed("<").text, wrong);
        assert_eq!(f.typed(" ").text, format!("{wrong} "));
        for tail in ["᭞", "\n"] {
            let mut p = Field::new(Mode::Aksara);
            p.s.lex = lex();
            assert_eq!(p.typed(wrong).typed(tail).text, format!("{wrong}{tail}"));
        }
        // Непроверенным написанием набранное не заменяем, только предлагаем.
        let mut g = Field::new(Mode::Aksara);
        g.s.lex = lex();
        let typed = "\u{1B32}\u{1B36}\u{1B29}\u{1B2E}\u{1B36}";
        g.typed(typed);
        assert_eq!(g.s.candidates(&g.text)[0].reading, "subali");
        assert_eq!(g.typed(" ").text, format!("{typed} "));
    }

    #[test]
    fn other_historical_letters_are_offered_not_forced() {
        let mut f = Field::new(Mode::Aksara);
        let typed = "\u{1B31}\u{1B13}\u{1B36}\u{1B02}"; // ᬱᬓᬶᬂ вместо ᬲᬓᬶᬂ
        f.typed(typed);
        assert_eq!(f.s.candidates(&f.text)[0].text, "ᬲᬓᬶᬂ");
        assert_eq!(f.typed(" ").text, format!("{typed} "));
    }

    #[test]
    fn aksara_words_are_learned_for_both_keyboards() {
        let mut f = Field::new(Mode::Aksara);
        f.typed("ᬓᬸᬧᬸ ᬓᬸᬧᬸ ᬓᬸ");
        assert_eq!(f.s.candidates(&f.text)[0].text, "ᬓᬸᬧᬸ");
        assert!(f.s.candidates("ᬓᬸ")[0].mine);
        f.s.set_mode(Mode::Latin, "");
        f.s.input("kup", "");
        assert!(f.s.candidates("").iter().any(|c| c.text == "ᬓᬸᬧᬸ"));
    }

    #[test]
    fn latin_output_suggests_accented_words() {
        let mut f = Field::new(Mode::Latin);
        f.s.set_options(Options { keep_latin: true, ..Options::default() });
        f.typed("Sane");
        assert_eq!(f.s.candidates("")[1].text, "Sané");
        assert_eq!(f.typed(" ").text, "Sane ");
    }

    #[test]
    fn marks_are_put_in_order() {
        let t = |s: &str| Field::new(Mode::Aksara).typed(s).text.clone();
        assert_eq!(t("\u{1B13}\u{1B02}\u{1B36}"), "\u{1B13}\u{1B36}\u{1B02}");
        assert_eq!(t("\u{1B13}\u{1B3E}\u{1B35}"), "\u{1B13}\u{1B40}");
        assert_eq!(t("\u{1B13}\u{1B36}\u{1B38}"), "\u{1B13}\u{1B38}");
        assert_eq!(t("\u{1B13}\u{1B44}\u{1B36}"), "\u{1B13}\u{1B36}");
        assert_eq!(t("\u{1B05}\u{1B35}"), "\u{1B06}");
        assert_eq!(t("\u{1B27}\u{1B36}\u{1B34}"), "\u{1B27}\u{1B34}\u{1B36}");
        assert_eq!(t("\u{1B13}\u{1B44}\u{1B44}\u{1B31}"), "\u{1B13}\u{1B44}\u{1B31}");
    }

    #[test]
    fn backspace_removes_subjoined_letter_whole() {
        assert_eq!(Field::new(Mode::Aksara).typed("\u{1B13}\u{1B44}\u{1B31}<").text, "\u{1B13}");
        assert_eq!(Field::new(Mode::Aksara).typed("\u{1B13}\u{1B36}<").text, "\u{1B13}");
        assert_eq!(Field::new(Mode::Aksara).typed("<").text, "");
    }

    #[test]
    fn aksara_suggestion_replaces_current_word_only() {
        let mut f = Field::new(Mode::Aksara);
        f.typed("ᬩᬮᬶ ᬲᬓ").pick("ᬲᬓᬶᬂ");
        assert_eq!(f.text, "ᬩᬮᬶ ᬲᬓᬶᬂ ");
        assert_eq!(f.typed("<").text, "ᬩᬮᬶ ᬲᬓ");
    }

    #[test]
    fn random_events_keep_text_well_formed() {
        let keys: Vec<char> = "ᬓᬲᬅᬶᬸᬾᭃᬂᬃᬄ᬴᭄ <".chars().collect();
        let latin: Vec<char> = "abeéginorstuy-', .<\n".chars().collect();
        let mut x = 7u64;
        let mut rnd = |n: usize| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) as usize % n
        };
        for mode in [Mode::Aksara, Mode::Latin] {
            for _ in 0..400 {
                let mut f = Field::new(mode);
                for _ in 0..40 {
                    let set = if mode == Mode::Aksara { &keys } else { &latin };
                    if rnd(9) == 0 {
                        let b = f.text.clone();
                        let a = f.s.pick(rnd(4), &b);
                        f.run(a);
                    } else {
                        f.typed(&set[rnd(set.len())].to_string());
                    }
                    assert_eq!(f.draft, f.s.draft());
                    let t: Vec<char> = f.text.chars().collect();
                    assert_eq!(compose(&f.text), f.text);
                    assert!(!t.windows(2).any(|w| (is_final(w[0]) || w[0] == ADEG) && is_vowel_sign(w[1])), "{:?}", f.text);
                }
            }
        }
    }
}
