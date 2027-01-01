use gtk::glib;
use std::fs;

const PRELUDE: &str = include_str!("../../data/animations/prelude.glsl");
const LARGEST_SHADER_FILE: u64 = 64 * 1024;

const BUNDLED: [(&str, &str); 14] = [
    ("aurora", include_str!("../../data/animations/aurora.glsl")),
    ("bokeh", include_str!("../../data/animations/bokeh.glsl")),
    ("embers", include_str!("../../data/animations/embers.glsl")),
    ("facets", include_str!("../../data/animations/facets.glsl")),
    (
        "fireflies",
        include_str!("../../data/animations/fireflies.glsl"),
    ),
    ("lava", include_str!("../../data/animations/lava.glsl")),
    ("leaves", include_str!("../../data/animations/leaves.glsl")),
    ("petals", include_str!("../../data/animations/petals.glsl")),
    ("rain", include_str!("../../data/animations/rain.glsl")),
    (
        "scanlines",
        include_str!("../../data/animations/scanlines.glsl"),
    ),
    ("silk", include_str!("../../data/animations/silk.glsl")),
    ("snow", include_str!("../../data/animations/snow.glsl")),
    ("warp", include_str!("../../data/animations/warp.glsl")),
    ("waves", include_str!("../../data/animations/waves.glsl")),
];

pub fn bundled_names() -> impl Iterator<Item = &'static str> {
    BUNDLED.iter().map(|(name, _)| *name)
}

pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
}

pub fn source(name: &str) -> Option<String> {
    if !is_plain_name(name) {
        return None;
    }
    let user_file = glib::user_config_dir()
        .join("quadra")
        .join("animations")
        .join(format!("{name}.glsl"));
    let own = fs::metadata(&user_file)
        .ok()
        .filter(|meta| meta.len() <= LARGEST_SHADER_FILE)
        .and_then(|_| fs::read_to_string(&user_file).ok());
    let body = own.or_else(|| {
        BUNDLED
            .iter()
            .find(|(bundled, _)| *bundled == name)
            .map(|(_, source)| (*source).to_owned())
    })?;
    Some(format!("{PRELUDE}\n{body}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_animations_have_an_entry_point() {
        for (name, body) in BUNDLED {
            assert!(body.contains("void mainImage("), "{name}");
            assert!(is_plain_name(name), "{name}");
        }
    }

    #[test]
    fn names_cannot_escape_the_animations_folder() {
        assert!(!is_plain_name("../../etc/passwd"));
        assert!(!is_plain_name("Aurora"));
        assert!(!is_plain_name(""));
        assert!(is_plain_name("my-wave_2"));
    }
}
