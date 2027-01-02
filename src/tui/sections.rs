use super::roblox_rows;
use super::rosemary_rows;
use super::rows::{self, Count, Notices, Page, Row, cycled_index};
use super::tetra_rows;
use crate::backend::{self, Handler, Shortcut};
use crate::components::fast_flag_allowlist::{ALLOWLIST, AllowlistedFlag, FlagKind};
use crate::i18n::{language_can_be_chosen, languages, tr, tr_noop};
use crate::state::{
    AppState, Client, ClientOptions, CommandKey, CursorStyle, DeathSound, FastFlagValue, FastFlags,
    FontStyle, FpsLimit, Interface, LaunchMode, PresentationMode, Renderer, Runtime,
    SYSTEM_LANGUAGE, SwapInterval, TitleBar, VirtualDesktop,
};
use crate::utils::{is_running_in_flatpak, x11_is_available};
use gtk::prelude::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;
const BYTES_PER_MEGABYTE: u64 = 1_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    General,
    Rosemary,
    Tetra,
    Roblox,
    Mods,
    Studio,
    Integration,
    Advanced,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Self::General,
        Self::Rosemary,
        Self::Tetra,
        Self::Roblox,
        Self::Mods,
        Self::Studio,
        Self::Integration,
        Self::Advanced,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::General => tr_noop!("general"),
            Self::Rosemary => tr_noop!("rosemary"),
            Self::Tetra => tr_noop!("tetra"),
            Self::Roblox => tr_noop!("roblox"),
            Self::Mods => tr_noop!("mods"),
            Self::Studio => tr_noop!("studio"),
            Self::Integration => tr_noop!("integration"),
            Self::Advanced => tr_noop!("advanced"),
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
            Category::Roblox | Category::Mods => state.runtime() == Runtime::Rosemary,
            Category::Integration => !is_running_in_flatpak(),
            _ => true,
        })
        .collect()
}

pub fn rows(state: &AppState, category: Category) -> Vec<Row> {
    match category {
        Category::General => general(state),
        Category::Rosemary => rosemary_rows::rows(state),
        Category::Tetra => tetra_rows::rows(state),
        Category::Roblox => roblox_rows::rows(state),
        Category::Mods => mods(state),
        Category::Studio => studio(state),
        Category::Integration => integration(state),
        Category::Advanced => advanced(state),
    }
}

fn general(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header(tr!("quadra"))];
    rows.push(Row::info(tr!("launcher version"), launcher_version(state)));
    if backend::can_update_itself() {
        rows.push(
            Row::action(tr!("check for updates"), "", None, |state, _| {
                backend::check_for_updates(state);
            })
            .disabled_when(state.busy()),
        );
        if !state.available_update().is_empty() {
            rows.push(
                Row::action(
                    tr!("install the update"),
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
    if language_can_be_chosen() {
        rows.push(language(state));
    }
    rows.push(rows::choice::<LaunchMode>(
        state,
        tr!("when quadra starts"),
        "launch-mode",
    ));
    rows.push(interface(state));
    rows.push(rows::toggle(
        state,
        tr!("run in the background"),
        "run-in-background",
    ));
    rows.push(
        rows::toggle(state, tr!("advanced settings"), "advanced-settings-visible")
            .hint(tr!("shows the advanced category")),
    );

    rows.push(Row::header(tr!("discord")));
    rows.push(rows::toggle(
        state,
        tr!("show what you are playing"),
        "discord-rich-presence",
    ));

    rows.push(Row::header(tr!("graphics")));
    rows.extend(graphics(state, Client::Player));
    if state.runtime() == Runtime::Rosemary {
        rows.push(Row::header(tr!("input and windows")));
        rows.extend(input(state, Client::Player));
    }

    rows.push(Row::header(tr!("while playing")));
    rows.push(rows::toggle(
        state,
        tr!("close roblox after leaving a game"),
        "close-after-leaving",
    ));
    rows.push(rows::toggle(
        state,
        tr!("hide quadra while playing"),
        "hide-launcher-while-playing",
    ));
    rows.push(rows::toggle(
        state,
        tr!("open quadra after roblox exits"),
        "open-after-exit",
    ));
    rows.push(rows::toggle(state, tr!("show playtime"), "show-playtime"));
    rows.push(rows::toggle(
        state,
        tr!("notify of server location"),
        "notify-server-location",
    ));
    if state.runtime() == Runtime::Rosemary {
        rows.push(Row::header(tr!("privacy")));
        rows.push(rows::toggle(
            state,
            tr!("block roblox telemetry"),
            "block-telemetry",
        ));
    }

    rows.push(Row::header(tr!("account")));
    rows.push(account(state));

    rows.push(Row::header(tr!("support")));
    rows.push(
        Row::action(tr!("collect diagnostics"), "", None, |state, notices| {
            let notices = notices.clone();
            backend::collect_diagnostics_then(state, move |_, archive| {
                notices.say(tr!(
                    "saved the diagnostics to {archive}",
                    archive = archive.display()
                ));
            });
        })
        .disabled_when(state.busy()),
    );
    rows.push(
        Row::action(tr!("clear the roblox cache"), "", None, |state, notices| {
            let notices = notices.clone();
            backend::clear_roblox_cache(state, move |freed| {
                notices.say(tr!(
                    "cleared {bytes_per_megabyte} mb",
                    bytes_per_megabyte = freed / BYTES_PER_MEGABYTE
                ));
            });
        })
        .hint(tr!(
            "your sign-in is kept, the next launch downloads the assets again"
        ))
        .disabled_when(state.busy()),
    );
    rows
}

fn graphics(state: &AppState, client: Client) -> Vec<Row> {
    if state.runtime_of(client) == Runtime::Tetra {
        return vec![
            rows::pick(state, tr!("gpu"), "gpu", "available-gpus"),
            fps_limit(state),
            rows::toggle(state, tr!("mangohud overlay"), "mangohud"),
            cpu_core_limit(state, client),
        ];
    }
    let mut rows = Vec::new();
    let metal = state.property::<Renderer>(client.option("renderer")) == Renderer::Metal;
    rows.push(rows::choice::<Renderer>(
        state,
        tr!("renderer"),
        client.option("renderer"),
    ));
    rows.push(
        rows::pick(state, tr!("gpu"), client.option("gpu"), "available-gpus").disabled_when(!metal),
    );
    rows.push(
        rows::choice::<PresentationMode>(
            state,
            tr!("vulkan presentation mode"),
            client.option("presentation-mode"),
        )
        .disabled_when(!metal),
    );
    rows.push(
        rows::toggle(
            state,
            tr!("limit fps to the refresh rate"),
            client.option("display-sync"),
        )
        .hint(tr!(
            "one frame per refresh, at the refresh rate below or the monitor's. less gpu load"
        ))
        .disabled_when(!metal),
    );
    rows.push(
        rows::toggle(
            state,
            tr!("fast color blending"),
            client.option("fast-color-blending"),
        )
        .hint(tr!(
            "faster shaders, but fog and colors can look slightly different"
        ))
        .disabled_when(!metal),
    );
    rows.push(
        rows::choice::<SwapInterval>(
            state,
            tr!("opengl swap interval"),
            client.option("opengl-swap-interval"),
        )
        .disabled_when(metal),
    );
    rows.push(
        rows::choice::<VirtualDesktop>(
            state,
            tr!("virtual desktop"),
            client.option("virtual-desktop"),
        )
        .hint(tr!(
            "shows every window inside one, which can be slower. only with vulkan"
        ))
        .disabled_when(!metal),
    );
    rows.push(
        rows::toggle(state, tr!("run under x11"), client.option("use-x11"))
            .hint(tr!("uses x11 instead of wayland"))
            .disabled_when(!x11_is_available()),
    );
    if client == Client::Player {
        rows.push(fps_limit(state));
    }
    rows.push(refresh_rate(state, client));
    rows.push(rows::toggle(
        state,
        tr!("mangohud overlay"),
        client.option("mangohud"),
    ));
    rows.push(cpu_core_limit(state, client));
    rows.push(rows::number(
        state,
        tr!("video memory"),
        client.option("video-memory-mb"),
        Count {
            range: 0..=MAX_VIDEO_MEMORY_MB,
            step: VIDEO_MEMORY_STEP_MB,
            zero_means: tr!("detect"),
            suffix: " mb",
        },
    ));
    rows
}

fn cpu_core_limit(state: &AppState, client: Client) -> Row {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    rows::number(
        state,
        tr!("limit cpu cores"),
        client.option("cpu-core-limit"),
        Count {
            range: 0..=cores,
            step: 1,
            zero_means: tr!("off"),
            suffix: "",
        },
    )
}

fn input(state: &AppState, client: Client) -> Vec<Row> {
    let mut rows = vec![rows::choice::<TitleBar>(
        state,
        tr!("title bar"),
        client.option("title-bar"),
    )];
    rows.push(rows::toggle(
        state,
        tr!("show the menu bar"),
        client.option("show-menu-bar"),
    ));
    rows.push(rows::choice::<CommandKey>(
        state,
        tr!("command key"),
        client.option("command-key"),
    ));
    rows.push(
        rows::toggle(
            state,
            tr!("ctrl for editing shortcuts"),
            client.option("ctrl-for-edit-shortcuts"),
        )
        .disabled_when(
            state.property::<CommandKey>(client.option("command-key")) == CommandKey::Ctrl,
        ),
    );
    rows.push(rows::toggle(
        state,
        tr!("plain ctrl+click"),
        client.option("plain-ctrl-click"),
    ));
    if client == Client::Player {
        rows.push(
            rows::toggle(
                state,
                tr!("open web pages in a separate window"),
                "web-window",
            )
            .disabled_when(!backend::web_window_is_installed()),
        );
    }
    rows.push(rows::toggle(
        state,
        tr!("force web page compositing"),
        client.option("web-compositing"),
    ));
    rows
}

fn language(state: &AppState) -> Row {
    let languages = languages();
    let codes: Vec<&str> = std::iter::once(SYSTEM_LANGUAGE)
        .chain(languages.iter().map(|language| language.code))
        .collect();
    let chosen = state.language();
    let name = languages
        .iter()
        .find(|language| language.code == chosen)
        .map_or(tr!("same as your system"), |language| language.name);
    Row::adjustable(
        tr!("language"),
        name.to_lowercase(),
        move |state, direction| {
            let position = codes.iter().position(|code| *code == state.language());
            state.set_language(codes[cycled_index(codes.len(), position, direction)]);
        },
    )
}

fn interface(state: &AppState) -> Row {
    let (label, value, target, message) = match state.interface() {
        Interface::Terminal => (
            tr!("use the graphical interface"),
            tr!("the shortcut opens the terminal"),
            Interface::Graphical,
            tr!(
                "switch back to the graphical launcher? your quadra shortcut will open the window again."
            ),
        ),
        Interface::Graphical => (
            tr!("use tui launcher"),
            tr!("the shortcut opens the window"),
            Interface::Terminal,
            tr!(
                "use the tui launcher? your quadra shortcut will open it in a terminal, and you can switch back here."
            ),
        ),
    };
    let can_change = backend::interface_can_be_changed();
    let value = if can_change {
        value
    } else {
        tr!("not available in the flatpak")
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

fn fps_limit(state: &AppState) -> Row {
    let (value, initial) = match state.fps_limit(state.runtime()) {
        FpsLimit::Default => (tr!("default").to_owned(), String::new()),
        FpsLimit::At(rate) => (rate.to_string(), rate.to_string()),
        FpsLimit::Different => (tr!("different").to_owned(), String::new()),
    };
    Row::editable(
        tr!("fps limit"),
        value,
        tr!("fps limit (empty for the default)"),
        initial,
        |state, _, text| {
            let limit = FpsLimit::from_text(text)
                .ok_or_else(|| tr!("enter a whole number from 1 to 2147483647").to_owned())?;
            backend::set_fps_limit(state, state.runtime(), limit);
            Ok(())
        },
    )
    .hint(match state.runtime() {
        Runtime::Rosemary => {
            tr!("sets the refresh rate below and roblox's frame rate limit together")
        }
        Runtime::Tetra => tr!("empty follows your monitor"),
    })
    .disabled_when(!state.fps_limit_can_be_changed(state.runtime()))
}

fn refresh_rate(state: &AppState, client: Client) -> Row {
    let property = client.option("refresh-rate");
    let rate: u32 = state.property(property);
    let value = if rate == 0 {
        tr!("the monitor's").to_owned()
    } else {
        format!("{rate} hz")
    };
    let initial = if rate == 0 {
        String::new()
    } else {
        rate.to_string()
    };
    Row::editable(
        tr!("refresh rate"),
        value,
        tr!("refresh rate in hz (empty for the monitor's)"),
        initial,
        move |state, _, text| {
            let text = text.trim();
            let rate: u32 = if text.is_empty() {
                0
            } else {
                text.parse()
                    .map_err(|_| tr!("enter a whole number of hz").to_owned())?
            };
            state.set_property(property, rate);
            Ok(())
        },
    )
    .hint(tr!("the refresh rate roblox is told the display has"))
}

fn account(state: &AppState) -> Row {
    let value = if state.signed_in() {
        tr!("signed in")
    } else {
        tr!("not signed in")
    };
    Row::action(
        tr!("sign out of roblox"),
        value,
        Some(tr!("sign out of roblox? quadra deletes the saved session.")),
        |state, _| backend::sign_out(state),
    )
    .disabled_when(!state.signed_in() || state.running())
}

fn mods(state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header(tr!("sounds"))];
    rows.push(rows::choice::<DeathSound>(
        state,
        tr!("death sound"),
        "death-sound",
    ));
    if state.death_sound() == DeathSound::Custom {
        rows.push(rows::path(
            state,
            tr!("custom death sound"),
            "custom-death-sound",
        ));
    }
    rows.push(rows::toggle(
        state,
        tr!("classic movement sounds"),
        "old-character-sounds",
    ));

    rows.push(Row::header(tr!("cursors")));
    rows.push(rows::choice::<CursorStyle>(
        state,
        tr!("cursor style"),
        "cursor-style",
    ));
    if state.cursor_style() == CursorStyle::Custom {
        rows.push(rows::path(state, tr!("custom cursor"), "custom-cursor"));
    }

    rows.push(Row::header(tr!("typography")));
    rows.push(rows::choice::<FontStyle>(state, tr!("font"), "font-style"));
    if state.font_style() == FontStyle::Custom {
        rows.push(rows::path(state, tr!("custom font"), "custom-font"));
    }

    rows.push(Row::header(tr!("user modifications")));
    rows.push(rows::toggle(
        state,
        tr!("use the modifications folder"),
        "custom-mods",
    ));
    rows.push(Row::action(
        tr!("show the modifications folder"),
        "",
        None,
        |_, notices| match backend::mods_folder() {
            Ok(directory) => notices.say(tr!(
                "drop files in {directory}",
                directory = directory.display()
            )),
            Err(error) => notices.say(tr!(
                "couldn't open the modifications folder: {error}",
                error = error
            )),
        },
    ));

    let set_aside = backend::disabled_mods();
    if !set_aside.is_empty() {
        rows.push(Row::header(tr!("set aside by the crash guard")));
        for unit in set_aside {
            let name = unit.clone();
            rows.push(Row::action(
                "re-enable",
                unit.to_lowercase(),
                None,
                move |_, notices| {
                    if let Err(error) = backend::enable_mod(&name) {
                        notices.say(tr!(
                            "couldn't re-enable {name}: {error}",
                            name = name,
                            error = error
                        ));
                    }
                },
            ));
        }
    }
    rows
}

fn studio(state: &AppState) -> Vec<Row> {
    let mut rows = vec![
        Row::header(tr!("roblox studio")),
        rows::pick_runner(
            state,
            tr!("runner"),
            "studio-runner",
            "available-studio-runners",
        ),
        Row::info(
            tr!("mcp server command"),
            backend::studio_mcp_command_line().unwrap_or_else(|error| error.to_string()),
        ),
        Row::header(tr!("launch wrapper")),
        launch_wrapper(state, "studio-launch-wrapper"),
        Row::header(tr!("environment variables")),
        Row::page(
            tr!("environment variables"),
            count_text(state, "studio-environment-variables"),
            Page::StudioEnvironment,
        ),
        Row::header(tr!("custom flags")),
        Row::page(
            tr!("custom fastflags"),
            flag_count(state, "studio-fast-flags", false),
            Page::StudioFlags,
        ),
    ];
    rows.push(Row::header(tr!("graphics")));
    rows.extend(shared_or_own(
        state,
        ClientOptions::Graphics,
        tr!("graphics same as roblox"),
        graphics,
    ));
    rows.push(Row::header(tr!("input and windows")));
    rows.extend(shared_or_own(
        state,
        ClientOptions::Input,
        tr!("input same as roblox"),
        input,
    ));
    rows
}

fn shared_or_own(
    state: &AppState,
    options: ClientOptions,
    label: &str,
    own: fn(&AppState, Client) -> Vec<Row>,
) -> Vec<Row> {
    let shared = options.shared_with_studio();
    let mut rows = vec![rows::toggle(state, label, shared)];
    if !state.property::<bool>(shared) {
        rows.extend(own(state, Client::Studio));
    }
    rows
}

fn count_text(state: &AppState, property: &str) -> String {
    let variables = state.property::<crate::state::EnvironmentVariables>(property);
    tr!("{count} set", count = variables.0.len())
}

fn flag_count(state: &AppState, property: &str, hide_allowlisted: bool) -> String {
    let flags = state.property::<FastFlags>(property);
    let count = flags
        .0
        .keys()
        .filter(|name| {
            !(hide_allowlisted && crate::components::fast_flag_allowlist::is_listed(name))
        })
        .count();
    tr!("{count} set", count = count)
}

fn launch_wrapper(state: &AppState, property: &'static str) -> Row {
    let current = state.property::<String>(property);
    let value = if current.is_empty() {
        tr!("none").to_owned()
    } else {
        current.clone()
    };
    Row::editable(
        tr!("launch wrapper"),
        value,
        tr!("launch wrapper, like gamemoderun or gamescope -f --"),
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
    .hint(tr!("programs that start roblox, they can be chained"))
}

fn integration(_state: &AppState) -> Vec<Row> {
    let mut rows = vec![Row::header(tr!("app menu"))];
    for shortcut in Shortcut::ALL {
        let entry = shortcut.entry();
        let present = backend::has_shortcut(shortcut);
        rows.push(Row::adjustable(
            &entry.name.to_lowercase(),
            if present {
                tr!("added")
            } else {
                tr!("not added")
            },
            move |state, _| {
                if backend::has_shortcut(shortcut) {
                    backend::remove_shortcut(state, shortcut);
                } else {
                    backend::add_shortcut(state, shortcut);
                }
            },
        ));
    }
    rows.push(Row::header(tr!("links and files")));
    for handler in Handler::ALL {
        let enabled = backend::handler_is_enabled(handler);
        rows.push(
            Row::adjustable(
                &handler.title().to_lowercase(),
                if enabled { tr!("on") } else { tr!("off") },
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
        Row::header(tr!("advanced settings")),
        Row::info(
            tr!("warning"),
            tr!("these can break quadra or roblox if misconfigured"),
        ),
        Row::header(tr!("launch wrapper")),
        launch_wrapper(state, "launch-wrapper"),
        Row::header(tr!("environment variables")),
        Row::page(
            tr!("environment variables"),
            count_text(state, "environment-variables"),
            Page::PlayerEnvironment,
        ),
    ];
    if state.runtime() == Runtime::Tetra {
        return rows;
    }
    for category in ALLOWLIST {
        rows.push(Row::header(&format!(
            "fastflags: {}",
            crate::i18n::translate(category.title).to_lowercase()
        )));
        for flag in category.flags {
            rows.push(allowlisted_flag(state, flag));
        }
    }
    rows.push(Row::header(tr!("custom flags")));
    rows.push(Row::page(
        tr!("custom fastflags"),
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
            Self::Default => tr!("default"),
            Self::On => tr!("on"),
            Self::Off => tr!("off"),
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
        .map_err(|_| tr!("enter a whole number, or leave it empty for the default").to_owned())
}

fn set_flag(state: &AppState, name: &str, value: Option<FastFlagValue>) {
    state.set_fast_flags(state.fast_flags().with(name, value));
}

fn allowlisted_flag(state: &AppState, flag: &'static AllowlistedFlag) -> Row {
    let current = state.fast_flags().get(flag.name);
    let title = crate::i18n::translate(flag.title).to_lowercase();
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
                _ => (tr!("default").to_owned(), String::new()),
            };
            Row::editable(
                &title,
                value,
                &tr!("{title} (empty for the default)", title = title),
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
    use gtk::glib;

    fn state() -> AppState {
        glib::Object::new()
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
                let names_a_flag = crate::components::fast_flag_allowlist::is_listed(&row.hint);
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
            "fps limit",
            "refresh rate",
            "mangohud overlay",
            "title bar",
            "show the menu bar",
            "command key",
            "ctrl for editing shortcuts",
            "plain ctrl+click",
            "open web pages in a separate window",
            "force web page compositing",
            "close roblox after leaving a game",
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
    fn studio_shows_its_own_options_once_they_are_not_shared() {
        let state = state();
        let has_renderer = || {
            rows(&state, Category::Studio)
                .iter()
                .any(|row| row.label == "renderer")
        };
        state.set_studio_shares_graphics(true);
        assert!(!has_renderer());
        state.set_studio_shares_graphics(false);
        assert!(has_renderer());
    }

    #[test]
    fn studio_changes_its_own_command_key() {
        let state = state();
        state.set_studio_shares_input(false);
        let before = (state.command_key(), state.studio_command_key());
        let rows = rows(&state, Category::Studio);
        let row = rows.iter().find(|row| row.label == "command key").unwrap();
        row.adjust.as_ref().unwrap()(&state, 1);
        assert_eq!(state.command_key(), before.0);
        assert_ne!(state.studio_command_key(), before.1);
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
