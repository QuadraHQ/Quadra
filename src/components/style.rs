use super::built_in_themes::built_in;
use super::imported_theme::parse_color;
use super::palette::{
    ThreeColors, mix, pole_of, readable_on, replaces_theme_surfaces, temporary_colors,
    uses_high_contrast, visible_edge, worked_out,
};
use crate::state::{AppState, Corners, Depth, Spacing, Theme};
use iced::font::Weight;
use iced::gradient::Linear;
use iced::widget::{
    button, container, pick_list, progress_bar, scrollable, text, text_editor, text_input,
};
use iced::{Background, Border, Color, Degrees, Font, Shadow, Vector, color, overlay, theme};

pub const ARCHIVO: Font = Font::with_name("Archivo");
pub const JETBRAINS_MONO: Font = Font::with_name("JetBrains Mono");

const BAR_SHADOW: [(f32, f32); 6] = [
    (0.0, 0.63),
    (0.2, 0.45),
    (0.4, 0.27),
    (0.6, 0.14),
    (0.8, 0.05),
    (1.0, 0.0),
];
const OVER_ART: f32 = 0.82;
const UNDER_PROBLEM: f32 = 0.88;
const RAISED_ON_LIGHT: f32 = 0.12;
const SOFT_RADIUS: f32 = 12.0;
const ROUND_RADIUS: f32 = 20.0;
const ROOMY_ROW_PADDING: f32 = 10.0;
const COMPACT_ROW_PADDING: f32 = 5.0;
const OUTLINED_BOX_OPACITY: f32 = 0.82;

#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub is_narrow: bool,
    pub font: Font,
    pub mono: Font,
    pub text_scale: f32,
}

impl Look {
    pub fn of(state: &AppState) -> Self {
        let mut look = Self::colored(state);
        look.edge = visible_edge(&look);
        let on_panels = |color: Color| mix(look.surface, Color { a: 1.0, ..color }, color.a);
        let (raised, hovered, pressed) = (look.raised, look.hovered, look.pressed);
        let [raised, hovered, pressed] = [raised, hovered, pressed].map(on_panels);
        (look.raised, look.hovered, look.pressed) = (raised, hovered, pressed);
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
        look.is_soft = state.depth() == Depth::Soft
            && !state.draws_in_software()
            && !uses_high_contrast(state);
        look
    }

    fn colored(state: &AppState) -> Self {
        let mut look = Self::of_theme(state);
        look.text_scale = state.text_size() as f32 / 100.0;
        let family = state.ui_font();
        if !family.is_empty() {
            let imported = state.imported_fonts();
            let weight = imported
                .0
                .iter()
                .find(|font| font.family == family)
                .map_or(Weight::Normal, |font| weight_of(font.weight));
            look.font = Font {
                weight,
                ..Font::with_name(crate::utils::lasting_name(&family))
            };
        }
        if let Some(colors) = temporary_colors(state, look.dark) {
            return worked_out(colors, look);
        }
        if replaces_theme_surfaces(state) {
            return worked_out(ThreeColors::chosen(state), look);
        }
        if let Some(accent) = parse_color(&state.accent_color()) {
            look.accent = accent;
            look.on_accent = pole_of(accent);
            look.accent_text = readable_on(accent, look.window);
        }
        look
    }

    pub fn sized(&self, size: f32) -> f32 {
        (size * self.text_scale * 2.0).round() / 2.0
    }

    pub fn of_theme(state: &AppState) -> Self {
        let imported = state.imported_themes();
        match imported.named(&state.imported_theme()) {
            Some(theme) => theme.look,
            None => Self::for_theme(state.theme()),
        }
    }

    pub fn fallback(dark: bool) -> Self {
        if dark { FALLBACK_DARK } else { FALLBACK_LIGHT }
    }

    pub fn for_theme(theme: Theme) -> Self {
        built_in(theme).look
    }

    pub fn iced_theme(&self) -> iced::Theme {
        let name = if self.dark {
            "Quadra dark"
        } else {
            "Quadra light"
        };
        iced::Theme::custom(
            name,
            theme::Palette {
                background: self.window,
                text: self.text,
                primary: self.accent_text,
                success: self.success,
                warning: self.warning,
                danger: self.destructive,
            },
        )
    }

    pub fn with_colors(&self, color: impl Fn(fn(&Self) -> Color) -> Color) -> Self {
        Self {
            window: color(|look| look.window),
            surface: color(|look| look.surface),
            border: color(|look| look.border),
            strong_border: color(|look| look.strong_border),
            text: color(|look| look.text),
            dimmed: color(|look| look.dimmed),
            accent: color(|look| look.accent),
            on_accent: color(|look| look.on_accent),
            accent_text: color(|look| look.accent_text),
            raised: color(|look| look.raised),
            hovered: color(|look| look.hovered),
            pressed: color(|look| look.pressed),
            field: color(|look| look.field),
            dialog: color(|look| look.dialog),
            shade: color(|look| look.shade),
            destructive: color(|look| look.destructive),
            success: color(|look| look.success),
            warning: color(|look| look.warning),
            edge: color(|look| look.edge),
            ..*self
        }
    }

    pub fn app_style(&self) -> theme::Style {
        theme::Style {
            background_color: self.window,
            text_color: self.text,
        }
    }

    pub fn inner(&self) -> Self {
        Self {
            radius: self.radius * 0.75,
            ..*self
        }
    }

    fn raised_fill(&self, color: Color) -> (Background, Shadow) {
        let (light, shadow) = if self.dark { (0.07, 0.36) } else { (0.2, 0.1) };
        self.lifted(
            color,
            tint(Color::WHITE, light),
            0.6,
            tint(Color::BLACK, shadow),
            2.0,
            5.0,
        )
    }

    fn raised_main(&self, color: Color) -> (Background, Shadow) {
        let light = if self.on_accent == Color::WHITE {
            tint(Color::BLACK, 0.2)
        } else {
            tint(Color::WHITE, 0.2)
        };
        let shadow = tint(Color::BLACK, if self.dark { 0.36 } else { 0.1 });
        self.lifted(color, light, 0.7, shadow, 3.0, 10.0)
    }

    fn lifted(
        &self,
        color: Color,
        top: Color,
        clear_at: f32,
        shadow: Color,
        offset: f32,
        blur_radius: f32,
    ) -> (Background, Shadow) {
        if !self.is_soft {
            return (Background::Color(color), Shadow::default());
        }
        (
            shaded(color, top, clear_at),
            Shadow {
                color: shadow,
                offset: Vector::new(0.0, offset),
                blur_radius,
            },
        )
    }

    pub fn sunk(&self, color: Color) -> Background {
        if self.is_soft {
            let shade = if self.dark { 0.34 } else { 0.09 };
            shaded(color, tint(Color::BLACK, shade), 0.7)
        } else {
            Background::Color(color)
        }
    }

    fn box_shadow(&self) -> Shadow {
        if self.is_soft {
            Shadow {
                color: tint(Color::BLACK, if self.dark { 0.3 } else { 0.08 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 14.0,
            }
        } else {
            Shadow::default()
        }
    }

    fn border(&self, color: Color) -> Border {
        Border {
            color,
            width: 1.0,
            radius: self.radius.into(),
        }
    }
}

const FALLBACK_LIGHT: Look = Look {
    dark: false,
    window: color!(0xfafafb),
    surface: color!(0xebebed),
    border: Color::from_rgba(0.0, 0.0, 0.024, 0.09),
    strong_border: Color::from_rgba(0.0, 0.0, 0.024, 0.18),
    text: color!(0x323233),
    dimmed: color!(0x707072),
    accent: color!(0x3584e4),
    on_accent: Color::WHITE,
    accent_text: color!(0x1c71d8),
    raised: Color::from_rgba(0.0, 0.0, 0.024, 0.08),
    hovered: Color::from_rgba(0.0, 0.0, 0.024, 0.12),
    pressed: Color::from_rgba(0.0, 0.0, 0.024, 0.2),
    field: Color::from_rgba(0.0, 0.0, 0.024, 0.06),
    dialog: color!(0xffffff),
    shade: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
    destructive: color!(0xe01b24),
    success: color!(0x2ec27e),
    warning: color!(0xe5a50a),
    edge: color!(0x8a8a8d),
    radius: 8.0,
    is_soft: false,
    row_padding: ROOMY_ROW_PADDING,
    is_narrow: false,
    font: Font::DEFAULT,
    mono: Font::MONOSPACE,
    text_scale: 1.0,
};

const FALLBACK_DARK: Look = Look {
    dark: true,
    window: color!(0x222226),
    surface: color!(0x2e2e32),
    border: Color::from_rgba(0.0, 0.0, 0.024, 0.36),
    strong_border: Color::from_rgba(1.0, 1.0, 1.0, 0.15),
    text: Color::WHITE,
    dimmed: color!(0x9b9b9e),
    accent: color!(0x3584e4),
    on_accent: Color::WHITE,
    accent_text: color!(0x78aeed),
    raised: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
    hovered: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
    pressed: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
    field: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
    dialog: color!(0x36363a),
    shade: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
    destructive: color!(0xc01c28),
    success: color!(0x26a269),
    warning: color!(0xcd9309),
    edge: color!(0x8a8a8d),
    radius: 8.0,
    is_soft: false,
    row_padding: ROOMY_ROW_PADDING,
    is_narrow: false,
    font: Font::DEFAULT,
    mono: Font::MONOSPACE,
    text_scale: 1.0,
};

fn tint(color: Color, opacity: f32) -> Color {
    Color {
        a: opacity,
        ..color
    }
}

fn laid_over(bottom: Color, top: Color) -> Color {
    let opacity = top.a + bottom.a * (1.0 - top.a);
    let channel = |bottom_channel: f32, top_channel: f32| {
        (top_channel * top.a + bottom_channel * bottom.a * (1.0 - top.a))
            / opacity.max(f32::EPSILON)
    };
    Color::from_rgba(
        channel(bottom.r, top.r),
        channel(bottom.g, top.g),
        channel(bottom.b, top.b),
        opacity,
    )
}

fn shaded(color: Color, top: Color, clear_at: f32) -> Background {
    iced::gradient::Linear::new(Degrees(180.0))
        .add_stop(0.0, laid_over(color, top))
        .add_stop(clear_at, color)
        .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    Normal,
    Suggested,
    Destructive,
    Outlined,
    Waiting,
    Flat,
}

pub fn emphasized(
    look: Look,
    emphasis: Emphasis,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let (background, text_color, border) = match emphasis {
            Emphasis::Normal => (look.raised, look.text, look.border(Color::TRANSPARENT)),
            Emphasis::Suggested => (look.accent, look.on_accent, look.border(look.accent)),
            Emphasis::Destructive if look.radius == 0.0 => (
                Color::TRANSPARENT,
                look.destructive,
                look.border(look.destructive),
            ),
            Emphasis::Destructive => (
                look.raised,
                look.destructive,
                look.border(Color::TRANSPARENT),
            ),
            Emphasis::Outlined | Emphasis::Waiting => {
                (look.raised, look.text, look.border(look.edge))
            }
            Emphasis::Flat => (
                Color::TRANSPARENT,
                look.text,
                look.border(Color::TRANSPARENT),
            ),
        };
        let background = match (status, emphasis) {
            (button::Status::Hovered, Emphasis::Suggested) => lighten(background, 0.08),
            (button::Status::Pressed, Emphasis::Suggested) => darken(background, 0.08),
            (button::Status::Hovered, _) => look.hovered,
            (button::Status::Pressed, _) => look.pressed,
            _ => background,
        };
        let is_disabled = status == button::Status::Disabled && emphasis != Emphasis::Waiting;
        let fade = |color: Color| if is_disabled { faded(color) } else { color };
        let is_raised =
            emphasis != Emphasis::Flat && !is_disabled && status != button::Status::Pressed;
        let (background, shadow) = match (is_raised, emphasis) {
            (false, _) => (Background::Color(fade(background)), Shadow::default()),
            (true, Emphasis::Suggested) => look.raised_main(background),
            (true, _) => look.raised_fill(background),
        };
        button::Style {
            background: Some(background),
            text_color: fade(text_color),
            border,
            shadow,
            snap: true,
        }
    }
}

fn tab(look: Look, selected: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let background = match (selected, status) {
            (true, _) => look.pressed,
            (false, button::Status::Hovered) => look.hovered,
            (false, button::Status::Pressed) => look.pressed,
            (false, _) => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: if selected || status == button::Status::Hovered {
                look.text
            } else {
                look.dimmed
            },
            border: look.border(Color::TRANSPARENT),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn quiet(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: None,
        text_color: if status == button::Status::Hovered {
            look.text
        } else {
            look.dimmed
        },
        ..button::Style::default()
    }
}

pub fn tab_in_group(
    look: Look,
    selected: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |theme, status| {
        let style = tab(look, selected)(theme, status);
        button::Style {
            background: style.background.filter(|_| !selected),
            ..style
        }
    }
}

pub fn cover(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => {
                laid_over(look.surface, look.hovered)
            }
            button::Status::Active | button::Status::Disabled => look.surface,
        })),
        text_color: look.text,
        border: look.border(Color::TRANSPARENT),
        shadow: look.box_shadow(),
        snap: true,
    }
}

pub fn theme_card(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: (status == button::Status::Hovered).then_some(Background::Color(look.hovered)),
        text_color: look.text,
        border: look.border(Color::TRANSPARENT),
        ..button::Style::default()
    }
}

pub fn letter_tile(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(laid_over(look.surface, look.raised))),
        border: Border {
            radius: iced::border::top(look.radius),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

pub fn window_button(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: match status {
            button::Status::Hovered => Some(Background::Color(look.hovered)),
            button::Status::Pressed => Some(Background::Color(look.pressed)),
            button::Status::Active | button::Status::Disabled => None,
        },
        text_color: look.text,
        border: Border {
            radius: (look.radius * 0.5).into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn search(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => {
                laid_over(look.surface, look.hovered)
            }
            button::Status::Active | button::Status::Disabled => look.surface,
        })),
        text_color: look.dimmed,
        border: look.border(Color::TRANSPARENT),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn opener(look: Look) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: Some(match status {
            button::Status::Hovered | button::Status::Pressed => Background::Color(look.hovered),
            button::Status::Active | button::Status::Disabled => look.sunk(look.window),
        }),
        text_color: look.text,
        border: look.border(look.edge),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn finder_panel(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.surface)),
        border: Border {
            color: look.strong_border,
            width: 1.0,
            radius: (look.radius * 1.2).into(),
        },
        text_color: Some(look.text),
        ..container::Style::default()
    }
}

pub fn finder_shade(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::background(tint(look.window, 0.7))
}

pub fn finder_field(look: Look) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |theme, status| text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        ..input(look, true)(theme, status)
    }
}

pub fn finder_result(
    look: Look,
    is_selected: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: (is_selected || status == button::Status::Hovered)
            .then_some(Background::Color(look.pressed)),
        text_color: look.text,
        ..button::Style::default()
    }
}

pub fn outlined_strip(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        border: look.border(look.strong_border),
        ..container::Style::default()
    }
}

pub fn outline(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.strong_border)),
        ..container::Style::default()
    }
}

pub fn settings_box(look: Look, is_filled: bool) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if is_filled {
            look.surface
        } else {
            Color {
                a: OUTLINED_BOX_OPACITY,
                ..look.window
            }
        })),
        border: Border {
            color: if is_filled {
                Color::TRANSPARENT
            } else {
                look.border
            },
            width: 1.0,
            radius: (look.radius * 1.15).into(),
        },
        shadow: if is_filled {
            look.box_shadow()
        } else {
            Shadow::default()
        },
        ..container::Style::default()
    }
}

pub fn dialog(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.dialog)),
        border: Border {
            color: look.strong_border,
            width: f32::from(look.dark),
            radius: (look.radius * 1.2).into(),
        },
        shadow: if look.is_soft {
            Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 32.0,
            }
        } else {
            Shadow::default()
        },
        text_color: Some(look.text),
        ..container::Style::default()
    }
}

pub fn shade(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.shade)),
        ..container::Style::default()
    }
}

pub fn bar(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.surface)),
        ..container::Style::default()
    }
}

pub fn bar_shadow(look: Look, away: Degrees) -> impl Fn(&iced::Theme) -> container::Style {
    let strength = match (look.is_soft, look.dark) {
        (false, _) => 0.0,
        (true, true) => 0.36,
        (true, false) => 0.1,
    };
    let shadow = BAR_SHADOW
        .into_iter()
        .fold(Linear::new(away), |shadow, (at, share)| {
            shadow.add_stop(at, tint(Color::BLACK, strength * share))
        });
    move |_| container::Style {
        background: Some(Background::Gradient(shadow.into())),
        ..container::Style::default()
    }
}

pub fn banner(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.raised)),
        text_color: Some(look.text),
        ..container::Style::default()
    }
}

pub fn tooltip(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.dialog)),
        border: look.border(look.strong_border),
        text_color: Some(look.text),
        ..container::Style::default()
    }
}

pub fn dimmed(look: Look) -> impl Fn(&iced::Theme) -> text::Style {
    move |_| text::Style {
        color: Some(look.dimmed),
    }
}

pub fn colored(color: Color) -> impl Fn(&iced::Theme) -> text::Style {
    move |_| text::Style { color: Some(color) }
}

pub fn input(
    look: Look,
    is_valid: bool,
) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_color = match status {
            _ if !is_valid => look.destructive,
            text_input::Status::Focused { .. } => look.accent,
            text_input::Status::Hovered => look.dimmed,
            _ => look.edge,
        };
        text_input::Style {
            background: look.sunk(look.window),
            border: Border {
                width: 1.0 + f32::from(!is_valid),
                ..look.border(border_color)
            },
            icon: look.dimmed,
            placeholder: look.dimmed,
            value: look.text,
            selection: Color {
                a: 0.3,
                ..look.accent
            },
        }
    }
}

pub fn editor(look: Look) -> impl Fn(&iced::Theme, text_editor::Status) -> text_editor::Style {
    move |_, status| text_editor::Style {
        background: Background::Color(look.field),
        border: look.border(match status {
            text_editor::Status::Focused { .. } => look.accent,
            _ => look.border,
        }),
        placeholder: look.dimmed,
        value: look.text,
        selection: Color {
            a: 0.3,
            ..look.accent
        },
    }
}

pub fn code(look: Look) -> impl Fn(&iced::Theme, text_editor::Status) -> text_editor::Style {
    move |_, _| text_editor::Style {
        background: Background::Color(look.field),
        border: look.border(look.border),
        placeholder: look.dimmed,
        value: look.text,
        selection: Color {
            a: 0.3,
            ..look.accent
        },
    }
}

pub fn log(look: Look) -> impl Fn(&iced::Theme, text_editor::Status) -> text_editor::Style {
    move |_, _| text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: look.dimmed,
        value: look.text,
        selection: Color {
            a: 0.3,
            ..look.accent
        },
    }
}

pub fn over_art(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    ground(look, OVER_ART)
}

pub fn problem_over_art(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    ground(look, UNDER_PROBLEM)
}

fn ground(look: Look, opacity: f32) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(look.surface.scale_alpha(opacity))),
        border: Border {
            radius: look.radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

pub fn segments(look: Look) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(look.sunk(look.window)),
        border: look.border(look.border),
        ..container::Style::default()
    }
}

pub fn choice_behind_label(
    look: Look,
) -> impl Fn(&iced::Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| pick_list::Style {
        text_color: Color::TRANSPARENT,
        placeholder_color: Color::TRANSPARENT,
        handle_color: look.dimmed,
        background: match status {
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => {
                Background::Color(look.hovered)
            }
            pick_list::Status::Active => look.sunk(look.window),
        },
        border: look.border(look.edge),
    }
}

pub fn menu(look: Look) -> impl Fn(&iced::Theme) -> overlay::menu::Style {
    move |_| overlay::menu::Style {
        background: Background::Color(look.dialog),
        border: look.border(look.strong_border),
        text_color: look.text,
        selected_text_color: look.text,
        selected_background: Background::Color(look.pressed),
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
    }
}

pub fn progress(look: Look) -> impl Fn(&iced::Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(look.pressed),
        bar: Background::Color(look.accent),
        border: Border {
            radius: (look.radius * 0.5).into(),
            ..Border::default()
        },
    }
}

pub fn download(look: Look) -> impl Fn(&iced::Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(look.surface),
        bar: Background::Color(look.pressed),
        border: look.border(look.edge),
    }
}

pub fn scrollbar(look: Look) -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut style = scrollable::default(theme, status);
        let rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: Background::Color(match status {
                    scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. } => {
                        look.strong_border
                    }
                    scrollable::Status::Active { .. } => look.border,
                }),
                border: Border {
                    radius: look.radius.into(),
                    ..Border::default()
                },
            },
        };
        style.vertical_rail = rail;
        style.horizontal_rail = rail;
        style.container = container::Style::default();
        style
    }
}

fn faded(color: Color) -> Color {
    Color {
        a: color.a * 0.45,
        ..color
    }
}

fn lighten(color: Color, amount: f32) -> Color {
    Color {
        r: (color.r + amount).min(1.0),
        g: (color.g + amount).min(1.0),
        b: (color.b + amount).min(1.0),
        ..color
    }
}

fn darken(color: Color, amount: f32) -> Color {
    Color {
        r: (color.r - amount).max(0.0),
        g: (color.g - amount).max(0.0),
        b: (color.b - amount).max(0.0),
        ..color
    }
}

pub fn weight_of(number: u16) -> Weight {
    match number {
        0..=149 => Weight::Thin,
        150..=249 => Weight::ExtraLight,
        250..=349 => Weight::Light,
        350..=449 => Weight::Normal,
        450..=549 => Weight::Medium,
        550..=649 => Weight::Semibold,
        650..=749 => Weight::Bold,
        750..=849 => Weight::ExtraBold,
        _ => Weight::Black,
    }
}

pub fn luminance(color: Color) -> f32 {
    let [red, green, blue, _] = color.into_linear();
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[cfg(test)]
fn luminance_over(top: Color, bottom: Color) -> f32 {
    luminance(top) * top.a + luminance(bottom) * (1.0 - top.a)
}

pub fn contrast(first: f32, second: f32) -> f32 {
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Choice;

    #[test]
    fn chosen_and_other_tabs_stay_readable_in_every_theme() {
        let looks = Theme::ALL
            .iter()
            .map(|&theme| Look::for_theme(theme))
            .chain([FALLBACK_LIGHT, FALLBACK_DARK]);
        for look in looks {
            let chosen = luminance_over(look.pressed, look.window);
            assert!(contrast(luminance(look.text), chosen) >= 4.5, "{look:?}");
            let window = luminance(look.window);
            assert!(contrast(luminance(look.dimmed), window) >= 4.5, "{look:?}");
        }
    }
}
