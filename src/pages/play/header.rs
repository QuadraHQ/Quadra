use crate::backend;
use crate::components::buttons::symbol_button;
use crate::components::play_action::{PROPERTIES_THAT_DECIDE_PLAY_ACTION, PlayAction};
use crate::i18n::tr;
use crate::state::{AppState, Client};
use gtk::glib;
use gtk::prelude::*;

pub fn header(state: &AppState) -> gtk::Box {
    let segments = gtk::Box::builder()
        .css_classes(["segments"])
        .valign(gtk::Align::Center)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for client in Client::ALL {
        let segment = client_segment(state, client);
        segment.set_group(first.as_ref());
        first.get_or_insert_with(|| segment.clone());
        segments.append(&segment);
    }
    let header = gtk::Box::builder()
        .spacing(16)
        .valign(gtk::Align::Center)
        .build();
    header.append(&segments);
    header.append(&open_roblox_button(state));
    header
}

fn client_segment(state: &AppState, client: Client) -> gtk::ToggleButton {
    let segment = gtk::ToggleButton::builder()
        .label(client.short_name())
        .build();
    state.follow_properties(
        &["selected-client"],
        glib::clone!(
            #[weak]
            segment,
            move |state| segment.set_active(state.selected_client() == client)
        ),
    );
    segment.connect_toggled(glib::clone!(
        #[strong]
        state,
        move |segment| {
            if segment.is_active() && state.selected_client() != client {
                state.set_selected_client(client);
            }
        }
    ));
    segment
}

fn open_roblox_button(state: &AppState) -> gtk::Button {
    let button = symbol_button("quadra-arrow-square-out-symbolic", tr!("Open Roblox"));
    button.add_css_class("open-roblox");
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::play(&state)
    ));
    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_PLAY_ACTION
        .into_iter()
        .chain(["server-history"])
        .collect();
    state.follow_properties(
        &decided_by,
        glib::clone!(
            #[weak]
            button,
            move |state| {
                let action = PlayAction::for_client(state, Client::Player);
                button.set_sensitive(
                    action == PlayAction::Play(Client::Player) && action.is_available(state),
                );
                button.set_visible(
                    state.selected_client() == Client::Player
                        && !state.server_history().0.is_empty(),
                );
            }
        ),
    );
    button
}
