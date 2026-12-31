mod account;
mod advanced;
pub mod appearance;
mod bound_rows;
mod butter_access;
mod colors;
mod controller_access;
mod custom_flags;
mod discord_access;
mod environment_variables;
pub mod fast_flag_allowlist;
mod fast_flags;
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
mod system;
mod updates;

use crate::backend::{self, Handler, Importing, Shortcut, loadouts};
use crate::components::boxes::{Part, alternating, grid, halves, page_padding, whole};
use crate::components::choices::{Arrows, Item, choices};
use crate::components::color_choice;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::dialog::{Alert, Response};
use crate::components::file_dialog;
use crate::components::finder::{Entry, Group};
use crate::components::icon::Symbol;
use crate::components::motion::{SHORT, key_of};
use crate::components::palette;
use crate::components::preferences::{self, quiet_button};
use crate::components::preferences::{
    is_listing, is_searching, listed_rows, page_title, searching, symbol_button,
};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, Page};
use crate::state::{AppState, Client, PerClient};
use crate::utils::random_number;
pub use bound_rows::TYPED_NUMBER;
use bound_rows::keep_named_choice_valid;
use custom_flags::CustomFlags;
use environment_variables::EnvironmentVariableRows;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Column, container, operation, row, scrollable};
use iced::{Element, Length, Task};
use rosemary::loadouts::{self as loadouts_group, loadout_group};
use rosemary::tuning;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

pub use custom_flags::{EXPORT_FILE_NAME, export_dialog, import_flags, save_exported};

const LISTING_WIDTH: f32 = 1200.0;
const GRAPHICS_FOLD: &str = "More graphics settings";
const PROCESSOR_FOLD: &str = "Processor, for experts";
const SPEED_FOLD: &str = "More speed settings";
const SLIDERS_FIT_BESIDE_TEXT_FROM: f32 = 760.0;
const HEADER_FITS_TABS_FROM: f32 = 800.0;
const SCROLLER: &str = "settings-scroller";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    Graphics,
    Speed,
    Mods,
    Roblox,
    Studio,
    Colors,
    Layout,
    Background,
    Rosemary,
    System,
    Advanced,
}

impl Tab {
    const ALL: [Self; 11] = [
        Self::Graphics,
        Self::Speed,
        Self::Mods,
        Self::Roblox,
        Self::Studio,
        Self::Colors,
        Self::Layout,
        Self::Background,
        Self::Rosemary,
        Self::System,
        Self::Advanced,
    ];

    fn page(self) -> Page {
        match self {
            Self::Graphics | Self::Speed | Self::Mods | Self::Roblox | Self::Studio => Page::Tune,
            Self::Colors | Self::Layout | Self::Background => Page::Theme,
            Self::Rosemary | Self::System | Self::Advanced => Page::Settings,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Graphics => "Graphics",
            Self::Speed => "Speed",
            Self::Mods => "Mods",
            Self::Roblox => "Roblox",
            Self::Studio => "Studio",
            Self::Colors => "Colours",
            Self::Layout => "Layout",
            Self::Background => "Background",
            Self::Rosemary => "Rosemary",
            Self::System => "System",
            Self::Advanced => "Advanced",
        }
    }

    fn is_shown(self, state: &AppState) -> bool {
        self != Self::Advanced || state.advanced_settings_visible()
    }

    fn own_properties(self) -> &'static [&'static str] {
        match self {
            Self::Graphics => &[
                "smooth_edges",
                "corner_shadows",
                "lamp_shadows",
                "sun_shadows",
                "shine",
                "lamp_glow",
                "render_scale",
                "upscaler",
                "smooth_motion",
                "dlss_directory",
                "rays",
                "ray_light",
                "light_bounces",
                "auto_quality",
                "world_scale",
                "least_graphics",
                "shadow_every",
                "reflection_every",
                "motion_blur",
                "shadow_sharpness",
                "cloud_detail",
                "hdr_peak",
                "materials_directory",
                "photo_directory",
                "dlss5_directory",
                "renderer",
                "gpu",
                "presentation_mode",
                "display_sync",
                "fast_color_blending",
                "opengl_swap_interval",
                "refresh_rate",
                "mangohud",
                "loadout",
            ],
            Self::Speed => &[
                "late_warp",
                "late_warp_ahead",
                "reflex",
                "reflex_fps",
                "tick_fps",
                "mouse_smooth",
                "tick_on_input",
                "tick_on_server",
                "frame_generation",
                "main_thread_core",
                "spare_cpus",
                "lock_spins",
                "huge_pages",
                "background_fps",
                "confine_pointer",
                "dead_flags",
                "title_bar",
                "show_menu_bar",
                "command_key",
                "ctrl_for_edit_shortcuts",
                "plain_ctrl_click",
                "web_window",
                "web_compositing",
                "loadout",
            ],
            Self::Mods => &[
                "death_sound",
                "custom_death_sound",
                "old_character_sounds",
                "cursor_style",
                "custom_cursor",
                "font_style",
                "custom_font",
                "icon_color",
                "quadra_logo_in_roblox",
                "custom_mods",
            ],
            Self::Colors => &[
                "adaptive",
                "theme",
                "imported_theme",
                "theme_follows_system",
                "background_color",
                "panel_color",
                "accent_color",
                "day_theme",
                "night_theme",
            ],
            Self::Layout => &[
                "ui_font",
                "text_size",
                "corners",
                "spacing",
                "depth",
                "bar_place",
                "system_title_bar",
                "play_backdrop",
                "show_recent_games",
                "show_loadouts",
                "get_game_art",
            ],
            Self::Background => &[
                "background_animation",
                "animation_colors",
                "background_picture",
                "background_dimming",
                "animations",
                "cursor_effect",
                "cursor_effect_size",
                "grid_bulge",
            ],
            Self::Roblox | Self::Studio | Self::Rosemary | Self::System | Self::Advanced => &[],
        }
    }

    fn shown_on(page: Page, state: &AppState) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |tab| tab.page() == page && tab.is_shown(state))
    }
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    ShowTab(Tab),
    ToggleFold(&'static str),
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
    NameTyped(String),
    CancelNaming,
    FocusName(&'static str),
    NameTheme,
    ShowOlderVersions,
    CancelNamingTheme,
    NameNewLoadout,
    SaveName,
    RenameLoadout(String),
    CreatePrefix,
    ImportTheme,
    CopyTheme(PathBuf, Importing),
    ThemeFilePicked(Option<PathBuf>),
    RemoveTheme(String),
    ImportFont,
    FontFilePicked(Option<PathBuf>),
    RemoveFont(String),
    PasteColors,
    ColorsPasted(Option<String>),
    ShuffleColors,
    ThemeNameChanged(String),
    SaveTheme,
    PutBack(Tab),
    AnimationColorEdited(usize, String),
    ShowSetting(Tab, String),
    ShowWholeTab,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Naming {
    New,
    Rename(String),
}

pub struct Settings {
    tune_tab: Tab,
    theme_tab: Tab,
    settings_tab: Tab,
    open_folds: HashSet<&'static str>,
    shown_setting: Option<(Tab, String)>,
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
    theme_name: String,
    naming: Option<Naming>,
    typed_name: String,
    is_naming_theme: bool,
    shows_older_versions: bool,
    naming_problem: Option<&'static str>,
    color_code_problem: Option<&'static str>,
    roblox_editing: roblox_settings::Editing,
}

impl Settings {
    pub fn new(state: &AppState) -> Self {
        Self {
            tune_tab: Tab::Graphics,
            theme_tab: Tab::Colors,
            settings_tab: Tab::Rosemary,
            open_folds: HashSet::new(),
            shown_setting: None,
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
            theme_name: String::new(),
            naming: None,
            typed_name: String::new(),
            is_naming_theme: false,
            shows_older_versions: false,
            naming_problem: None,
            color_code_problem: None,
            roblox_editing: roblox_settings::Editing::default(),
        }
    }

    pub fn reload_custom_flags(&mut self, state: &AppState, client: Client) {
        *self.custom_flags.of_mut(client) = CustomFlags::from_state(state, client);
    }

    pub fn shown(&mut self, state: &AppState, page: Page) {
        if !self.has_listed_gpus {
            self.has_listed_gpus = true;
            backend::list_gpus(state);
        }
        self.refresh_tab(state, self.open_tab(state, page));
    }

    fn refresh_tab(&mut self, state: &AppState, tab: Tab) {
        match tab {
            Tab::Rosemary => backend::load_rosemary_releases(state),
            Tab::Roblox => {
                self.roblox_editing = roblox_settings::Editing::default();
                backend::reload_roblox_settings(state);
            }
            Tab::Mods => self.refresh_set_aside_mods(),
            Tab::System => self.refresh_integration(),
            Tab::Graphics
            | Tab::Speed
            | Tab::Studio
            | Tab::Colors
            | Tab::Layout
            | Tab::Background
            | Tab::Advanced => {}
        }
    }

    fn open_tab(&self, state: &AppState, page: Page) -> Tab {
        let tab = match page {
            Page::Theme => self.theme_tab,
            Page::Settings => self.settings_tab,
            Page::Play | Page::Games | Page::Tune => self.tune_tab,
        };
        if tab.is_shown(state) {
            tab
        } else {
            Tab::System
        }
    }

    pub fn shown_key(&self, state: &AppState, page: Page) -> u64 {
        key_of((self.open_tab(state, page), self.shown_setting.is_some()))
    }

    fn open(&mut self, tab: Tab) {
        match tab.page() {
            Page::Theme => self.theme_tab = tab,
            Page::Settings => self.settings_tab = tab,
            Page::Play | Page::Games | Page::Tune => self.tune_tab = tab,
        }
    }

    pub fn show_whole_tab(&mut self) {
        self.shown_setting = None;
    }

    pub fn update(&mut self, state: &AppState, message: SettingsMessage) -> Task<Message> {
        self.color_code_problem = None;
        match message {
            SettingsMessage::ShowSetting(tab, words) => {
                self.open(tab);
                self.shown_setting = Some((tab, words));
                return Task::done(Message::ShowFoundSetting(tab.page()));
            }
            SettingsMessage::ShowWholeTab => self.show_whole_tab(),
            SettingsMessage::ShowTab(tab) => {
                self.shown_setting = None;
                self.open(tab);
                self.refresh_tab(state, tab);
            }
            SettingsMessage::ToggleFold(label) => {
                if !self.open_folds.remove(label) {
                    self.open_folds.insert(label);
                }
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
                    return import_theme(state, file);
                }
            }
            SettingsMessage::CopyTheme(file, importing) => {
                backend::import_theme(state, &file, &importing);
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
            SettingsMessage::PasteColors => {
                return iced::clipboard::read()
                    .map(|text| Message::Settings(SettingsMessage::ColorsPasted(text)));
            }
            SettingsMessage::ColorsPasted(text) => {
                match text.as_deref().and_then(palette::from_code) {
                    Some(colors) => color_choice::change(state, |_| colors),
                    None => {
                        self.color_code_problem =
                            Some("What you copied doesn't have three colours, like #0f1117");
                    }
                }
            }
            SettingsMessage::ShuffleColors => {
                color_choice::change(state, |_| palette::shuffled(random_number()));
            }
            SettingsMessage::ThemeNameChanged(name) => self.theme_name = name,
            SettingsMessage::SaveTheme => {
                let name = self.theme_name.trim().to_owned();
                if !name.is_empty() {
                    backend::save_theme(state, &name, &Look::of(state));
                    self.theme_name.clear();
                    self.is_naming_theme = false;
                }
            }
            SettingsMessage::PutBack(tab) => {
                self.invalid_refresh_rate = None;
                if tab == Tab::Colors {
                    color_choice::put_back(state, tab.own_properties());
                } else {
                    state.put_back(tab.own_properties());
                }
            }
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
            SettingsMessage::MoveTuningVariables => self.move_tuning_variables(state),
            SettingsMessage::NameTyped(name) => {
                self.typed_name = name;
                self.naming_problem = None;
            }
            SettingsMessage::NameNewLoadout => {
                self.open(Tab::Graphics);
                self.shown_setting = None;
                self.start_naming(Naming::New, String::new());
                return Task::batch([
                    Task::done(Message::ShowPage(Page::Tune)),
                    focus_soon(loadouts_group::NAME_FIELD),
                ]);
            }
            SettingsMessage::RenameLoadout(name) => {
                self.start_naming(Naming::Rename(name.clone()), name);
                return focus_soon(loadouts_group::NAME_FIELD);
            }
            SettingsMessage::FocusName(field) => {
                return operation::focus(field).chain(crate::components::focus::reveal_focus());
            }
            SettingsMessage::CancelNaming => self.naming = None,
            SettingsMessage::SaveName => {
                let saved = match &self.naming {
                    Some(Naming::Rename(old)) => loadouts::rename(state, old, &self.typed_name),
                    _ => loadouts::save_as_new(state, &self.typed_name),
                };
                self.naming_problem = saved.err();
                if self.naming_problem.is_none() {
                    self.naming = None;
                }
            }
            SettingsMessage::ShowOlderVersions => self.shows_older_versions = true,
            SettingsMessage::NameTheme => {
                self.is_naming_theme = true;
                return focus_soon(colors::NAME_FIELD);
            }
            SettingsMessage::CancelNamingTheme => self.is_naming_theme = false,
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

    fn move_tuning_variables(&mut self, state: &AppState) {
        backend::rosemary_tuning::move_variables_into_settings(state);
        *self.variables.of_mut(Client::Player) =
            EnvironmentVariableRows::from_state(state, Client::Player);
    }

    fn start_naming(&mut self, naming: Naming, name: String) {
        self.naming = Some(naming);
        self.typed_name = name;
        self.naming_problem = None;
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

    pub fn view<'a>(
        &'a self,
        state: &AppState,
        look: Look,
        page: Page,
        width: f32,
    ) -> (Element<'a, Message>, Element<'a, Message>) {
        let look = Look {
            is_narrow: !look.fits(width, SLIDERS_FIT_BESIDE_TEXT_FROM),
            ..look
        };
        let open_tab = self.open_tab(state, page);
        let shown_setting = self
            .shown_setting
            .as_ref()
            .filter(|(tab, _)| *tab == open_tab)
            .map(|(_, words)| words.as_str());
        let tabs = Tab::shown_on(page, state).map(|tab| {
            let is_open = tab == open_tab;
            preferences::tab(look, tab.title(), is_open)
                .on_press(Message::Settings(SettingsMessage::ShowTab(tab)))
                .into()
        });
        let tabs = row(tabs).spacing(4);
        let items = Tab::shown_on(page, state)
            .enumerate()
            .map(|(position, tab)| {
                Item::nth(position, Message::Settings(SettingsMessage::ShowTab(tab)))
            })
            .collect();
        let chosen = Tab::shown_on(page, state).position(|tab| tab == open_tab);
        let grouped = |tabs: Element<'a, Message>| {
            Element::from(
                choices(look, tabs, items, chosen, Arrows::Choose).highlight_slides(SHORT),
            )
        };
        let parts = match shown_setting {
            Some(words) => {
                let (mut parts, _) =
                    searching(words, || self.parts_of(open_tab, state, look, width));
                let whole_tab = symbol_button(
                    look,
                    Symbol::Undo,
                    format!("Show all of {}", open_tab.title()),
                    Emphasis::Normal,
                )
                .on_press(Message::Settings(SettingsMessage::ShowWholeTab));
                parts.insert(0, whole(whole_tab));
                parts
            }
            None => self.parts_of(open_tab, state, look, width),
        };

        let fits_tabs = look.fits(width, HEADER_FITS_TABS_FROM);
        let (header_tabs, tabs_below) = if fits_tabs {
            (Some(grouped(tabs.into())), None)
        } else {
            (
                None,
                Some(
                    scrollable(grouped(tabs.into()))
                        .direction(Direction::Horizontal(Scrollbar::hidden())),
                ),
            )
        };
        let header = row![page_title(look, page)]
            .push(header_tabs)
            .spacing(16)
            .align_y(iced::Alignment::Center);
        let content = Column::new()
            .push(tabs_below.map(|tabs| {
                container(tabs).padding(iced::padding::horizontal(page_padding(width)).bottom(10))
            }))
            .push(
                scrollable(grid(look, width, parts, shown_setting.is_some()))
                    .id(SCROLLER)
                    .height(Length::Fill)
                    .style(style::scrollbar(look)),
            );
        (header.into(), content.into())
    }

    pub fn finder_entries(&self, state: &AppState, look: Look) -> Vec<Entry> {
        let tabs = Tab::ALL.into_iter().filter(|tab| tab.is_shown(state));
        tabs.flat_map(|tab| {
            let rows = listed_rows(|| self.own_parts_of(tab, state, look, LISTING_WIDTH));
            rows.into_iter().filter_map(move |row| {
                let query = row.title.clone().unwrap_or_else(|| row.words.clone());
                let label = row.title.unwrap_or_else(|| row.group.clone());
                let show = SettingsMessage::ShowSetting(tab, query);
                (!label.is_empty()).then(|| {
                    Entry::new(Group::Settings, label, Message::Settings(show))
                        .detail(format!("{}, {}", tab.page().title(), tab.title()))
                        .also_found_by(&row.words)
                        .also_found_by(&row.group)
                })
            })
        })
        .collect()
    }

    fn fold<'a>(
        &self,
        look: Look,
        label: &'static str,
        parts: impl FnOnce() -> Vec<Part<'a>>,
    ) -> Vec<Part<'a>> {
        let is_open = self.open_folds.contains(label);
        if is_searching() || is_listing() {
            return parts();
        }
        let symbol = if is_open {
            Symbol::Collapse
        } else {
            Symbol::Expand
        };
        let toggle = quiet_button(look, Some(symbol), label)
            .on_press(Message::Settings(SettingsMessage::ToggleFold(label)));
        let mut folded = vec![whole(toggle)];
        if is_open {
            folded.extend(parts().into_iter().map(Part::unfolding));
        }
        folded
    }

    fn parts_of<'a>(&'a self, tab: Tab, state: &AppState, look: Look, width: f32) -> Vec<Part<'a>> {
        let mut parts = self.own_parts_of(tab, state, look, width);
        if !tab.own_properties().is_empty() && !is_searching() {
            let title = format!("Put {} back to usual?", tab.title());
            let put_back = quiet_button(look, None, "Put this tab back to usual").on_press(
                Message::Alert(confirm_destruction(
                    title,
                    "Every setting on this tab goes back to what Quadra starts with.",
                    "Put back",
                    Message::Settings(SettingsMessage::PutBack(tab)),
                )),
            );
            parts.push(whole(put_back));
        }
        parts
    }

    fn own_parts_of<'a>(
        &'a self,
        tab: Tab,
        state: &AppState,
        look: Look,
        width: f32,
    ) -> Vec<Part<'a>> {
        match tab {
            Tab::Graphics => {
                let mut parts = vec![
                    whole(loadout_group(self, state, look)),
                    halves(
                        vec![tuning::effects_group(state, look)],
                        vec![
                            tuning::picture_group(state, look),
                            tuning::rays_group(state, look),
                        ],
                    ),
                ];
                parts.extend(self.fold(look, GRAPHICS_FOLD, || {
                    vec![halves(
                        vec![
                            rosemary_options::graphics_group(self, state, look),
                            tuning::nvidia_group(state, look),
                        ],
                        vec![
                            tuning::more_frames_group(state, look),
                            tuning::look_group(state, look),
                        ],
                    )]
                }));
                parts
            }
            Tab::Speed => {
                let mut parts = vec![halves(
                    vec![tuning::latency_group(state, look)],
                    vec![tuning::frame_rate_group(state, look)],
                )];
                parts.extend(self.fold(look, PROCESSOR_FOLD, || {
                    vec![whole(tuning::processor_group(state, look))]
                }));
                parts.extend(self.fold(look, SPEED_FOLD, || {
                    vec![halves(
                        vec![rosemary_options::input_group(self, state, look)],
                        vec![
                            tuning::fine_latency_group(state, look),
                            tuning::rare_group(state, look),
                        ],
                    )]
                }));
                parts
            }
            Tab::Mods => vec![alternating(mods::mods_section(self, state, look))],
            Tab::Roblox => {
                let mut groups =
                    roblox_settings::roblox_settings_section(&self.roblox_editing, state, look);
                let status = groups.remove(0);
                vec![whole(status), alternating(groups)]
            }
            Tab::Studio => vec![alternating(studio::studio_section(self, state, look))],
            Tab::Colors => vec![
                whole(colors::colors_group(self, state, look, width)),
                whole(appearance::themes_group(state, look, width)),
                whole(colors::day_and_night_group(state, look)),
            ],
            Tab::Layout => vec![
                halves(
                    vec![appearance::shape_group(state, look)],
                    vec![appearance::window_group(state, look)],
                ),
                whole(appearance::play_page_group(state, look)),
            ],
            Tab::Background => vec![
                whole(appearance::animation_group(state, look)),
                halves(
                    vec![appearance::picture_group(state, look)],
                    vec![appearance::cursor_group(state, look)],
                ),
            ],
            Tab::Rosemary => rosemary::rosemary_section(self, state, look),
            Tab::System => system::system_section(self, state, look),
            Tab::Advanced => advanced::advanced_section(self, state, look),
        }
    }
}

fn focus_soon(field: &'static str) -> Task<Message> {
    Task::done(Message::Settings(SettingsMessage::FocusName(field)))
}

fn import_theme(state: &AppState, file: PathBuf) -> Task<Message> {
    let Some(name) = backend::another_theme_called_the_same(&file) else {
        backend::import_theme(state, &file, &Importing::New);
        return Task::none();
    };
    let import = |importing| Message::Settings(SettingsMessage::CopyTheme(file.clone(), importing));
    let question = Alert::new(
        format!("Replace {name}?"),
        "You already have a theme with this name, and this file is different.",
    )
    .with_response(Response::close("Cancel"))
    .with_response(Response {
        label: "Keep both",
        emphasis: Emphasis::Normal,
        then: Some(import(Importing::New)),
    })
    .with_response(Response::suggested("Replace", import(Importing::Replacing)));
    Task::done(Message::Alert(question))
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

#[cfg(test)]
mod tests {
    use super::*;

    const RENAMED_IN_THE_REDESIGN: [(&str, &str); 6] = [
        ("Game frame rate", "Limit"),
        ("Start a frame early on input", "Answer clicks early"),
        ("Time frames to the server", "Follow the server"),
        (
            "DLSS antialiasing (libnvidia-ngx-dlss folder)",
            "DLSS antialiasing",
        ),
        ("Accent colour", "Three colours background panels accent"),
        ("Use TUI launcher", "Use Quadra in a terminal"),
    ];
    const ROWS_BEFORE_THE_REDESIGN: &str = include_str!("rows_before_the_redesign.txt");

    #[test]
    fn no_setting_was_lost_in_the_redesign() {
        let state = AppState::default();
        state.set_advanced_settings_visible(true);
        let mut settings = Settings::new(&state);
        settings
            .open_folds
            .extend([GRAPHICS_FOLD, PROCESSOR_FOLD, SPEED_FOLD]);
        let look = Look::of(&state);
        let mut rows: Vec<String> = Tab::ALL
            .into_iter()
            .flat_map(|tab| listed_rows(|| settings.parts_of(tab, &state, look, 1200.0)))
            .map(|row| row.title.unwrap_or(row.words))
            .collect();
        for row in ROWS_BEFORE_THE_REDESIGN.lines() {
            let renamed = RENAMED_IN_THE_REDESIGN.iter().find(|(old, _)| *old == row);
            let row = renamed.map_or(row, |(_, new)| new);
            let row = row.trim_end_matches(" (ms)");
            let row = row
                .strip_suffix(" (%)")
                .filter(|row| rows.iter().any(|shown| shown == row))
                .unwrap_or(row);
            let position = rows.iter().position(|shown| shown == row);
            assert!(
                position.is_some(),
                "{row} is gone, these are left: {rows:#?}"
            );
            position.map(|position| rows.swap_remove(position));
        }
    }

    #[test]
    fn hidden_settings_are_not_offered_by_the_finder() {
        let state = AppState::default();
        let labels = |state: &AppState| {
            let entries = Settings::new(state).finder_entries(state, Look::of(state));
            format!("{entries:?}")
        };
        assert!(labels(&state).contains("Late warp"));
        assert!(!labels(&state).contains("Health log"));
        state.set_advanced_settings_visible(true);
        assert!(labels(&state).contains("Health log"));
    }

    #[test]
    fn a_tab_put_back_has_its_usual_values_and_leaves_others_alone() {
        let state = AppState::from_settings_file("");
        let usual = state.settings_file();
        for tab in Tab::ALL {
            for property in tab.own_properties() {
                assert!(state.saved_value(property).is_some(), "{property}");
            }
        }
        state.set_shine(70u32);
        state.set_render_scale(50u32);
        state.set_mouse_smooth(9u32);
        state.put_back(Tab::Graphics.own_properties());
        assert_eq!(state.shine(), 0);
        assert_eq!(state.render_scale(), 100);
        assert_eq!(state.mouse_smooth(), 9);
        state.put_back(Tab::Speed.own_properties());
        assert_eq!(state.settings_file(), usual);
    }

    #[test]
    fn choosing_a_setting_in_the_finder_shows_it() {
        let state = AppState::default();
        state.set_advanced_settings_visible(true);
        let mut settings = Settings::new(&state);
        settings
            .open_folds
            .extend([GRAPHICS_FOLD, PROCESSOR_FOLD, SPEED_FOLD]);
        let look = Look::of(&state);
        for tab in Tab::ALL {
            let rows = listed_rows(|| settings.own_parts_of(tab, &state, look, 1200.0));
            for row in rows {
                let query = row.title.unwrap_or(row.words);
                let (_, found) =
                    searching(&query, || settings.own_parts_of(tab, &state, look, 1200.0));
                assert!(found, "{tab:?} doesn't show {query}");
            }
        }
    }
}
