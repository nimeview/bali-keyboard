//! Мост ядра в Kotlin и Swift. Логики здесь нет: только типы и блокировка.
use aksara_core::{
    lexicon::Lexicon,
    session::{self, Session},
};
use std::sync::{Mutex, MutexGuard, PoisonError};

uniffi::setup_scaffolding!();

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    Latin,
    Aksara,
}

#[derive(uniffi::Record, Clone, Copy, Debug)]
pub struct EngineOptions {
    pub keep_latin: bool,
    pub accept_generated: bool,
    pub autocorrect: bool,
    pub learn: bool,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum EditAction {
    /// Заменить черновик; пустая строка убирает его.
    Compose { text: String },
    /// Вставить готовый текст.
    Commit { text: String },
    /// Удалить столько code points перед курсором.
    Delete { count: u32 },
}

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestionKind {
    Exact,
    Correction,
    Rule,
    Completion,
    Literal,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub text: String,
    pub reading: String,
    pub kind: SuggestionKind,
    pub attested: bool,
    /// Слово из списка пользователя: его можно забыть.
    pub mine: bool,
}

#[derive(uniffi::Object)]
pub struct Engine(Mutex<Session>);

fn actions(list: Vec<session::Action>) -> Vec<EditAction> {
    list.into_iter()
        .map(|a| match a {
            session::Action::Compose(text) => EditAction::Compose { text },
            session::Action::Commit(text) => EditAction::Commit { text },
            session::Action::Delete(n) => EditAction::Delete { count: n as u32 },
        })
        .collect()
}

impl Engine {
    fn session(&self) -> MutexGuard<'_, Session> {
        // Сбой в одном вызове не должен навсегда отключать клавиатуру.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl Engine {
    /// `packs`: словарные пакеты по старшинству. `bigrams`: частые пары слов.
    #[uniffi::constructor]
    pub fn new(packs: Vec<String>, bigrams: String) -> Self {
        let packs: Vec<&str> = packs.iter().map(String::as_str).collect();
        let mut lex = Lexicon::from_packs(&packs);
        lex.load_bigrams(&bigrams);
        Engine(Mutex::new(Session::new(lex)))
    }

    pub fn set_mode(&self, mode: InputMode, before: String) -> Vec<EditAction> {
        let mode = match mode {
            InputMode::Latin => session::Mode::Latin,
            InputMode::Aksara => session::Mode::Aksara,
        };
        actions(self.session().set_mode(mode, &before))
    }

    pub fn set_options(&self, options: EngineOptions) {
        self.session().set_options(session::Options {
            keep_latin: options.keep_latin,
            accept_generated: options.accept_generated,
            autocorrect: options.autocorrect,
            learn: options.learn,
        });
    }

    pub fn input(&self, text: String, before: String) -> Vec<EditAction> {
        actions(self.session().input(&text, &before))
    }
    pub fn space(&self, before: String) -> Vec<EditAction> {
        actions(self.session().space(&before))
    }
    pub fn enter(&self, before: String) -> Vec<EditAction> {
        actions(self.session().enter(&before))
    }
    pub fn backspace(&self, before: String) -> Vec<EditAction> {
        actions(self.session().backspace(&before))
    }
    pub fn moved(&self, before: String) -> Vec<EditAction> {
        actions(self.session().moved(&before))
    }
    pub fn pick(&self, index: u32, before: String) -> Vec<EditAction> {
        actions(self.session().pick(index as usize, &before))
    }
    pub fn draft(&self) -> String {
        self.session().draft().to_string()
    }
    /// Новое поле ввода: черновик прежнего поля забывается без вставки.
    pub fn reset(&self) {
        self.session().reset();
    }

    pub fn suggestions(&self, before: String) -> Vec<Suggestion> {
        let list = self.session().candidates(&before);
        list.into_iter()
            .map(|c| Suggestion {
                text: c.text,
                reading: c.reading,
                kind: match c.kind {
                    session::Kind::Exact => SuggestionKind::Exact,
                    session::Kind::Correction => SuggestionKind::Correction,
                    session::Kind::Rule => SuggestionKind::Rule,
                    session::Kind::Completion => SuggestionKind::Completion,
                    session::Kind::Literal => SuggestionKind::Literal,
                },
                attested: c.attested,
                mine: c.mine,
            })
            .collect()
    }

    pub fn export_learned(&self) -> String {
        self.session().export_learned()
    }
    pub fn forget_learned(&self) {
        self.session().forget_learned();
    }
    /// Убирает одно слово пользователя.
    pub fn forget_word(&self, text: String) {
        self.session().forget_word(&text);
    }
    pub fn import_learned(&self, tsv: String) {
        self.session().import_learned(&tsv);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        let words = "sané\tᬲᬦᬾ\ta\t100\nbali\tᬩᬮᬶ\ta\t40\n";
        Engine::new(vec![words.into(), "peteng\tᬧᭂᬢᭂᬂ\tg\t1\n".into()], "bali\tsane:5\n".into())
    }

    #[test]
    fn types_a_word_through_the_bridge() {
        let e = engine();
        for c in ["b", "a", "l", "i"] {
            e.input(c.into(), String::new());
        }
        assert_eq!(e.draft(), "bali");
        assert_eq!(e.suggestions(String::new())[0].text, "ᬩᬮᬶ");
        let done = e.space(String::new());
        assert_eq!(done, [EditAction::Compose { text: "".into() }, EditAction::Commit { text: "ᬩᬮᬶ ".into() }]);
        assert_eq!(e.suggestions("ᬩᬮᬶ ".into())[0].reading, "sané");
        assert_eq!(e.backspace("ᬩᬮᬶ ".into())[0], EditAction::Delete { count: 4 });
    }

    #[test]
    fn reset_drops_the_draft() {
        let e = engine();
        e.input("b".into(), String::new());
        e.reset();
        assert_eq!(e.draft(), "");
        assert!(e.suggestions(String::new()).iter().all(|s| s.kind == SuggestionKind::Completion));
    }

    #[test]
    fn second_pack_is_searched() {
        let e = engine();
        e.input("peteng".into(), String::new());
        assert_eq!(e.suggestions(String::new())[0].kind, SuggestionKind::Exact);
    }
}
