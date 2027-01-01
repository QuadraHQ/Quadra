use serde::{Deserialize, Serialize};
use std::error::Error;

pub mod fishstrap;
use std::fs;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const DESIGN_WIDTH: f32 = 1600.0;
pub const DESIGN_HEIGHT: f32 = 900.0;
pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+L";
pub const SCHEMA: u32 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PanelId {
    Servers,
    Badges,
    Games,
    Notes,
    History,
    Settings,
    Browser,
    Privacy,
}

impl PanelId {
    pub const ALL: [PanelId; 8] = [
        PanelId::Servers,
        PanelId::Badges,
        PanelId::Games,
        PanelId::Notes,
        PanelId::History,
        PanelId::Settings,
        PanelId::Browser,
        PanelId::Privacy,
    ];

    pub fn title(self) -> &'static str {
        match self {
            PanelId::Servers => "Servers",
            PanelId::Badges => "Badges",
            PanelId::Games => "Games",
            PanelId::Notes => "Notes",
            PanelId::History => "Game history",
            PanelId::Settings => "Settings",
            PanelId::Browser => "Browser",
            PanelId::Privacy => "Who can see you're online",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            PanelId::Servers => "servers",
            PanelId::Badges => "badges",
            PanelId::Games => "games",
            PanelId::Notes => "notes",
            PanelId::History => "game-history",
            PanelId::Settings => "settings",
            PanelId::Browser => "browser",
            PanelId::Privacy => "privacy",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|panel| panel.slug() == slug.trim())
    }

    pub fn has_chrome(self) -> bool {
        self != PanelId::Privacy
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelState {
    pub id: PanelId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub open: bool,
    pub pinned: bool,
}

impl PanelState {
    fn new(id: PanelId, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
            open: matches!(
                id,
                PanelId::Servers
                    | PanelId::Badges
                    | PanelId::Games
                    | PanelId::Notes
                    | PanelId::History
                    | PanelId::Settings
            ),
            pinned: false,
        }
    }

    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToastStyle {
    Corner,
    Floating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToastAnimation {
    Slide,
    SideSlide,
    Fade,
    Pop,
    None,
}

impl ToastAnimation {
    pub const ALL: [ToastAnimation; 5] = [
        ToastAnimation::Slide,
        ToastAnimation::SideSlide,
        ToastAnimation::Fade,
        ToastAnimation::Pop,
        ToastAnimation::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ToastAnimation::Slide => "Slide",
            ToastAnimation::SideSlide => "Side slide",
            ToastAnimation::Fade => "Fade",
            ToastAnimation::Pop => "Pop",
            ToastAnimation::None => "None",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToastSettings {
    pub style: ToastStyle,
    pub x: f32,
    pub y: f32,
    pub corner_radius: f32,
    pub scale: f32,
    pub opacity: f32,
    pub duration_seconds: u32,
    pub animation: ToastAnimation,
}

impl Default for ToastSettings {
    fn default() -> Self {
        Self {
            style: ToastStyle::Corner,
            x: 1.0,
            y: 1.0,
            corner_radius: 8.0,
            scale: 1.0,
            opacity: 1.0,
            duration_seconds: 6,
            animation: ToastAnimation::Slide,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub corner_radius: f32,
    pub scale: f32,
    pub opacity: f32,
    pub acrylic: bool,
    pub animations: bool,
    pub border_width: f32,
    pub border_opacity: f32,
    pub shadow: bool,
    pub text_scale: f32,
    pub header_height: f32,
    pub blur_intensity: f32,
    pub font_family: String,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            corner_radius: 10.0,
            scale: 1.0,
            opacity: 0.84,
            acrylic: true,
            animations: true,
            border_width: 1.5,
            border_opacity: 0.28,
            shadow: true,
            text_scale: 1.0,
            header_height: 30.0,
            blur_intensity: 0.55,
            font_family: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreset {
    FollowQuadra,
    Dark,
    Light,
    Monochrome,
    Aurora,
    Ember,
    Paper,
    Phosphor,
    Prism,
    Fishstrap,
    Custom,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 11] = [
        ThemePreset::FollowQuadra,
        ThemePreset::Dark,
        ThemePreset::Light,
        ThemePreset::Monochrome,
        ThemePreset::Aurora,
        ThemePreset::Ember,
        ThemePreset::Paper,
        ThemePreset::Phosphor,
        ThemePreset::Prism,
        ThemePreset::Fishstrap,
        ThemePreset::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::FollowQuadra => "Follow Quadra",
            ThemePreset::Dark => "Dark",
            ThemePreset::Light => "Light",
            ThemePreset::Monochrome => "Monochrome",
            ThemePreset::Aurora => "Aurora",
            ThemePreset::Ember => "Ember",
            ThemePreset::Paper => "Paper",
            ThemePreset::Phosphor => "Phosphor",
            ThemePreset::Prism => "Prism",
            ThemePreset::Fishstrap => "Fishstrap",
            ThemePreset::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeSettings {
    pub preset: ThemePreset,
    pub panel: String,
    pub card: String,
    pub border: String,
    pub text: String,
    pub secondary_text: String,
    pub accent: String,
    pub button: String,
    pub button_hover: String,
    pub dock: String,
    pub notification: String,
    pub shadow: String,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            preset: ThemePreset::Dark,
            panel: "#17181b".to_owned(),
            card: "#ffffff0e".to_owned(),
            border: "#ffffff".to_owned(),
            text: "#ececf1".to_owned(),
            secondary_text: "#a8a8b3".to_owned(),
            accent: "#6c93ff".to_owned(),
            button: "#ffffff14".to_owned(),
            button_hover: "#ffffff22".to_owned(),
            dock: "#141419".to_owned(),
            notification: "#131318".to_owned(),
            shadow: "#000000".to_owned(),
        }
    }
}

impl ThemeSettings {
    pub fn normalize(&mut self) {
        let defaults = ThemeSettings::default();
        self.panel = sanitize_color(&self.panel, &defaults.panel);
        self.card = sanitize_color(&self.card, &defaults.card);
        self.border = sanitize_color(&self.border, &defaults.border);
        self.text = sanitize_color(&self.text, &defaults.text);
        self.secondary_text = sanitize_color(&self.secondary_text, &defaults.secondary_text);
        self.accent = sanitize_color(&self.accent, &defaults.accent);
        self.button = sanitize_color(&self.button, &defaults.button);
        self.button_hover = sanitize_color(&self.button_hover, &defaults.button_hover);
        self.dock = sanitize_color(&self.dock, &defaults.dock);
        self.notification = sanitize_color(&self.notification, &defaults.notification);
        self.shadow = sanitize_color(&self.shadow, &defaults.shadow);
        if self.preset == ThemePreset::Fishstrap && !fishstrap::is_stock(self) {
            self.preset = ThemePreset::Custom;
        }
    }
}

pub fn theme_preset(preset: ThemePreset, current: &ThemeSettings) -> ThemeSettings {
    if preset == ThemePreset::Custom {
        let mut theme = current.clone();
        theme.preset = ThemePreset::Custom;
        return theme;
    }
    if preset == ThemePreset::Fishstrap {
        return crate::fishstrap::theme();
    }
    let mut theme = current.clone();
    theme.preset = preset;
    match preset {
        ThemePreset::FollowQuadra | ThemePreset::Dark => {
            theme.panel = "#17181b".to_owned();
            theme.card = "#ffffff0e".to_owned();
            theme.border = "#ffffff".to_owned();
            theme.text = "#ececf1".to_owned();
            theme.secondary_text = "#a8a8b3".to_owned();
            theme.accent = "#6c93ff".to_owned();
            theme.button = "#ffffff14".to_owned();
            theme.button_hover = "#ffffff22".to_owned();
            theme.dock = "#141419".to_owned();
            theme.notification = "#131318".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Light => {
            theme.panel = "#f5f3eee8".to_owned();
            theme.card = "#0000000a".to_owned();
            theme.border = "#2b2b2b".to_owned();
            theme.text = "#202024".to_owned();
            theme.secondary_text = "#64646c".to_owned();
            theme.accent = "#3867d6".to_owned();
            theme.button = "#0000000d".to_owned();
            theme.button_hover = "#0000001a".to_owned();
            theme.dock = "#eeeae2f2".to_owned();
            theme.notification = "#fffdf8f2".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Monochrome => {
            theme.panel = "#1b1b1b".to_owned();
            theme.card = "#ffffff0a".to_owned();
            theme.border = "#d0d0d0".to_owned();
            theme.text = "#f0f0f0".to_owned();
            theme.secondary_text = "#a0a0a0".to_owned();
            theme.accent = "#d0d0d0".to_owned();
            theme.button = "#ffffff12".to_owned();
            theme.button_hover = "#ffffff1e".to_owned();
            theme.dock = "#151515".to_owned();
            theme.notification = "#191919".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Aurora => {
            theme.panel = "#101b33".to_owned();
            theme.card = "#8be9fd12".to_owned();
            theme.border = "#8be9fd".to_owned();
            theme.text = "#e8f6ff".to_owned();
            theme.secondary_text = "#9fc7d8".to_owned();
            theme.accent = "#6ee7b7".to_owned();
            theme.button = "#8be9fd16".to_owned();
            theme.button_hover = "#8be9fd26".to_owned();
            theme.dock = "#0b1428".to_owned();
            theme.notification = "#0d1930".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Ember => {
            theme.panel = "#21100d".to_owned();
            theme.card = "#ff8a4c12".to_owned();
            theme.border = "#ff9d6b".to_owned();
            theme.text = "#fff2e8".to_owned();
            theme.secondary_text = "#d6a58d".to_owned();
            theme.accent = "#ffb347".to_owned();
            theme.button = "#ff8a4c16".to_owned();
            theme.button_hover = "#ff8a4c28".to_owned();
            theme.dock = "#1a0c09".to_owned();
            theme.notification = "#26110d".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Paper => {
            theme.panel = "#fbf7eeec".to_owned();
            theme.card = "#6b5b450d".to_owned();
            theme.border = "#82715a".to_owned();
            theme.text = "#312a20".to_owned();
            theme.secondary_text = "#786b58".to_owned();
            theme.accent = "#9c6b35".to_owned();
            theme.button = "#6b5b4514".to_owned();
            theme.button_hover = "#6b5b4522".to_owned();
            theme.dock = "#f3ecdeee".to_owned();
            theme.notification = "#fffaf0f2".to_owned();
            theme.shadow = "#4a3820".to_owned();
        }
        ThemePreset::Phosphor => {
            theme.panel = "#06130a".to_owned();
            theme.card = "#57ff8a10".to_owned();
            theme.border = "#57ff8a".to_owned();
            theme.text = "#d8ffe1".to_owned();
            theme.secondary_text = "#82c493".to_owned();
            theme.accent = "#57ff8a".to_owned();
            theme.button = "#57ff8a14".to_owned();
            theme.button_hover = "#57ff8a24".to_owned();
            theme.dock = "#040d07".to_owned();
            theme.notification = "#081a0e".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Prism => {
            theme.panel = "#1c1026".to_owned();
            theme.card = "#d8b4fe12".to_owned();
            theme.border = "#e9d5ff".to_owned();
            theme.text = "#fbf5ff".to_owned();
            theme.secondary_text = "#c4a7d7".to_owned();
            theme.accent = "#c084fc".to_owned();
            theme.button = "#d8b4fe16".to_owned();
            theme.button_hover = "#d8b4fe28".to_owned();
            theme.dock = "#150b1d".to_owned();
            theme.notification = "#22122e".to_owned();
            theme.shadow = "#000000".to_owned();
        }
        ThemePreset::Fishstrap | ThemePreset::Custom => {}
    }
    theme
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnimationStyle {
    None,
    Fade,
    SlideUp,
    SlideDown,
    Scale,
    ScaleFade,
    SlideFade,
    Fishstrap,
}

impl AnimationStyle {
    pub const ALL: [AnimationStyle; 8] = [
        AnimationStyle::None,
        AnimationStyle::Fade,
        AnimationStyle::SlideUp,
        AnimationStyle::SlideDown,
        AnimationStyle::Scale,
        AnimationStyle::ScaleFade,
        AnimationStyle::SlideFade,
        AnimationStyle::Fishstrap,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AnimationStyle::None => "None",
            AnimationStyle::Fade => "Fade",
            AnimationStyle::SlideUp => "Slide up",
            AnimationStyle::SlideDown => "Slide down",
            AnimationStyle::Scale => "Scale",
            AnimationStyle::ScaleFade => "Scale + fade",
            AnimationStyle::SlideFade => "Slide + fade",
            AnimationStyle::Fishstrap => "Fishstrap combined",
        }
    }

    pub fn fades(self) -> bool {
        matches!(
            self,
            AnimationStyle::Fade
                | AnimationStyle::ScaleFade
                | AnimationStyle::SlideFade
                | AnimationStyle::Fishstrap
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Easing {
    Linear,
    EaseOut,
    EaseInOut,
    EaseOutBack,
}

impl Easing {
    pub const ALL: [Easing; 4] = [
        Easing::Linear,
        Easing::EaseOut,
        Easing::EaseInOut,
        Easing::EaseOutBack,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Easing::Linear => "Linear",
            Easing::EaseOut => "Ease out",
            Easing::EaseInOut => "Ease in and out",
            Easing::EaseOutBack => "Ease out with overshoot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockAnimation {
    SlideUp,
    Fade,
    ScaleFade,
    None,
}

impl DockAnimation {
    pub const ALL: [DockAnimation; 4] = [
        DockAnimation::SlideUp,
        DockAnimation::Fade,
        DockAnimation::ScaleFade,
        DockAnimation::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DockAnimation::SlideUp => "Slide up",
            DockAnimation::Fade => "Fade",
            DockAnimation::ScaleFade => "Scale + fade",
            DockAnimation::None => "None",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockPosition {
    Bottom,
    Top,
}

impl DockPosition {
    pub const ALL: [DockPosition; 2] = [DockPosition::Bottom, DockPosition::Top];

    pub fn label(self) -> &'static str {
        match self {
            DockPosition::Bottom => "Bottom",
            DockPosition::Top => "Top",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationSettings {
    pub enabled: bool,
    pub open: AnimationStyle,
    pub close: AnimationStyle,
    pub duration_ms: u32,
    pub easing: Easing,
    pub stagger: bool,
    pub stagger_ms: u32,
    pub dock: DockAnimation,
    pub reduced_motion: bool,
    pub hover: bool,
    pub hover_buttons: bool,
    pub hover_dock: bool,
    pub hover_notifications: bool,
    pub hover_intensity: f32,
}

impl Default for AnimationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            open: AnimationStyle::Fishstrap,
            close: AnimationStyle::Fishstrap,
            duration_ms: 240,
            easing: Easing::EaseOut,
            stagger: true,
            stagger_ms: 35,
            dock: DockAnimation::SlideUp,
            reduced_motion: false,
            hover: true,
            hover_buttons: true,
            hover_dock: true,
            hover_notifications: true,
            hover_intensity: 1.0,
        }
    }
}

impl AnimationSettings {
    pub fn effective(&self, appearance: &Appearance) -> bool {
        self.enabled && appearance.animations && !self.reduced_motion
    }

    pub fn duration(&self) -> f32 {
        (self.duration_ms.clamp(40, 900) as f32) / 1000.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DockSettings {
    pub opacity: f32,
    pub scale: f32,
    pub radius: f32,
    pub position: DockPosition,
    pub width: f32,
    pub height: f32,
    pub icon_size: f32,
    pub spacing: f32,
}

impl Default for DockSettings {
    fn default() -> Self {
        Self {
            opacity: 0.92,
            scale: 1.0,
            radius: 999.0,
            position: DockPosition::Bottom,
            width: 0.0,
            height: 0.0,
            icon_size: 28.0,
            spacing: 11.0,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    #[default]
    Fill,
    TopLeft,
    TopCenter,
    TopRight,
    Center,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl OverlayPosition {
    pub const ALL: [OverlayPosition; 8] = [
        OverlayPosition::Fill,
        OverlayPosition::TopLeft,
        OverlayPosition::TopCenter,
        OverlayPosition::TopRight,
        OverlayPosition::Center,
        OverlayPosition::BottomLeft,
        OverlayPosition::BottomCenter,
        OverlayPosition::BottomRight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fill => "Fill output",
            Self::TopLeft => "Top left",
            Self::TopCenter => "Top center",
            Self::TopRight => "Top right",
            Self::Center => "Center",
            Self::BottomLeft => "Bottom left",
            Self::BottomCenter => "Bottom center",
            Self::BottomRight => "Bottom right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyStyle {
    Keycaps,
    Outline,
    Pill,
}

impl KeyStyle {
    pub const ALL: [KeyStyle; 3] = [KeyStyle::Keycaps, KeyStyle::Outline, KeyStyle::Pill];

    pub fn label(self) -> &'static str {
        match self {
            KeyStyle::Keycaps => "Keycaps",
            KeyStyle::Outline => "Outline",
            KeyStyle::Pill => "Pill",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyPreset {
    Movement,
    Action,
    Full,
}

impl KeyPreset {
    pub const ALL: [KeyPreset; 3] = [KeyPreset::Movement, KeyPreset::Action, KeyPreset::Full];

    pub fn label(self) -> &'static str {
        match self {
            KeyPreset::Movement => "Movement",
            KeyPreset::Action => "Action",
            KeyPreset::Full => "Full",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MouseParts {
    Off,
    Clicks,
    Movement,
}

impl MouseParts {
    pub const ALL: [MouseParts; 3] = [MouseParts::Off, MouseParts::Clicks, MouseParts::Movement];

    pub fn label(self) -> &'static str {
        match self {
            MouseParts::Off => "Off",
            MouseParts::Clicks => "Clicks",
            MouseParts::Movement => "Movement",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyDevice {
    Auto,
    Keys,
    Controller,
}

impl KeyDevice {
    pub const ALL: [KeyDevice; 3] = [KeyDevice::Auto, KeyDevice::Keys, KeyDevice::Controller];

    pub fn label(self) -> &'static str {
        match self {
            KeyDevice::Auto => "Auto",
            KeyDevice::Keys => "Keys",
            KeyDevice::Controller => "Controller",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeysSettings {
    pub enabled: bool,
    pub style: KeyStyle,
    pub preset: KeyPreset,
    pub mouse: MouseParts,
    pub device: KeyDevice,
    pub x: f32,
    pub bottom: f32,
    pub size: f32,
    pub opacity: f32,
}

impl Default for KeysSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            style: KeyStyle::Keycaps,
            preset: KeyPreset::Action,
            mouse: MouseParts::Movement,
            device: KeyDevice::Auto,
            x: 24.0,
            bottom: 24.0,
            size: 1.0,
            opacity: 0.75,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlaySettings {
    pub schema: u32,
    pub shortcut: String,
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub position: OverlayPosition,
    #[serde(default)]
    pub margin_x: f32,
    #[serde(default)]
    pub margin_y: f32,
    #[serde(default)]
    pub favorites: Vec<u64>,
    #[serde(default)]
    pub hidden_history: Vec<u64>,
    pub appearance: Appearance,
    #[serde(default)]
    pub theme: ThemeSettings,
    #[serde(default)]
    pub animation: AnimationSettings,
    #[serde(default)]
    pub dock: DockSettings,
    #[serde(default)]
    pub keys: KeysSettings,
    pub toast: ToastSettings,
    pub panels: Vec<PanelState>,
    pub dock_visible: bool,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            shortcut: DEFAULT_SHORTCUT.to_owned(),
            display: String::new(),
            position: OverlayPosition::Fill,
            margin_x: 0.0,
            margin_y: 0.0,
            favorites: Vec::new(),
            hidden_history: Vec::new(),
            appearance: Appearance::default(),
            theme: ThemeSettings::default(),
            animation: AnimationSettings::default(),
            dock: DockSettings::default(),
            keys: KeysSettings::default(),
            toast: ToastSettings::default(),
            panels: vec![
                PanelState::new(PanelId::Servers, 32.0, 48.0, 524.0, 340.0),
                PanelState::new(PanelId::Badges, 580.0, 48.0, 460.0, 312.0),
                PanelState::new(PanelId::Games, 1064.0, 48.0, 506.0, 370.0),
                PanelState::new(PanelId::Notes, 32.0, 420.0, 364.0, 456.0),
                PanelState::new(PanelId::History, 692.0, 544.0, 372.0, 238.0),
                PanelState::new(PanelId::Settings, 1222.0, 420.0, 348.0, 448.0),
                PanelState::new(PanelId::Browser, 900.0, 300.0, 460.0, 340.0).with_open(false),
                PanelState::new(PanelId::Privacy, 506.0, 636.0, 182.0, 202.0).with_open(true),
            ],
            dock_visible: true,
        }
    }
}

impl OverlaySettings {
    pub fn panel(&self, id: PanelId) -> Option<&PanelState> {
        self.panels.iter().find(|panel| panel.id == id)
    }

    pub fn panel_mut(&mut self, id: PanelId) -> Option<&mut PanelState> {
        self.panels.iter_mut().find(|panel| panel.id == id)
    }

    pub fn open(&self, id: PanelId) -> bool {
        self.panel(id).is_some_and(|panel| panel.open)
    }

    pub fn set_open(&mut self, id: PanelId, open: bool) {
        if let Some(panel) = self.panel_mut(id) {
            panel.open = open;
        }
    }

    pub fn toggle(&mut self, id: PanelId) {
        let open = !self.open(id);
        self.set_open(id, open);
    }

    pub fn restore_default_panels(&mut self) {
        let pinned: Vec<PanelId> = self
            .panels
            .iter()
            .filter(|panel| panel.pinned)
            .map(|panel| panel.id)
            .collect();
        self.panels = OverlaySettings::default().panels;
        for panel in self.panels.iter_mut() {
            panel.pinned = pinned.contains(&panel.id);
        }
    }

    pub fn animations(&self) -> bool {
        self.animation.effective(&self.appearance)
    }

    pub fn load() -> Self {
        Self::load_from(&settings_path()).unwrap_or_else(|error| {
            eprintln!("Couldn't read {}: {error}", settings_path().display());
            Self::default()
        })
    }

    pub fn load_from(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = fs::read_to_string(path)?;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        let mut settings: Self = toml::from_str(&text)?;
        settings.migrate();
        Ok(settings)
    }

    pub fn save(&self) {
        if let Err(error) = self.save_now() {
            eprintln!("Couldn't save the overlay settings: {error}");
        }
    }

    pub fn save_now(&self) -> Result<(), Box<dyn Error>> {
        self.save_to(&settings_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
            if directory == settings_directory() {
                let _ = fs::set_permissions(directory, fs::Permissions::from_mode(0o700));
            }
        }
        let mut settings = self.clone();
        settings.migrate();
        let text = toml::to_string_pretty(&settings)?;
        write_atomically(path, &text)
    }

    pub fn migrate(&mut self) {
        if self.schema < 2 {
            self.appearance.opacity = self.appearance.opacity.min(0.86);
        }
        if self.schema < 8 {
            self.position = OverlayPosition::Fill;
        }
        if self.schema < 7 {
            if (self.appearance.border_width - 1.0).abs() < 0.001 {
                self.appearance.border_width = 1.5;
            }
            if (self.appearance.border_opacity - 0.16).abs() < 0.001 {
                self.appearance.border_opacity = 0.24;
            }
            if (self.appearance.corner_radius - 8.0).abs() < 0.001 {
                self.appearance.corner_radius = 10.0;
            }
        }
        self.schema = SCHEMA;
        self.clamp();
    }

    pub fn clamp(&mut self) {
        self.appearance.corner_radius = self.appearance.corner_radius.clamp(0.0, 20.0);
        self.appearance.opacity = self.appearance.opacity.clamp(0.35, 1.0);
        self.appearance.scale = self.appearance.scale.clamp(0.8, 1.4);
        self.appearance.border_width = self.appearance.border_width.clamp(0.0, 4.0);
        self.appearance.border_opacity = self.appearance.border_opacity.clamp(0.0, 1.0);
        self.appearance.text_scale = self.appearance.text_scale.clamp(0.85, 1.25);
        self.appearance.header_height = self.appearance.header_height.clamp(22.0, 56.0);
        self.appearance.blur_intensity = self.appearance.blur_intensity.clamp(0.0, 1.0);
        self.appearance.font_family = sanitize_font_family(&self.appearance.font_family);
        self.animation.duration_ms = self.animation.duration_ms.clamp(40, 900);
        self.animation.stagger_ms = self.animation.stagger_ms.clamp(0, 120);
        self.animation.hover_intensity = self.animation.hover_intensity.clamp(0.0, 1.5);
        self.margin_x = self.margin_x.clamp(0.0, 800.0);
        self.margin_y = self.margin_y.clamp(0.0, 800.0);
        self.theme.normalize();
        self.dock.opacity = self.dock.opacity.clamp(0.2, 1.0);
        self.dock.scale = self.dock.scale.clamp(0.75, 1.3);
        self.dock.radius = self.dock.radius.clamp(0.0, 999.0);
        self.dock.width = self.dock.width.clamp(0.0, 1200.0);
        self.dock.height = self.dock.height.clamp(0.0, 120.0);
        self.dock.icon_size = self.dock.icon_size.clamp(18.0, 40.0);
        self.dock.spacing = self.dock.spacing.clamp(2.0, 24.0);
        self.keys.x = self.keys.x.clamp(0.0, DESIGN_WIDTH);
        self.keys.bottom = self.keys.bottom.clamp(0.0, DESIGN_HEIGHT);
        self.keys.size = self.keys.size.clamp(0.5, 2.0);
        self.keys.opacity = self.keys.opacity.clamp(0.25, 1.0);
        self.toast.corner_radius = self.toast.corner_radius.clamp(0.0, 20.0);
        self.toast.opacity = self.toast.opacity.clamp(0.35, 1.0);
        self.toast.scale = self.toast.scale.clamp(0.8, 1.4);
        self.toast.x = self.toast.x.clamp(0.0, 1.0);
        self.toast.y = self.toast.y.clamp(0.0, 1.0);
        self.toast.duration_seconds = self.toast.duration_seconds.clamp(3, 15);
        self.favorites.truncate(200);
        self.favorites.sort_unstable();
        self.favorites.dedup();
        self.hidden_history.truncate(500);
        self.hidden_history.sort_unstable();
        self.hidden_history.dedup();
        for panel in self.panels.iter_mut() {
            panel.x = panel.x.clamp(-400.0, DESIGN_WIDTH);
            panel.y = panel.y.clamp(-200.0, DESIGN_HEIGHT);
            panel.width = panel.width.clamp(160.0, DESIGN_WIDTH);
            panel.height = panel.height.clamp(90.0, DESIGN_HEIGHT);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayThemeExport {
    pub schema: u32,
    pub theme: ThemeSettings,
    pub appearance: Appearance,
    pub animation: AnimationSettings,
    pub dock: DockSettings,
    pub toast: ToastSettings,
}

impl OverlayThemeExport {
    pub fn from_settings(settings: &OverlaySettings) -> Self {
        Self {
            schema: SCHEMA,
            theme: settings.theme.clone(),
            appearance: settings.appearance.clone(),
            animation: settings.animation.clone(),
            dock: settings.dock.clone(),
            toast: settings.toast.clone(),
        }
    }

    pub fn apply_to(&self, settings: &mut OverlaySettings) {
        settings.theme = self.theme.clone();
        settings.appearance = self.appearance.clone();
        settings.animation = self.animation.clone();
        settings.dock = self.dock.clone();
        settings.toast = self.toast.clone();
        settings.migrate();
    }
}

pub fn settings_directory() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("quadra")
}

pub fn settings_path() -> PathBuf {
    std::env::var_os("QUADRA_OVERLAY_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| settings_directory().join("overlay.toml"))
}

pub fn write_atomically(path: &Path, contents: &str) -> Result<(), Box<dyn Error>> {
    let temporary = path.with_extension("toml.partial");
    {
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&temporary)?;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&temporary, path)?;
    Ok(())
}

pub fn valid_color(text: &str) -> bool {
    parse_color(text).is_some()
}

pub fn sanitize_font_family(family: &str) -> String {
    family
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(80)
        .collect()
}

pub fn sanitize_color(text: &str, fallback: &str) -> String {
    parse_color(text)
        .map(|(red, green, blue, alpha)| {
            if alpha == 255 {
                format!("#{red:02x}{green:02x}{blue:02x}")
            } else {
                format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
            }
        })
        .unwrap_or_else(|| fallback.to_owned())
}

fn parse_color(text: &str) -> Option<(u8, u8, u8, u8)> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let mut digits = hex.chars();
                let red = hex_digit(digits.next()?)? * 17;
                let green = hex_digit(digits.next()?)? * 17;
                let blue = hex_digit(digits.next()?)? * 17;
                Some((red, green, blue, 255))
            }
            6 => Some((
                hex_byte(&hex[0..2])?,
                hex_byte(&hex[2..4])?,
                hex_byte(&hex[4..6])?,
                255,
            )),
            8 => Some((
                hex_byte(&hex[0..2])?,
                hex_byte(&hex[2..4])?,
                hex_byte(&hex[4..6])?,
                hex_byte(&hex[6..8])?,
            )),
            _ => None,
        };
    }
    let lower = text.to_ascii_lowercase();
    let inside = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inside.split(',').map(str::trim).collect();
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let channel = |part: &str| -> Option<u8> {
        let value = part.parse::<f32>().ok()?;
        Some(value.clamp(0.0, 255.0).round() as u8)
    };
    let alpha = if parts.len() == 4 {
        let value = parts[3].parse::<f32>().ok()?.clamp(0.0, 1.0);
        (value * 255.0).round() as u8
    } else {
        255
    };
    Some((
        channel(parts[0])?,
        channel(parts[1])?,
        channel(parts[2])?,
        alpha,
    ))
}

fn hex_byte(text: &str) -> Option<u8> {
    u8::from_str_radix(text, 16).ok()
}

fn hex_digit(character: char) -> Option<u8> {
    character.to_digit(16).map(|digit| digit as u8)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: char,
}

impl Shortcut {
    pub fn parse(text: &str) -> Option<Self> {
        let mut shortcut = Self {
            ctrl: false,
            alt: false,
            shift: false,
            key: '\0',
        };
        for part in text.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => shortcut.ctrl = true,
                "alt" => shortcut.alt = true,
                "shift" => shortcut.shift = true,
                "super" | "meta" | "win" => {}
                other if other.chars().count() == 1 => {
                    shortcut.key = other.chars().next()?.to_ascii_uppercase();
                }
                _ => return None,
            }
        }
        (shortcut.key != '\0').then_some(shortcut)
    }

    pub fn is_safe(&self) -> bool {
        (self.ctrl || self.alt) && self.key.is_ascii_alphanumeric()
    }
}

impl std::fmt::Display for Shortcut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        parts.push(self.key.to_string());
        formatter.write_str(&parts.join("+"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_layout_matches_the_reference_screenshot() {
        let settings = OverlaySettings::default();
        let servers = settings.panel(PanelId::Servers).unwrap();
        assert_eq!((servers.x, servers.y, servers.width), (32.0, 48.0, 524.0));
        let settings_panel = settings.panel(PanelId::Settings).unwrap();
        assert_eq!((settings_panel.x, settings_panel.y), (1222.0, 420.0));
        assert!(settings.open(PanelId::Servers));
        assert!(!settings.open(PanelId::Browser));
        assert_eq!(settings.schema, SCHEMA);
        assert_eq!(settings.display, "");
        assert_eq!(settings.position, OverlayPosition::Fill);
        assert_eq!(settings.margin_x, 0.0);
        assert_eq!(settings.margin_y, 0.0);
    }

    #[test]
    fn overlay_position_and_margins_round_trip() {
        let settings = OverlaySettings {
            position: OverlayPosition::BottomRight,
            margin_x: 24.0,
            margin_y: 18.0,
            ..OverlaySettings::default()
        };
        let path = std::env::temp_dir().join(format!(
            "quadra-overlay-position-{}.toml",
            std::process::id()
        ));
        settings.save_to(&path).unwrap();
        let read = OverlaySettings::load_from(&path).unwrap();
        assert_eq!(read.position, OverlayPosition::BottomRight);
        assert_eq!(read.margin_x, 24.0);
        assert_eq!(read.margin_y, 18.0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn panels_keep_their_place_through_a_save_and_load() {
        let mut settings = OverlaySettings::default();
        let path = std::env::temp_dir().join(format!(
            "quadra-overlay-settings-{}.toml",
            std::process::id()
        ));
        settings.panel_mut(PanelId::Notes).unwrap().x = 71.0;
        settings.panel_mut(PanelId::Notes).unwrap().pinned = true;
        settings.shortcut = "Ctrl+Shift+O".to_owned();
        settings.display = "HDMI-A-1".to_owned();
        settings.save_to(&path).unwrap();
        let read = OverlaySettings::load_from(&path).unwrap();
        assert_eq!(read.panel(PanelId::Notes).unwrap().x, 71.0);
        assert!(read.panel(PanelId::Notes).unwrap().pinned);
        assert_eq!(read.shortcut, "Ctrl+Shift+O");
        assert_eq!(read.display, "HDMI-A-1");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn panel_slugs_are_unique_and_round_trip() {
        let mut slugs = Vec::new();
        for panel in PanelId::ALL {
            assert_eq!(PanelId::from_slug(panel.slug()), Some(panel));
            assert!(!slugs.contains(&panel.slug()));
            slugs.push(panel.slug());
        }
        assert_eq!(PanelId::from_slug(" game-history "), Some(PanelId::History));
        assert_eq!(PanelId::from_slug("not-a-panel"), None);
    }

    #[test]
    fn schema_seven_upgrades_legacy_border_defaults_but_keeps_custom_width() {
        let mut legacy = OverlaySettings {
            schema: 6,
            ..OverlaySettings::default()
        };
        legacy.appearance.border_width = 1.0;
        legacy.appearance.border_opacity = 0.16;
        legacy.appearance.corner_radius = 8.0;
        legacy.migrate();
        assert_eq!(legacy.schema, SCHEMA);
        assert_eq!(legacy.appearance.border_width, 1.5);
        assert_eq!(legacy.appearance.border_opacity, 0.24);
        assert_eq!(legacy.appearance.corner_radius, 10.0);

        let mut custom = OverlaySettings {
            schema: 6,
            ..OverlaySettings::default()
        };
        custom.appearance.border_width = 3.0;
        custom.appearance.border_opacity = 0.16;
        custom.appearance.corner_radius = 8.0;
        custom.migrate();
        assert_eq!(custom.appearance.border_width, 3.0);
        assert_eq!(custom.appearance.border_opacity, 0.24);
        assert_eq!(custom.appearance.corner_radius, 10.0);
    }

    #[test]
    fn older_settings_get_the_new_appearance_and_animation_defaults() {
        let legacy = r#"
schema = 4
shortcut = "Ctrl+Alt+L"
appearance = { corner_radius = 8.0, scale = 1.0, opacity = 0.8, acrylic = true, animations = true }
toast = { style = "corner", x = 1.0, y = 1.0, corner_radius = 8.0, scale = 1.0, opacity = 1.0, duration_seconds = 6, animation = "slide" }
panels = []
dock_visible = true
"#;
        let mut settings: OverlaySettings = toml::from_str(legacy).unwrap();
        settings.migrate();
        assert_eq!(settings.schema, SCHEMA);
        assert_eq!(settings.animation.duration_ms, 240);
        assert_eq!(settings.animation.open, AnimationStyle::Fishstrap);
        assert_eq!(settings.theme.accent, "#6c93ff");
        assert_eq!(settings.dock.position, DockPosition::Bottom);
        assert_eq!(settings.appearance.font_family, "");
        assert_eq!(settings.appearance.blur_intensity, 0.55);
        assert_eq!(settings.dock.icon_size, 28.0);
        assert_eq!(settings.dock.spacing, 11.0);
        assert!(settings.animation.hover_buttons);
    }

    #[test]
    fn malformed_colors_and_out_of_range_values_are_sanitized() {
        let mut settings = OverlaySettings::default();
        settings.theme.panel = "not a colour".to_owned();
        settings.theme.accent = "#abc".to_owned();
        settings.animation.duration_ms = 5000;
        settings.animation.stagger_ms = 500;
        settings.appearance.opacity = 0.0;
        settings.appearance.corner_radius = 99.0;
        settings.dock.opacity = 5.0;
        settings.dock.width = 5000.0;
        settings.dock.height = 500.0;
        settings.dock.icon_size = 2.0;
        settings.dock.spacing = 99.0;
        settings.animation.hover_intensity = 9.0;
        settings.appearance.font_family = "  Noto\nSans  ".to_owned();
        settings.clamp();
        assert_eq!(settings.theme.panel, "#17181b");
        assert_eq!(settings.theme.accent, "#aabbcc");
        assert_eq!(settings.animation.duration_ms, 900);
        assert_eq!(settings.animation.stagger_ms, 120);
        assert_eq!(settings.appearance.opacity, 0.35);
        assert_eq!(settings.appearance.corner_radius, 20.0);
        assert_eq!(settings.dock.opacity, 1.0);
        assert_eq!(settings.dock.width, 1200.0);
        assert_eq!(settings.dock.height, 120.0);
        assert_eq!(settings.dock.icon_size, 18.0);
        assert_eq!(settings.dock.spacing, 24.0);
        assert_eq!(settings.animation.hover_intensity, 1.5);
        assert_eq!(settings.appearance.font_family, "NotoSans");
    }

    #[test]
    fn font_family_whitespace_is_trimmed_and_the_bundled_font_is_the_default() {
        assert_eq!(sanitize_font_family("  DejaVu Sans  "), "DejaVu Sans");
        assert_eq!(sanitize_font_family("\u{7}"), "");
        assert_eq!(OverlaySettings::default().appearance.font_family, "");
    }

    #[test]
    fn fishstrap_theme_round_trips_with_its_own_palette() {
        let theme = fishstrap::theme();
        assert_eq!(theme.preset, ThemePreset::Fishstrap);
        assert_eq!(ThemePreset::Fishstrap.label(), "Fishstrap");
        for (name, value) in [
            ("panel", &theme.panel),
            ("card", &theme.card),
            ("border", &theme.border),
            ("text", &theme.text),
            ("secondary text", &theme.secondary_text),
            ("accent", &theme.accent),
            ("button", &theme.button),
            ("button hover", &theme.button_hover),
            ("dock", &theme.dock),
            ("notification", &theme.notification),
            ("shadow", &theme.shadow),
        ] {
            assert!(
                valid_color(value),
                "Fishstrap has an invalid {name}: {value}"
            );
        }
        assert_eq!(theme.panel, fishstrap::PANEL);
        assert_eq!(theme.card, fishstrap::SURFACE);
        assert_eq!(theme.accent, fishstrap::ACCENT);
        assert!(valid_color(fishstrap::HEADER));
        assert_ne!(fishstrap::HEADER, fishstrap::PANEL);
        let settings = OverlaySettings {
            theme: theme.clone(),
            ..OverlaySettings::default()
        };
        let path = std::env::temp_dir().join(format!(
            "quadra-fishstrap-theme-{}.toml",
            std::process::id()
        ));
        settings.save_to(&path).unwrap();
        let saved = OverlaySettings::load_from(&path).unwrap();
        let _ = fs::remove_file(path);
        assert_eq!(saved.theme.preset, ThemePreset::Fishstrap);
        assert_eq!(saved.theme.panel, theme.panel);
        assert_eq!(saved.theme.accent, theme.accent);
        assert_eq!(ThemePreset::ALL.len(), 11);
        assert!(fishstrap::is_stock(&theme));

        let export = OverlayThemeExport::from_settings(&saved);
        let mut imported = OverlaySettings::default();
        export.apply_to(&mut imported);
        assert_eq!(imported.theme.preset, ThemePreset::Fishstrap);
        let mut altered = export.clone();
        altered.theme.accent = "#123456".to_owned();
        altered.apply_to(&mut imported);
        assert_eq!(imported.theme.preset, ThemePreset::Custom);
        assert!(!fishstrap::is_stock(&imported.theme));
    }

    #[test]
    fn theme_exports_contain_no_session_or_panel_data() {
        let settings = OverlaySettings {
            favorites: vec![42],
            shortcut: "Ctrl+Shift+O".to_owned(),
            ..OverlaySettings::default()
        };
        let export = OverlayThemeExport::from_settings(&settings);
        let text = toml::to_string_pretty(&export).unwrap();
        assert!(!text.contains("favorites"));
        assert!(!text.contains("shortcut"));
        assert!(!text.contains("panels"));
        assert!(text.contains("Fishstrap") || text.contains("fishstrap"));
        let read: OverlayThemeExport = toml::from_str(&text).unwrap();
        assert_eq!(read.theme.accent, settings.theme.accent);
    }

    #[test]
    fn shortcut_text_round_trips_and_refuses_keys_without_modifiers() {
        assert_eq!(
            Shortcut::parse("Ctrl + Alt + L").unwrap().to_string(),
            "Ctrl+Alt+L"
        );
        assert!(Shortcut::parse("Ctrl+Alt+L").unwrap().is_safe());
        assert!(!Shortcut::parse("L").unwrap().is_safe());
        assert!(Shortcut::parse("Ctrl+Alt+L").is_some());
    }

    #[test]
    fn reduced_motion_and_either_animation_switch_stop_motion() {
        let mut settings = OverlaySettings::default();
        assert!(settings.animations());
        settings.animation.reduced_motion = true;
        assert!(!settings.animations());
        settings.animation.reduced_motion = false;
        settings.animation.enabled = false;
        assert!(!settings.animations());
        settings.animation.enabled = true;
        settings.appearance.animations = false;
        assert!(!settings.animations());
        settings.appearance.animations = true;
        assert!(settings.animations());
    }

    #[test]
    fn theme_exports_round_trip_every_appearance_and_motion_field() {
        let mut settings = OverlaySettings::default();
        settings.theme.preset = ThemePreset::Custom;
        settings.theme.panel = "#123456".to_owned();
        settings.theme.card = "#23456788".to_owned();
        settings.theme.border = "#ff00ff".to_owned();
        settings.theme.text = "#eeeeee".to_owned();
        settings.theme.secondary_text = "#aaaaaa".to_owned();
        settings.theme.accent = "#00ffaa".to_owned();
        settings.theme.button = "#111111".to_owned();
        settings.theme.button_hover = "#222222".to_owned();
        settings.theme.dock = "#333333".to_owned();
        settings.theme.notification = "#444444".to_owned();
        settings.theme.shadow = "#000000".to_owned();
        settings.appearance.font_family = "DejaVu Sans".to_owned();
        settings.appearance.blur_intensity = 0.25;
        settings.appearance.text_scale = 1.1;
        settings.appearance.header_height = 34.0;
        settings.appearance.animations = false;
        settings.appearance.acrylic = false;
        settings.appearance.border_width = 2.0;
        settings.appearance.border_opacity = 0.3;
        settings.appearance.shadow = false;
        settings.animation.enabled = true;
        settings.animation.reduced_motion = true;
        settings.animation.hover = false;
        settings.animation.hover_buttons = false;
        settings.animation.hover_dock = false;
        settings.animation.hover_notifications = false;
        settings.animation.hover_intensity = 0.5;
        settings.animation.duration_ms = 320;
        settings.animation.open = AnimationStyle::ScaleFade;
        settings.animation.close = AnimationStyle::SlideDown;
        settings.animation.easing = Easing::EaseInOut;
        settings.animation.stagger = false;
        settings.animation.stagger_ms = 60;
        settings.animation.dock = DockAnimation::Fade;
        settings.dock.opacity = 0.8;
        settings.dock.scale = 1.1;
        settings.dock.radius = 12.0;
        settings.dock.position = DockPosition::Top;
        settings.dock.width = 840.0;
        settings.dock.height = 52.0;
        settings.dock.icon_size = 30.0;
        settings.dock.spacing = 9.0;
        settings.toast.style = ToastStyle::Floating;
        settings.toast.animation = ToastAnimation::Pop;
        settings.toast.x = 0.2;
        settings.toast.y = 0.3;
        settings.toast.corner_radius = 10.0;
        settings.toast.scale = 1.05;
        settings.toast.opacity = 0.9;
        settings.toast.duration_seconds = 9;
        let export = OverlayThemeExport::from_settings(&settings);
        let text = toml::to_string_pretty(&export).unwrap();
        let read: OverlayThemeExport = toml::from_str(&text).unwrap();
        let mut restored = OverlaySettings::default();
        read.apply_to(&mut restored);

        assert_eq!(restored.theme.panel, "#123456");
        assert_eq!(restored.theme.card, "#23456788");
        assert_eq!(restored.theme.accent, "#00ffaa");
        assert_eq!(restored.theme.preset, ThemePreset::Custom);
        assert_eq!(restored.appearance.font_family, "DejaVu Sans");
        assert_eq!(restored.appearance.blur_intensity, 0.25);
        assert_eq!(restored.appearance.text_scale, 1.1);
        assert_eq!(restored.appearance.header_height, 34.0);
        assert!(!restored.appearance.animations);
        assert!(!restored.appearance.acrylic);
        assert_eq!(restored.appearance.border_width, 2.0);
        assert_eq!(restored.appearance.border_opacity, 0.3);
        assert!(!restored.appearance.shadow);
        assert!(restored.animation.enabled);
        assert!(restored.animation.reduced_motion);
        assert!(!restored.animation.hover);
        assert!(!restored.animation.hover_buttons);
        assert!(!restored.animation.hover_dock);
        assert!(!restored.animation.hover_notifications);
        assert_eq!(restored.animation.hover_intensity, 0.5);
        assert_eq!(restored.animation.duration_ms, 320);
        assert_eq!(restored.animation.open, AnimationStyle::ScaleFade);
        assert_eq!(restored.animation.close, AnimationStyle::SlideDown);
        assert_eq!(restored.animation.easing, Easing::EaseInOut);
        assert!(!restored.animation.stagger);
        assert_eq!(restored.animation.stagger_ms, 60);
        assert_eq!(restored.animation.dock, DockAnimation::Fade);
        assert_eq!(restored.dock.opacity, 0.8);
        assert_eq!(restored.dock.scale, 1.1);
        assert_eq!(restored.dock.radius, 12.0);
        assert_eq!(restored.dock.position, DockPosition::Top);
        assert_eq!(restored.dock.width, 840.0);
        assert_eq!(restored.dock.height, 52.0);
        assert_eq!(restored.dock.icon_size, 30.0);
        assert_eq!(restored.dock.spacing, 9.0);
        assert_eq!(restored.toast.style, ToastStyle::Floating);
        assert_eq!(restored.toast.animation, ToastAnimation::Pop);
        assert_eq!(restored.toast.x, 0.2);
        assert_eq!(restored.toast.y, 0.3);
        assert_eq!(restored.toast.corner_radius, 10.0);
        assert_eq!(restored.toast.scale, 1.05);
        assert_eq!(restored.toast.opacity, 0.9);
        assert_eq!(restored.toast.duration_seconds, 9);
        assert_eq!(
            restored.panels.len(),
            OverlaySettings::default().panels.len()
        );
        assert!(restored.favorites.is_empty());
    }

    #[test]
    fn settings_survive_a_restart_with_every_new_field() {
        let path = std::env::temp_dir().join(format!(
            "quadra-overlay-restart-{}.toml",
            std::process::id()
        ));
        let mut settings = OverlaySettings::default();
        settings.appearance.font_family = "DejaVu Sans".to_owned();
        settings.appearance.blur_intensity = 0.25;
        settings.appearance.animations = false;
        settings.animation.enabled = true;
        settings.animation.reduced_motion = true;
        settings.animation.hover_dock = false;
        settings.animation.hover_intensity = 0.5;
        settings.dock.width = 840.0;
        settings.dock.height = 52.0;
        settings.dock.icon_size = 30.0;
        settings.dock.spacing = 9.0;
        settings.panel_mut(PanelId::History).unwrap().x = 123.0;
        settings.save_to(&path).unwrap();

        let read = OverlaySettings::load_from(&path).unwrap();
        assert_eq!(read.schema, SCHEMA);
        assert_eq!(read.appearance.font_family, "DejaVu Sans");
        assert_eq!(read.appearance.blur_intensity, 0.25);
        assert!(!read.appearance.animations);
        assert!(read.animation.enabled);
        assert!(read.animation.reduced_motion);
        assert!(!read.animations());
        assert!(!read.animation.hover_dock);
        assert_eq!(read.animation.hover_intensity, 0.5);
        assert_eq!(read.dock.width, 840.0);
        assert_eq!(read.dock.height, 52.0);
        assert_eq!(read.dock.icon_size, 30.0);
        assert_eq!(read.dock.spacing, 9.0);
        assert_eq!(read.panel(PanelId::History).unwrap().x, 123.0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn keys_settings_round_trip_and_clamp() {
        let path =
            std::env::temp_dir().join(format!("quadra-overlay-keys-{}.toml", std::process::id()));
        let mut settings = OverlaySettings::default();
        settings.keys.enabled = true;
        settings.keys.style = KeyStyle::Pill;
        settings.keys.preset = KeyPreset::Full;
        settings.keys.mouse = MouseParts::Clicks;
        settings.keys.device = KeyDevice::Controller;
        settings.keys.x = 140.0;
        settings.keys.bottom = 210.0;
        settings.keys.size = 1.25;
        settings.keys.opacity = 0.6;
        settings.save_to(&path).unwrap();
        let read = OverlaySettings::load_from(&path).unwrap();
        assert!(read.keys.enabled);
        assert_eq!(read.keys.style, KeyStyle::Pill);
        assert_eq!(read.keys.preset, KeyPreset::Full);
        assert_eq!(read.keys.mouse, MouseParts::Clicks);
        assert_eq!(read.keys.device, KeyDevice::Controller);
        assert_eq!(read.keys.x, 140.0);
        assert_eq!(read.keys.bottom, 210.0);
        assert_eq!(read.keys.size, 1.25);
        assert_eq!(read.keys.opacity, 0.6);

        let mut wild = OverlaySettings::default();
        wild.keys.size = 99.0;
        wild.keys.opacity = 0.0;
        wild.keys.x = -50.0;
        wild.keys.bottom = 5000.0;
        wild.clamp();
        assert_eq!(wild.keys.size, 2.0);
        assert_eq!(wild.keys.opacity, 0.25);
        assert_eq!(wild.keys.x, 0.0);
        assert_eq!(wild.keys.bottom, DESIGN_HEIGHT);
        let _ = fs::remove_file(path);
    }
}
