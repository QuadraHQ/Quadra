use crate::backend::StudioTarget;
use gtk::glib;
use std::path::PathBuf;

pub fn roblox_link(text: &str) -> Result<String, String> {
    let link = text.trim();
    if link.is_empty() {
        return Err("enter a roblox link".to_owned());
    }
    Ok(link.to_owned())
}

pub fn place_id(text: &str) -> Result<u64, String> {
    text.trim()
        .parse()
        .map_err(|_| "enter the place id, a whole number".to_owned())
}

fn scheme_of(text: &str) -> Option<String> {
    glib::Uri::peek_scheme(text)
        .map(|scheme| scheme.to_string())
        .filter(|scheme| scheme != "file")
}

fn expand_home(text: &str) -> PathBuf {
    match text.strip_prefix("~/") {
        Some(rest) => glib::home_dir().join(rest),
        None => PathBuf::from(text),
    }
}

pub fn studio_target(text: &str) -> Result<StudioTarget, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("enter a studio link or the path of a place file".to_owned());
    }
    if scheme_of(text).is_some() {
        return Ok(StudioTarget::Link(text.to_owned()));
    }
    let path = expand_home(text);
    if path.is_file() {
        Ok(StudioTarget::PlaceFile(path))
    } else {
        Err("that file doesn't exist".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_must_not_be_empty() {
        assert_eq!(
            roblox_link(" roblox://placeId=1 "),
            Ok("roblox://placeId=1".to_owned())
        );
        assert!(roblox_link("  ").is_err());
    }

    #[test]
    fn place_ids_are_whole_numbers() {
        assert_eq!(place_id(" 920587237 "), Ok(920587237));
        assert!(place_id("-1").is_err());
        assert!(place_id("game").is_err());
    }

    #[test]
    fn studio_links_with_a_scheme_are_links() {
        assert_eq!(
            studio_target("roblox-studio:1+launchmode:edit"),
            Ok(StudioTarget::Link(
                "roblox-studio:1+launchmode:edit".to_owned()
            ))
        );
    }

    #[test]
    fn studio_opens_existing_place_files_only() {
        let file = std::env::temp_dir().join(format!("quadra-tui-{}.rbxl", std::process::id()));
        std::fs::write(&file, "").unwrap();
        assert_eq!(
            studio_target(file.to_str().unwrap()),
            Ok(StudioTarget::PlaceFile(file.clone()))
        );
        std::fs::remove_file(&file).unwrap();
        assert!(studio_target(file.to_str().unwrap()).is_err());
        assert!(studio_target("").is_err());
    }
}
