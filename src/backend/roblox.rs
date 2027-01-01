use super::background::Progress;
use super::download::{
    download_file, remove_directory_if_present, replace_directory, stop_others_from_writing,
};
use super::req_agent::api_agent;
use super::{fast_flags, native_arm64, paths, runners};
use crate::i18n::tr;
use crate::state::Client;
use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

const LATEST_RELEASE_BASE_URL: &str = "https://clientsettingscdn.roblox.com/v2/client-version";
const DOWNLOAD_BASE_URL: &str = "https://setup.rbxcdn.com/mac";
const INSTALLED_RELEASE_FILE: &str = "release.toml";
const STUDIO_MCP_SERVER_INSIDE_APP: &str = "Contents/MacOS/StudioMCP";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RobloxRelease {
    pub version: String,
    pub client_version_upload: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Build {
    #[default]
    Intel,
    Arm64,
}

impl Build {
    pub fn best_with(rosemary: Option<&Path>) -> Self {
        let runs_arm64 = || {
            native_arm64::roblox_arm64_runs_natively()
                || rosemary.is_some_and(runners::emulates_arm64)
        };
        if std::env::consts::ARCH == "aarch64" && runs_arm64() {
            Build::Arm64
        } else {
            Build::Intel
        }
    }

    fn download_url(self, archive_name: &str) -> String {
        match self {
            Build::Intel => format!("{DOWNLOAD_BASE_URL}/{archive_name}"),
            Build::Arm64 => format!("{DOWNLOAD_BASE_URL}/arm64/{archive_name}"),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct InstalledRelease {
    #[serde(flatten)]
    release: RobloxRelease,
    #[serde(default)]
    build: Build,
}

struct ClientFiles {
    release_channel: &'static str,
    archive_suffix: &'static str,
    app_name: &'static str,
    executable_inside_app: &'static str,
    directory: PathBuf,
}

fn files_of(client: Client) -> ClientFiles {
    match client {
        Client::Player => ClientFiles {
            release_channel: "MacPlayer",
            archive_suffix: "RobloxPlayer.zip",
            app_name: "RobloxPlayer.app",
            executable_inside_app: "Contents/MacOS/RobloxPlayer",
            directory: paths::roblox_directory(),
        },
        Client::Studio => ClientFiles {
            release_channel: "MacStudio",
            archive_suffix: "RobloxStudioApp.zip",
            app_name: "RobloxStudio.app",
            executable_inside_app: "Contents/MacOS/RobloxStudio",
            directory: paths::studio_directory(),
        },
    }
}

pub fn app_path(client: Client) -> PathBuf {
    let files = files_of(client);
    files.directory.join(files.app_name)
}

pub fn studio_mcp_server() -> PathBuf {
    app_path(Client::Studio).join(STUDIO_MCP_SERVER_INSIDE_APP)
}

pub fn installed_release(client: Client) -> Option<RobloxRelease> {
    installed(client).map(|installed| installed.release)
}

fn installed(client: Client) -> Option<InstalledRelease> {
    let files = files_of(client);
    if !app_path(client).join(files.executable_inside_app).is_file() {
        return None;
    }
    let release = fs::read_to_string(files.directory.join(INSTALLED_RELEASE_FILE)).ok()?;
    toml::from_str(&release).ok()
}

pub fn latest_release(client: Client) -> anyhow::Result<RobloxRelease> {
    let url = format!(
        "{LATEST_RELEASE_BASE_URL}/{}",
        files_of(client).release_channel
    );
    api_agent()
        .get(&url)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .with_context(|| {
            tr!(
                "Couldn't check for the latest {name} version",
                name = client.name()
            )
        })
}

pub fn install(
    client: Client,
    release: &RobloxRelease,
    build: Build,
    progress: &Progress,
) -> anyhow::Result<()> {
    let files = files_of(client);
    let name = client.name();
    let archive_name = format!("{}-{}", release.client_version_upload, files.archive_suffix);
    let archive = paths::downloads_directory().join(&archive_name);
    let is_update = installed_release(client).is_some();
    if is_update {
        progress.step(tr!(
            "Downloading the {name} {version} update",
            name = name,
            version = release.version
        ));
    } else {
        progress.step(tr!(
            "Downloading {name} {version}",
            name = name,
            version = release.version
        ));
    }
    download_file(&build.download_url(&archive_name), &archive, progress)?;

    if is_update {
        progress.step(tr!(
            "Updating {name} to {version}",
            name = name,
            version = release.version
        ));
    } else {
        progress.step(tr!(
            "Installing {name} {version}",
            name = name,
            version = release.version
        ));
    }
    let unpacking = files.directory.join(".unpacking");
    remove_directory_if_present(&unpacking)?;
    zip::ZipArchive::new(File::open(&archive)?)
        .and_then(|mut zip| zip.extract(&unpacking))
        .with_context(|| tr!("Couldn't unpack the {name} download", name = name))?;
    stop_others_from_writing(&unpacking)?;

    let unpacked_app = unpacking.join(files.app_name);
    ensure!(
        unpacked_app.join(files.executable_inside_app).is_file(),
        "{}",
        tr!(
            "The {name} download has no {file}.",
            name = name,
            file = files.app_name
        )
    );
    replace_directory(&unpacked_app, &app_path(client))?;
    remove_directory_if_present(&unpacking)?;
    if client == Client::Player {
        fast_flags::reapply_remembered()?;
    }
    fs::write(
        files.directory.join(INSTALLED_RELEASE_FILE),
        toml::to_string(&InstalledRelease {
            release: release.clone(),
            build,
        })?,
    )?;
    let _ = fs::remove_file(&archive);

    Ok(())
}

pub fn install_or_update(client: Client, build: Build, progress: &Progress) -> anyhow::Result<()> {
    let installed = installed(client)
        .filter(|installed| installed.build == build)
        .map(|installed| installed.release);
    progress.step(tr!("Checking for {name} updates", name = client.name()));
    match latest_release(client) {
        Ok(latest) if Some(&latest) != installed.as_ref() => {
            install(client, &latest, build, progress)
        }
        Ok(_) => Ok(()),
        Err(error) if installed.is_some() => {
            eprintln!(
                "Starting the installed {} without updating: {error:#}",
                client.name()
            );
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_from_before_builds_were_recorded_are_intel() {
        let installed: InstalledRelease =
            toml::from_str("version = \"0.700.0\"\nclientVersionUpload = \"version-abc\"\n")
                .unwrap();
        assert_eq!(installed.build, Build::Intel);
        assert_eq!(installed.release.client_version_upload, "version-abc");
    }

    #[test]
    fn the_build_is_recorded_beside_the_release() {
        let written = toml::to_string(&InstalledRelease {
            release: RobloxRelease {
                version: "0.700.0".to_owned(),
                client_version_upload: "version-abc".to_owned(),
            },
            build: Build::Arm64,
        })
        .unwrap();
        let read: InstalledRelease = toml::from_str(&written).unwrap();
        assert_eq!(read.build, Build::Arm64);
    }

    #[test]
    fn each_build_downloads_from_its_own_folder() {
        assert_eq!(
            Build::Intel.download_url("version-abc-RobloxPlayer.zip"),
            "https://setup.rbxcdn.com/mac/version-abc-RobloxPlayer.zip"
        );
        assert_eq!(
            Build::Arm64.download_url("version-abc-RobloxPlayer.zip"),
            "https://setup.rbxcdn.com/mac/arm64/version-abc-RobloxPlayer.zip"
        );
    }
}
