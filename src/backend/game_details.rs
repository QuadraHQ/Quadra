use super::req_agent::get_json;
use crate::i18n::tr;
use anyhow::Context;
use serde::Deserialize;

const ICON_IS_READY: &str = "Completed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameDetails {
    pub name: String,
    pub creator: String,
    pub creator_is_verified: bool,
    pub icon_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Universe {
    universe_id: Option<u64>,
}

#[derive(Deserialize)]
struct Listing<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
struct Game {
    name: String,
    creator: Creator,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Creator {
    name: String,
    #[serde(default)]
    has_verified_badge: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Icon {
    state: String,
    image_url: Option<String>,
}

#[derive(Deserialize)]
struct Thumbnails {
    #[serde(default)]
    thumbnails: Vec<Icon>,
}

pub fn fetch(place_id: u64) -> anyhow::Result<GameDetails> {
    fetch_universe(universe_of(place_id)?)
}

pub fn universe_of(place_id: u64) -> anyhow::Result<u64> {
    let universe: Universe = get_json(&format!(
        "https://apis.roblox.com/universes/v1/places/{place_id}/universe"
    ))?;
    universe.universe_id.with_context(|| {
        tr!(
            "Place {place_id} doesn't belong to a game",
            place_id = place_id
        )
    })
}

pub fn thumbnail_url(universe_id: u64) -> anyhow::Result<Option<String>> {
    let games: Listing<Thumbnails> = get_json(&format!(
        "https://thumbnails.roblox.com/v1/games/multiget/thumbnails?universeIds={universe_id}&countPerUniverse=1&size=768x432&format=Png"
    ))?;
    Ok(first_thumbnail(games))
}

fn first_thumbnail(games: Listing<Thumbnails>) -> Option<String> {
    let first = games.data.into_iter().next()?;
    completed_image_url(Listing {
        data: first.thumbnails.into_iter().take(1).collect(),
    })
}

pub fn fetch_universe(universe_id: u64) -> anyhow::Result<GameDetails> {
    let games: Listing<Game> = get_json(&format!(
        "https://games.roblox.com/v1/games?universeIds={universe_id}"
    ))?;
    let game = games.data.into_iter().next().with_context(|| {
        tr!(
            "Roblox has no details for game {universe_id}",
            universe_id = universe_id
        )
    })?;

    Ok(GameDetails {
        name: game.name,
        creator: game.creator.name,
        creator_is_verified: game.creator.has_verified_badge,
        icon_url: icon_url(universe_id).unwrap_or_else(|error| {
            eprintln!("Couldn't get the icon of game {universe_id}: {error:#}");
            None
        }),
    })
}

fn icon_url(universe_id: u64) -> anyhow::Result<Option<String>> {
    let icons: Listing<Icon> = get_json(&format!(
        "https://thumbnails.roblox.com/v1/games/icons?universeIds={universe_id}&size=512x512&format=Png&isCircular=false"
    ))?;
    Ok(completed_image_url(icons))
}

pub fn asset_image_url(asset_id: u64) -> anyhow::Result<Option<String>> {
    let images: Listing<Icon> = get_json(&format!(
        "https://thumbnails.roblox.com/v1/assets?assetIds={asset_id}&returnPolicy=PlaceHolder&size=512x512&format=Png&isCircular=false"
    ))?;
    Ok(completed_image_url(images))
}

fn completed_image_url(images: Listing<Icon>) -> Option<String> {
    images
        .data
        .into_iter()
        .find(|image| image.state == ICON_IS_READY)
        .and_then(|image| image.image_url)
        .filter(|url| !url.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thumbnail_is_used_only_once_it_is_ready() {
        let url = |reply: &str| first_thumbnail(serde_json::from_str(reply).unwrap());
        assert_eq!(
            url(
                r#"{"data":[{"universeId":1,"error":null,"thumbnails":[{"targetId":2,"state":"Completed","imageUrl":"https://tr.rbxcdn.com/a.png","version":"x"}]}]}"#
            ),
            Some("https://tr.rbxcdn.com/a.png".to_owned())
        );
        for reply in [
            r#"{"data":[]}"#,
            r#"{"data":[{"universeId":1,"thumbnails":[]}]}"#,
            r#"{"data":[{"universeId":1,"error":{"code":1}}]}"#,
            r#"{"data":[{"thumbnails":[{"state":"Pending","imageUrl":""}]}]}"#,
            r#"{"data":[{"thumbnails":[{"state":"Blocked","imageUrl":null}]}]}"#,
        ] {
            assert_eq!(url(reply), None, "{reply}");
        }
    }
}
