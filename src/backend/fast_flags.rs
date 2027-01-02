use super::{paths, roblox};
use crate::i18n::tr;
use crate::state::{AppState, Client, FastFlagValue, FastFlags};
use anyhow::Context;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const CLIENT_SETTINGS_INSIDE_APP: &str = "Contents/MacOS/ClientSettings/ClientAppSettings.json";
const FAST_FLAGS_HASH_FILE: &str = "fast-flags.hash";

pub fn initialize(state: &AppState) {
    state.follow_properties(&["fast-flags"], |state| {
        if let Err(error) = remember(&state.fast_flags()) {
            eprintln!("{error:#}");
        }
    });
}

pub fn write_client_settings(flags: &FastFlags) -> anyhow::Result<()> {
    write_if_changed(&client_settings_in_app(Client::Player), flags)
}

pub fn write_studio_client_settings(flags: &FastFlags) -> anyhow::Result<()> {
    write_if_changed(&client_settings_in_app(Client::Studio), flags)
}

pub fn reapply_remembered() -> anyhow::Result<()> {
    let remembered = paths::fast_flags_file();
    if !remembered.is_file() {
        return Ok(());
    }
    let destination = client_settings_in_app(Client::Player);
    create_parent_of(&destination)?;
    fs::copy(&remembered, &destination).with_context(|| {
        tr!(
            "Couldn't put the FastFlags back into {destination}",
            destination = destination.display()
        )
    })?;
    Ok(())
}

fn remember(flags: &FastFlags) -> anyhow::Result<()> {
    write_if_changed(&paths::fast_flags_file(), flags)?;
    if roblox::installed_release(Client::Player).is_some() {
        write_if_changed(&client_settings_in_app(Client::Player), flags)?;
    }
    Ok(())
}

fn client_settings_in_app(client: Client) -> PathBuf {
    roblox::app_path(client).join(CLIENT_SETTINGS_INSIDE_APP)
}

fn write_if_changed(path: &Path, flags: &FastFlags) -> anyhow::Result<()> {
    let new_hash = compute_flags_hash(flags);
    let hash_path = path.with_file_name(FAST_FLAGS_HASH_FILE);

    if hash_path.exists() && fs::read_to_string(&hash_path).ok().as_deref() == Some(&new_hash) {
        return Ok(()); // Flags haven't changed, skip write
    }

    let client_settings: BTreeMap<&str, String> = flags
        .0
        .iter()
        .map(|(name, value)| (name.as_str(), client_setting_value(value)))
        .collect();

    create_parent_of(path)?;
    fs::write(path, serde_json::to_string_pretty(&client_settings)?).with_context(|| {
        tr!(
            "Couldn't write the FastFlags to {path}",
            path = path.display()
        )
    })?;

    // Write the hash file
    fs::write(&hash_path, &new_hash).with_context(|| {
        tr!(
            "Couldn't write the FastFlags hash to {hash_path}",
            hash_path = hash_path.display()
        )
    })?;

    Ok(())
}

fn compute_flags_hash(flags: &FastFlags) -> String {
    let mut hasher = Sha256::new();
    for (name, value) in &flags.0 {
        hasher.update(name.as_bytes());
        hasher.update(b"=");
        hasher.update(client_setting_value(value).as_bytes());
        hasher.update(b"\n");
    }
    let result = hasher.finalize();
    result.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn create_parent_of(path: &Path) -> anyhow::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).with_context(|| {
            tr!(
                "Couldn't create {directory}",
                directory = directory.display()
            )
        })?;
    }
    Ok(())
}

fn client_setting_value(value: &FastFlagValue) -> String {
    match value {
        FastFlagValue::Toggle(true) => "True".to_owned(),
        FastFlagValue::Toggle(false) => "False".to_owned(),
        FastFlagValue::Number(number) => number.to_string(),
        FastFlagValue::Text(text) => text.clone(),
    }
}
