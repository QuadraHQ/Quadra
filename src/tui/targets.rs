use crate::backend::StudioTarget;
use crate::i18n::{tr, tr_noop};
use crate::pages::servers::place_link::place_id_in;
use crate::state::{AppState, Client};
use gtk::glib;
use std::path::PathBuf;

pub const BUSY_MESSAGE: &str = tr_noop!("quadra is busy, try again when it is idle.");

pub fn launch_problem(state: &AppState, client: Client) -> Option<String> {
    if state.busy() {
        Some(crate::i18n::translate(BUSY_MESSAGE).to_owned())
    } else if state.is_running(client) {
        Some(tr!("{name} is already running.", name = client.name()).to_lowercase())
    } else {
        None
    }
}

pub fn roblox_link(text: &str) -> Result<String, String> {
    let link = text.trim();
    if link.is_empty() {
        return Err(tr!("enter a roblox link").to_owned());
    }
    Ok(link.to_owned())
}

pub fn place_id(text: &str) -> Result<u64, String> {
    place_id_in(text).ok_or_else(|| tr!("enter a place id or a roblox.com game link").to_owned())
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
        return Err(tr!("enter a studio link or the path of a place file").to_owned());
    }
    if scheme_of(text).is_some() {
        return Ok(StudioTarget::Link(text.to_owned()));
    }
    let path = expand_home(text);
    if path.is_file() {
        Ok(StudioTarget::PlaceFile(path))
    } else {
        Err(tr!("that file doesn't exist").to_owned())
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
    fn place_ids_are_whole_numbers_or_game_links() {
        assert_eq!(place_id(" 920587237 "), Ok(920587237));
        assert_eq!(
            place_id("https://www.roblox.com/games/920587237/Adopt-Me"),
            Ok(920587237)
        );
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
