use crate::backend::destination::Destination;
use crate::i18n::tr;
use anyhow::bail;
use gtk::glib;

const PLACE_ID: &str = "placeid=";
const ONLY_ROSEMARY_CAN_FOLLOW: [&str; 5] = [
    "linkcode=",
    "accesscode=",
    "userid=",
    "share_links",
    "single-sign-on",
];

pub fn place_to_join(destination: &Destination) -> anyhow::Result<Option<u64>> {
    match destination {
        Destination::Link(link) => place_in_link(link),
        other => Ok(other.place_id()),
    }
}

fn place_in_link(link: &str) -> anyhow::Result<Option<u64>> {
    let link = glib::Uri::unescape_string(link, None)
        .map_or_else(|| link.to_owned(), Into::into)
        .to_ascii_lowercase();
    if ONLY_ROSEMARY_CAN_FOLLOW
        .iter()
        .any(|part| link.contains(part))
    {
        bail!(
            "{}",
            tr!("Tetra can't open this link yet. To use it, run Roblox with Rosemary in Settings.")
        );
    }
    Ok(link.split_once(PLACE_ID).and_then(|(_, rest)| {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok().filter(|&place_id| place_id > 0)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_game_in_links_from_the_website_and_from_quadra() {
        for link in [
            "roblox://experiences/start?placeId=1818",
            "roblox://placeId=1818&launchData=a",
            "roblox-player:1+launchmode:play+gameinfo:x+placelauncherurl:https%3A%2F%2Fwww.roblox.com%2FGame%2FPlaceLauncher.ashx%3Frequest%3DRequestGame%26placeId%3D1818%26isPlayTogetherGame%3Dfalse",
        ] {
            assert_eq!(place_in_link(link).unwrap(), Some(1818), "{link}");
        }
    }

    #[test]
    fn a_link_without_a_game_opens_roblox() {
        for link in ["roblox://", "roblox-player:1+launchmode:app"] {
            assert_eq!(place_in_link(link).unwrap(), None, "{link}");
        }
    }

    #[test]
    fn refuses_links_that_would_end_up_somewhere_else() {
        for link in [
            "roblox://experiences/start?placeId=1818&linkCode=abc",
            "roblox://experiences/start?placeId=1818&accessCode=abc",
            "roblox-player:1+placelauncherurl:https%3A%2F%2Fx%3Frequest%3DRequestFollowUser%26userId%3D1",
            "roblox://navigation/share_links?code=abc&type=ExperienceInvite",
            "roblox://single-sign-on/login?code=abc",
        ] {
            assert!(place_in_link(link).is_err(), "{link}");
        }
    }

    #[test]
    fn a_chosen_server_or_region_still_joins_the_game() {
        let server = Destination::Server {
            place_id: 1818,
            job_id: "a".to_owned(),
        };
        assert_eq!(place_to_join(&server).unwrap(), Some(1818));
        assert_eq!(place_to_join(&Destination::RobloxApp).unwrap(), None);
    }
}
