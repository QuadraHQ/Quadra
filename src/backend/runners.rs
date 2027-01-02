use super::{appimage_runners, paths, quadra_rosemary};
use crate::i18n::{built_in, tr, tr_noop};
use crate::state::{AppState, QUADRA_RUNNER};
use crate::utils::{find_in_path, path_for_display};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SYSTEM_RUNNER: &str = tr_noop!("System");

const BUTTER_RUNNER_MANIFEST: &str = "runner.toml";

#[derive(Debug, Clone)]
pub struct Runner {
    pub name: String,
    pub executable: PathBuf,
}

#[derive(Deserialize)]
struct ButterRunnerManifest {
    name: String,
    executable: PathBuf,
}

impl Runner {
    pub fn is_installed(&self) -> bool {
        self.executable.is_file()
    }

    pub fn is_quadra(&self) -> bool {
        self.name == QUADRA_RUNNER
    }

    pub fn with_current_executable(self) -> Self {
        if self.is_quadra() {
            Self {
                executable: quadra_rosemary::executable(),
                ..self
            }
        } else {
            self
        }
    }
}

pub fn emulates_arm64(rosemary: &Path) -> bool {
    Command::new(rosemary)
        .args(["run", "--emulated=arm64", "--help"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn discover(custom_runner_path: &str) -> Vec<Runner> {
    let mut runners = Vec::new();

    runners.push(Runner {
        name: QUADRA_RUNNER.to_owned(),
        executable: quadra_rosemary::executable(),
    });
    runners.extend(
        quadra_rosemary::installed_versions()
            .iter()
            .map(|version| Runner {
                name: quadra_rosemary::pinned_runner_name(version),
                executable: quadra_rosemary::executable_of(version),
            }),
    );

    runners.extend(appimage_runners::installed());

    if let Some(system_executable) = find_in_path("rosemary") {
        runners.push(Runner {
            name: SYSTEM_RUNNER.to_owned(),
            executable: system_executable,
        });
    }

    for directory in paths::butter_runner_directories() {
        runners.extend(butter_runners_in(&directory));
    }

    let custom_executable = Path::new(custom_runner_path);
    if !custom_runner_path.is_empty() && custom_executable.is_file() {
        runners.push(Runner {
            name: custom_runner_name(custom_executable),
            executable: custom_executable.to_path_buf(),
        });
    }

    runners
}

pub fn offered(state: &AppState) -> Vec<String> {
    let discovered = discover(&state.custom_runner_path())
        .into_iter()
        .map(|runner| runner.name)
        .collect();
    without_second_entry_for_latest(discovered, state)
}

fn without_second_entry_for_latest(mut names: Vec<String>, state: &AppState) -> Vec<String> {
    let selected = [state.runner(), state.studio_runner()];
    if let Some(latest) = quadra_rosemary::latest_version(state) {
        let second_entry = quadra_rosemary::pinned_runner_name(&latest);
        names.retain(|name| *name != second_entry || selected.contains(name));
    }
    names
}

pub fn label(state: &AppState, name: &str) -> String {
    if name != QUADRA_RUNNER {
        return built_in(name).to_owned();
    }
    match quadra_rosemary::latest_version(state) {
        Some(version) => tr!("Quadra (latest) {version}", version = version),
        None => tr!("Quadra (latest)").to_owned(),
    }
}

pub fn find(name: &str, custom_runner_path: &str) -> Option<Runner> {
    discover(custom_runner_path)
        .into_iter()
        .find(|runner| runner.name == name)
}

pub fn custom_runner_name(executable: &Path) -> String {
    tr!(
        "Custom ({path_for_display})",
        path_for_display = path_for_display(executable)
    )
}

fn butter_runners_in(directory: &Path) -> Vec<Runner> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };

    let mut runners: Vec<Runner> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|runner_directory| !is_hidden(runner_directory))
        .filter_map(|runner_directory| butter_runner_at(&runner_directory))
        .collect();
    runners.sort_by(|first, second| first.name.cmp(&second.name));
    runners
}

fn butter_runner_at(runner_directory: &Path) -> Option<Runner> {
    let manifest = fs::read_to_string(runner_directory.join(BUTTER_RUNNER_MANIFEST)).ok()?;
    let manifest: ButterRunnerManifest = toml::from_str(&manifest).ok()?;
    let executable = runner_directory.join(manifest.executable);

    executable.is_file().then(|| Runner {
        name: format!("Butter: {}", manifest.name),
        executable,
    })
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{RosemaryPackage, RosemaryVersion, RosemaryVersions};
    use gtk::glib;
    use std::os::unix::fs::PermissionsExt;

    fn rosemary_that_knows_modes(name: &str, modes: &str) -> PathBuf {
        let executable =
            std::env::temp_dir().join(format!("quadra-runner-{name}-{}", std::process::id()));
        let script = format!("#!/bin/sh\ncase \"$2\" in {modes}) exit 0;; *) exit 2;; esac\n");
        fs::write(&executable, script).unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
        executable
    }

    fn state_with_installed(versions: &[&str]) -> AppState {
        let state: AppState = glib::Object::new();
        state.set_runner(QUADRA_RUNNER);
        state.set_rosemary_versions(RosemaryVersions(
            versions
                .iter()
                .map(|version| RosemaryVersion {
                    name: (*version).to_owned(),
                    installed: Some(RosemaryPackage::SteamTool),
                    released: Vec::new(),
                })
                .collect(),
        ));
        state
    }

    fn offered_among(names: &[&str], state: &AppState) -> Vec<String> {
        let names = names.iter().map(|name| (*name).to_owned()).collect();
        without_second_entry_for_latest(names, state)
    }

    #[test]
    fn the_latest_version_is_only_offered_as_the_quadra_runner() {
        let state = state_with_installed(&["v0.6.1", "v0.6.0"]);
        let names = ["Quadra", "Quadra v0.6.1", "Quadra v0.6.0", "System"];
        assert_eq!(
            offered_among(&names, &state),
            ["Quadra", "Quadra v0.6.0", "System"]
        );
        assert_eq!(label(&state, "Quadra"), "Quadra (latest) v0.6.1");
        assert_eq!(label(&state, "Quadra v0.6.0"), "Quadra v0.6.0");

        state.set_newer_quadra_rosemary("v0.6.2");
        assert_eq!(offered_among(&names, &state), names);
        assert_eq!(label(&state, "Quadra"), "Quadra (latest) v0.6.2");
    }

    #[test]
    fn a_selected_pin_stays_offered() {
        let state = state_with_installed(&["v0.6.1"]);
        state.set_studio_runner("Quadra v0.6.1");
        let names = ["Quadra", "Quadra v0.6.1"];
        assert_eq!(offered_among(&names, &state), names);
    }

    #[test]
    fn the_quadra_runner_has_no_version_before_one_is_known() {
        assert_eq!(
            label(&state_with_installed(&[]), "Quadra"),
            "Quadra (latest)"
        );
    }

    #[test]
    fn only_a_rosemary_with_the_arm64_mode_emulates_arm64() {
        let older = rosemary_that_knows_modes("older", "--emulated=x86-64");
        let newer = rosemary_that_knows_modes("newer", "--emulated=x86-64|--emulated=arm64");
        assert!(!emulates_arm64(&older));
        assert!(emulates_arm64(&newer));
        assert!(!emulates_arm64(Path::new("/nonexistent/rosemary")));
        fs::remove_file(older).unwrap();
        fs::remove_file(newer).unwrap();
    }
}
