use super::background::Progress;
use super::download::{remove_directory_if_present, replace_directory};
use super::paths;
use super::runners::Runner;
use crate::i18n::tr;
use anyhow::{Context, ensure};
use std::fs::{self, File};
use std::os::unix::fs::{FileExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

const RUNNER_NAME_PREFIX: &str = "AppImage: ";
const FILE_EXTENSIONS: [&str; 2] = [".AppImage", ".appimage"];
const SIGNATURE: [u8; 3] = *b"AI\x02";
const SIGNATURE_OFFSET: u64 = 8;
const EXECUTABLE_MODE: u32 = 0o755;
pub const EXTRACTED_DIRECTORY: &str = "squashfs-root";
const ROSEMARY_INSIDE_APPIMAGE: &str = "bin/rosemary";

pub fn is_appimage(file: &Path) -> bool {
    let mut signature = [0; SIGNATURE.len()];
    File::open(file)
        .and_then(|file| file.read_exact_at(&mut signature, SIGNATURE_OFFSET))
        .is_ok_and(|()| signature == SIGNATURE)
}

pub fn appimage_name(runner_name: &str) -> Option<&str> {
    runner_name.strip_prefix(RUNNER_NAME_PREFIX)
}

pub fn installed() -> Vec<Runner> {
    installed_in(&paths::appimage_runners_directory())
}

fn installed_in(runners_directory: &Path) -> Vec<Runner> {
    let mut runners: Vec<Runner> = fs::read_dir(runners_directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let executable = entry.path().join(ROSEMARY_INSIDE_APPIMAGE);
            (!name.starts_with('.') && executable.is_file()).then(|| Runner {
                name: format!("{RUNNER_NAME_PREFIX}{name}"),
                executable,
            })
        })
        .collect();
    runners.sort_by(|first, second| first.name.cmp(&second.name));
    runners
}

pub fn install(appimage: &Path, progress: &Progress) -> anyhow::Result<String> {
    let name = name_of(appimage)?;
    progress.step(tr!("Unpacking {name}", name = name));
    install_into(&paths::appimage_runners_directory(), &name, |destination| {
        extract(appimage, destination)
    })
}

fn install_into(
    runners_directory: &Path,
    name: &str,
    extract_into: impl Fn(&Path) -> anyhow::Result<()>,
) -> anyhow::Result<String> {
    let unpacking = runners_directory.join(format!(".{name}.unpacking"));
    remove_directory_if_present(&unpacking)?;
    fs::create_dir_all(&unpacking)?;

    let extracted = unpacking.join(EXTRACTED_DIRECTORY);
    let installed = extract_into(&unpacking).and_then(|()| {
        ensure!(
            extracted.join(ROSEMARY_INSIDE_APPIMAGE).is_file(),
            "{}",
            tr!(
                "{name} isn't a Rosemary AppImage, so it can't be used as a runner.",
                name = name
            )
        );
        replace_directory(&extracted, &runners_directory.join(name))
    });
    remove_directory_if_present(&unpacking)?;
    installed.map(|()| format!("{RUNNER_NAME_PREFIX}{name}"))
}

pub fn extract(appimage: &Path, destination: &Path) -> anyhow::Result<()> {
    let runnable_copy = destination.join("runnable.AppImage");
    fs::copy(appimage, &runnable_copy)
        .with_context(|| tr!("Couldn't read {appimage}", appimage = appimage.display()))?;
    fs::set_permissions(&runnable_copy, fs::Permissions::from_mode(EXECUTABLE_MODE))?;

    let output = Command::new(&runnable_copy)
        .arg("--appimage-extract")
        .current_dir(destination)
        .output()
        .with_context(|| {
            tr!(
                "Couldn't unpack {appimage}. Check that it was made for {arch} computers",
                appimage = appimage.display(),
                arch = std::env::consts::ARCH
            )
        })?;
    ensure!(
        output.status.success(),
        "{}",
        tr!(
            "Couldn't unpack {appimage} ({status}):\n{output}",
            appimage = appimage.display(),
            status = output.status,
            output = String::from_utf8_lossy(&output.stderr).trim()
        )
    );
    fs::remove_file(&runnable_copy)?;
    Ok(())
}

pub fn remove(runner_name: &str) -> anyhow::Result<()> {
    remove_from(&paths::appimage_runners_directory(), runner_name)
}

fn remove_from(runners_directory: &Path, runner_name: &str) -> anyhow::Result<()> {
    let name = appimage_name(runner_name)
        .filter(|_| {
            installed_in(runners_directory)
                .iter()
                .any(|runner| runner.name == runner_name)
        })
        .with_context(|| tr!("{runner_name} isn't installed.", runner_name = runner_name))?;
    remove_directory_if_present(&runners_directory.join(name))
}

fn name_of(appimage: &Path) -> anyhow::Result<String> {
    let file_name = appimage
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = FILE_EXTENSIONS
        .iter()
        .find_map(|extension| file_name.strip_suffix(extension))
        .unwrap_or(&file_name)
        .trim_start_matches('.');
    ensure!(!name.is_empty(), tr!("The AppImage needs a file name."));
    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const NAME: &str = "Rosemary-0.6.1-x86_64";
    const RUNNER: &str = "AppImage: Rosemary-0.6.1-x86_64";

    fn test_directory(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("quadra-appimage-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn extract_program(contents: &str, program: &str, destination: &Path) -> anyhow::Result<()> {
        let program = destination.join(EXTRACTED_DIRECTORY).join(program);
        fs::create_dir_all(program.parent().unwrap())?;
        Ok(fs::write(program, contents)?)
    }

    fn runner_names(runners_directory: &Path) -> Vec<String> {
        installed_in(runners_directory)
            .into_iter()
            .map(|runner| runner.name)
            .collect()
    }

    fn files_in(directory: &Path) -> usize {
        fs::read_dir(directory).unwrap().count()
    }

    #[test]
    fn appimages_are_recognized_by_their_signature() {
        let directory = test_directory("signature");
        let recognized = |contents: &[u8]| {
            let file = directory.join("file");
            fs::write(&file, contents).unwrap();
            is_appimage(&file)
        };
        assert!(recognized(b"\x7fELF\x02\x01\x01\x00AI\x02\x00\x00"));
        assert!(!recognized(b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00"));
        assert!(!recognized(b"#!/bin/sh"));
        assert!(!is_appimage(&directory));
        assert!(!is_appimage(&directory.join("missing")));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn runners_are_named_after_the_appimage() {
        let name = |path: &str| name_of(Path::new(path)).ok();
        assert_eq!(
            name("/home/me/Rosemary-0.6.1-x86_64.AppImage").as_deref(),
            Some(NAME)
        );
        assert_eq!(
            name("/tmp/Rosemary-0.6.1").as_deref(),
            Some("Rosemary-0.6.1")
        );
        assert_eq!(name("/tmp/.hidden.appimage").as_deref(), Some("hidden"));
        assert_eq!(name("/tmp/.AppImage"), None);
    }

    #[test]
    fn an_unpacked_appimage_is_a_runner_until_it_is_removed() {
        let directory = test_directory("install");
        for contents in ["old", "new"] {
            let runner = install_into(&directory, NAME, |destination| {
                extract_program(contents, ROSEMARY_INSIDE_APPIMAGE, destination)
            });
            assert_eq!(runner.unwrap(), RUNNER);
        }
        let [runner] = &installed_in(&directory)[..] else {
            panic!("expected one runner");
        };
        assert_eq!(runner.name, RUNNER);
        assert_eq!(fs::read_to_string(&runner.executable).unwrap(), "new");
        assert_eq!(files_in(&directory), 1);

        assert!(remove_from(&directory, "AppImage: ../elsewhere").is_err());
        assert!(remove_from(&directory, "Quadra").is_err());
        remove_from(&directory, RUNNER).unwrap();
        assert_eq!(files_in(&directory), 0);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_failed_install_keeps_the_runner_that_was_there() {
        let directory = test_directory("refused");
        install_into(&directory, NAME, |destination| {
            extract_program("working", ROSEMARY_INSIDE_APPIMAGE, destination)
        })
        .unwrap();

        let other_program = install_into(&directory, NAME, |destination| {
            extract_program("other", "bin/other", destination)
        });
        let damaged = install_into(&directory, NAME, |_| anyhow::bail!("damaged"));
        assert!(other_program.is_err() && damaged.is_err());
        assert_eq!(runner_names(&directory), [RUNNER]);
        assert_eq!(files_in(&directory), 1);
        fs::remove_dir_all(directory).unwrap();
    }
}
