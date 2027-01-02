use crate::components::client_switch::client_switch;
use crate::state::AppState;

pub fn header(state: &AppState) -> gtk::Box {
    client_switch(state, "selected-client")
}
