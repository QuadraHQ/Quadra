use super::download::remove_directory_if_present;
use super::paths;
use crate::utils::{find_in_path, is_executable_file};
use gtk::glib;
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command};

const PROGRAM: &str = "quadra-web-window";
const BRIDGE_VARIABLE: &str = "ROSEMARY_WEBKIT_BRIDGE";
const DEFAULT_PREFIX_DATA: &str = "default";
const PREFIX_DIGEST_BYTES: usize = 8;
const META_DATA: &str = "meta";
const SAVED_COOKIES: &str = "cookies.sqlite";

pub struct WebWindow {
    program: PathBuf,
    socket: PathBuf,
    data_directory: PathBuf,
    sign_in_title: Option<&'static str>,
}

pub struct RunningWebWindow {
    process: Child,
    socket: PathBuf,
}

impl WebWindow {
    pub fn for_prefix(prefix_directory: Option<&Path>) -> Option<Self> {
        Some(Self {
            program: program()?,
            socket: glib::user_runtime_dir().join(format!("quadra-web-{}.sock", process::id())),
            data_directory: data_directory(prefix_directory),
            sign_in_title: None,
        })
    }

    pub fn for_meta_sign_in(title: &'static str) -> Option<Self> {
        Some(Self {
            program: program()?,
            socket: glib::user_runtime_dir().join(format!("quadra-meta-{}.sock", process::id())),
            data_directory: meta_data_directory(),
            sign_in_title: Some(title),
        })
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    pub fn rosemary_environment(&self) -> (&'static str, &Path) {
        (BRIDGE_VARIABLE, &self.socket)
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command
            .arg(&self.socket)
            .arg(&self.data_directory)
            .args(self.sign_in_title);
        command
    }

    pub fn running(self, process: Child) -> RunningWebWindow {
        RunningWebWindow {
            process,
            socket: self.socket,
        }
    }
}

impl RunningWebWindow {
    pub fn is_running(&mut self) -> bool {
        matches!(self.process.try_wait(), Ok(None))
    }
}

impl Drop for RunningWebWindow {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_file(&self.socket);
    }
}

pub fn is_installed() -> bool {
    program().is_some()
}

fn program() -> Option<PathBuf> {
    let beside_quadra = env::current_exe()
        .ok()
        .map(|quadra| quadra.with_file_name(PROGRAM))
        .filter(|program| is_executable_file(program));
    beside_quadra.or_else(|| find_in_path(PROGRAM))
}

pub fn forget_prefix(prefix_directory: &Path) -> anyhow::Result<()> {
    remove_directory_if_present(&data_directory(Some(prefix_directory)))
}

pub fn has_meta_sign_in() -> bool {
    meta_data_directory().join(SAVED_COOKIES).is_file()
}

pub fn forget_meta_sign_in() -> anyhow::Result<()> {
    remove_directory_if_present(&meta_data_directory())
}

fn meta_data_directory() -> PathBuf {
    paths::web_window_directory().join(META_DATA)
}

fn data_directory(prefix_directory: Option<&Path>) -> PathBuf {
    paths::web_window_directory().join(data_name(prefix_directory))
}

fn data_name(prefix_directory: Option<&Path>) -> String {
    let Some(prefix_directory) = prefix_directory else {
        return DEFAULT_PREFIX_DATA.to_owned();
    };
    Sha256::digest(prefix_directory.as_os_str().as_encoded_bytes())
        .iter()
        .take(PREFIX_DIGEST_BYTES)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_prefix_keeps_its_own_web_sign_in() {
        let first = data_name(Some(Path::new("/prefixes/first")));

        assert_eq!(first, data_name(Some(Path::new("/prefixes/first"))));
        assert_ne!(first, data_name(Some(Path::new("/prefixes/second"))));
        assert_ne!(first, data_name(None));
        assert_eq!(first.len(), PREFIX_DIGEST_BYTES * 2);
    }
}
