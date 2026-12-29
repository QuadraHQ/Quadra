use super::background::run_quietly;
use super::game_details;
use super::paths::game_art_directory;
use super::req_agent::api_agent;
use crate::components::palette::from_picture;
use crate::state::{AppState, Art, GameArt, ShownArt};
use anyhow::{Context, ensure};
use iced::widget::image::Handle;
use image::imageops::{self, FilterType};
use image::{ImageReader, Limits, RgbaImage};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Cursor, ErrorKind};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use ureq::http::Uri;

const MOST_GAMES_WITH_ART: usize = 24;
const RENEWED_AFTER: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const LARGEST_PICTURE_BYTES: u64 = 4 * 1024 * 1024;
const LONGEST_PICTURE_SIDE: u32 = 4096;
const COVER_SIZE: (u32, u32) = (384, 216);
const COLOR_SAMPLE_SIZE: (u32, u32) = (64, 36);
const TEXT_SAMPLE_SIZE: (u32, u32) = (128, 72);
const TRIED_AGAIN_AFTER: Duration = Duration::from_secs(10 * 60);
const PICTURE_HOST: &str = "rbxcdn.com";
const FAILURES_BEFORE_GIVING_UP: u32 = 3;

thread_local! {
    static IS_REFRESHING: Cell<bool> = const { Cell::new(false) };
    static LAST_KEPT: RefCell<Option<Vec<u64>>> = const { RefCell::new(None) };
    static TRIED: RefCell<HashMap<u64, Instant>> = RefCell::default();
}

struct Cached {
    art: Vec<(u64, Art)>,
    missing: VecDeque<u64>,
}

pub fn initialize(state: &AppState) {
    state.follow_properties(
        &["server-history", "get-game-art", "shown-place-id"],
        refresh,
    );
    state.follow_properties(
        &["game-art", "shown-place-id", "server-history"],
        show_picture,
    );
}

fn show_picture(state: &AppState) {
    let shown = state.shown_game().and_then(|game| game.universe_id);
    let Some(universe_id) = shown.filter(|&universe_id| {
        state.game_art().has(universe_id) && state.shown_art().of(universe_id).is_none()
    }) else {
        return;
    };
    let state = state.clone();
    run_quietly(
        move || {
            let picture = decoded(&fs::read(
                game_art_directory().join(universe_id.to_string()),
            )?)?;
            let (width, height) = picture.dimensions();
            Ok(Handle::from_rgba(width, height, picture.into_raw()))
        },
        move |picture| match picture {
            Ok(picture) => state.set_shown_art(ShownArt::new(universe_id, picture)),
            Err(error) => eprintln!("Couldn't show the art of game {universe_id}: {error:#}"),
        },
    );
}

fn refresh(state: &AppState) {
    if !state.get_game_art() {
        TRIED.take();
        if state.game_art().universe_ids().next().is_some() {
            state.set_game_art(GameArt::default());
        }
        forget_pictures(played_games(state));
        return;
    }
    let played = played_games(state);
    TRIED.with_borrow_mut(|tried| tried.retain(|game, _| played.contains(game)));
    let art = state.game_art();
    let has_forgotten_games = art
        .universe_ids()
        .any(|universe_id| !played.contains(&universe_id));
    if has_forgotten_games {
        state.set_game_art(art.only(|universe_id| played.contains(&universe_id)));
    }
    let wanted: Vec<u64> = played
        .iter()
        .copied()
        .take(MOST_GAMES_WITH_ART)
        .filter(|universe_id| !art.has(*universe_id) && !was_tried_lately(*universe_id))
        .collect();
    if IS_REFRESHING.get() {
        return;
    }
    if wanted.is_empty() {
        forget_pictures(played);
        return;
    }

    IS_REFRESHING.set(true);
    let state = state.clone();
    run_quietly(
        move || {
            let directory = game_art_directory();
            remove_all_but(&directory, &played);
            Ok(read_cached(&directory, &wanted, SystemTime::now()))
        },
        move |cached| match cached {
            Ok(cached) => {
                if !cached.art.is_empty() {
                    state.set_game_art(state.game_art().with(cached.art));
                }
                fetch_next(state, cached.missing, 0);
            }
            Err(error) => {
                eprintln!("Couldn't read the saved game art: {error:#}");
                IS_REFRESHING.set(false);
            }
        },
    );
}

fn played_games(state: &AppState) -> Vec<u64> {
    let games = state.server_history().games();
    games.iter().filter_map(|game| game.universe_id).collect()
}

fn was_tried_lately(universe_id: u64) -> bool {
    TRIED.with_borrow(|tried| {
        tried
            .get(&universe_id)
            .is_some_and(|tried| tried.elapsed() < TRIED_AGAIN_AFTER)
    })
}

fn forget_pictures(played: Vec<u64>) {
    let is_unchanged = LAST_KEPT.with_borrow(|kept| kept.as_ref() == Some(&played));
    if is_unchanged {
        return;
    }
    LAST_KEPT.set(Some(played.clone()));
    run_quietly(
        move || {
            remove_all_but(&game_art_directory(), &played);
            Ok(())
        },
        |_| {},
    );
}

fn fetch_next(state: AppState, mut missing: VecDeque<u64>, failures: u32) {
    if failures == FAILURES_BEFORE_GIVING_UP {
        IS_REFRESHING.set(false);
        return;
    }
    let played = played_games(&state);
    missing.retain(|universe_id| played.contains(universe_id));
    let Some(universe_id) = missing.pop_front().filter(|_| state.get_game_art()) else {
        IS_REFRESHING.set(false);
        LAST_KEPT.set(None);
        refresh(&state);
        return;
    };
    TRIED.with_borrow_mut(|tried| tried.insert(universe_id, Instant::now()));
    run_quietly(
        move || fetch(universe_id),
        move |fetched| {
            let failures = match fetched {
                Ok(Some(art)) => {
                    let is_still_wanted = state.get_game_art()
                        && state
                            .server_history()
                            .0
                            .iter()
                            .any(|game| game.universe_id == Some(universe_id));
                    if is_still_wanted {
                        if state.shown_art().of(universe_id).is_some() {
                            state.set_shown_art(ShownArt::default());
                        }
                        state.set_game_art(state.game_art().with([(universe_id, art)]));
                    }
                    0
                }
                Ok(None) => 0,
                Err(error) => {
                    eprintln!("Couldn't get the art of game {universe_id}: {error:#}");
                    failures + 1
                }
            };
            fetch_next(state, missing, failures);
        },
    );
}

fn fetch(universe_id: u64) -> anyhow::Result<Option<Art>> {
    let Some(url) = game_details::thumbnail_url(universe_id)? else {
        return Ok(None);
    };
    ensure!(is_from_roblox(&url), "{url} isn't one of Roblox's pictures");
    let bytes = api_agent()
        .get(&url)
        .config()
        .max_redirects(0)
        .build()
        .call()?
        .body_mut()
        .with_config()
        .limit(LARGEST_PICTURE_BYTES)
        .read_to_vec()
        .with_context(|| format!("Couldn't download {url}"))?;
    let art = art_from(&bytes)?;
    save(&game_art_directory(), universe_id, &bytes)?;
    Ok(Some(art))
}

fn is_from_roblox(url: &str) -> bool {
    url.parse::<Uri>().is_ok_and(|url| {
        url.scheme_str() == Some("https")
            && url.host().is_some_and(|host| {
                host.strip_suffix(PICTURE_HOST)
                    .is_some_and(|subdomain| subdomain.is_empty() || subdomain.ends_with('.'))
            })
    })
}

fn save(directory: &Path, universe_id: u64, bytes: &[u8]) -> anyhow::Result<()> {
    fs::create_dir_all(directory)?;
    let unfinished = directory.join(format!("{universe_id}.partial"));
    fs::write(&unfinished, bytes)?;
    fs::rename(&unfinished, directory.join(universe_id.to_string()))?;
    Ok(())
}

fn read_cached(directory: &Path, wanted: &[u64], now: SystemTime) -> Cached {
    let mut cached = Cached {
        art: Vec::new(),
        missing: VecDeque::new(),
    };
    for &universe_id in wanted {
        let file = directory.join(universe_id.to_string());
        let art = fs::read(&file)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| art_from(&bytes));
        let is_fresh = art.is_ok() && !needs_renewal(&file, now);
        if let Ok(art) = art {
            cached.art.push((universe_id, art));
        }
        if !is_fresh {
            cached.missing.push_back(universe_id);
        }
    }
    cached
}

fn needs_renewal(file: &Path, now: SystemTime) -> bool {
    fs::metadata(file)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|saved_at| {
            now.duration_since(saved_at)
                .is_ok_and(|age| age >= RENEWED_AFTER)
        })
}

fn remove_all_but(directory: &Path, played: &[u64]) {
    let files = match fs::read_dir(directory) {
        Ok(files) => files,
        Err(error) => {
            if error.kind() != ErrorKind::NotFound {
                eprintln!("Couldn't look through {}: {error}", directory.display());
            }
            return;
        }
    };
    for file in files.flatten() {
        let belongs_to_played_game = file
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok())
            .is_some_and(|universe_id| played.contains(&universe_id));
        if !belongs_to_played_game && let Err(error) = fs::remove_file(file.path()) {
            eprintln!("Couldn't remove {}: {error}", file.path().display());
        }
    }
}

fn decoded(bytes: &[u8]) -> anyhow::Result<RgbaImage> {
    ensure!(
        bytes.len() as u64 <= LARGEST_PICTURE_BYTES,
        "The picture is too big"
    );
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(LONGEST_PICTURE_SIDE);
    limits.max_image_height = Some(LONGEST_PICTURE_SIDE);
    reader.limits(limits);
    Ok(reader
        .decode()
        .context("Couldn't read the picture")?
        .into_rgba8())
}

fn art_from(bytes: &[u8]) -> anyhow::Result<Art> {
    let picture = decoded(bytes)?;
    let resized = |(width, height)| imageops::resize(&picture, width, height, FilterType::Triangle);
    let sample = resized(COLOR_SAMPLE_SIZE);
    let (width, height) = COVER_SIZE;
    Ok(Art {
        cover: Handle::from_rgba(width, height, resized(COVER_SIZE).into_raw()),
        dark_colors: from_picture(&sample, true),
        light_colors: from_picture(&sample, false),
        sample: Arc::new(resized(TEXT_SAMPLE_SIZE)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgba};

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        RgbaImage::from_pixel(width, height, Rgba([200, 90, 20, 255]))
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    fn empty_directory(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("quadra-game-art-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        directory
    }

    #[test]
    fn only_roblox_picture_hosts_are_trusted() {
        for url in ["https://tr.rbxcdn.com/180DAY/a.png", "https://rbxcdn.com/a"] {
            assert!(is_from_roblox(url), "{url}");
        }
        for url in [
            "http://tr.rbxcdn.com/a.png",
            "https://evilrbxcdn.com/a.png",
            "https://rbxcdn.com.example.org/a.png",
            "https://tr.rbxcdn.com@example.org/a.png",
            "file:///etc/passwd",
            "",
        ] {
            assert!(!is_from_roblox(url), "{url}");
        }
    }

    #[test]
    fn broken_and_oversized_pictures_are_refused() {
        assert!(art_from(&png(64, 36)).is_ok());
        assert!(art_from(b"not a picture").is_err());
        assert!(art_from(&png(LONGEST_PICTURE_SIDE + 1, 1)).is_err());
        assert!(art_from(&vec![0; LARGEST_PICTURE_BYTES as usize + 1]).is_err());
    }

    #[test]
    fn missing_broken_and_week_old_pictures_are_fetched_again() {
        let directory = empty_directory("cache");
        save(&directory, 1, &png(64, 36)).unwrap();
        save(&directory, 2, b"broken").unwrap();

        let today = read_cached(&directory, &[1, 2, 3], SystemTime::now());
        assert_eq!(today.missing, [2, 3]);
        assert_eq!(today.art.len(), 1);

        let next_week = SystemTime::now() + RENEWED_AFTER;
        let later = read_cached(&directory, &[1], next_week);
        assert_eq!(later.missing, [1]);
        assert_eq!(later.art.len(), 1);
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn pictures_of_forgotten_games_are_removed() {
        let directory = empty_directory("forgotten");
        for universe_id in [1, 2] {
            save(&directory, universe_id, &png(4, 4)).unwrap();
        }
        remove_all_but(&directory, &[2]);
        assert!(!directory.join("1").exists());
        assert!(directory.join("2").exists());
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn nothing_is_fetched_when_game_art_is_off() {
        let state = AppState::default();
        state.set_get_game_art(false);
        state.set_game_art(GameArt::default().with([(1, art_from(&png(64, 36)).unwrap())]));
        refresh(&state);
        assert!(!IS_REFRESHING.get());
        assert!(!state.game_art().has(1));
    }
}
