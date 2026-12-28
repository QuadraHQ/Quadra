mod account;
mod advanced;
pub mod appearance;
mod bound_rows;
mod butter_access;
mod controller_access;
mod custom_flags;
mod discord_access;
mod environment_variables;
pub mod fast_flag_allowlist;
mod fast_flags;
mod general;
mod integration;
mod interface;
mod launch_wrapper;
mod mangohud;
mod mods;
mod network;
mod privacy;
pub mod roblox_settings;
pub mod rosemary;
mod rosemary_options;
mod session;
mod studio;
mod support;
mod updates;

use crate::backend::{self, Handler, Shortcut};
use crate::components::file_dialog;
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{MAXIMUM_CONTENT_WIDTH, caption, page, searching};
use crate::components::style::{self, Look};
use crate::quadra::Message;
use crate::state::{AppState, Client, PerClient};
use crate::utils::is_running_in_flatpak;
use bound_rows::keep_named_choice_valid;
use custom_flags::CustomFlags;
use environment_variables::EnvironmentVariableRows;
use iced::widget::{button, column, container, responsive, row, scrollable, text, text_input};
use iced::{Element, Length, Task};
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

pub use custom_flags::{EXPORT_FILE_NAME, export_dialog, import_flags, save_exported};

const SIDEBAR_WIDTH: f32 = 176.0;
const SIDEBAR_FITS_FROM: f32 = 640.0;
pub const SEARCH_FIELD: &str = "settings-search";
const SCROLLER: &str = "settings-scroller";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    General,
    Rosemary,
    Roblox,
    Mods,
    Studio,
    Integration,
    Advanced,
}

impl Tab {
    const ALL: [Self; 7] = [
        Self::General,
        Self::Rosemary,
        Self::Roblox,
        Self::Mods,
        Self::Studio,
        Self::Integration,
        Self::Advanced,
    ];

    fn symbol(self) -> Symbol {
        match self {
            Self::General => Symbol::Settings,
            Self::Rosemary => Symbol::Package,
            Self::Roblox => Symbol::Display,
            Self::Mods => Symbol::Puzzle,
            Self::Studio => Symbol::Tools,
            Self::Integration => Symbol::Grid,
            Self::Advanced => Symbol::Sliders,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Rosemary => "Rosemary",
            Self::Roblox => "Roblox",
            Self::Mods => "Mods",
            Self::Studio => "Studio",
            Self::Integration => "Integration",
            Self::Advanced => "Advanced",
        }
    }

    fn is_shown(self, state: &AppState) -> bool {
        match self {
            Self::General | Self::Rosemary | Self::Roblox | Self::Mods | Self::Studio => true,
            Self::Integration => !is_running_in_flatpak(),
            Self::Advanced => state.advanced_settings_visible(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    ShowTab(Tab),
    DiscordPresenceToggled(bool),
    MangoHudToggled(bool),
    LaunchWrapperChanged(Client, String),
    RefreshRateChanged(String),
    NumberFlagChanged(&'static str, String),
    CustomFlag(Client, custom_flags::CustomFlagMessage),
    EnvironmentVariable(Client, environment_variables::VariableMessage),
    PickRunner,
    RunnerPicked(Option<PathBuf>),
    ClearCache,
    ReenableMod(String),
    ToggleShortcut(Shortcut),
    ToggleHandler(Handler, bool),
    ControllerAccessToggled(bool),
    Roblox(roblox_settings::RobloxMessage),
    PrefixNameChanged(String),
    MoveTuningVariables,
    CreatePrefix,
    ImportTheme,
    ThemeFilePicked(Option<PathBuf>),
    RemoveTheme(String),
    ImportFont,
    FontFilePicked(Option<PathBuf>),
    RemoveFont(String),
    AccentEdited(String),
    AnimationColorEdited(usize, String),
    Search(String),
}

pub struct Settings {
    tab: Tab,
    search: String,
    custom_flags: PerClient<CustomFlags>,
    variables: PerClient<EnvironmentVariableRows>,
    invalid_numbers: HashMap<&'static str, String>,
    invalid_refresh_rate: Option<String>,
    launch_wrapper_problems: PerClient<Option<String>>,
    cleared_cache_bytes: Rc<Cell<Option<u64>>>,
    set_aside_mods: Vec<String>,
    mod_problems: HashMap<String, String>,
    added_shortcuts: Vec<Shortcut>,
    enabled_handlers: Vec<Handler>,
    butter_access_command: Option<String>,
    allows_controllers: bool,
    has_web_window: bool,
    has_listed_gpus: bool,
    new_prefix_name: String,
    roblox_editing: roblox_settings::Editing,
}

impl Settings {
    pub fn new(state: &AppState) -> Self {
        Self {
            tab: Tab::default(),
            search: String::new(),
            custom_flags: PerClient::new(|client| CustomFlags::from_state(state, client)),
            variables: PerClient::new(|client| EnvironmentVariableRows::from_state(state, client)),
            invalid_numbers: HashMap::new(),
            invalid_refresh_rate: None,
            launch_wrapper_problems: PerClient::new(|client| {
                backend::launch_wrapper_problem(&state.launch_wrapper_of(client))
            }),
            cleared_cache_bytes: Rc::default(),
            set_aside_mods: Vec::new(),
            mod_problems: HashMap::new(),
            added_shortcuts: Vec::new(),
            enabled_handlers: Vec::new(),
            butter_access_command: backend::missing_butter_access(),
            allows_controllers: backend::controller_access_is_granted(),
            has_web_window: backend::web_window_is_installed(),
            has_listed_gpus: false,
            new_prefix_name: String::new(),
            roblox_editing: roblox_settings::Editing::default(),
        }
    }

    pub fn reload_custom_flags(&mut self, state: &AppState, client: Client) {
        *self.custom_flags.of_mut(client) = CustomFlags::from_state(state, client);
    }

    pub fn shown(&mut self, state: &AppState) {
        if !self.has_listed_gpus {
            self.has_listed_gpus = true;
            backend::list_gpus(state);
        }
        self.refresh_tab(state, self.shown_tab(state));
    }

    fn refresh_tab(&mut self, state: &AppState, tab: Tab) {
        match tab {
            Tab::Rosemary => backend::load_rosemary_releases(state),
            Tab::Roblox => {
                self.roblox_editing = roblox_settings::Editing::default();
                backend::reload_roblox_settings(state);
            }
            Tab::Mods => self.refresh_set_aside_mods(),
            Tab::Integration => self.refresh_integration(),
            Tab::General | Tab::Studio | Tab::Advanced => {}
        }
    }

    fn shown_tab(&self, state: &AppState) -> Tab {
        if self.tab.is_shown(state) {
            self.tab
        } else {
            Tab::General
        }
    }

    pub fn update(&mut self, state: &AppState, message: SettingsMessage) -> Task<Message> {
        match message {
            SettingsMessage::Search(query) => self.search = query,
            SettingsMessage::ShowTab(tab) => {
                self.search.clear();
                self.tab = tab;
                self.refresh_tab(state, tab);
            }
            SettingsMessage::DiscordPresenceToggled(on) => {
                state.set_discord_rich_presence(on);
                if let Some(dialog) = on.then(discord_access::dialog_if_needed).flatten() {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::MangoHudToggled(on) => {
                state.set_mangohud(on);
                if on && let Some(dialog) = mangohud::dialog_if_needed() {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::LaunchWrapperChanged(client, wrapper) => {
                *self.launch_wrapper_problems.of_mut(client) =
                    backend::launch_wrapper_problem(&wrapper);
                state.set_launch_wrapper_of(client, wrapper);
            }
            SettingsMessage::RefreshRateChanged(text) => {
                match rosemary_options::refresh_rate_from_text(&text) {
                    Some(rate) => {
                        self.invalid_refresh_rate = None;
                        state.set_refresh_rate(rate);
                    }
                    None => self.invalid_refresh_rate = Some(text),
                }
            }
            SettingsMessage::NumberFlagChanged(name, text) => {
                fast_flags::number_changed(state, &mut self.invalid_numbers, name, text);
            }
            SettingsMessage::CustomFlag(client, message) => {
                return self.custom_flags.of_mut(client).update(state, message);
            }
            SettingsMessage::EnvironmentVariable(client, message) => {
                return self.variables.of_mut(client).update(state, message);
            }
            SettingsMessage::PickRunner => {
                return file_dialog::pick_file("Choose a Rosemary runner", &[])
                    .map(|chosen| Message::Settings(SettingsMessage::RunnerPicked(chosen)));
            }
            SettingsMessage::RunnerPicked(chosen) => {
                if let Some(executable) = chosen {
                    backend::use_custom_runner(state, &executable);
                }
            }
            SettingsMessage::ImportTheme => {
                return file_dialog::pick_file("Choose a CSS theme", &["css"])
                    .map(|chosen| Message::Settings(SettingsMessage::ThemeFilePicked(chosen)));
            }
            SettingsMessage::ThemeFilePicked(chosen) => {
                if let Some(file) = chosen {
                    backend::import_theme(state, &file);
                }
            }
            SettingsMessage::RemoveTheme(name) => backend::remove_theme(state, &name),
            SettingsMessage::ImportFont => {
                return file_dialog::pick_file("Choose a font", &["ttf", "otf"])
                    .map(|chosen| Message::Settings(SettingsMessage::FontFilePicked(chosen)));
            }
            SettingsMessage::FontFilePicked(chosen) => {
                if let Some(file) = chosen {
                    backend::import_font(state, &file);
                }
            }
            SettingsMessage::RemoveFont(family) => backend::remove_font(state, &family),
            SettingsMessage::AccentEdited(text) => state.set_accent_color(text.trim()),
            SettingsMessage::AnimationColorEdited(index, text) => {
                let mut colors = state.animation_colors();
                if colors.len() <= index {
                    colors.resize(index + 1, String::new());
                }
                colors[index] = text.trim().to_owned();
                while colors.last().is_some_and(String::is_empty) {
                    colors.pop();
                }
                state.set_animation_colors(colors);
            }
            SettingsMessage::ClearCache => {
                let cleared = self.cleared_cache_bytes.clone();
                backend::clear_roblox_cache(state, move |freed| cleared.set(Some(freed)));
            }
            SettingsMessage::ReenableMod(unit) => {
                match backend::enable_mod(&unit) {
                    Ok(()) => {
                        self.mod_problems.remove(&unit);
                    }
                    Err(error) => {
                        let problem = format!("Couldn't re-enable {unit}: {error}");
                        self.mod_problems.insert(unit, problem);
                    }
                }
                self.refresh_set_aside_mods();
            }
            SettingsMessage::ToggleShortcut(shortcut) => {
                if backend::has_shortcut(shortcut) {
                    backend::remove_shortcut(state, shortcut);
                } else {
                    backend::add_shortcut(state, shortcut);
                }
                self.refresh_integration();
            }
            SettingsMessage::ControllerAccessToggled(allow) => {
                self.allows_controllers = allow;
                if let Some(dialog) = controller_access::dialog_if_needed(allow) {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::Roblox(message) => self.roblox_editing.update(state, message),
            SettingsMessage::MoveTuningVariables => {
                backend::rosemary_tuning::move_variables_into_settings(state);
                *self.variables.of_mut(Client::Player) =
                    EnvironmentVariableRows::from_state(state, Client::Player);
            }
            SettingsMessage::PrefixNameChanged(name) => self.new_prefix_name = name,
            SettingsMessage::CreatePrefix => {
                match backend::create_prefix(state, &self.new_prefix_name) {
                    Ok(()) => self.new_prefix_name.clear(),
                    Err(problem) => state.report_error(&problem.to_string()),
                }
            }
            SettingsMessage::ToggleHandler(handler, enabled) => {
                if enabled != backend::handler_is_enabled(handler) {
                    backend::set_handler_enabled(state, handler, enabled);
                }
                self.refresh_integration();
            }
        }
        Task::none()
    }

    fn refresh_set_aside_mods(&mut self) {
        self.set_aside_mods = backend::disabled_mods();
    }

    fn refresh_integration(&mut self) {
        self.added_shortcuts = Shortcut::ALL
            .into_iter()
            .filter(|&shortcut| backend::has_shortcut(shortcut))
            .collect();
        self.enabled_handlers = Handler::ALL
            .into_iter()
            .filter(|&handler| backend::handler_is_enabled(handler))
            .collect();
    }

    pub fn view<'a>(&'a self, state: &AppState, look: Look) -> Element<'a, Message> {
        let state = state.clone();
        responsive(move |size| self.view_at(size.width, &state, look)).into()
    }

    fn view_at<'a>(&'a self, width: f32, state: &AppState, look: Look) -> Element<'a, Message> {
        let shown_tab = self.shown_tab(state);
        let is_searching = !self.search.trim().is_empty();
        let shown_tabs: Vec<Tab> = Tab::ALL
            .into_iter()
            .filter(|tab| tab.is_shown(state))
            .collect();
        let has_sidebar = width >= SIDEBAR_FITS_FROM;
        let tabs = shown_tabs.iter().map(|&tab| {
            let is_shown = tab == shown_tab && !is_searching;
            let color = if is_shown {
                look.selected_text()
            } else {
                look.text
            };
            let label = text(tab.title()).font(look.font).size(look.sized(13.0));
            let content = row![]
                .push(has_sidebar.then(|| icon::tinted(tab.symbol(), color)))
                .push(label)
                .spacing(10)
                .align_y(iced::Alignment::Center);
            button(content)
                .padding(if has_sidebar { [8, 12] } else { [5, 12] })
                .width(if has_sidebar {
                    Length::Fill
                } else {
                    Length::Shrink
                })
                .style(style::tab(look, is_shown))
                .on_press(Message::Settings(SettingsMessage::ShowTab(tab)))
                .into()
        });
        let tabs: Element<'a, Message> = if has_sidebar {
            scrollable(iced::widget::Column::with_children(tabs).spacing(4))
                .style(style::scrollbar(look))
                .into()
        } else {
            container(row(tabs).spacing(4).wrap())
                .padding(3)
                .style(style::card(look))
                .into()
        };
        let search = text_input("Search settings", &self.search)
            .id(SEARCH_FIELD)
            .font(look.font)
            .size(look.sized(13.0))
            .padding([6, 12])
            .style(style::input(look, true))
            .on_input(|query| Message::Settings(SettingsMessage::Search(query)));

        let sections = if is_searching {
            let (mut sections, found) = searching(&self.search, || {
                shown_tabs
                    .iter()
                    .flat_map(|&tab| self.sections_of(tab, state, look))
                    .collect::<Vec<_>>()
            });
            if !found {
                sections = vec![
                    container(caption(
                        look,
                        format!("No settings match “{}”", self.search.trim()),
                    ))
                    .center_x(Length::Fill)
                    .into(),
                ];
            }
            sections
        } else {
            self.sections_of(shown_tab, state, look)
        };

        let sections = scrollable(page(sections))
            .id(SCROLLER)
            .height(Length::Fill)
            .style(style::scrollbar(look));
        let in_content_width = |header: Element<'a, Message>| {
            container(
                container(header)
                    .max_width(MAXIMUM_CONTENT_WIDTH)
                    .padding(iced::padding::top(12).left(16).right(16)),
            )
            .center_x(Length::Fill)
        };

        if has_sidebar {
            row![
                container(tabs)
                    .width(SIDEBAR_WIDTH)
                    .padding(iced::padding::all(12).right(0)),
                column![in_content_width(search.into()), sections],
            ]
            .into()
        } else {
            let header = column![tabs, search].spacing(8);
            column![in_content_width(header.into()), sections].into()
        }
    }
}

impl Settings {
    fn sections_of<'a>(
        &'a self,
        tab: Tab,
        state: &AppState,
        look: Look,
    ) -> Vec<Element<'a, Message>> {
        match tab {
            Tab::General => general::general_section(self, state, look),
            Tab::Rosemary => rosemary::rosemary_section(self, state, look),
            Tab::Roblox => {
                roblox_settings::roblox_settings_section(&self.roblox_editing, state, look)
            }
            Tab::Mods => mods::mods_section(self, state, look),
            Tab::Studio => studio::studio_section(self, state, look),
            Tab::Integration => integration::integration_section(self, look),
            Tab::Advanced => advanced::advanced_section(self, state, look),
        }
    }
}

pub fn keep_choices_valid(state: &AppState) {
    keep_named_choice_valid(
        state,
        "available-runners",
        AppState::available_runners,
        AppState::runner,
        |state, runner| state.set_runner(runner),
    );
    keep_named_choice_valid(
        state,
        "available-studio-runners",
        AppState::available_studio_runners,
        AppState::studio_runner,
        |state, runner| state.set_studio_runner(runner),
    );
    keep_named_choice_valid(
        state,
        "available-gpus",
        AppState::available_gpus,
        AppState::gpu,
        |state, gpu| state.set_gpu(gpu),
    );
}
