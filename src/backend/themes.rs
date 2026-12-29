use crate::components::built_in_themes::built_in;
use crate::components::color_choice::choose_imported_theme;
use crate::components::imported_theme::{ImportedTheme, parse_theme};
use crate::components::palette::background_is_replaced;
use crate::components::style::Look;
use crate::components::theme_backdrop::lights_of;
use crate::state::{AppState, Choice, ImportedThemes, Theme};
use crate::utils::config_directory;
use anyhow::{Context, anyhow, ensure};
use iced::Color;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const THEME_EXTENSION: &str = "css";
const LARGEST_THEME_FILE: u64 = 256 * 1024;

pub fn folder() -> PathBuf {
    config_directory().join("quadra").join("themes")
}

pub fn load(state: &AppState) {
    let themes = theme_files(&folder())
        .into_iter()
        .filter_map(|file| match read_theme(&file) {
            Ok(theme) => {
                for problem in &theme.problems {
                    eprintln!("Theme {} skipped {problem}", file.display());
                }
                Some(theme)
            }
            Err(error) => {
                eprintln!("Couldn't use the theme {}: {error:#}", file.display());
                None
            }
        })
        .collect();
    state.set_imported_themes(ImportedThemes(Rc::new(themes)));
}

#[derive(Debug, Clone)]
pub enum Importing {
    New,
    Replacing,
}

pub fn has_another_called_the_same(file: &Path) -> Option<String> {
    let theme = read_theme(file).ok()?;
    let (kept, name) = kept_themes(&folder())
        .into_iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(&theme.name))?;
    let is_the_same = fs::read(&kept).ok()? == fs::read(file).ok()?;
    let is_that_file = kept.canonicalize().ok()? == file.canonicalize().ok()?;
    (!is_the_same && !is_that_file).then_some(name)
}

fn kept_themes(folder: &Path) -> Vec<(PathBuf, String)> {
    theme_files(folder)
        .into_iter()
        .filter_map(|kept| read_theme(&kept).ok().map(|theme| (kept, theme.name)))
        .collect()
}

fn replace(folder: &Path, file: &Path) -> anyhow::Result<String> {
    let theme = read_theme(file)?;
    let (kept, name) = kept_themes(folder)
        .into_iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(&theme.name))
        .context("The theme to replace is gone")?;
    let contents = fs::read(file).context("Couldn't read the theme")?;
    let unfinished = kept.with_extension("css.partial");
    fs::write(&unfinished, contents).context("Couldn't write the theme")?;
    fs::rename(&unfinished, &kept).context("Couldn't replace the theme")?;
    Ok(read_theme(&kept).map_or(name, |theme| theme.name))
}

pub fn import(state: &AppState, file: &Path, importing: &Importing) -> anyhow::Result<()> {
    let taken: Vec<String> = Theme::ALL
        .iter()
        .map(|theme| theme.label().to_owned())
        .collect();
    let name = match importing {
        Importing::New => copy_into(&folder(), file, &taken)?,
        Importing::Replacing => replace(&folder(), file)?,
    };
    load(state);
    choose_imported_theme(state, &name);
    Ok(())
}

fn copy_into(folder: &Path, file: &Path, taken: &[String]) -> anyhow::Result<String> {
    let theme = read_theme(file)?;
    fs::create_dir_all(folder).context("Couldn't make Quadra's themes folder")?;
    let source = file.canonicalize()?;
    if source.parent() == Some(folder.canonicalize()?.as_path()) {
        return Ok(theme.name);
    }
    let contents = fs::read_to_string(file).context("Couldn't read the theme")?;
    let kept = kept_themes(folder);
    let same = kept
        .iter()
        .find(|(kept, _)| fs::read_to_string(kept).is_ok_and(|kept| kept == contents));
    if let Some((_, name)) = same {
        return Ok(name.clone());
    }
    let name = free_name(&theme.name, |name| {
        let mut names = taken.iter().chain(kept.iter().map(|(_, name)| name));
        names.any(|taken| taken.eq_ignore_ascii_case(name))
    });
    if name == theme.name {
        write_new(folder, &name, &contents)?;
        return Ok(name);
    }
    let renamed = format!(
        "{contents}\n:root {{\n  --name: \"{}\";\n}}\n",
        cleaned(&name)
    );
    write_new(folder, &name, &renamed)?;
    Ok(cleaned(&name))
}

fn write_new(folder: &Path, name: &str, css: &str) -> anyhow::Result<()> {
    fs::create_dir_all(folder).context("Couldn't make Quadra's themes folder")?;
    let file_name = free_name(&file_name_for(name), |stem| {
        folder.join(format!("{stem}.{THEME_EXTENSION}")).exists()
    });
    let file = folder.join(format!("{file_name}.{THEME_EXTENSION}"));
    let mut created = fs::File::create_new(&file)
        .with_context(|| format!("Couldn't create {}", file.display()))?;
    Ok(created.write_all(css.as_bytes())?)
}

pub fn save(state: &AppState, name: &str, look: &Look) -> anyhow::Result<()> {
    let name = cleaned(name);
    ensure!(!name.is_empty(), "Give the theme a name with letters");
    let imported = state.imported_themes();
    let taken: Vec<&str> = Theme::ALL
        .iter()
        .map(|theme| theme.label())
        .chain(imported.0.iter().map(|theme| theme.name.as_str()))
        .collect();
    let name = free_name(&name, |name| {
        taken.iter().any(|taken| taken.eq_ignore_ascii_case(name))
    });
    let theme = imported
        .named(&state.imported_theme())
        .unwrap_or_else(|| built_in(state.theme()));
    let css = css_of(
        &name,
        look,
        &scenery_of(theme, look, background_is_replaced(state)),
    );
    write_new(&folder(), &name, &css)?;
    load(state);
    choose_imported_theme(state, &name);
    Ok(())
}

fn cleaned(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|character| !"\"';{}*/".contains(*character) && !character.is_control())
        .collect();
    kept.trim().to_owned()
}

fn css_color(color: Color) -> String {
    let [red, green, blue, _] = color.into_rgba8();
    let opacity = (color.a * 1000.0).round() / 1000.0;
    format!("rgba({red}, {green}, {blue}, {opacity})")
}

fn scenery_of(theme: &ImportedTheme, look: &Look, is_recolored: bool) -> Vec<(String, String)> {
    let recolored = |(property, value): &(String, String)| {
        let value = match property.as_str() {
            "background" => return None,
            "pattern" if value == "lines" => return None,
            "pattern-color" => css_color(Color {
                a: theme.pattern_color.a,
                ..look.text
            }),
            "animation-colors" => lights_of(look).map(css_color).join(", "),
            _ => value.clone(),
        };
        Some((property.clone(), value))
    };
    if is_recolored {
        theme.scenery.iter().filter_map(recolored).collect()
    } else {
        theme.scenery.clone()
    }
}

fn free_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    (1..)
        .map(|number| match number {
            1 => name.to_owned(),
            number => format!("{name} {number}"),
        })
        .find(|name| !is_taken(name))
        .unwrap_or_default()
}

fn file_name_for(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == ' ' {
                character
            } else {
                '-'
            }
        })
        .collect();
    safe.to_lowercase()
}

fn css_of(name: &str, look: &Look, scenery: &[(String, String)]) -> String {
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
        css.push_str(&format!("  --{property}: {};\n", css_color(color)));
    }
    for (property, value) in scenery {
        css.push_str(&format!("  --{property}: {value};\n"));
    }
    css.push_str(&format!("  --radius: {}px;\n}}\n", look.radius));
    css
}

pub fn remove(state: &AppState, name: &str) -> anyhow::Result<()> {
    let file = theme_files(&folder())
        .into_iter()
        .find(|file| read_theme(file).is_ok_and(|theme| theme.name == name))
        .with_context(|| format!("Couldn't find the file for the theme {name}"))?;
    fs::remove_file(&file).with_context(|| format!("Couldn't remove {}", file.display()))?;
    if state.imported_theme() == name {
        state.set_imported_theme("");
    }
    load(state);
    Ok(())
}

fn theme_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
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
        .with_context(|| format!("Couldn't read {}", file.display()))?
        .len();
    ensure!(
        size <= LARGEST_THEME_FILE,
        "The file is too big to be a theme"
    );
    let css =
        fs::read_to_string(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let file_name = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    parse_theme(&file_name, &css).map_err(|problem| anyhow!(problem))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::palette::{shuffled, worked_out};

    #[test]
    fn a_saved_theme_loads_back_with_the_same_colors() {
        for random in 0..50_u64 {
            let colors = shuffled(random.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let look = worked_out(colors, Look::fallback(true));
            let theme = parse_theme("file", &css_of("Mine", &look, &[])).unwrap();
            assert!(theme.problems.is_empty(), "{:?}", theme.problems);
            assert_eq!(theme.name, "Mine");
            assert_eq!(theme.look.window, colors.background);
            assert_eq!(theme.look.accent, colors.accent);
            assert_eq!(theme.look.surface.into_rgba8(), look.surface.into_rgba8());
            assert_eq!(theme.look.text.into_rgba8(), look.text.into_rgba8());
        }
    }

    #[test]
    fn names_never_overwrite_or_leave_the_folder() {
        let is_taken = |name: &str| ["Mine", "Mine 2"].contains(&name);
        assert_eq!(free_name("Mine", is_taken), "Mine 3");
        assert_eq!(free_name("New", is_taken), "New");
        assert_eq!(file_name_for("../../Evil/Theme"), "------evil-theme");
        assert_eq!(cleaned("a\"; } */ b"), "a   b");
        assert_eq!(cleaned(" AC/DC's "), "ACDCs");
    }

    #[test]
    fn importing_never_replaces_a_theme_someone_has() {
        let place = std::env::temp_dir().join(format!("quadra-themes-{}", std::process::id()));
        let folder = place.join("kept");
        fs::create_dir_all(&folder).unwrap();
        let mine = ":root { --name: \"Sunset\"; --window: #101010; }";
        fs::write(folder.join("sunset.css"), mine).unwrap();
        let theirs = place.join("sunset.css");
        fs::write(&theirs, ":root { --name: \"Sunset\"; --window: #202020; }").unwrap();

        assert_eq!(copy_into(&folder, &theirs, &[]).unwrap(), "Sunset 2");
        assert_eq!(fs::read_to_string(folder.join("sunset.css")).unwrap(), mine);
        assert_eq!(replace(&folder, &theirs).unwrap(), "Sunset");
        let theirs_now = fs::read_to_string(folder.join("sunset.css")).unwrap();
        assert_eq!(theirs_now, fs::read_to_string(&theirs).unwrap());
        assert_eq!(copy_into(&folder, &theirs, &[]).unwrap(), "Sunset");
        fs::write(folder.join("sunset.css"), mine).unwrap();
        let own = folder.join("sunset.css");
        assert_eq!(copy_into(&folder, &own, &[]).unwrap(), "Sunset");
        assert_eq!(fs::read_to_string(&own).unwrap(), mine);
        let names: Vec<String> = theme_files(&folder)
            .iter()
            .map(|file| read_theme(file).unwrap().name)
            .collect();
        fs::remove_dir_all(&place).unwrap();
        assert_eq!(names, ["Sunset 2", "Sunset"]);
    }

    #[test]
    fn a_saved_theme_keeps_its_font_and_pattern() {
        let theme = built_in(Theme::GridDark);
        for is_recolored in [false, true] {
            let css = css_of(
                "Mine",
                &theme.look,
                &scenery_of(theme, &theme.look, is_recolored),
            );
            let saved = parse_theme("file", &css).unwrap();
            assert!(saved.problems.is_empty(), "{:?}", saved.problems);
            assert_eq!(saved.pattern, theme.pattern);
            assert_eq!(saved.look.font, theme.look.font);
            assert_eq!(saved.look.dark, theme.look.dark);
        }
    }
}
