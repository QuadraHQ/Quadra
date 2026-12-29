const GAME_PAGE_PATH: &str = "/games/";
const URL_PATH_ENDINGS: [char; 3] = ['/', '?', '#'];
const INVITES: [&str; 3] = [
    "privateserverlinkcode=",
    "/share?code=",
    "/share-links?code=",
];
const NOT_A_GAME: &str = "That's not a Roblox link or game ID";
const AN_INVITE: &str = "This is an invite link. Open it in your browser.";

pub fn place_id_in(text: &str) -> Result<u64, &'static str> {
    let text = text.trim();
    let lowercase = text.to_lowercase();
    if INVITES.iter().any(|invite| lowercase.contains(invite)) {
        return Err(AN_INVITE);
    }
    let place_id = match text.split_once(GAME_PAGE_PATH) {
        Some((_, after_games)) => after_games.split(URL_PATH_ENDINGS).next(),
        None => Some(text),
    };
    place_id
        .and_then(|place_id| place_id.parse().ok())
        .ok_or(NOT_A_GAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invites_never_join_a_public_server() {
        let game = "https://www.roblox.com/games/123/Name";
        assert_eq!(place_id_in(game), Ok(123));
        assert_eq!(place_id_in(" 123 "), Ok(123));
        assert_eq!(place_id_in("hello"), Err(NOT_A_GAME));
        for invite in [
            "https://www.roblox.com/games/123/Name?privateServerLinkCode=9",
            "https://www.roblox.com/share?code=abc&type=Server",
        ] {
            assert_eq!(place_id_in(invite), Err(AN_INVITE));
        }
    }
}
