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

    let failed = remove_sessions(files_of_every_runtime(
        files_in_selected_prefix(state),
        own_file_of_tetra(),
    ));
    if !failed.is_empty() {
        state.report_error(&tr!(
            "Couldn't sign out:\n{value}",
            value = failed.join("\n")
        ));
    }
    refresh(state);
}

fn remove_sessions(files: Vec<PathBuf>) -> Vec<String> {
    files
        .into_iter()
        .flat_map(|file| [backup_by_tetra(&file), file])
        .filter(|file| file.exists())
        .filter_map(|file| {
            fs::remove_file(&file)
                .err()
                .map(|error| format!("{}: {error}", file.display()))
        })
        .collect()
}

pub fn file_used_by_tetra(state: &AppState) -> PathBuf {
    shared_or_own_file(files_in_selected_prefix(state), own_file_of_tetra())
}

fn own_file_of_tetra() -> PathBuf {
    paths::tetra_directory().join(OWN_COOKIE_FILE)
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
    files_used_with(
        state.runtime(),
        files_in_selected_prefix(state),
        own_file_of_tetra(),
    )
}

fn files_used_with(runtime: Runtime, shared: Vec<PathBuf>, own: PathBuf) -> Vec<PathBuf> {
    match runtime {
        Runtime::Rosemary => shared,
        Runtime::Tetra => files_of_every_runtime(shared, own),
    }
}

fn files_of_every_runtime(mut shared: Vec<PathBuf>, own: PathBuf) -> Vec<PathBuf> {
    shared.push(own);
    shared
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

    #[test]
    fn signing_out_leaves_no_session_any_roblox_could_use() {
        let root = std::env::temp_dir().join(format!("quadra-sign-out-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let [first, second, own] = ["first", "second", "own"].map(|name| root.join(name));
        for file in [&first, &second, &own, &backup_by_tetra(&second)] {
            fs::write(file, ".ROBLOSECURITY\tx").unwrap();
        }
        let shared = vec![first, second];

        assert!(remove_sessions(files_of_every_runtime(shared, own)).is_empty());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_sign_in_only_tetra_has_does_not_count_for_rosemary() {
        let (shared, own) = (vec![PathBuf::from("shared")], PathBuf::from("own"));
        let used = |runtime| files_used_with(runtime, shared.clone(), own.clone());
        assert!(!used(Runtime::Rosemary).contains(&own));
        assert!(used(Runtime::Tetra).contains(&own));
    }
}
