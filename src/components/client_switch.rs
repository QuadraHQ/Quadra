use crate::state::{AppState, Client};
use gtk::glib;
use gtk::prelude::*;

pub fn client_switch(
    state: &AppState,
    property: &'static str,
    face: impl Fn(Client) -> gtk::Widget,
) -> gtk::Box {
    let switch = gtk::Box::builder()
        .css_classes(["segments"])
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for client in Client::ALL {
        let segment = client_segment(state, property, client, &face(client));
        segment.set_group(first.as_ref());
        first.get_or_insert_with(|| segment.clone());
        switch.append(&segment);
    }
    switch
}

fn client_segment(
    state: &AppState,
    property: &'static str,
    client: Client,
    face: &gtk::Widget,
) -> gtk::ToggleButton {
    let segment = gtk::ToggleButton::builder().child(face).build();
    segment.update_property(&[gtk::accessible::Property::Label(client.short_name())]);
    state.follow_properties(
        &[property],
        glib::clone!(
            #[weak]
            segment,
            move |state| segment.set_active(state.property::<Client>(property) == client)
        ),
    );
    segment.connect_toggled(glib::clone!(
        #[strong]
        state,
        move |segment| {
            if segment.is_active() && state.property::<Client>(property) != client {
                state.set_property(property, client);
            }
        }
    ));
    segment
}
