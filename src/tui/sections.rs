use super::roblox_rows;
use super::rosemary_rows;
use super::rows::{self, Count, Notices, Page, Row};
use crate::backend::{self, Handler, Shortcut};
use crate::components::imported_theme::parse_color;
use crate::pages::settings::fast_flag_allowlist::{ALLOWLIST, AllowlistedFlag, FlagKind};
use crate::state::{
    AppState, BarPlace, CommandKey, Corners, CursorStyle, DeathSound, Depth, FastFlagValue,
    FastFlags, FontStyle, Interface, LaunchMode, PlayBackdrop, PresentationMode, Renderer, Spacing,
    SwapInterval, Theme, TitleBar, USE_MONITOR_REFRESH_RATE,
};
use crate::utils::is_running_in_flatpak;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;
const BYTES_PER_MEGABYTE: u64 = 1_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    General,
    Rosemary,
    Roblox,
    Mods,
    Studio,
    Integration,
    Advanced,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Self::General,
        Self::Rosemary,
        Self::Roblox,
        Self::Mods,
        Self::Studio,
        Self::Integration,
        Self::Advanced,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Rosemary => "rosemary",
            Self::Roblox => "roblox",
            Self::Mods => "mods",
            Self::Studio => "studio",
            Self::Integration => "integration",
            Self::Advanced => "advanced",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|category| *category == self)
            .expect("ALL lists every category")
    }
}

pub fn visible(state: &AppState) -> Vec<Category> {
    let advanced = state.advanced_settings_visible();
    Category::ALL
        .into_iter()
        .filter(|category| match category {
            Category::Advanced => advanced,
            Category::Integration => !is_running_in_flatpak(),
            _ => true,
        })
        .collect()
}

pub fn rows(state: &AppState, category: Category) -> Vec<Row> {
    match category {
        Category::General => general(state),
        Category::Rosemary => rosemary_rows::rows(state),
        Category::Roblox => roblox_rows::rows(state),
        Category::Mods => mods(state),
        Category::Studio => studio(state),
        Category::Integration => integration(state),
        Category::Advanced => advanced(state),
    }
}

fn window_looks(state: &AppState) -> Vec<Row> {
    let follows_the_desktop = state.theme_follows_system();
    vec![
        Row::header("window looks"),
        rows::toggle(state, "adaptive colours", "adaptive")
            .hint("the window takes its colours from the game's art"),
        color(state, "background colour", "background-color"),
        color(state, "panel colour", "panel-color"),
        color(state, "accent colour", "accent-color"),
        rows::toggle(state, "follow day and night", "theme-follows-system"),
        rows::choice::<Theme>(state, "theme by day", "day-theme")
            .disabled_when(!follows_the_desktop),
        rows::choice::<Theme>(state, "theme by night", "night-theme")
            .disabled_when(!follows_the_desktop),
        rows::choice::<Corners>(state, "corners", "corners"),
        rows::choice::<Spacing>(state, "spacing", "spacing"),
        rows::choice::<Depth>(state, "depth", "depth"),
        rows::choice::<BarPlace>(state, "place of the bar", "bar-place"),
        rows::choice::<PlayBackdrop>(state, "behind the game", "play-backdrop"),
        rows::toggle(state, "recent games on play", "show-recent-games"),
        rows::toggle(state, "loadouts on play", "show-loadouts"),
        rows::toggle(state, "get game art from roblox", "get-game-art"),
    ]
}

fn color(state: &AppState, label: &str, property: &'static str) -> Row {
    typed_color(state, label, property, "the theme's", |state| {
        state.set_adaptive(false);
    })
}

fn typed_color(
    state: &AppState,
    label: &str,
    property: &'static str,
    when_empty: &str,
    before_change: fn(&AppState),
) -> Row {
    let current = state.property::<String>(property);
    let shown = if current.is_empty() {
        when_empty.to_owned()
    } else {
        current.clone()
    };
    let prompt = &format!("#rrggbb or rgb(), empty for {when_empty}");
    Row::editable(label, shown, prompt, current, move |state, _, text| {
        let text = text.trim();
        if !text.is_empty() && parse_color(text).is_none() {
            return Err("write a colour like #4b52d6".to_owned());
        }
        before_change(state);
        state.set_property(property, text.to_owned());
        Ok(())
    })
}

fn general(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header("quadra")];
    rows.push(Row::info("launcher version", launcher_version(state)));
    if backend::can_update_itself() {
        rows.push(
            Row::action("check for updates", "", None, |state, _| {
                backend::check_for_updates(state);
            })
            .disabled_when(state.busy()),
        );
        if !state.available_update().is_empty() {
            rows.push(
                Row::action(
                    "install the update",
                    state.available_update().to_lowercase(),
                    None,
                    |state, _| {
                        backend::install_update(state);
                    },
                )
                .disabled_when(state.busy()),
            );
        }
    }
    rows.push(rows::choice::<LaunchMode>(
        state,
        "when quadra starts",
        "launch-mode",
    ));
    rows.push(interface(state));
    rows.push(rows::toggle(
        state,
        "run in the background",
        "run-in-background",
    ));
    rows.push(
        rows::toggle(state, "advanced settings", "advanced-settings-visible")
            .hint("shows the advanced category"),
    );

    rows.extend(window_looks(state));

    rows.push(Row::header("discord"));
    rows.push(rows::toggle(
        state,
        "show what you are playing",
        "discord-rich-presence",
    ));

    rows.push(Row::header("graphics"));
    let metal = state.renderer() == Renderer::Metal;
    rows.push(rows::choice::<Renderer>(state, "renderer", "renderer"));
    rows.push(rows::pick(state, "gpu", "gpu", "available-gpus").disabled_when(!metal));
    rows.push(
        rows::choice::<PresentationMode>(state, "vulkan presentation mode", "presentation-mode")
            .disabled_when(!metal),
    );
    rows.push(
        rows::toggle(state, "limit fps to the refresh rate", "display-sync")
            .hint(
                "one frame per refresh, at the refresh rate below or the monitor's. less gpu load",
            )
            .disabled_when(!metal),
    );
    rows.push(
        rows::toggle(state, "fast color blending", "fast-color-blending")
            .hint("faster shaders, but fog and colors can look slightly different")
            .disabled_when(!metal),
    );
    rows.push(
        rows::choice::<SwapInterval>(state, "opengl swap interval", "opengl-swap-interval")
            .disabled_when(metal),
    );
    rows.push(refresh_rate(state));
    rows.push(rows::toggle(state, "mangohud overlay", "mangohud"));

    rows.push(Row::header("input and windows"));
    rows.push(rows::choice::<TitleBar>(state, "title bar", "title-bar"));
    rows.push(rows::toggle(state, "show roblox's menus", "show-menu-bar"));
    rows.push(rows::choice::<CommandKey>(
        state,
        "command key",
        "command-key",
    ));
    rows.push(
        rows::toggle(
            state,
            "ctrl for editing shortcuts",
            "ctrl-for-edit-shortcuts",
        )
        .disabled_when(state.command_key() == CommandKey::Ctrl),
    );
    rows.push(rows::toggle(state, "plain ctrl+click", "plain-ctrl-click"));
    rows.push(
        rows::toggle(state, "open web pages in a separate window", "web-window")
            .disabled_when(!backend::web_window_is_installed()),
    );
    rows.push(rows::toggle(
        state,
        "force web page compositing",
        "web-compositing",
    ));

    rows.push(Row::header("while playing"));
    rows.push(rows::toggle(
        state,
        "hide quadra while playing",
        "hide-launcher-while-playing",
    ));
    rows.push(rows::toggle(
        state,
        "open quadra after roblox exits",
        "open-after-exit",
    ));
    rows.push(rows::toggle(state, "show playtime", "show-playtime"));
    rows.push(rows::toggle(
        state,
        "notify of server location",
        "notify-server-location",
    ));
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    rows.push(rows::number(
        state,
        "limit cpu cores",
        "cpu-core-limit",
        Count {
            range: 0..=cores,
            step: 1,
            zero_means: "off",
            suffix: "",
        },
    ));
    rows.push(rows::number(
        state,
        "video memory",
        "video-memory-mb",
        Count {
            range: 0..=MAX_VIDEO_MEMORY_MB,
            step: VIDEO_MEMORY_STEP_MB,
            zero_means: "detect",
            suffix: " mb",
        },
    ));

    rows.push(Row::header("privacy"));
    rows.push(rows::toggle(
        state,
        "block roblox telemetry",
        "block-telemetry",
    ));

    rows.push(Row::header("account"));
    rows.push(account(state));

    rows.push(Row::header("support"));
    rows.push(
        Row::action("collect diagnostics", "", None, |state, notices| {
            let notices = notices.clone();
            backend::collect_diagnostics_then(state, move |_, archive| {
                notices.say(format!("saved the diagnostics to {}", archive.display()));
            });
        })
        .disabled_when(state.busy()),
    );
    rows.push(
        Row::action("clear the roblox cache", "", None, |state, notices| {
            let notices = notices.clone();
            backend::clear_roblox_cache(state, move |freed| {
                notices.say(format!("cleared {} mb", freed / BYTES_PER_MEGABYTE));
            });
        })
        .hint("your sign-in is kept, the next launch downloads the assets again")
        .disabled_when(state.busy()),
    );
    rows
}

fn interface(state: &AppState) -> Row {
    let (label, value, target, message) = match state.interface() {
        Interface::Terminal => (
            "use the graphical interface",
            "the shortcut opens the terminal",
            Interface::Graphical,
            "switch back to the graphical launcher? your quadra shortcut will open the window again.",
        ),
        Interface::Graphical => (
            "use tui launcher",
            "the shortcut opens the window",
            Interface::Terminal,
            "use the tui launcher? your quadra shortcut will open it in a terminal, and you can switch back here.",
        ),
    };
    let can_change = backend::interface_can_be_changed();
    let value = if can_change {
        value
    } else {
        "not available in the flatpak"
    };
    Row::action(label, value, Some(message), move |state, _| {
        backend::set_interface(state, target);
    })
    .disabled_when(!can_change)
}

fn launcher_version(state: &AppState) -> String {
    let status = state.update_status().to_lowercase();
    if status.is_empty() {
        format!("v{VERSION}")
    } else {
        format!("v{VERSION}  {status}")
    }
}

fn refresh_rate(state: &AppState) -> Row {
    let rate = state.refresh_rate();
    let value = if rate == 0 {
        "the monitor's".to_owned()
    } else {
        format!("{rate} hz")
    };
    let initial = if rate == 0 {
        String::new()
    } else {
        rate.to_string()
    };
    Row::editable(
        "refresh rate",
        value,
        "refresh rate in hz (empty for the monitor's)",
        initial,
        |state, _, text| {
            let text = text.trim();
            let rate = if text.is_empty() {
                USE_MONITOR_REFRESH_RATE
            } else {
                text.parse()
                    .map_err(|_| "enter a whole number of hz".to_owned())?
            };
            state.set_refresh_rate(rate);
            Ok(())
        },
    )
    .hint("the refresh rate roblox is told the display has")
}

fn account(state: &AppState) -> Row {
    let value = if state.signed_in() {
        "signed in"
    } else {
        "not signed in"
    };
    Row::action(
        "sign out of roblox",
        value,
        Some("sign out of roblox? quadra deletes the saved session."),
        |state, _| backend::sign_out(state),
    )
    .disabled_when(!state.signed_in() || state.running())
}

fn mods(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header("sounds")];
    rows.push(rows::choice::<DeathSound>(
        state,
        "death sound",
        "death-sound",
    ));
    if state.death_sound() == DeathSound::Custom {
        rows.push(rows::path(
            state,
            "custom death sound",
            "custom-death-sound",
        ));
    }
    rows.push(rows::toggle(
        state,
        "classic movement sounds",
        "old-character-sounds",
    ));

    rows.push(Row::header("cursors"));
    rows.push(rows::choice::<CursorStyle>(
        state,
        "cursor style",
        "cursor-style",
    ));
    if state.cursor_style() == CursorStyle::Custom {
        rows.push(rows::path(state, "custom cursor", "custom-cursor"));
    }

    rows.push(Row::header("typography"));
    rows.push(rows::choice::<FontStyle>(state, "font", "font-style"));
    if state.font_style() == FontStyle::Custom {
        rows.push(rows::path(state, "custom font", "custom-font"));
    }

    rows.push(Row::header("icons"));
    rows.push(typed_color(
        state,
        "icon colour",
        "icon-color",
        "roblox's own",
        |_| {},
    ));
    rows.push(rows::toggle(
        state,
        "quadra's logo instead of roblox's",
        "quadra-logo-in-roblox",
    ));

    rows.push(Row::header("user modifications"));
    rows.push(rows::toggle(
        state,
        "use the modifications folder",
        "custom-mods",
    ));
    rows.push(Row::action(
        "show the modifications folder",
        "",
        None,
        |_, notices| match backend::mods_folder() {
            Ok(directory) => notices.say(format!("drop files in {}", directory.display())),
            Err(error) => notices.say(format!("couldn't open the modifications folder: {error}")),
        },
    ));

    let set_aside = backend::disabled_mods();
    if !set_aside.is_empty() {
        rows.push(Row::header("set aside by the crash guard"));
        for unit in set_aside {
            let name = unit.clone();
            rows.push(Row::action(
                "re-enable",
                unit.to_lowercase(),
                None,
                move |_, notices| {
                    if let Err(error) = backend::enable_mod(&name) {
                        notices.say(format!("couldn't re-enable {name}: {error}"));
                    }
                },
            ));
        }
    }
    rows
}

fn studio(state: &AppState) -> Vec<Row> {
    vec![
        Row::header("roblox studio"),
        rows::pick(state, "runner", "studio-runner", "available-studio-runners"),
        Row::header("launch wrapper"),
        launch_wrapper(state, "studio-launch-wrapper"),
        Row::header("environment variables"),
        Row::page(
            "environment variables",
            count_text(state, "studio-environment-variables"),
            Page::StudioEnvironment,
        ),
        Row::header("custom flags"),
        Row::page(
            "custom fastflags",
            flag_count(state, "studio-fast-flags", false),
            Page::StudioFlags,
        ),
    ]
}

fn count_text(state: &AppState, property: &str) -> String {
    let variables = state.property::<crate::state::EnvironmentVariables>(property);
    format!("{} set", variables.0.len())
}

fn flag_count(state: &AppState, property: &str, hide_allowlisted: bool) -> String {
    let flags = state.property::<FastFlags>(property);
    let count = flags
        .0
        .keys()
        .filter(|name| {
            !(hide_allowlisted && crate::pages::settings::fast_flag_allowlist::is_listed(name))
        })
        .count();
    format!("{count} set")
}

fn launch_wrapper(state: &AppState, property: &'static str) -> Row {
    let current = state.property::<String>(property);
    let value = if current.is_empty() {
        "none".to_owned()
    } else {
        current.clone()
    };
    Row::editable(
        "launch wrapper",
        value,
        "launch wrapper, like gamemoderun or gamescope -f --",
        current,
        move |state, notices: &Notices, text| {
            let wrapper = text.trim();
            state.set_property(property, wrapper.to_owned());
            if let Some(problem) = backend::launch_wrapper_problem(wrapper) {
                notices.say(problem);
            }
            Ok(())
        },
    )
    .hint("programs that start rosemary, they can be chained")
}

fn integration(_state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header("app menu")];
    for shortcut in Shortcut::ALL {
        let entry = shortcut.entry();
        let present = backend::has_shortcut(shortcut);
        rows.push(Row::adjustable(
            &entry.name.to_lowercase(),
            if present { "added" } else { "not added" },
            move |state, _| {
                if backend::has_shortcut(shortcut) {
                    backend::remove_shortcut(state, shortcut);
                } else {
                    backend::add_shortcut(state, shortcut);
                }
            },
        ));
    }
    rows.push(Row::header("links and files"));
    for handler in Handler::ALL {
        let enabled = backend::handler_is_enabled(handler);
        rows.push(
            Row::adjustable(
                &handler.title().to_lowercase(),
                if enabled { "on" } else { "off" },
                move |state, _| {
                    backend::set_handler_enabled(
                        state,
                        handler,
                        !backend::handler_is_enabled(handler),
                    );
                },
            )
            .hint(handler.description().to_lowercase()),
        );
    }
    rows
}

fn advanced(state: &AppState) -> Vec<Row> {
    let mut rows = vec![
        Row::header("advanced settings"),
        Row::info(
            "warning",
            "these can break quadra or roblox if misconfigured",
        ),
        Row::header("launch wrapper"),
        launch_wrapper(state, "launch-wrapper"),
        Row::header("environment variables"),
        Row::page(
            "environment variables",
            count_text(state, "environment-variables"),
            Page::PlayerEnvironment,
        ),
    ];
    for category in ALLOWLIST {
        rows.push(Row::header(&format!(
            "fastflags: {}",
            category.title.to_lowercase()
        )));
        for flag in category.flags {
            rows.push(allowlisted_flag(state, flag));
        }
    }
    rows.push(Row::header("custom flags"));
    rows.push(Row::page(
        "custom fastflags",
        flag_count(state, "fast-flags", true),
        Page::PlayerFlags,
    ));
    rows
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tri {
    Default,
    On,
    Off,
}

impl Tri {
    const ALL: [Tri; 3] = [Self::Default, Self::On, Self::Off];

    pub fn of(value: Option<FastFlagValue>) -> Self {
        match value {
            Some(FastFlagValue::Toggle(true)) => Self::On,
            Some(FastFlagValue::Toggle(false)) => Self::Off,
            _ => Self::Default,
        }
    }

    pub fn value(self) -> Option<FastFlagValue> {
        match self {
            Self::Default => None,
            Self::On => Some(FastFlagValue::Toggle(true)),
            Self::Off => Some(FastFlagValue::Toggle(false)),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::On => "on",
            Self::Off => "off",
        }
    }

    pub fn cycled(self, direction: i32) -> Self {
        let position = Self::ALL.iter().position(|tri| *tri == self);
        Self::ALL[rows::cycled_index(Self::ALL.len(), position, direction)]
    }
}

pub fn parse_flag_number(text: &str) -> Result<Option<FastFlagValue>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse()
        .map(|number| Some(FastFlagValue::Number(number)))
        .map_err(|_| "enter a whole number, or leave it empty for the default".to_owned())
}

fn set_flag(state: &AppState, name: &str, value: Option<FastFlagValue>) {
    state.set_fast_flags(state.fast_flags().with(name, value));
}

fn allowlisted_flag(state: &AppState, flag: &'static AllowlistedFlag) -> Row {
    let current = state.fast_flags().get(flag.name);
    let title = flag.title.to_lowercase();
    match flag.kind {
        FlagKind::Toggle => {
            let tri = Tri::of(current);
            Row::adjustable(&title, tri.label(), move |state, direction| {
                let tri = Tri::of(state.fast_flags().get(flag.name));
                set_flag(state, flag.name, tri.cycled(direction).value());
            })
            .hint(flag.name)
        }
        FlagKind::Number => {
            let (value, initial) = match current {
                Some(FastFlagValue::Number(number)) => (number.to_string(), number.to_string()),
                _ => ("default".to_owned(), String::new()),
            };
            Row::editable(
                &title,
                value,
                &format!("{title} (empty for the default)"),
                initial,
                move |state, _, text| {
                    set_flag(state, flag.name, parse_flag_number(text)?);
                    Ok(())
                },
            )
            .hint(flag.name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        AppState::default()
    }

    #[test]
    fn the_interface_row_offers_the_other_interface_with_a_confirmation() {
        let state = state();
        let row = interface(&state);
        assert_eq!(row.label, "use tui launcher");
        assert!(row.run.as_ref().unwrap().confirm.is_some());

        state.set_interface(Interface::Terminal);
        let row = interface(&state);
        assert_eq!(row.label, "use the graphical interface");
        assert!(!row.label.chars().any(char::is_uppercase));
        assert!(!row.value.chars().any(char::is_uppercase));
    }

    #[test]
    fn only_the_advanced_category_waits_for_advanced_settings() {
        let state = state();
        let shown = visible(&state);
        assert!(shown.contains(&Category::Roblox));
        assert!(!shown.contains(&Category::Advanced));
        state.set_advanced_settings_visible(true);
        let shown = visible(&state);
        assert!(shown.contains(&Category::Advanced));
        assert_eq!(shown.first(), Some(&Category::General));
    }

    #[test]
    fn every_category_builds_rows_with_lowercase_labels() {
        let state = state();
        state.set_advanced_settings_visible(true);
        for category in Category::ALL {
            let rows = rows(&state, category);
            assert!(!rows.is_empty(), "{category:?}");
            for row in rows {
                assert!(
                    !row.label.chars().any(char::is_uppercase),
                    "{category:?}: {}",
                    row.label
                );
                let names_a_flag =
                    crate::pages::settings::fast_flag_allowlist::is_listed(&row.hint);
                assert!(
                    names_a_flag || !row.hint.chars().any(char::is_uppercase),
                    "{}",
                    row.hint
                );
            }
        }
    }

    #[test]
    fn general_rows_cover_the_gui_settings() {
        let state = state();
        let labels: Vec<String> = rows(&state, Category::General)
            .into_iter()
            .map(|row| row.label)
            .collect();
        for expected in [
            "when quadra starts",
            "run in the background",
            "use tui launcher",
            "advanced settings",
            "show what you are playing",
            "renderer",
            "gpu",
            "vulkan presentation mode",
            "limit fps to the refresh rate",
            "opengl swap interval",
            "refresh rate",
            "mangohud overlay",
            "title bar",
            "show roblox's menus",
            "command key",
            "ctrl for editing shortcuts",
            "plain ctrl+click",
            "open web pages in a separate window",
            "force web page compositing",
            "hide quadra while playing",
            "open quadra after roblox exits",
            "show playtime",
            "notify of server location",
            "limit cpu cores",
            "video memory",
            "block roblox telemetry",
            "sign out of roblox",
            "collect diagnostics",
            "clear the roblox cache",
        ] {
            assert!(labels.iter().any(|label| label == expected), "{expected}");
        }
    }

    #[test]
    fn the_advanced_page_lists_every_allowlisted_flag() {
        let state = state();
        let rows = rows(&state, Category::Advanced);
        let flags: usize = ALLOWLIST.iter().map(|category| category.flags.len()).sum();
        for flag in ALLOWLIST.iter().flat_map(|category| category.flags) {
            assert!(
                rows.iter().any(|row| row.hint == flag.name),
                "{}",
                flag.name
            );
        }
        assert!(flags > 0);
        assert!(
            rows.iter()
                .any(|row| row.open == Some(Page::PlayerEnvironment))
        );
        assert!(rows.iter().any(|row| row.open == Some(Page::PlayerFlags)));
    }

    #[test]
    fn the_studio_page_has_its_own_lists() {
        let rows = rows(&state(), Category::Studio);
        assert!(
            rows.iter()
                .any(|row| row.open == Some(Page::StudioEnvironment))
        );
        assert!(rows.iter().any(|row| row.open == Some(Page::StudioFlags)));
    }

    #[test]
    fn graphics_rows_follow_the_renderer() {
        let state = state();
        state.set_renderer(Renderer::OpenGl);
        let general = rows(&state, Category::General);
        let find = |label: &str| {
            general
                .iter()
                .find(|row| row.label == label)
                .unwrap()
                .enabled
        };
        assert!(!find("gpu"));
        assert!(!find("vulkan presentation mode"));
        assert!(!find("limit fps to the refresh rate"));
        assert!(find("opengl swap interval"));
    }

    #[test]
    fn custom_file_rows_appear_only_for_custom_styles() {
        let state = state();
        let has = |state: &AppState| {
            rows(state, Category::Mods)
                .iter()
                .any(|row| row.label == "custom death sound")
        };
        assert!(!has(&state));
        state.set_death_sound(DeathSound::Custom);
        assert!(has(&state));
    }

    #[test]
    fn flag_toggles_cycle_default_on_off() {
        assert_eq!(Tri::Default.cycled(1), Tri::On);
        assert_eq!(Tri::On.cycled(1), Tri::Off);
        assert_eq!(Tri::Off.cycled(1), Tri::Default);
        assert_eq!(Tri::Default.cycled(-1), Tri::Off);
        assert_eq!(Tri::of(Tri::On.value()), Tri::On);
        assert_eq!(Tri::of(None), Tri::Default);
    }

    #[test]
    fn flag_numbers_allow_empty_for_the_default() {
        assert_eq!(parse_flag_number(""), Ok(None));
        assert_eq!(
            parse_flag_number(" 12 "),
            Ok(Some(FastFlagValue::Number(12)))
        );
        assert!(parse_flag_number("x").is_err());
    }

    #[test]
    fn toggling_an_allowlisted_flag_updates_the_flags() {
        let state = state();
        let flag = ALLOWLIST
            .iter()
            .flat_map(|category| category.flags)
            .find(|flag| matches!(flag.kind, FlagKind::Toggle))
            .unwrap();
        let row = allowlisted_flag(&state, flag);
        (row.adjust.unwrap())(&state, 1);
        assert_eq!(
            state.fast_flags().get(flag.name),
            Some(FastFlagValue::Toggle(true))
        );
    }
}
