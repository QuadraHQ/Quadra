mod content_files;
mod crash_guard;
mod cursor_presets;
mod custom_font;
mod folder_overlay;
mod icon_font;
mod icons;
mod quadra_logo;
mod settings;
mod sound_presets;

pub use cursor_presets::arrow_of as cursor_arrow;
pub use settings::ModSettings;

use super::{paths, roblox};
use crate::state::Client;
use anyhow::Context;
use content_files::ContentFiles;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const CONTENT_INSIDE_APP: &str = "Contents/Resources/content";
const EXTRA_CONTENT_INSIDE_APP: &str = "Contents/Resources/ExtraContent";

pub fn prepare(settings: &ModSettings) -> anyhow::Result<()> {
    let Some(release) = roblox::installed_release(Client::Player) else {
        return Ok(());
    };
    let app = roblox::app_path(Client::Player);
    let content = app.join(CONTENT_INSIDE_APP);
    if !content.is_dir() {
        return Ok(());
    }

    let mut files = open_clean(content, &paths::mods_backup_directory(), &release.version)?;
    let mut extra_files = open_clean(
        app.join(EXTRA_CONTENT_INSIDE_APP),
        &paths::extra_mods_backup_directory(),
        &release.version,
    )?;

    report(
        "death sound",
        sound_presets::apply_death_sound(&mut files, settings),
    );
    report(
        "classic movement sounds",
        sound_presets::apply_old_character_sounds(&mut files, settings),
    );
    report("cursors", cursor_presets::apply(&mut files, settings));
    report("font", custom_font::apply(&mut files, settings));
    report(
        "icons",
        icons::apply(&mut files, &mut extra_files, settings),
    );
    if settings.custom_mods {
        report(
            "modifications folder",
            folder_overlay::apply(&mut files, &paths::mods_directory()),
        );
    }
    for files in [files, extra_files] {
        files.finish().context("Couldn't record the applied mods")?;
    }

    crash_guard::begin_session(&paths::mods_directory());
    Ok(())
}

pub fn finish_session(crashed: bool) -> Vec<String> {
    crash_guard::end_session(&paths::mods_directory(), crashed)
}

pub fn folder() -> io::Result<PathBuf> {
    let directory = paths::mods_directory();
    folder_overlay::create_folder(&directory)?;
    Ok(directory)
}

pub fn disabled_units() -> Vec<String> {
    crash_guard::disabled_units(&paths::mods_directory())
}

pub fn enable_unit(unit: &str) -> io::Result<()> {
    crash_guard::enable(&paths::mods_directory(), unit)
}

fn open_clean(content: PathBuf, backups: &Path, version: &str) -> anyhow::Result<ContentFiles> {
    forget_backups_of_other_versions(backups, version)?;
    ContentFiles::open_clean(content, backups.join(version))
        .context("Couldn't undo the previous mods")
}

fn forget_backups_of_other_versions(backups: &Path, current_version: &str) -> anyhow::Result<()> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if entry.file_name().to_str() != Some(current_version) {
            fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

fn report(step: &str, result: io::Result<()>) {
    if let Err(error) = result {
        eprintln!("Couldn't apply the mods for the {step}: {error}");
    }
}
