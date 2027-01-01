mod po;
#[cfg(test)]
mod template;

use std::collections::HashMap;
use std::env;
use std::fmt::Display;
use std::sync::OnceLock;

const CATALOGS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

macro_rules! tr {
    ($id:literal $(,)?) => {
        $crate::i18n::translate($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::fill(
            $crate::i18n::translate($id),
            &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+],
        )
    };
}

macro_rules! tr_noop {
    ($id:literal $(,)?) => {
        $id
    };
}

pub(crate) use {tr, tr_noop};

pub fn built_in(value: &str) -> &str {
    let is_built_in = [
        crate::state::ROSEMARY_DEFAULT_PREFIX,
        crate::state::SAME_RUNNER_AS_PLAYER,
        crate::state::AUTOMATIC_GPU,
        crate::backend::SYSTEM_RUNNER,
    ]
    .contains(&value);
    if is_built_in { translate(value) } else { value }
}

pub fn translate(id: &str) -> &str {
    catalog().get(id).map_or(id, String::as_str)
}

pub fn fill(template: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut filled = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        rest = &rest[start..];
        let replacement = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((value, after))
        });
        match replacement {
            Some((value, after)) => {
                filled.push_str(&value.to_string());
                rest = after;
            }
            None => {
                filled.push('{');
                rest = &rest[1..];
            }
        }
    }
    filled.push_str(rest);
    filled
}

fn catalog() -> &'static HashMap<String, String> {
    static CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        if cfg!(test) {
            return HashMap::new();
        }
        let variable = |name: &str| env::var(name).ok().filter(|value| !value.is_empty());
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(variable)
            .unwrap_or_default();
        wanted_languages(&locale, variable("LANGUAGE").as_deref())
            .iter()
            .find_map(|wanted| CATALOGS.iter().find(|(code, _)| code == wanted))
            .map(|(_, source)| po::read(source))
            .unwrap_or_default()
    })
}

fn wanted_languages(locale: &str, preferred: Option<&str>) -> Vec<String> {
    let is_untranslated = |name: &str| matches!(name, "" | "C" | "POSIX");
    let without_encoding = |name: &str| name.split(['.', '@']).next().unwrap_or("").to_owned();
    if is_untranslated(&without_encoding(locale)) {
        return Vec::new();
    }

    let mut wanted = Vec::new();
    for name in preferred.unwrap_or(locale).split(':') {
        let name = without_encoding(name);
        let (language, region) = name.split_once('_').unwrap_or((&name, ""));
        let is_american = language == "en" && matches!(region, "" | "US" | "PH");
        if is_american || is_untranslated(language) {
            break;
        }
        wanted.push(name.clone());
        let fallback = match (language, region) {
            ("en", _) => "en_GB",
            ("es", "" | "ES") => "es",
            ("es", _) => "es_419",
            ("pt", "BR" | "") => "pt_BR",
            ("pt", _) => "pt_PT",
            ("zh", "TW" | "HK" | "MO") => "zh_TW",
            ("zh", _) => "zh_CN",
            ("no" | "nn", _) => "nb",
            _ => language,
        };
        wanted.push(fallback.to_owned());
    }
    wanted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_named_values_in_any_order() {
        assert_eq!(
            fill("{b} {a} {missing} {", &[("a", &1), ("b", &"{a}")]),
            "{a} 1 {missing} {"
        );
    }

    #[test]
    fn chooses_a_language_from_the_locale() {
        assert_eq!(wanted_languages("fr_CA.UTF-8", None), ["fr_CA", "fr"]);
        assert_eq!(wanted_languages("es_MX.UTF-8", None), ["es_MX", "es_419"]);
        assert_eq!(
            wanted_languages("de_DE.UTF-8", Some("zh_HK:fr"))[1],
            "zh_TW"
        );
        assert!(wanted_languages("C.UTF-8", Some("fr")).is_empty());
        assert_eq!(wanted_languages("en_AU.UTF-8", None), ["en_AU", "en_GB"]);
        assert!(wanted_languages("en_US.UTF-8", Some("en_US:fr")).is_empty());
    }
}
