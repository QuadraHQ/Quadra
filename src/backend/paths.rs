use crate::state::Client;
use crate::utils::{
    cache_directory, config_directory, data_directory, home_directory, is_running_in_flatpak,
};
use std::path::PathBuf;

pub fn quadra_data_directory() -> PathBuf {
    data_directory().join("quadra")
}

pub fn quadra_rosemary_versions_directory() -> PathBuf {
    quadra_data_directory().join("rosemary")
}

pub fn quadra_rosemary_directory(version: &str) -> PathBuf {
    quadra_rosemary_versions_directory().join(version)
}

pub fn appimage_runners_directory() -> PathBuf {
    quadra_data_directory().join("appimage-runners")
}

pub fn quadra_prefix_directory() -> PathBuf {
    quadra_data_directory().join("prefix")
}

pub fn named_prefixes_directory() -> PathBuf {
    quadra_data_directory().join("prefixes")
}

pub fn rosemary_default_prefix_directory() -> PathBuf {
    data_directory()
        .join("rosemary")
        .join("prefixes")
        .join("default")
}

pub fn roblox_directory() -> PathBuf {
    quadra_data_directory().join("roblox")
}

pub fn studio_directory() -> PathBuf {
    quadra_data_directory().join("studio")
}

pub fn applications_directory() -> PathBuf {
    host_data_directory().join("applications")
}

pub fn mime_directory() -> PathBuf {
    host_data_directory().join("mime")
}

pub fn mime_defaults_file() -> PathBuf {
    if is_running_in_flatpak() {
        home_directory().join(".config/mimeapps.list")
    } else {
        config_directory().join("mimeapps.list")
    }
}

fn host_data_directory() -> PathBuf {
    if is_running_in_flatpak() {
        home_directory().join(".local/share")
    } else {
        data_directory()
    }
}

pub fn desktop_entry_icon_file() -> PathBuf {
    quadra_data_directory()
        .join("icons")
        .join("org.quadrahq.Quadra.png")
}

pub fn fast_flags_file() -> PathBuf {
    quadra_data_directory()
        .join("ClientSettings")
        .join("ClientAppSettings.json")
}

pub fn web_window_directory() -> PathBuf {
    quadra_data_directory().join("web-window")
}

pub fn logs_directory() -> PathBuf {
    quadra_data_directory().join("logs")
}

pub fn log_file_name(client: Client) -> &'static str {
    match client {
        Client::Player => "roblox.log",
        Client::Studio => "studio.log",
    }
}

pub fn log_file(client: Client) -> PathBuf {
    logs_directory().join(log_file_name(client))
}

pub fn downloads_directory() -> PathBuf {
    cache_directory().join("quadra").join("downloads")
}

pub fn butter_runner_directories() -> [PathBuf; 2] {
    [
        host_data_directory().join("butter").join("runners"),
        home_directory().join(".var/app/io.github.microlift.butter/data/butter/runners"),
    ]
}

pub fn server_history_file() -> PathBuf {
    config_directory()
        .join("quadra")
        .join("server-history.json")
}

pub fn regions_cache_file() -> PathBuf {
    cache_directory()
        .join("quadra")
        .join("rovalra-regions.json")
}

pub fn game_art_directory() -> PathBuf {
    cache_directory().join("quadra").join("game-art")
}

pub fn mods_directory() -> PathBuf {
    quadra_data_directory().join("modifications")
}

pub fn mods_backup_directory() -> PathBuf {
    quadra_data_directory().join("mods-backup")
}

pub fn extra_mods_backup_directory() -> PathBuf {
    quadra_data_directory().join("mods-backup-extra")
}

pub fn mod_guard_file() -> PathBuf {
    config_directory().join("quadra").join("mod-guard.json")
}

pub fn fast_flag_allowlist_file() -> PathBuf {
    cache_directory()
        .join("quadra")
        .join("fast-flag-allowlist.json")
}
