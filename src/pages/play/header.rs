use crate::state::{AppState, Client};
use gtk::glib;
use gtk::prelude::*;

pub fn header(state: &AppState) -> gtk::Box {
    let segments = gtk::Box::builder()
        .css_classes(["segments"])
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for client in Client::ALL {
        let segment = client_segment(state, client);
        segment.set_group(first.as_ref());
        first.get_or_insert_with(|| segment.clone());
        segments.append(&segment);
    }
    segments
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
