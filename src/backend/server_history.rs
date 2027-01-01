use super::background::run_quietly;
use super::game_activity::{self, GameEvent};
use super::game_details;
use super::paths;
use super::playing;
use super::regions::PickedServer;
use crate::state::{AppState, Client, JoinedServer, ServerHistory};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::time::{SystemTime, UNIX_EPOCH};

const FAILURES_BEFORE_GIVING_UP: usize = 3;

thread_local! {
    static LOCATIONS_OF_PICKED_SERVERS: RefCell<HashMap<String, String>> = RefCell::default();
}

pub fn initialize(state: &AppState) {
    state.set_server_history(read());
    find_universes(state, HashSet::new(), 0);

    state.connect_log_appended(|state, client, output| {
        let is_roblox = client == Client::Player;
        for event in game_activity::events_in(output) {
            match event {
                GameEvent::Joining {
                    place_id,
                    job_id,
                    server_address,
                } => {
                    if is_roblox {
                        playing::joined_game(state, place_id);
                    }
                    remember_join(state, place_id, job_id, server_address);
                }
                GameEvent::Entering if is_roblox => playing::entering_game(),
                GameEvent::Disconnected if is_roblox => playing::left_game(state),
                GameEvent::ReturnedToApp if is_roblox => playing::returned_to_app(state),
                _ => {}
            }
        }
    });
}

pub fn expect_join_to(picked_server: PickedServer) {
    if let Some(location) = picked_server.location {
        LOCATIONS_OF_PICKED_SERVERS
            .with_borrow_mut(|locations| locations.insert(picked_server.job_id, location));
    }
}

pub fn remember_location(state: &AppState, job_id: &str, location: &str) {
    save(
        state,
        state.server_history().with_location(job_id, location),
    );
}

pub fn forget_all(state: &AppState) {
    save(state, ServerHistory::default());
}

fn remember_join(state: &AppState, place_id: u64, job_id: String, server_address: Option<String>) {
    let location =
        LOCATIONS_OF_PICKED_SERVERS.with_borrow_mut(|locations| locations.remove(&job_id));
    let joined_server = JoinedServer {
        job_id,
        address: server_address,
        location,
        joined_at: seconds_since_epoch(),
    };
    save(
        state,
        state.server_history().with_join(place_id, joined_server),
    );

    if state.server_history().lacks_name_for(place_id) {
        fetch_game_name(state, place_id);
    }
    if state
        .server_history()
        .places_without_universe()
        .contains(&place_id)
    {
        find_universes(state, HashSet::new(), 0);
    }
}

fn find_universes(state: &AppState, failed: HashSet<u64>, times_offline: usize) {
    let next = state
        .server_history()
        .places_without_universe()
        .into_iter()
        .find(|place_id| !failed.contains(place_id));
    let Some(place_id) = next.filter(|_| times_offline < FAILURES_BEFORE_GIVING_UP) else {
        return;
    };
    let state = state.clone();
    run_quietly(
        move || game_details::universe_of(place_id),
        move |found| {
            let mut failed = failed;
            let mut times_offline = times_offline;
            match found {
                Ok(universe_id) => save(
                    &state,
                    state.server_history().with_universe(place_id, universe_id),
                ),
                Err(error) => {
                    eprintln!("Couldn't find which game place {place_id} is in: {error:#}");
                    failed.insert(place_id);
                    times_offline += usize::from(playing::is_offline(&error));
                }
            }
            find_universes(&state, failed, times_offline);
        },
    );
}

fn fetch_game_name(state: &AppState, place_id: u64) {
    let state = state.clone();
    run_quietly(
        move || game_details::fetch(place_id),
        move |details| match details {
            Ok(details) => save(
                &state,
                state
                    .server_history()
                    .with_game_name(place_id, &details.name),
            ),
            Err(error) => eprintln!("Couldn't get the name of place {place_id}: {error:#}"),
        },
    );
}

fn save(state: &AppState, history: ServerHistory) {
    let path = paths::server_history_file();
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .map_err(anyhow::Error::from)
        .and_then(|()| Ok(serde_json::to_string_pretty(&history)?))
        .and_then(|contents| {
            let unfinished_path = path.with_extension("json.partial");
            fs::write(&unfinished_path, contents)?;
            Ok(fs::rename(&unfinished_path, &path)?)
        });
    if let Err(error) = written {
        eprintln!(
            "Couldn't save the server history to {}: {error:#}",
            path.display()
        );
    }

    state.set_server_history(history);
}

fn read() -> ServerHistory {
    let path = paths::server_history_file();
    match fs::read_to_string(&path) {
        Ok(contents) => serde_json::from_str(&contents)
            .map(ServerHistory::without_missing_place_ids)
            .unwrap_or_else(|error| {
                eprintln!(
                    "Ignoring the invalid server history in {}: {error}",
                    path.display()
                );
                ServerHistory::default()
            }),
        Err(error) if error.kind() == ErrorKind::NotFound => ServerHistory::default(),
        Err(error) => {
            eprintln!(
                "Couldn't read the server history from {}: {error}",
                path.display()
            );
            ServerHistory::default()
        }
    }
}

fn seconds_since_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since_epoch| i64::try_from(since_epoch.as_secs()).ok())
        .unwrap_or_default()
}
