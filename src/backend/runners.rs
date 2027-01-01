use super::{appimage_runners, paths, quadra_rosemary};
use crate::i18n::{tr, tr_noop};
use crate::state::QUADRA_RUNNER;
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
    use std::os::unix::fs::PermissionsExt;

    fn rosemary_that_knows_modes(name: &str, modes: &str) -> PathBuf {
        let executable =
            std::env::temp_dir().join(format!("quadra-runner-{name}-{}", std::process::id()));
        let script = format!("#!/bin/sh\ncase \"$2\" in {modes}) exit 0;; *) exit 2;; esac\n");
        fs::write(&executable, script).unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
        executable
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
