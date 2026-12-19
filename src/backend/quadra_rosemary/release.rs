use crate::backend::req_agent::get_json;
use crate::backend::updater::version::Version;
use serde::Deserialize;

const LATEST_RELEASE_URL: &str = "https://manifest.quadrahq.org/rosemary/latest";
const QUADRA_BUILD_MARKER: &str = "-quadra.";
const ARCHIVE_PREFIX: &str = "rosemary-steam-tool-";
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
    pub archive_name: String,
    pub archive_url: String,
    pub checksums_url: String,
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
    let checksums_url = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)?
        .browser_download_url
        .clone();
    let archive_suffix = format!("-{}.tar.gz", std::env::consts::ARCH);
    let archive = release.assets.into_iter().find(|asset| {
        asset.name.starts_with(ARCHIVE_PREFIX) && asset.name.ends_with(&archive_suffix)
    })?;

    Some(RosemaryRelease {
        version: release.tag_name,
        archive_name: archive.name,
        archive_url: archive.browser_download_url,
        checksums_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
            prerelease,
            assets,
        }
    }

    const ARCH: &str = std::env::consts::ARCH;

    fn other_arch() -> &'static str {
        if ARCH == "aarch64" {
            "x86_64"
        } else {
            "aarch64"
        }
    }

    fn quadra_build(tag: &str) -> GithubRelease {
        let version = tag.trim_start_matches('v');
        release(
            tag,
            false,
            vec![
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
        assert_eq!(
            newest.archive_name,
            format!("rosemary-steam-tool-0.6.0-quadra.1-{ARCH}.tar.gz")
        );
        assert_eq!(
            newest.archive_url,
            "https://example/rosemary-steam-tool-0.6.0-quadra.1-x86_64.tar.gz"
        );
        assert_eq!(newest.checksums_url, "https://example/SHA256SUMS");
    }

    #[test]
    fn ignores_upstream_tags_prereleases_drafts_and_builds_without_checksums() {
        let upstream = quadra_build("v0.6.0");
        let mut prerelease = quadra_build("v0.7.0-quadra.1");
        prerelease.prerelease = true;
        let unverifiable = release(
            "v0.8.0-quadra.1",
            false,
            vec![asset(&format!(
                "rosemary-steam-tool-0.8.0-quadra.1-{ARCH}.tar.gz"
            ))],
        );

        let releases = vec![upstream, prerelease, unverifiable];
        assert_eq!(newest_in(releases, Version::parse("v0.5.0-quadra.2")), None);
    }

    #[test]
    fn without_a_current_version_the_build_is_offered() {
        let newest = quadra_build_newer_than(quadra_build("v0.5.0-quadra.10"), None).unwrap();
        assert_eq!(newest.version, "v0.5.0-quadra.10");
    }

    #[test]
    fn builds_for_another_architecture_are_skipped() {
        let other_only = release(
            "v0.9.0-quadra.1",
            false,
            vec![
                asset(CHECKSUMS_NAME),
                asset(&format!(
                    "rosemary-steam-tool-0.9.0-quadra.1-{}.tar.gz",
                    other_arch()
                )),
            ],
        );
        let releases = vec![quadra_build("v0.5.0-quadra.1"), other_only];
        assert_eq!(
            newest_in(releases, None).unwrap().version,
            "v0.5.0-quadra.1"
        );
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
