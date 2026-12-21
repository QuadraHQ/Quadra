use crate::backend::req_agent::get_json;
use crate::backend::updater::version::Version;
use crate::state::RosemaryPackage;
use serde::Deserialize;
use std::collections::BTreeMap;

const LATEST_RELEASE_URL: &str = "https://manifest.quadrahq.org/rosemary/latest";
const ALL_RELEASES_URL: &str =
    "https://api.github.com/repos/QuadraHQ/rosemary-fork/releases?per_page=100";
const QUADRA_BUILD_MARKER: &str = "-quadra.";
const STANDALONE_PREFIX: &str = "Rosemary-";
const STEAM_TOOL_PREFIX: &str = "rosemary-steam-tool-";
const CHECKSUMS_NAME: &str = "SHA256SUMS";

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosemaryRelease {
    pub version: String,
    pub checksums_url: String,
    pub archives: BTreeMap<RosemaryPackage, Archive>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    pub name: String,
    pub url: String,
}

pub fn newest() -> anyhow::Result<Option<RosemaryRelease>> {
    Ok(quadra_build_newer_than(get_json(LATEST_RELEASE_URL)?, None))
}

pub fn newest_after(current: &str) -> anyhow::Result<Option<RosemaryRelease>> {
    let Some(current) = Version::parse(current) else {
        return Ok(None);
    };
    Ok(quadra_build_newer_than(
        get_json(LATEST_RELEASE_URL)?,
        Some(current),
    ))
}

pub fn all() -> anyhow::Result<Vec<RosemaryRelease>> {
    Ok(quadra_builds_in(get_json(ALL_RELEASES_URL)?))
}

fn quadra_builds_in(releases: Vec<GithubRelease>) -> Vec<RosemaryRelease> {
    releases
        .into_iter()
        .filter_map(|release| quadra_build_newer_than(release, None))
        .collect()
}

fn quadra_build_newer_than(
    release: GithubRelease,
    newer_than: Option<Version>,
) -> Option<RosemaryRelease> {
    if release.draft || release.prerelease || !release.tag_name.contains(QUADRA_BUILD_MARKER) {
        return None;
    }
    let version = Version::parse(&release.tag_name)?;
    if newer_than.is_some_and(|current| version <= current) {
        return None;
    }
    release_of(release)
}

fn release_of(release: GithubRelease) -> Option<RosemaryRelease> {
    let arch = std::env::consts::ARCH;
    let archives: BTreeMap<RosemaryPackage, Archive> = [
        (
            RosemaryPackage::SystemLibraries,
            STANDALONE_PREFIX,
            format!("-{arch}-linux.tar.gz"),
        ),
        (
            RosemaryPackage::SteamTool,
            STEAM_TOOL_PREFIX,
            format!("-{arch}.tar.gz"),
        ),
        (
            RosemaryPackage::AppImage,
            STANDALONE_PREFIX,
            format!("-{arch}.AppImage"),
        ),
    ]
    .into_iter()
    .filter_map(|(package, prefix, suffix)| {
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name.starts_with(prefix) && asset.name.ends_with(&suffix))?;
        let archive = Archive {
            name: asset.name.clone(),
            url: asset.browser_download_url.clone(),
        };
        Some((package, archive))
    })
    .collect();
    if archives.is_empty() {
        return None;
    }
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)?
        .browser_download_url
        .clone();

    Some(RosemaryRelease {
        version: release.tag_name,
        checksums_url,
        archives,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARCH: &str = std::env::consts::ARCH;

    fn other_arch() -> &'static str {
        if ARCH == "aarch64" {
            "x86_64"
        } else {
            "aarch64"
        }
    }

    fn asset(name: &str) -> GithubAsset {
        GithubAsset {
            name: name.to_owned(),
            browser_download_url: format!("https://example/{name}"),
        }
    }

    fn quadra_build(tag: &str) -> GithubRelease {
        let version = tag.trim_start_matches('v');
        GithubRelease {
            tag_name: tag.to_owned(),
            draft: false,
            prerelease: false,
            assets: vec![
                asset(CHECKSUMS_NAME),
                asset(&format!(
                    "rosemary-steam-tool-{version}-{}.tar.gz",
                    other_arch()
                )),
                asset(&format!("rosemary-steam-tool-{version}-{ARCH}.tar.zst")),
                asset(&format!("rosemary-steam-tool-{version}-{ARCH}.tar.gz")),
            ],
        }
    }

    fn installed() -> Option<Version> {
        Version::parse("v0.5.0-quadra.2")
    }

    #[test]
    fn a_newer_quadra_build_is_offered() {
        let newest = quadra_build_newer_than(quadra_build("v0.6.0-quadra.1"), installed()).unwrap();
        assert_eq!(newest.version, "v0.6.0-quadra.1");
        let steam_tool_name = format!("rosemary-steam-tool-0.6.0-quadra.1-{ARCH}.tar.gz");
        assert_eq!(
            newest.archives,
            BTreeMap::from([(
                RosemaryPackage::SteamTool,
                Archive {
                    url: format!("https://example/{steam_tool_name}"),
                    name: steam_tool_name,
                }
            )])
        );
        assert_eq!(newest.checksums_url, "https://example/SHA256SUMS");
    }

    fn packages_of(assets: &[String]) -> Vec<(RosemaryPackage, String)> {
        let mut release = quadra_build("v0.6.1-quadra.2");
        release.assets = assets.iter().map(|name| asset(name)).collect();
        release.assets.push(asset(CHECKSUMS_NAME));
        quadra_build_newer_than(release, None)
            .map(|release| release.archives)
            .unwrap_or_default()
            .into_iter()
            .map(|(package, archive)| (package, archive.name))
            .collect()
    }

    #[test]
    fn each_package_is_the_linux_file_for_this_computer() {
        let start = "Rosemary-0.6.1-quadra.2";
        let steam_tool = "rosemary-steam-tool-0.6.1-quadra.2";
        let other_arch = other_arch();
        let lookalikes = [
            format!("{start}-{ARCH}-macos.tar.gz"),
            format!("{start}-{ARCH}-freebsd.tar.gz"),
            format!("{start}-{ARCH}-linux.intoto.jsonl"),
            format!("{start}-{ARCH}.SOURCES.yaml"),
            format!("{start}-{other_arch}-linux.tar.gz"),
            format!("{start}-{other_arch}.AppImage"),
            format!("{steam_tool}-{ARCH}.tar.zst"),
            format!("{steam_tool}-{other_arch}.tar.gz"),
        ];
        assert_eq!(packages_of(&lookalikes), []);

        let packages = [
            (
                RosemaryPackage::SystemLibraries,
                format!("{start}-{ARCH}-linux.tar.gz"),
            ),
            (
                RosemaryPackage::SteamTool,
                format!("{steam_tool}-{ARCH}.tar.gz"),
            ),
            (
                RosemaryPackage::AppImage,
                format!("{start}-{ARCH}.AppImage"),
            ),
        ];
        let names = packages.clone().map(|(_, name)| name);
        assert_eq!(
            packages_of(&[&lookalikes[..], &names[..]].concat()),
            packages
        );
        for package in packages {
            assert_eq!(packages_of(std::slice::from_ref(&package.1)), [package]);
        }
    }

    #[test]
    fn the_list_keeps_only_installable_quadra_builds() {
        let mut prerelease = quadra_build("v0.7.0-quadra.1");
        prerelease.prerelease = true;
        let mut draft = quadra_build("v0.7.0-quadra.2");
        draft.draft = true;
        let mut without_archives = quadra_build("v0.7.0-quadra.3");
        without_archives
            .assets
            .retain(|asset| asset.name == CHECKSUMS_NAME);
        let versions: Vec<String> = quadra_builds_in(vec![
            prerelease,
            draft,
            without_archives,
            quadra_build("v0.6.1-quadra.2"),
            quadra_build("v0.6.0"),
            quadra_build("v0.5.0-quadra.12"),
        ])
        .into_iter()
        .map(|release| release.version)
        .collect();
        assert_eq!(versions, ["v0.6.1-quadra.2", "v0.5.0-quadra.12"]);
    }

    #[test]
    fn ignores_upstream_tags_prereleases_drafts_and_builds_without_checksums() {
        let upstream = quadra_build("v0.6.0");
        let mut prerelease = quadra_build("v0.7.0-quadra.1");
        prerelease.prerelease = true;
        let mut draft = quadra_build("v0.7.0-quadra.2");
        draft.draft = true;
        let mut unverifiable = quadra_build("v0.8.0-quadra.1");
        unverifiable
            .assets
            .retain(|asset| asset.name != CHECKSUMS_NAME);

        for release in [upstream, prerelease, draft, unverifiable] {
            assert_eq!(quadra_build_newer_than(release, installed()), None);
        }
    }

    #[test]
    fn builds_for_another_architecture_are_skipped() {
        let mut other_only = quadra_build("v0.9.0-quadra.1");
        let this_arch_suffix = format!("-{ARCH}.tar.gz");
        other_only
            .assets
            .retain(|asset| !asset.name.ends_with(&this_arch_suffix));
        assert_eq!(quadra_build_newer_than(other_only, None), None);
    }

    #[test]
    fn without_a_current_version_the_build_is_offered() {
        let newest = quadra_build_newer_than(quadra_build("v0.5.0-quadra.10"), None).unwrap();
        assert_eq!(newest.version, "v0.5.0-quadra.10");
    }

    #[test]
    fn nothing_newer_means_no_update() {
        for tag in ["v0.5.0-quadra.1", "v0.5.0-quadra.2"] {
            assert_eq!(
                quadra_build_newer_than(quadra_build(tag), installed()),
                None
            );
        }
    }
}
