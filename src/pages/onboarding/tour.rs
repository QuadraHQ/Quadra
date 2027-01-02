use super::explained;
use crate::components::place_bar::Place;
use crate::i18n::tr;
use adw::prelude::*;

pub fn tour(places: &[Place]) -> gtk::Box {
    let group = adw::PreferencesGroup::new();
    for place in places {
        group.add(&place_row(place.icon, place.title, place.purpose));
    }
    group.add(&place_row(
        "edit-find-symbolic",
        tr!("Search"),
        tr!("Press Ctrl+K to find any game or setting"),
    ));
    let content = explained(
        tr!("Where to find things"),
        tr!("Quadra has four pages, and one search for all of them."),
    );
    content.append(&group);
    content
}

fn place_row(icon: &str, title: &str, purpose: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(purpose)
        .build();
    row.add_prefix(&gtk::Image::from_icon_name(icon));
    row
}
