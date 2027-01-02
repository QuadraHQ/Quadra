use gtk::glib;
use serde::{Deserialize, Serialize};

const MISSING_PLACE_ID: u64 = 0;
const MAX_REMEMBERED_GAMES: usize = 50;
const RECENT_GAMES: usize = 5;
const MAX_REMEMBERED_SERVERS_PER_GAME: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedServer {
    pub job_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    pub joined_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayedGame {
    pub place_id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub universe_id: Option<u64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub servers: Vec<JoinedServer>,
}

impl PlayedGame {
    pub fn last_played_at(&self) -> Option<i64> {
        self.servers.first().map(|server| server.joined_at)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub universe_id: Option<u64>,
    pub name: String,
    pub places: Vec<u64>,
    pub servers: Vec<(u64, JoinedServer)>,
}

impl Game {
    pub fn id(&self) -> u64 {
        self.universe_id.unwrap_or(self.latest_place())
    }

    pub fn latest_place(&self) -> u64 {
        self.places[0]
    }

    pub fn last_played_at(&self) -> Option<i64> {
        self.servers.first().map(|(_, server)| server.joined_at)
    }

    fn add(&mut self, played: &PlayedGame) {
        if self.name.is_empty() {
            self.name.clone_from(&played.name);
        }
        self.places.push(played.place_id);
        let servers = played.servers.iter().cloned();
        self.servers
            .extend(servers.map(|server| (played.place_id, server)));
        self.servers
            .sort_by_key(|(_, server)| std::cmp::Reverse(server.joined_at));
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed, Serialize, Deserialize)]
#[boxed_type(name = "QuadraServerHistory")]
#[serde(transparent)]
pub struct ServerHistory(pub Vec<PlayedGame>);

impl ServerHistory {
    pub fn without_missing_place_ids(mut self) -> Self {
        self.0.retain(|game| game.place_id != MISSING_PLACE_ID);
        self
    }

    pub fn games(&self) -> Vec<Game> {
        let mut games: Vec<Game> = Vec::new();
        for played in &self.0 {
            let same_game = games
                .iter_mut()
                .find(|game| game.universe_id.is_some() && game.universe_id == played.universe_id);
            if let Some(game) = same_game {
                game.add(played);
                continue;
            }
            let mut game = Game {
                universe_id: played.universe_id,
                name: String::new(),
                places: Vec::new(),
                servers: Vec::new(),
            };
            game.add(played);
            games.push(game);
        }
        games
    }

    pub fn recent_games(&self) -> Vec<Game> {
        let mut games = self.games();
        games.truncate(RECENT_GAMES);
        games
    }

    pub fn places_without_universe(&self) -> Vec<u64> {
        self.0
            .iter()
            .filter(|game| game.universe_id.is_none())
            .map(|game| game.place_id)
            .collect()
    }

    pub fn universe_of(&self, place_id: u64) -> Option<u64> {
        self.0
            .iter()
            .find(|game| game.place_id == place_id)?
            .universe_id
    }

    pub fn with_universe(&self, place_id: u64, universe_id: u64) -> Self {
        let mut games = self.0.clone();
        for game in games.iter_mut().filter(|game| game.place_id == place_id) {
            game.universe_id = Some(universe_id);
        }
        Self(games)
    }

    pub fn with_join(&self, place_id: u64, mut server: JoinedServer) -> Self {
        if place_id == MISSING_PLACE_ID {
            return self.clone();
        }
        let mut games = self.0.clone();
        let earlier = games.iter().flat_map(|game| &game.servers);
        let latest = earlier.map(|server| server.joined_at).max();
        server.joined_at = server.joined_at.max(latest.unwrap_or_default());
        let mut game = match games.iter().position(|game| game.place_id == place_id) {
            Some(position) => games.remove(position),
            None => PlayedGame {
                place_id,
                universe_id: None,
                name: String::new(),
                servers: Vec::new(),
            },
        };

        if let Some(position) = game
            .servers
            .iter()
            .position(|joined| joined.job_id == server.job_id)
        {
            let earlier_join = game.servers.remove(position);
            server.location = server.location.or(earlier_join.location);
            server.address = server.address.or(earlier_join.address);
        }
        game.servers.insert(0, server);
        game.servers.truncate(MAX_REMEMBERED_SERVERS_PER_GAME);

        games.insert(0, game);
        games.truncate(MAX_REMEMBERED_GAMES);
        Self(games)
    }

    pub fn with_game_name(&self, place_id: u64, name: &str) -> Self {
        let mut games = self.0.clone();
        for game in games.iter_mut().filter(|game| game.place_id == place_id) {
            game.name = name.to_owned();
        }
        Self(games)
    }

    pub fn with_location(&self, job_id: &str, location: &str) -> Self {
        let mut games = self.0.clone();
        let servers = games.iter_mut().flat_map(|game| game.servers.iter_mut());
        for server in servers.filter(|server| server.job_id == job_id && server.location.is_none())
        {
            server.location = Some(location.to_owned());
        }
        Self(games)
    }

    pub fn lacks_name_for(&self, place_id: u64) -> bool {
        self.0
            .iter()
            .any(|game| game.place_id == place_id && game.name.is_empty())
    }

    pub fn job_ids_in(&self, place_id: u64) -> Vec<String> {
        self.0
            .iter()
            .filter(|game| game.place_id == place_id)
            .flat_map(|game| game.servers.iter().map(|server| server.job_id.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(job_id: &str, joined_at: i64) -> JoinedServer {
        JoinedServer {
            job_id: job_id.to_owned(),
            address: None,
            location: None,
            joined_at,
        }
    }

    #[test]
    fn places_of_one_game_are_shown_as_one_game() {
        let history = ServerHistory::default()
            .with_join(10, joined("lobby", 1))
            .with_join(20, joined("other game", 2))
            .with_join(11, joined("dungeon", 3))
            .with_join(10, joined("lobby again", 4))
            .with_game_name(11, "The Forge")
            .with_universe(10, 1)
            .with_universe(11, 1);

        let games = history.games();
        assert_eq!(games.len(), 2);
        let forge = &games[0];
        assert_eq!(forge.name, "The Forge");
        assert_eq!(forge.latest_place(), 10);
        assert_eq!(forge.places, [10, 11]);
        let servers: Vec<_> = forge
            .servers
            .iter()
            .map(|(place_id, server)| (*place_id, server.job_id.as_str()))
            .collect();
        assert_eq!(
            servers,
            [(10, "lobby again"), (11, "dungeon"), (10, "lobby")]
        );
        assert_eq!(games[1].id(), 20);
    }

    #[test]
    fn only_the_last_five_games_are_recent() {
        let history = (1..=7).fold(ServerHistory::default(), |history, place_id| {
            history.with_join(place_id, joined(&place_id.to_string(), place_id as i64))
        });
        let history = history.with_join(2, joined("again", 8));

        let recent: Vec<u64> = history.recent_games().iter().map(Game::id).collect();
        assert_eq!(recent, [2, 7, 6, 5, 4]);
        assert_eq!(history.games().len(), 7);
    }

    #[test]
    fn places_without_an_id_are_ignored() {
        let history = ServerHistory::default().with_join(5, joined("a", 1));
        assert_eq!(history.with_join(0, joined("b", 2)), history);
        let saved = r#"[{"place_id": 0, "servers": []}, {"place_id": 5, "servers": []}]"#;
        let saved: ServerHistory = serde_json::from_str(saved).unwrap();
        let places: Vec<u64> = saved
            .without_missing_place_ids()
            .0
            .iter()
            .map(|game| game.place_id)
            .collect();
        assert_eq!(places, [5]);
    }

    #[test]
    fn games_stay_apart_until_their_universe_is_known() {
        let history = ServerHistory::default()
            .with_join(1, joined("a", 1))
            .with_join(2, joined("b", 2));
        assert_eq!(history.games().len(), 2);
        assert_eq!(history.places_without_universe(), [2, 1]);
    }

    #[test]
    fn history_saved_before_universes_were_known_still_loads() {
        let saved = r#"[{"place_id": 5, "servers": [{"job_id": "a", "joined_at": 1}]}]"#;
        let history: ServerHistory = serde_json::from_str(saved).unwrap();
        assert_eq!(history.games()[0].latest_place(), 5);
        assert!(
            !serde_json::to_string(&history)
                .unwrap()
                .contains("universe")
        );
    }

    #[test]
    fn the_last_server_stays_the_last_when_the_clock_goes_back() {
        let server = |job_id: &str, joined_at| JoinedServer {
            job_id: job_id.to_owned(),
            address: None,
            location: None,
            joined_at,
        };
        let history = ServerHistory::default()
            .with_join(1, server("first", 5000))
            .with_join(1, server("second", 1400));
        assert_eq!(history.games()[0].servers[0].1.job_id, "second");
    }
}
