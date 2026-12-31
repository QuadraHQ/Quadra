use super::rosemary_tuning::{HIGHEST_FRAME_RATE, adopt, as_the_game_gets_them};
use crate::state::{
    AppState, CLOUD_DETAILS, EFFECT_STRENGTHS, EditedNumber, LATE_WARP_AHEADS, LIGHT_BOUNCES,
    Loadout, Loadouts, MOUSE_SMOOTHINGS, RAY_LIGHTS, REDRAWN_EVERY, RENDER_SCALES, WORLD_SCALES,
};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use toml::Value;

const EFFECTS: [&str; 6] = [
    "smooth_edges",
    "corner_shadows",
    "lamp_shadows",
    "sun_shadows",
    "shine",
    "lamp_glow",
];
const OTHER_PROPERTIES: [&str; 31] = [
    "render_scale",
    "upscaler",
    "smooth_motion",
    "renderer",
    "presentation_mode",
    "display_sync",
    "fast_color_blending",
    "opengl_swap_interval",
    "refresh_rate",
    "mangohud",
    "late_warp",
    "late_warp_ahead",
    "reflex",
    "reflex_fps",
    "tick_fps",
    "mouse_smooth",
    "tick_on_input",
    "tick_on_server",
    "background_fps",
    "rays",
    "ray_light",
    "light_bounces",
    "frame_generation",
    "auto_quality",
    "world_scale",
    "least_graphics",
    "shadow_every",
    "reflection_every",
    "motion_blur",
    "shadow_sharpness",
    "cloud_detail",
];
const WITHOUT_EXTRAS: &str = "Competitive";
const BUILT_IN: [(&str, [i64; 6]); 3] = [
    (WITHOUT_EXTRAS, [0; 6]),
    ("Balanced", [100, 60, 0, 50, 0, 0]),
    ("Pretty", [100, 100, 100, 100, 60, 100]),
];
const NAME_FOR_UNSAVED: &str = "Mine";
const LONGEST_NAME: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Current {
    pub name: String,
    pub is_changed: bool,
}

pub fn all(state: &AppState) -> Vec<Loadout> {
    let built_in = BUILT_IN.iter().map(|(name, strengths)| Loadout {
        name: (*name).to_owned(),
        values: EFFECTS
            .iter()
            .zip(strengths)
            .map(|(property, strength)| ((*property).to_owned(), Value::Integer(*strength)))
            .chain((*name == WITHOUT_EXTRAS).then(|| ("rays".to_owned(), "off".into())))
            .collect(),
    });
    built_in.chain(state.loadouts().0).collect()
}

fn named(state: &AppState, name: &str) -> Option<Loadout> {
    all(state).into_iter().find(|loadout| loadout.name == name)
}

pub fn what_it_does(name: &str) -> Option<&'static str> {
    match name {
        "Competitive" => Some("All extras off, for the most FPS"),
        "Balanced" => Some("Smooth edges and soft shadows"),
        "Pretty" => Some("Every graphics extra"),
        _ => None,
    }
}

pub fn is_built_in(name: &str) -> bool {
    BUILT_IN.iter().any(|(built_in, _)| *built_in == name)
}

pub fn current(state: &AppState) -> Option<Current> {
    let state = &as_the_game_gets_them(state);
    let chosen = named(state, &state.loadout()).map(|loadout| Current {
        is_changed: !is_in_effect(state, &loadout),
        name: loadout.name,
    });
    chosen.or_else(|| {
        all(state)
            .into_iter()
            .find(|loadout| is_in_effect(state, loadout))
            .map(|loadout| Current {
                name: loadout.name,
                is_changed: false,
            })
    })
}

pub fn of_shown_game(state: &AppState) -> Option<String> {
    let universe_id = state.shown_game()?.universe_id?;
    let name = state.game_loadouts().of(universe_id)?.to_owned();
    named(state, &name).map(|loadout| loadout.name)
}

pub fn set_for_shown_game(state: &AppState, name: Option<&str>) {
    if let Some(universe_id) = state.shown_game().and_then(|game| game.universe_id) {
        state.set_game_loadouts(state.game_loadouts().with(universe_id, name));
    }
}

pub fn choose_on_play(state: &AppState, name: &str) {
    if of_shown_game(state).is_some() {
        set_for_shown_game(state, Some(name));
    } else {
        apply(state, name);
    }
}

pub fn apply(state: &AppState, name: &str) {
    let Some(loadout) = named(state, name) else {
        return;
    };
    state.set_edited_number(EditedNumber::None);
    if state.loadout() != name {
        keep_what_would_be_lost(state, &loadout);
    }
    write_values(state, &loadout);
    state.set_loadout(name);
}

pub fn save(state: &AppState, name: &str) {
    store(state, name, present_values(&as_the_game_gets_them(state)));
}

fn store(state: &AppState, name: &str, values: BTreeMap<String, Value>) {
    let saved = Loadout {
        name: name.to_owned(),
        values,
    };
    let mut loadouts = state.loadouts();
    match loadouts.0.iter_mut().find(|loadout| loadout.name == name) {
        Some(existing) => *existing = saved,
        None => loadouts.0.push(saved),
    }
    state.set_loadouts(loadouts);
    state.set_loadout(name);
}

pub fn save_as_new(state: &AppState, name: &str) -> Result<(), &'static str> {
    save(state, new_name(state, name)?);
    Ok(())
}

pub fn rename(state: &AppState, old: &str, new: &str) -> Result<(), &'static str> {
    let new = if new.trim().eq_ignore_ascii_case(old) {
        new.trim()
    } else {
        new_name(state, new)?
    };
    let mut loadouts = state.loadouts();
    for loadout in loadouts.0.iter_mut().filter(|loadout| loadout.name == old) {
        new.clone_into(&mut loadout.name);
    }
    state.set_loadouts(loadouts);
    state.set_game_loadouts(state.game_loadouts().renamed(old, new));
    if state.loadout() == old {
        state.set_loadout(new);
    }
    Ok(())
}

pub fn remove(state: &AppState, name: &str) {
    let mut loadouts = state.loadouts().0;
    loadouts.retain(|loadout| loadout.name != name);
    state.set_loadouts(Loadouts(loadouts));
    state.set_game_loadouts(state.game_loadouts().without(name));
    if state.loadout() == name {
        state.set_loadout("");
    }
}

pub fn settings_for_start(state: &AppState, universe_id: Option<u64>) -> AppState {
    let settings = state.detached_copy();
    let loadout =
        universe_id.and_then(|universe_id| named(state, state.game_loadouts().of(universe_id)?));
    if let Some(loadout) = loadout {
        write_values(&settings, &loadout);
    }
    settings
}

pub fn variables_that_block(state: &AppState, name: &str) -> Vec<String> {
    let Some(loadout) = named(state, name) else {
        return Vec::new();
    };
    state
        .environment_variables()
        .enabled()
        .filter(|variable| {
            let settings = state.detached_copy();
            write_values(&settings, &loadout);
            adopt(&settings, &variable.name, &variable.value) && !is_in_effect(&settings, &loadout)
        })
        .map(|variable| variable.name.clone())
        .collect()
}

fn new_name<'a>(state: &AppState, name: &'a str) -> Result<&'a str, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type a name first");
    }
    if name.chars().count() > LONGEST_NAME {
        return Err("That name is too long");
    }
    let is_taken = all(state)
        .iter()
        .any(|loadout| loadout.name.eq_ignore_ascii_case(name));
    if is_taken {
        return Err("Another loadout has that name");
    }
    Ok(name)
}

fn keep_what_would_be_lost(state: &AppState, next: &Loadout) {
    let replaced: Vec<&String> = usable_values(state, next)
        .filter(|(property, value)| state.saved_value(property).as_ref() != Some(value))
        .map(|(property, _)| property)
        .collect();
    let is_kept_already = replaced.is_empty()
        || all(state).iter().any(|loadout| {
            is_in_effect(state, loadout)
                && replaced
                    .iter()
                    .all(|property| loadout.values.contains_key(*property))
        });
    if is_kept_already {
        return;
    }
    let taken = all(state);
    let name = (1..)
        .map(|number| match number {
            1 => NAME_FOR_UNSAVED.to_owned(),
            number => format!("{NAME_FOR_UNSAVED} {number}"),
        })
        .find(|name| taken.iter().all(|loadout| loadout.name != *name))
        .unwrap_or_default();
    store(state, &name, present_values(state));
}

fn present_values(state: &AppState) -> BTreeMap<String, Value> {
    EFFECTS
        .iter()
        .chain(&OTHER_PROPERTIES)
        .filter_map(|property| Some(((*property).to_owned(), state.saved_value(property)?)))
        .collect()
}

fn is_in_effect(state: &AppState, loadout: &Loadout) -> bool {
    let mut values = usable_values(state, loadout).peekable();
    values.peek().is_some()
        && values.all(|(property, value)| state.saved_value(property).as_ref() == Some(value))
}

fn write_values(state: &AppState, loadout: &Loadout) {
    for (property, value) in usable_values(state, loadout) {
        if state.saved_value(property).as_ref() != Some(value) {
            state.set_saved_value(property, value.clone());
        }
    }
}

fn usable_values<'a>(
    state: &AppState,
    loadout: &'a Loadout,
) -> impl Iterator<Item = (&'a String, &'a Value)> {
    let settings = state.detached_copy();
    loadout.values.iter().filter(move |(property, value)| {
        let property = property.as_str();
        let belongs_to_loadouts =
            EFFECTS.contains(&property) || OTHER_PROPERTIES.contains(&property);
        belongs_to_loadouts
            && is_in_range(property, value)
            && settings.set_saved_value(property, (*value).clone())
    })
}

fn is_in_range(property: &str, value: &Value) -> bool {
    range_of(property).is_none_or(|range| {
        value
            .as_integer()
            .and_then(|number| u32::try_from(number).ok())
            .is_some_and(|number| range.contains(&number))
    })
}

fn range_of(property: &str) -> Option<RangeInclusive<u32>> {
    match property {
        "render_scale" => Some(RENDER_SCALES),
        "late_warp_ahead" => Some(LATE_WARP_AHEADS),
        "mouse_smooth" => Some(MOUSE_SMOOTHINGS),
        "ray_light" => Some(RAY_LIGHTS),
        "light_bounces" => Some(LIGHT_BOUNCES),
        "world_scale" => Some(WORLD_SCALES),
        "shadow_every" | "reflection_every" => Some(REDRAWN_EVERY),
        "cloud_detail" => Some(CLOUD_DETAILS),
        "motion_blur" | "shadow_sharpness" => Some(EFFECT_STRENGTHS),
        "reflex_fps" | "tick_fps" | "background_fps" | "auto_quality" => {
            Some(0..=HIGHEST_FRAME_RATE)
        }
        effect if EFFECTS.contains(&effect) => Some(EFFECT_STRENGTHS),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::rosemary_tuning::{self, move_variables_into_settings};
    use crate::state::{
        EnvironmentVariable, EnvironmentVariables, JoinedServer, Rays, Reflex, ServerHistory,
    };

    const PLACE: u64 = 5;
    const UNIVERSE: u64 = 50;

    fn tuned_state() -> AppState {
        let state = AppState::default();
        state.set_render_scale(80u32);
        state.set_shine(30u32);
        state.set_reflex(Reflex::Boost);
        state.set_lock_spins(10_000u32);
        state.set_dlss_directory("/opt/dlss");
        state
    }

    fn names(state: &AppState) -> Vec<String> {
        all(state).into_iter().map(|loadout| loadout.name).collect()
    }

    fn sent(settings: &AppState, variable: &str) -> Option<String> {
        rosemary_tuning::environment(settings)
            .into_iter()
            .find(|(name, _)| *name == variable)
            .map(|(_, value)| value)
    }

    #[test]
    fn settings_that_match_no_loadout_are_kept_as_mine() {
        let state = tuned_state();
        assert_eq!(current(&state), None);
        let before = present_values(&state);

        apply(&state, "Pretty");
        assert_eq!(state.shine(), 60);
        assert_eq!(state.lamp_glow(), 100);
        assert_eq!(state.render_scale(), 80);
        assert_eq!(names(&state).last().map(String::as_str), Some("Mine"));

        apply(&state, "Mine");
        assert_eq!(present_values(&state), before);
        assert_eq!(names(&state).len(), BUILT_IN.len() + 1);
    }

    #[test]
    fn settings_a_built_in_loadout_does_not_know_are_not_lost_either() {
        let state = tuned_state();
        apply(&state, "Pretty");
        state.set_render_scale(50u32);
        apply(&state, "Mine");
        assert_eq!(state.render_scale(), 80);
        apply(&state, "Mine 2");
        assert_eq!(state.render_scale(), 50);
        assert_eq!(state.shine(), 60);
    }

    #[test]
    fn competitive_turns_rays_off_and_other_loadouts_keep_them() {
        let state = tuned_state();
        state.set_rays(Rays::Paths);
        apply(&state, "Pretty");
        assert_eq!(state.rays(), Rays::Paths);
        apply(&state, "Competitive");
        assert_eq!(state.rays(), Rays::Off);
    }

    #[test]
    fn a_changed_loadout_says_so_until_it_is_saved() {
        let state = tuned_state();
        save_as_new(&state, " Evening ").unwrap();
        let shown = |is_changed| {
            Some(Current {
                name: "Evening".to_owned(),
                is_changed,
            })
        };
        assert_eq!(current(&state), shown(false));
        state.set_shine(90u32);
        assert_eq!(current(&state), shown(true));
        save(&state, "Evening");
        assert_eq!(current(&state), shown(false));
    }

    #[test]
    fn names_must_be_new() {
        let state = tuned_state();
        save_as_new(&state, "Evening").unwrap();
        for taken in ["", "  ", "pretty", "evening", &"x".repeat(41)] {
            assert!(save_as_new(&state, taken).is_err(), "{taken}");
        }
        assert_eq!(names(&state).len(), BUILT_IN.len() + 1);
    }

    #[test]
    fn what_belongs_to_the_machine_is_never_in_a_loadout() {
        let values = present_values(&tuned_state());
        assert_eq!(values.len(), EFFECTS.len() + OTHER_PROPERTIES.len());
        for property in [
            "dlss_directory",
            "spare_cpus",
            "main_thread_core",
            "lock_spins",
            "huge_pages",
            "hdr_peak",
            "photo_directory",
            "gpu",
        ] {
            assert!(!values.contains_key(property), "{property}");
        }
    }

    #[test]
    fn unknown_and_impossible_values_are_skipped() {
        let state = tuned_state();
        let values = [
            ("shine", Value::Integer(70)),
            ("lamp_glow", Value::Integer(900)),
            ("corner_shadows", Value::Integer(-1)),
            ("sun_shadows", "bright".into()),
            ("removed_setting", true.into()),
            ("dlss_directory", "/elsewhere".into()),
        ];
        state.set_loadouts(Loadouts(vec![Loadout {
            name: "Old".to_owned(),
            values: values
                .into_iter()
                .map(|(property, value)| (property.to_owned(), value))
                .collect(),
        }]));
        apply(&state, "Old");
        assert_eq!(state.shine(), 70);
        assert_eq!(state.lamp_glow(), 0);
        assert_eq!(state.corner_shadows(), 0);
        assert_eq!(state.dlss_directory(), "/opt/dlss");
        assert!(current(&state).is_some_and(|current| !current.is_changed));
    }

    #[test]
    fn a_game_starts_with_its_loadout_and_the_settings_stay() {
        let state = tuned_state();
        let server = JoinedServer {
            job_id: "a".to_owned(),
            address: None,
            location: None,
            joined_at: 1,
        };
        state.set_server_history(
            ServerHistory::default()
                .with_join(PLACE, server)
                .with_universe(PLACE, UNIVERSE),
        );
        state.set_game_loadouts(state.game_loadouts().with(UNIVERSE, Some("Competitive")));
        let before = state.settings_file();

        let started = settings_for_start(&state, Some(UNIVERSE));
        assert_eq!(sent(&started, rosemary_tuning::SHINE), None);
        assert_eq!(
            sent(&started, rosemary_tuning::RENDER_SCALE).as_deref(),
            Some("0.8")
        );
        assert_eq!(state.settings_file(), before);
        for other_start in [None, Some(UNIVERSE + 1)] {
            let started = settings_for_start(&state, other_start);
            assert_eq!(
                sent(&started, rosemary_tuning::SHINE).as_deref(),
                Some("0.3")
            );
        }
    }

    #[test]
    fn games_follow_a_renamed_loadout_and_forget_a_removed_one() {
        let state = tuned_state();
        save_as_new(&state, "Evening").unwrap();
        state.set_game_loadouts(state.game_loadouts().with(UNIVERSE, Some("Evening")));
        rename(&state, "Evening", "Night").unwrap();
        assert_eq!(state.game_loadouts().of(UNIVERSE), Some("Night"));
        assert_eq!(state.loadout(), "Night");
        remove(&state, "Night");
        assert_eq!(state.game_loadouts().of(UNIVERSE), None);
        assert_eq!(state.loadout(), "");
    }

    #[test]
    fn variables_that_block_a_loadout_are_named_and_moving_them_makes_it_count() {
        let state = tuned_state();
        let variable = |name: &str, value: &str| EnvironmentVariable {
            name: name.to_owned(),
            value: value.to_owned(),
            enabled: true,
        };
        state.set_environment_variables(EnvironmentVariables(vec![
            variable(rosemary_tuning::SMOOTH_EDGES, "1"),
            variable(rosemary_tuning::SHINE, "1"),
            variable(rosemary_tuning::LOCK_SPINS, "500"),
            variable("ROSEMARY_CONTROL_SOCKET", "1"),
        ]));
        apply(&state, "Balanced");
        assert_eq!(
            variables_that_block(&state, "Balanced"),
            [rosemary_tuning::SHINE]
        );

        move_variables_into_settings(&state);
        apply(&state, "Balanced");
        assert!(variables_that_block(&state, "Balanced").is_empty());
        assert_eq!(sent(&state, rosemary_tuning::SHINE), None);
        assert_eq!(
            sent(&state, rosemary_tuning::SMOOTH_EDGES).as_deref(),
            Some("1")
        );
    }

    #[test]
    fn loadouts_survive_saving_and_loading() {
        let state = tuned_state();
        save_as_new(&state, "Evening").unwrap();
        state.set_game_loadouts(state.game_loadouts().with(UNIVERSE, Some("Evening")));
        let loaded = AppState::from_settings_file(&state.settings_file());
        assert_eq!(loaded.loadouts(), state.loadouts());
        assert_eq!(loaded.game_loadouts(), state.game_loadouts());
        assert_eq!(current(&loaded), current(&state));
    }

    #[test]
    fn choosing_on_play_changes_only_the_games_own_loadout() {
        let state = AppState::default();
        state.set_server_history(
            crate::state::ServerHistory::default()
                .with_join(
                    1,
                    crate::state::JoinedServer {
                        job_id: String::new(),
                        address: None,
                        location: None,
                        joined_at: 0,
                    },
                )
                .with_universe(1, 10),
        );
        choose_on_play(&state, "Balanced");
        assert_eq!(state.loadout(), "Balanced");
        assert_eq!(of_shown_game(&state), None);

        set_for_shown_game(&state, Some("Pretty"));
        choose_on_play(&state, "Competitive");
        assert_eq!(of_shown_game(&state).as_deref(), Some("Competitive"));
        assert_eq!(state.loadout(), "Balanced");
    }

    #[test]
    fn a_saved_loadout_holds_what_the_page_shows() {
        let state = AppState::default();
        state.set_environment_variables(EnvironmentVariables(vec![EnvironmentVariable {
            name: "ROSEMARY_SHINE".to_owned(),
            value: "1".to_owned(),
            enabled: true,
        }]));
        save_as_new(&state, "Evening").unwrap();
        let saved = current(&state).unwrap();
        assert_eq!((saved.name.as_str(), saved.is_changed), ("Evening", false));
        assert_eq!(state.loadouts().0[0].values["shine"], Value::Integer(100));
        rename(&state, "Evening", "evening").unwrap();
        assert_eq!(state.loadout(), "evening");
    }
}
