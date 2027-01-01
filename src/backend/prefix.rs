use super::background::Progress;
use super::download::remove_directory_if_present;
use super::{paths, web_window};
use crate::i18n::{tr, tr_noop};
use crate::state::{QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX};
use anyhow::{Context, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const STATE_FILE: &str = ".rosemary/state.yaml";
const DARWIN_BASE_ENTRY: &str = "base:";
const PINNED_RELEASE_ENTRY: &str = "pinned:";
const PINNED_RELEASE_IS_NEWER: &str = tr_noop!("`rosemary prefix update` installs it");
const LINES_OF_ERROR_OUTPUT_TO_SHOW: usize = 10;
const ROOT_INSIDE_PREFIX: &str = "root";
const HOST_ROOT_SEEN_FROM_MACOS: &str = "/Volumes/Host";
const BUILT_IN_PREFIXES: [&str; 2] = [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX];
const LONGEST_NAME: usize = 64;

pub fn directory_for(prefix_name: &str) -> Option<PathBuf> {
    match prefix_name {
        QUADRA_PREFIX => Some(paths::quadra_prefix_directory()),
        name => named_directory(name),
    }
}

pub fn location_of(prefix_name: &str) -> Option<PathBuf> {
    directory_for(prefix_name).or_else(|| {
        (prefix_name == ROSEMARY_DEFAULT_PREFIX).then(paths::rosemary_default_prefix_directory)
    })
}

pub fn named_directory(prefix_name: &str) -> Option<PathBuf> {
    is_custom_name(prefix_name).then(|| paths::named_prefixes_directory().join(prefix_name))
}

pub fn available() -> Vec<String> {
    available_with_those_in(&paths::named_prefixes_directory())
}

fn available_with_those_in(named_prefixes_directory: &Path) -> Vec<String> {
    let mut named: Vec<String> = fs::read_dir(named_prefixes_directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_custom_name(name))
        .collect();
    named.sort_by_key(|name| name.to_lowercase());
    BUILT_IN_PREFIXES
        .into_iter()
        .map(str::to_owned)
        .chain(named)
        .collect()
}

fn is_custom_name(name: &str) -> bool {
    check_name(name).is_ok() && !BUILT_IN_PREFIXES.iter().any(|taken| is_same(taken, name))
}

pub fn new_name(typed: &str, available_prefixes: &[String]) -> anyhow::Result<String> {
    let name = typed.trim();
    check_name(name)?;
    if let Some(taken) = available_prefixes.iter().find(|taken| is_same(taken, name)) {
        bail!(
            "{}",
            tr!("There's already a prefix called {taken}.", taken = taken)
        );
    }
    Ok(name.to_owned())
}

fn check_name(name: &str) -> anyhow::Result<()> {
    ensure!(!name.is_empty(), tr!("A prefix needs a name."));
    ensure!(
        name.chars().count() <= LONGEST_NAME,
        "{}",
        tr!(
            "A prefix name can have at most {max} characters.",
            max = LONGEST_NAME
        )
    );
    ensure!(
        !name.contains(|character: char| character == '/' || character.is_control()),
        tr!("A prefix name can't contain slashes or control characters.")
    );
    ensure!(
        !name.starts_with('.'),
        tr!("A prefix name can't start with a dot.")
    );
    Ok(())
}

fn is_same(name: &str, other_name: &str) -> bool {
    name.to_lowercase() == other_name.to_lowercase()
}

pub fn remove(prefix_directory: &Path) -> anyhow::Result<()> {
    web_window::forget_prefix(prefix_directory)?;
    remove_directory_if_present(prefix_directory)
}

pub fn path_seen_from_macos(prefix_directory: Option<&Path>, host_path: &Path) -> PathBuf {
    let path_inside_prefix = prefix_directory.and_then(|prefix_directory| {
        host_path
            .strip_prefix(prefix_directory.join(ROOT_INSIDE_PREFIX))
            .ok()
    });

    match path_inside_prefix {
        Some(path_inside_prefix) => Path::new("/").join(path_inside_prefix),
        None => Path::new(HOST_ROOT_SEEN_FROM_MACOS)
            .join(host_path.strip_prefix("/").unwrap_or(host_path)),
    }
}

pub fn has_darwin_base(prefix_directory: &Path) -> bool {
    fs::read_to_string(prefix_directory.join(STATE_FILE)).is_ok_and(|state| {
        state
            .lines()
            .any(|line| line.starts_with(DARWIN_BASE_ENTRY))
    })
}

pub fn install_darwin_base(rosemary: &Path, prefix_directory: &Path) -> anyhow::Result<()> {
    run_prefix_command(rosemary, "create", prefix_directory)
}

pub fn repair(rosemary: &Path, prefix_directory: &Path) -> anyhow::Result<()> {
    run_prefix_command(rosemary, "repair", prefix_directory)
}

pub fn update_darwin_base(rosemary: &Path, prefix_directory: &Path) -> anyhow::Result<()> {
    run_prefix_command(rosemary, "update", prefix_directory)
}

pub fn update_darwin_base_if_outdated(
    rosemary: &Path,
    prefix_directory: &Path,
    progress: &Progress,
) -> anyhow::Result<()> {
    let Some(newer_release) = newer_darwin_base(rosemary, prefix_directory)? else {
        return Ok(());
    };
    progress.step(tr!(
        "Updating the Darwin base to {newer_release}",
        newer_release = newer_release
    ));
    update_darwin_base(rosemary, prefix_directory)
}

pub fn newer_darwin_base(
    rosemary: &Path,
    prefix_directory: &Path,
) -> anyhow::Result<Option<String>> {
    let output = Command::new(rosemary)
        .args(["prefix", "info"])
        .arg(prefix_directory)
        .output()
        .with_context(|| tr!("Couldn't start {rosemary}", rosemary = rosemary.display()))?;
    if !output.status.success() {
        bail!(
            "{}",
            tr!(
                "`rosemary prefix info` failed ({status}):\n{trim}",
                status = output.status,
                trim = String::from_utf8_lossy(&output.stderr).trim()
            )
        );
    }
    Ok(newer_release_in(&String::from_utf8_lossy(&output.stdout)))
}

fn newer_release_in(prefix_info: &str) -> Option<String> {
    let pinned_release = prefix_info
        .lines()
        .find_map(|line| line.strip_prefix(PINNED_RELEASE_ENTRY))?;
    if !pinned_release.contains(PINNED_RELEASE_IS_NEWER) {
        return None;
    }
    let (release, _) = pinned_release.split_once(';')?;
    let installed_release = prefix_info
        .lines()
        .find_map(|line| line.strip_prefix(DARWIN_BASE_ENTRY))
        .and_then(release_number);
    let would_go_back = installed_release
        .zip(release_number(release))
        .is_some_and(|(installed, pinned)| pinned <= installed);
    (!would_go_back).then(|| release.trim().to_owned())
}

fn release_number(description: &str) -> Option<u32> {
    let (_, number_and_rest) = description.split_once("release ")?;
    number_and_rest
        .split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

fn run_prefix_command(
    rosemary: &Path,
    action: &str,
    prefix_directory: &Path,
) -> anyhow::Result<()> {
    let output = Command::new(rosemary)
        .args(["prefix", action])
        .arg(prefix_directory)
        .env("ROSEMARY_PREFIX_SETUP", "download")
        .output()
        .with_context(|| tr!("Couldn't start {rosemary}", rosemary = rosemary.display()))?;

    if !output.status.success() {
        let error_output = String::from_utf8_lossy(&output.stderr);
        let last_lines: Vec<&str> = error_output
            .lines()
            .rev()
            .take(LINES_OF_ERROR_OUTPUT_TO_SHOW)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        bail!(
            "{}",
            tr!(
                "`rosemary prefix {action}` failed ({status}):\n{value}",
                action = action,
                status = output.status,
                value = last_lines.join("\n")
            )
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_newer_pinned_release() {
        let info = "dirty:    no\npinned:   release 17; `rosemary prefix update` installs it\n";
        assert_eq!(newer_release_in(info).as_deref(), Some("release 17"));
    }

    #[test]
    fn a_pinned_release_older_than_the_installed_one_is_not_an_update() {
        let info = "base:     minidarwin x86_64, release 21 (v21.0.0, 53f1e23cd4ab) from microlift/minidarwin\n\
                    pinned:   release 15; `rosemary prefix update` installs it\n";
        assert_eq!(newer_release_in(info), None);

        let info = info.replace("release 15", "release 22");
        assert_eq!(newer_release_in(&info).as_deref(), Some("release 22"));
    }

    #[test]
    fn an_unreadable_base_release_still_offers_the_pinned_one() {
        let info = "base:     minidarwin x86_64, a local build\n\
                    pinned:   release 15; `rosemary prefix update` installs it\n";
        assert_eq!(newer_release_in(info).as_deref(), Some("release 15"));
    }

    fn available() -> Vec<String> {
        [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, "Testing"]
            .map(str::to_owned)
            .to_vec()
    }

    #[test]
    fn new_names_are_trimmed_and_must_be_usable_folder_names() {
        assert_eq!(
            new_name("  Alt account ", &available()).unwrap(),
            "Alt account"
        );
        assert!(new_name(&"a".repeat(64), &available()).is_ok());
        for bad in [
            "",
            "   ",
            ".",
            "..",
            ".hidden",
            "../roblox",
            "a/b",
            "/etc",
            "a\nb",
            "a\0b",
            &"a".repeat(65),
        ] {
            assert!(new_name(bad, &available()).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn new_names_cannot_repeat_an_available_prefix_in_any_case() {
        for taken in ["quadra", "ROSEMARY default", "testing", " Testing "] {
            assert!(new_name(taken, &available()).is_err(), "{taken}");
        }
    }

    #[test]
    fn named_prefixes_stay_inside_their_folder() {
        assert_eq!(
            directory_for("Testing"),
            Some(paths::named_prefixes_directory().join("Testing"))
        );
        for unsafe_name in ["", "..", "../prefix", "/etc", "a/../../b"] {
            assert_eq!(directory_for(unsafe_name), None, "{unsafe_name}");
            assert_eq!(location_of(unsafe_name), None, "{unsafe_name}");
        }
    }

    #[test]
    fn rosemary_chooses_the_directory_of_its_default_prefix() {
        assert_eq!(directory_for(ROSEMARY_DEFAULT_PREFIX), None);
        assert_eq!(
            location_of(ROSEMARY_DEFAULT_PREFIX),
            Some(paths::rosemary_default_prefix_directory())
        );
    }

    #[test]
    fn only_named_prefixes_can_be_removed() {
        for built_in in [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, "quadra"] {
            assert_eq!(named_directory(built_in), None, "{built_in}");
        }
        assert!(named_directory("Testing").is_some());
    }

    #[test]
    fn lists_the_built_in_prefixes_before_the_folders_found() {
        let root = std::env::temp_dir().join(format!("quadra-prefixes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert_eq!(available_with_those_in(&root), BUILT_IN_PREFIXES);

        for folder in ["beta", "Alpha", ".hidden", "Quadra"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        fs::write(root.join("file"), "").unwrap();
        assert_eq!(
            available_with_those_in(&root),
            [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, "Alpha", "beta"]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn finds_nothing_when_up_to_date() {
        let info = "dirty:    no\npinned:   release 15; up to date\n";
        assert_eq!(newer_release_in(info), None);
    }
}
