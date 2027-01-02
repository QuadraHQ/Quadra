use super::palette::{
    Color, ThreeColors, matched_colors, mix, pole_of, readable_on, replaces_theme_surfaces,
    uses_high_contrast, visible_edge, worked_out,
};
use crate::backend::themes;
use crate::state::{AppState, Corners, Depth, Spacing};

pub const PROPERTIES_THAT_DECIDE_LOOK: [&str; 16] = [
    "theme",
    "imported-themes",
    "adaptive",
    "background-color",
    "panel-color",
    "accent-color",
    "corners",
    "spacing",
    "depth",
    "ui-font",
    "game-art",
    "shown-place-id",
    "recent-games-open",
    "selected-client",
    "server-history",
    "text-size",
];

const RAISED_ON_LIGHT: f32 = 0.12;
const SOFT_RADIUS: f32 = 12.0;
const ROUND_RADIUS: f32 = 20.0;
const ROOMY_ROW_PADDING: f32 = 10.0;
const COMPACT_ROW_PADDING: f32 = 5.0;
const SHADE_OF_LIGHT: Color = Color::from_rgb8(0, 0, 6);

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub dark: bool,
    pub window: Color,
    pub surface: Color,
    pub border: Color,
    pub strong_border: Color,
    pub text: Color,
    pub dimmed: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub accent_text: Color,
    pub raised: Color,
    pub hovered: Color,
    pub pressed: Color,
    pub field: Color,
    pub dialog: Color,
    pub shade: Color,
    pub destructive: Color,
    pub success: Color,
    pub warning: Color,
    pub edge: Color,
    pub radius: f32,
    pub is_soft: bool,
    pub row_padding: f32,
    pub font: Option<String>,
    pub mono_font: Option<String>,
}

impl Look {
    pub fn of(state: &AppState) -> Self {
        let mut look = Self::colored(state);
        look.edge = visible_edge(&look);
        let surface = look.surface;
        let on_panels = |color: Color| mix(surface, color.with_alpha(1.0), color.a);
        look.raised = on_panels(look.raised);
        look.hovered = on_panels(look.hovered);
        look.pressed = on_panels(look.pressed);
        if !look.dark {
            look.raised = mix(look.surface, Color::BLACK, RAISED_ON_LIGHT);
        }
        look.radius = match state.corners() {
            Corners::Theme => look.radius,
            Corners::Square => 0.0,
            Corners::Soft => SOFT_RADIUS,
            Corners::Round => ROUND_RADIUS,
        };
        look.row_padding = match state.spacing() {
            Spacing::Roomy => ROOMY_ROW_PADDING,
            Spacing::Compact => COMPACT_ROW_PADDING,
        };
        look.is_soft = state.depth() == Depth::Soft && !uses_high_contrast(state);
        look
    }

    fn colored(state: &AppState) -> Self {
        let mut look = Self::of_theme(state);
        let family = state.ui_font();
        if !family.is_empty() {
            look.font = Some(family);
        }
        if let Some(colors) = matched_colors(state, look.dark) {
            return worked_out(colors, look);
        }
        if replaces_theme_surfaces(state) {
            return worked_out(ThreeColors::chosen(state), look);
        }
        if let Some(accent) = Color::parse(&state.accent_color()) {
            look.accent = accent;
            look.on_accent = pole_of(accent);
            look.accent_text = readable_on(accent, look.window);
        }
        look
    }

    pub fn of_theme(state: &AppState) -> Self {
        themes::shown(state).look
    }

    pub fn fallback(dark: bool) -> Self {
        if dark { FALLBACK_DARK } else { FALLBACK_LIGHT }
    }

    pub fn animation_lights(&self) -> [Color; 3] {
        [0.3, 0.55, 0.8].map(|share| mix(self.window, self.accent, share))
    }
}

const FALLBACK_LIGHT: Look = Look {
    dark: false,
    window: Color::from_rgb8(0xfa, 0xfa, 0xfb),
    surface: Color::from_rgb8(0xeb, 0xeb, 0xed),
    border: SHADE_OF_LIGHT.with_alpha(0.09),
    strong_border: SHADE_OF_LIGHT.with_alpha(0.18),
    text: Color::from_rgb8(0x32, 0x32, 0x33),
    dimmed: Color::from_rgb8(0x70, 0x70, 0x72),
    accent: Color::from_rgb8(0x35, 0x84, 0xe4),
    on_accent: Color::WHITE,
    accent_text: Color::from_rgb8(0x1c, 0x71, 0xd8),
    raised: SHADE_OF_LIGHT.with_alpha(0.08),
    hovered: SHADE_OF_LIGHT.with_alpha(0.12),
    pressed: SHADE_OF_LIGHT.with_alpha(0.2),
    field: SHADE_OF_LIGHT.with_alpha(0.06),
    dialog: Color::WHITE,
    shade: Color::BLACK.with_alpha(0.3),
    destructive: Color::from_rgb8(0xe0, 0x1b, 0x24),
    success: Color::from_rgb8(0x2e, 0xc2, 0x7e),
    warning: Color::from_rgb8(0xe5, 0xa5, 0x0a),
    edge: Color::from_rgb8(0x8a, 0x8a, 0x8d),
    radius: 8.0,
    is_soft: false,
    row_padding: ROOMY_ROW_PADDING,
    font: None,
    mono_font: None,
};

const FALLBACK_DARK: Look = Look {
    dark: true,
    window: Color::from_rgb8(0x22, 0x22, 0x26),
    surface: Color::from_rgb8(0x2e, 0x2e, 0x32),
    border: SHADE_OF_LIGHT.with_alpha(0.36),
    strong_border: Color::WHITE.with_alpha(0.15),
    text: Color::WHITE,
    dimmed: Color::from_rgb8(0x9b, 0x9b, 0x9e),
    accent: Color::from_rgb8(0x35, 0x84, 0xe4),
    on_accent: Color::WHITE,
    accent_text: Color::from_rgb8(0x78, 0xae, 0xed),
    raised: Color::WHITE.with_alpha(0.07),
    hovered: Color::WHITE.with_alpha(0.1),
    pressed: Color::WHITE.with_alpha(0.14),
    field: Color::WHITE.with_alpha(0.08),
    dialog: Color::from_rgb8(0x36, 0x36, 0x3a),
    shade: Color::BLACK.with_alpha(0.5),
    destructive: Color::from_rgb8(0xc0, 0x1c, 0x28),
    success: Color::from_rgb8(0x26, 0xa2, 0x69),
    warning: Color::from_rgb8(0xcd, 0x93, 0x09),
    edge: Color::from_rgb8(0x8a, 0x8a, 0x8d),
    radius: 8.0,
    is_soft: false,
    row_padding: ROOMY_ROW_PADDING,
    font: None,
    mono_font: None,
};
