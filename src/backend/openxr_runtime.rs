use super::paths;
use crate::utils::is_running_in_flatpak;
use gtk::glib;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFEST_VARIABLE: &str = "XR_RUNTIME_JSON";

const ACTIVE_MANIFEST: &str = ".config/openxr/1/active_runtime.json";
const INSTALLED_MANIFESTS: [&str; 4] = [
    "/usr/share/openxr/1/openxr_wivrn.json",
    "/usr/share/openxr/1/openxr_monado.json",
    "/usr/local/share/openxr/1/openxr_wivrn.json",
    "/usr/local/share/openxr/1/openxr_monado.json",
];
const LIBRARY_DIRECTORIES: [&str; 4] = [
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib64",
    "/usr/lib",
    "/usr/local/lib",
];

pub fn manifest_reachable_from_flatpak() -> Option<PathBuf> {
    let is_already_chosen = std::env::var_os(MANIFEST_VARIABLE).is_some();
    if !is_running_in_flatpak() || is_already_chosen {
        return None;
    }
    let active = glib::home_dir().join(ACTIVE_MANIFEST);
    let manifest = std::iter::once(active)
        .chain(INSTALLED_MANIFESTS.map(PathBuf::from))
        .find_map(|manifest| with_full_library_path(&manifest))?;

    let path = paths::openxr_runtime_manifest_for_tetra();
    fs::create_dir_all(path.parent()?)
        .and_then(|()| fs::write(&path, manifest.to_string()))
        .inspect_err(|error| eprintln!("Couldn't save where the VR runtime is: {error}"))
        .ok()?;
    Some(path)
}

fn with_full_library_path(manifest: &Path) -> Option<Value> {
    let manifest = paths::resolved_on_host_os(manifest)?;
    let mut description: Value = serde_json::from_str(&fs::read_to_string(&manifest).ok()?).ok()?;
    let library_path = description.pointer_mut("/runtime/library_path")?;
    let library = full_library_path(&manifest, library_path.as_str()?)?;
    *library_path = library.to_str()?.into();
    Some(description)
}

fn full_library_path(manifest: &Path, written: &str) -> Option<PathBuf> {
    let is_only_a_file_name = !written.contains('/');
    if is_only_a_file_name {
        return LIBRARY_DIRECTORIES
            .iter()
            .find_map(|directory| existing_file(&Path::new(directory).join(written)));
    }
    existing_file(&manifest.parent()?.join(written))
}

fn existing_file(path: &Path) -> Option<PathBuf> {
    paths::resolved_on_host_os(path).filter(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Installed {
        directory: PathBuf,
        library: PathBuf,
    }

    impl Installed {
        fn new(name: &str) -> Self {
            let directory =
                std::env::temp_dir().join(format!("quadra-openxr-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(directory.join("share")).unwrap();
            fs::create_dir_all(directory.join("lib")).unwrap();
            let directory = directory.canonicalize().unwrap();
            let library = directory.join("lib/libopenxr_wivrn.so");
            fs::write(&library, "").unwrap();
            Self { directory, library }
        }

        fn library_found_for(&self, written: &str) -> Option<String> {
            let manifest = self.directory.join("share/openxr_wivrn.json");
            let description = serde_json::json!({
                "file_format_version": "1.0.0",
                "runtime": { "name": "WiVRn", "library_path": written },
            });
            fs::write(&manifest, description.to_string()).unwrap();
            let linked = self.directory.join("active_runtime.json");
            let _ = fs::remove_file(&linked);
            std::os::unix::fs::symlink(&manifest, &linked).unwrap();

            let found = with_full_library_path(&linked)?;
            assert_eq!(found["runtime"]["name"], "WiVRn");
            Some(found["runtime"]["library_path"].as_str()?.to_owned())
        }
    }

    impl Drop for Installed {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    #[test]
    fn finds_a_library_beside_the_manifest_a_link_leads_to() {
        let installed = Installed::new("relative");
        assert_eq!(
            installed.library_found_for("../lib/libopenxr_wivrn.so"),
            installed.library.to_str().map(str::to_owned)
        );
    }

    #[test]
    fn finds_a_library_by_its_full_path() {
        let installed = Installed::new("absolute");
        let library = installed.library.to_str().unwrap();
        assert_eq!(
            installed.library_found_for(library),
            Some(library.to_owned())
        );
    }

    #[test]
    fn skips_a_runtime_whose_library_is_gone() {
        let installed = Installed::new("gone");
        assert_eq!(installed.library_found_for("../lib/missing.so"), None);
        assert_eq!(installed.library_found_for("libquadra_missing.so"), None);
    }
}
