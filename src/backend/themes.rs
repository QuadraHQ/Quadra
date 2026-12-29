//! Themes imported from CSS files.
//!
//! A theme is a CSS file that declares custom properties such as `--window`
//! and `--accent` in a `:root` block. This is the same format the iced build
//! of Quadra reads, so one file works in both. Only the colour and shape
//! properties are used here; properties this build doesn't draw (animations
//! and patterns) are accepted and ignored.

use crate::i18n::tr;
use crate::state::AppState;
use anyhow::{Context, anyhow};
use gtk::gdk;
use gtk::glib;
use std::fs;
use std::path::{Path, PathBuf};

const THEME_EXTENSION: &str = "css";
const LARGEST_THEME_FILE: u64 = 256 * 1024;
const LARGEST_RADIUS: f32 = 48.0;

/// Properties that the iced build uses and this one deliberately skips.
const UNUSED_PROPERTIES: [&str; 3] = ["pattern", "pattern-color", "mono-font"];
const MOST_PALETTE_COLORS: usize = 3;

/// The colours a theme's gallery preview is drawn with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swatch {
    pub window: gdk::RGBA,
    pub card: gdk::RGBA,
    pub accent: gdk::RGBA,
    pub text: gdk::RGBA,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportedTheme {
    pub name: String,
    pub dark: bool,
    pub css: String,
    pub swatch: Swatch,
    /// The background animation the theme asks for, if any.
    pub scene: Option<String>,
    /// Colours for that animation: `--animation-colors`, else accent and text.
    pub palette: Vec<gdk::RGBA>,
    pub problems: Vec<String>,
}

/// Themes that ship with Quadra. Files in the themes folder can replace them.
const BUNDLED: [&str; 11] = [
    include_str!("../../data/themes/aurora.css"),
    include_str!("../../data/themes/wave.css"),
    include_str!("../../data/themes/ember.css"),
    include_str!("../../data/themes/forest.css"),
    include_str!("../../data/themes/midnight.css"),
    include_str!("../../data/themes/paper.css"),
    include_str!("../../data/themes/sakura.css"),
    include_str!("../../data/themes/phosphor.css"),
    include_str!("../../data/themes/prism.css"),
    include_str!("../../data/themes/high-contrast.css"),
    include_str!("../../data/themes/niko.css"),
];

fn bundled() -> Vec<ImportedTheme> {
    BUNDLED
        .iter()
        .filter_map(|css| parse_theme("", css).ok())
        .collect()
}

/// Every theme the gallery offers beyond the three built into the app.
pub fn gallery() -> Vec<ImportedTheme> {
    let mut themes = bundled();
    for file in theme_files() {
        if let Ok(theme) = read_theme(&file) {
            themes.retain(|known| known.name != theme.name);
            themes.push(theme);
        }
    }
    themes
}

pub fn folder() -> PathBuf {
    glib::user_config_dir().join("quadra").join("themes")
}

pub fn load(state: &AppState) {
    let names = theme_files()
        .into_iter()
        .filter_map(|file| match read_theme(&file) {
            Ok(theme) => Some(theme.name),
            Err(error) => {
                eprintln!("Couldn't use the theme {}: {error:#}", file.display());
                None
            }
        })
        .collect::<Vec<_>>();
    state.set_imported_themes(names);
}

pub fn import(state: &AppState, file: &Path) -> anyhow::Result<()> {
    let theme = read_theme(file)?;
    let file_name = file
        .file_name()
        .context(tr!("The theme file has no name"))?;
    fs::create_dir_all(folder()).context(tr!("Couldn't make Quadra's themes folder"))?;
    fs::copy(file, folder().join(file_name)).context(tr!("Couldn't copy the theme"))?;
    load(state);
    state.set_imported_theme(theme.name);
    Ok(())
}

pub fn remove(state: &AppState, name: &str) -> anyhow::Result<()> {
    let file = theme_files()
        .into_iter()
        .find(|file| read_theme(file).is_ok_and(|theme| theme.name == name))
        .with_context(|| tr!("Couldn't find the file for the theme {name}", name = name))?;
    fs::remove_file(&file).with_context(|| tr!("Couldn't remove {file}", file = file.display()))?;
    if state.imported_theme() == name {
        state.set_imported_theme("");
    }
    load(state);
    Ok(())
}

/// The theme called `name`, if it ships with Quadra or its file is still there.
pub fn find(name: &str) -> Option<ImportedTheme> {
    gallery().into_iter().find(|theme| theme.name == name)
}

fn theme_files() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder()) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case(THEME_EXTENSION))
        })
        .collect();
    files.sort();
    files
}

fn read_theme(file: &Path) -> anyhow::Result<ImportedTheme> {
    let size = fs::metadata(file)
        .with_context(|| tr!("Couldn't read {file}", file = file.display()))?
        .len();
    if size > LARGEST_THEME_FILE {
        return Err(anyhow!("{}", tr!("The file is too big to be a theme")));
    }
    let css = fs::read_to_string(file)
        .with_context(|| tr!("Couldn't read {file}", file = file.display()))?;
    let file_name = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    parse_theme(&file_name, &css).map_err(|problem| anyhow!(problem))
}

/// Reads the `--property: value;` declarations out of a theme file.
fn declarations(css: &str) -> Vec<(String, String)> {
    let mut without_comments = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        without_comments.push_str(&rest[..start]);
        rest = match rest[start..].find("*/") {
            Some(end) => &rest[start + end + 2..],
            None => "",
        };
    }
    without_comments.push_str(rest);

    let mut found = Vec::new();
    let mut value = String::new();
    let mut property: Option<String> = None;
    let mut quote: Option<char> = None;
    let mut depth = 0u32;
    let mut name = String::new();
    for character in without_comments.chars() {
        if let Some(open) = quote {
            value.push(character);
            if character == open {
                quote = None;
            }
            continue;
        }
        match (character, &property) {
            ('"' | '\'', Some(_)) => {
                quote = Some(character);
                value.push(character);
            }
            ('(', Some(_)) => {
                depth += 1;
                value.push(character);
            }
            (')', Some(_)) => {
                depth = depth.saturating_sub(1);
                value.push(character);
            }
            (':', None) if name.trim_start().starts_with("--") => {
                property = Some(name.trim().trim_start_matches("--").to_ascii_lowercase());
                value.clear();
            }
            (';' | '}', Some(_)) if depth == 0 => {
                if let Some(property) = property.take() {
                    found.push((property, value.trim().to_owned()));
                }
                value.clear();
                name.clear();
            }
            (_, Some(_)) => value.push(character),
            (';' | '{' | '}', None) => name.clear(),
            (_, None) => name.push(character),
        }
    }
    if let Some(property) = property {
        found.push((property, value.trim().to_owned()));
    }
    found
}

/// Splits `a, rgba(1, 2, 3, 0.5), b` at the commas outside parentheses.
fn split_top_level(value: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0u32, 0);
    for (index, character) in value.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(value[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(value[start..].trim());
    parts
}

fn unquoted(value: &str) -> &str {
    value.trim().trim_matches(|c| c == '"' || c == '\'').trim()
}

fn color(value: &str) -> Option<gdk::RGBA> {
    gdk::RGBA::parse(value.trim()).ok()
}

/// The CSS text for a colour, safe to place in a stylesheet.
fn css_color(color: &gdk::RGBA) -> String {
    format!(
        "rgba({}, {}, {}, {:.3})",
        (color.red() * 255.0).round(),
        (color.green() * 255.0).round(),
        (color.blue() * 255.0).round(),
        color.alpha()
    )
}

fn is_plain_font_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
}

fn is_background(value: &str) -> bool {
    let lowered = value.to_ascii_lowercase();
    let gradient = ["linear-gradient(", "radial-gradient(", "conic-gradient("]
        .iter()
        .any(|kind| lowered.starts_with(kind));
    let plain = !lowered.contains("url(")
        && !lowered.contains("image(")
        && !lowered.contains('{')
        && !lowered.contains('}')
        && !lowered.contains(';')
        && !lowered.contains('@');
    plain && (gradient || color(value).is_some())
}

pub fn parse_theme(file_name: &str, css: &str) -> Result<ImportedTheme, String> {
    let mut problems = Vec::new();
    let mut name = None;
    let mut colors: Vec<(String, gdk::RGBA)> = Vec::new();
    let mut radius = None;
    let mut font = None;
    let mut background = None;
    let mut scene = None;
    let mut palette = Vec::new();
    let mut understood = 0;

    for (property, value) in declarations(css) {
        let problem = |what: &str| format!("--{property}: {what}");
        match property.as_str() {
            "name" => {
                let value = unquoted(&value);
                if value.is_empty() || value.len() > 60 {
                    problems.push(problem(tr!("needs a name up to 60 characters long")));
                } else {
                    name = Some(value.to_owned());
                    understood += 1;
                }
            }
            "radius" => match value
                .trim()
                .trim_end_matches("px")
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|radius| (0.0..=LARGEST_RADIUS).contains(radius))
            {
                Some(parsed) => {
                    radius = Some(parsed);
                    understood += 1;
                }
                None => problems.push(problem(tr!("needs a size in pixels, like 12px"))),
            },
            "font" => {
                let value = unquoted(&value);
                if is_plain_font_name(value) {
                    font = Some(value.to_owned());
                    understood += 1;
                } else {
                    problems.push(problem(tr!("needs a plain font family name")));
                }
            }
            "background" => {
                if is_background(&value) {
                    background = Some(value.trim().to_owned());
                    understood += 1;
                } else {
                    problems.push(problem(tr!("needs a colour or a gradient")));
                }
            }
            "animation" => {
                let value = unquoted(&value).to_ascii_lowercase();
                if value != "none" {
                    scene = Some(value);
                }
                understood += 1;
            }
            "animation-colors" => {
                palette = split_top_level(&value)
                    .iter()
                    .filter_map(|part| color(part))
                    .take(MOST_PALETTE_COLORS)
                    .collect();
                understood += 1;
            }
            known if UNUSED_PROPERTIES.contains(&known) => understood += 1,
            other if COLOR_PROPERTIES.contains(&other) => match color(&value) {
                Some(parsed) => {
                    colors.push((other.to_owned(), parsed));
                    understood += 1;
                }
                None => problems.push(problem(tr!("isn't a colour Quadra understands"))),
            },
            _ => {}
        }
    }
    if understood == 0 {
        return Err(if problems.is_empty() {
            tr!("The file doesn't set any theme properties, like --window or --accent.").to_owned()
        } else {
            tr!(
                "None of its properties could be used: {value}",
                value = problems.join("; ")
            )
        });
    }

    let get = |wanted: &str| {
        colors
            .iter()
            .rev()
            .find(|(property, _)| property == wanted)
            .map(|(_, color)| *color)
    };
    let dark = get("window").is_none_or(|window| luminance(&window) < 0.5);
    let name = name.unwrap_or_else(|| file_name.to_owned());
    let css = stylesheet(&get, radius, font.as_deref(), background.as_deref());
    let swatch = Swatch {
        window: get("window").unwrap_or(if dark { DARK_WINDOW } else { LIGHT_WINDOW }),
        card: get("card").unwrap_or(get("window").unwrap_or(DARK_WINDOW)),
        accent: get("accent").unwrap_or(DEFAULT_ACCENT),
        text: get("text").unwrap_or(if dark { LIGHT_WINDOW } else { DARK_WINDOW }),
    };
    if palette.is_empty() {
        palette = vec![swatch.accent, swatch.text];
    }
    Ok(ImportedTheme {
        name,
        dark,
        css,
        swatch,
        scene,
        palette,
        problems,
    })
}

const DARK_WINDOW: gdk::RGBA = gdk::RGBA::new(0.12, 0.12, 0.12, 1.0);
const LIGHT_WINDOW: gdk::RGBA = gdk::RGBA::new(0.96, 0.96, 0.96, 1.0);
const DEFAULT_ACCENT: gdk::RGBA = gdk::RGBA::new(0.21, 0.52, 0.89, 1.0);

const COLOR_PROPERTIES: [&str; 19] = [
    "window",
    "card",
    "border",
    "strong-border",
    "text",
    "dimmed",
    "accent",
    "on-accent",
    "accent-text",
    "raised",
    "hovered",
    "pressed",
    "field",
    "dialog",
    "shade",
    "title-bar",
    "destructive",
    "success",
    "warning",
];

fn luminance(color: &gdk::RGBA) -> f32 {
    0.2126 * color.red() + 0.7152 * color.green() + 0.0722 * color.blue()
}

/// Translates a theme into libadwaita's named colours plus a few rules.
fn stylesheet(
    get: &impl Fn(&str) -> Option<gdk::RGBA>,
    radius: Option<f32>,
    font: Option<&str>,
    background: Option<&str>,
) -> String {
    let mut css = String::new();
    let mut define = |names: &[&str], value: Option<gdk::RGBA>| {
        if let Some(value) = value {
            for name in names {
                css.push_str(&format!("@define-color {name} {};\n", css_color(&value)));
            }
        }
    };

    let window = get("window");
    let text = get("text");
    define(
        &[
            "window_bg_color",
            "view_bg_color",
            "sidebar_bg_color",
            "secondary_sidebar_bg_color",
            "popover_bg_color",
            "thumbnail_bg_color",
        ],
        window,
    );
    define(
        &[
            "window_fg_color",
            "view_fg_color",
            "headerbar_fg_color",
            "sidebar_fg_color",
            "secondary_sidebar_fg_color",
            "card_fg_color",
            "popover_fg_color",
            "dialog_fg_color",
            "thumbnail_fg_color",
        ],
        text,
    );
    let title_bar = get("title-bar").or(window);
    define(
        &["headerbar_bg_color", "headerbar_backdrop_color"],
        title_bar,
    );
    define(&["card_bg_color"], get("card"));
    define(&["dialog_bg_color"], get("dialog").or(window));
    define(
        &["headerbar_border_color", "sidebar_border_color"],
        get("border"),
    );
    define(&["card_shade_color"], get("strong-border"));
    define(&["shade_color"], get("shade"));
    define(&["accent_bg_color"], get("accent"));
    define(&["accent_fg_color"], get("on-accent"));
    define(
        &["accent_color"],
        get("accent-text").or_else(|| get("accent")),
    );
    define(
        &["destructive_bg_color", "error_bg_color"],
        get("destructive"),
    );
    define(&["destructive_color", "error_color"], get("destructive"));
    define(&["success_bg_color", "success_color"], get("success"));
    define(&["warning_bg_color", "warning_color"], get("warning"));
    css.push_str("@define-color headerbar_shade_color rgba(0, 0, 0, 0);\n");
    css.push_str("@define-color headerbar_darker_shade_color rgba(0, 0, 0, 0);\n");
    css.push_str("@define-color sidebar_shade_color rgba(0, 0, 0, 0);\n");
    css.push_str("@define-color scrollbar_outline_color rgba(0, 0, 0, 0);\n");

    if let Some(radius) = radius {
        css.push_str(&format!(
            "button, entry, spinbutton, .card, .boxed-list, row, popover > contents {{ border-radius: {radius}px; }}\n"
        ));
    }
    if let Some(font) = font {
        css.push_str(&format!(
            "window, popover, tooltip {{ font-family: \"{font}\", sans-serif; }}\n"
        ));
    }
    if let Some(background) = background {
        css.push_str(&format!(
            ".quadra-backdrop {{ background: {background}; }}\n"
        ));
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    const AURORA: &str = r#"
    :root {
      --name: "Aurora";
      --window: #140d24;
      --card: rgba(255, 255, 255, 0.06);
      --text: #f4eefe;
      --accent: #ff5fa2;
      --on-accent: #24081c;
      --radius: 12px;
      --font: "Inter";
      --background: linear-gradient(135deg, #2b1552, #140d24 50%, #3b1036);
      --animation: aurora;
    }"#;

    fn parsed(css: &str) -> Result<ImportedTheme, String> {
        parse_theme("file", css)
    }

    #[test]
    fn reads_declarations_including_nested_commas() {
        let found = declarations(AURORA);
        assert!(found.contains(&("name".to_owned(), "\"Aurora\"".to_owned())));
        assert!(
            found
                .iter()
                .any(|(property, value)| property == "background"
                    && value.starts_with("linear-gradient(135deg, #2b1552"))
        );
    }

    #[test]
    fn ignores_comments() {
        let found = declarations(":root { /* --window: red; */ --text: #fff; }");
        assert_eq!(found, vec![("text".to_owned(), "#fff".to_owned())]);
    }

    #[test]
    fn translates_a_theme_into_named_colours() {
        let theme = parsed(AURORA).unwrap();
        assert_eq!(theme.name, "Aurora");
        assert!(theme.dark);
        assert!(theme.css.contains("@define-color window_bg_color"));
        assert!(theme.css.contains("@define-color accent_bg_color"));
        assert!(theme.css.contains("border-radius: 12px"));
        assert!(theme.css.contains("linear-gradient(135deg"));
        assert!(theme.problems.is_empty());
    }

    #[test]
    fn every_bundled_theme_parses_cleanly_and_has_its_own_name() {
        let themes = bundled();
        assert_eq!(themes.len(), BUNDLED.len());
        let mut names: Vec<_> = themes.iter().map(|theme| theme.name.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), BUNDLED.len());
        for theme in themes {
            assert!(
                theme.problems.is_empty(),
                "{}: {:?}",
                theme.name,
                theme.problems
            );
        }
    }

    #[test]
    fn reads_the_animation_and_its_colours() {
        let theme = parsed(
            ":root { --window: #000; --animation: Embers; --animation-colors: #ff0000, rgba(0, 255, 0, 0.5), blue; }",
        )
        .unwrap();
        assert_eq!(theme.scene.as_deref(), Some("embers"));
        assert_eq!(theme.palette.len(), 3);
        let plain = parsed(":root { --window: #000; --accent: #f00; --animation: none; }").unwrap();
        assert_eq!(plain.scene, None);
        assert_eq!(plain.palette.len(), 2);
    }

    #[test]
    fn falls_back_to_the_file_name() {
        let theme = parsed(":root { --window: #ffffff; }").unwrap();
        assert_eq!(theme.name, "file");
        assert!(!theme.dark);
    }

    #[test]
    fn rejects_files_with_nothing_usable() {
        assert!(parsed("body { color: red; }").is_err());
    }

    #[test]
    fn refuses_backgrounds_that_load_files_or_break_out() {
        assert!(!is_background("url(file:///etc/passwd)"));
        assert!(!is_background("red; } * { color: blue"));
        assert!(!is_background("linear-gradient(red, blue); } x {"));
        assert!(is_background("linear-gradient(red, blue)"));
    }

    #[test]
    fn refuses_font_names_that_could_inject_css() {
        assert!(!is_plain_font_name("x\"; } * { display: none; } a { b: \""));
        assert!(is_plain_font_name("JetBrains Mono"));
    }
}
