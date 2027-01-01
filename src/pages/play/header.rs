use crate::components::client_switch::client_switch;
use crate::state::AppState;
use gtk::prelude::*;

pub fn header(state: &AppState) -> gtk::Box {
    client_switch(state, "selected-client", |client| {
        gtk::Label::new(Some(client.short_name())).upcast()
    })
}
