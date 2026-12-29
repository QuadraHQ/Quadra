use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

pub const APP_ICON_PNG: &[u8] =
    include_bytes!("../data/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png");

pub const BUNDLED_FONTS: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/Archivo.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono.ttf"),
];

pub struct PresetFont {
    pub family: &'static str,
    pub bytes: &'static [u8],
}

macro_rules! preset_font {
    ($family:literal, $folder:literal) => {
        PresetFont {
            family: $family,
            bytes: include_bytes!(concat!("../data/mods/fonts/", $folder, "/Font.ttf")),
        }
    };
}

pub const PRESET_FONTS: [PresetFont; 6] = [
    preset_font!("Comic Neue", "comic_neue"),
    preset_font!("Press Start 2P", "press_start"),
    preset_font!("Bangers", "bangers"),
    preset_font!("VT323", "vt323"),
    preset_font!("Patrick Hand", "patrick_hand"),
    preset_font!("Atkinson Hyperlegible", "atkinson_hyperlegible"),
];

pub fn declared_bold(font: &[u8]) -> Option<Vec<u8>> {
    const TABLE_RECORDS_START: usize = 12;
    const TABLE_RECORD_SIZE: usize = 16;
    const WEIGHT_IN_OS2: usize = 4;
    const BOLD: u16 = 700;

    let table_count = usize::from(u16::from_be_bytes(font.get(4..6)?.try_into().ok()?));
    let os2 = font
        .get(TABLE_RECORDS_START..)?
        .as_chunks::<TABLE_RECORD_SIZE>()
        .0
        .iter()
        .take(table_count)
        .find(|record| record.starts_with(b"OS/2"))?;
    let weight = u32::from_be_bytes(os2[8..12].try_into().ok()?) as usize + WEIGHT_IN_OS2;

    let mut bold = font.to_vec();
    bold.get_mut(weight..weight + 2)?
        .copy_from_slice(&BOLD.to_be_bytes());
    Some(bold)
}

pub fn lasting_name(name: &str) -> &'static str {
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut names = NAMES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&kept) = names.iter().find(|&&kept| kept == name) {
        return kept;
    }
    let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.push(kept);
    kept
}

pub fn home_directory() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

pub fn config_directory() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| home_directory().join(".config"))
}

pub fn data_directory() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| home_directory().join(".local/share"))
}

pub fn cache_directory() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(|| home_directory().join(".cache"))
}

pub fn runtime_directory() -> PathBuf {
    dirs::runtime_dir().unwrap_or_else(cache_directory)
}

pub fn documents_directory() -> PathBuf {
    dirs::document_dir().unwrap_or_else(home_directory)
}

pub fn open_with_default_app(target: impl AsRef<std::ffi::OsStr>) {
    let spawned = Command::new("xdg-open")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        Ok(mut opener) => {
            std::thread::spawn(move || opener.wait());
        }
        Err(error) => eprintln!("Couldn't run xdg-open: {error}"),
    }
}

pub fn scheme_of(text: &str) -> Option<String> {
    let (scheme, _) = text.split_once(':')?;
    let mut characters = scheme.chars();
    let is_scheme = characters.next()?.is_ascii_alphabetic()
        && characters
            .all(|character| character.is_ascii_alphanumeric() || "+-.".contains(character));
    (is_scheme && scheme != "file").then(|| scheme.to_ascii_lowercase())
}

pub fn find_in_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| is_executable_file(candidate))
}

pub fn is_executable_file(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub fn path_for_display(path: &Path) -> String {
    match path.strip_prefix(home_directory()) {
        Ok(path_inside_home) => format!("~/{}", path_inside_home.display()),
        Err(_) => path.display().to_string(),
    }
}

pub fn is_running_in_flatpak() -> bool {
    cfg!(debug_assertions) && std::env::var_os("QUADRA_PRETEND_FLATPAK").is_some()
        || Path::new("/.flatpak-info").exists()
}

pub fn files_under(path: &Path) -> std::io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_owned()]);
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path)? {
        files.extend(files_under(&entry?.path())?);
    }
    files.sort();
    Ok(files)
}

pub fn create_parent_directory(path: &Path) -> std::io::Result<()> {
    match path.parent() {
        Some(parent) => std::fs::create_dir_all(parent),
        None => Ok(()),
    }
}

pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut decoded = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in text.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        buffer = buffer << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(decoded)
}

pub fn random_number() -> u64 {
    use std::hash::{BuildHasher, Hasher, RandomState};
    RandomState::new().build_hasher().finish()
}

#[cfg(test)]
mod tests {
    use super::{BUNDLED_FONTS, PRESET_FONTS, declared_bold, decode_base64};

    #[test]
    fn every_built_in_font_can_be_declared_bold() {
        let presets = PRESET_FONTS.iter().map(|preset| preset.bytes);
        for font in BUNDLED_FONTS.into_iter().chain(presets) {
            let bold = declared_bold(font).expect("the font has an OS/2 table");
            let face = ttf_parser::Face::parse(&bold, 0).expect("the font still parses");
            assert_eq!(face.weight(), ttf_parser::Weight::Bold);
        }
        assert_eq!(declared_bold(b"not a font"), None);
    }

    #[test]
    fn decodes_with_and_without_padding() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(decode_base64("eyJBIjoxfQ").unwrap(), br#"{"A":1}"#);
        assert!(decode_base64("a*b").is_none());
    }
}

pub fn format_playtime(seconds: u64) -> String {
    let minutes = seconds / 60;
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod playtime_tests {
    use super::format_playtime;

    #[test]
    fn formats_playtime_compactly() {
        assert_eq!(format_playtime(0), "0 min");
        assert_eq!(format_playtime(59), "0 min");
        assert_eq!(format_playtime(60 * 45), "45 min");
        assert_eq!(format_playtime(3600 * 2), "2 h");
        assert_eq!(format_playtime(3600 * 2 + 60 * 15), "2 h 15 min");
    }
}
