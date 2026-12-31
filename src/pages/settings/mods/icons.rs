use crate::components::color_picker::color_picker;
use crate::components::imported_theme::{hex, parse_color};
use crate::components::motion::{UNFOLDS_FROM, appears};
use crate::components::one_line::one_line;
use crate::components::picker::{Opener, picker_row};
use crate::components::preferences::{preference_group, push_button, searchable};
use crate::components::sizes::{BODY, CONTROL_GAP, ICON_GAP};
use crate::components::style::{Emphasis, Look};
use crate::pages::settings::bound_rows::switch_row;
use crate::pages::settings::colors::{color_input, swatch};
use crate::quadra::{Message, act};
use crate::state::{AppState, EditedNumber, Picker};
use iced::widget::{column, container, row};
use iced::{Alignment, Color, Element};

const TITLE: &str = "Icon colour";

pub fn icons_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let typed = match state.edited_number() {
        EditedNumber::Typed(edited, typed) if edited == TITLE => typed,
        _ => state.icon_color(),
    };
    let chosen = parse_color(&typed);
    let label = chosen.map_or("Default".to_owned(), hex);
    let label = one_line(label, look.font, look.sized(BODY), look.line()).fills();
    let shown = row![swatch(look, chosen.unwrap_or(Color::WHITE)), label]
        .spacing(ICON_GAP)
        .align_y(Alignment::Center);

    preference_group(look)
        .title("Icons")
        .push(picker_row(
            state,
            look,
            Opener {
                picker: Picker::IconColor,
                title: TITLE,
                subtitle: "Colours Roblox's menu icons the next time it starts",
                shown: shown.into(),
            },
        ))
        .push_maybe((state.open_picker() == Picker::IconColor).then(|| {
            searchable(
                icon_color_picker(look, &typed, chosen.unwrap_or(look.accent)),
                "Icon colour picker",
            )
        }))
        .push(
            switch_row(
                look,
                "Quadra's logo",
                state.quadra_logo_in_roblox(),
                |state, on| state.set_quadra_logo_in_roblox(on),
            )
            .subtitle("Replaces the Roblox logo in the game"),
        )
        .into()
}

fn icon_color_picker<'a>(look: Look, typed: &str, color: Color) -> Element<'a, Message> {
    let picker = color_picker(
        look,
        color,
        |color| act(move |state| edit(state, hex(color))),
        |color| act(move |state| choose(state, hex(color))),
    );
    let code = color_input(look, typed, color, |typed| {
        act(move |state| {
            if typed.trim().is_empty() || parse_color(&typed).is_some() {
                state.set_icon_color(typed.trim().to_owned());
            }
            edit(state, typed.clone());
        })
    });
    let default = push_button(look, "Default", Emphasis::Normal)
        .on_press(act(|state| choose(state, String::new())));
    let done = push_button(look, "Done", Emphasis::Normal).on_press(act(|state| {
        state.set_edited_number(EditedNumber::None);
        state.set_open_picker(Picker::None);
    }));
    let controls = row![code, default, done]
        .spacing(CONTROL_GAP)
        .align_y(Alignment::Center)
        .wrap()
        .vertical_spacing(CONTROL_GAP);
    let picker = container(column![controls, picker].spacing(CONTROL_GAP))
        .padding(iced::padding::vertical(8));
    appears(picker, UNFOLDS_FROM)
}

fn edit(state: &AppState, color: String) {
    state.set_edited_number(EditedNumber::Typed(TITLE.to_owned(), color));
}

fn choose(state: &AppState, color: String) {
    state.set_edited_number(EditedNumber::None);
    state.set_icon_color(color);
}
