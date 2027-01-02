use super::CATALOGS;

pub const ENGLISH: &str = "en";
const RIGHT_TO_LEFT: [&str; 4] = ["ar", "fa", "he", "ur"];
const OWN_NAMES: [(&str, &str); 46] = [
    ("ar", "العربية"),
    ("bg", "Български"),
    ("bn", "বাংলা"),
    ("catgirl", "Catgirl"),
    ("cs", "Čeština"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("el", "Ελληνικά"),
    ("en_GB", "English (UK)"),
    ("es", "Español (España)"),
    ("es_419", "Español (Latinoamérica)"),
    ("et", "Eesti"),
    ("fa", "فارسی"),
    ("fi", "Suomi"),
    ("fil", "Filipino"),
    ("fr", "Français"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("hr", "Hrvatski"),
    ("hu", "Magyar"),
    ("id", "Bahasa Indonesia"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("lt", "Lietuvių"),
    ("lv", "Latviešu"),
    ("ms", "Bahasa Melayu"),
    ("nb", "Norsk bokmål"),
    ("nl", "Nederlands"),
    ("nyan", "Nyan"),
    ("pl", "Polski"),
    ("pt_BR", "Português (Brasil)"),
    ("pt_PT", "Português (Portugal)"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("sk", "Slovenčina"),
    ("sr", "Српски"),
    ("sv", "Svenska"),
    ("ta", "தமிழ்"),
    ("th", "ไทย"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("ur", "اردو"),
    ("vi", "Tiếng Việt"),
    ("zh_CN", "简体中文"),
    ("zh_TW", "繁體中文"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
}

pub fn languages() -> Vec<Language> {
    std::iter::once(Language {
        code: ENGLISH,
        name: "English",
    })
    .chain(CATALOGS.iter().map(|&(code, _)| Language {
        code,
        name: own_name(code),
    }))
    .collect()
}

pub fn language_can_be_chosen() -> bool {
    !CATALOGS.is_empty()
}

pub fn is_right_to_left(code: &str) -> bool {
    RIGHT_TO_LEFT.contains(&code)
}

fn own_name(code: &'static str) -> &'static str {
    OWN_NAMES
        .iter()
        .find(|(named, _)| *named == code)
        .map_or(code, |(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn every_translation_has_its_own_name() {
        let po = Path::new(env!("CARGO_MANIFEST_DIR")).join("po");
        for entry in fs::read_dir(po).unwrap() {
            let file = entry.unwrap().path();
            if file.extension().is_some_and(|extension| extension == "po") {
                let code = file.file_stem().unwrap().to_str().unwrap();
                assert!(
                    OWN_NAMES.iter().any(|(named, _)| *named == code),
                    "add {code} to OWN_NAMES"
                );
            }
        }
    }

    #[test]
    fn english_is_always_offered_first() {
        assert_eq!(languages()[0].code, ENGLISH);
    }
}
