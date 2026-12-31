use super::rows::{self, Count, Row};
use crate::backend;
use crate::backend::loadouts;
use crate::backend::rosemary_tuning as tuning;
use crate::pages::settings::rosemary::version_status::{
    appimage_status, install_label, version_status,
};
use crate::state::{
    AppState, CLOUD_DETAILS, EFFECT_STRENGTHS, GameLoadouts, HDR_PEAKS, LATE_WARP_AHEADS,
    LIGHT_BOUNCES, MOUSE_SMOOTHINGS, MainThreadCore, PreferredPackage, QUADRA_RUNNER, RAY_LIGHTS,
    REDRAWN_EVERY, RENDER_SCALES, Rays, Reflex, RosemaryVersion, Upscaler, WORLD_SCALES,
};
use std::path::Path;

pub fn rows(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header("rosemary")];
    let quadra_runner = state.runner() == QUADRA_RUNNER;
    if quadra_runner && !state.rosemary_installed() {
        rows.push(
            Row::action("install rosemary", "not installed", None, |state, _| {
                backend::install_rosemary(state);
            })
            .disabled_when(state.busy()),
        );
    }
    let newer = state.newer_quadra_rosemary();
    if quadra_runner && state.rosemary_installed() && !newer.is_empty() {
        rows.push(
            Row::action(
                "update rosemary",
                format!("{} is available", newer.to_lowercase()),
                None,
                |state, _| {
                    backend::update_quadra_rosemary(state);
                },
            )
            .disabled_when(state.busy() || state.running()),
        );
    }
    rows.push(rows::pick(state, "runner", "runner", "available-runners"));
    rows.push(
        Row::editable(
            "use a runner file",
            "",
            "path to a rosemary executable or appimage",
            "",
            |state, _, text| {
                backend::use_custom_runner(state, Path::new(text.trim()));
                Ok(())
            },
        )
        .hint("picks any rosemary build or appimage on disk as the runner"),
    );

    rows.extend(loadout_rows(state));
    rows.extend(tuning_rows(state));

    rows.push(Row::header("versions"));
    rows.push(
        rows::choice::<PreferredPackage>(state, "package", "rosemary-package")
            .hint(state.rosemary_package().description().to_lowercase()),
    );
    rows.extend(
        state
            .rosemary_versions()
            .0
            .iter()
            .flat_map(|version| version_rows(state, version)),
    );

    let runners = state.available_runners();
    let appimages: Vec<Row> = runners
        .iter()
        .filter_map(|runner| Some(appimage_row(state, runner, backend::appimage_name(runner)?)))
        .collect();
    if !appimages.is_empty() {
        rows.push(Row::header("appimages"));
        rows.extend(appimages);
    }

    rows.push(Row::header("prefixes"));
    rows.extend(
        state
            .available_prefixes()
            .iter()
            .map(|name| prefix_row(state, name)),
    );
    rows.push(prefix_status(state));
    rows.push(create_prefix(state));
    rows
}

fn loadout_rows(state: &AppState) -> Vec<Row> {
    let current = loadouts::current(state);
    let shown = current.as_ref().map_or_else(
        || "none".to_owned(),
        |current| {
            let changed = if current.is_changed { ", changed" } else { "" };
            format!("{}{changed}", current.name).to_lowercase()
        },
    );
    let blocking = current.as_ref().map_or_else(Vec::new, |current| {
        loadouts::variables_that_block(state, &current.name)
    });
    let hint = if blocking.is_empty() {
        let games = state.game_loadouts();
        if games == GameLoadouts::default() {
            "graphics and speed settings together, starts with your next game".to_owned()
        } else {
            "graphics and speed settings together, some games use their own".to_owned()
        }
    } else {
        format!(
            "environment variables override part of it: {}",
            blocking.join(", ").to_lowercase()
        )
    };
    let names: Vec<String> = loadouts::all(state)
        .into_iter()
        .map(|loadout| loadout.name)
        .collect();
    let position = current
        .as_ref()
        .and_then(|current| names.iter().position(|name| *name == current.name));

    let mut rows = vec![
        Row::header("loadouts"),
        Row::adjustable("loadout", shown, move |state, direction| {
            let next = rows::cycled_index(names.len(), position, direction);
            loadouts::apply(state, &names[next]);
        })
        .hint(hint),
        Row::editable(
            "save as a loadout",
            "",
            "a name for your present graphics and speed settings",
            "",
            |state, _, text| {
                loadouts::save_as_new(state, text).map_err(|problem| problem.to_lowercase())
            },
        ),
    ];
    if let Some(own) = current
        .map(|current| current.name)
        .filter(|name| !loadouts::is_built_in(name))
    {
        rows.push(Row::action(
            "remove this loadout",
            own.to_lowercase(),
            Some("remove this loadout? your present settings stay as they are."),
            move |state, _| loadouts::remove(state, &own),
        ));
    }
    rows
}

fn tuning_rows(state: &AppState) -> Vec<Row> {
    let variables = state.environment_variables();
    let unless_overridden =
        |variable: &str, row: Row| match tuning::overriding_value(&variables, variable) {
            Some(value) => row
                .hint(format!("set to {value} by your environment variables").to_lowercase())
                .disabled_when(true),
            None => row,
        };
    let toggle = |label, property, variable| {
        unless_overridden(variable, rows::toggle(state, label, property))
    };
    let number = |label, property, variable, range, step, zero_means, suffix| {
        let count = Count {
            range,
            step,
            zero_means,
            suffix,
        };
        unless_overridden(variable, rows::number(state, label, property, count))
    };

    let strength = |label, property, variable| {
        number(label, property, variable, EFFECT_STRENGTHS, 10, "off", "%")
    };

    let rays = |row: Row| {
        let is_fixed = tuning::count_fixed_by_variables(&variables, &tuning::RAY_VARIABLES) > 0;
        if is_fixed {
            row.hint("set by your environment variables")
                .disabled_when(true)
        } else {
            row
        }
    };

    let mut rows = vec![Row::header("late warp and latency")];
    if tuning::has_movable_variables(&variables) {
        rows.push(
            Row::action("move environment variables here", "", None, |state, _| {
                tuning::move_variables_into_settings(state);
            })
            .hint("puts their values into these settings and turns the variables off"),
        );
    }
    rows.extend([
        toggle("late warp", "late-warp", tuning::LATE_WARP),
        number(
            "late warp prediction",
            "late-warp-ahead",
            tuning::LATE_WARP_AHEAD,
            LATE_WARP_AHEADS,
            25,
            "off",
            "%",
        ),
        unless_overridden(
            tuning::REFLEX,
            rows::choice::<Reflex>(state, "nvidia reflex", "reflex"),
        ),
        number(
            "reflex frame rate cap",
            "reflex-fps",
            tuning::REFLEX_FPS,
            0..=1000,
            10,
            "none",
            " fps",
        ),
        number(
            "game frame rate",
            "tick-fps",
            tuning::TICK_FPS,
            0..=1000,
            10,
            "off",
            " fps",
        ),
        number(
            "mouse smoothing",
            "mouse-smooth",
            tuning::MOUSE_SMOOTH,
            MOUSE_SMOOTHINGS,
            1,
            "off",
            " ms",
        ),
        toggle(
            "start a frame early on input",
            "tick-on-input",
            tuning::TICK_ON_INPUT,
        ),
        toggle(
            "time frames to the server",
            "tick-on-server",
            tuning::TICK_ON_SERVER,
        ),
        toggle(
            "fill in frames",
            "frame-generation",
            tuning::FRAME_GENERATION,
        ),
        unless_overridden(
            tuning::DLSS5,
            rows::path(state, "dlss 5 folder", "dlss5-directory"),
        ),
        unless_overridden(
            tuning::DLSS,
            rows::path(state, "dlss folder", "dlss-directory"),
        ),
        toggle(
            "nvidia smooth motion",
            "smooth-motion",
            tuning::SMOOTH_MOTION,
        ),
        Row::header("graphics extras"),
        strength("smooth edges", "smooth-edges", tuning::SMOOTH_EDGES),
        strength("corner shadows", "corner-shadows", tuning::CORNER_SHADOWS),
        strength("lamp shadows", "lamp-shadows", tuning::LAMP_SHADOWS),
        strength("sun shadows", "sun-shadows", tuning::SUN_SHADOWS),
        strength("shine", "shine", tuning::SHINE),
        strength("lamp glow", "lamp-glow", tuning::LAMP_GLOW),
        strength("motion blur", "motion-blur", tuning::MOTION_BLUR),
        strength(
            "shadow sharpness",
            "shadow-sharpness",
            tuning::SHADOW_SHARPNESS,
        ),
        number(
            "cloud detail",
            "cloud-detail",
            tuning::CLOUD_DETAIL,
            CLOUD_DETAILS,
            1,
            "",
            "x",
        ),
        number(
            "hdr brightness",
            "hdr-peak",
            tuning::HDR,
            0..=*HDR_PEAKS.end(),
            100,
            "off",
            " cd/m2",
        )
        .hint("your display's peak, 203 to 10000"),
        unless_overridden(
            tuning::MATERIALS,
            rows::path(state, "replacement textures", "materials-directory"),
        ),
        unless_overridden(
            tuning::PHOTO,
            rows::path(state, "photo folder", "photo-directory"),
        ),
        Row::header("ray tracing"),
        rays(
            rows::choice::<Rays>(state, "rays", "rays")
                .hint("needs a graphics card with ray tracing, and costs a lot of fps"),
        ),
        rays(rows::number(
            state,
            "ray light strength",
            "ray-light",
            Count {
                range: RAY_LIGHTS,
                step: 10,
                zero_means: "",
                suffix: "%",
            },
        )),
        rays(rows::number(
            state,
            "light bounces",
            "light-bounces",
            Count {
                range: LIGHT_BOUNCES,
                step: 1,
                zero_means: "",
                suffix: "",
            },
        )),
        Row::header("rosemary performance"),
        toggle("least graphics", "least-graphics", tuning::POTATO)
            .hint("no fog, sky or shadows. some games may call seeing through fog cheating"),
        number(
            "drop effects below",
            "auto-quality",
            tuning::AUTO_QUALITY,
            0..=1000,
            10,
            "never",
            " fps",
        ),
        number(
            "3d scene scale",
            "world-scale",
            tuning::WORLD_SCALE,
            WORLD_SCALES,
            5,
            "",
            "%",
        ),
        number(
            "redraw shadows every",
            "shadow-every",
            tuning::SHADOW_EVERY,
            REDRAWN_EVERY,
            1,
            "",
            " frames",
        ),
        number(
            "redraw reflections every",
            "reflection-every",
            tuning::REFLECTION_EVERY,
            REDRAWN_EVERY,
            1,
            "",
            " frames",
        ),
        number(
            "render scale",
            "render-scale",
            tuning::RENDER_SCALE,
            RENDER_SCALES,
            5,
            "",
            "%",
        ),
        unless_overridden(
            tuning::UPSCALER,
            rows::choice::<Upscaler>(state, "upscaler", "upscaler"),
        ),
        number(
            "background frame rate",
            "background-fps",
            tuning::BACKGROUND_FPS,
            0..=1000,
            5,
            "no limit",
            " fps",
        ),
        unless_overridden(
            tuning::MAIN_THREAD_CORE,
            rows::choice::<MainThreadCore>(state, "core for the main thread", "main-thread-core"),
        ),
        unless_overridden(tuning::SPARE_CPUS, spare_cpus(state)),
        number(
            "lock spins",
            "lock-spins",
            tuning::LOCK_SPINS,
            0..=100_000,
            1000,
            "never",
            "",
        ),
        toggle("huge pages", "huge-pages", tuning::HUGE_PAGES),
        toggle("skip unused cpu flags", "dead-flags", tuning::DEAD_FLAGS),
        toggle(
            "keep roblox on performance cores",
            "pin-performance-cores",
            tuning::PIN_PERFORMANCE_CORES,
        ),
        toggle("memory scout", "memory-scout", tuning::MEMORY_SCOUT),
        Row::header("input, sound and log"),
        toggle(
            "keep the pointer in the window",
            "confine-pointer",
            tuning::CONFINE_POINTER,
        ),
        unless_overridden(tuning::KEY_MAP, key_map(state)),
        unless_overridden(tuning::AUDIO_INPUT, microphone(state)),
        toggle("health log", "health-log", tuning::HEALTH_LOG),
        toggle("gpu overlay", "gpu-overlay", tuning::GPU_OVERLAY),
        unless_overridden(tuning::STEREO, stereo(state)),
    ]);
    rows
}

fn or_none(text: &str) -> String {
    if text.is_empty() { "none" } else { text }.to_owned()
}

fn key_map(state: &AppState) -> Row {
    let current = state.key_map();
    Row::editable(
        "key map",
        or_none(&current),
        "inputs that act as others by sdl number, like 8:9,mouse4:44",
        current,
        |state, _, text| {
            let text = text.trim();
            if !text.is_empty() && !tuning::is_key_map(text) {
                return Err("write pairs like 8:9,mouse4:44".to_owned());
            }
            state.set_key_map(text);
            Ok(())
        },
    )
}

fn stereo(state: &AppState) -> Row {
    let current = state.stereo();
    Row::editable(
        "3d side by side",
        if current.is_empty() { "off" } else { &current }.to_owned(),
        "studs between the eyes, 0.01 to 5, empty for off",
        current.clone(),
        |state, _, text| {
            let text = text.trim();
            if !text.is_empty() && !tuning::is_eye_distance(text) {
                return Err("write studs from 0.01 to 5, like 0.2".to_owned());
            }
            state.set_stereo(text);
            Ok(())
        },
    )
    .hint("experimental, needs a game frame rate or fill in frames")
}

fn microphone(state: &AppState) -> Row {
    let current = state.audio_input();
    Row::editable(
        "microphone",
        or_none(&current),
        "part of its name, empty for your system's default",
        current,
        |state, _, text| {
            state.set_audio_input(text.trim());
            Ok(())
        },
    )
}

fn spare_cpus(state: &AppState) -> Row {
    let current = state.spare_cpus();
    Row::editable(
        "spare cpus",
        or_none(&current),
        "cpus for background threads, like 8-15,24-31",
        current,
        |state, _, text| {
            let text = text.trim();
            if !text.is_empty() && !tuning::is_cpu_list(text) {
                return Err("write cpus like 8-15,24-31".to_owned());
            }
            state.set_spare_cpus(text);
            Ok(())
        },
    )
}

fn version_rows(state: &AppState, version: &RosemaryVersion) -> Vec<Row> {
    let can_be_installed = version.can_be_installed_as(state.rosemary_package());
    let mut rows = Vec::new();
    if version.installed.is_some() {
        rows.push(installed_version_row(state, version));
        if can_be_installed {
            rows.push(switch_package_row(state, version));
        }
    } else if can_be_installed {
        rows.push(missing_version_row(state, version));
    } else {
        rows.push(Row::info(
            &version.name.to_lowercase(),
            version_status(state, version).to_lowercase(),
        ));
    }
    let must_wait = state.busy() || state.running();
    rows.into_iter()
        .map(|row| row.disabled_when(must_wait))
        .collect()
}

fn installed_version_row(state: &AppState, version: &RosemaryVersion) -> Row {
    let label = version.name.to_lowercase();
    let status = version_status(state, version).to_lowercase();
    let used_version = version.name.clone();
    let removed_version = version.name.clone();
    Row::action(&label, status, None, move |state, _| {
        state.set_runner(backend::pinned_runner_name(&used_version));
    })
    .hint("enter stays on this version, d removes it")
    .removable(
        format!(
            "remove rosemary {label}? you can install it again while it's in the list of releases."
        ),
        move |state, _| backend::remove_rosemary_version(state, &removed_version),
    )
}

fn missing_version_row(state: &AppState, version: &RosemaryVersion) -> Row {
    let status = version_status(state, version).to_lowercase();
    let name = version.name.clone();
    Row::action(
        &version.name.to_lowercase(),
        status,
        None,
        move |state, _| {
            backend::install_rosemary_version(state, &name);
        },
    )
    .hint("enter installs this version")
}

fn switch_package_row(state: &AppState, version: &RosemaryVersion) -> Row {
    let label = format!("{} {}", install_label(state, version), version.name).to_lowercase();
    let name = version.name.clone();
    Row::action(&label, "", None, move |state, _| {
        backend::install_rosemary_version(state, &name);
    })
    .hint("enter downloads this version again as the chosen package")
}

fn appimage_row(state: &AppState, runner: &str, name: &str) -> Row {
    let label = name.to_lowercase();
    let status = appimage_status(state, runner).to_lowercase();
    let used_runner = runner.to_owned();
    let removed_runner = runner.to_owned();
    Row::action(&label, status, None, move |state, _| {
        state.set_runner(used_runner.as_str());
    })
    .hint("enter uses this appimage, d removes it")
    .removable(
        format!(
            "remove {label}? only quadra's unpacked copy is removed, not the appimage you chose."
        ),
        move |state, _| backend::remove_appimage_runner(state, &removed_runner),
    )
    .disabled_when(state.busy() || state.running())
}

fn prefix_row(state: &AppState, name: &str) -> Row {
    let label = name.to_lowercase();
    let status = if state.prefix() == name { "in use" } else { "" };
    let selected_name = name.to_owned();
    let row = Row::action(&label, status, None, move |state, _| {
        state.set_prefix(selected_name.as_str());
    });
    if !backend::prefix_can_be_removed(name) {
        return row.hint("enter uses this prefix");
    }
    let removed_name = name.to_owned();
    row.hint("enter uses this prefix, d deletes it").removable(
        format!("delete the prefix {label}? the roblox sign-in, settings and files inside it are deleted."),
        move |state, _| backend::remove_prefix(state, &removed_name),
    )
}

fn create_prefix(state: &AppState) -> Row {
    Row::editable(
        "create a prefix",
        "",
        "name of the new prefix",
        "",
        |state, _, name| {
            backend::create_prefix(state, name)
                .map_err(|problem| problem.to_string().to_lowercase())
        },
    )
    .hint("a prefix has its own roblox sign-in, settings and files")
    .disabled_when(state.busy())
}

fn prefix_status(state: &AppState) -> Row {
    let (value, action): (String, fn(&AppState)) = if !state.darwin_base_installed() {
        (
            "darwin base not installed, enter installs it".to_owned(),
            backend::install_darwin_base,
        )
    } else if !state.newer_darwin_base().is_empty() {
        (
            format!(
                "darwin base {} is available, enter updates it",
                state.newer_darwin_base().to_lowercase()
            ),
            backend::update_darwin_base,
        )
    } else {
        (
            "darwin base installed, enter repairs it".to_owned(),
            backend::repair_prefix,
        )
    };
    let usable = state.rosemary_installed() && !state.busy();
    Row::action("prefix status", value, None, move |state, _| action(state)).disabled_when(!usable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, RosemaryPackage, RosemaryVersions};

    const INSTALLED: &str = "v0.6.0-quadra.1";
    const MISSING: &str = "v0.6.1-quadra.2";

    fn state() -> AppState {
        let state = AppState::default();
        state.set_runner(QUADRA_RUNNER);
        state.set_prefix(QUADRA_PREFIX);
        state.set_available_prefixes(
            [QUADRA_PREFIX, ROSEMARY_DEFAULT_PREFIX, "Testing"]
                .map(str::to_owned)
                .to_vec(),
        );
        state.set_rosemary_versions(RosemaryVersions(
            [
                (MISSING, None),
                (INSTALLED, Some(RosemaryPackage::SteamTool)),
            ]
            .map(|(name, installed)| RosemaryVersion {
                name: name.to_owned(),
                installed,
                released: vec![RosemaryPackage::SteamTool, RosemaryPackage::AppImage],
            })
            .to_vec(),
        ));
        state
    }

    fn row(state: &AppState, label: &str) -> Row {
        rows(state)
            .into_iter()
            .find(|row| row.label == label)
            .unwrap_or_else(|| panic!("no row called {label}"))
    }

    fn enter(state: &AppState, label: &str) {
        (row(state, label).run.unwrap().perform)(state, &rows::Notices::default());
    }

    #[test]
    fn versions_and_prefixes_follow_their_headers() {
        let labels: Vec<String> = rows(&state()).into_iter().map(|row| row.label).collect();
        let versions = labels.iter().position(|label| label == "versions").unwrap();
        assert_eq!(
            labels[versions..],
            [
                "versions",
                "package",
                MISSING,
                INSTALLED,
                "prefixes",
                "quadra",
                "rosemary default",
                "testing",
                "prefix status",
                "create a prefix",
            ]
        );
    }

    #[test]
    fn using_an_installed_version_selects_the_runner_pinned_to_it() {
        let state = state();
        assert_eq!(
            row(&state, INSTALLED).value,
            "installed (steam tool), the quadra runner uses it"
        );
        enter(&state, INSTALLED);
        assert_eq!(state.runner(), format!("Quadra {INSTALLED}"));
        assert_eq!(
            row(&state, INSTALLED).value,
            "installed (steam tool), in use"
        );
        assert_eq!(row(&state, MISSING).value, "not installed");
    }

    #[test]
    fn versions_follow_the_chosen_package() {
        let state = state();
        let switches = |state: &AppState| -> Vec<String> {
            rows(state)
                .into_iter()
                .map(|row| row.label)
                .filter(|label| label.starts_with("switch to"))
                .collect()
        };
        assert_eq!(row(&state, "package").value, "automatic");
        assert!(switches(&state).is_empty());

        state.set_rosemary_package(PreferredPackage::SteamTool);
        assert!(switches(&state).is_empty());
        assert!(row(&state, MISSING).run.is_some());

        state.set_rosemary_package(PreferredPackage::AppImage);
        assert_eq!(
            switches(&state),
            [format!("switch to appimage {INSTALLED}")]
        );

        state.set_rosemary_package(PreferredPackage::SystemLibraries);
        assert!(switches(&state).is_empty());
        assert!(row(&state, INSTALLED).run.is_some());
        assert!(row(&state, MISSING).run.is_none());
        assert_eq!(row(&state, MISSING).value, "no system libraries package");
    }

    #[test]
    fn appimages_can_be_used_and_removed_once_there_are_any() {
        let state = state();
        assert!(rows(&state).iter().all(|row| row.label != "appimages"));

        let runner = "AppImage: Rosemary-0.6.1-x86_64";
        state.set_available_runners(vec![QUADRA_RUNNER.to_owned(), runner.to_owned()]);
        let label = "rosemary-0.6.1-x86_64";
        assert!(row(&state, label).removal.is_some());
        assert_eq!(row(&state, label).value, "");
        enter(&state, label);
        assert_eq!(state.runner(), runner);
        assert_eq!(row(&state, label).value, "in use");
    }

    #[test]
    fn entering_a_prefix_selects_it() {
        let state = state();
        enter(&state, "testing");
        assert_eq!(state.prefix(), "Testing");
        assert_eq!(row(&state, "testing").value, "in use");
        assert_eq!(row(&state, "quadra").value, "");
    }

    #[test]
    fn only_installed_versions_and_named_prefixes_can_be_removed() {
        let removable: Vec<String> = rows(&state())
            .into_iter()
            .filter(|row| row.removal.is_some())
            .map(|row| row.label)
            .collect();
        assert_eq!(removable, [INSTALLED, "testing"]);
    }

    #[test]
    fn versions_wait_while_quadra_is_busy_or_roblox_runs() {
        let busy = state();
        busy.set_busy(true);
        let running = state();
        running.set_running(true);
        for (state, enabled) in [(state(), true), (busy, false), (running, false)] {
            assert_eq!(row(&state, INSTALLED).enabled, enabled);
            assert_eq!(row(&state, MISSING).enabled, enabled);
        }
    }

    #[test]
    fn a_bad_prefix_name_is_explained_in_the_editor() {
        let state = state();
        let create = row(&state, "create a prefix").edit.unwrap();
        for name in ["", "../escape", "TESTING"] {
            let problem = (create.apply)(&state, &rows::Notices::default(), name).unwrap_err();
            assert!(!problem.chars().any(char::is_uppercase), "{problem}");
        }
    }
}
