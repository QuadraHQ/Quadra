use super::matches::{Entry, Group};
use super::places::Places;
use crate::components::place_bar::Place;
use crate::pages::settings::{can_be_shown, choose_section_of_tab};
use crate::state::AppState;
use crate::utils::scroll_into_view_once_shown;
use adw::prelude::*;
use gtk::glib;

struct FoundRow {
    row: adw::PreferencesRow,
    group_title: String,
}

pub fn setting_entries(state: &AppState, places: &Places) -> Vec<Entry> {
    places
        .tabbed
        .iter()
        .flat_map(|(place, stack)| settings_of(state, places, *place, stack))
        .collect()
}

fn settings_of(
    state: &AppState,
    places: &Places,
    place: Place,
    stack: &adw::ViewStack,
) -> Vec<Entry> {
    let pages = stack.pages();
    let mut entries = Vec::new();
    for position in 0..pages.n_items() {
        let tab = pages
            .item(position)
            .and_downcast::<adw::ViewStackPage>()
            .filter(|tab| can_be_shown(state, &tab.name().unwrap_or_default()));
        let Some(tab) = tab else {
            continue;
        };
        let mut found = Vec::new();
        find_rows(&tab.child(), "", &mut found);
        found.dedup_by(|inner, outer| is_header_of(&inner.row, &outer.row));
        let shown_in = format!("{}, {}", place.title, tab.title().unwrap_or_default());
        entries.extend(
            found
                .into_iter()
                .map(|found| setting_entry(state, places, place, stack, &tab, &shown_in, found)),
        );
    }
    entries
}

fn setting_entry(
    state: &AppState,
    places: &Places,
    place: Place,
    stack: &adw::ViewStack,
    tab: &adw::ViewStackPage,
    shown_in: &str,
    found: FoundRow,
) -> Entry {
    let words = format!("{} {} {shown_in}", found.group_title, subtitle(&found.row));
    let choose = glib::clone!(
        #[strong]
        state,
        #[strong(rename_to = pages)]
        places.pages,
        #[weak]
        stack,
        #[weak]
        tab,
        #[weak(rename_to = row)]
        found.row,
        move || {
            pages.set_visible_child_name(place.name);
            choose_section_of_tab(&state, &tab.name().unwrap_or_default());
            stack.set_visible_child(&tab.child());
            expand_around(&row);
            scroll_into_view_once_shown(&row);
            row.child_focus(gtk::DirectionType::TabForward);
        }
    );
    Entry::new(Group::Settings, found.row.title(), choose)
        .detail(shown_in)
        .also_found_by(&words)
}

fn find_rows(widget: &gtk::Widget, group_title: &str, found: &mut Vec<FoundRow>) {
    if !widget.get_visible() {
        return;
    }
    if let Some(row) = widget.downcast_ref::<adw::PreferencesRow>() {
        if !row.title().is_empty() {
            found.push(FoundRow {
                row: row.clone(),
                group_title: group_title.to_owned(),
            });
        }
        if !row.is::<adw::ExpanderRow>() {
            return;
        }
    }
    let group_title = widget
        .downcast_ref::<adw::PreferencesGroup>()
        .map_or(group_title.into(), |group| group.title());
    let mut child = widget.first_child();
    while let Some(current) = child {
        find_rows(&current, &group_title, found);
        child = current.next_sibling();
    }
}

fn is_header_of(row: &adw::PreferencesRow, expander: &adw::PreferencesRow) -> bool {
    row.is_ancestor(expander) && row.title() == expander.title()
}

fn expand_around(row: &adw::PreferencesRow) {
    let expander = row
        .parent()
        .and_then(|parent| parent.ancestor(adw::ExpanderRow::static_type()))
        .and_downcast::<adw::ExpanderRow>();
    if let Some(expander) = expander {
        expander.set_expanded(true);
    }
}

fn subtitle(row: &adw::PreferencesRow) -> String {
    if let Some(row) = row.downcast_ref::<adw::ActionRow>() {
        row.subtitle().unwrap_or_default().into()
    } else if let Some(row) = row.downcast_ref::<adw::ExpanderRow>() {
        row.subtitle().into()
    } else {
        String::new()
    }
}
