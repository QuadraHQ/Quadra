use crate::backend;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{
    PreferenceRow, icon_button, preference_group, preference_row, push_button, searchable,
};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::settings::{Settings, SettingsMessage};
use crate::quadra::{Message, act};
use crate::state::AppState;
use crate::utils::path_for_display;
use iced::widget::{container, row, text_input};
use iced::{Alignment, Element};

pub fn prefix_groups<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> [Element<'a, Message>; 2] {
    let list_group = preference_group(look)
        .title("Prefixes")
        .description(
            "The Darwin filesystem Roblox runs in. Each one has its own Roblox sign-in, \
             settings and files.",
        )
        .extend(
            state
                .available_prefixes()
                .into_iter()
                .map(|name| prefix_row(state, name, look)),
        );
    let selected_group = preference_group(look)
        .push(prefix_status_row(state, look))
        .push(create_prefix_row(
            &settings.new_prefix_name,
            !state.busy(),
            look,
        ));

    [list_group.into(), selected_group.into()]
}

fn prefix_row<'a>(state: &AppState, name: String, look: Look) -> PreferenceRow<'a> {
    let is_selected = state.prefix() == name;
    let is_idle = !state.busy() && !state.running();
    let location = backend::prefix_location(&name).map(|location| path_for_display(&location));
    let mut row = preference_row(look, name.clone()).subtitle_maybe(location);

    if is_selected {
        row = row.prefix(icon::tinted(Symbol::Check, look.accent_text));
    } else {
        let selected = name.clone();
        row = row.suffix(
            push_button(look, "Use", Emphasis::Normal)
                .on_press(act(move |state| state.set_prefix(selected.as_str()))),
        );
    }
    if backend::prefix_can_be_removed(&name) {
        row = row.suffix(icon_button(
            look,
            Symbol::Trash,
            "Delete this prefix",
            is_idle.then(|| confirm_removal(name)),
        ));
    }
    row
}

fn confirm_removal(name: String) -> Message {
    Message::Alert(confirm_destruction(
        format!("Delete the prefix {name}?"),
        "The Roblox sign-in, settings and files inside it are deleted.",
        "Delete",
        act(move |state| backend::remove_prefix(state, &name)),
    ))
}

fn create_prefix_row<'a>(name: &'a str, is_idle: bool, look: Look) -> Element<'a, Message> {
    let create = Message::Settings(SettingsMessage::CreatePrefix);
    let input = text_input("Create a prefix", name)
        .font(look.font)
        .size(look.sized(14.0))
        .padding([7, 10])
        .style(style::input(look, true))
        .on_input_maybe(
            is_idle.then_some(|name| Message::Settings(SettingsMessage::PrefixNameChanged(name))),
        )
        .on_submit_maybe(is_idle.then(|| create.clone()));
    let apply = icon_button(
        look,
        Symbol::Add,
        "Create this prefix",
        (is_idle && !name.trim().is_empty()).then_some(create),
    );

    searchable(
        container(row![input, apply].spacing(6).align_y(Alignment::Center)).padding([6, 12]),
        "Create a prefix",
    )
}

#[derive(Clone, Copy)]
enum PrefixAction {
    InstallDarwinBase,
    UpdateDarwinBase,
    RepairPrefix,
}

impl PrefixAction {
    fn for_state(state: &AppState) -> Self {
        if !state.darwin_base_installed() {
            Self::InstallDarwinBase
        } else if !state.newer_darwin_base().is_empty() {
            Self::UpdateDarwinBase
        } else {
            Self::RepairPrefix
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::InstallDarwinBase => "Install",
            Self::UpdateDarwinBase => "Update",
            Self::RepairPrefix => "Repair",
        }
    }

    fn perform(self, state: &AppState) {
        match self {
            Self::InstallDarwinBase => backend::install_darwin_base(state),
            Self::UpdateDarwinBase => backend::update_darwin_base(state),
            Self::RepairPrefix => backend::repair_prefix(state),
        }
    }
}

fn prefix_status_row<'a>(state: &AppState, look: Look) -> PreferenceRow<'a> {
    let action = PrefixAction::for_state(state);
    let (subtitle, symbol, color) = match action {
        PrefixAction::InstallDarwinBase => (
            "Darwin base not installed".to_owned(),
            Symbol::Warning,
            look.warning,
        ),
        PrefixAction::UpdateDarwinBase => (
            format!(
                "Darwin base {} is available, it installs when you play",
                state.newer_darwin_base()
            ),
            Symbol::Update,
            look.success,
        ),
        PrefixAction::RepairPrefix => (
            "Darwin base installed".to_owned(),
            Symbol::Check,
            look.success,
        ),
    };
    let can_act = state.rosemary_installed() && !state.busy();

    preference_row(look, "Prefix status")
        .subtitle(subtitle)
        .prefix(icon::tinted(symbol, color))
        .suffix(
            push_button(look, action.label(), Emphasis::Normal)
                .on_press_maybe(can_act.then(|| act(move |state| action.perform(state)))),
        )
}
