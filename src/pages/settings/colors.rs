use super::bound_rows::{choice_row, switch_row};
use super::{Settings, SettingsMessage};
use crate::components::color_choice::{self, Slot};
use crate::components::color_picker::color_picker;
use crate::components::cover::shown_name;
use crate::components::fields::field;
use crate::components::focus;
use crate::components::icon::{self, Symbol};
use crate::components::imported_theme::{hex, parse_color};
use crate::components::motion::{UNFOLDS_FROM, appears};
use crate::components::palette::{ThreeColors, accent_is_faint, code, pole_of};
use crate::components::preferences::{
    body, preference_group, push_button, searchable, symbol_button,
};
use crate::components::sizes::{BODY, CONTROL_GAP, ICON_GAP, SMALL};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client, EditedNumber, Picker};
use iced::font::Weight;
use iced::widget::{Column, button, column, container, row, space, stack, text};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, border};

pub const NAME_FIELD: &str = "theme-name";
const PALETTE_HEIGHT: f32 = 118.0;
const PALETTE_FITS_FROM: f32 = 560.0;
const STACKED_BLOCK_HEIGHT: f32 = 44.0;
const THEME_NAME_WIDTH: f32 = 180.0;
const COLOR_INPUT_WIDTH: f32 = 96.0;
const SWATCH_SIZE: f32 = 18.0;

pub fn colors_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
    width: f32,
) -> Element<'a, Message> {
    let colors = ThreeColors::chosen(state);
    let picked = match state.open_picker() {
        Picker::Color(slot) => Some(picker_of(state, look, colors, slot)),
        _ => None,
    };
    let game = state
        .shown_game()
        .filter(|_| state.adaptive() && state.selected_client() == Client::Player);
    let (title, description) = match game {
        Some(game) => (
            format!("Adaptive: colours from {}", shown_name(&game)),
            "Changes with the game you pick. Click a colour to make it your own theme.",
        ),
        None => (
            "Three colours, one theme".to_owned(),
            "Click a colour to change it. Quadra keeps the text easy to read.",
        ),
    };

    preference_group(look)
        .filled()
        .title(title)
        .description(description)
        .push_plain(searchable(
            palette_strip(look, colors, width),
            "Three colours background panels accent",
        ))
        .push_maybe(picked)
        .push(actions_row(settings, state, look, colors))
        .into()
}

pub fn day_and_night_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let follows = state.theme_follows_system();
    let themes = follows.then(|| {
        [
            choice_row(look, "By day", state.day_theme(), |state, theme| {
                state.set_day_theme(theme);
                color_choice::use_theme_of_the_hour(state);
            }),
            choice_row(look, "By night", state.night_theme(), |state, theme| {
                state.set_night_theme(theme);
                color_choice::use_theme_of_the_hour(state);
            }),
        ]
    });
    preference_group(look)
        .title("Day and night")
        .push(
            switch_row(
                look,
                "Follow the desktop",
                follows,
                color_choice::follow_day_and_night,
            )
            .subtitle("One theme by day, another by night"),
        )
        .extend(themes.into_iter().flatten())
        .into()
}

fn palette_strip<'a>(look: Look, colors: ThreeColors, width: f32) -> Element<'a, Message> {
    let is_stacked = !look.fits(width, PALETTE_FITS_FROM);
    let blocks = Slot::ALL.map(|slot| {
        let color = slot.of(colors);
        let ink = pole_of(color);
        let name = text(slot.name())
            .font(Font {
                weight: Weight::Bold,
                ..look.font
            })
            .size(look.sized(BODY))
            .wrapping(text::Wrapping::None);
        let code = text(hex(color))
            .font(look.mono)
            .color(ink)
            .size(look.sized(SMALL))
            .wrapping(text::Wrapping::None);
        let (share, radius) = match slot {
            Slot::Background => (60, border::left(look.radius)),
            Slot::Panels => (30, border::Radius::default()),
            Slot::Accent => (17, border::right(look.radius)),
        };
        let radius = match slot {
            _ if !is_stacked => radius,
            Slot::Background => border::top(look.radius),
            Slot::Panels => border::Radius::default(),
            Slot::Accent => border::bottom(look.radius),
        };
        let block = if is_stacked {
            let label = row![name, space().width(Length::Fill), code].align_y(Alignment::Center);
            focus::button(container(label).center_y(Length::Fill))
                .width(Length::Fill)
                .height(look.sized(STACKED_BLOCK_HEIGHT))
        } else {
            focus::button(column![name, space().height(Length::Fill), code])
                .width(Length::FillPortion(share))
                .height(look.sized(PALETTE_HEIGHT))
        };
        block
            .padding([if is_stacked { 0.0 } else { 13.0 }, 15.0])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(color)),
                text_color: ink,
                border: Border {
                    radius,
                    ..Border::default()
                },
                ..button::Style::default()
            })
            .on_press(act(move |state| {
                let picker = Picker::Color(slot);
                let is_open = state.open_picker() == picker;
                state.set_edited_number(EditedNumber::None);
                state.set_open_picker(if is_open { Picker::None } else { picker });
            }))
            .into()
    });
    let blocks: Element<'a, Message> = if is_stacked {
        Column::with_children(blocks).into()
    } else {
        row(blocks).into()
    };
    let height = if is_stacked {
        STACKED_BLOCK_HEIGHT * 3.0
    } else {
        PALETTE_HEIGHT
    };
    let outline = container(space())
        .width(Length::Fill)
        .height(look.sized(height))
        .style(style::outlined_strip(look));
    container(stack![blocks, outline])
        .padding(iced::padding::top(2).bottom(10))
        .into()
}

fn picker_of<'a>(
    state: &AppState,
    look: Look,
    colors: ThreeColors,
    slot: Slot,
) -> Element<'a, Message> {
    let color = slot.of(colors);
    let picker = color_picker(
        look,
        color,
        move |color| {
            act(move |state| {
                let colors = ThreeColors::chosen(state);
                state.set_previewed_colors(slot.put(colors, color));
            })
        },
        move |color| {
            act(move |state| {
                state.set_previewed_colors(None);
                state.set_edited_number(EditedNumber::None);
                color_choice::change(state, |colors| slot.put(colors, color));
            })
        },
    );
    let typed = match state.edited_number() {
        EditedNumber::Typed(edited, typed) if edited == slot.name() => typed,
        _ => hex(color),
    };
    let code = color_input(look, &typed, color, move |typed| {
        act(move |state| {
            state.set_edited_number(EditedNumber::Typed(slot.name().to_owned(), typed.clone()));
            if parse_color(&typed).is_some() {
                color_choice::type_color(state, slot, &typed);
            }
        })
    });
    let done = push_button(look, "Done", Emphasis::Normal)
        .on_press(act(|state| state.set_open_picker(Picker::None)));
    let controls = row![body(look, slot.name()).width(Length::Fill), code, done]
        .spacing(CONTROL_GAP)
        .align_y(Alignment::Center);
    let picker = container(column![controls, picker].spacing(CONTROL_GAP))
        .padding(iced::padding::vertical(8));
    appears(picker, UNFOLDS_FROM)
}

fn actions_row<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
    colors: ThreeColors,
) -> Element<'a, Message> {
    let undo = (!state.color_history().is_empty()).then(|| act(color_choice::undo));
    let button = |symbol, label: &'static str| symbol_button(look, symbol, label, Emphasis::Normal);
    let naming = settings.is_naming_theme;
    let named = settings.theme_name.trim();
    let actions = row![
        button(Symbol::Shuffle, "Shuffle")
            .on_press(Message::Settings(SettingsMessage::ShuffleColors)),
        button(Symbol::Undo, "Undo").on_press_maybe(undo),
        button(Symbol::Copy, "Copy code").on_press(Message::CopyToClipboard(code(colors))),
        button(Symbol::Paste, "Paste code")
            .on_press(Message::Settings(SettingsMessage::PasteColors)),
    ]
    .push(naming.then(|| {
        field(look, "Theme name", &settings.theme_name, true)
            .id(NAME_FIELD)
            .width(look.sized(THEME_NAME_WIDTH))
            .on_input(|name| Message::Settings(SettingsMessage::ThemeNameChanged(name)))
            .on_submit(Message::Settings(SettingsMessage::SaveTheme))
    }))
    .push(if naming {
        button(Symbol::Save, "Save").on_press_maybe(
            (!named.is_empty()).then_some(Message::Settings(SettingsMessage::SaveTheme)),
        )
    } else {
        button(Symbol::Save, "Save theme").on_press(Message::Settings(SettingsMessage::NameTheme))
    })
    .push(naming.then(|| {
        push_button(look, "Cancel", Emphasis::Normal)
            .on_press(Message::Settings(SettingsMessage::CancelNamingTheme))
    }))
    .spacing(CONTROL_GAP)
    .align_y(Alignment::Center)
    .wrap()
    .vertical_spacing(CONTROL_GAP);
    let (symbol, color, verdict) = match settings.color_code_problem {
        Some(problem) => (Symbol::Warning, look.warning, problem),
        None if accent_is_faint(colors) => (
            Symbol::Warning,
            look.warning,
            "The accent is hard to see here",
        ),
        None => (Symbol::Check, look.success, "Easy to read"),
    };
    let verdict = row![
        icon::tinted(symbol, color),
        body(look, verdict)
            .color(color)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(ICON_GAP)
    .align_y(Alignment::Center);
    searchable(
        if look.is_narrow {
            Element::from(column![actions, verdict].spacing(CONTROL_GAP))
        } else {
            row![container(actions).width(Length::Fill), verdict]
                .spacing(CONTROL_GAP)
                .align_y(Alignment::Center)
                .into()
        },
        "Colour code shuffle undo copy paste save theme",
    )
}

pub fn color_input<'a>(
    look: Look,
    typed: &str,
    from_theme: Color,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let parsed = parse_color(typed);
    let shown = parsed.unwrap_or(from_theme);
    let input = field(
        look,
        &hex(from_theme),
        typed,
        typed.is_empty() || parsed.is_some(),
    )
    .font(look.mono)
    .size(look.sized(SMALL))
    .width(look.sized(COLOR_INPUT_WIDTH))
    .on_input(on_input);
    row![swatch(look, shown), input]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

pub fn swatch<'a>(look: Look, shown: Color) -> Element<'a, Message> {
    container(space().width(SWATCH_SIZE).height(SWATCH_SIZE))
        .style(move |_| container::Style {
            background: Some(Background::Color(shown)),
            border: Border {
                color: look.strong_border,
                width: 1.0,
                radius: (SWATCH_SIZE / 2.0).into(),
            },
            ..container::Style::default()
        })
        .into()
}
