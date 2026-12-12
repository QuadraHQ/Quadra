use super::background::Progress;
use super::download::{download_file, remove_directory_if_present, replace_directory};
use super::paths;
use anyhow::{Context, ensure};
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
const EXTRACTED_APK_FILE: &str = "extracted-from";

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

pub fn prepare_payload(apk_or_folder: &Path, progress: &Progress) -> anyhow::Result<PathBuf> {
    let payload = paths::vr_directory().join("payload");
    let library = payload.join(ROBLOX_LIBRARY);
    let source_fingerprint = fingerprint_of(&library_or_apk(apk_or_folder))?;
    let extracted_from = fs::read_to_string(payload.join(EXTRACTED_APK_FILE)).ok();
    if library.is_file() && extracted_from.as_deref() == Some(source_fingerprint.as_str()) {
        return Ok(library);
    }

    progress.step("Extracting the Roblox APK");
    let unfinished_payload = paths::vr_directory().join("payload.partial");
    remove_directory_if_present(&unfinished_payload)?;
    if apk_or_folder.is_dir() {
        copy_unpacked_apk(apk_or_folder, &unfinished_payload)?;
    } else {
        extract_apk(apk_or_folder, &unfinished_payload)?;
    }
    ensure!(
        unfinished_payload.join(ROBLOX_LIBRARY).is_file(),
        "{} has no x86_64 Roblox library. Choose a Roblox APK that includes the x86_64 libraries.",
        apk_or_folder.display()
    );
    fs::write(
        unfinished_payload.join(EXTRACTED_APK_FILE),
        source_fingerprint,
    )?;
    replace_directory(&unfinished_payload, &payload)?;
    Ok(library)
}

fn library_or_apk(apk_or_folder: &Path) -> PathBuf {
    if apk_or_folder.is_dir() {
        apk_or_folder
            .join(LIBRARIES_INSIDE_APK)
            .join(ROBLOX_LIBRARY)
    } else {
        apk_or_folder.to_owned()
    }
}

fn fingerprint_of(source: &Path) -> anyhow::Result<String> {
    let metadata =
        fs::metadata(source).with_context(|| format!("Couldn't find {}", source.display()))?;
    Ok(format!(
        "{}\n{}\n{:?}",
        source.display(),
        metadata.len(),
        metadata.modified()?
    ))
}

fn copy_unpacked_apk(unpacked_apk: &Path, destination: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(destination)?;
    let libraries = unpacked_apk.join(LIBRARIES_INSIDE_APK);
    for library in fs::read_dir(&libraries)
        .with_context(|| format!("Couldn't open {}", libraries.display()))?
    {
        let library = library?.path();
        if let Some(name) = library.file_name().filter(|_| library.is_file()) {
            fs::copy(&library, destination.join(name))
                .with_context(|| format!("Couldn't copy {}", library.display()))?;
        }
    }
    std::os::unix::fs::symlink(
        unpacked_apk.join(ASSETS_INSIDE_APK),
        destination.join(ASSETS_INSIDE_APK),
    )?;
    Ok(())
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
    use super::{copy_unpacked_apk, place_in_payload};
    use std::fs;
    use std::path::{Path, PathBuf};

    #[test]
    fn copies_libraries_and_links_assets_from_an_unpacked_apk() {
        let scratch = std::env::temp_dir().join(format!("quadra-vr-test-{}", std::process::id()));
        let unpacked_apk = scratch.join("apk");
        let payload = scratch.join("payload");
        fs::create_dir_all(unpacked_apk.join("lib/x86_64")).unwrap();
        fs::create_dir_all(unpacked_apk.join("assets/content")).unwrap();
        fs::write(unpacked_apk.join("lib/x86_64/libroblox.so"), "library").unwrap();

        copy_unpacked_apk(&unpacked_apk, &payload).unwrap();

        assert_eq!(
            fs::read_to_string(payload.join("libroblox.so")).unwrap(),
            "library"
        );
        assert!(payload.join("assets/content").is_dir());
        fs::remove_dir_all(&scratch).unwrap();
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
