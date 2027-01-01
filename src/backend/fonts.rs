//! Fonts imported for Quadra's own interface (not the game's fonts).

use crate::i18n::tr;
use crate::state::AppState;
use anyhow::{Context, anyhow};
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

const FONT_EXTENSIONS: [&str; 2] = ["ttf", "otf"];
const LARGEST_FONT_FILE: u64 = 40 * 1024 * 1024;
const FAMILY_NAME: u16 = 1;
const TYPOGRAPHIC_FAMILY_NAME: u16 = 16;

thread_local! {
    /// Imported font families and the files they came from.
    static FONTS: RefCell<Vec<(String, PathBuf)>> = const { RefCell::new(Vec::new()) };
}

pub fn folder() -> PathBuf {
    glib::user_config_dir().join("quadra").join("fonts")
}

pub fn load(state: &AppState) {
    let font_map = pangocairo::FontMap::default();
    let fonts: Vec<(String, PathBuf)> = font_files()
        .into_iter()
        .filter_map(|file| match register(&font_map, &file) {
            Ok(family) => Some((family, file)),
            Err(error) => {
                eprintln!("Couldn't use the font {}: {error:#}", file.display());
                None
            }
        })
        .collect();
    let mut families: Vec<String> = fonts.iter().map(|(family, _)| family.clone()).collect();
    families.dedup();
    FONTS.with(|known| *known.borrow_mut() = fonts);
    state.set_imported_fonts(families);
}

pub fn import(state: &AppState, file: &Path) -> anyhow::Result<()> {
    let family = family_in(file)?;
    let file_name = file.file_name().context(tr!("The font file has no name"))?;
    fs::create_dir_all(folder()).context(tr!("Couldn't make Quadra's fonts folder"))?;
    fs::copy(file, folder().join(file_name)).context(tr!("Couldn't copy the font"))?;
    load(state);
    state.set_ui_font(family);
    Ok(())
}

pub fn remove(state: &AppState, family: &str) -> anyhow::Result<()> {
    let files: Vec<PathBuf> = FONTS.with(|known| {
        known
            .borrow()
            .iter()
            .filter(|(known_family, _)| known_family == family)
            .map(|(_, file)| file.clone())
            .collect()
    });
    if files.is_empty() {
        return Err(anyhow!(
            "{}",
            tr!(
                "Couldn't find the file for the font {family}",
                family = family
            )
        ));
    }
    for file in files {
        fs::remove_file(&file)
            .with_context(|| tr!("Couldn't remove {file}", file = file.display()))?;
    }
    if state.ui_font() == family {
        state.set_ui_font("");
    }
    // Pango can't unregister a font within a session; the family stays
    // available until Quadra restarts, but it is gone from the list.
    load(state);
    Ok(())
}

fn font_files() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder()) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    FONT_EXTENSIONS
                        .iter()
                        .any(|known| extension.eq_ignore_ascii_case(known))
                })
        })
        .collect();
    files.sort();
    files
}

fn register(font_map: &pango::FontMap, file: &Path) -> anyhow::Result<String> {
    let family = family_in(file)?;
    font_map
        .add_font_file(file)
        .with_context(|| tr!("Pango couldn't load {file}", file = file.display()))?;
    Ok(family)
}

fn family_in(file: &Path) -> anyhow::Result<String> {
    let size = fs::metadata(file)
        .with_context(|| tr!("Couldn't read {file}", file = file.display()))?
        .len();
    if size > LARGEST_FONT_FILE {
        return Err(anyhow!("{}", tr!("The font file is too big")));
    }
    let bytes =
        fs::read(file).with_context(|| tr!("Couldn't read {file}", file = file.display()))?;
    let face =
        ttf_parser::Face::parse(&bytes, 0).context(tr!("It isn't a font Quadra can read"))?;
    let names = face.names();
    let named = |wanted: u16| {
        names
            .into_iter()
            .filter(|name| name.name_id == wanted && name.is_unicode())
            .find_map(|name| name.to_string())
    };
    named(TYPOGRAPHIC_FAMILY_NAME)
        .or_else(|| named(FAMILY_NAME))
        .filter(|family| !family.trim().is_empty())
        .ok_or_else(|| anyhow!("{}", tr!("The font has no family name")))
}
