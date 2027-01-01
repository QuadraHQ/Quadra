use super::{paths, prefix, tetra};
use crate::i18n::tr;
use crate::state::{AppState, Runtime};
use std::fs;
use std::path::{Path, PathBuf};

const USERS_INSIDE_PREFIX: &str = "root/Users";
const COOKIES_INSIDE_USER: &str = "Library/Cookies";
const COOKIE_FILE_PREFIX: &str = "com.roblox.";
const COOKIE_FILE_SUFFIX: &str = ".cookies.tsv";
const SESSION_COOKIE: &str = "ROBLOSECURITY";
const OWN_COOKIE_FILE: &str = "com.roblox.RobloxPlayer.cookies.tsv";
const TETRA_BACKUP_SUFFIX: &str = ".tetra-backup";

pub fn refresh(state: &AppState) {
    let signed_in = files_used_by_roblox(state)
        .iter()
        .any(|file| holds_session(file));
    state.set_signed_in(signed_in);
    state.set_signed_in_to_meta(tetra::is_signed_in_to_meta());
}

pub fn sign_out(state: &AppState) {
    if state.running() {
        state.report_error(tr!(
            "Close Roblox before signing out, or it would save the session again."
        ));
        return;
    }

    let failed: Vec<String> = files_used_by_roblox(state)
        .into_iter()
        .flat_map(|file| [backup_by_tetra(&file), file])
        .filter(|file| file.exists())
        .filter_map(|file| {
            fs::remove_file(&file)
                .err()
                .map(|error| format!("{}: {error}", file.display()))
        })
        .collect();
    if !failed.is_empty() {
        state.report_error(&tr!(
            "Couldn't sign out:\n{value}",
            value = failed.join("\n")
        ));
    }
    refresh(state);
}

pub fn file_used_by_tetra(state: &AppState) -> PathBuf {
    shared_or_own_file(
        files_in_selected_prefix(state),
        paths::tetra_directory().join(OWN_COOKIE_FILE),
    )
}

fn shared_or_own_file(shared: Vec<PathBuf>, own: PathBuf) -> PathBuf {
    let without_session = shared.first().unwrap_or(&own).clone();
    shared
        .into_iter()
        .chain([own])
        .find(|file| holds_session(file))
        .unwrap_or(without_session)
}

fn files_used_by_roblox(state: &AppState) -> Vec<PathBuf> {
    match state.runtime() {
        Runtime::Rosemary => files_in_selected_prefix(state),
        Runtime::Tetra => vec![file_used_by_tetra(state)],
    }
}

fn files_in_selected_prefix(state: &AppState) -> Vec<PathBuf> {
    prefix::directory_for(&state.prefix())
        .map(|prefix_directory| cookie_files(&prefix_directory))
        .unwrap_or_default()
}

fn backup_by_tetra(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(TETRA_BACKUP_SUFFIX);
    name.into()
}

fn holds_session(file: &Path) -> bool {
    fs::read_to_string(file).is_ok_and(|cookies| cookies.contains(SESSION_COOKIE))
}

fn cookie_files(prefix_directory: &Path) -> Vec<PathBuf> {
    let users = prefix_directory.join(USERS_INSIDE_PREFIX);
    let mut files: Vec<PathBuf> = fs::read_dir(users)
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|user| {
            fs::read_dir(user.path().join(COOKIES_INSIDE_USER))
                .into_iter()
                .flatten()
                .flatten()
        })
        .map(|cookies| cookies.path())
        .filter(|file| is_roblox_cookie_file(file))
        .collect();
    files.sort();
    files
}

fn is_roblox_cookie_file(file: &Path) -> bool {
    file.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.starts_with(COOKIE_FILE_PREFIX) && name.ends_with(COOKIE_FILE_SUFFIX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_roblox_cookie_files_of_every_user() {
        let root = std::env::temp_dir().join(format!("quadra-account-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for user in ["a", "b"] {
            let cookies = root
                .join(USERS_INSIDE_PREFIX)
                .join(user)
                .join(COOKIES_INSIDE_USER);
            fs::create_dir_all(&cookies).unwrap();
            fs::write(
                cookies.join("com.roblox.RobloxPlayer.cookies.tsv"),
                "x ROBLOSECURITY y",
            )
            .unwrap();
            fs::write(cookies.join("other.cookies.tsv"), "").unwrap();
        }

        assert_eq!(cookie_files(&root).len(), 2);
        assert!(cookie_files(&root).iter().all(|file| holds_session(file)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tetra_shares_the_sign_in_and_keeps_its_own_only_without_one() {
        let root = std::env::temp_dir().join(format!("quadra-shared-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let [empty, signed_in, own] = ["empty", "signed-in", "own"].map(|name| root.join(name));
        fs::write(&empty, "GuestData").unwrap();
        fs::write(&signed_in, ".ROBLOSECURITY\tx").unwrap();
        let used = |shared: &[&PathBuf]| {
            shared_or_own_file(
                shared.iter().map(|&file| file.clone()).collect(),
                own.clone(),
            )
        };

        assert_eq!(used(&[&empty, &signed_in]), signed_in);
        assert_eq!(used(&[&empty]), empty);
        assert_eq!(used(&[]), own);
        fs::write(&own, ".ROBLOSECURITY\tx").unwrap();
        assert_eq!(used(&[&empty]), own);
        assert_eq!(used(&[&signed_in]), signed_in);
        fs::remove_dir_all(&root).unwrap();
    }
}
