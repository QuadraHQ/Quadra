use super::rows::{self, Row};
use crate::backend;
use crate::pages::settings::rosemary::version_status::{appimage_status, version_status};
use crate::state::{AppState, QUADRA_RUNNER, RosemaryVersion};
use std::path::Path;

pub fn rows(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header("rosemary")];
    let quadra_runner = state.runner() == QUADRA_RUNNER;
    if quadra_runner && !state.rosemary_installed() {
        rows.push(
            Row::action("install rosemary", "not installed", None, |state, _| {
                backend::install_rosemary(state);
            })
            .disabled_when(state.busy()),
        );
    }
    let newer = state.newer_quadra_rosemary();
    if quadra_runner && state.rosemary_installed() && !newer.is_empty() {
        rows.push(
            Row::action(
                "update rosemary",
                format!("{} is available", newer.to_lowercase()),
                None,
                |state, _| {
                    backend::update_quadra_rosemary(state);
                },
            )
            .disabled_when(state.busy() || state.running()),
        );
    }
    rows.push(rows::pick(state, "runner", "runner", "available-runners"));
    rows.push(
        Row::editable(
            "use a runner file",
            "",
            "path to a rosemary executable or appimage",
            "",
            |state, _, text| {
                backend::use_custom_runner(state, Path::new(text.trim()));
                Ok(())
            },
        )
        .hint("picks any rosemary build or appimage on disk as the runner"),
    );

    rows.push(Row::header("versions"));
    rows.extend(
        state
            .rosemary_versions()
            .0
            .iter()
            .map(|version| version_row(state, version)),
    );

    let runners = state.available_runners();
    let appimages: Vec<Row> = runners
        .iter()
        .filter_map(|runner| Some(appimage_row(state, runner, backend::appimage_name(runner)?)))
        .collect();
    if !appimages.is_empty() {
        rows.push(Row::header("appimages"));
        rows.extend(appimages);
    }

    rows.push(Row::header("prefixes"));
    rows.extend(
        state
            .available_prefixes()
            .iter()
            .map(|name| prefix_row(state, name)),
    );
    rows.push(prefix_status(state));
    rows.push(create_prefix(state));
    rows
}

fn version_row(state: &AppState, version: &RosemaryVersion) -> Row {
    let label = version.name.to_lowercase();
    let status = version_status(state, version).to_lowercase();
    let name = version.name.clone();
    let row = if version.installed {
        let removed_name = name.clone();
        Row::action(&label, status, None, move |state, _| {
            state.set_runner(backend::pinned_runner_name(&name));
        })
        .hint("enter stays on this version, d removes it")
        .removable(
            format!("remove rosemary {label}? you can install it again while it's in the list of releases."),
            move |state, _| backend::remove_rosemary_version(state, &removed_name),
        )
    } else {
        Row::action(&label, status, None, move |state, _| {
            backend::install_rosemary_version(state, &name);
        })
        .hint("enter installs this version")
    };
    row.disabled_when(state.busy() || state.running())
}

fn appimage_row(state: &AppState, runner: &str, name: &str) -> Row {
    let label = name.to_lowercase();
    let status = appimage_status(state, runner).to_lowercase();
    let used_runner = runner.to_owned();
    let removed_runner = runner.to_owned();
    Row::action(&label, status, None, move |state, _| {
        state.set_runner(used_runner.as_str());
    })
    .hint("enter uses this appimage, d removes it")
    .removable(
        format!(
            "remove {label}? only quadra's unpacked copy is removed, not the appimage you chose."
        ),
        move |state, _| backend::remove_appimage_runner(state, &removed_runner),
    )
    .disabled_when(state.busy() || state.running())
}

fn prefix_row(state: &AppState, name: &str) -> Row {
    let label = name.to_lowercase();
    let status = if state.prefix() == name { "in use" } else { "" };
    let selected_name = name.to_owned();
    let row = Row::action(&label, status, None, move |state, _| {
        state.set_prefix(selected_name.as_str());
    });
    if !backend::prefix_can_be_removed(name) {
        return row.hint("enter uses this prefix");
    }
    let removed_name = name.to_owned();
    row.hint("enter uses this prefix, d deletes it").removable(
        format!("delete the prefix {label}? the roblox sign-in, settings and files inside it are deleted."),
        move |state, _| backend::remove_prefix(state, &removed_name),
    )
}

fn create_prefix(state: &AppState) -> Row {
    Row::editable(
        "create a prefix",
        "",
        "name of the new prefix",
        "",
        |state, _, name| {
            backend::create_prefix(state, name)
                .map_err(|problem| problem.to_string().to_lowercase())
        },
    )
    .hint("a prefix has its own roblox sign-in, settings and files")
    .disabled_when(state.busy())
}

fn prefix_status(state: &AppState) -> Row {
    let (value, action): (String, fn(&AppState)) = if !state.darwin_base_installed() {
        (
            "darwin base not installed, enter installs it".to_owned(),
            backend::install_darwin_base,
        )
    } else if !state.newer_darwin_base().is_empty() {
        (
            format!(
                "darwin base {} is available, enter updates it",
                state.newer_darwin_base().to_lowercase()
            ),
            backend::update_darwin_base,
        )
    } else {
        (
            "darwin base installed, enter repairs it".to_owned(),
            backend::repair_prefix,
        )
    };
    let usable = state.rosemary_installed() && !state.busy();
    Row::action("prefix status", value, None, move |state, _| action(state)).disabled_when(!usable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, RosemaryVersions};
    use gtk::glib;
    use gtk::subclass::prelude::*;

    const INSTALLED: &str = "v0.6.0-quadra.1";
    const MISSING: &str = "v0.6.1-quadra.2";

    fn state() -> AppState {
        let state: AppState = glib::Object::new();
        state.set_runner(QUADRA_RUNNER);
        state.set_prefix(QUADRA_PREFIX);
        state.set_available_prefixes(
            [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, "Testing"]
                .map(str::to_owned)
                .to_vec(),
        );
        state.set_rosemary_versions(RosemaryVersions(
            [(MISSING, false), (INSTALLED, true)]
                .map(|(name, installed)| RosemaryVersion {
                    name: name.to_owned(),
                    installed,
                })
                .to_vec(),
        ));
        state
    }

    fn row(state: &AppState, label: &str) -> Row {
        rows(state)
            .into_iter()
            .find(|row| row.label == label)
            .unwrap_or_else(|| panic!("no row called {label}"))
    }

    fn enter(state: &AppState, label: &str) {
        (row(state, label).run.unwrap().perform)(state, &rows::Notices::default());
    }

    #[test]
    fn versions_and_prefixes_follow_their_headers() {
        let labels: Vec<String> = rows(&state()).into_iter().map(|row| row.label).collect();
        let versions = labels.iter().position(|label| label == "versions").unwrap();
        assert_eq!(
            labels[versions..],
            [
                "versions",
                MISSING,
                INSTALLED,
                "prefixes",
                "quadra",
                "rosemary default",
                "testing",
                "prefix status",
                "create a prefix",
            ]
        );
    }

    #[test]
    fn using_an_installed_version_selects_the_runner_pinned_to_it() {
        let state = state();
        assert_eq!(
            row(&state, INSTALLED).value,
            "installed, the quadra runner uses it"
        );
        enter(&state, INSTALLED);
        assert_eq!(state.runner(), format!("Quadra {INSTALLED}"));
        assert_eq!(row(&state, INSTALLED).value, "installed, in use");
        assert_eq!(row(&state, MISSING).value, "not installed");
    }

    #[test]
    fn appimages_can_be_used_and_removed_once_there_are_any() {
        let state = state();
        assert!(rows(&state).iter().all(|row| row.label != "appimages"));

        let runner = "AppImage: Rosemary-0.6.1-x86_64";
        state.set_available_runners(vec![QUADRA_RUNNER.to_owned(), runner.to_owned()]);
        let label = "rosemary-0.6.1-x86_64";
        assert!(row(&state, label).removal.is_some());
        assert_eq!(row(&state, label).value, "");
        enter(&state, label);
        assert_eq!(state.runner(), runner);
        assert_eq!(row(&state, label).value, "in use");
    }

    #[test]
    fn entering_a_prefix_selects_it() {
        let state = state();
        enter(&state, "testing");
        assert_eq!(state.prefix(), "Testing");
        assert_eq!(row(&state, "testing").value, "in use");
        assert_eq!(row(&state, "quadra").value, "");
    }

    #[test]
    fn only_installed_versions_and_named_prefixes_can_be_removed() {
        let removable: Vec<String> = rows(&state())
            .into_iter()
            .filter(|row| row.removal.is_some())
            .map(|row| row.label)
            .collect();
        assert_eq!(removable, [INSTALLED, "testing"]);
    }

    #[test]
    fn versions_wait_while_quadra_is_busy_or_roblox_runs() {
        let busy = state();
        busy.set_busy(true);
        let running = state();
        running.imp().running.replace(true);
        for (state, enabled) in [(state(), true), (busy, false), (running, false)] {
            assert_eq!(row(&state, INSTALLED).enabled, enabled);
            assert_eq!(row(&state, MISSING).enabled, enabled);
        }
    }

    #[test]
    fn a_bad_prefix_name_is_explained_in_the_editor() {
        let state = state();
        let create = row(&state, "create a prefix").edit.unwrap();
        for name in ["", "../escape", "TESTING"] {
            let problem = (create.apply)(&state, &rows::Notices::default(), name).unwrap_err();
            assert!(!problem.chars().any(char::is_uppercase), "{problem}");
        }
    }
}
