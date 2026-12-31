mod choice;
mod client;
mod color_history;
mod environment_variables;
mod fast_flags;
mod game_art;
mod interface;
mod launch_mode;
mod loadouts;
mod mods;
mod playing;
mod regions;
mod roblox_settings;
mod rosemary_options;
mod rosemary_packages;
mod rosemary_tuning;
mod rosemary_versions;
mod server_history;
mod session;
mod shape;
mod tui;

pub use choice::Choice;
pub use client::{Client, PerClient};
pub use color_history::{ColorChoice, ColorHistory};
pub use environment_variables::{EnvironmentVariable, EnvironmentVariables};
pub use fast_flags::{FastFlagValue, FastFlags};
pub use game_art::{Art, GameArt, ShownArt};
pub use interface::Interface;
pub use launch_mode::LaunchMode;
pub use loadouts::{GameLoadouts, Loadout, Loadouts};
pub use mods::{CursorStyle, DeathSound, FontStyle};
pub use playing::{LeavingQuestion, NextGame, StartFailure, StartProblem};
pub use regions::{Region, Regions, country_and_city_of};
pub use roblox_settings::{RobloxSetting, RobloxSettings, SettingKind, SettingValue};
pub use rosemary_options::{CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar};
pub use rosemary_packages::{PreferredPackage, RosemaryPackage};
pub use rosemary_tuning::{
    CLOUD_DETAILS, DEFAULT_LIGHT_BOUNCES, DEFAULT_LOCK_SPINS, DEFAULT_MOUSE_SMOOTHING,
    EFFECT_STRENGTHS, FULL_RENDER_SCALE, HDR_PEAKS, LATE_WARP_AHEADS, LIGHT_BOUNCES,
    MOUSE_SMOOTHINGS, MainThreadCore, RAY_LIGHTS, REDRAWN_EVERY, RENDER_SCALES, Rays, Reflex,
    Upscaler, WORLD_SCALES,
};
pub use rosemary_versions::{RosemaryVersion, RosemaryVersions};
pub use server_history::{Game, JoinedServer, ServerHistory};
pub use session::Session;
pub use shape::{BarPlace, Corners, Depth, EditedNumber, PlayBackdrop, Spacing};
pub use tui::{
    DEFAULT_TUI_ANIMATION_SPEED, TUI_ANIMATION_SPEED_STEP, TUI_ANIMATION_SPEEDS, TuiAccent,
};

use std::any::Any;
use std::cell::RefCell;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::components::color_choice::Slot;
use crate::components::imported_theme::ImportedTheme;
use crate::components::palette::ThreeColors;
use crate::main_loop::{self, Source};
use crate::utils::config_directory;
use serde::{Deserialize, Serialize};

pub const USE_MONITOR_REFRESH_RATE: u32 = 0;
pub const QUADRA_RUNNER: &str = "Quadra";
pub const QUADRA_PREFIX: &str = "Quadra";
pub const ROSEMARY_DEFAULT_PREFIX: &str = "Rosemary default";
pub const SAME_RUNNER_AS_PLAYER: &str = "Same as Player";
pub const AUTOMATIC_GPU: &str = "Automatic";

const SAVE_DELAY_AFTER_LAST_CHANGE: Duration = Duration::from_millis(500);
const LONGEST_LOG_BYTES: usize = 2 * 1024 * 1024;
const PROPERTIES_THAT_DECIDE_CAN_PLAY: [&str; 4] = [
    "roblox-installed",
    "studio-installed",
    "rosemary-installed",
    "runner",
];
const PROPERTIES_THAT_DECIDE_RUNNING: [&str; 2] = ["player-session", "studio-session"];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    GridLight,
    #[default]
    #[serde(alias = "grid")]
    GridDark,
    Monochrome,
    Aurora,
    Wave,
    Ember,
    Forest,
    Midnight,
    Paper,
    Sakura,
    Phosphor,
    Prism,
    HighContrast,
    Niko,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackgroundAnimation {
    #[default]
    ThemeDefault,
    None,
    Aurora,
    Embers,
    Leaves,
    Scanlines,
    Waves,
    Fireflies,
    Bokeh,
    Warp,
    Rain,
    Lava,
    Silk,
    Snow,
    Petals,
    Horizon,
    Lines,
    Facets,
}

impl Choice for BackgroundAnimation {
    const ALL: &'static [Self] = &[
        Self::ThemeDefault,
        Self::None,
        Self::Aurora,
        Self::Embers,
        Self::Leaves,
        Self::Scanlines,
        Self::Waves,
        Self::Fireflies,
        Self::Bokeh,
        Self::Warp,
        Self::Rain,
        Self::Lava,
        Self::Silk,
        Self::Snow,
        Self::Petals,
        Self::Horizon,
        Self::Lines,
        Self::Facets,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::ThemeDefault => "Theme's own",
            Self::None => "None",
            Self::Aurora => "Aurora",
            Self::Embers => "Embers",
            Self::Leaves => "Leaves",
            Self::Scanlines => "Scanlines",
            Self::Waves => "Waves",
            Self::Fireflies => "Fireflies",
            Self::Bokeh => "Bokeh",
            Self::Warp => "Warp",
            Self::Rain => "Rain",
            Self::Lava => "Lava",
            Self::Silk => "Silk",
            Self::Snow => "Snow",
            Self::Petals => "Petals",
            Self::Horizon => "Horizon",
            Self::Lines => "Lines",
            Self::Facets => "Facets",
        }
    }
}

impl BackgroundAnimation {
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|animation| animation.label().eq_ignore_ascii_case(name))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animations {
    #[default]
    Full,
    Reduced,
    Off,
}

impl Choice for Animations {
    const ALL: &'static [Self] = &[Self::Full, Self::Reduced, Self::Off];

    fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Reduced => "Reduced",
            Self::Off => "Off",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorEffect {
    #[default]
    None,
    Glow,
    Spotlight,
    Ring,
    Ripples,
    Trail,
}

impl Choice for CursorEffect {
    const ALL: &'static [Self] = &[
        Self::None,
        Self::Glow,
        Self::Spotlight,
        Self::Ring,
        Self::Ripples,
        Self::Trail,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Glow => "Glow",
            Self::Spotlight => "Spotlight",
            Self::Ring => "Ring",
            Self::Ripples => "Ripples",
            Self::Trail => "Trail",
        }
    }
}

pub const CURSOR_EFFECT_SIZES: RangeInclusive<u32> = 40..=200;
pub const CURSOR_EFFECT_SIZE_STEP: u32 = 10;
const DEFAULT_CURSOR_EFFECT_SIZE: u32 = 100;

pub const TEXT_SIZES: RangeInclusive<u32> = 80..=150;
pub const TEXT_SIZE_STEP: u32 = 10;
const DEFAULT_TEXT_SIZE: u32 = 100;
pub const BACKGROUND_DIMMINGS: RangeInclusive<u32> = 0..=80;
pub const BACKGROUND_DIMMING_STEP: u32 = 5;
const DEFAULT_BACKGROUND_DIMMING: u32 = 35;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    #[default]
    None,
    Animation,
    AppFont,
    GameFont,
    Cursor,
    IconColor,
    Color(Slot),
}

#[derive(Debug, Clone)]
pub struct ImportedFont {
    pub family: String,
    pub weight: u16,
    pub file: PathBuf,
    pub bytes: Arc<[u8]>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportedFonts(pub Rc<Vec<ImportedFont>>);

#[derive(Debug, Clone, Default)]
pub struct BackgroundImage(pub Option<iced::widget::image::Handle>);

#[derive(Debug, Clone, Default)]
pub struct ImportedThemes(pub Rc<Vec<ImportedTheme>>);

impl ImportedThemes {
    pub fn named(&self, name: &str) -> Option<&ImportedTheme> {
        self.0.iter().find(|theme| theme.name == name)
    }
}

impl Choice for Theme {
    const ALL: &'static [Self] = &[
        Self::GridLight,
        Self::GridDark,
        Self::Monochrome,
        Self::Aurora,
        Self::Wave,
        Self::Ember,
        Self::Forest,
        Self::Midnight,
        Self::Paper,
        Self::Sakura,
        Self::Phosphor,
        Self::Prism,
        Self::HighContrast,
        Self::Niko,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::GridLight => "Grid Light",
            Self::GridDark => "Grid Dark",
            Self::Monochrome => "Monochrome",
            Self::Aurora => "Aurora",
            Self::Wave => "Wave",
            Self::Ember => "Ember",
            Self::Forest => "Forest",
            Self::Midnight => "Midnight",
            Self::Paper => "Paper",
            Self::Sakura => "Sakura",
            Self::Phosphor => "Phosphor",
            Self::Prism => "Prism",
            Self::HighContrast => "High Contrast",
            Self::Niko => "Niko",
        }
    }
}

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
        saved {
            $($(#[$attribute:meta])* $saved:ident $set_saved:ident: $saved_value:ty $(= $default:expr)?,)*
        }
        unsaved { $($unsaved:ident $set_unsaved:ident: $unsaved_value:ty,)* }
    ) => {
        #[derive(Default)]
        struct Properties {
            $($saved: RefCell<$saved_value>,)*
            $($unsaved: RefCell<$unsaved_value>,)*
        }

        #[derive(Serialize, Deserialize)]
        #[serde(default)]
        struct SavedSettings {
            $($(#[$attribute])* $saved: $saved_value,)*
        }

        impl Default for SavedSettings {
            fn default() -> Self {
                Self { $($saved: value_or_default!($($default)?),)* }
            }
        }

        impl SavedSettings {
            const FIELDS: &[&str] = &[$(stringify!($saved),)*];

            fn of(state: &AppState) -> Self {
                Self { $($saved: state.$saved(),)* }
            }

            fn apply_to(self, state: &AppState) {
                $(state.0.properties.$saved.replace(self.$saved);)*
            }
        }

        impl AppState {
            pub fn saved_value(&self, name: &str) -> Option<toml::Value> {
                match name {
                    $(stringify!($saved) => toml::Value::try_from(self.$saved()).ok(),)*
                    _ => None,
                }
            }

            pub fn set_saved_value(&self, name: &str, value: toml::Value) -> bool {
                match name {
                    $(stringify!($saved) => value
                        .try_into::<$saved_value>()
                        .map(|value| self.$set_saved(value))
                        .is_ok(),)*
                    _ => false,
                }
            }

            pub fn detached_copy(&self) -> Self {
                let copy = Self::default();
                $(copy.0.properties.$saved.replace(self.$saved());)*
                copy
            }

            app_state_accessors! {
                $($saved $set_saved: $saved_value,)*
                $($unsaved $set_unsaved: $unsaved_value,)*
            }
        }
    };
}

macro_rules! app_state_accessors {
    ($($name:ident $set:ident: $value:ty,)*) => {
        const PROPERTIES: &[&str] = &[$(stringify!($name),)*];

        $(
            pub fn $name(&self) -> $value {
                self.0.properties.$name.borrow().clone()
            }

            pub fn $set(&self, value: impl Into<$value>) {
                self.0.properties.$name.replace(value.into());
                self.notify(stringify!($name));
            }
        )*

        pub fn property<T: 'static>(&self, name: &str) -> T {
            let value: Box<dyn Any> = match property_called(name) {
                $(stringify!($name) => Box::new(self.$name()),)*
                _ => unreachable!("every property is listed above"),
            };
            *value
                .downcast()
                .unwrap_or_else(|_| panic!("{name} is read as the wrong type"))
        }

        pub fn set_property<T: 'static>(&self, name: &str, value: T) {
            let value: Box<dyn Any> = Box::new(value);
            match property_called(name) {
                $(stringify!($name) => self.$set(
                    *value
                        .downcast::<$value>()
                        .unwrap_or_else(|_| panic!("{name} is set to the wrong type")),
                ),)*
                _ => unreachable!("every property is listed above"),
            }
        }
    };
}

fn property_called(name: &str) -> &'static str {
    let is_named = |property: &&&str| {
        property.len() == name.len()
            && property
                .bytes()
                .zip(name.bytes())
                .all(|(wanted, given)| wanted == given || (wanted == b'_' && given == b'-'))
    };
    AppState::PROPERTIES
        .iter()
        .find(is_named)
        .unwrap_or_else(|| panic!("AppState has no property called {name}"))
}

app_state_properties! {
    saved {
        launch_mode set_launch_mode: LaunchMode,
        renderer set_renderer: Renderer,
        presentation_mode set_presentation_mode: PresentationMode,
        opengl_swap_interval set_opengl_swap_interval: SwapInterval,
        title_bar set_title_bar: TitleBar,
        rosemary_package set_rosemary_package: PreferredPackage,
        command_key set_command_key: CommandKey,
        death_sound set_death_sound: DeathSound,
        cursor_style set_cursor_style: CursorStyle,
        font_style set_font_style: FontStyle,
        tui_accent set_tui_accent: TuiAccent,
        interface set_interface: Interface,
        run_in_background set_run_in_background: bool,
        discord_rich_presence set_discord_rich_presence: bool,
        runner set_runner: String = QUADRA_RUNNER.to_owned(),
        #[serde(skip_serializing_if = "String::is_empty")]
        custom_runner_path set_custom_runner_path: String,
        prefix set_prefix: String = QUADRA_PREFIX.to_owned(),
        gpu set_gpu: String = AUTOMATIC_GPU.to_owned(),
        mangohud set_mangohud: bool,
        display_sync set_display_sync: bool,
        fast_color_blending set_fast_color_blending: bool = true,
        refresh_rate set_refresh_rate: u32 = USE_MONITOR_REFRESH_RATE,
        show_menu_bar set_show_menu_bar: bool = true,
        #[serde(rename = "ctrl_edit_shortcuts")]
        ctrl_for_edit_shortcuts set_ctrl_for_edit_shortcuts: bool = true,
        plain_ctrl_click set_plain_ctrl_click: bool = true,
        #[serde(skip_serializing_if = "String::is_empty")]
        launch_wrapper set_launch_wrapper: String,
        studio_runner set_studio_runner: String = SAME_RUNNER_AS_PLAYER.to_owned(),
        studio_launch_wrapper set_studio_launch_wrapper: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        preferred_region set_preferred_region: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        custom_death_sound set_custom_death_sound: String,
        old_character_sounds set_old_character_sounds: bool,
        #[serde(skip_serializing_if = "String::is_empty")]
        custom_cursor set_custom_cursor: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        custom_font set_custom_font: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        icon_color set_icon_color: String,
        quadra_logo_in_roblox set_quadra_logo_in_roblox: bool,
        custom_mods set_custom_mods: bool = true,
        hide_launcher_while_playing set_hide_launcher_while_playing: bool,
        open_after_exit set_open_after_exit: bool,
        show_playtime set_show_playtime: bool = true,
        playtime_seconds set_playtime_seconds: u64,
        notify_server_location set_notify_server_location: bool,
        cpu_core_limit set_cpu_core_limit: u32,
        video_memory_mb set_video_memory_mb: u32,
        block_telemetry set_block_telemetry: bool,
        web_window set_web_window: bool,
        web_compositing set_web_compositing: bool,
        late_warp set_late_warp: bool,
        late_warp_ahead set_late_warp_ahead: u32,
        reflex set_reflex: Reflex,
        reflex_fps set_reflex_fps: u32,
        tick_fps set_tick_fps: u32,
        mouse_smooth set_mouse_smooth: u32 = DEFAULT_MOUSE_SMOOTHING,
        tick_on_input set_tick_on_input: bool = true,
        tick_on_server set_tick_on_server: bool = true,
        smooth_edges set_smooth_edges: u32,
        corner_shadows set_corner_shadows: u32,
        lamp_shadows set_lamp_shadows: u32,
        sun_shadows set_sun_shadows: u32,
        shine set_shine: u32,
        lamp_glow set_lamp_glow: u32,
        #[serde(skip_serializing_if = "String::is_empty")]
        dlss_directory set_dlss_directory: String,
        smooth_motion set_smooth_motion: bool,
        render_scale set_render_scale: u32 = FULL_RENDER_SCALE,
        upscaler set_upscaler: Upscaler,
        background_fps set_background_fps: u32,
        main_thread_core set_main_thread_core: MainThreadCore,
        #[serde(skip_serializing_if = "String::is_empty")]
        spare_cpus set_spare_cpus: String,
        lock_spins set_lock_spins: u32 = DEFAULT_LOCK_SPINS,
        huge_pages set_huge_pages: bool,
        dead_flags set_dead_flags: bool,
        confine_pointer set_confine_pointer: bool,
        pin_performance_cores set_pin_performance_cores: bool,
        memory_scout set_memory_scout: bool,
        #[serde(skip_serializing_if = "String::is_empty")]
        audio_input set_audio_input: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        key_map set_key_map: String,
        health_log set_health_log: bool,
        rays set_rays: Rays,
        ray_light set_ray_light: u32 = *RAY_LIGHTS.end(),
        light_bounces set_light_bounces: u32 = DEFAULT_LIGHT_BOUNCES,
        frame_generation set_frame_generation: bool,
        auto_quality set_auto_quality: u32,
        world_scale set_world_scale: u32 = *WORLD_SCALES.end(),
        least_graphics set_least_graphics: bool,
        shadow_every set_shadow_every: u32 = *REDRAWN_EVERY.start(),
        reflection_every set_reflection_every: u32 = *REDRAWN_EVERY.start(),
        motion_blur set_motion_blur: u32,
        shadow_sharpness set_shadow_sharpness: u32,
        cloud_detail set_cloud_detail: u32 = *CLOUD_DETAILS.start(),
        hdr_peak set_hdr_peak: u32,
        #[serde(skip_serializing_if = "String::is_empty")]
        materials_directory set_materials_directory: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        photo_directory set_photo_directory: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        dlss5_directory set_dlss5_directory: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        stereo set_stereo: String,
        gpu_overlay set_gpu_overlay: bool,
        advanced_settings_visible set_advanced_settings_visible: bool,
        system_title_bar set_system_title_bar: bool,
        theme set_theme: Theme,
        corners set_corners: Corners,
        spacing set_spacing: Spacing,
        depth set_depth: Depth,
        bar_place set_bar_place: BarPlace,
        play_backdrop set_play_backdrop: PlayBackdrop,
        show_recent_games set_show_recent_games: bool = true,
        show_loadouts set_show_loadouts: bool = true,
        theme_follows_system set_theme_follows_system: bool = true,
        day_theme set_day_theme: Theme = Theme::GridLight,
        night_theme set_night_theme: Theme = Theme::GridDark,
        #[serde(skip_serializing_if = "String::is_empty")]
        imported_theme set_imported_theme: String,
        background_animation set_background_animation: BackgroundAnimation,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        animation_colors set_animation_colors: Vec<String>,
        animations set_animations: Animations,
        cursor_effect set_cursor_effect: CursorEffect,
        cursor_effect_size set_cursor_effect_size: u32 = DEFAULT_CURSOR_EFFECT_SIZE,
        grid_bulge set_grid_bulge: bool,
        #[serde(skip_serializing_if = "String::is_empty")]
        background_picture set_background_picture: String,
        background_dimming set_background_dimming: u32 = DEFAULT_BACKGROUND_DIMMING,
        #[serde(skip_serializing_if = "String::is_empty")]
        ui_font set_ui_font: String,
        text_size set_text_size: u32 = DEFAULT_TEXT_SIZE,
        adaptive set_adaptive: bool = true,
        get_game_art set_get_game_art: bool = true,
        #[serde(skip_serializing_if = "String::is_empty")]
        background_color set_background_color: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        panel_color set_panel_color: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        accent_color set_accent_color: String,
        tui_transparent set_tui_transparent: bool,
        tui_animation set_tui_animation: bool = true,
        tui_animation_speed set_tui_animation_speed: u32 = DEFAULT_TUI_ANIMATION_SPEED,
        tui_compact set_tui_compact: bool,
        tui_show_logo set_tui_show_logo: bool = true,
        tui_rounded_borders set_tui_rounded_borders: bool = true,
        loadout set_loadout: String,
        environment_variables set_environment_variables: EnvironmentVariables,
        game_loadouts set_game_loadouts: GameLoadouts,
        loadouts set_loadouts: Loadouts,
        fast_flags set_fast_flags: FastFlags,
        studio_environment_variables set_studio_environment_variables: EnvironmentVariables,
        studio_fast_flags set_studio_fast_flags: FastFlags,
    }
    unsaved {
        available_runners set_available_runners: Vec<String>,
        available_studio_runners set_available_studio_runners: Vec<String>,
        available_prefixes set_available_prefixes: Vec<String>,
        available_gpus set_available_gpus: Vec<String>,
        imported_themes set_imported_themes: ImportedThemes,
        imported_fonts set_imported_fonts: ImportedFonts,
        background_image set_background_image: BackgroundImage,
        darwin_base_installed set_darwin_base_installed: bool,
        newer_darwin_base set_newer_darwin_base: String,
        newer_quadra_rosemary set_newer_quadra_rosemary: String,
        rosemary_versions set_rosemary_versions: RosemaryVersions,
        regions set_regions: Regions,
        roblox_settings set_roblox_settings: RobloxSettings,
        server_history set_server_history: ServerHistory,
        game_art set_game_art: GameArt,
        shown_place_id set_shown_place_id: u64,
        shown_art set_shown_art: ShownArt,
        starting_player set_starting_player: bool,
        running_place set_running_place: Option<u64>,
        has_joined set_has_joined: bool,
        minutes_played set_minutes_played: u32,
        next_game set_next_game: Option<NextGame>,
        can_cancel_start set_can_cancel_start: bool,
        start_problem set_start_problem: Option<StartProblem>,
        leaving_question set_leaving_question: Option<LeavingQuestion>,
        signed_in set_signed_in: bool,
        available_update set_available_update: String,
        update_status set_update_status: String,
        first_launch set_first_launch: bool,
        roblox_version set_roblox_version: String,
        studio_version set_studio_version: String,
        selected_client set_selected_client: Client,
        player_session set_player_session: Session,
        studio_session set_studio_session: Session,
        running set_running: bool,
        busy set_busy: bool,
        task_description set_task_description: String,
        task_progress set_task_progress: f64,
        error_message set_error_message: String,
        roblox_installed set_roblox_installed: bool,
        studio_installed set_studio_installed: bool,
        rosemary_installed set_rosemary_installed: bool,
        can_play set_can_play: bool,
        can_open_studio set_can_open_studio: bool,
        open_picker set_open_picker: Picker,
        edited_number set_edited_number: EditedNumber,
        color_history set_color_history: ColorHistory,
        previewed_colors set_previewed_colors: Option<ThreeColors>,
        draws_in_software set_draws_in_software: bool,
        system_reduces_motion set_system_reduces_motion: bool,
        system_prefers_dark set_system_prefers_dark: bool,
        window_button_layout set_window_button_layout: String,
    }
}

pub type HandlerId = u64;

type PropertyHandler = Rc<dyn Fn(&AppState)>;
type LogHandler = Rc<dyn Fn(&AppState, Client, LogChange<'_>)>;

#[derive(Clone, Copy)]
pub enum LogChange<'a> {
    Cleared,
    Appended(&'a str),
}

#[derive(Default)]
struct Handlers {
    next_id: HandlerId,
    property: Vec<(HandlerId, &'static str, PropertyHandler)>,
    log: Vec<LogHandler>,
}

#[derive(Default)]
struct Inner {
    properties: Properties,
    handlers: RefCell<Handlers>,
    pending_save: RefCell<Option<Source>>,
    player_log: RefCell<String>,
    studio_log: RefCell<String>,
}

#[derive(Clone, Default)]
pub struct AppState(Rc<Inner>);

fn append_bounded(log: &mut String, text: &str) {
    log.push_str(text);
    if log.len() <= LONGEST_LOG_BYTES * 2 {
        return;
    }
    let oldest_kept = log.len() - LONGEST_LOG_BYTES;
    let line_start = log.as_bytes()[oldest_kept..]
        .iter()
        .position(|&byte| byte == b'\n')
        .map(|line_end| oldest_kept + line_end + 1);
    if let Some(line_start) = line_start {
        log.drain(..line_start);
    }
}

fn clamped(value: u32, range: &RangeInclusive<u32>) -> u32 {
    value.clamp(*range.start(), *range.end())
}

impl AppState {
    pub fn put_back(&self, properties: &[&str]) {
        self.set_edited_number(EditedNumber::None);
        let usual = Self::default();
        SavedSettings::default().apply_to(&usual);
        for property in properties {
            if let Some(value) = usual.saved_value(property) {
                self.set_saved_value(property, value);
            }
        }
    }

    pub fn motion(&self) -> Animations {
        match self.animations() {
            Animations::Full if self.system_reduces_motion() => Animations::Reduced,
            chosen => chosen,
        }
    }

    pub fn load() -> Self {
        let LoadedSettings {
            mut settings,
            file_existed,
            problem,
            save_repaired_settings,
            in_file,
        } = read_saved_settings();
        if settings.font_style == FontStyle::Stock && !settings.custom_font.is_empty() {
            settings.font_style = FontStyle::Custom;
        }
        settings.text_size = clamped(settings.text_size, &TEXT_SIZES);
        settings.cursor_effect_size = clamped(settings.cursor_effect_size, &CURSOR_EFFECT_SIZES);
        settings.late_warp_ahead = clamped(settings.late_warp_ahead, &LATE_WARP_AHEADS);
        settings.mouse_smooth = clamped(settings.mouse_smooth, &MOUSE_SMOOTHINGS);
        settings.render_scale = clamped(settings.render_scale, &RENDER_SCALES);
        for strength in [
            &mut settings.smooth_edges,
            &mut settings.corner_shadows,
            &mut settings.lamp_shadows,
            &mut settings.sun_shadows,
            &mut settings.shine,
            &mut settings.lamp_glow,
            &mut settings.motion_blur,
            &mut settings.shadow_sharpness,
        ] {
            *strength = clamped(*strength, &EFFECT_STRENGTHS);
        }
        settings.ray_light = clamped(settings.ray_light, &RAY_LIGHTS);
        settings.light_bounces = clamped(settings.light_bounces, &LIGHT_BOUNCES);
        settings.world_scale = clamped(settings.world_scale, &WORLD_SCALES);
        settings.shadow_every = clamped(settings.shadow_every, &REDRAWN_EVERY);
        settings.reflection_every = clamped(settings.reflection_every, &REDRAWN_EVERY);
        settings.cloud_detail = clamped(settings.cloud_detail, &CLOUD_DETAILS);
        settings.background_dimming = clamped(settings.background_dimming, &BACKGROUND_DIMMINGS);
        settings.tui_animation_speed = clamped(settings.tui_animation_speed, &TUI_ANIMATION_SPEEDS);

        let state = Self::default();
        state.set_available_runners(vec![QUADRA_RUNNER.to_owned()]);
        state.set_available_prefixes(vec![
            QUADRA_PREFIX.to_owned(),
            ROSEMARY_DEFAULT_PREFIX.to_owned(),
        ]);
        state.set_available_gpus(gpus_until_listed(&settings.gpu));
        state.set_first_launch(!file_existed);
        settings.apply_to(&state);

        state.connect_properties_notify(SavedSettings::FIELDS, Self::schedule_save);
        state.follow_properties(&["available-runners"], Self::offer_runners_to_studio);
        state.follow_properties(&PROPERTIES_THAT_DECIDE_CAN_PLAY, Self::update_can_play);
        state.follow_properties(&PROPERTIES_THAT_DECIDE_RUNNING, Self::update_running);

        if state.first_launch() || save_repaired_settings {
            state.schedule_save();
        }

        if let Some(problem) = problem {
            let state = state.clone();
            main_loop::idle_once(move || state.report_error(&problem));
        }

        KNOWN_SETTINGS.set(in_file);
        state
    }

    fn notify(&self, property: &'static str) {
        let handlers: Vec<PropertyHandler> = self
            .0
            .handlers
            .borrow()
            .property
            .iter()
            .filter(|(_, followed, _)| *followed == property)
            .map(|(_, _, handler)| handler.clone())
            .collect();
        for handler in handlers {
            handler(self);
        }
    }

    pub fn connect_property_notify(&self, property: &str, handler: impl Fn(&Self) + 'static) {
        self.connect_properties_notify(&[property], handler);
    }

    pub fn connect_properties_notify(
        &self,
        properties: &[&str],
        handler: impl Fn(&Self) + 'static,
    ) -> Vec<HandlerId> {
        let handler: PropertyHandler = Rc::new(handler);
        let mut handlers = self.0.handlers.borrow_mut();
        properties
            .iter()
            .map(|property| {
                handlers.next_id += 1;
                let id = handlers.next_id;
                handlers
                    .property
                    .push((id, property_called(property), handler.clone()));
                id
            })
            .collect()
    }

    pub fn follow_properties(&self, properties: &[&str], handler: impl Fn(&Self) + 'static) {
        handler(self);
        self.connect_properties_notify(properties, handler);
    }

    pub fn disconnect(&self, id: HandlerId) {
        self.0
            .handlers
            .borrow_mut()
            .property
            .retain(|(handler_id, _, _)| *handler_id != id);
    }

    pub fn report_error(&self, message: &str) {
        eprintln!("{message}");
        self.set_error_message(message);
    }

    fn offer_runners_to_studio(&self) {
        let runners: Vec<String> = std::iter::once(SAME_RUNNER_AS_PLAYER.to_owned())
            .chain(self.available_runners())
            .collect();
        self.set_available_studio_runners(runners);
    }

    fn log_of(&self, client: Client) -> &RefCell<String> {
        match client {
            Client::Player => &self.0.player_log,
            Client::Studio => &self.0.studio_log,
        }
    }

    pub fn log(&self, client: Client) -> String {
        self.log_of(client).borrow().clone()
    }

    pub fn clear_log(&self, client: Client) {
        self.log_of(client).borrow_mut().clear();
        self.emit_log_change(client, LogChange::Cleared);
    }

    pub fn append_log(&self, client: Client, text: &str) {
        append_bounded(&mut self.log_of(client).borrow_mut(), text);
        self.emit_log_change(client, LogChange::Appended(text));
    }

    fn emit_log_change(&self, client: Client, change: LogChange<'_>) {
        let handlers = self.0.handlers.borrow().log.clone();
        for handler in handlers {
            handler(self, client, change);
        }
    }

    pub fn connect_log_changed(&self, handler: impl Fn(&Self, Client, LogChange<'_>) + 'static) {
        self.0.handlers.borrow_mut().log.push(Rc::new(handler));
    }

    pub fn connect_log_appended(&self, handler: impl Fn(&Self, Client, &str) + 'static) {
        self.connect_log_changed(move |state, client, change| {
            if let LogChange::Appended(text) = change {
                handler(state, client, text);
            }
        });
    }

    pub fn save_pending_changes(&self) {
        if let Some(pending_save) = self.0.pending_save.take() {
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

    pub fn shown_game(&self) -> Option<Game> {
        let mut games = self.server_history().games();
        let shown = self.shown_place_id();
        let position = games
            .iter()
            .position(|game| game.places.contains(&shown))
            .unwrap_or_default();
        (position < games.len()).then(|| games.swap_remove(position))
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

    pub fn fast_flags_of(&self, client: Client) -> FastFlags {
        match client {
            Client::Player => self.fast_flags(),
            Client::Studio => self.studio_fast_flags(),
        }
    }

    pub fn set_fast_flags_of(&self, client: Client, value: impl Into<FastFlags>) {
        match client {
            Client::Player => self.set_fast_flags(value),
            Client::Studio => self.set_studio_fast_flags(value),
        }
    }

    pub fn environment_variables_of(&self, client: Client) -> EnvironmentVariables {
        match client {
            Client::Player => self.environment_variables(),
            Client::Studio => self.studio_environment_variables(),
        }
    }

    pub fn set_environment_variables_of(
        &self,
        client: Client,
        value: impl Into<EnvironmentVariables>,
    ) {
        match client {
            Client::Player => self.set_environment_variables(value),
            Client::Studio => self.set_studio_environment_variables(value),
        }
    }

    pub fn launch_wrapper_of(&self, client: Client) -> String {
        match client {
            Client::Player => self.launch_wrapper(),
            Client::Studio => self.studio_launch_wrapper(),
        }
    }

    pub fn set_launch_wrapper_of(&self, client: Client, value: impl Into<String>) {
        match client {
            Client::Player => self.set_launch_wrapper(value),
            Client::Studio => self.set_studio_launch_wrapper(value),
        }
    }

    fn update_running(&self) {
        let running = Client::ALL
            .into_iter()
            .any(|client| self.is_running(client));
        if self.running() != running {
            self.set_running(running);
        }
    }

    fn update_can_play(&self) {
        let runner_will_be_installed_on_play = self.runner() == QUADRA_RUNNER;
        let runner_is_ready = self.rosemary_installed() || runner_will_be_installed_on_play;

        let can_play = self.roblox_installed() && runner_is_ready;
        if self.can_play() != can_play {
            self.set_can_play(can_play);
        }

        let can_open_studio = self.studio_installed() && runner_is_ready;
        if self.can_open_studio() != can_open_studio {
            self.set_can_open_studio(can_open_studio);
        }
    }

    fn schedule_save(&self) {
        if let Some(previous_save) = self.0.pending_save.take() {
            previous_save.remove();
        }

        let state = self.clone();
        let pending_save = main_loop::timeout_once(SAVE_DELAY_AFTER_LAST_CHANGE, move || {
            state.0.pending_save.take();
            state.save();
        });

        self.0.pending_save.replace(Some(pending_save));
    }

    fn save(&self) {
        if let Err(error) = write_saved_settings(&SavedSettings::of(self)) {
            eprintln!(
                "Failed to save settings to {}: {error}",
                settings_path().display()
            );
        }
    }
}

#[cfg(test)]
impl AppState {
    pub fn settings_file(&self) -> String {
        toml::to_string_pretty(&SavedSettings::of(self)).unwrap()
    }

    pub fn from_settings_file(contents: &str) -> Self {
        let state = Self::default();
        parse_settings(contents).0.apply_to(&state);
        state
    }
}

fn gpus_until_listed(saved_gpu: &str) -> Vec<String> {
    let mut gpus = vec![AUTOMATIC_GPU.to_owned()];
    if saved_gpu != AUTOMATIC_GPU {
        gpus.push(saved_gpu.to_owned());
    }
    gpus
}

pub fn settings_path() -> PathBuf {
    config_directory().join("quadra").join("config.toml")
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
    let table = cursor_glow_as_cursor_effect(table);
    let table = theme_from_other_versions(table);
    let table = colors_stay_as_chosen(table);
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

fn colors_stay_as_chosen(mut table: toml::Table) -> toml::Table {
    table.entry("adaptive").or_insert(false.into());
    table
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

fn cursor_glow_as_cursor_effect(mut table: toml::Table) -> toml::Table {
    let glowed = table
        .remove("cursor_glow")
        .is_some_and(|glow| glow.as_bool() == Some(true));
    if glowed && !table.contains_key("cursor_effect") {
        table.insert("cursor_effect".to_owned(), "glow".into());
    }
    table
}

fn theme_from_other_versions(mut table: toml::Table) -> toml::Table {
    if table.contains_key("theme_follows_system") {
        return table;
    }
    let was_saved_by_gtk_version = table.contains_key("animated_backgrounds");
    let shown_import = table
        .get("imported_theme")
        .and_then(toml::Value::as_str)
        .and_then(built_in_theme_called);
    let theme = table
        .get("theme")
        .and_then(toml::Value::as_str)
        .map(str::to_owned);

    match theme.as_deref() {
        Some("imported") => {
            table.remove("theme");
            if let Some(theme) = shown_import.and_then(|theme| toml::Value::try_from(theme).ok()) {
                table.insert("theme".to_owned(), theme);
                table.remove("imported_theme");
            }
        }
        chosen => {
            if was_saved_by_gtk_version {
                table.remove("imported_theme");
            }
            if matches!(chosen, Some("adwaita" | "system")) {
                table.remove("theme");
            }
        }
    }
    let follows_system = !table.contains_key("theme");
    table.insert("theme_follows_system".to_owned(), follows_system.into());
    table
}

fn built_in_theme_called(name: &str) -> Option<Theme> {
    Theme::ALL
        .iter()
        .copied()
        .find(|theme| theme.label() == name)
}

struct LoadedSettings {
    settings: SavedSettings,
    file_existed: bool,
    problem: Option<String>,
    save_repaired_settings: bool,
    in_file: Option<toml::Table>,
}

impl SettingsProblem {
    fn explanation(&self, kept_copy: Option<&Path>) -> String {
        let what_happened = match self {
            Self::Unparsable => {
                "Quadra couldn't read your settings file, so every setting is back to its default."
                    .to_owned()
            }
            Self::InvalidValues(names) => format!(
                "Some of your settings had values Quadra doesn't understand, so they're back to their defaults: {}.",
                names.join(", ")
            ),
        };
        match kept_copy {
            Some(copy) => format!(
                "{what_happened} A copy of the old file is at {}.",
                copy.display()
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

fn read_saved_settings() -> LoadedSettings {
    let path = settings_path();

    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return LoadedSettings {
                settings: SavedSettings::default(),
                file_existed: false,
                problem: None,
                save_repaired_settings: false,
                in_file: None,
            };
        }
        Err(error) => {
            return LoadedSettings {
                settings: SavedSettings::default(),
                file_existed: true,
                problem: Some(format!(
                    "Quadra couldn't open your settings file at {} ({error}), so it's using the default settings for now.",
                    path.display()
                )),
                save_repaired_settings: false,
                in_file: None,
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
        in_file: contents.parse().ok(),
    }
}

fn write_saved_settings(settings: &SavedSettings) -> Result<(), Box<dyn Error>> {
    let path = settings_path();
    let unfinished_path = path.with_extension("toml.partial");
    let settings = toml::Table::try_from(settings)?;

    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let on_disk = fs::read_to_string(&path)
        .ok()
        .and_then(|contents| contents.parse::<toml::Table>().ok());
    let known = KNOWN_SETTINGS.with_borrow(Clone::clone);
    let written = match (on_disk, known) {
        (Some(on_disk), Some(known)) => with_changes(on_disk, &known, &settings),
        _ => settings.clone(),
    };
    fs::write(&unfinished_path, toml::to_string_pretty(&written)?)?;
    fs::rename(&unfinished_path, &path)?;
    KNOWN_SETTINGS.set(Some(settings));

    Ok(())
}

fn with_changes(
    mut on_disk: toml::Table,
    known: &toml::Table,
    settings: &toml::Table,
) -> toml::Table {
    for (name, value) in settings {
        if known.get(name) != Some(value) || !on_disk.contains_key(name) {
            on_disk.insert(name.clone(), value.clone());
        }
    }
    for name in SavedSettings::FIELDS {
        if known.contains_key(*name) && !settings.contains_key(*name) {
            on_disk.remove(*name);
        }
    }
    on_disk
}

thread_local! {
    static KNOWN_SETTINGS: RefCell<Option<toml::Table>> = const { RefCell::new(None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen_theme(contents: &str) -> (Option<Theme>, String) {
        let (settings, problem) = parse_settings(contents);
        assert!(problem.is_none(), "{contents}");
        let theme = (!settings.theme_follows_system).then_some(settings.theme);
        (theme, settings.imported_theme)
    }

    #[test]
    fn themes_saved_by_older_versions_load() {
        for system in ["", "theme = \"adwaita\"", "theme = \"system\""] {
            assert_eq!(chosen_theme(system), (None, String::new()));
        }
        for (saved, theme) in [
            ("grid", Theme::GridDark),
            ("grid-dark", Theme::GridDark),
            ("grid-light", Theme::GridLight),
            ("aurora", Theme::Aurora),
        ] {
            let saved = format!("theme = \"{saved}\"");
            assert_eq!(chosen_theme(&saved), (Some(theme), String::new()));
        }
    }

    #[test]
    fn themes_saved_by_the_gtk_version_load() {
        let saved = |theme: &str, imported: &str| {
            format!(
                "theme = \"{theme}\"\nimported_theme = \"{imported}\"\nanimated_backgrounds = false"
            )
        };
        assert_eq!(
            chosen_theme(&saved("imported", "High Contrast")),
            (Some(Theme::HighContrast), String::new())
        );
        assert_eq!(
            chosen_theme(&saved("imported", "My theme")),
            (None, "My theme".to_owned())
        );
        assert_eq!(
            chosen_theme(&saved("monochrome", "My theme")),
            (Some(Theme::Monochrome), String::new())
        );
        assert_eq!(
            chosen_theme(&saved("adwaita", "Aurora")),
            (None, String::new())
        );
    }

    #[test]
    fn a_chosen_theme_survives_saving_and_loading() {
        for &theme in Theme::ALL {
            let settings = SavedSettings {
                theme,
                theme_follows_system: false,
                ..SavedSettings::default()
            };
            let saved = toml::to_string_pretty(&settings).unwrap();
            assert_eq!(chosen_theme(&saved), (Some(theme), String::new()));
        }
        let saved = toml::to_string_pretty(&SavedSettings::default()).unwrap();
        assert_eq!(chosen_theme(&saved), (None, String::new()));
    }

    #[test]
    fn only_new_settings_take_colors_from_games() {
        assert!(SavedSettings::default().adaptive);
        assert!(!parse_settings("theme = \"niko\"").0.adaptive);
        assert!(parse_settings("adaptive = true").0.adaptive);
    }

    #[test]
    fn the_old_cursor_glow_becomes_a_cursor_effect() {
        let effect_of = |contents: &str| parse_settings(contents).0.cursor_effect;
        assert_eq!(effect_of("cursor_glow = true"), CursorEffect::Glow);
        assert_eq!(effect_of("cursor_glow = false"), CursorEffect::None);
        assert_eq!(
            effect_of("cursor_glow = true\ncursor_effect = \"ring\""),
            CursorEffect::Ring
        );
    }

    #[test]
    fn a_long_session_keeps_only_its_newest_log_lines() {
        let state = AppState::default();
        let line = format!("{}é\n", "x".repeat(1_000));
        for _ in 0..(3 * LONGEST_LOG_BYTES / line.len()) {
            state.append_log(Client::Player, &line);
        }
        state.append_log(Client::Player, "newest\n");

        let log = state.log(Client::Player);
        assert!(log.len() <= LONGEST_LOG_BYTES * 2);
        assert!(log.starts_with('x') && log.ends_with("newest\n"));
        assert!(
            log.lines()
                .rev()
                .skip(1)
                .all(|kept| kept == line.trim_end())
        );
    }

    #[test]
    fn properties_are_reachable_by_name() {
        let state = AppState::default();
        state.set_property("text-size", 120u32);
        assert_eq!(state.text_size(), 120);
        assert_eq!(state.property::<u32>("text_size"), 120);
    }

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
    fn saving_and_loading_keeps_every_setting() {
        let settings = SavedSettings {
            runner: "Butter".to_owned(),
            theme: Theme::GridDark,
            launch_wrapper: "gamemoderun".to_owned(),
            ..SavedSettings::default()
        };
        let (loaded, problem) = parse_settings(&toml::to_string_pretty(&settings).unwrap());
        assert!(problem.is_none());
        assert_eq!(loaded.runner, "Butter");
        assert_eq!(loaded.theme, Theme::GridDark);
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
        let state = AppState::default();
        state.set_selected_client(Client::Studio);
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

    #[test]
    fn saving_keeps_what_another_quadra_changed() {
        let table = |text: &str| text.parse::<toml::Table>().unwrap();
        let known = table("shine = 0\nloadouts = []\ntheme = \"niko\"");
        let on_disk = table("shine = 0\nloadouts = [\"Evening\"]\ntheme = \"niko\"");
        let mine = table("shine = 60\nloadouts = []\ntheme = \"niko\"");
        assert_eq!(
            with_changes(on_disk, &known, &mine),
            table("shine = 60\nloadouts = [\"Evening\"]\ntheme = \"niko\"")
        );
    }

    fn saved_after_loading(contents: &str, change: impl Fn(&mut SavedSettings)) -> String {
        let in_file: toml::Table = contents.parse().unwrap();
        let (mut settings, _) = parse_settings(contents);
        change(&mut settings);
        let settings = toml::Table::try_from(&settings).unwrap();
        with_changes(in_file.clone(), &in_file, &settings).to_string()
    }

    #[test]
    fn cleared_settings_stay_cleared() {
        let contents = "imported_theme = \"Sunset\"\ntheme = \"paper\"\ntheme_follows_system = false\nlaunch_wrapper = \"broken\"\nfrom_a_newer_quadra = 1";
        let saved = saved_after_loading(contents, |settings| {
            settings.imported_theme.clear();
            settings.launch_wrapper.clear();
        });
        let (settings, _) = parse_settings(&saved);
        assert_eq!(settings.imported_theme, "");
        assert_eq!(settings.launch_wrapper, "");
        assert!(saved.contains("from_a_newer_quadra"));
    }

    #[test]
    fn repaired_settings_are_repaired_in_the_file_too() {
        for old in [
            "renderer = \"vulkan\"",
            "theme = \"adwaita\"",
            "title_bar = \"hidden\"",
        ] {
            let saved = saved_after_loading(old, |settings| settings.show_menu_bar = true);
            let (settings, problem) = parse_settings(&saved);
            assert!(problem.is_none(), "{old}");
            assert!(settings.show_menu_bar, "{old}");
        }
    }
}
