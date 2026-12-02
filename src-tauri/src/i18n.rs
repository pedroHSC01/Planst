//! Language of the messages Rust sends to the user (command errors, `ai-error`, `ai_status.detail`,
//! catalog texts, dialog titles). Two languages: English and Brazilian Portuguese.
//!
//! The language comes from the saved settings at the time of each call (`Settings.language`):
//! `"pt-BR"` or `"en"` are explicit; `"system"` (the default) looks at `LC_ALL`, `LC_MESSAGES` and
//! `LANG`, in this order, and uses the first non-empty one.

use tauri::AppHandle;

use crate::settings::{self, Settings};

/// Values accepted in `Settings.language`.
pub const LANG_SYSTEM: &str = "system";
pub const LANG_PT_BR: &str = "pt-BR";
pub const LANG_EN: &str = "en";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    PtBr,
}

impl Lang {
    /// Explicit language from the settings, else the one from the environment.
    pub fn from_settings(s: &Settings) -> Lang {
        Lang::from_settings_with_env(s, |k| std::env::var(k).ok())
    }

    /// Same as `from_settings`, with the environment lookup injected (for tests).
    pub fn from_settings_with_env(s: &Settings, env: impl Fn(&str) -> Option<String>) -> Lang {
        Lang::from_code(&s.language).unwrap_or_else(|| Lang::from_env(env))
    }

    /// `"pt-BR"` / `"en"` → `Some`; `"system"` and anything else → `None`.
    pub fn from_code(code: &str) -> Option<Lang> {
        match code {
            LANG_PT_BR => Some(Lang::PtBr),
            LANG_EN => Some(Lang::En),
            _ => None,
        }
    }

    /// First non-empty of `LC_ALL`, `LC_MESSAGES`, `LANG`: starts with `pt` → Portuguese, else English.
    pub fn from_env(env: impl Fn(&str) -> Option<String>) -> Lang {
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Some(v) = env(key) {
                let v = v.trim().to_lowercase();
                if !v.is_empty() {
                    return if v.starts_with("pt") { Lang::PtBr } else { Lang::En };
                }
            }
        }
        Lang::En
    }

    /// Code sent to the frontend (`effectiveLanguage`).
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => LANG_EN,
            Lang::PtBr => LANG_PT_BR,
        }
    }

    /// Picks the English or the Portuguese text.
    pub fn pick<T>(self, en: T, pt: T) -> T {
        match self {
            Lang::En => en,
            Lang::PtBr => pt,
        }
    }
}

/// Language from the settings saved on disk, read at the time of the call.
pub fn current(app: &AppHandle) -> Lang {
    Lang::from_settings(&settings::load(app))
}

/// A text in both languages, usable in `const` and `static` items.
#[derive(Clone, Copy, Debug)]
pub struct Text {
    pub en: &'static str,
    pub pt: &'static str,
}

impl Text {
    pub const fn new(en: &'static str, pt: &'static str) -> Text {
        Text { en, pt }
    }

    pub fn get(&self, lang: Lang) -> &'static str {
        lang.pick(self.en, self.pt)
    }
}

/// `tr!(lang, "English {x}", "Português {x}", x = value)`: formats the text of the chosen language.
/// Both texts receive the same arguments (inline `{name}` captures work too).
#[macro_export]
macro_rules! tr {
    ($lang:expr, $en:literal, $pt:literal $(, $($args:tt)*)?) => {
        match $lang {
            $crate::i18n::Lang::En => format!($en $(, $($args)*)?),
            $crate::i18n::Lang::PtBr => format!($pt $(, $($args)*)?),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_with(language: &str) -> Settings {
        Settings { language: language.into(), ..Settings::default() }
    }

    fn env_of(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| pairs.iter().find(|(name, _)| *name == k).map(|(_, v)| v.to_string())
    }

    #[test]
    fn explicit_language_wins_over_the_environment() {
        let env = env_of(&[("LANG", "pt_BR.UTF-8")]);
        assert_eq!(Lang::from_settings_with_env(&settings_with("en"), &env), Lang::En);
        let env = env_of(&[("LANG", "en_US.UTF-8")]);
        assert_eq!(Lang::from_settings_with_env(&settings_with("pt-BR"), &env), Lang::PtBr);
    }

    #[test]
    fn system_language_reads_pt_br_from_the_environment() {
        let env = env_of(&[("LANG", "pt_BR.UTF-8")]);
        assert_eq!(Lang::from_settings_with_env(&settings_with("system"), &env), Lang::PtBr);
        // unknown values behave like "system"
        assert_eq!(Lang::from_settings_with_env(&settings_with("klingon"), &env), Lang::PtBr);
    }

    #[test]
    fn system_language_reads_english_from_the_environment() {
        let env = env_of(&[("LANG", "en_US.UTF-8")]);
        assert_eq!(Lang::from_settings_with_env(&Settings::default(), &env), Lang::En);
        let env = env_of(&[("LANG", "C")]);
        assert_eq!(Lang::from_settings_with_env(&Settings::default(), &env), Lang::En);
    }

    #[test]
    fn empty_environment_means_english() {
        let env = env_of(&[]);
        assert_eq!(Lang::from_settings_with_env(&Settings::default(), &env), Lang::En);
        let env = env_of(&[("LC_ALL", ""), ("LANG", "  ")]);
        assert_eq!(Lang::from_settings_with_env(&Settings::default(), &env), Lang::En);
    }

    #[test]
    fn environment_variables_are_checked_in_order_and_empty_ones_are_skipped() {
        let env = env_of(&[("LC_ALL", "en_GB.UTF-8"), ("LC_MESSAGES", "pt_BR"), ("LANG", "pt_BR")]);
        assert_eq!(Lang::from_env(&env), Lang::En);
        let env = env_of(&[("LC_ALL", ""), ("LC_MESSAGES", "pt_PT.UTF-8"), ("LANG", "en_US")]);
        assert_eq!(Lang::from_env(&env), Lang::PtBr);
        let env = env_of(&[("LC_ALL", ""), ("LC_MESSAGES", ""), ("LANG", "PT_BR")]);
        assert_eq!(Lang::from_env(&env), Lang::PtBr);
    }

    #[test]
    fn codes_and_pick() {
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(Lang::PtBr.code(), "pt-BR");
        assert_eq!(Lang::En.pick("a", "b"), "a");
        assert_eq!(Lang::PtBr.pick("a", "b"), "b");
        assert_eq!(Text::new("yes", "sim").get(Lang::PtBr), "sim");
    }

    #[test]
    fn tr_macro_formats_both_languages() {
        let n = 3;
        assert_eq!(tr!(Lang::En, "{n} files", "{n} arquivos"), "3 files");
        assert_eq!(tr!(Lang::PtBr, "{} files", "{} arquivos", n), "3 arquivos");
    }
}
