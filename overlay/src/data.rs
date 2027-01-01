use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const USER_AGENT: &str = "QuadraOverlay/0.1 (+https://quadrahq.org)";
const API_TIMEOUT: Duration = Duration::from_secs(12);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const LOG_TAIL_BYTES: u64 = 512 * 1024;
const SESSION_LOG_FRESH: Duration = Duration::from_secs(120);
const SESSION_LOG_RETENTION: Duration = Duration::from_secs(12 * 60 * 60);
const MAX_COOKIE_BYTES: u64 = 1024 * 1024;
const MAX_ARTWORK_BYTES: u64 = 2 * 1024 * 1024;
const MAX_ARTWORK_ITEMS: usize = 32;
const MAX_ARTWORK_CACHE_BYTES: usize = 24 * 1024 * 1024;
const ARTWORK_CACHE_TTL: Duration = Duration::from_secs(10 * 60);
const SEARCH_LIMIT: usize = 24;
const SERVER_PAGE_LIMIT: usize = 100;
const SERVER_MAX_PAGES_PER_ORDER: usize = 10;
const SERVER_CACHE_TTL: Duration = Duration::from_secs(60);
const SERVER_REQUEST_WINDOW: Duration = Duration::from_secs(60);
const SERVER_REQUEST_LIMIT: usize = 3;
const COOKIE_NAME: &str = "ROBLOSECURITY";
const SESSION_COOKIE: &str = ".ROBLOSECURITY";

static PREFIX_OVERRIDE: LazyLock<Mutex<Option<PathBuf>>> = LazyLock::new(|| Mutex::new(None));

pub fn set_prefix(path: Option<PathBuf>) {
    if let Ok(mut prefix) = PREFIX_OVERRIDE.lock() {
        *prefix = path;
    }
}

static API_AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_global(Some(API_TIMEOUT))
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .max_redirects(0)
            .build(),
    )
});

#[derive(Default)]
struct ArtworkCache {
    entries: HashMap<String, CachedArtwork>,
    bytes: usize,
}

struct CachedArtwork {
    bytes: Arc<[u8]>,
    fetched: Instant,
    used: Instant,
}

impl ArtworkCache {
    fn get(&mut self, url: &str) -> Option<Arc<[u8]>> {
        let now = Instant::now();
        let entry = self.entries.get_mut(url)?;
        if now.duration_since(entry.fetched) >= ARTWORK_CACHE_TTL {
            let entry = self.entries.remove(url)?;
            self.bytes = self.bytes.saturating_sub(entry.bytes.len());
            return None;
        }
        entry.used = now;
        Some(Arc::clone(&entry.bytes))
    }

    fn insert(&mut self, url: String, bytes: Vec<u8>) {
        if bytes.is_empty() || bytes.len() > MAX_ARTWORK_CACHE_BYTES {
            return;
        }
        if let Some(previous) = self.entries.remove(&url) {
            self.bytes = self.bytes.saturating_sub(previous.bytes.len());
        }
        while self.bytes + bytes.len() > MAX_ARTWORK_CACHE_BYTES {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(url, _)| url.clone())
            else {
                break;
            };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(entry.bytes.len());
            }
        }
        let now = Instant::now();
        self.bytes += bytes.len();
        self.entries.insert(
            url,
            CachedArtwork {
                bytes: Arc::from(bytes),
                fetched: now,
                used: now,
            },
        );
    }
}

static ARTWORK_CACHE: LazyLock<Mutex<ArtworkCache>> =
    LazyLock::new(|| Mutex::new(ArtworkCache::default()));

#[derive(Debug, Clone)]
pub enum Load<T> {
    Loading,
    Ready(T),
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum Auth {
    SignedIn(User),
    SignedOut,
    Failed(String),
}

impl Auth {
    pub fn user(&self) -> Option<&User> {
        match self {
            Self::SignedIn(user) => Some(user),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub started_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Game {
    pub place_id: u64,
    pub universe_id: Option<u64>,
    pub name: String,
    pub playing: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Server {
    pub id: String,
    pub playing: u32,
    pub max_players: u32,
    pub ping: u32,
    pub fps: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerOrder {
    Asc,
    Desc,
}

impl ServerOrder {
    const ALL: [Self; 2] = [Self::Asc, Self::Desc];

    pub fn for_most_players(most_players: bool) -> Self {
        if most_players { Self::Desc } else { Self::Asc }
    }

    fn param(self) -> &'static str {
        match self {
            Self::Asc => "Asc",
            Self::Desc => "Desc",
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ServerCursor {
    next: Option<String>,
    done: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ServerPage {
    pub servers: Vec<Server>,
    asc: ServerCursor,
    desc: ServerCursor,
}

impl ServerPage {
    pub fn from_servers(servers: Vec<Server>) -> Self {
        Self {
            servers,
            ..Self::default()
        }
    }

    pub fn has_more(&self, order: ServerOrder) -> bool {
        let cursor = match order {
            ServerOrder::Asc => &self.asc,
            ServerOrder::Desc => &self.desc,
        };
        !cursor.done
            && cursor
                .next
                .as_deref()
                .is_some_and(|cursor| !cursor.is_empty())
    }
}

#[derive(Clone)]
pub struct PrivateServer {
    pub place_id: u64,
    pub game_name: String,
    pub name: String,
    pub playing: u32,
    pub max_players: u32,
    pub ping: u32,
    pub access_code: Option<String>,
}

impl std::fmt::Debug for PrivateServer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PrivateServer")
            .field("place_id", &self.place_id)
            .field("game_name", &self.game_name)
            .field("name", &self.name)
            .field("playing", &self.playing)
            .field("max_players", &self.max_players)
            .field("ping", &self.ping)
            .field(
                "access_code",
                &self.access_code.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct Badge {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub rarity: f64,
    pub awarded_count: u64,
    pub awarded_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HistoryGame {
    pub place_id: u64,
    pub name: String,
    pub last_played_at: i64,
    pub server_count: usize,
    pub last_job_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Friend {
    pub id: u64,
    pub name: String,
    pub display_name: String,
    pub presence: String,
    pub location: Option<String>,
    pub place_id: Option<u64>,
    pub job_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub auth: Auth,
    pub session: Option<Session>,
    pub game: Option<Game>,
    pub servers: Load<ServerPage>,
    pub private_servers: Load<Vec<PrivateServer>>,
    pub private_servers_error: Option<String>,
    pub badges: Load<Vec<Badge>>,
    pub badge_awards_error: Option<String>,
    pub games: Load<Vec<Game>>,
    pub games_error: Option<String>,
    pub history: Load<Vec<HistoryGame>>,
    pub friends: Load<Vec<Friend>>,
}

#[derive(Debug, Clone, Default)]
pub struct ArtworkBytes {
    pub avatar: Option<Vec<u8>>,
    pub badges: HashMap<u64, Vec<u8>>,
    pub places: HashMap<u64, Vec<u8>>,
    pub friends: HashMap<u64, Vec<u8>>,
}

impl Snapshot {
    pub fn loading() -> Self {
        Self {
            auth: Auth::SignedOut,
            session: None,
            game: None,
            servers: Load::Loading,
            private_servers: Load::Loading,
            private_servers_error: None,
            badges: Load::Loading,
            badge_awards_error: None,
            games: Load::Loading,
            games_error: None,
            history: Load::Loading,
            friends: Load::Loading,
        }
    }

    pub fn game_name(&self) -> Option<&str> {
        if let Some(game) = &self.game {
            return Some(game.name.as_str());
        }
        let session = self.session.as_ref()?;
        match &self.history {
            Load::Ready(history) => history
                .iter()
                .find(|game| game.place_id == session.place_id)
                .map(|game| game.name.as_str()),
            _ => None,
        }
    }

    pub fn current_server(&self) -> Option<&Server> {
        let job_id = self.session.as_ref()?.job_id.as_deref()?;
        match &self.servers {
            Load::Ready(page) => page.servers.iter().find(|server| server.id == job_id),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ApiError {
    status: Option<u16>,
    detail: String,
}

impl ApiError {
    fn status(status: u16) -> Self {
        Self {
            status: Some(status),
            detail: String::new(),
        }
    }

    fn network(detail: impl Into<String>) -> Self {
        Self {
            status: None,
            detail: detail.into(),
        }
    }

    fn rate_limit(wait: Duration) -> Self {
        Self {
            status: Some(429),
            detail: format!(
                "Roblox allows 3 public server list requests per minute. Try again in {} seconds.",
                wait.as_secs().max(1)
            ),
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.status {
            Some(401 | 403) => formatter.write_str(
                "Roblox rejected the saved session. Open Roblox through Quadra, sign in again, and retry.",
            ),
            Some(404) => formatter.write_str("Roblox has no data for this game."),
            Some(429) if !self.detail.is_empty() => formatter.write_str(&self.detail),
            Some(429) => formatter.write_str("Roblox is rate limiting requests. Try again in a minute."),
            Some(status) => write!(formatter, "Roblox returned HTTP {status}."),
            None => write!(formatter, "Couldn't reach Roblox: {}", self.detail),
        }
    }
}

pub fn load() -> Snapshot {
    let cookie = read_cookie();
    let auth = match cookie.as_deref() {
        Some(cookie) => match fetch_user(cookie) {
            Ok(user) => Auth::SignedIn(user),
            Err(error) if error.status == Some(401) => Auth::SignedOut,
            Err(error) => Auth::Failed(error.to_string()),
        },
        None => Auth::SignedOut,
    };

    let history = read_history();
    let session = detect_session(history.as_ref().ok().map(Vec::as_slice));
    let game = session
        .as_ref()
        .and_then(|session| fetch_game_for_place(session.place_id).ok());

    let (servers, private_servers, private_servers_error, badges, badge_awards_error) =
        match &session {
            Some(session) => {
                let servers = servers_of(session.place_id);
                let game_name = game
                    .as_ref()
                    .map(|game| game.name.as_str())
                    .unwrap_or_default();
                let (private_servers, private_servers_error) =
                    private_servers_of(session.place_id, game_name, cookie.as_deref(), &auth);
                let (badges, badge_awards_error) =
                    badges_of(session.place_id, cookie.as_deref(), &auth);
                (
                    servers,
                    private_servers,
                    private_servers_error,
                    badges,
                    badge_awards_error,
                )
            }
            None => (
                Load::Ready(ServerPage::from_servers(Vec::new())),
                Load::Ready(Vec::new()),
                None,
                Load::Ready(Vec::new()),
                None,
            ),
        };

    let history_games = history.as_ref().ok().map(|history| {
        history
            .iter()
            .map(|game| Game {
                place_id: game.place_id,
                universe_id: None,
                name: game.name.clone(),
                playing: None,
            })
            .collect::<Vec<_>>()
    });

    let (games, games_error) = games_of(history_games, cookie.as_deref(), &auth);
    let friends = friends_of(cookie.as_deref(), &auth);

    Snapshot {
        auth,
        session,
        game,
        servers,
        private_servers,
        private_servers_error,
        badges,
        badge_awards_error,
        games,
        games_error,
        history: history.map_or_else(Load::Failed, Load::Ready),
        friends,
    }
}

pub fn load_artwork(snapshot: &Snapshot) -> ArtworkBytes {
    let mut artwork = ArtworkBytes::default();

    if let Some(user) = snapshot.auth.user() {
        let url = format!(
            "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds={}&size=150x150&format=Png&isCircular=true",
            user.id
        );
        if let Some(image) = thumbnail_urls(&url).remove(&user.id) {
            artwork.avatar = fetch_artwork(&image);
        }
    }

    let badge_ids = match &snapshot.badges {
        Load::Ready(badges) => badges
            .iter()
            .take(MAX_ARTWORK_ITEMS)
            .map(|badge| badge.id.to_string())
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    if !badge_ids.is_empty() {
        let url = format!(
            "https://thumbnails.roblox.com/v1/badges/icons?badgeIds={}&size=150x150&format=Png&isCircular=false",
            badge_ids.join(",")
        );
        for (id, image) in thumbnail_urls(&url) {
            if let Some(bytes) = fetch_artwork(&image) {
                artwork.badges.insert(id, bytes);
            }
        }
    }

    let mut place_ids = Vec::new();
    if let Some(game) = &snapshot.game {
        push_artwork_id(&mut place_ids, game.place_id);
    }
    if let Some(session) = &snapshot.session {
        push_artwork_id(&mut place_ids, session.place_id);
    }
    if let Load::Ready(games) = &snapshot.games {
        for game in games.iter().take(MAX_ARTWORK_ITEMS) {
            push_artwork_id(&mut place_ids, game.place_id);
        }
    }
    if let Load::Ready(history) = &snapshot.history {
        for game in history.iter().take(MAX_ARTWORK_ITEMS) {
            push_artwork_id(&mut place_ids, game.place_id);
        }
    }
    artwork.places = load_place_images(&place_ids);
    if let Load::Ready(friends) = &snapshot.friends {
        let friend_ids = friends
            .iter()
            .take(MAX_ARTWORK_ITEMS)
            .map(|friend| friend.id)
            .collect::<Vec<_>>();
        if !friend_ids.is_empty() {
            let url = format!(
                "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds={}&size=48x48&format=Png&isCircular=true",
                friend_ids
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            );
            for (id, image) in thumbnail_urls(&url) {
                if let Some(bytes) = fetch_artwork(&image) {
                    artwork.friends.insert(id, bytes);
                }
            }
        }
    }
    artwork
}

pub fn search_games(query: &str) -> Result<Vec<Game>, ApiError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    #[derive(Deserialize)]
    struct SearchResponse {
        #[serde(default, rename = "searchResults")]
        search_results: Vec<SearchGroup>,
    }

    #[derive(Deserialize)]
    struct SearchGroup {
        #[serde(default)]
        contents: Vec<SearchContent>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct SearchContent {
        #[serde(default)]
        universe_id: u64,
        #[serde(default)]
        name: String,
        #[serde(default)]
        player_count: u64,
        #[serde(default)]
        root_place_id: u64,
        #[serde(default)]
        content_type: String,
    }

    let url = format!(
        "https://apis.roblox.com/search-api/omni-search?searchQuery={}&pageToken=&sessionId=quadra-overlay&pageType=all",
        encode_query(query)
    );
    let response: SearchResponse = api_get(&url, None)?;
    let mut seen = std::collections::HashSet::new();
    let games = response
        .search_results
        .into_iter()
        .flat_map(|group| group.contents)
        .filter(|content| content.content_type == "Game" || content.content_type.is_empty())
        .filter(|content| content.root_place_id > 0 && content.universe_id > 0)
        .filter(|content| seen.insert(content.root_place_id))
        .take(SEARCH_LIMIT)
        .map(|content| Game {
            place_id: content.root_place_id,
            universe_id: Some(content.universe_id),
            name: content.name,
            playing: Some(content.player_count),
        })
        .collect();
    Ok(games)
}

impl Friend {
    pub fn in_game(&self) -> bool {
        self.presence.eq_ignore_ascii_case("InGame")
    }
}

fn friends_of(cookie: Option<&str>, auth: &Auth) -> Load<Vec<Friend>> {
    let Some(user) = auth.user() else {
        return Load::Ready(Vec::new());
    };
    let Some(cookie) = cookie else {
        return Load::Ready(Vec::new());
    };
    match fetch_online_friends(user.id, cookie) {
        Ok(friends) => Load::Ready(friends),
        Err(error) => Load::Failed(error),
    }
}

fn fetch_online_friends(user_id: u64, cookie: &str) -> Result<Vec<Friend>, String> {
    #[derive(Deserialize)]
    struct FriendListing {
        #[serde(default)]
        data: Vec<FriendData>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct FriendData {
        id: u64,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        user_presence: Option<serde_json::Value>,
    }

    let listing: FriendListing = api_get(
        &format!("https://friends.roblox.com/v1/users/{user_id}/friends/online"),
        Some(cookie),
    )
    .map_err(|error| error.to_string())?;
    let mut friends = listing
        .data
        .into_iter()
        .map(|entry| {
            let presence = entry.user_presence.as_ref();
            let presence_name = presence
                .and_then(|value| {
                    value
                        .get("UserPresenceType")
                        .or_else(|| value.get("userPresenceType"))
                })
                .map(presence_name)
                .unwrap_or_else(|| "Online".to_owned());
            let in_game = presence_name.eq_ignore_ascii_case("InGame");
            let location = presence
                .and_then(|value| value.get("lastLocation"))
                .and_then(serde_json::Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            let place_id = in_game
                .then(|| {
                    presence
                        .and_then(|value| value.get("rootPlaceId").or_else(|| value.get("placeId")))
                        .and_then(serde_json::Value::as_u64)
                })
                .flatten();
            let job_id = in_game
                .then(|| {
                    presence
                        .and_then(|value| value.get("gameInstanceId"))
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned)
                })
                .flatten();
            Friend {
                id: entry.id,
                name: entry.name.unwrap_or_default(),
                display_name: entry.display_name.unwrap_or_default(),
                presence: presence_name,
                location,
                place_id,
                job_id,
            }
        })
        .collect::<Vec<_>>();
    let ids = friends.iter().map(|friend| friend.id).collect::<Vec<_>>();
    if !ids.is_empty() {
        #[derive(Deserialize)]
        struct UserListing {
            #[serde(default)]
            data: Vec<UserData>,
        }

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct UserData {
            id: u64,
            name: String,
            #[serde(default)]
            display_name: String,
        }

        let body = serde_json::json!({"userIds": ids, "excludeBannedUsers": false});
        if let Ok(listing) =
            api_post::<UserListing>("https://users.roblox.com/v1/users", &body, Some(cookie))
        {
            let profiles = listing
                .data
                .into_iter()
                .map(|user| {
                    (
                        user.id,
                        (
                            if user.display_name.trim().is_empty() {
                                user.name.clone()
                            } else {
                                user.display_name
                            },
                            user.name,
                        ),
                    )
                })
                .collect::<HashMap<_, _>>();
            for friend in &mut friends {
                if let Some((display_name, name)) = profiles.get(&friend.id) {
                    friend.display_name = display_name.clone();
                    friend.name = name.clone();
                } else if friend.name.is_empty() {
                    friend.name = friend.id.to_string();
                    friend.display_name = friend.name.clone();
                }
            }
        }
    }
    friends.sort_by_key(|friend| (!friend.in_game(), friend.display_name.to_lowercase()));
    friends.truncate(8);
    Ok(friends)
}

fn presence_name(value: &serde_json::Value) -> String {
    if let Some(name) = value.as_str() {
        return name.to_owned();
    }
    match value.as_u64() {
        Some(1) => "Online".to_owned(),
        Some(2) => "InGame".to_owned(),
        Some(3) => "InStudio".to_owned(),
        _ => "Offline".to_owned(),
    }
}

fn encode_query(query: &str) -> String {
    let mut encoded = String::with_capacity(query.len());
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else if byte == b' ' {
            encoded.push('+');
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn load_place_images(ids: &[u64]) -> HashMap<u64, Vec<u8>> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let ids = ids
        .iter()
        .take(MAX_ARTWORK_ITEMS)
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let url = format!(
        "https://thumbnails.roblox.com/v1/places/gameicons?placeIds={ids}&size=150x150&format=Png&isCircular=false"
    );
    thumbnail_urls(&url)
        .into_iter()
        .filter_map(|(id, image)| Some((id, fetch_artwork(&image)?)))
        .collect()
}

fn push_artwork_id(ids: &mut Vec<u64>, id: u64) {
    if id > 0 && ids.len() < MAX_ARTWORK_ITEMS && !ids.contains(&id) {
        ids.push(id);
    }
}

fn thumbnail_urls(url: &str) -> HashMap<u64, String> {
    #[derive(Deserialize)]
    struct ThumbnailListing {
        #[serde(default)]
        data: Vec<Thumbnail>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Thumbnail {
        target_id: u64,
        image_url: Option<String>,
    }

    let Ok(listing) = api_get::<ThumbnailListing>(url, None) else {
        return HashMap::new();
    };
    listing
        .data
        .into_iter()
        .filter_map(|thumbnail| Some((thumbnail.target_id, thumbnail.image_url?)))
        .collect()
}

fn fetch_artwork(url: &str) -> Option<Vec<u8>> {
    let host = url
        .strip_prefix("https://")?
        .split('/')
        .next()
        .unwrap_or_default();
    if !(host == "rbxcdn.com"
        || host.ends_with(".rbxcdn.com")
        || host == "roblox.com"
        || host.ends_with(".roblox.com"))
    {
        return None;
    }
    if let Some(bytes) = ARTWORK_CACHE
        .lock()
        .ok()
        .and_then(|mut cache| cache.get(url))
    {
        return Some(bytes.to_vec());
    }
    let mut response = API_AGENT.get(url).call().ok()?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_ARTWORK_BYTES)
        .read_to_vec()
        .ok()?;
    if bytes.is_empty() {
        return None;
    }
    if let Ok(mut cache) = ARTWORK_CACHE.lock() {
        cache.insert(url.to_owned(), bytes.clone());
    }
    Some(bytes)
}

fn servers_of(place_id: u64) -> Load<ServerPage> {
    match fetch_servers(place_id) {
        Ok(page) => Load::Ready(page),
        Err(error) => Load::Failed(error.to_string()),
    }
}

fn private_servers_of(
    place_id: u64,
    game_name: &str,
    cookie: Option<&str>,
    auth: &Auth,
) -> (Load<Vec<PrivateServer>>, Option<String>) {
    if auth.user().is_none() {
        return (Load::Ready(Vec::new()), None);
    }
    let Some(cookie) = cookie else {
        return (Load::Ready(Vec::new()), None);
    };
    let mut servers = Vec::new();
    let mut errors = Vec::new();
    match fetch_private_servers(place_id, game_name, cookie) {
        Ok(found) => servers.extend(found),
        Err(error) => errors.push(error.to_string()),
    }
    match fetch_other_private_servers(place_id, cookie) {
        Ok(found) => servers.extend(found),
        Err(error) => errors.push(format!("other games: {error}")),
    }
    if servers.is_empty() && !errors.is_empty() {
        return (Load::Failed(errors.join(" ")), None);
    }
    servers.sort_by_key(|server| {
        (
            server.place_id != place_id,
            server.game_name.to_lowercase(),
            server.name.to_lowercase(),
        )
    });
    servers.dedup_by(|left, right| {
        left.place_id == right.place_id
            && left.name == right.name
            && left.access_code == right.access_code
    });
    let error = (!errors.is_empty())
        .then(|| format!("Couldn't load some private servers: {}", errors.join(" ")));
    (Load::Ready(servers), error)
}

fn badges_of(
    place_id: u64,
    cookie: Option<&str>,
    auth: &Auth,
) -> (Load<Vec<Badge>>, Option<String>) {
    let universe_id = match fetch_universe(place_id) {
        Ok(universe_id) => universe_id,
        Err(error) => return (Load::Failed(error.to_string()), None),
    };

    let mut badges = match fetch_badges(universe_id) {
        Ok(badges) => badges,
        Err(error) => return (Load::Failed(error.to_string()), None),
    };

    let user = auth.user();
    let mut awards_error = None;
    if let (Some(user), Some(cookie)) = (user, cookie) {
        match fetch_awarded_dates(user.id, &badges, cookie) {
            Ok(awards) => {
                for badge in &mut badges {
                    badge.awarded_at = awards.get(&badge.id).cloned();
                }
            }
            Err(error) => awards_error = Some(error.to_string()),
        }
    } else if user.is_none() {
        awards_error =
            Some("Sign in through Quadra to see which badges your account has earned.".to_owned());
    }

    (Load::Ready(badges), awards_error)
}

fn games_of(
    history: Option<Vec<Game>>,
    cookie: Option<&str>,
    auth: &Auth,
) -> (Load<Vec<Game>>, Option<String>) {
    let history = history.unwrap_or_default();
    let mut games: Vec<Game> = Vec::new();
    let mut error = match auth {
        Auth::SignedOut => Some("Sign in through Quadra to see your favorite games.".to_owned()),
        Auth::Failed(error) => Some(error.clone()),
        Auth::SignedIn(_) => None,
    };

    if let (Some(user), Some(cookie)) = (auth.user(), cookie) {
        match fetch_favorites(user.id, cookie) {
            Ok(favorites) => games.extend(favorites),
            Err(failure) => error = Some(failure.to_string()),
        }
    }

    for game in history {
        if !games
            .iter()
            .any(|existing| existing.place_id == game.place_id)
        {
            games.push(game);
        }
    }

    (Load::Ready(games), error)
}

fn fetch_game_for_place(place_id: u64) -> Result<Game, ApiError> {
    let universe_id = fetch_universe(place_id)?;
    let mut game = fetch_game(universe_id)?;
    game.place_id = place_id;
    Ok(game)
}

fn fetch_user(cookie: &str) -> Result<User, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct AuthenticatedUser {
        id: u64,
        name: String,
        display_name: String,
    }

    let user: AuthenticatedUser = api_get(
        "https://users.roblox.com/v1/users/authenticated",
        Some(cookie),
    )?;
    Ok(User {
        id: user.id,
        name: user.name,
        display_name: user.display_name,
    })
}

fn fetch_universe(place_id: u64) -> Result<u64, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct PlaceUniverse {
        universe_id: Option<u64>,
    }

    let universe: PlaceUniverse = api_get(
        &format!("https://apis.roblox.com/universes/v1/places/{place_id}/universe"),
        None,
    )?;
    universe
        .universe_id
        .ok_or_else(|| ApiError::network(format!("Place {place_id} doesn't belong to a game.")))
}

fn fetch_game(universe_id: u64) -> Result<Game, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct GameListing {
        data: Vec<GameData>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct GameData {
        id: u64,
        root_place_id: Option<u64>,
        name: String,
        playing: Option<u64>,
    }

    let listing: GameListing = api_get(
        &format!("https://games.roblox.com/v1/games?universeIds={universe_id}"),
        None,
    )?;
    let game = listing.data.into_iter().next().ok_or_else(|| {
        ApiError::network(format!("Roblox has no details for game {universe_id}."))
    })?;
    Ok(Game {
        place_id: game.root_place_id.unwrap_or_default(),
        universe_id: Some(game.id),
        name: game.name,
        playing: game.playing,
    })
}

fn is_joinable_server(playing: u32, max_players: u32) -> bool {
    max_players == 0 || playing < max_players
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ServerListing {
    #[serde(default)]
    data: Vec<ServerData>,
    #[serde(default)]
    next_page_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerData {
    #[serde(default)]
    id: String,
    #[serde(default)]
    playing: u32,
    #[serde(default)]
    max_players: u32,
    #[serde(default)]
    ping: u32,
    #[serde(default)]
    fps: f32,
}

#[derive(Default, Clone)]
struct ServerOrderState {
    next_cursor: Option<String>,
    started: bool,
    done: bool,
    pages: usize,
    first_page: Vec<String>,
}

impl ServerOrderState {
    fn cursor(&self) -> ServerCursor {
        ServerCursor {
            next: self.next_cursor.clone(),
            done: self.done || self.pages >= SERVER_MAX_PAGES_PER_ORDER,
        }
    }
}

struct ServerCache {
    place_id: u64,
    initialized: bool,
    servers: HashMap<String, Server>,
    asc: ServerOrderState,
    desc: ServerOrderState,
    refreshed_at: Option<Instant>,
}

impl Default for ServerCache {
    fn default() -> Self {
        Self {
            place_id: 0,
            initialized: false,
            servers: HashMap::new(),
            asc: ServerOrderState::default(),
            desc: ServerOrderState::default(),
            refreshed_at: None,
        }
    }
}

impl ServerCache {
    fn order(&self, order: ServerOrder) -> &ServerOrderState {
        match order {
            ServerOrder::Asc => &self.asc,
            ServerOrder::Desc => &self.desc,
        }
    }

    fn order_mut(&mut self, order: ServerOrder) -> &mut ServerOrderState {
        match order {
            ServerOrder::Asc => &mut self.asc,
            ServerOrder::Desc => &mut self.desc,
        }
    }

    fn page(&self) -> ServerPage {
        let mut servers = self.servers.values().cloned().collect::<Vec<_>>();
        servers.sort_by(|left, right| {
            left.playing
                .cmp(&right.playing)
                .then_with(|| left.id.cmp(&right.id))
        });
        ServerPage {
            servers,
            asc: self.asc.cursor(),
            desc: self.desc.cursor(),
        }
    }
}

static SERVER_CACHE: LazyLock<Mutex<ServerCache>> =
    LazyLock::new(|| Mutex::new(ServerCache::default()));
static SERVER_FETCH_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
static SERVER_REQUEST_TIMES: LazyLock<Mutex<VecDeque<Instant>>> =
    LazyLock::new(|| Mutex::new(VecDeque::new()));

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn server_url(place_id: u64, order: ServerOrder, cursor: Option<&str>) -> String {
    let mut url = format!(
        "https://games.roblox.com/v1/games/{place_id}/servers/Public?sortOrder={}&limit={SERVER_PAGE_LIMIT}&excludeFullGames=true",
        order.param()
    );
    if let Some(cursor) = cursor.filter(|cursor| !cursor.is_empty()) {
        url.push_str("&cursor=");
        url.push_str(&encode_query(cursor));
    }
    url
}

fn server_entries(listing: ServerListing) -> (Vec<Server>, Option<String>) {
    let next = listing
        .next_page_cursor
        .filter(|cursor| !cursor.trim().is_empty());
    let servers = listing
        .data
        .into_iter()
        .filter_map(|server| {
            let id = server.id.trim();
            if id.is_empty() || !is_joinable_server(server.playing, server.max_players) {
                return None;
            }
            Some(Server {
                id: id.to_owned(),
                playing: server.playing,
                max_players: server.max_players,
                ping: server.ping,
                fps: server.fps,
            })
        })
        .collect();
    (servers, next)
}

fn server_request_wait(times: &mut VecDeque<Instant>, now: Instant) -> Option<Duration> {
    while let Some(front) = times.front() {
        if now.saturating_duration_since(*front) >= SERVER_REQUEST_WINDOW {
            times.pop_front();
        } else {
            break;
        }
    }
    if times.len() >= SERVER_REQUEST_LIMIT {
        let oldest = *times.front()?;
        let remaining = SERVER_REQUEST_WINDOW
            .saturating_sub(now.saturating_duration_since(oldest))
            .max(Duration::from_secs(1));
        return Some(remaining);
    }
    times.push_back(now);
    None
}

fn reserve_server_request() -> Result<(), ApiError> {
    let mut times = lock(&SERVER_REQUEST_TIMES);
    match server_request_wait(&mut times, Instant::now()) {
        Some(wait) => Err(ApiError::rate_limit(wait)),
        None => Ok(()),
    }
}

fn fetch_server_page(
    place_id: u64,
    order: ServerOrder,
    cursor: Option<&str>,
) -> Result<(Vec<Server>, Option<String>), ApiError> {
    reserve_server_request()?;
    let listing: ServerListing = api_get(&server_url(place_id, order, cursor), None)?;
    Ok(server_entries(listing))
}

fn fetch_servers(place_id: u64) -> Result<ServerPage, ApiError> {
    let _fetch = lock(&SERVER_FETCH_LOCK);
    let mut cache = lock(&SERVER_CACHE);
    if cache.place_id != place_id || !cache.initialized {
        *cache = ServerCache {
            place_id,
            initialized: true,
            ..ServerCache::default()
        };
    }
    let now = Instant::now();
    if cache
        .refreshed_at
        .is_some_and(|at| now.saturating_duration_since(at) < SERVER_CACHE_TTL)
    {
        return Ok(cache.page());
    }

    let mut error = None;
    let mut refreshed = Vec::new();
    for order in ServerOrder::ALL {
        match fetch_server_page(place_id, order, None) {
            Ok((servers, next)) => refreshed.push((order, servers, next)),
            Err(failure) => {
                error.get_or_insert(failure);
            }
        }
    }
    if !refreshed.is_empty() {
        apply_refreshed_listings(&mut cache, refreshed);
        cache.refreshed_at = Some(Instant::now());
    }
    if cache.servers.is_empty()
        && let Some(error) = error
    {
        return Err(error);
    }
    Ok(cache.page())
}

fn apply_refreshed_listings(
    cache: &mut ServerCache,
    listings: Vec<(ServerOrder, Vec<Server>, Option<String>)>,
) {
    let mut refreshed = Vec::new();
    for (order, page, next) in listings {
        let mut servers = HashMap::new();
        merge_servers(&mut servers, page);
        refreshed.push((order, servers, next));
    }
    for (order, servers, _) in &refreshed {
        let old_ids = std::mem::take(&mut cache.order_mut(*order).first_page);
        for id in old_ids {
            let appears_elsewhere = refreshed
                .iter()
                .any(|(other, page, _)| other != order && page.contains_key(&id))
                || ServerOrder::ALL
                    .into_iter()
                    .filter(|other| other != order)
                    .any(|other| cache.order(other).first_page.contains(&id));
            if !appears_elsewhere && !servers.contains_key(&id) {
                cache.servers.remove(&id);
            }
        }
    }
    for (order, servers, next) in refreshed {
        for server in servers.values() {
            cache.servers.insert(server.id.clone(), server.clone());
        }
        let state = cache.order_mut(order);
        state.first_page = servers.into_keys().collect();
        state.started = true;
        state.pages = 1;
        state.done = next.is_none();
        state.next_cursor = next;
    }
}

pub fn load_more_servers(place_id: u64, order: ServerOrder) -> Result<ServerPage, String> {
    let _fetch = lock(&SERVER_FETCH_LOCK);
    let mut cache = lock(&SERVER_CACHE);
    if cache.place_id != place_id || !cache.initialized {
        return Err(
            "The public server list changed. Reopen the Servers panel and try again.".to_owned(),
        );
    }
    let (cursor, done) = {
        let state = cache.order(order);
        (
            state.next_cursor.clone(),
            state.done || state.pages >= SERVER_MAX_PAGES_PER_ORDER,
        )
    };
    if done || (cache.order(order).started && cursor.is_none()) {
        let state = cache.order_mut(order);
        state.done = true;
        state.next_cursor = None;
        return Ok(cache.page());
    }
    let cursor_arg = if cache.order(order).started {
        cursor.as_deref()
    } else {
        None
    };
    let (servers, next) =
        fetch_server_page(place_id, order, cursor_arg).map_err(|error| error.to_string())?;
    let repeated = next.is_some() && next.as_deref() == cursor_arg;
    merge_servers(&mut cache.servers, servers);
    let state = cache.order_mut(order);
    state.started = true;
    state.pages += 1;
    state.next_cursor = if repeated { None } else { next };
    state.done = state.next_cursor.is_none() || state.pages >= SERVER_MAX_PAGES_PER_ORDER;
    if state.done {
        state.next_cursor = None;
    }
    cache.refreshed_at.get_or_insert_with(Instant::now);
    Ok(cache.page())
}

fn merge_servers(servers: &mut HashMap<String, Server>, page: Vec<Server>) {
    for server in page {
        servers.insert(server.id.clone(), server);
    }
}

fn fetch_private_servers(
    place_id: u64,
    game_name: &str,
    cookie: &str,
) -> Result<Vec<PrivateServer>, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct PrivateListing {
        #[serde(default)]
        data: Vec<PrivateData>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct PrivateData {
        name: Option<String>,
        #[serde(default)]
        playing: u32,
        #[serde(default)]
        max_players: u32,
        #[serde(default)]
        ping: u32,
        #[serde(default)]
        access_code: Option<String>,
    }

    let listing: PrivateListing = api_get(
        &format!(
            "https://games.roblox.com/v1/games/{place_id}/private-servers?limit=100&sortOrder=Desc"
        ),
        Some(cookie),
    )?;
    Ok(listing
        .data
        .into_iter()
        .filter_map(|server| {
            if !is_joinable_server(server.playing, server.max_players) {
                return None;
            }
            let access_code = server
                .access_code
                .filter(|code| is_safe_private_code(code))?;
            Some(PrivateServer {
                place_id,
                game_name: game_name.to_owned(),
                name: server
                    .name
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "Private server".to_owned()),
                playing: server.playing,
                max_players: server.max_players,
                ping: server.ping,
                access_code: Some(access_code),
            })
        })
        .collect())
}

fn fetch_other_private_servers(
    current_place_id: u64,
    cookie: &str,
) -> Result<Vec<PrivateServer>, ApiError> {
    let places = fetch_private_server_places(current_place_id, cookie)?;
    let mut servers = Vec::new();
    let mut last_error = None;
    let mut loaded = 0;
    for (place_id, game_name) in places {
        match fetch_private_servers(place_id, &game_name, cookie) {
            Ok(found) => {
                loaded += 1;
                servers.extend(found);
            }
            Err(error) => last_error = Some(error),
        }
    }
    if loaded == 0
        && let Some(error) = last_error
    {
        return Err(error);
    }
    Ok(servers)
}

fn fetch_private_server_places(
    current_place_id: u64,
    cookie: &str,
) -> Result<Vec<(u64, String)>, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct MyPrivateListing {
        #[serde(default)]
        data: Vec<MyPrivateData>,
        #[serde(default)]
        next_page_cursor: Option<String>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct MyPrivateData {
        #[serde(default)]
        active: Option<bool>,
        #[serde(default)]
        universe_id: Option<u64>,
        #[serde(default)]
        place_id: Option<u64>,
        #[serde(default)]
        universe_name: Option<String>,
    }

    let mut places: HashMap<u64, String> = HashMap::new();
    let mut last_error = None;
    for tab in ["MyPrivateServers", "OtherPrivateServers"] {
        let mut cursor: Option<String> = None;
        for _ in 0..10 {
            let mut url = format!(
                "https://games.roblox.com/v1/private-servers/my-private-servers?privateServersTab={tab}&itemsPerPage=100"
            );
            if let Some(cursor) = cursor.as_deref() {
                url.push_str("&cursor=");
                url.push_str(&encode_query(cursor));
            }
            let listing: MyPrivateListing = match api_get(&url, Some(cookie)) {
                Ok(listing) => listing,
                Err(error) => {
                    last_error = Some(error);
                    break;
                }
            };
            for item in listing.data {
                if !item.active.unwrap_or(true) {
                    continue;
                }
                let mut place_id = item.place_id.unwrap_or(0);
                let mut game_name = item.universe_name.unwrap_or_default().trim().to_owned();
                if place_id == 0
                    && let Some(universe_id) = item.universe_id
                    && let Ok(game) = fetch_game(universe_id)
                {
                    place_id = game.place_id;
                    if game_name.is_empty() {
                        game_name = game.name;
                    }
                }
                if place_id == 0 || place_id == current_place_id {
                    continue;
                }
                if game_name.is_empty() {
                    game_name = format!("Game {place_id}");
                }
                places.entry(place_id).or_insert(game_name);
            }
            cursor = listing.next_page_cursor.filter(|cursor| !cursor.is_empty());
            if cursor.is_none() {
                break;
            }
        }
    }
    if places.is_empty()
        && let Some(error) = last_error
    {
        return Err(error);
    }
    Ok(places.into_iter().collect())
}

fn is_safe_private_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 80
        && code
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn fetch_badges(universe_id: u64) -> Result<Vec<Badge>, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct BadgeListing {
        #[serde(default)]
        data: Vec<BadgeData>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct BadgeData {
        id: u64,
        name: String,
        #[serde(default)]
        display_name: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        display_description: String,
        #[serde(default)]
        statistics: BadgeStatistics,
    }

    #[derive(Deserialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct BadgeStatistics {
        #[serde(default)]
        awarded_count: u64,
        #[serde(default)]
        win_rate_percentage: f64,
    }

    let listing: BadgeListing = api_get(
        &format!(
            "https://badges.roblox.com/v1/universes/{universe_id}/badges?limit=100&sortOrder=Asc"
        ),
        None,
    )?;
    Ok(listing
        .data
        .into_iter()
        .map(|badge| Badge {
            id: badge.id,
            name: if badge.display_name.trim().is_empty() {
                badge.name
            } else {
                badge.display_name
            },
            description: if badge.display_description.trim().is_empty() {
                badge.description
            } else {
                badge.display_description
            },
            rarity: badge.statistics.win_rate_percentage,
            awarded_count: badge.statistics.awarded_count,
            awarded_at: None,
        })
        .collect())
}

fn fetch_awarded_dates(
    user_id: u64,
    badges: &[Badge],
    cookie: &str,
) -> Result<std::collections::HashMap<u64, String>, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct AwardListing {
        #[serde(default)]
        data: Vec<Award>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Award {
        badge_id: u64,
        awarded_date: String,
    }

    if badges.is_empty() {
        return Ok(Default::default());
    }
    let ids = badges
        .iter()
        .take(100)
        .map(|badge| badge.id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let listing: AwardListing = api_get(
        &format!(
            "https://badges.roblox.com/v1/users/{user_id}/badges/awarded-dates?badgeIds={ids}"
        ),
        Some(cookie),
    )?;
    Ok(listing
        .data
        .into_iter()
        .map(|award| (award.badge_id, award.awarded_date))
        .collect())
}

fn fetch_favorites(user_id: u64, cookie: &str) -> Result<Vec<Game>, ApiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct FavoriteListing {
        #[serde(default)]
        data: Vec<FavoriteData>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct FavoriteData {
        id: u64,
        name: String,
        root_place: Option<RootPlace>,
    }

    #[derive(Deserialize)]
    struct RootPlace {
        id: u64,
    }

    let listing: FavoriteListing = api_get(
        &format!("https://games.roblox.com/v2/users/{user_id}/favorite/games?limit=100"),
        Some(cookie),
    )?;
    let favorites: Vec<Game> = listing
        .data
        .into_iter()
        .filter_map(|favorite| {
            favorite_from_listing(
                favorite.id,
                favorite.name,
                favorite.root_place.map(|place| place.id),
            )
        })
        .collect();

    let universe_ids = favorites
        .iter()
        .filter_map(|game| game.universe_id)
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    if universe_ids.is_empty() {
        return Ok(favorites);
    }

    #[derive(Deserialize)]
    struct Details {
        data: Vec<Detail>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Detail {
        id: u64,
        #[serde(default)]
        playing: Option<u64>,
    }

    let Ok(mut details) = api_get::<Details>(
        &format!("https://games.roblox.com/v1/games?universeIds={universe_ids}"),
        None,
    ) else {
        return Ok(favorites);
    };
    let details: std::collections::HashMap<u64, Detail> = details
        .data
        .drain(..)
        .map(|detail| (detail.id, detail))
        .collect();
    Ok(favorites
        .into_iter()
        .map(|mut game| {
            if let Some(detail) = game.universe_id.and_then(|id| details.get(&id)) {
                game.playing = detail.playing;
            }
            game
        })
        .collect())
}

fn favorite_from_listing(id: u64, name: String, root_place_id: Option<u64>) -> Option<Game> {
    if id == 0 {
        return None;
    }
    let place_id = root_place_id.filter(|place_id| *place_id != 0)?;
    Some(Game {
        place_id,
        universe_id: Some(id),
        name,
        playing: None,
    })
}

fn api_get<T: DeserializeOwned>(url: &str, cookie: Option<&str>) -> Result<T, ApiError> {
    let mut request = API_AGENT.get(url);
    if let Some(cookie) = cookie {
        request = request.header("Cookie", format!("{SESSION_COOKIE}={cookie}"));
    }
    match request.call() {
        Ok(mut response) => response
            .body_mut()
            .read_json()
            .map_err(|error| ApiError::network(error.to_string())),
        Err(ureq::Error::StatusCode(status)) => Err(ApiError::status(status)),
        Err(error) => Err(ApiError::network(error.to_string())),
    }
}

fn api_post<T: DeserializeOwned>(
    url: &str,
    body: &serde_json::Value,
    cookie: Option<&str>,
) -> Result<T, ApiError> {
    let mut request = API_AGENT.post(url);
    if let Some(cookie) = cookie {
        request = request.header("Cookie", format!("{SESSION_COOKIE}={cookie}"));
    }
    match request.send_json(body) {
        Ok(mut response) => response
            .body_mut()
            .read_json()
            .map_err(|error| ApiError::network(error.to_string())),
        Err(ureq::Error::StatusCode(status)) => Err(ApiError::status(status)),
        Err(error) => Err(ApiError::network(error.to_string())),
    }
}

fn read_cookie() -> Option<String> {
    let mut candidates = Vec::new();
    for prefix in prefix_directories() {
        let users = prefix.join("root/Users");
        let Ok(entries) = fs::read_dir(users) else {
            continue;
        };
        for user in entries.flatten() {
            let cookies = user.path().join("Library/Cookies");
            let Ok(files) = fs::read_dir(cookies) else {
                continue;
            };
            for file in files.flatten() {
                let name = file.file_name();
                let name = name.to_string_lossy();
                if name.starts_with("com.roblox.")
                    && name.ends_with(".cookies.tsv")
                    && let Ok(metadata) = file.metadata()
                    && metadata.is_file()
                    && metadata.len() <= MAX_COOKIE_BYTES
                {
                    let modified = metadata.modified().ok();
                    candidates.push((modified, file.path()));
                }
            }
        }
    }
    candidates.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    candidates.into_iter().find_map(|(_, path)| {
        fs::read_to_string(path)
            .ok()
            .and_then(|contents| cookie_in(&contents))
    })
}

fn prefix_directories() -> Vec<PathBuf> {
    if let Some(path) = PREFIX_OVERRIDE.lock().ok().and_then(|path| path.clone()) {
        return vec![path];
    }
    let mut prefixes = Vec::new();
    for variable in ["QUADRA_OVERLAY_PREFIX", "QUADRA_PREFIX"] {
        if let Some(path) = std::env::var_os(variable) {
            let path = PathBuf::from(path);
            if path.is_dir() {
                prefixes.push(path);
            }
        }
    }
    for data in data_roots() {
        prefixes.push(data.join("prefix"));
    }
    deduplicate(prefixes)
}

fn data_roots() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let mut roots = Vec::new();
    if let Some(path) = std::env::var_os("QUADRA_OVERLAY_DATA_DIR") {
        roots.push(PathBuf::from(path));
    }
    if let Some(data) = dirs::data_dir() {
        roots.push(data.join("quadra"));
    }
    roots.push(home.join(".local/share/quadra"));
    roots.push(home.join(".var/app/org.quadrahq.Quadra/data/quadra"));
    deduplicate(roots)
}

fn config_roots() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let mut roots = Vec::new();
    if let Some(config) = dirs::config_dir() {
        roots.push(config.join("quadra"));
    }
    roots.push(home.join(".config/quadra"));
    roots.push(home.join(".var/app/org.quadrahq.Quadra/config/quadra"));
    deduplicate(roots)
}

fn deduplicate(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut unique = Vec::new();
    for path in paths {
        if !unique.contains(&path) {
            unique.push(path);
        }
    }
    unique
}

fn cookie_in(contents: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let mut fields = line.split('\t');
        let name = fields.next()?.trim();
        let value = fields.next()?.trim();
        if name
            .trim_start_matches('.')
            .eq_ignore_ascii_case(COOKIE_NAME)
            && valid_cookie_value(value)
        {
            Some(value.to_owned())
        } else {
            None
        }
    })
}

fn valid_cookie_value(value: &str) -> bool {
    (16..=8192).contains(&value.len())
        && value.bytes().all(|byte| byte.is_ascii_graphic())
        && !value.contains(';')
}

fn read_history() -> Result<Vec<HistoryGame>, String> {
    for root in config_roots() {
        let path = root.join("server-history.json");
        let contents = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "Couldn't read Quadra's server history at {}: {error}",
                    path.display()
                ));
            }
        };
        return history_from(&contents).map_err(|error| {
            format!(
                "Couldn't read Quadra's server history at {}: {error}",
                path.display()
            )
        });
    }
    Ok(Vec::new())
}

#[derive(Deserialize)]
struct HistoryFile(Vec<HistoryEntry>);

#[derive(Deserialize)]
struct HistoryEntry {
    place_id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    servers: Vec<HistoryServer>,
}

#[derive(Deserialize)]
struct HistoryServer {
    #[serde(default)]
    job_id: Option<String>,
    #[serde(default)]
    joined_at: i64,
}

fn history_from(contents: &str) -> Result<Vec<HistoryGame>, String> {
    let history: HistoryFile = serde_json::from_str(contents).map_err(|error| error.to_string())?;
    let mut games: Vec<HistoryGame> = history
        .0
        .into_iter()
        .map(|game| {
            let latest_server = game.servers.iter().max_by_key(|server| server.joined_at);
            let last_played_at = latest_server
                .map(|server| server.joined_at)
                .unwrap_or_default();
            HistoryGame {
                place_id: game.place_id,
                name: if game.name.trim().is_empty() {
                    format!("Place {}", game.place_id)
                } else {
                    game.name
                },
                last_played_at,
                server_count: game.servers.len(),
                last_job_id: latest_server
                    .and_then(|server| server.job_id.clone())
                    .filter(|job_id| !job_id.trim().is_empty()),
            }
        })
        .collect();
    games.sort_by_key(|game| std::cmp::Reverse(game.last_played_at));
    Ok(games)
}

fn detect_session(history: Option<&[HistoryGame]>) -> Option<Session> {
    session_from_join(latest_log_session(), history)
}

fn session_from_join(join: Option<Session>, history: Option<&[HistoryGame]>) -> Option<Session> {
    let mut session = join?;
    if let Some(history) = history {
        fill_from_history(&mut session, history);
    }
    Some(session)
}

fn fill_from_history(session: &mut Session, history: &[HistoryGame]) {
    if session.started_at.is_some() {
        return;
    }
    if let Some(game) = history
        .iter()
        .find(|game| game.place_id == session.place_id)
    {
        session.started_at = (game.last_played_at > 0).then_some(game.last_played_at);
    }
}

fn latest_log_session() -> Option<Session> {
    let running = roblox_running();
    for root in data_roots() {
        let path = root.join("logs/roblox.log");
        let age = fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok());
        if !age.is_some_and(|age| session_log_is_current(age, running)) {
            continue;
        }
        let Ok(text) = read_log_tail(&path) else {
            continue;
        };
        if let Some(session) = session_in_log(&text) {
            return Some(session);
        }
    }
    None
}

fn session_log_is_current(age: Duration, running: bool) -> bool {
    age < SESSION_LOG_FRESH || (running && age < SESSION_LOG_RETENTION)
}

fn roblox_running() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(processes) = fs::read_dir("/proc") else {
            return false;
        };
        processes.flatten().any(|process| {
            let command = fs::read(process.path().join("cmdline")).unwrap_or_default();
            command.split(|byte| *byte == 0).any(|argument| {
                let executable = argument
                    .rsplit(|byte| *byte == b'/' || *byte == b'\\')
                    .next()
                    .unwrap_or_default();
                matches!(
                    String::from_utf8_lossy(executable)
                        .to_ascii_lowercase()
                        .as_str(),
                    "robloxplayerbeta" | "robloxplayerbeta.exe"
                )
            })
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn session_in_log(text: &str) -> Option<Session> {
    let mut session = None;
    for line in text.lines() {
        if let Some(join) = join_in(line) {
            session = Some(join);
        } else if is_leave(line) {
            session = None;
        }
    }
    session
}

fn read_log_tail(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let start = length.saturating_sub(LOG_TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if start == 0 {
        Ok(text)
    } else {
        Ok(text
            .split_once('\n')
            .map(|(_, rest)| rest.to_owned())
            .unwrap_or_default())
    }
}

fn join_in(line: &str) -> Option<Session> {
    let (_, rest) = line.split_once("! Joining game '")?;
    let (job_id, rest) = rest.split_once("' place ")?;
    let mut words = rest.split_whitespace();
    let place_id = words.next()?.parse().ok()?;
    Some(Session {
        place_id,
        job_id: (!job_id.is_empty()).then(|| job_id.to_owned()),
        started_at: timestamp_in(line),
    })
}

fn is_leave(line: &str) -> bool {
    line.contains("[FLog::Network] Time to disconnect replication data:")
        || line.contains("[FLog::SingleSurfaceApp] leaveUGCGame")
}

fn timestamp_in(line: &str) -> Option<i64> {
    let bytes = line.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let year: i64 = line.get(0..4)?.parse().ok()?;
    let month: i64 = line.get(5..7)?.parse().ok()?;
    let day: i64 = line.get(8..10)?.parse().ok()?;
    let hour: i64 = line.get(11..13)?.parse().ok()?;
    let minute: i64 = line.get(14..16)?.parse().ok()?;
    let second: i64 = line.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month as u32, day as u32);
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month = month as i64;
    let day = day as i64;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

pub fn seconds_since_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_roblox_security_cookie_from_a_tsv_store() {
        let contents = "GuestData\t1\troblox.com\t/\t0\t1\n\
                        .ROBLOSECURITY\t_|WARNING:-DO-NOT-SHARE-THIS.|_ABC123\troblox.com\t/\t1\t2\n";
        assert_eq!(
            cookie_in(contents).as_deref(),
            Some("_|WARNING:-DO-NOT-SHARE-THIS.|_ABC123")
        );
    }

    #[test]
    fn ignores_short_or_malformed_cookie_values() {
        assert_eq!(
            cookie_in(".ROBLOSECURITY\tshort\troblox.com\t/\t1\t2\n"),
            None
        );
        assert_eq!(
            cookie_in(".ROBLOSECURITY\tvalid_value_with_a_semicolon;evil\troblox.com\n"),
            None
        );
    }

    #[test]
    fn reads_a_join_and_clears_it_on_leave() {
        let join = "2026-11-28T12:30:39.433Z,0.1,1,6,Info [FLog::Output] ! Joining game 'abc-1' place 9391468976 at 10.0.0.1";
        let leave = "2026-11-28T12:40:39.433Z,0.1,1,6,Info [FLog::SingleSurfaceApp] leaveUGCGame: (stage:LuaApp) blocking=0.";
        assert_eq!(join_in(join).unwrap().place_id, 9391468976);
        assert_eq!(join_in(join).unwrap().job_id.as_deref(), Some("abc-1"));
        assert_eq!(
            join_in(join).unwrap().started_at,
            timestamp_in("2026-11-28T12:30:39.000Z")
        );
        assert!(is_leave(leave));
    }

    #[test]
    fn a_log_session_starts_on_a_join_and_ends_on_leave() {
        let join = "2026-11-28T12:30:39.433Z,0.1,1,6,Info [FLog::Output] ! Joining game 'abc-1' place 9391468976 at 10.0.0.1";
        let leave = "2026-11-28T12:40:39.433Z,0.1,1,6,Info [FLog::SingleSurfaceApp] leaveUGCGame: (stage:LuaApp) blocking=0.";

        assert_eq!(session_in_log(join).unwrap().place_id, 9391468976);
        assert!(session_in_log(&format!("{join}\n{leave}")).is_none());
        assert!(session_in_log(&format!("{leave}\n{join}")).is_some());
        assert!(session_in_log(leave).is_none());
    }

    #[test]
    fn history_alone_is_not_a_live_session() {
        let history = [HistoryGame {
            place_id: 9391468976,
            name: "Last played game".to_owned(),
            last_played_at: 1_700_000_000,
            server_count: 3,
            last_job_id: None,
        }];

        assert!(session_from_join(None, Some(&history)).is_none());

        let join = session_in_log(
            "2026-11-28T12:30:39.433Z,0.1,1,6,Info [FLog::Output] ! Joining game 'abc-1' place 42 at 10.0.0.1",
        )
        .unwrap();
        assert_eq!(
            session_from_join(Some(join), Some(&history))
                .unwrap()
                .place_id,
            42
        );
    }

    #[test]
    fn an_idle_log_keeps_its_session_while_roblox_runs() {
        assert!(session_log_is_current(Duration::from_secs(30), false));
        assert!(session_log_is_current(Duration::from_secs(5 * 60), true));
        assert!(!session_log_is_current(Duration::from_secs(5 * 60), false));
        assert!(!session_log_is_current(
            SESSION_LOG_RETENTION + Duration::from_secs(1),
            true
        ));
    }

    #[test]
    fn known_leave_events_clear_a_log_session() {
        let join = "2026-11-28T12:30:39.433Z,0.1,1,6,Info [FLog::Output] ! Joining game 'abc-1' place 9391468976 at 10.0.0.1";
        for leave in [
            "2026-11-28T12:40:39.433Z,0.1,1,6,Info [FLog::SingleSurfaceApp] leaveUGCGame: (stage:LuaApp) blocking=0.",
            "2026-11-28T12:40:39.433Z,0.1,1,6,Info [FLog::SingleSurfaceApp] leaveUGCGameInternal",
            "2026-11-28T12:40:39.433Z,0.1,1,6,Info [FLog::Network] Time to disconnect replication data: 0.1",
        ] {
            assert!(
                session_in_log(&format!("{join}\n{leave}")).is_none(),
                "{leave}"
            );
        }
        assert!(session_in_log(&format!("{join}\nunrelated log line")).is_some());
    }

    #[test]
    fn signed_out_favorites_keep_history_without_a_request() {
        let history = vec![Game {
            place_id: 99,
            universe_id: None,
            name: "History game".to_owned(),
            playing: None,
        }];

        let (loaded, error) = games_of(Some(history), None, &Auth::SignedOut);
        let Load::Ready(games) = loaded else {
            panic!("history should load without favorites");
        };
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].place_id, 99);
        assert_eq!(
            error.as_deref(),
            Some("Sign in through Quadra to see your favorite games.")
        );
    }

    #[test]
    fn unavailable_favorites_are_filtered_out() {
        assert!(favorite_from_listing(0, "No universe".to_owned(), Some(1)).is_none());
        assert!(favorite_from_listing(7, "No place".to_owned(), None).is_none());
        assert!(favorite_from_listing(7, "Zero place".to_owned(), Some(0)).is_none());

        let game = favorite_from_listing(7, "Available".to_owned(), Some(42))
            .expect("a favorite with valid ids should be kept");
        assert_eq!(game.place_id, 42);
        assert_eq!(game.universe_id, Some(7));
    }

    #[test]
    fn reads_history_and_sorts_by_last_played() {
        let contents = r#"[{"place_id":1,"name":"First","servers":[{"job_id":"a","joined_at":100}]},{"place_id":2,"name":"","servers":[{"job_id":"b","joined_at":300},{"job_id":"c","joined_at":200}]}]"#;
        let history = history_from(contents).unwrap();
        assert_eq!(history[0].place_id, 2);
        assert_eq!(history[0].name, "Place 2");
        assert_eq!(history[0].server_count, 2);
        assert_eq!(history[0].last_job_id.as_deref(), Some("b"));
        assert_eq!(history[1].last_played_at, 100);
    }

    #[test]
    fn artwork_cache_reuses_entries_and_expires_them() {
        let mut cache = ArtworkCache::default();
        cache.insert("https://example.invalid/image".to_owned(), vec![1, 2, 3]);
        assert_eq!(
            cache
                .get("https://example.invalid/image")
                .map(|bytes| bytes.to_vec()),
            Some(vec![1, 2, 3])
        );
        assert_eq!(cache.bytes, 3);

        if let Some(entry) = cache.entries.get_mut("https://example.invalid/image") {
            entry.fetched = Instant::now()
                .checked_sub(ARTWORK_CACHE_TTL + Duration::from_secs(1))
                .unwrap();
        }
        assert!(cache.get("https://example.invalid/image").is_none());
        assert_eq!(cache.bytes, 0);
    }

    #[test]
    fn search_queries_are_url_encoded() {
        assert_eq!(encode_query("natural disaster 2"), "natural+disaster+2");
        assert_eq!(encode_query("café"), "caf%C3%A9");
        assert_eq!(encode_query("a&b"), "a%26b");
    }

    #[test]
    fn presence_types_accept_strings_and_numbers() {
        assert_eq!(presence_name(&serde_json::json!("InGame")), "InGame");
        assert_eq!(presence_name(&serde_json::json!(2)), "InGame");
        assert_eq!(presence_name(&serde_json::json!(1)), "Online");
        assert_eq!(presence_name(&serde_json::json!(null)), "Offline");
    }

    #[test]
    fn private_access_codes_are_restricted_to_safe_characters() {
        assert!(is_safe_private_code("abc-123_DEF"));
        assert!(!is_safe_private_code(""));
        assert!(!is_safe_private_code("abc&code=leak"));
        assert!(!is_safe_private_code("abc code"));
    }

    #[test]
    fn private_server_debug_output_redacts_access_codes() {
        let server = PrivateServer {
            place_id: 42,
            game_name: "Test game".to_owned(),
            name: "Test server".to_owned(),
            playing: 1,
            max_players: 10,
            ping: 20,
            access_code: Some("secret-code".to_owned()),
        };
        let debug = format!("{server:?}");
        assert!(!debug.contains("secret-code"));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn full_servers_are_not_joinable() {
        assert!(is_joinable_server(0, 10));
        assert!(is_joinable_server(9, 10));
        assert!(!is_joinable_server(10, 10));
        assert!(!is_joinable_server(11, 10));
        assert!(is_joinable_server(3, 0));
    }

    #[test]
    fn server_url_encodes_the_cursor_and_keeps_only_joinable_servers() {
        let url = server_url(42, ServerOrder::Desc, Some("abc+/="));
        assert_eq!(
            url,
            "https://games.roblox.com/v1/games/42/servers/Public?sortOrder=Desc&limit=100&excludeFullGames=true&cursor=abc%2B%2F%3D"
        );
        assert!(!server_url(42, ServerOrder::Asc, None).contains("cursor="));
        assert_eq!(ServerOrder::for_most_players(true), ServerOrder::Desc);
        assert_eq!(ServerOrder::for_most_players(false), ServerOrder::Asc);
    }

    #[test]
    fn server_listings_read_the_next_cursor_and_filter_full_servers() {
        let listing: ServerListing = serde_json::from_value(serde_json::json!({
            "nextPageCursor": "next-cursor",
            "data": [
                {"id": "open", "playing": 3, "maxPlayers": 10, "ping": 20, "fps": 60.0},
                {"id": "full", "playing": 10, "maxPlayers": 10, "ping": 20, "fps": 60.0}
            ]
        }))
        .unwrap();
        let (servers, next) = server_entries(listing);
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].id, "open");
        assert_eq!(next.as_deref(), Some("next-cursor"));

        let listing: ServerListing =
            serde_json::from_value(serde_json::json!({"nextPageCursor": "  ", "data": []}))
                .unwrap();
        assert_eq!(server_entries(listing).1, None);
    }

    #[test]
    fn server_pages_report_more_only_while_a_cursor_exists() {
        let mut page = ServerPage::from_servers(Vec::new());
        assert!(!page.has_more(ServerOrder::Asc));
        assert!(!page.has_more(ServerOrder::Desc));

        page.asc = ServerCursor {
            next: Some("asc-next".to_owned()),
            done: false,
        };
        page.desc = ServerCursor {
            next: Some("desc-next".to_owned()),
            done: true,
        };
        assert!(page.has_more(ServerOrder::Asc));
        assert!(!page.has_more(ServerOrder::Desc));
    }

    #[test]
    fn selected_prefix_is_the_only_cookie_source() {
        let root = std::env::temp_dir().join(format!("quadra-prefix-test-{}", std::process::id()));
        let selected = root.join("selected");
        let _ = fs::remove_dir_all(&root);
        let cookies = selected.join("root/Users/user/Library/Cookies");
        fs::create_dir_all(&cookies).unwrap();
        let cookie_value = "selected-cookie-value";
        fs::write(
            cookies.join("com.roblox.player.cookies.tsv"),
            format!(".ROBLOSECURITY\t{cookie_value}\troblox.com\t/\t1\t2\n"),
        )
        .unwrap();

        set_prefix(Some(selected.clone()));
        let prefixes = prefix_directories();
        let cookie = read_cookie();
        set_prefix(None);

        assert_eq!(prefixes, vec![selected]);
        assert_eq!(cookie.as_deref(), Some(cookie_value));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn refresh_removes_old_first_page_servers_and_updates_the_cursor() {
        let mut cache = ServerCache {
            place_id: 42,
            initialized: true,
            ..ServerCache::default()
        };
        let server = |id: &str, playing: u32| Server {
            id: id.to_owned(),
            playing,
            max_players: 10,
            ping: 20,
            fps: 60.0,
        };
        cache
            .servers
            .insert("closed".to_owned(), server("closed", 2));
        cache.servers.insert("open".to_owned(), server("open", 1));
        cache.servers.insert("later".to_owned(), server("later", 4));
        cache.asc = ServerOrderState {
            next_cursor: Some("old-asc".to_owned()),
            started: true,
            done: false,
            pages: 3,
            first_page: vec!["closed".to_owned(), "open".to_owned()],
        };
        cache.desc = ServerOrderState {
            next_cursor: Some("old-desc".to_owned()),
            started: true,
            done: false,
            pages: 3,
            first_page: Vec::new(),
        };

        apply_refreshed_listings(
            &mut cache,
            vec![
                (
                    ServerOrder::Asc,
                    vec![server("open", 5)],
                    Some("new-asc".to_owned()),
                ),
                (ServerOrder::Desc, Vec::new(), None),
            ],
        );

        assert!(!cache.servers.contains_key("closed"));
        assert!(cache.servers.contains_key("later"));
        assert_eq!(cache.servers["open"].playing, 5);
        let page = cache.page();
        assert!(page.has_more(ServerOrder::Asc));
        assert_eq!(page.asc.next.as_deref(), Some("new-asc"));
        assert!(!page.has_more(ServerOrder::Desc));
        assert!(page.desc.done);
        assert_eq!(cache.asc.pages, 1);
    }

    #[test]
    fn server_request_limiter_allows_three_requests_per_minute() {
        let now = Instant::now();
        let mut times = VecDeque::new();
        assert!(server_request_wait(&mut times, now).is_none());
        assert!(server_request_wait(&mut times, now).is_none());
        assert!(server_request_wait(&mut times, now).is_none());
        assert_eq!(
            server_request_wait(&mut times, now),
            Some(Duration::from_secs(60))
        );
        assert!(server_request_wait(&mut times, now + Duration::from_secs(60)).is_none());
    }
}
