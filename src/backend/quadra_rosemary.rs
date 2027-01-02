mod release;

use super::appimage_runners::{EXTRACTED_DIRECTORY, extract};
use super::background::{Progress, run_quietly};
use super::download::{
    checksum_listed_for, download_file, remove_directory_if_present, replace_directory,
    sha256_of_file,
};
use super::paths;
use super::req_agent::get_text;
use super::updater::version::Version;
use crate::i18n::tr;
use crate::state::{
    AppState, Choice, PreferredPackage, QUADRA_RUNNER, RosemaryPackage, RosemaryVersion,
    RosemaryVersions,
};
use crate::utils::program_starts;
use anyhow::{Context, bail, ensure};
use flate2::read::GzDecoder;
use release::{Archive, RosemaryRelease};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

const EXECUTABLE_INSIDE_ARCHIVE: &str = "Rosemary/bin/rosemary";
const ROSEMARY_DIRECTORY: &str = "Rosemary";
const ONLY_IN_APPIMAGES: &str = "Rosemary/rosemary.desktop";
const ONLY_IN_STEAM_TOOLS: &str = "Rosemary/toolmanifest.vdf";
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

pub fn latest_version(state: &AppState) -> Option<String> {
    let newer = state.newer_quadra_rosemary();
    if newer.is_empty() {
        state
            .rosemary_versions()
            .newest_installed()
            .map(str::to_owned)
    } else {
        Some(newer)
    }
}

pub fn runner_for_version(state: &AppState, version: &str) -> String {
    if latest_version(state).as_deref() == Some(version) {
        QUADRA_RUNNER.to_owned()
    } else {
        pinned_runner_name(version)
    }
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
    let installed = installed_versions()
        .into_iter()
        .map(|version| {
            let package = package_in(&paths::quadra_rosemary_directory(&version));
            (version, package)
        })
        .collect();
    let released = RELEASES.with_borrow(|releases| {
        releases
            .iter()
            .map(|release| {
                let packages = release.archives.keys().copied().collect();
                (release.version.clone(), packages)
            })
            .collect()
    });
    let versions = installed_and_released(&installed, &released);
    if state.rosemary_versions() != versions {
        state.set_rosemary_versions(versions);
    }
}

fn package_in(version_directory: &Path) -> RosemaryPackage {
    if version_directory.join(ONLY_IN_APPIMAGES).exists() {
        RosemaryPackage::AppImage
    } else if version_directory.join(ONLY_IN_STEAM_TOOLS).exists() {
        RosemaryPackage::SteamTool
    } else {
        RosemaryPackage::SystemLibraries
    }
}

fn installed_and_released(
    installed: &HashMap<String, RosemaryPackage>,
    released: &HashMap<String, Vec<RosemaryPackage>>,
) -> RosemaryVersions {
    let mut names = newest_first(installed.keys().chain(released.keys()).cloned().collect());
    names.dedup();
    RosemaryVersions(
        names
            .into_iter()
            .map(|name| RosemaryVersion {
                installed: installed.get(&name).copied(),
                released: released.get(&name).cloned().unwrap_or_default(),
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

pub fn install_latest(preferred: PreferredPackage, progress: &Progress) -> anyhow::Result<()> {
    progress.step(tr!("Finding the latest Rosemary"));
    let latest = release::newest()?.with_context(|| {
        tr!("No Quadra build of Rosemary has been released for {arch} computers yet. Install Rosemary yourself or with Butter instead.", arch = std::env::consts::ARCH)
    })?;
    install(&latest, preferred, progress)
}

pub fn look_for_update(state: &AppState) {
    let Some(installed) = installed_version() else {
        set_available_update(state, None);
        return;
    };

    let state = state.clone();
    run_quietly(
        {
            let installed = installed.clone();
            move || release::newest_after(&installed)
        },
        move |newest| match newest {
            Ok(newest) => {
                if newest.is_none() {
                    replace_pin_with_latest(&state, &installed);
                }
                set_available_update(&state, newest);
                forget_installed_update(&state);
            }
            Err(error) => eprintln!("Couldn't check for a newer Rosemary: {error:#}"),
        },
    );
}

fn replace_pin_with_latest(state: &AppState, latest: &str) {
    let pinned_to_latest = pinned_runner_name(latest);
    if state.runner() == pinned_to_latest {
        state.set_runner(QUADRA_RUNNER);
    }
    if state.studio_runner() == pinned_to_latest {
        state.set_studio_runner(QUADRA_RUNNER);
    }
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
    preferred: PreferredPackage,
    superseded_version: Option<&str>,
    progress: &Progress,
) -> anyhow::Result<()> {
    install(release, preferred, progress)?;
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
        .with_context(|| tr!("Rosemary {version} isn't installed.", version = version))?;
    remove_directory_if_present(&versions_directory.join(installed_version))
}

pub fn install(
    release: &RosemaryRelease,
    preferred: PreferredPackage,
    progress: &Progress,
) -> anyhow::Result<()> {
    let version = &release.version;
    progress.step(tr!(
        "Finding the checksum of Rosemary {version}",
        version = version
    ));
    let checksums = get_text(&release.checksums_url)?;

    let destination = paths::quadra_rosemary_directory(version);
    let unpacking = destination.with_file_name(format!(".{version}.unpacking"));
    unpack_working_build(
        release,
        preferred,
        web_views_can_open(),
        &unpacking,
        |package, archive| {
            download_and_unpack(version, package, archive, &checksums, &unpacking, progress)
        },
    )?;
    replace_directory(&unpacking, &destination)
}

fn unpack_working_build(
    release: &RosemaryRelease,
    preferred: PreferredPackage,
    web_views_can_open: bool,
    unpacking: &Path,
    unpack: impl Fn(RosemaryPackage, &Archive) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let version = &release.version;
    let candidates: Vec<(RosemaryPackage, &Archive)> = release
        .archives
        .iter()
        .map(|(package, archive)| (*package, archive))
        .filter(|(package, _)| preferred.package().is_none_or(|wanted| wanted == *package))
        .collect();
    ensure!(
        !candidates.is_empty(),
        "{}",
        tr!(
            "Rosemary {version} has no \"{package}\" package. Choose another package in Settings.",
            version = version,
            package = preferred.label()
        )
    );

    for (package, archive) in candidates {
        let needs_system_libraries = package == RosemaryPackage::SystemLibraries;
        if needs_system_libraries && !web_views_can_open {
            continue;
        }
        unpack(package, archive)?;
        if !needs_system_libraries || program_starts(&unpacking.join(EXECUTABLE_INSIDE_ARCHIVE)) {
            return Ok(());
        }
        remove_directory_if_present(unpacking)?;
    }

    bail!(
        "{}",
        tr!(
            "Rosemary {version} can't use this system's libraries. It needs WebKitGTK 6.0, libcurl, libxkbcommon, zlib and glibc 2.39 or newer. Install them, or choose a package that bundles its libraries.",
            version = version
        )
    )
}

fn web_views_can_open() -> bool {
    unsafe { libloading::Library::new(WEB_VIEW_LIBRARY) }
        .map(std::mem::forget)
        .is_ok()
}

fn download_and_unpack(
    version: &str,
    package: RosemaryPackage,
    archive: &Archive,
    checksums: &str,
    unpacking: &Path,
    progress: &Progress,
) -> anyhow::Result<()> {
    let expected_checksum = checksum_listed_for(checksums, &archive.name).with_context(|| {
        tr!(
            "Rosemary {version}'s checksums don't list {name}, so it wasn't installed.",
            version = version,
            name = archive.name
        )
    })?;

    let downloaded = paths::downloads_directory().join(&archive.name);
    progress.step(tr!("Downloading Rosemary {version}", version = version));
    download_file(&archive.url, &downloaded, progress)?;

    progress.step(tr!("Verifying Rosemary"));
    let checksum = sha256_of_file(&downloaded)?;
    if checksum != expected_checksum {
        let _ = fs::remove_file(&downloaded);
        bail!(
            "{}",
            tr!(
                "The Rosemary download is damaged: its SHA-256 is {checksum}, but {expected_checksum} was expected.",
                checksum = checksum,
                expected_checksum = expected_checksum
            )
        );
    }

    progress.step(tr!("Unpacking Rosemary {version}", version = version));
    remove_directory_if_present(unpacking)?;
    fs::create_dir_all(unpacking)?;

    match package {
        RosemaryPackage::AppImage => {
            extract(&downloaded, unpacking)?;
            fs::rename(
                unpacking.join(EXTRACTED_DIRECTORY),
                unpacking.join(ROSEMARY_DIRECTORY),
            )
            .context(tr!("The Rosemary AppImage is empty."))?;
        }
        RosemaryPackage::SystemLibraries | RosemaryPackage::SteamTool => {
            unpack_tar(&downloaded, unpacking)?;
        }
    }

    ensure!(
        unpacking.join(EXECUTABLE_INSIDE_ARCHIVE).is_file(),
        "{}",
        tr!(
            "The Rosemary download has no {file}.",
            file = EXECUTABLE_INSIDE_ARCHIVE
        )
    );
    let _ = fs::remove_file(&downloaded);

    Ok(())
}

fn unpack_tar(archive: &Path, destination: &Path) -> anyhow::Result<()> {
    let mut tar = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    tar.set_preserve_permissions(true);
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let stayed_inside = entry
            .unpack_in(destination)
            .with_context(|| tr!("Couldn't unpack {path}", path = path.display()))?;
        ensure!(
            stayed_inside,
            "{}",
            tr!(
                "Refused to unpack {path}: it points outside the archive.",
                path = path.display()
            )
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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

    const ALL_PACKAGES: [RosemaryPackage; 3] = [
        RosemaryPackage::SystemLibraries,
        RosemaryPackage::SteamTool,
        RosemaryPackage::AppImage,
    ];

    fn release_with(packages: &[RosemaryPackage]) -> RosemaryRelease {
        let archive = |package: &RosemaryPackage| Archive {
            name: package.label().to_owned(),
            url: String::new(),
        };
        RosemaryRelease {
            version: "v0.6.1-quadra.2".to_owned(),
            checksums_url: String::new(),
            archives: packages
                .iter()
                .map(|package| (*package, archive(package)))
                .collect(),
        }
    }

    #[derive(Clone, Copy)]
    struct System {
        web_views_can_open: bool,
        runs_system_libraries_build: bool,
    }

    const CAPABLE_SYSTEM: System = System {
        web_views_can_open: true,
        runs_system_libraries_build: true,
    };
    const WITHOUT_WEB_VIEWS: System = System {
        web_views_can_open: false,
        ..CAPABLE_SYSTEM
    };
    const WITH_OLD_LIBRARIES: System = System {
        runs_system_libraries_build: false,
        ..CAPABLE_SYSTEM
    };

    struct Unpacked {
        packages: Vec<RosemaryPackage>,
        result: anyhow::Result<()>,
        left_something_behind: bool,
    }

    fn unpack(
        test_name: &str,
        released: &[RosemaryPackage],
        preferred: PreferredPackage,
        system: System,
    ) -> Unpacked {
        let unpacking = test_directory(test_name);
        let packages = RefCell::new(Vec::new());
        let result = unpack_working_build(
            &release_with(released),
            preferred,
            system.web_views_can_open,
            &unpacking,
            |package, _| {
                packages.borrow_mut().push(package);
                let program = if system.runs_system_libraries_build {
                    "bash"
                } else {
                    "false"
                };
                put_program_as_rosemary(program, &unpacking);
                Ok(())
            },
        );
        let left_something_behind = unpacking.join(EXECUTABLE_INSIDE_ARCHIVE).exists();
        let _ = fs::remove_dir_all(&unpacking);
        Unpacked {
            packages: packages.into_inner(),
            result,
            left_something_behind,
        }
    }

    #[test]
    fn automatic_takes_the_first_package_that_works_here() {
        use RosemaryPackage::{AppImage, SteamTool, SystemLibraries};
        let cases: [(&[RosemaryPackage], System, &[RosemaryPackage]); 5] = [
            (&ALL_PACKAGES, CAPABLE_SYSTEM, &[SystemLibraries]),
            (
                &ALL_PACKAGES,
                WITH_OLD_LIBRARIES,
                &[SystemLibraries, SteamTool],
            ),
            (&ALL_PACKAGES, WITHOUT_WEB_VIEWS, &[SteamTool]),
            (&[SteamTool, AppImage], CAPABLE_SYSTEM, &[SteamTool]),
            (&[SystemLibraries, AppImage], WITHOUT_WEB_VIEWS, &[AppImage]),
        ];
        for (released, system, unpacked_packages) in cases {
            let unpacked = unpack("automatic", released, PreferredPackage::Automatic, system);
            assert!(unpacked.result.is_ok());
            assert_eq!(unpacked.packages, unpacked_packages);
        }
    }

    #[test]
    fn a_chosen_package_is_the_only_one_tried() {
        for preferred in [
            PreferredPackage::SystemLibraries,
            PreferredPackage::SteamTool,
            PreferredPackage::AppImage,
        ] {
            let unpacked = unpack("chosen", &ALL_PACKAGES, preferred, CAPABLE_SYSTEM);
            assert!(unpacked.result.is_ok());
            assert_eq!(unpacked.packages, [preferred.package().unwrap()]);
        }
    }

    #[test]
    fn a_chosen_package_that_was_not_released_is_refused() {
        let unpacked = unpack(
            "unreleased",
            &[RosemaryPackage::SteamTool, RosemaryPackage::AppImage],
            PreferredPackage::SystemLibraries,
            CAPABLE_SYSTEM,
        );
        let problem = unpacked.result.unwrap_err().to_string();
        assert!(problem.contains("System libraries"), "{problem}");
        assert_eq!(unpacked.packages, []);
    }

    #[test]
    fn system_libraries_that_cannot_work_here_are_refused_and_cleaned_up() {
        for system in [WITHOUT_WEB_VIEWS, WITH_OLD_LIBRARIES] {
            let unpacked = unpack(
                "refused",
                &ALL_PACKAGES,
                PreferredPackage::SystemLibraries,
                system,
            );
            let problem = unpacked.result.unwrap_err().to_string();
            assert!(problem.contains("WebKitGTK 6.0"), "{problem}");
            assert!(!unpacked.packages.contains(&RosemaryPackage::SteamTool));
            assert!(!unpacked.left_something_behind);
        }
    }

    #[test]
    fn the_installed_package_is_recognized_by_its_files() {
        let directory = test_directory("package");
        put_program_as_rosemary("true", &directory);
        assert_eq!(package_in(&directory), RosemaryPackage::SystemLibraries);
        fs::write(directory.join(ONLY_IN_STEAM_TOOLS), "").unwrap();
        assert_eq!(package_in(&directory), RosemaryPackage::SteamTool);
        fs::remove_file(directory.join(ONLY_IN_STEAM_TOOLS)).unwrap();
        fs::write(directory.join(ONLY_IN_APPIMAGES), "").unwrap();
        assert_eq!(package_in(&directory), RosemaryPackage::AppImage);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn installed_and_released_versions_are_merged_newest_first() {
        use RosemaryPackage::{AppImage, SteamTool, SystemLibraries};
        let installed = [
            ("v0.5.0-quadra.9", AppImage),
            ("v0.4.0-quadra.1", SteamTool),
        ];
        let released = [
            ("v0.5.0-quadra.10", vec![SteamTool, AppImage]),
            ("v0.6.0-quadra.1", ALL_PACKAGES.to_vec()),
            ("v0.5.0-quadra.9", vec![SteamTool, AppImage]),
        ];
        let versions = installed_and_released(
            &installed
                .map(|(name, package)| (name.to_owned(), package))
                .into(),
            &released
                .map(|(name, packages)| (name.to_owned(), packages))
                .into(),
        );
        assert_eq!(versions.newest_installed(), Some("v0.5.0-quadra.9"));
        let listed: Vec<_> = versions
            .0
            .iter()
            .map(|version| {
                (
                    version.name.as_str(),
                    version.installed,
                    version.released.as_slice(),
                )
            })
            .collect();
        assert_eq!(
            listed,
            [
                (
                    "v0.6.0-quadra.1",
                    None,
                    &[SystemLibraries, SteamTool, AppImage][..]
                ),
                ("v0.5.0-quadra.10", None, &[SteamTool, AppImage]),
                ("v0.5.0-quadra.9", Some(AppImage), &[SteamTool, AppImage]),
                ("v0.4.0-quadra.1", Some(SteamTool), &[]),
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

    fn state_with_installed(versions: &[&str]) -> AppState {
        let state: AppState = glib::Object::new();
        let installed = versions
            .iter()
            .map(|version| ((*version).to_owned(), RosemaryPackage::SteamTool))
            .collect();
        state.set_rosemary_versions(installed_and_released(&installed, &HashMap::new()));
        state
    }

    #[test]
    fn only_the_latest_version_is_run_by_the_quadra_runner() {
        let state = state_with_installed(&["v0.6.0-quadra.1", "v0.5.0-quadra.12"]);
        let runner = |version| runner_for_version(&state, version);
        assert_eq!(runner("v0.6.0-quadra.1"), QUADRA_RUNNER);
        assert_eq!(runner("v0.5.0-quadra.12"), "Quadra v0.5.0-quadra.12");

        state.set_newer_quadra_rosemary("v0.6.1-quadra.1");
        assert_eq!(runner("v0.6.1-quadra.1"), QUADRA_RUNNER);
        assert_eq!(runner("v0.6.0-quadra.1"), "Quadra v0.6.0-quadra.1");
    }

    #[test]
    fn only_a_pin_to_the_latest_version_is_replaced() {
        let state: AppState = glib::Object::new();
        state.set_runner(pinned_runner_name("v0.6.0-quadra.1"));
        state.set_studio_runner(pinned_runner_name("v0.5.0-quadra.12"));
        replace_pin_with_latest(&state, "v0.6.0-quadra.1");
        assert_eq!(state.runner(), QUADRA_RUNNER);
        assert_eq!(state.studio_runner(), "Quadra v0.5.0-quadra.12");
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
