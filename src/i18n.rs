use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

/// User-facing language preference, persisted in `AppConfig`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LanguageMode {
    #[default]
    System,
    Zh,
    En,
}

/// Concrete UI language after resolving `LanguageMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(0); // 0 = Zh, 1 = En

pub fn system_language() -> Lang {
    match sys_locale::get_locale() {
        Some(locale) if locale.to_ascii_lowercase().starts_with("zh") => Lang::Zh,
        _ => Lang::En,
    }
}

pub fn resolve_language(mode: LanguageMode, system: Lang) -> Lang {
    match mode {
        LanguageMode::System => system,
        LanguageMode::Zh => Lang::Zh,
        LanguageMode::En => Lang::En,
    }
}

/// Apply the persisted preference to the global UI language and return the resolved language.
pub fn set_language(mode: LanguageMode) -> Lang {
    let lang = resolve_language(mode, system_language());
    ACTIVE_LANG.store(
        match lang {
            Lang::Zh => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
    lang
}

pub fn language() -> Lang {
    if ACTIVE_LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Zh
    }
}

pub fn is_english() -> bool {
    language() == Lang::En
}

/// Translate a static Simplified Chinese UI string into the active language.
/// In Chinese mode the source string is returned unchanged.
pub fn t(zh: &'static str) -> &'static str {
    if is_english() {
        crate::i18n_en::translate(zh).unwrap_or(zh)
    } else {
        zh
    }
}

/// Translate a runtime string (for example a persisted built-in preset name).
/// Returns the original string when no translation exists or in Chinese mode.
pub fn tr(text: &str) -> &str {
    if is_english() {
        if let Some(en) = crate::i18n_en::translate(text) {
            return en;
        }
    }
    text
}

/// Tiny positional formatter used by the `tf!` macro. Only `{}` placeholders are
/// supported; format specs and named placeholders are resolved at the call site.
pub fn format_template(template: &str, args: &[String]) -> String {
    if !template.contains("{}") {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut idx = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.get(idx) {
            out.push_str(a);
        } else {
            out.push_str("{}");
        }
        idx += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

/// Translate a format template and substitute positional `{}` arguments.
#[macro_export]
macro_rules! tf {
    ($template:literal $(, $arg:expr)* $(,)?) => {{
        let __args: ::std::vec::Vec<::std::string::String> = ::std::vec![
            $(::std::format!("{}", $arg)),*
        ];
        $crate::i18n::format_template($crate::i18n::t($template), &__args)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_resolution() {
        assert_eq!(resolve_language(LanguageMode::System, Lang::Zh), Lang::Zh);
        assert_eq!(resolve_language(LanguageMode::System, Lang::En), Lang::En);
        assert_eq!(resolve_language(LanguageMode::Zh, Lang::En), Lang::Zh);
        assert_eq!(resolve_language(LanguageMode::En, Lang::Zh), Lang::En);
    }

    #[test]
    fn format_template_substitutes_in_order() {
        let args = vec!["3".to_string(), "docker".to_string()];
        assert_eq!(
            format_template("检查了 {} 个 {} 容器", &args),
            "检查了 3 个 docker 容器"
        );
        assert_eq!(format_template("no placeholders", &args), "no placeholders");
        assert_eq!(format_template("a {} b {}", &["x".to_string()]), "a x b {}");
    }
}
