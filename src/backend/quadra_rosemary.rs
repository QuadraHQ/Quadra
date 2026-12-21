mod release;

use super::background::{Progress, run_quietly};
use super::download::{
    checksum_listed_for, download_file, remove_directory_if_present, replace_directory,
    sha256_of_file,
};
use super::paths;
use super::req_agent::get_text;
use super::updater::version::Version;
use crate::state::{AppState, RosemaryVersion, RosemaryVersions};
use anyhow::{Context, bail, ensure};
use flate2::read::GzDecoder;
use release::{Archive, RosemaryRelease};
use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const EXECUTABLE_INSIDE_ARCHIVE: &str = "Rosemary/bin/rosemary";
const WEB_VIEW_LIBRARY: &str = "libwebkitgtk-6.0.so.4";

thread_local! {
    static AVAILABLE_UPDATE: RefCell<Option<RosemaryRelease>> = const { RefCell::new(None) };
    static RELEASES: RefCell<Vec<RosemaryRelease>> = const { RefCell::new(Vec::new()) };
    static RELEASES_WERE_REQUESTED: Cell<bool> = const { Cell::new(false) };
}

pub fn executable() -> PathBuf {
    executable_of(&installed_version().unwrap_or_default())
}

pub fn executable_of(version: &str) -> PathBuf {
    paths::quadra_rosemary_directory(version).join(EXECUTABLE_INSIDE_ARCHIVE)
}

pub fn pinned_runner_name(version: &str) -> String {
    format!("Quadra {version}")
}

pub fn installed_version() -> Option<String> {
    installed_versions().into_iter().next()
}

pub fn installed_versions() -> Vec<String> {
    installed_versions_in(&paths::quadra_rosemary_versions_directory())
}

fn installed_versions_in(versions_directory: &Path) -> Vec<String> {
    let installed = fs::read_dir(versions_directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join(EXECUTABLE_INSIDE_ARCHIVE).is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    newest_first(installed)
}

fn newest_first(names: Vec<String>) -> Vec<String> {
    let mut versions: Vec<(Version, String)> = names
        .into_iter()
        .filter_map(|name| Some((Version::parse(&name)?, name)))
        .collect();
    versions.sort_by(|(first, _), (second, _)| second.cmp(first));
    versions.into_iter().map(|(_, name)| name).collect()
}

pub fn refresh_versions(state: &AppState) {
    let released = RELEASES.with_borrow(|releases| {
        releases
            .iter()
            .map(|release| release.version.clone())
            .collect()
    });
    let versions = installed_and_released(installed_versions(), released);
    if state.rosemary_versions() != versions {
        state.set_rosemary_versions(versions);
    }
}

fn installed_and_released(installed: Vec<String>, released: Vec<String>) -> RosemaryVersions {
    let mut names = newest_first([installed.clone(), released].concat());
    names.dedup();
    RosemaryVersions(
        names
            .into_iter()
            .map(|name| RosemaryVersion {
                installed: installed.contains(&name),
                name,
            })
            .collect(),
    )
}

pub fn load_releases(state: &AppState) {
    if RELEASES_WERE_REQUESTED.replace(true) {
        return;
    }

    let state = state.clone();
    run_quietly(release::all, move |releases| match releases {
        Ok(releases) => {
            RELEASES.set(releases);
            refresh_versions(&state);
        }
        Err(error) => {
            RELEASES_WERE_REQUESTED.set(false);
            eprintln!("Couldn't get the list of Rosemary versions: {error:#}");
        }
    });
}

pub fn release_of(version: &str) -> Option<RosemaryRelease> {
    RELEASES.with_borrow(|releases| {
        releases
            .iter()
            .find(|release| release.version == version)
            .cloned()
    })
}

pub fn install_latest(progress: &Progress) -> anyhow::Result<()> {
    progress.step("Finding the latest Rosemary");
    let latest = release::newest()?.with_context(|| {
        format!(
            "No Quadra build of Rosemary has been released for {} computers yet. \
             Install Rosemary yourself or with Butter instead.",
            std::env::consts::ARCH
        )
    })?;
    install(&latest, progress)
}

pub fn look_for_update(state: &AppState) {
    let Some(installed) = installed_version() else {
        set_available_update(state, None);
        return;
    };

    let state = state.clone();
    run_quietly(
        move || release::newest_after(&installed),
        move |newest| match newest {
            Ok(newest) => {
                set_available_update(&state, newest);
                forget_installed_update(&state);
            }
            Err(error) => eprintln!("Couldn't check for a newer Rosemary: {error:#}"),
        },
    );
}

fn set_available_update(state: &AppState, release: Option<RosemaryRelease>) {
    state.set_newer_quadra_rosemary(
        release
            .as_ref()
            .map(|release| release.version.clone())
            .unwrap_or_default(),
    );
    AVAILABLE_UPDATE.set(release);
}

pub fn available_update() -> Option<RosemaryRelease> {
    AVAILABLE_UPDATE.with_borrow(Clone::clone)
}

pub fn forget_installed_update(state: &AppState) {
    let newer = Version::parse(&state.newer_quadra_rosemary());
    let installed = installed_version().and_then(|installed| Version::parse(&installed));
    if newer.is_some() && installed >= newer {
        set_available_update(state, None);
    }
}

pub fn version_superseded_by_update(state: &AppState) -> Option<String> {
    superseded_among(&installed_versions(), state)
}

fn superseded_among(installed_newest_first: &[String], state: &AppState) -> Option<String> {
    let newest = installed_newest_first.first()?;
    let selected_runners = [state.runner(), state.studio_runner()];
    (!selected_runners.contains(&pinned_runner_name(newest))).then(|| newest.clone())
}

pub fn update(
    release: &RosemaryRelease,
    superseded_version: Option<&str>,
    progress: &Progress,
) -> anyhow::Result<()> {
    install(release, progress)?;
    if let Some(superseded_version) = superseded_version
        && let Err(error) = remove(superseded_version)
    {
        eprintln!("Couldn't remove the old Rosemary {superseded_version}: {error:#}");
    }
    Ok(())
}

pub fn remove(version: &str) -> anyhow::Result<()> {
    remove_from(&paths::quadra_rosemary_versions_directory(), version)
}

fn remove_from(versions_directory: &Path, version: &str) -> anyhow::Result<()> {
    let installed_version = installed_versions_in(versions_directory)
        .into_iter()
        .find(|installed| installed == version)
        .with_context(|| format!("Rosemary {version} isn't installed."))?;
    remove_directory_if_present(&versions_directory.join(installed_version))
}

pub fn install(release: &RosemaryRelease, progress: &Progress) -> anyhow::Result<()> {
    let version = &release.version;
    progress.step(format!("Finding the checksum of Rosemary {version}"));
    let checksums = get_text(&release.checksums_url)?;

    let destination = paths::quadra_rosemary_directory(version);
    let unpacking = destination.with_file_name(format!(".{version}.unpacking"));
    unpack_working_build(release, web_views_can_open(), &unpacking, |archive| {
        download_and_unpack(version, archive, &checksums, &unpacking, progress)
    })?;
    replace_directory(&unpacking, &destination)
}

fn unpack_working_build(
    release: &RosemaryRelease,
    web_views_can_open: bool,
    unpacking: &Path,
    unpack: impl Fn(&Archive) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if web_views_can_open && let Some(light_archive) = &release.light_archive {
        unpack(light_archive)?;
        if starts(&unpacking.join(EXECUTABLE_INSIDE_ARCHIVE)) {
            return Ok(());
        }
        remove_directory_if_present(unpacking)?;
    }

    let steam_tool_archive = release.steam_tool_archive.as_ref().with_context(|| {
        format!(
            "Rosemary {} can't run on this system. It needs WebKitGTK 6.0, libcurl, \
             libxkbcommon, zlib and glibc 2.39 or newer.",
            release.version
        )
    })?;
    unpack(steam_tool_archive)
}

fn web_views_can_open() -> bool {
    unsafe { libloading::Library::new(WEB_VIEW_LIBRARY) }
        .map(std::mem::forget)
        .is_ok()
}

fn starts(rosemary: &Path) -> bool {
    Command::new(rosemary)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn download_and_unpack(
    version: &str,
    archive: &Archive,
    checksums: &str,
    unpacking: &Path,
    progress: &Progress,
) -> anyhow::Result<()> {
    let expected_checksum = checksum_listed_for(checksums, &archive.name).with_context(|| {
        format!(
            "Rosemary {version}'s checksums don't list {}, so it wasn't installed.",
            archive.name
        )
    })?;

    let downloaded = paths::downloads_directory().join(&archive.name);
    progress.step(format!("Downloading Rosemary {version}"));
    download_file(&archive.url, &downloaded, progress)?;

    progress.step("Verifying Rosemary");
    let checksum = sha256_of_file(&downloaded)?;
    if checksum != expected_checksum {
        let _ = fs::remove_file(&downloaded);
        bail!(
            "The Rosemary download is damaged: its SHA-256 is {checksum}, but {expected_checksum} was expected."
        );
    }

    progress.step(format!("Unpacking Rosemary {version}"));
    remove_directory_if_present(unpacking)?;
    fs::create_dir_all(unpacking)?;

    let mut tar = tar::Archive::new(GzDecoder::new(File::open(&downloaded)?));
    tar.set_preserve_permissions(true);
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let stayed_inside = entry
            .unpack_in(unpacking)
            .with_context(|| format!("Couldn't unpack {}", path.display()))?;
        ensure!(
            stayed_inside,
            "Refused to unpack {}: it points outside the archive.",
            path.display()
        );
    }

    ensure!(
        unpacking.join(EXECUTABLE_INSIDE_ARCHIVE).is_file(),
        "The Rosemary download has no {EXECUTABLE_INSIDE_ARCHIVE}."
    );
    let _ = fs::remove_file(&downloaded);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::QUADRA_RUNNER;
    use crate::utils::find_in_path;
    use gtk::glib;
    use std::os::unix::fs::symlink;

    fn test_directory(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("quadra-rosemary-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn put_program_as_rosemary(program: &str, build: &Path) {
        let executable = build.join(EXECUTABLE_INSIDE_ARCHIVE);
        fs::create_dir_all(executable.parent().unwrap()).unwrap();
        symlink(find_in_path(program).unwrap(), executable).unwrap();
    }

    fn archive(name: &str) -> Option<Archive> {
        Some(Archive {
            name: name.to_owned(),
            url: String::new(),
        })
    }

    fn release_with(
        light_archive: Option<Archive>,
        steam_tool_archive: Option<Archive>,
    ) -> RosemaryRelease {
        RosemaryRelease {
            version: "v0.6.1-quadra.2".to_owned(),
            checksums_url: String::new(),
            light_archive,
            steam_tool_archive,
        }
    }

    struct Unpacked {
        archives: Vec<String>,
        result: anyhow::Result<()>,
        left_something_behind: bool,
    }

    fn unpack(
        test_name: &str,
        release: &RosemaryRelease,
        web_views_can_open: bool,
        light_build_runs: bool,
    ) -> Unpacked {
        let unpacking = test_directory(test_name);
        let archives = RefCell::new(Vec::new());
        let result = unpack_working_build(release, web_views_can_open, &unpacking, |archive| {
            archives.borrow_mut().push(archive.name.clone());
            let program = if light_build_runs { "true" } else { "false" };
            put_program_as_rosemary(program, &unpacking);
            Ok(())
        });
        let left_something_behind = unpacking.exists();
        let _ = fs::remove_dir_all(&unpacking);
        Unpacked {
            archives: archives.into_inner(),
            result,
            left_something_behind,
        }
    }

    #[test]
    fn the_light_archive_is_used_when_it_starts() {
        let release = release_with(archive("light"), archive("steam"));
        let unpacked = unpack("light", &release, true, true);
        assert!(unpacked.result.is_ok());
        assert_eq!(unpacked.archives, ["light"]);
    }

    #[test]
    fn the_steam_tool_is_used_when_the_light_build_cannot_work_here() {
        let release = release_with(archive("light"), archive("steam"));
        let unpacked = unpack("broken", &release, true, false);
        assert!(unpacked.result.is_ok());
        assert_eq!(unpacked.archives, ["light", "steam"]);

        let unpacked = unpack("no-web-views", &release, false, true);
        assert!(unpacked.result.is_ok());
        assert_eq!(unpacked.archives, ["steam"]);

        let unpacked = unpack(
            "steam-only",
            &release_with(None, archive("steam")),
            true,
            true,
        );
        assert!(unpacked.result.is_ok());
        assert_eq!(unpacked.archives, ["steam"]);
    }

    #[test]
    fn a_light_build_that_cannot_start_is_refused_and_cleaned_up() {
        let release = release_with(archive("light"), None);
        let unpacked = unpack("refused", &release, true, false);
        assert!(unpacked.result.is_err());
        assert!(!unpacked.left_something_behind);
    }

    #[test]
    fn installed_and_released_versions_are_merged_newest_first() {
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let versions = installed_and_released(
            names(&["v0.5.0-quadra.9", "v0.4.0-quadra.1"]),
            names(&["v0.5.0-quadra.10", "v0.6.0-quadra.1", "v0.5.0-quadra.9"]),
        );
        assert_eq!(versions.newest_installed(), Some("v0.5.0-quadra.9"));
        let listed: Vec<(&str, bool)> = versions
            .0
            .iter()
            .map(|version| (version.name.as_str(), version.installed))
            .collect();
        assert_eq!(
            listed,
            [
                ("v0.6.0-quadra.1", false),
                ("v0.5.0-quadra.10", false),
                ("v0.5.0-quadra.9", true),
                ("v0.4.0-quadra.1", true),
            ]
        );
    }

    #[test]
    fn only_a_listed_installed_version_can_be_removed() {
        let root = test_directory("remove");
        let versions = root.join("versions");
        for version in ["v0.5.0-quadra.9", "v0.5.0-quadra.10"] {
            put_program_as_rosemary("true", &versions.join(version));
        }
        put_program_as_rosemary("true", &root.join("outside"));
        put_program_as_rosemary("true", &versions.join(".v0.6.0-quadra.1.unpacking"));
        assert_eq!(
            installed_versions_in(&versions),
            ["v0.5.0-quadra.10", "v0.5.0-quadra.9"]
        );

        for name in ["", ".", "..", "../outside", "v0.4.0-quadra.1"] {
            assert!(remove_from(&versions, name).is_err(), "{name}");
        }
        assert!(root.join("outside").exists());

        remove_from(&versions, "v0.5.0-quadra.10").unwrap();
        assert_eq!(installed_versions_in(&versions), ["v0.5.0-quadra.9"]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_update_supersedes_the_newest_version_unless_a_runner_is_pinned_to_it() {
        let installed = ["v0.6.0-quadra.1", "v0.5.0-quadra.12"].map(str::to_owned);
        let state: AppState = glib::Object::new();
        let superseded = || superseded_among(&installed, &state);

        state.set_runner(QUADRA_RUNNER);
        assert_eq!(superseded().as_deref(), Some("v0.6.0-quadra.1"));
        state.set_runner(pinned_runner_name("v0.5.0-quadra.12"));
        assert_eq!(superseded().as_deref(), Some("v0.6.0-quadra.1"));
        state.set_runner(pinned_runner_name("v0.6.0-quadra.1"));
        assert_eq!(superseded(), None);

        state.set_runner(QUADRA_RUNNER);
        state.set_studio_runner(pinned_runner_name("v0.6.0-quadra.1"));
        assert_eq!(superseded(), None);
    }
}
