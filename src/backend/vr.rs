use super::background::Progress;
use super::download::{download_file, remove_directory_if_present, replace_directory};
use super::paths;
use super::req_agent;
use anyhow::{Context, ensure};
use serde::Deserialize;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

const RUNTIME_ARTIFACT_URL: &str = "https://nightly.link/QuadraHQ/QuadraVR-Android/workflows/release/main/quadrahq-vr-x86_64-linux.zip";
const RUNTIME_EXECUTABLE: &str = "quadrahq-vr";
const ROBLOX_LIBRARY: &str = "libroblox.so";
const ASSETS_INSIDE_APK: &str = "assets";
const LIBRARIES_INSIDE_APK: &str = "lib/x86_64";
const EXTRACTED_VERSION_FILE: &str = "version-code";
const APK_MANIFEST_URL: &str = "https://manifest.quadrahq.org/roblox/apk";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApkManifest {
    version_code: u64,
    base: String,
    config: SplitApk,
}

#[derive(Deserialize)]
struct SplitApk {
    url: String,
}

pub fn runtime_executable() -> PathBuf {
    paths::vr_directory().join(RUNTIME_EXECUTABLE)
}

pub fn runtime_is_installed() -> bool {
    runtime_executable().is_file()
}

pub fn install_runtime(progress: &Progress) -> anyhow::Result<()> {
    progress.step("Downloading the VR runtime");
    let archive_path = paths::downloads_directory().join("quadrahq-vr.zip");
    download_file(RUNTIME_ARTIFACT_URL, &archive_path, progress)?;

    let mut archive = ZipArchive::new(File::open(&archive_path)?)
        .context("The VR runtime download isn't a zip archive")?;
    let mut executable = archive
        .by_name(RUNTIME_EXECUTABLE)
        .context("The VR runtime download has no quadrahq-vr in it")?;
    let unfinished_path = runtime_executable().with_extension("partial");
    fs::create_dir_all(paths::vr_directory())?;
    io::copy(&mut executable, &mut File::create(&unfinished_path)?)?;
    fs::set_permissions(&unfinished_path, fs::Permissions::from_mode(0o755))?;
    fs::rename(&unfinished_path, runtime_executable())?;

    let _ = fs::remove_file(&archive_path);
    Ok(())
}

pub fn prepare_payload(progress: &Progress) -> anyhow::Result<PathBuf> {
    let payload = paths::vr_directory().join("payload");
    let library = payload.join(ROBLOX_LIBRARY);
    progress.step("Checking for a newer Roblox for VR");
    let manifest = match req_agent::get_json::<ApkManifest>(APK_MANIFEST_URL) {
        Ok(manifest) => manifest,
        Err(error) if library.is_file() => {
            eprintln!(
                "Couldn't check for a newer Roblox for VR, launching with the current one: {error:#}"
            );
            return Ok(library);
        }
        Err(error) => return Err(error),
    };
    let version_code = manifest.version_code.to_string();
    let extracted_version = fs::read_to_string(payload.join(EXTRACTED_VERSION_FILE)).ok();
    if library.is_file() && extracted_version.as_deref() == Some(version_code.as_str()) {
        return Ok(library);
    }

    let base_apk = paths::downloads_directory().join("roblox.apk");
    let libraries_apk = paths::downloads_directory().join("roblox-x86_64.apk");
    progress.step("Downloading Roblox's Android app");
    download_file(&manifest.base, &base_apk, progress)?;
    progress.step("Downloading Roblox's x86_64 libraries");
    download_file(&manifest.config.url, &libraries_apk, progress)?;

    progress.step("Extracting Roblox for VR");
    let unfinished_payload = paths::vr_directory().join("payload.partial");
    remove_directory_if_present(&unfinished_payload)?;
    extract_apk(&base_apk, &unfinished_payload)?;
    extract_apk(&libraries_apk, &unfinished_payload)?;
    ensure!(
        unfinished_payload.join(ASSETS_INSIDE_APK).is_dir(),
        "The Roblox app Quadra downloaded has no game assets in it."
    );
    ensure!(
        unfinished_payload.join(ROBLOX_LIBRARY).is_file(),
        "The Roblox libraries Quadra downloaded have no x86_64 libroblox.so in them."
    );
    fs::write(
        unfinished_payload.join(EXTRACTED_VERSION_FILE),
        version_code,
    )?;
    replace_directory(&unfinished_payload, &payload)?;

    let _ = fs::remove_file(&base_apk);
    let _ = fs::remove_file(&libraries_apk);
    Ok(library)
}

fn extract_apk(apk: &Path, destination: &Path) -> anyhow::Result<()> {
    let mut archive = ZipArchive::new(File::open(apk)?)
        .with_context(|| format!("{} isn't an APK", apk.display()))?;
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let Some(place) = file.enclosed_name().as_deref().and_then(place_in_payload) else {
            continue;
        };
        if !file.is_file() {
            continue;
        }
        let output = destination.join(place);
        if let Some(directory) = output.parent() {
            fs::create_dir_all(directory)?;
        }
        io::copy(&mut file, &mut File::create(&output)?)
            .with_context(|| format!("Couldn't extract {}", output.display()))?;
    }
    Ok(())
}

fn place_in_payload(name_inside_apk: &Path) -> Option<PathBuf> {
    if name_inside_apk.starts_with(ASSETS_INSIDE_APK) {
        return Some(name_inside_apk.to_owned());
    }
    let library = name_inside_apk.strip_prefix(LIBRARIES_INSIDE_APK).ok()?;
    (library.components().count() == 1).then(|| library.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{ApkManifest, place_in_payload};
    use std::path::{Path, PathBuf};

    #[test]
    fn reads_the_apk_manifest() {
        let manifest: ApkManifest = serde_json::from_str(
            r#"{"versionCode":25104,
                "base":"https://play.googleapis.com/download/by-token/download?token=base",
                "config":{"name":"config.x86_64","url":"https://play.googleapis.com/download/by-token/download?token=config"}}"#,
        )
        .unwrap();
        assert_eq!(manifest.version_code, 25104);
        assert_eq!(
            manifest.base,
            "https://play.googleapis.com/download/by-token/download?token=base"
        );
        assert_eq!(
            manifest.config.url,
            "https://play.googleapis.com/download/by-token/download?token=config"
        );
    }

    #[test]
    fn keeps_assets_and_x86_64_libraries_only() {
        let placed = |name: &str| place_in_payload(Path::new(name));
        assert_eq!(
            placed("assets/content/a.png"),
            Some(PathBuf::from("assets/content/a.png"))
        );
        assert_eq!(
            placed("lib/x86_64/libroblox.so"),
            Some(PathBuf::from("libroblox.so"))
        );
        assert_eq!(placed("lib/arm64-v8a/libroblox.so"), None);
        assert_eq!(placed("lib/x86_64/nested/lib.so"), None);
        assert_eq!(placed("classes.dex"), None);
    }
}
