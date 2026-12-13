use super::background::Progress;
use super::download::{checksum_listed_for, download_file, sha256_of_file};
use super::paths;
use super::req_agent::get_text;
use anyhow::{Context, ensure};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const LATEST_RELEASE_URL: &str =
    "https://github.com/QuadraHQ/QuadraVR-Android/releases/latest/download";
const RUNTIME_ASSET: &str = "quadrahq-vr-x86_64-linux";
const RUNTIME_EXECUTABLE: &str = "quadrahq-vr";

pub fn runtime_executable() -> PathBuf {
    paths::vr_directory().join(RUNTIME_EXECUTABLE)
}

pub fn runtime_is_installed() -> bool {
    runtime_executable().is_file()
}

pub fn install_runtime(progress: &Progress) -> anyhow::Result<()> {
    progress.step("Downloading the VR runtime");
    let checksums = get_text(&format!("{LATEST_RELEASE_URL}/{RUNTIME_ASSET}.sha256"))?;
    let expected = checksum_listed_for(&checksums, RUNTIME_ASSET)
        .context("The VR runtime release has no checksum for its download")?;

    let downloaded = runtime_executable().with_extension("download");
    download_file(
        &format!("{LATEST_RELEASE_URL}/{RUNTIME_ASSET}"),
        &downloaded,
        progress,
    )?;
    let actual = sha256_of_file(&downloaded)?;
    ensure!(
        actual == expected,
        "The VR runtime download doesn't match its checksum, so it wasn't installed."
    );

    fs::set_permissions(&downloaded, fs::Permissions::from_mode(0o755))?;
    fs::rename(&downloaded, runtime_executable())?;
    Ok(())
}
