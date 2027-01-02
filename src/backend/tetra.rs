pub mod joining;
mod meta_account;
pub mod roblox;

use super::background::Progress;
use super::download::{checksum_listed_for, download_file, sha256_of_file};
use super::paths;
use super::req_agent::get_text;
use crate::i18n::tr;
use crate::utils::program_starts;
use anyhow::{Context, bail, ensure};
pub use meta_account::{is_signed_in as is_signed_in_to_meta, sign_out as sign_out_of_meta};
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const LATEST_RELEASE_URL: &str = "https://github.com/QuadraHQ/Tetra/releases/latest/download";
const EXECUTABLE: &str = "tetra";
const RUNNABLE: u32 = 0o755;
const NO_UPDATE_VARIABLE: &str = "TETRA_NO_UPDATE";
const OWN_LAUNCHER_ARGUMENT: &str = "gui";

pub fn executable() -> PathBuf {
    paths::tetra_directory().join(EXECUTABLE)
}

pub fn is_installed() -> bool {
    executable().is_file()
}

pub fn never_update_itself(command: &mut Command) {
    command.env(NO_UPDATE_VARIABLE, "1");
}

pub fn own_launcher() -> Command {
    let mut command = Command::new(executable());
    command
        .arg(OWN_LAUNCHER_ARGUMENT)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    never_update_itself(&mut command);
    command
}

pub fn install_or_update(progress: &Progress) -> anyhow::Result<()> {
    progress.step(tr!("Checking for a newer Tetra"));
    let updated = install_if_newer(progress);
    match updated {
        Err(error) if is_installed() => {
            eprintln!("Couldn't update Tetra, using the current one: {error:#}");
            Ok(())
        }
        updated => updated,
    }
}

fn install_if_newer(progress: &Progress) -> anyhow::Result<()> {
    let build = build_for(std::env::consts::ARCH)?;
    let checksums = get_text(&format!("{LATEST_RELEASE_URL}/{build}.sha256"))?;
    let newest =
        checksum_listed_for(&checksums, build).context(tr!("The newest Tetra has no checksum."))?;
    let executable = executable();
    if executable.is_file() && sha256_of_file(&executable)? == newest {
        return Ok(());
    }

    progress.step(tr!("Downloading Tetra"));
    let downloaded = executable.with_extension("new");
    download_file(
        &format!("{LATEST_RELEASE_URL}/{build}"),
        &downloaded,
        progress,
    )?;
    put_in_place(&downloaded, &newest, &executable).inspect_err(|_| {
        let _ = fs::remove_file(&downloaded);
    })
}

fn put_in_place(downloaded: &Path, checksum: &str, executable: &Path) -> anyhow::Result<()> {
    ensure!(
        sha256_of_file(downloaded)? == checksum,
        tr!("The downloaded Tetra is damaged. Try again.")
    );
    fs::set_permissions(downloaded, Permissions::from_mode(RUNNABLE))?;
    ensure!(
        program_starts(downloaded),
        tr!("Tetra can't start on this system. It needs SDL3. Install it and try again.")
    );
    fs::rename(downloaded, executable)?;
    Ok(())
}

fn build_for(architecture: &str) -> anyhow::Result<&'static str> {
    match architecture {
        "x86_64" => Ok("tetra-x86_64-linux-arm64-translation"),
        "aarch64" => Ok("tetra-aarch64-linux"),
        other => bail!(
            "{}",
            tr!("There is no Tetra for {arch} computers.", arch = other)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn downloaded_into(name: &str, contents: &str) -> (PathBuf, PathBuf) {
        let directory =
            std::env::temp_dir().join(format!("quadra-tetra-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let downloaded = directory.join("tetra.new");
        fs::write(&downloaded, contents).unwrap();
        (downloaded, directory.join("tetra"))
    }

    #[test]
    fn a_working_download_replaces_the_old_tetra() {
        let (downloaded, executable) = downloaded_into("working", "#!/bin/sh\nexit 0\n");
        fs::write(&executable, "old").unwrap();
        let checksum = sha256_of_file(&downloaded).unwrap();

        put_in_place(&downloaded, &checksum, &executable).unwrap();

        assert_eq!(sha256_of_file(&executable).unwrap(), checksum);
        fs::remove_dir_all(executable.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_damaged_or_broken_download_leaves_the_old_tetra_alone() {
        let (downloaded, executable) = downloaded_into("broken", "#!/bin/sh\nexit 1\n");
        fs::write(&executable, "old").unwrap();
        let checksum = sha256_of_file(&downloaded).unwrap();

        assert!(put_in_place(&downloaded, "other", &executable).is_err());
        assert!(put_in_place(&downloaded, &checksum, &executable).is_err());

        assert_eq!(fs::read_to_string(&executable).unwrap(), "old");
        fs::remove_dir_all(executable.parent().unwrap()).unwrap();
    }

    #[test]
    fn tetra_never_updates_itself() {
        let command = own_launcher();
        let no_update = command
            .get_envs()
            .find(|(name, _)| *name == NO_UPDATE_VARIABLE);
        assert_eq!(no_update.unwrap().1.unwrap(), "1");
    }
}
