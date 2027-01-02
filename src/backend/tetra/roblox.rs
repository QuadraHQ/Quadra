use super::meta_account::{self, MetaToken};
use super::{executable, is_installed, never_update_itself};
use crate::backend::background::Progress;
use crate::backend::download::save_response;
use crate::backend::launch::end_when_quadra_ends;
use crate::backend::paths;
use crate::backend::req_agent::{download_agent, get_json};
use crate::i18n::tr;
use crate::state::AndroidStore;
use crate::utils::create_parent_directory;
use anyhow::{Context, bail, ensure};
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

const LATEST_QUEST_BUILD_URL: &str = "https://manifest.quadrahq.org/roblox/apk?store=meta";
const META_DOWNLOAD_URL: &str = "https://securecdn.oculus.com/binaries/download/";
const ROBLOX_IN_META_STORE: &str = "https://www.meta.com/experiences/roblox/5804350719675181/";
const TRANSLATED_BUILD_SUFFIX: &str = "-arm64-v8a";
const LIBRARY: &str = "libroblox.so";
const VERSION_FILE: &str = "version";
const REPORT_PROGRESS_VARIABLE: &str = "TETRA_LAUNCHER_CHILD";
const NO_SPLASH_VARIABLE: &str = "TETRA_NO_SPLASH";
const PROGRESS_LINE: &str = "tetra-progress ";
const STATUS_LINE: &str = "tetra: ";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AndroidRoblox {
    pub version: String,
    pub version_code: u64,
    pub library: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuestBuild {
    version_code: u64,
    binary_id: String,
}

#[derive(PartialEq, Eq)]
enum QuestDownload {
    Finished,
    Refused(u16),
}

pub fn installed(store: AndroidStore) -> Option<AndroidRoblox> {
    if !is_installed() {
        return None;
    }
    let record = fs::read_to_string(record_file(store)).ok()?;
    let roblox: AndroidRoblox = toml::from_str(&record).ok()?;
    roblox.library.is_file().then_some(roblox)
}

pub fn install_or_update(
    store: AndroidStore,
    progress: &Progress,
) -> anyhow::Result<AndroidRoblox> {
    let installed = installed(store);
    let latest = match store {
        AndroidStore::GooglePlay => get_from_google_play(progress),
        AndroidStore::MetaQuest => get_from_meta(installed.as_ref(), progress),
    };
    match (latest, installed) {
        (Ok(roblox), _) => Ok(roblox),
        (Err(error), Some(installed)) => {
            eprintln!("Couldn't update Roblox, launching the installed one: {error:#}");
            Ok(installed)
        }
        (Err(error), None) => Err(error),
    }
}

fn get_from_google_play(progress: &Progress) -> anyhow::Result<AndroidRoblox> {
    progress.step(tr!("Getting Roblox from Google Play"));
    run_installer(&[], progress)?;
    remember_newest(AndroidStore::GooglePlay)
}

fn get_from_meta(
    installed: Option<&AndroidRoblox>,
    progress: &Progress,
) -> anyhow::Result<AndroidRoblox> {
    progress.step(tr!("Checking for a newer Roblox for Meta Quest"));
    let latest: QuestBuild = get_json(LATEST_QUEST_BUILD_URL)?;
    if let Some(installed) = installed
        && installed.version_code >= latest.version_code
    {
        return Ok(installed.clone());
    }

    let apk =
        paths::downloads_directory().join(format!("roblox-quest-{}.apk", latest.version_code));
    let unpacked = download_from_meta(&latest, &apk, progress).and_then(|()| {
        progress.step(tr!("Installing Roblox for Meta Quest"));
        run_installer(&[&apk], progress)
    });
    let _ = fs::remove_file(&apk);
    unpacked?;
    remember_newest(AndroidStore::MetaQuest)
}

fn download_from_meta(build: &QuestBuild, apk: &Path, progress: &Progress) -> anyhow::Result<()> {
    let token = meta_account::access_token(progress)?;
    let mut download = try_download_from_meta(build, &token, apk, progress)?;
    if token.was_saved && download != QuestDownload::Finished {
        meta_account::sign_out()?;
        let fresh_token = meta_account::access_token(progress)?;
        download = try_download_from_meta(build, &fresh_token, apk, progress)?;
    }
    match download {
        QuestDownload::Finished => Ok(()),
        QuestDownload::Refused(status) => bail!(
            "{}",
            tr!(
                "Meta refused the download (error {status}). Your Meta account needs Roblox, which is free at {store}",
                status = status,
                store = ROBLOX_IN_META_STORE
            )
        ),
    }
}

fn try_download_from_meta(
    build: &QuestBuild,
    token: &MetaToken,
    apk: &Path,
    progress: &Progress,
) -> anyhow::Result<QuestDownload> {
    progress.step(tr!("Downloading Roblox for Meta Quest"));
    let response = match download_agent()
        .get(download_url(build, &token.value))
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(status)) => return Ok(QuestDownload::Refused(status)),
        Err(error) => {
            return Err(error).context(tr!("Couldn't download Roblox from Meta"));
        }
    };
    save_response(response, apk, progress)
        .context(tr!("The download from Meta was interrupted"))?;
    Ok(QuestDownload::Finished)
}

fn download_url(build: &QuestBuild, token: &str) -> String {
    let escaped = |text: &str| glib::Uri::escape_string(text, None, false);
    format!(
        "{META_DOWNLOAD_URL}?id={}&access_token={}",
        escaped(&build.binary_id),
        escaped(token)
    )
}

fn run_installer(apks: &[&Path], progress: &Progress) -> anyhow::Result<()> {
    let mut command = Command::new(executable());
    command
        .arg("install")
        .args(apks)
        .env(REPORT_PROGRESS_VARIABLE, "1")
        .env(NO_SPLASH_VARIABLE, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    never_update_itself(&mut command);
    end_when_quadra_ends(&mut command);

    let mut installer = command.spawn().context(tr!("Couldn't start Tetra"))?;
    let mut problem = Vec::new();
    for line in installer
        .stderr
        .take()
        .into_iter()
        .flat_map(|output| BufReader::new(output).lines().map_while(Result::ok))
    {
        if let Some(percent) = line.strip_prefix(PROGRESS_LINE) {
            if let Ok(percent) = percent.trim().parse::<f64>() {
                progress.fraction(percent / 100.0);
            }
        } else if !line.starts_with(STATUS_LINE) {
            problem.push(line);
        }
    }
    let problem = problem.join("\n");
    ensure!(
        installer.wait()?.success(),
        "{}",
        tr!(
            "Tetra couldn't install Roblox. {problem}",
            problem = problem.trim_start_matches("Error: ")
        )
    );
    Ok(())
}

fn record_file(store: AndroidStore) -> PathBuf {
    paths::tetra_directory().join(match store {
        AndroidStore::GooglePlay => "google-play.toml",
        AndroidStore::MetaQuest => "meta-quest.toml",
    })
}

fn remember_newest(store: AndroidStore) -> anyhow::Result<AndroidRoblox> {
    let roblox = newest_from(store, &paths::android_roblox_directory())
        .context(tr!("Tetra finished, but Roblox isn't there. Try again."))?;
    let record = record_file(store);
    create_parent_directory(&record)?;
    fs::write(record, toml::to_string(&roblox)?)?;
    Ok(roblox)
}

fn newest_from(store: AndroidStore, directory: &Path) -> Option<AndroidRoblox> {
    fs::read_dir(directory)
        .ok()?
        .flatten()
        .filter(|entry| may_come_from(store, &entry.file_name().to_string_lossy()))
        .filter_map(|entry| installed_at(&entry.path()))
        .max_by_key(|(installed_at, roblox)| (*installed_at, roblox.version_code))
        .map(|(_, roblox)| roblox)
}

fn may_come_from(store: AndroidStore, directory_name: &str) -> bool {
    let is_translated = directory_name.ends_with(TRANSLATED_BUILD_SUFFIX);
    match store {
        AndroidStore::GooglePlay => !is_translated,
        AndroidStore::MetaQuest => is_translated || cfg!(target_arch = "aarch64"),
    }
}

fn installed_at(directory: &Path) -> Option<(SystemTime, AndroidRoblox)> {
    let name = directory.file_name()?.to_str()?;
    let version_file = directory.join(VERSION_FILE);
    let roblox = AndroidRoblox {
        version: fs::read_to_string(&version_file).ok()?.trim().to_owned(),
        version_code: name.split('-').next()?.parse().ok()?,
        library: directory.join(LIBRARY),
    };
    let installed_at = version_file.metadata().ok()?.modified().ok()?;
    roblox.library.is_file().then_some((installed_at, roblox))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_store_finds_its_own_newest_roblox() {
        let root = std::env::temp_dir().join(format!("quadra-android-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (name, version) in [
            ("27500", "2.750.1"),
            ("27600", "2.751.1"),
            ("27600-arm64-v8a", "2.751.1"),
        ] {
            let directory = root.join(name);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join(LIBRARY), "").unwrap();
            fs::write(directory.join(VERSION_FILE), version).unwrap();
        }
        fs::create_dir_all(root.join("27700")).unwrap();

        let from_google_play = newest_from(AndroidStore::GooglePlay, &root).unwrap();
        let from_meta = newest_from(AndroidStore::MetaQuest, &root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(from_google_play.library, root.join("27600").join(LIBRARY));
        assert_eq!(from_meta.version, "2.751.1");
        if cfg!(target_arch = "x86_64") {
            assert_eq!(
                from_meta.library,
                root.join("27600-arm64-v8a").join(LIBRARY)
            );
        }
    }

    #[test]
    fn a_token_cannot_change_the_rest_of_the_download_address() {
        let build = QuestBuild {
            version_code: 1,
            binary_id: "42".to_owned(),
        };
        assert_eq!(
            download_url(&build, "a&id=7 b"),
            "https://securecdn.oculus.com/binaries/download/?id=42&access_token=a%26id%3D7%20b"
        );
    }
}
