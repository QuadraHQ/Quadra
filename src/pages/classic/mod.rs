mod home;
mod servers;

use crate::state::AppState;

pub fn home_page(state: &AppState) -> gtk::Widget {
    home::home_page(state)
}

pub fn servers_page(state: &AppState) -> gtk::Widget {
    servers::servers_page(state)
}
