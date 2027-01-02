use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let po = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("po");
    println!("cargo:rerun-if-changed={}", po.display());

    let mut files: Vec<PathBuf> = fs::read_dir(&po)
        .map(|entries| {
            entries
                .filter_map(|entry| Some(entry.ok()?.path()))
                .collect()
        })
        .unwrap_or_default();
    files.retain(|file| {
        file.extension().is_some_and(|extension| extension == "po") && is_started(file)
    });
    files.sort();

    let entries: String = files
        .iter()
        .map(|file| {
            let code = file.file_stem().unwrap().to_string_lossy();
            format!(
                "({code:?}, include_str!({:?})),",
                file.display().to_string()
            )
        })
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalogs.rs");
    fs::write(out, format!("&[{entries}]")).unwrap();
}

fn is_started(file: &Path) -> bool {
    fs::read_to_string(file).is_ok_and(|source| {
        source
            .lines()
            .any(|line| line.starts_with("msgstr \"") && line != "msgstr \"\"")
    })
}
