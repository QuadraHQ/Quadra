mod history_group;
mod join_availability;
mod join_by_link_row;
pub mod place_link;
mod region_row;
pub mod time_since;

use crate::backend;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use history_group::history_groups;
use join_availability::JoinAvailability;
use join_by_link_row::join_by_link_row;
use region_row::preferred_region_row;

pub fn servers_page(state: &AppState) -> gtk::Widget {
    let join_availability = JoinAvailability::follow(state);

    let joining_group = adw::PreferencesGroup::builder()
        .title(tr!("Joining"))
        .build();
    let region_row = preferred_region_row(state);
    if backend::ROVALRA_IS_ENABLED {
        joining_group.set_description(Some(tr!(
            "With a preferred region, games started from this page join a server there, \
             picked from RoValra's server list (apis.rovalra.com). RoValra sees the game and \
             the region, not your account."
        )));
    } else {
        region_row.set_sensitive(false);
        region_row.set_subtitle(tr!("Unavailable for now"));
    }
    joining_group.add(&region_row);
    joining_group.add(&join_by_link_row(state, &join_availability));

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(12)
        .build();
    content.append(&joining_group);
    for group in history_groups(state, &join_availability) {
        content.append(&group);
    }

    let centered = adw::Clamp::builder()
        .maximum_size(600)
        .child(&content)
        .build();
    let page = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&centered)
        .vexpand(true)
        .build();
    load_regions_when_first_shown(&page, state);

    page.upcast()
}

fn load_regions_when_first_shown(page: &gtk::ScrolledWindow, state: &AppState) {
    let handler = std::rc::Rc::new(std::cell::Cell::new(None));
    let first_map = page.connect_map(glib::clone!(
        #[strong]
        state,
        #[strong]
        handler,
        move |page| {
            backend::load_regions(&state);
            if let Some(handler) = handler.take() {
                page.disconnect(handler);
            }
        }
    ));
    handler.set(Some(first_map));
}
