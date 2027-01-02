use super::animations;
use crate::components::look::Look;
use crate::components::palette::{Color, background_is_replaced, mix, pole_of};
use crate::i18n::tr;
use crate::state::{AppState, NIGHT_THEME};
use anyhow::{Context, anyhow, ensure};
use gtk::glib;
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const THEME_EXTENSION: &str = "css";
const LARGEST_THEME_FILE: u64 = 256 * 1024;
const LARGEST_RADIUS: f32 = 48.0;
const LONGEST_NAME: usize = 60;
const MOST_ANIMATION_COLORS: usize = 3;
const DEFAULT_PATTERN_OPACITY: f32 = 0.08;

thread_local! {
    static KNOWN: RefCell<Option<Rc<Vec<Theme>>>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Grid,
    Lines,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub look: Look,
    pub background: Option<String>,
    pub pattern: Option<Pattern>,
    pub pattern_color: Color,
    pub animation: Option<String>,
    pub animation_colors: Vec<Color>,
    pub problems: Vec<String>,
}

const BUNDLED: [&str; 14] = [
    include_str!("../../data/themes/grid-light.css"),
    include_str!("../../data/themes/grid-dark.css"),
    include_str!("../../data/themes/monochrome.css"),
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

pub fn bundled() -> Vec<Theme> {
    BUNDLED
        .iter()
        .filter_map(|css| parse_theme("", css).ok())
        .collect()
}

pub fn gallery() -> Rc<Vec<Theme>> {
    KNOWN.with_borrow_mut(|known| {
        known
            .get_or_insert_with(|| Rc::new(with_theme_files(bundled())))
            .clone()
    })
}

fn with_theme_files(mut themes: Vec<Theme>) -> Vec<Theme> {
    for theme in theme_files()
        .iter()
        .filter_map(|file| read_theme(file).ok())
    {
        themes.retain(|known| known.name != theme.name);
        themes.push(theme);
    }
    themes
}

pub fn shown(state: &AppState) -> Theme {
    find(&state.theme())
        .or_else(|| find(NIGHT_THEME))
        .unwrap_or_else(|| theme_looking_like(NIGHT_THEME, Look::fallback(true)))
}

fn theme_looking_like(name: &str, look: Look) -> Theme {
    Theme {
        name: name.to_owned(),
        background: None,
        pattern: None,
        pattern_color: look.text.with_alpha(DEFAULT_PATTERN_OPACITY),
        animation: None,
        animation_colors: Vec::new(),
        problems: Vec::new(),
        look,
    }
}

pub fn folder() -> PathBuf {
    glib::user_config_dir().join("quadra").join("themes")
}

pub fn load(state: &AppState) {
    KNOWN.set(None);
    let names = theme_files()
        .into_iter()
        .filter_map(|file| match read_theme(&file) {
            Ok(theme) => {
                for problem in &theme.problems {
                    eprintln!("Theme {} skipped {problem}", file.display());
                }
                Some(theme.name)
            }
            Err(error) => {
                eprintln!("Couldn't use the theme {}: {error:#}", file.display());
                None
            }
        })
        .collect::<Vec<_>>();
    state.set_imported_themes(names);
}

pub fn import(state: &AppState, file: &Path) -> anyhow::Result<String> {
    let theme = read_theme(file)?;
    let file_name = name_once_imported(file).context(tr!("The theme file has no name"))?;
    fs::create_dir_all(folder()).context(tr!("Couldn't make Quadra's themes folder"))?;
    fs::copy(file, folder().join(file_name)).context(tr!("Couldn't copy the theme"))?;
    load(state);
    Ok(theme.name)
}

fn name_once_imported(file: &Path) -> Option<PathBuf> {
    let name = Path::new(file.file_name()?);
    Some(if is_theme_file(name) {
        name.to_owned()
    } else {
        name.with_extension(THEME_EXTENSION)
    })
}

fn is_theme_file(file: &Path) -> bool {
    file.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(THEME_EXTENSION))
}

pub fn save(state: &AppState, typed_name: &str) -> anyhow::Result<String> {
    let name = cleaned(typed_name);
    ensure!(
        !name.is_empty(),
        "{}",
        tr!("Give the theme a name with letters")
    );
    let known = gallery();
    let name = free_name(&name, |name| {
        known
            .iter()
            .any(|theme| theme.name.eq_ignore_ascii_case(name))
    });
    let look = Look::of(state);
    let scenery = scenery_of(&shown(state), &look, background_is_replaced(state));
    write_new(&name, &css_of(&name, &look, &scenery))?;
    load(state);
    Ok(name)
}

pub fn remove(state: &AppState, name: &str) -> anyhow::Result<()> {
    let file = theme_files()
        .into_iter()
        .find(|file| read_theme(file).is_ok_and(|theme| theme.name == name))
        .with_context(|| tr!("Couldn't find the file for the theme {name}", name = name))?;
    fs::remove_file(&file).with_context(|| tr!("Couldn't remove {file}", file = file.display()))?;
    load(state);
    if state.theme() == name && find(name).is_none() {
        state.set_theme(NIGHT_THEME);
    }
    Ok(())
}

pub fn find(name: &str) -> Option<Theme> {
    gallery().iter().find(|theme| theme.name == name).cloned()
}

fn write_new(name: &str, css: &str) -> anyhow::Result<()> {
    fs::create_dir_all(folder()).context(tr!("Couldn't make Quadra's themes folder"))?;
    let file_of = |stem: &str| folder().join(format!("{stem}.{THEME_EXTENSION}"));
    let file = file_of(&free_name(&file_name_for(name), |stem| {
        file_of(stem).exists()
    }));
    fs::File::create_new(&file)
        .and_then(|mut created| created.write_all(css.as_bytes()))
        .with_context(|| tr!("Couldn't write {file}", file = file.display()))
}

fn cleaned(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|character| !"\"';{}*/".contains(*character) && !character.is_control())
        .take(LONGEST_NAME)
        .collect();
    kept.trim().to_owned()
}

fn free_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    (1..)
        .map(|number| match number {
            1 => name.to_owned(),
            number => {
                let suffix = format!(" {number}");
                let room = LONGEST_NAME.saturating_sub(suffix.len());
                let start: String = name.chars().take(room).collect();
                format!("{}{suffix}", start.trim_end())
            }
        })
        .find(|name| !is_taken(name))
        .unwrap_or_default()
}

fn file_name_for(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_alphanumeric() || character == ' ' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .to_lowercase()
}

fn scenery_of(theme: &Theme, look: &Look, is_recolored: bool) -> Vec<(&'static str, String)> {
    let mut scenery = Vec::new();
    if let Some(background) = theme.background.as_ref().filter(|_| !is_recolored) {
        scenery.push(("background", background.clone()));
    }
    match theme.pattern {
        Some(Pattern::Grid) => {
            let opacity = theme.pattern_color.a;
            let color = if is_recolored {
                look.text.with_alpha(opacity)
            } else {
                theme.pattern_color
            };
            scenery.push(("pattern", "grid".to_owned()));
            scenery.push(("pattern-color", color.css()));
        }
        Some(Pattern::Lines) if !is_recolored => scenery.push(("pattern", "lines".to_owned())),
        _ => {}
    }
    if let Some(animation) = &theme.animation {
        let colors = if is_recolored {
            look.animation_lights().to_vec()
        } else {
            theme.animation_colors.clone()
        };
        scenery.push(("animation", animation.clone()));
        let colors: Vec<String> = colors.into_iter().map(Color::css).collect();
        if !colors.is_empty() {
            scenery.push(("animation-colors", colors.join(", ")));
        }
    }
    scenery
}

fn css_of(name: &str, look: &Look, scenery: &[(&'static str, String)]) -> String {
    let colors = [
        ("window", look.window),
        ("surface", look.surface),
        ("dialog", look.dialog),
        ("field", look.field),
        ("raised", look.raised),
        ("hovered", look.hovered),
        ("pressed", look.pressed),
        ("border", look.border),
        ("strong-border", look.strong_border),
        ("shade", look.shade),
        ("text", look.text),
        ("dimmed", look.dimmed),
        ("accent", look.accent),
        ("on-accent", look.on_accent),
        ("accent-text", look.accent_text),
        ("success", look.success),
        ("warning", look.warning),
        ("destructive", look.destructive),
    ];
    let mut css = format!(":root {{\n  --name: \"{name}\";\n");
    for (property, color) in colors {
        css.push_str(&format!("  --{property}: {};\n", color.css()));
    }
    for (property, value) in scenery {
        css.push_str(&format!("  --{property}: {value};\n"));
    }
    for (property, font) in [("font", &look.font), ("mono-font", &look.mono_font)] {
        if let Some(font) = font {
            css.push_str(&format!("  --{property}: \"{font}\";\n"));
        }
    }
    css.push_str(&format!("  --radius: {}px;\n}}\n", look.radius));
    css
}

fn theme_files() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder()) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| is_theme_file(path))
        .collect();
    files.sort();
    files
}

fn read_theme(file: &Path) -> anyhow::Result<Theme> {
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
    plain && (gradient || Color::parse(value).is_some())
}

pub fn parse_theme(file_name: &str, css: &str) -> Result<Theme, String> {
    let mut problems = Vec::new();
    let mut name = None;
    let mut colors: Vec<(String, Color)> = Vec::new();
    let mut radius = None;
    let mut font = None;
    let mut background = None;
    let mut mono_font = None;
    let mut pattern = None;
    let mut pattern_color = None;
    let mut animation = None;
    let mut animation_colors = Vec::new();
    let mut understood = 0;

    for (property, value) in declarations(css) {
        let problem = |what: &str| format!("--{property}: {what}");
        match property.as_str() {
            "name" => {
                let value = unquoted(&value);
                if value.is_empty() || value.chars().count() > LONGEST_NAME {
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
            "font" | "mono-font" => {
                let value = unquoted(&value);
                if is_plain_font_name(value) {
                    let chosen = if property == "font" {
                        &mut font
                    } else {
                        &mut mono_font
                    };
                    *chosen = Some(value.to_owned());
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
                if animations::is_plain_name(&value) {
                    animation = Some(value).filter(|name| name != "none");
                    understood += 1;
                } else {
                    problems.push(problem(tr!("needs the name of an animation")));
                }
            }
            "animation-colors" => {
                let parts = split_top_level(&value);
                let parsed: Vec<Color> =
                    parts.iter().filter_map(|part| Color::parse(part)).collect();
                if parsed.len() < parts.len() {
                    problems.push(problem(tr!("isn't a colour Quadra understands")));
                }
                if !parsed.is_empty() {
                    animation_colors = parsed;
                    animation_colors.truncate(MOST_ANIMATION_COLORS);
                    understood += 1;
                }
            }
            "pattern" => {
                pattern = match unquoted(&value).to_ascii_lowercase().as_str() {
                    "grid" => Some(Pattern::Grid),
                    "lines" => Some(Pattern::Lines),
                    _ => None,
                };
                understood += 1;
            }
            "pattern-color" => match Color::parse(&value) {
                Some(parsed) => {
                    pattern_color = Some(parsed);
                    understood += 1;
                }
                None => problems.push(problem(tr!("isn't a colour Quadra understands"))),
            },
            other if COLOR_PROPERTIES.contains(&other) => match Color::parse(&value) {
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

    let look = look_from(&colors, radius, font, mono_font);
    Ok(Theme {
        name: name.unwrap_or_else(|| file_name.to_owned()),
        background,
        pattern,
        pattern_color: pattern_color.unwrap_or(look.text.with_alpha(DEFAULT_PATTERN_OPACITY)),
        animation,
        animation_colors,
        problems,
        look,
    })
}

const COLOR_PROPERTIES: [&str; 20] = [
    "window",
    "surface",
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

const CARD_ON_LIGHT: Color = Color::WHITE;
const CARD_ON_DARK: Color = Color::WHITE.with_alpha(0.08);

fn look_from(
    colors: &[(String, Color)],
    radius: Option<f32>,
    font: Option<String>,
    mono_font: Option<String>,
) -> Look {
    let declared = |wanted: &str| {
        colors
            .iter()
            .rev()
            .find(|(property, _)| property == wanted)
            .map(|(_, color)| *color)
    };
    let dark = declared("window").is_none_or(|window| pole_of(window) == Color::WHITE);
    let base = Look::fallback(dark);
    let window = declared("window").unwrap_or(base.window);
    let text = declared("text").unwrap_or(base.text);
    let accent = declared("accent").unwrap_or(base.accent);
    let toward_text = |amount| mix(window, text, amount);
    let card = declared("card").unwrap_or(if dark { CARD_ON_DARK } else { CARD_ON_LIGHT });
    let title_bar = declared("title-bar").unwrap_or_else(|| toward_text(0.04));
    let surface = declared("surface").unwrap_or(if title_bar.a == 1.0 {
        title_bar
    } else {
        mix(window, card.with_alpha(1.0), card.a)
    });

    Look {
        window,
        surface: surface.with_alpha(1.0),
        border: declared("border").unwrap_or(base.border),
        strong_border: declared("strong-border").unwrap_or(base.strong_border),
        text,
        dimmed: declared("dimmed").unwrap_or_else(|| toward_text(0.6)),
        accent,
        on_accent: declared("on-accent").unwrap_or_else(|| pole_of(accent)),
        accent_text: declared("accent-text").unwrap_or(accent),
        raised: declared("raised").unwrap_or(base.raised),
        hovered: declared("hovered").unwrap_or(base.hovered),
        pressed: declared("pressed").unwrap_or(base.pressed),
        field: declared("field").unwrap_or(base.field),
        dialog: declared("dialog").unwrap_or_else(|| toward_text(0.07)),
        shade: declared("shade").unwrap_or(base.shade),
        destructive: declared("destructive").unwrap_or(base.destructive),
        success: declared("success").unwrap_or(base.success),
        warning: declared("warning").unwrap_or(base.warning),
        radius: radius.unwrap_or(base.radius),
        font,
        mono_font,
        ..base
    }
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

    fn parsed(css: &str) -> Result<Theme, String> {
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
    fn reads_a_theme_into_a_look() {
        let theme = parsed(AURORA).unwrap();
        assert_eq!(theme.name, "Aurora");
        assert!(theme.look.dark);
        assert_eq!(theme.look.window.hex(), "#140d24");
        assert_eq!(theme.look.accent.hex(), "#ff5fa2");
        assert_eq!(theme.look.radius, 12.0);
        assert_eq!(theme.look.font.as_deref(), Some("Inter"));
        assert!(theme.background.unwrap().starts_with("linear-gradient"));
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
    fn bundled_themes_only_name_animations_that_exist() {
        for theme in bundled() {
            if let Some(animation) = &theme.animation {
                assert!(
                    animations::source(animation).is_some(),
                    "{}: {animation}",
                    theme.name
                );
            }
        }
    }

    #[test]
    fn reads_the_animation_and_its_colours() {
        let theme = parsed(
            ":root { --window: #000; --animation: Embers; --animation-colors: #ff0000, rgba(0, 255, 0, 0.5), blue; }",
        )
        .unwrap();
        assert_eq!(theme.animation.as_deref(), Some("embers"));
        assert_eq!(theme.animation_colors.len(), 3);
        let plain = parsed(":root { --window: #000; --accent: #f00; --animation: none; }").unwrap();
        assert_eq!(plain.animation, None);
        assert_eq!(plain.animation_colors.len(), 0);
    }

    #[test]
    fn falls_back_to_the_file_name() {
        let theme = parsed(":root { --window: #ffffff; }").unwrap();
        assert_eq!(theme.name, "file");
        assert!(!theme.look.dark);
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

    #[test]
    fn a_saved_theme_reads_back_with_the_same_colors() {
        let theme = bundled().into_iter().find(|it| it.name == "Ember").unwrap();
        let css = css_of("Mine", &theme.look, &scenery_of(&theme, &theme.look, false));
        let saved = parsed(&css).unwrap();
        assert_eq!(saved.name, "Mine");
        assert_eq!(saved.look, theme.look);
        assert_eq!(saved.animation, theme.animation);
        assert!(saved.problems.is_empty(), "{:?}", saved.problems);
    }

    #[test]
    fn a_name_cannot_break_out_of_the_theme_file() {
        assert_eq!(cleaned(" My \"theme\"; } * { "), "My theme");
        assert_eq!(file_name_for("../Night Sky"), "---night sky");
    }

    #[test]
    fn a_numbered_name_is_never_too_long_to_read_back() {
        let longest = "é".repeat(LONGEST_NAME);
        let free = free_name(&longest, |name| name == longest || name.ends_with(" 2"));
        assert_eq!(free.chars().count(), LONGEST_NAME);
        assert!(free.ends_with(" 3"));
        let look = Look::fallback(true);
        assert_eq!(parsed(&css_of(&free, &look, &[])).unwrap().name, free);
    }

    #[test]
    fn an_imported_file_always_gets_listed_as_a_theme() {
        for (file, imported) in [
            ("/a/night.css", "night.css"),
            ("/a/night.CSS", "night.CSS"),
            ("/a/night.txt", "night.css"),
            ("/a/night", "night.css"),
        ] {
            let name = name_once_imported(Path::new(file)).unwrap();
            assert_eq!(name, Path::new(imported));
            assert!(is_theme_file(&name));
        }
    }

    #[test]
    fn an_animation_name_cannot_break_out_of_the_theme_file() {
        let theme =
            parsed(":root { --window: #000; --animation: \"x; } * { color: red\"; }").unwrap();
        assert_eq!(theme.animation, None);
        assert_eq!(theme.problems.len(), 1);
    }

    #[test]
    fn scenery_colors_that_are_no_colors_are_reported() {
        let theme = parsed(
            ":root { --window: #000; --pattern-color: #fff; --pattern-color: nope; --animation-colors: #f00, nope; }",
        )
        .unwrap();
        assert_eq!(theme.problems.len(), 2);
        assert_eq!(theme.pattern_color, Color::WHITE);
        assert_eq!(theme.animation_colors.len(), 1);
    }
}
