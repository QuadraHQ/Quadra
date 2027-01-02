mod choice;
mod client;
mod client_options;
mod color_history;
mod environment_variables;
mod fast_flags;
mod fps_limit;
mod game_art;
mod interface;
mod launch_mode;
mod mods;
mod playing;
mod regions;
mod roblox_settings;
mod rosemary_options;
mod rosemary_packages;
mod rosemary_versions;
mod runtime;
mod server_history;
mod session;
mod shape;
mod tui;

use crate::i18n::{tr, tr_noop};
pub use choice::Choice;
pub use client::Client;
pub use client_options::ClientOptions;
pub use color_history::{ColorChoice, ColorHistory};
pub use environment_variables::{EnvironmentVariable, EnvironmentVariables};
pub use fast_flags::{FastFlagValue, FastFlags};
pub use fps_limit::{FpsLimit, ROBLOX_FRAME_RATE};
pub use game_art::{Art, GameArt, Pixels, ShownArt};
pub use interface::Interface;
pub use launch_mode::LaunchMode;
pub use mods::{CursorStyle, DeathSound, FontStyle};
pub use playing::{LeavingQuestion, NextGame, RunningPlace, StartFailure, StartProblem};
pub use regions::{Region, Regions, country_and_city_of};
pub use roblox_settings::{RobloxSetting, RobloxSettings, SettingKind, SettingValue};
pub use rosemary_options::{
    CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar, VirtualDesktop,
};
pub use rosemary_packages::{PreferredPackage, RosemaryPackage};
pub use rosemary_versions::{RosemaryVersion, RosemaryVersions};
pub use runtime::{AndroidStore, RobloxEdition, Runtime, TETRA_SUPPORTS_VR};
pub use server_history::{Game, JoinedServer, PlayedGame, ServerHistory};
pub use session::Session;
pub use shape::{BarPlace, Corners, Depth, PlayBackdrop, Spacing};
pub use tui::{
    DEFAULT_TUI_ANIMATION_SPEED, TUI_ANIMATION_SPEED_STEP, TUI_ANIMATION_SPEEDS, TuiAccent,
};

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use imp::SavedSettings;
use serde::{Deserialize, Serialize};

pub const USE_MONITOR_REFRESH_RATE: u32 = 0;
pub const QUADRA_RUNNER: &str = "Quadra";
pub const QUADRA_PREFIX: &str = "Quadra";
pub const ROSEMARY_DEFAULT_PREFIX: &str = tr_noop!("Rosemary default");
pub const SYSTEM_LANGUAGE: &str = "";
pub const SAME_RUNNER_AS_PLAYER: &str = "Same as Player";
pub const AUTOMATIC_GPU: &str = tr_noop!("Automatic");
pub const TEXT_SIZES: std::ops::RangeInclusive<u32> = 80..=150;
pub const TEXT_SIZE_STEP: u32 = 10;
const DEFAULT_TEXT_SIZE: u32 = 100;
pub const DAY_THEME: &str = "Grid Light";
pub const NIGHT_THEME: &str = "Grid Dark";
const MONOCHROME_THEME: &str = "Monochrome";

const SAVE_DELAY_AFTER_LAST_CHANGE: Duration = Duration::from_millis(500);
const PROPERTIES_THAT_DECIDE_CAN_PLAY: [&str; 5] = [
    "roblox-installed",
    "studio-installed",
    "rosemary-installed",
    "runner",
    "runtime",
];
const PROPERTIES_THAT_DECIDE_RUNNING: [&str; 2] = ["player-session", "studio-session"];

const LOG_CLEARED: &str = "log-cleared";
const LOG_APPENDED: &str = "log-appended";

macro_rules! value_or_default {
    () => {
        Default::default()
    };
    ($value:expr) => {
        $value
    };
}

macro_rules! app_state_properties {
    (
        saved_choices { $($choice:ident: $choice_value:ty,)* }
        saved {
            $($(#[$saved_attribute:meta])* $saved_field:ident: $saved_value:ty $(= $saved_default:expr)?,)*
        }
        unsaved { $($field:ident: $value:ty $(= $default:expr)?,)* }
        absent_at_first { $($absent_field:ident: $absent_value:ty,)* }
        read_only { $($read_only_field:ident: $read_only_value:ty,)* }
        internal { $($internal_field:ident: $internal_value:ty,)* }
    ) => {
        #[derive(Default, glib::Properties)]
        #[properties(wrapper_type = super::AppState)]
        pub struct AppState {
            $(
                #[property(get, set, default)]
                $choice: RefCell<$choice_value>,
            )*
            $(
                #[property(get, set)]
                $saved_field: RefCell<$saved_value>,
            )*
            $(
                #[property(get, set $(, builder($default))?)]
                $field: RefCell<$value>,
            )*
            $(
                #[property(get, set, nullable)]
                $absent_field: RefCell<Option<$absent_value>>,
            )*
            $(
                #[property(get)]
                pub $read_only_field: RefCell<$read_only_value>,
            )*
            $(pub $internal_field: $internal_value,)*
        }

        #[derive(Serialize, Deserialize)]
        #[serde(default)]
        pub struct SavedSettings {
            $(pub $choice: $choice_value,)*
            $($(#[$saved_attribute])* pub $saved_field: $saved_value,)*
        }

        impl Default for SavedSettings {
            fn default() -> Self {
                Self {
                    $($choice: Default::default(),)*
                    $($saved_field: value_or_default!($($saved_default)?),)*
                }
            }
        }

        impl SavedSettings {
            pub const FIELDS: &[&str] = &[$(stringify!($choice),)* $(stringify!($saved_field),)*];

            pub fn of(state: &AppState) -> Self {
                Self {
                    $($choice: state.$choice.borrow().clone(),)*
                    $($saved_field: state.$saved_field.borrow().clone(),)*
                }
            }

            pub fn apply_to(self, state: &AppState) {
                $(state.$choice.replace(self.$choice);)*
                $(state.$saved_field.replace(self.$saved_field);)*
            }
        }

        impl super::AppState {
            pub fn saved_value(&self, name: &str) -> Option<toml::Value> {
                match name {
                    $(stringify!($choice) => toml::Value::try_from(self.$choice()).ok(),)*
                    $(stringify!($saved_field) => toml::Value::try_from(self.$saved_field()).ok(),)*
                    _ => None,
                }
            }

            pub fn set_saved_value(&self, name: &str, value: toml::Value) -> bool {
                match name {
                    $(stringify!($choice) => value
                        .try_into::<$choice_value>()
                        .map(|value| self.set_property(stringify!($choice), value))
                        .is_ok(),)*
                    $(stringify!($saved_field) => value
                        .try_into::<$saved_value>()
                        .map(|value| self.set_property(stringify!($saved_field), value))
                        .is_ok(),)*
                    _ => false,
                }
            }
        }
    };
}

mod imp {
    use super::*;
    use glib::subclass::Signal;
    use std::cell::RefCell;
    use std::sync::OnceLock;

    app_state_properties! {
        saved_choices {
            launch_mode: LaunchMode,
            runtime: Runtime,
            android_store: AndroidStore,
            renderer: Renderer,
            presentation_mode: PresentationMode,
            opengl_swap_interval: SwapInterval,
            virtual_desktop: VirtualDesktop,
            title_bar: TitleBar,
            rosemary_package: PreferredPackage,
            command_key: CommandKey,
            studio_renderer: Renderer,
            studio_presentation_mode: PresentationMode,
            studio_opengl_swap_interval: SwapInterval,
            studio_virtual_desktop: VirtualDesktop,
            studio_title_bar: TitleBar,
            studio_command_key: CommandKey,
            death_sound: DeathSound,
            cursor_style: CursorStyle,
            font_style: FontStyle,
            corners: Corners,
            spacing: Spacing,
            depth: Depth,
            bar_place: BarPlace,
            play_backdrop: PlayBackdrop,
            tui_accent: TuiAccent,
            interface: Interface,
        }
        saved {
            onboarded: bool = true,
            classic_interface: bool,
            roblox_awaits_fps_limit: bool,
            #[serde(skip_serializing_if = "String::is_empty")]
            language: String,
            tetra_vr: bool,
            run_in_background: bool,
            discord_rich_presence: bool,
            runner: String = QUADRA_RUNNER.to_owned(),
            #[serde(skip_serializing_if = "String::is_empty")]
            custom_runner_path: String,
            prefix: String = QUADRA_PREFIX.to_owned(),
            gpu: String = AUTOMATIC_GPU.to_owned(),
            mangohud: bool,
            use_x11: bool,
            display_sync: bool,
            fast_color_blending: bool = true,
            refresh_rate: u32 = USE_MONITOR_REFRESH_RATE,
            show_menu_bar: bool = true,
            #[serde(rename = "ctrl_edit_shortcuts")]
            ctrl_for_edit_shortcuts: bool = true,
            plain_ctrl_click: bool = true,
            environment_variables: EnvironmentVariables,
            #[serde(skip_serializing_if = "String::is_empty")]
            launch_wrapper: String,
            fast_flags: FastFlags,
            studio_runner: String = SAME_RUNNER_AS_PLAYER.to_owned(),
            studio_environment_variables: EnvironmentVariables,
            studio_launch_wrapper: String,
            studio_fast_flags: FastFlags,
            studio_shares_graphics: bool = true,
            studio_gpu: String = AUTOMATIC_GPU.to_owned(),
            studio_mangohud: bool,
            studio_use_x11: bool,
            studio_display_sync: bool,
            studio_fast_color_blending: bool = true,
            studio_refresh_rate: u32 = USE_MONITOR_REFRESH_RATE,
            studio_cpu_core_limit: u32,
            studio_video_memory_mb: u32,
            studio_shares_input: bool = true,
            studio_show_menu_bar: bool = true,
            studio_ctrl_for_edit_shortcuts: bool = true,
            studio_plain_ctrl_click: bool = true,
            studio_web_compositing: bool,
            #[serde(skip_serializing_if = "String::is_empty")]
            preferred_region: String,
            #[serde(skip_serializing_if = "String::is_empty")]
            custom_death_sound: String,
            old_character_sounds: bool,
            #[serde(skip_serializing_if = "String::is_empty")]
            custom_cursor: String,
            #[serde(skip_serializing_if = "String::is_empty")]
            custom_font: String,
            custom_mods: bool = true,
            hide_launcher_while_playing: bool,
            open_after_exit: bool,
            close_after_leaving: bool,
            show_playtime: bool = true,
            playtime_seconds: u64,
            notify_server_location: bool,
            cpu_core_limit: u32,
            video_memory_mb: u32,
            block_telemetry: bool,
            web_window: bool,
            web_compositing: bool,
            advanced_settings_visible: bool,
            show_recent_games: bool = true,
            get_game_art: bool = true,
            blur_game_art: bool = true,
            adaptive: bool = true,
            #[serde(skip_serializing_if = "String::is_empty")]
            background_color: String,
            #[serde(skip_serializing_if = "String::is_empty")]
            panel_color: String,
            #[serde(skip_serializing_if = "String::is_empty")]
            accent_color: String,
            theme: String = NIGHT_THEME.to_owned(),
            theme_follows_system: bool = true,
            day_theme: String = DAY_THEME.to_owned(),
            night_theme: String = NIGHT_THEME.to_owned(),
            #[serde(skip_serializing_if = "String::is_empty")]
            background_animation: String,
            #[serde(skip_serializing_if = "String::is_empty")]
            ui_font: String,
            text_size: u32 = DEFAULT_TEXT_SIZE,
            animated_backgrounds: bool = true,
            #[serde(skip_serializing_if = "String::is_empty")]
            background_picture: String,
            tui_transparent: bool,
            tui_animation: bool = true,
            tui_animation_speed: u32 = DEFAULT_TUI_ANIMATION_SPEED,
            tui_compact: bool,
            tui_show_logo: bool = true,
            tui_rounded_borders: bool = true,
        }
        unsaved {
            available_runners: Vec<String>,
            available_prefixes: Vec<String>,
            available_gpus: Vec<String>,
            imported_themes: Vec<String>,
            imported_fonts: Vec<String>,
            darwin_base_installed: bool,
            newer_darwin_base: String,
            newer_quadra_rosemary: String,
            rosemary_versions: RosemaryVersions,
            available_studio_runners: Vec<String>,
            regions: Regions,
            roblox_settings: RobloxSettings,
            server_history: ServerHistory,
            game_art: GameArt,
            shown_place_id: u64,
            recent_games_open: bool,
            starting_player: bool,
            minutes_played: u32,
            can_cancel_start: bool,
            color_history: ColorHistory,
            system_prefers_dark: bool,
            signed_in: bool,
            signed_in_to_meta: bool,
            available_update: String,
            update_status: String,
            first_launch: bool,
            roblox_version: String,
            studio_version: String,
            selected_client: Client = Client::default(),
            settings_client: Client = Client::default(),
            settings_runtime: Runtime = Runtime::default(),
            player_session: Session = Session::default(),
            studio_session: Session = Session::default(),
            busy: bool,
            task_description: String,
            task_progress: f64,
            error_message: String,
            roblox_installed: bool,
            studio_installed: bool,
            rosemary_installed: bool,
        }
        absent_at_first {
            shown_art: ShownArt,
            running_place: RunningPlace,
            next_game: NextGame,
            start_problem: StartProblem,
            leaving_question: LeavingQuestion,
        }
        read_only {
            can_play: bool,
            can_open_studio: bool,
            running: bool,
        }
        internal {
            pending_save: RefCell<Option<glib::SourceId>>,
            player_log: RefCell<String>,
            studio_log: RefCell<String>,
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AppState {
        const NAME: &'static str = "QuadraAppState";
        type Type = super::AppState;
    }

    #[glib::derived_properties]
    impl ObjectImpl for AppState {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder(LOG_CLEARED)
                        .param_types([Client::static_type()])
                        .build(),
                    Signal::builder(LOG_APPENDED)
                        .param_types([Client::static_type(), String::static_type()])
                        .build(),
                ]
            })
        }
    }
}

glib::wrapper! {
    pub struct AppState(ObjectSubclass<imp::AppState>);
}

impl Default for AppState {
    fn default() -> Self {
        glib::Object::new()
    }
}

fn clamped(value: u32, range: &std::ops::RangeInclusive<u32>) -> u32 {
    value.clamp(*range.start(), *range.end())
}

impl AppState {
    #[cfg(test)]
    pub fn pretend_roblox_can_be_played(&self) {
        self.imp().can_play.replace(true);
    }

    pub fn put_back(&self, properties: &[&str]) {
        let usual = Self::default();
        SavedSettings::default().apply_to(usual.imp());
        for property in properties {
            let setting = property.replace('-', "_");
            if let Some(value) = usual.saved_value(&setting) {
                self.set_saved_value(&setting, value);
            }
        }
    }

    pub fn shown_game(&self) -> Option<Game> {
        let mut games = self.server_history().games();
        let shown = self.shown_place_id();
        let position = games
            .iter()
            .position(|game| game.places.contains(&shown))
            .unwrap_or_default();
        (position < games.len()).then(|| games.swap_remove(position))
    }

    pub fn picked_game(&self) -> Option<Game> {
        if !self.recent_games_open() {
            return None;
        }
        let picked = self.shown_place_id();
        self.server_history()
            .games()
            .into_iter()
            .find(|game| game.places.contains(&picked))
    }

    pub fn pick_game(&self, place_id: u64) {
        self.set_recent_games_open(true);
        self.set_shown_place_id(place_id);
    }

    pub fn pick_or_unpick_game(&self, place_id: u64) {
        let is_picked = self
            .picked_game()
            .is_some_and(|game| game.places.contains(&place_id));
        self.pick_game(if is_picked { 0 } else { place_id });
    }

    pub fn open_recent_games(&self, open: bool) {
        self.set_recent_games_open(open);
        self.set_shown_place_id(0u64);
    }

    pub fn load() -> Self {
        let LoadedSettings {
            mut settings,
            file_existed,
            problem,
            save_repaired_settings,
        } = read_saved_settings();
        if settings.font_style == FontStyle::Stock && !settings.custom_font.is_empty() {
            settings.font_style = FontStyle::Custom;
        }
        settings.text_size = clamped(settings.text_size, &TEXT_SIZES);
        settings.tui_animation_speed = clamped(settings.tui_animation_speed, &TUI_ANIMATION_SPEEDS);
        let state: Self = glib::Object::builder()
            .property("available-runners", vec![QUADRA_RUNNER.to_owned()])
            .property(
                "available-prefixes",
                vec![QUADRA_PREFIX.to_owned(), ROSEMARY_DEFAULT_PREFIX.to_owned()],
            )
            .property(
                "available-gpus",
                gpus_until_listed([&settings.gpu, &settings.studio_gpu]),
            )
            .property("first-launch", !file_existed)
            .build();
        settings.apply_to(state.imp());
        state.follow_properties(&["language"], |state| {
            crate::i18n::use_language(&state.language());
        });

        state.connect_notify_local(None, |state, property| {
            if SavedSettings::FIELDS.contains(&property.name().replace('-', "_").as_str()) {
                state.schedule_save();
            }
        });
        state.follow_properties(&["available-runners"], Self::offer_runners_to_studio);
        state.start_studios_own_options_from_players();
        state.follow_properties(&PROPERTIES_THAT_DECIDE_CAN_PLAY, Self::update_can_play);
        state.follow_properties(&PROPERTIES_THAT_DECIDE_RUNNING, Self::update_running);

        if state.first_launch() || save_repaired_settings {
            state.schedule_save();
        }

        if let Some(problem) = problem {
            let state = state.clone();
            glib::idle_add_local_once(move || state.report_error(&problem));
        }

        state
    }

    pub fn load_without_saving() -> Self {
        let contents = fs::read_to_string(settings_path()).unwrap_or_default();
        let (settings, _) = parse_settings(&contents);
        let state: Self = glib::Object::new();
        settings.apply_to(state.imp());
        state
    }

    pub fn connect_properties_notify(
        &self,
        properties: &[&str],
        handler: impl Fn(&Self) + 'static,
    ) -> Vec<glib::SignalHandlerId> {
        let handler = Rc::new(handler);
        properties
            .iter()
            .map(|property| {
                assert!(
                    self.find_property(property).is_some(),
                    "AppState has no property called {property}"
                );
                let handler = handler.clone();
                self.connect_notify_local(Some(property), move |state, _| handler(state))
            })
            .collect()
    }

    fn offer_runners_to_studio(&self) {
        let runners = std::iter::once(SAME_RUNNER_AS_PLAYER.to_owned())
            .chain(self.available_runners())
            .collect::<Vec<_>>();
        self.set_available_studio_runners(runners);
    }

    pub fn follow_properties(&self, properties: &[&str], handler: impl Fn(&Self) + 'static) {
        handler(self);
        self.connect_properties_notify(properties, handler);
    }

    pub fn connect_properties_settled(
        &self,
        properties: &[&str],
        handler: impl Fn(&Self) + 'static,
    ) {
        let handler = Rc::new(handler);
        let is_waiting = Rc::new(Cell::new(false));
        self.connect_properties_notify(properties, move |state| {
            if is_waiting.replace(true) {
                return;
            }
            let (state, handler, is_waiting) = (state.clone(), handler.clone(), is_waiting.clone());
            glib::idle_add_local_full(glib::Priority::HIGH, move || {
                is_waiting.set(false);
                handler(&state);
                glib::ControlFlow::Break
            });
        });
    }

    pub fn report_error(&self, message: &str) {
        eprintln!("{message}");
        self.set_error_message(message);
    }

    fn log_of(&self, client: Client) -> &RefCell<String> {
        match client {
            Client::Player => &self.imp().player_log,
            Client::Studio => &self.imp().studio_log,
        }
    }

    pub fn log(&self, client: Client) -> String {
        self.log_of(client).borrow().clone()
    }

    pub fn clear_log(&self, client: Client) {
        self.log_of(client).borrow_mut().clear();
        self.emit_by_name::<()>(LOG_CLEARED, &[&client]);
    }

    pub fn append_log(&self, client: Client, text: &str) {
        self.log_of(client).borrow_mut().push_str(text);
        self.emit_by_name::<()>(LOG_APPENDED, &[&client, &text]);
    }

    pub fn connect_log_cleared(
        &self,
        handler: impl Fn(&Self, Client) + 'static,
    ) -> glib::SignalHandlerId {
        self.connect_local(LOG_CLEARED, false, move |values| {
            let state = values[0]
                .get::<Self>()
                .expect("signal is emitted by AppState");
            let client = values[1]
                .get::<Client>()
                .expect("log-cleared carries the client");
            handler(&state, client);
            None
        })
    }

    pub fn connect_log_appended(
        &self,
        handler: impl Fn(&Self, Client, &str) + 'static,
    ) -> glib::SignalHandlerId {
        self.connect_local(LOG_APPENDED, false, move |values| {
            let state = values[0]
                .get::<Self>()
                .expect("signal is emitted by AppState");
            let client = values[1]
                .get::<Client>()
                .expect("log-appended carries the client");
            let text = values[2].get::<&str>().expect("log-appended carries text");
            handler(&state, client, text);
            None
        })
    }

    pub fn save_pending_changes(&self) {
        if let Some(pending_save) = self.imp().pending_save.take() {
            pending_save.remove();
            self.save();
        }
    }

    pub fn is_installed(&self, client: Client) -> bool {
        match client {
            Client::Player => self.roblox_installed(),
            Client::Studio => self.studio_installed(),
        }
    }

    pub fn version_of(&self, client: Client) -> String {
        match client {
            Client::Player => self.roblox_version(),
            Client::Studio => self.studio_version(),
        }
    }

    pub fn can_start(&self, client: Client) -> bool {
        match client {
            Client::Player => self.can_play(),
            Client::Studio => self.can_open_studio(),
        }
    }

    pub fn session(&self, client: Client) -> Session {
        match client {
            Client::Player => self.player_session(),
            Client::Studio => self.studio_session(),
        }
    }

    pub fn set_session(&self, client: Client, session: Session) {
        match client {
            Client::Player => self.set_player_session(session),
            Client::Studio => self.set_studio_session(session),
        }
    }

    pub fn is_running(&self, client: Client) -> bool {
        self.session(client) != Session::Closed
    }

    pub fn current_client(&self) -> Client {
        let selected_client = self.selected_client();
        if self.busy() || self.is_running(selected_client) {
            return selected_client;
        }
        Client::ALL
            .into_iter()
            .find(|&client| self.is_running(client))
            .unwrap_or(selected_client)
    }

    fn update_running(&self) {
        let running = Client::ALL
            .into_iter()
            .any(|client| self.is_running(client));
        let was_running = self.imp().running.replace(running);
        if was_running != running {
            self.notify_running();
        }
    }

    fn update_can_play(&self) {
        let runner_will_be_installed_on_play = self.runner() == QUADRA_RUNNER;
        let runner_is_ready = self.rosemary_installed() || runner_will_be_installed_on_play;

        let roblox_needs_runner = self.runtime() == Runtime::Rosemary;
        let can_play = self.roblox_installed() && (runner_is_ready || !roblox_needs_runner);
        let could_play = self.imp().can_play.replace(can_play);
        if could_play != can_play {
            self.notify_can_play();
        }

        let can_open_studio = self.studio_installed() && runner_is_ready;
        let could_open_studio = self.imp().can_open_studio.replace(can_open_studio);
        if could_open_studio != can_open_studio {
            self.notify_can_open_studio();
        }
    }

    fn schedule_save(&self) {
        if let Some(previous_save) = self.imp().pending_save.take() {
            previous_save.remove();
        }

        let state = self.clone();
        let pending_save = glib::timeout_add_local_once(SAVE_DELAY_AFTER_LAST_CHANGE, move || {
            state.imp().pending_save.take();
            state.save();
        });

        self.imp().pending_save.replace(Some(pending_save));
    }

    fn save(&self) {
        if let Err(error) = write_saved_settings(&SavedSettings::of(self.imp())) {
            eprintln!(
                "Failed to save settings to {}: {error}",
                settings_path().display()
            );
        }
    }
}

fn gpus_until_listed(saved_gpus: [&String; 2]) -> Vec<String> {
    let mut gpus = vec![AUTOMATIC_GPU.to_owned()];
    for saved_gpu in saved_gpus {
        if !gpus.contains(saved_gpu) {
            gpus.push(saved_gpu.clone());
        }
    }
    gpus
}

pub fn settings_path() -> PathBuf {
    glib::user_config_dir().join("quadra").join("config.toml")
}

enum SettingsProblem {
    Unparsable,
    InvalidValues(Vec<String>),
}

fn parse_settings(contents: &str) -> (SavedSettings, Option<SettingsProblem>) {
    let Ok(table) = toml::from_str::<toml::Table>(contents) else {
        return (SavedSettings::default(), Some(SettingsProblem::Unparsable));
    };
    let table = hidden_title_bar_as_hidden_menu_bar(table);
    let table = forced_opengl_as_renderer(table);
    let table = studio_copies_players_launch_options(table);
    let table = theme_from_older_versions(table);
    if let Ok(settings) = table.clone().try_into::<SavedSettings>() {
        return (settings, None);
    }

    let (readable, unreadable): (toml::Table, toml::Table) =
        table.into_iter().partition(|(name, value)| {
            toml::Table::from_iter([(name.clone(), value.clone())])
                .try_into::<SavedSettings>()
                .is_ok()
        });
    let settings = readable.try_into().unwrap_or_default();
    let names = unreadable.keys().cloned().collect();
    (settings, Some(SettingsProblem::InvalidValues(names)))
}

fn hidden_title_bar_as_hidden_menu_bar(mut table: toml::Table) -> toml::Table {
    let title_bar_is_hidden =
        table.get("title_bar").and_then(toml::Value::as_str) == Some("hidden");
    if title_bar_is_hidden {
        table.insert("title_bar".to_owned(), "system".into());
        table.insert("show_menu_bar".to_owned(), false.into());
    }
    table
}

fn forced_opengl_as_renderer(mut table: toml::Table) -> toml::Table {
    let opengl_was_forced = table
        .remove("force_opengl")
        .is_some_and(|forced| forced.as_bool() == Some(true));
    if opengl_was_forced && !table.contains_key("renderer") {
        table.insert("renderer".to_owned(), "opengl".into());
    }
    table
}

fn studio_copies_players_launch_options(mut table: toml::Table) -> toml::Table {
    let studio_and_player_options = [
        ("studio_environment_variables", "environment_variables"),
        ("studio_launch_wrapper", "launch_wrapper"),
    ];
    for (studio_option, player_option) in studio_and_player_options {
        if !table.contains_key(studio_option)
            && let Some(players) = table.get(player_option).cloned()
        {
            table.insert(studio_option.to_owned(), players);
        }
    }
    table
}

fn theme_from_older_versions(mut table: toml::Table) -> toml::Table {
    if table.contains_key("theme_follows_system") {
        return table;
    }
    let imported = table.remove("imported_theme");
    let saved = table.remove("theme");
    let theme = match saved.as_ref().and_then(toml::Value::as_str) {
        Some("grid") => Some(NIGHT_THEME.into()),
        Some("monochrome") => Some(MONOCHROME_THEME.into()),
        Some("imported") => imported,
        _ => None,
    };
    table.insert("theme_follows_system".to_owned(), theme.is_none().into());
    if let Some(theme) = theme {
        table.insert("theme".to_owned(), theme);
    }
    table.entry("adaptive").or_insert(false.into());
    table
}

struct LoadedSettings {
    settings: SavedSettings,
    file_existed: bool,
    problem: Option<String>,
    save_repaired_settings: bool,
}

impl SettingsProblem {
    fn explanation(&self, kept_copy: Option<&Path>) -> String {
        let what_happened = match self {
            Self::Unparsable => tr!(
                "Quadra couldn't read your settings file, so every setting is back to its default."
            )
            .to_owned(),
            Self::InvalidValues(names) => tr!(
                "Some of your settings had values Quadra doesn't understand, so they're back to their defaults: {value}.",
                value = names.join(", ")
            ),
        };
        match kept_copy {
            Some(copy) => tr!(
                "{what_happened} A copy of the old file is at {copy}.",
                what_happened = what_happened,
                copy = copy.display()
            ),
            None => what_happened,
        }
    }
}

fn keep_copy_of_damaged_settings(path: &Path) -> Option<PathBuf> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let copy = path.with_extension(format!("toml.damaged-{seconds}"));
    match fs::copy(path, &copy) {
        Ok(_) => Some(copy),
        Err(error) => {
            eprintln!("Couldn't keep a copy of {}: {error}", path.display());
            None
        }
    }
}

/// Whether the saved settings turn animated backgrounds on. Only reads the
/// file (no repairs, no copies), so it is safe to call before anything starts.
pub fn animated_backgrounds_saved_on() -> bool {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|contents| contents.parse::<toml::Table>().ok())
        .and_then(|table| table.get("animated_backgrounds")?.as_bool())
        .unwrap_or(false)
}

fn read_saved_settings() -> LoadedSettings {
    let path = settings_path();

    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return LoadedSettings {
                settings: SavedSettings::of_a_new_user(),
                file_existed: false,
                problem: None,
                save_repaired_settings: false,
            };
        }
        Err(error) => {
            return LoadedSettings {
                settings: SavedSettings::default(),
                file_existed: true,
                problem: Some(tr!(
                    "Quadra couldn't open your settings file at {path} ({error}), so it's using the default settings for now.",
                    path = path.display(),
                    error = error
                )),
                save_repaired_settings: false,
            };
        }
    };

    let (settings, problem) = parse_settings(&contents);
    let kept_copy = problem
        .as_ref()
        .and_then(|_| keep_copy_of_damaged_settings(&path));
    let problem = problem.map(|problem| problem.explanation(kept_copy.as_deref()));
    LoadedSettings {
        settings,
        file_existed: true,
        problem,
        save_repaired_settings: kept_copy.is_some(),
    }
}

impl SavedSettings {
    fn of_a_new_user() -> Self {
        Self {
            onboarded: false,
            ..Self::default()
        }
    }
}

fn write_saved_settings(settings: &SavedSettings) -> Result<(), Box<dyn Error>> {
    let path = settings_path();
    let unfinished_path = path.with_extension("toml.partial");

    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&unfinished_path, toml::to_string_pretty(settings)?)?;
    fs::rename(&unfinished_path, &path)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_valid_settings_file() {
        let (settings, problem) =
            parse_settings("runner = \"Butter\"\nmangohud = true\nrenderer = \"opengl\"\n");
        assert!(problem.is_none());
        assert_eq!(settings.runner, "Butter");
        assert!(settings.mangohud);
        assert_eq!(settings.renderer, Renderer::OpenGl);
    }

    #[test]
    fn missing_settings_get_their_defaults() {
        let (settings, problem) = parse_settings("mangohud = true\n");
        assert!(problem.is_none());
        assert_eq!(settings.runner, QUADRA_RUNNER);
        assert_eq!(settings.prefix, QUADRA_PREFIX);
        assert!(!settings.discord_rich_presence);
        assert!(settings.show_menu_bar);
        assert!(settings.custom_mods);
        assert!(settings.show_playtime);
        assert!(settings.ctrl_for_edit_shortcuts);
    }

    #[test]
    fn ctrl_shortcuts_turn_on_for_settings_saved_with_the_old_default() {
        let (settings, problem) = parse_settings("ctrl_for_edit_shortcuts = false\n");
        assert!(problem.is_none());
        assert!(settings.ctrl_for_edit_shortcuts);

        let (settings, problem) = parse_settings("ctrl_edit_shortcuts = false\n");
        assert!(problem.is_none());
        assert!(!settings.ctrl_for_edit_shortcuts);
    }

    #[test]
    fn keeps_the_settings_it_understands_when_one_value_is_unknown() {
        let (settings, problem) =
            parse_settings("runner = \"Butter\"\nmangohud = true\nrenderer = \"vulkan\"\n");
        assert_eq!(settings.runner, "Butter");
        assert!(settings.mangohud);
        assert_eq!(settings.renderer, Renderer::default());
        assert!(
            matches!(problem, Some(SettingsProblem::InvalidValues(names)) if names == ["renderer"])
        );
    }

    #[test]
    fn falls_back_to_defaults_when_the_file_is_not_toml() {
        let (settings, problem) = parse_settings("this is = = not toml");
        assert!(matches!(problem, Some(SettingsProblem::Unparsable)));
        assert_eq!(settings.runner, QUADRA_RUNNER);
        assert!(!settings.mangohud);
    }

    #[test]
    fn a_hidden_title_bar_becomes_a_system_title_bar_without_menus() {
        let (settings, problem) = parse_settings("title_bar = \"hidden\"\n");
        assert!(problem.is_none());
        assert_eq!(settings.title_bar, TitleBar::System);
        assert!(!settings.show_menu_bar);
    }

    #[test]
    fn studio_starts_with_the_players_launch_options() {
        let (settings, problem) = parse_settings(
            "launch_wrapper = \"gamemoderun\"\n\
             [[environment_variables]]\nname = \"A\"\nvalue = \"1\"\nenabled = true\n",
        );
        assert!(problem.is_none());
        assert_eq!(settings.studio_runner, SAME_RUNNER_AS_PLAYER);
        assert_eq!(settings.studio_launch_wrapper, "gamemoderun");
        assert_eq!(settings.studio_environment_variables.0[0].name, "A");
        assert!(settings.studio_fast_flags.0.is_empty());
    }

    #[test]
    fn studio_keeps_its_own_launch_options_once_saved() {
        let (settings, problem) = parse_settings(
            "launch_wrapper = \"gamemoderun\"\nstudio_launch_wrapper = \"\"\n\
             studio_runner = \"Quadra\"\nstudio_environment_variables = []\n",
        );
        assert!(problem.is_none());
        assert_eq!(settings.studio_runner, QUADRA_RUNNER);
        assert_eq!(settings.studio_launch_wrapper, "");
        assert!(settings.studio_environment_variables.0.is_empty());
    }

    #[test]
    fn forced_opengl_becomes_the_opengl_renderer() {
        let (settings, problem) = parse_settings("force_opengl = true\n");
        assert!(problem.is_none());
        assert_eq!(settings.renderer, Renderer::OpenGl);

        let (settings, _) = parse_settings("force_opengl = true\nrenderer = \"metal\"\n");
        assert_eq!(settings.renderer, Renderer::Metal);
    }

    #[test]
    fn themes_saved_by_older_versions_stay_chosen() {
        let chosen = |contents: &str| {
            let (settings, problem) = parse_settings(contents);
            assert!(problem.is_none());
            assert!(!settings.adaptive);
            (!settings.theme_follows_system).then_some(settings.theme)
        };
        let named = |name: &str| Some(name.to_owned());
        assert_eq!(chosen("theme = \"grid\""), named(NIGHT_THEME));
        assert_eq!(chosen("theme = \"monochrome\""), named(MONOCHROME_THEME));
        assert_eq!(
            chosen("theme = \"adwaita\"\nimported_theme = \"Aurora\""),
            None
        );
        assert_eq!(
            chosen("theme = \"imported\"\nimported_theme = \"My theme\""),
            named("My theme")
        );
    }

    #[test]
    fn a_new_install_takes_its_colors_from_the_shown_game() {
        assert!(SavedSettings::default().adaptive);
    }

    #[test]
    fn a_tab_put_back_has_its_usual_values_and_leaves_others_alone() {
        let state = AppState::default();
        state.set_mangohud(true);
        state.set_refresh_rate(144u32);
        state.set_show_menu_bar(false);
        state.put_back(&["mangohud", "refresh_rate"]);
        assert!(!state.mangohud());
        assert_eq!(state.refresh_rate(), USE_MONITOR_REFRESH_RATE);
        assert!(!state.show_menu_bar());
    }

    #[test]
    fn only_someone_without_settings_is_shown_around() {
        assert!(!SavedSettings::of_a_new_user().onboarded);
        let (settings, _) = parse_settings("mangohud = true\n");
        assert!(settings.onboarded);
        let saved = toml::to_string_pretty(&SavedSettings::of_a_new_user()).unwrap();
        assert!(!parse_settings(&saved).0.onboarded);
    }

    #[test]
    fn saving_and_loading_keeps_every_setting() {
        let settings = SavedSettings {
            runner: "Butter".to_owned(),
            theme: "Forest".to_owned(),
            launch_wrapper: "gamemoderun".to_owned(),
            ..SavedSettings::default()
        };
        let (loaded, problem) = parse_settings(&toml::to_string_pretty(&settings).unwrap());
        assert!(problem.is_none());
        assert_eq!(loaded.runner, "Butter");
        assert_eq!(loaded.theme, "Forest");
        assert_eq!(loaded.studio_launch_wrapper, "");
    }

    #[test]
    fn the_launcher_interface_is_graphical_unless_chosen() {
        let (settings, problem) = parse_settings("");
        assert!(problem.is_none());
        assert_eq!(settings.interface, Interface::Graphical);
    }

    #[test]
    fn the_chosen_interface_survives_saving_and_loading() {
        let settings = SavedSettings {
            interface: Interface::Terminal,
            ..SavedSettings::default()
        };
        let saved = toml::to_string_pretty(&settings).unwrap();
        assert!(saved.contains("interface = \"terminal\""));
        let (loaded, problem) = parse_settings(&saved);
        assert!(problem.is_none());
        assert_eq!(loaded.interface, Interface::Terminal);
    }

    #[test]
    fn terminal_settings_default_to_an_animated_opaque_layout() {
        let (settings, problem) = parse_settings("");
        assert!(problem.is_none());
        assert_eq!(settings.tui_accent, TuiAccent::Quadra);
        assert!(!settings.tui_transparent);
        assert!(settings.tui_animation);
        assert_eq!(settings.tui_animation_speed, DEFAULT_TUI_ANIMATION_SPEED);
        assert!(!settings.tui_compact);
        assert!(settings.tui_show_logo);
        assert!(settings.tui_rounded_borders);
    }

    #[test]
    fn saving_and_loading_keeps_the_terminal_settings() {
        let settings = SavedSettings {
            tui_accent: TuiAccent::Sunset,
            tui_transparent: true,
            tui_animation: false,
            tui_animation_speed: 175,
            tui_compact: true,
            tui_show_logo: false,
            tui_rounded_borders: false,
            ..SavedSettings::default()
        };
        let (loaded, problem) = parse_settings(&toml::to_string_pretty(&settings).unwrap());
        assert!(problem.is_none());
        assert_eq!(loaded.tui_accent, TuiAccent::Sunset);
        assert!(loaded.tui_transparent);
        assert!(!loaded.tui_animation);
        assert_eq!(loaded.tui_animation_speed, 175);
        assert!(loaded.tui_compact);
        assert!(!loaded.tui_show_logo);
        assert!(!loaded.tui_rounded_borders);
    }

    #[test]
    fn the_selected_client_is_current_unless_only_the_other_one_runs() {
        let state: AppState = glib::Object::builder()
            .property("selected-client", Client::Studio)
            .build();
        assert_eq!(state.current_client(), Client::Studio);

        state.set_session(Client::Player, Session::Open);
        assert_eq!(state.current_client(), Client::Player);

        state.set_busy(true);
        assert_eq!(state.current_client(), Client::Studio);
        state.set_busy(false);

        state.set_session(Client::Studio, Session::Opening);
        assert_eq!(state.current_client(), Client::Studio);
    }

    #[test]
    fn ignores_settings_it_does_not_know_about() {
        let (settings, problem) =
            parse_settings("mangohud = true\nsetting_from_a_newer_quadra = 1\n");
        assert!(problem.is_none());
        assert!(settings.mangohud);
    }
}
