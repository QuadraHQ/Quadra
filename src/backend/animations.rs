//! Background animations are GLSL fragment shaders.
//!
//! Quadra ships a few in `data/animations/`. A file called `<name>.glsl` in
//! `~/.config/quadra/animations/` replaces the bundled animation of the same
//! name, or adds a new one that a theme can pick with `--animation: <name>`.
//! `data/animations/prelude.glsl` describes what a shader can use.

use gtk::glib;
use std::fs;

const PRELUDE: &str = include_str!("../../data/animations/prelude.glsl");
const LARGEST_SHADER_FILE: u64 = 64 * 1024;

const BUNDLED: [(&str, &str); 6] = [
    ("aurora", include_str!("../../data/animations/aurora.glsl")),
    ("waves", include_str!("../../data/animations/waves.glsl")),
    ("embers", include_str!("../../data/animations/embers.glsl")),
    ("leaves", include_str!("../../data/animations/leaves.glsl")),
    (
        "scanlines",
        include_str!("../../data/animations/scanlines.glsl"),
    ),
    ("facets", include_str!("../../data/animations/facets.glsl")),
];

/// Only plain names, so a theme can't point at files elsewhere.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
}

/// The complete shader source for the animation called `name`.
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
