use adw::prelude::*;
use gtk::glib;

const ROOM_FOR_ARROW: i32 = 55;
const NARROWEST: i32 = 140;
const WIDEST: i32 = 280;
const LONGEST_CHOICE_IN_CHARACTERS: i32 = 32;

pub fn fit_to_widest_choice(row: &adw::ComboRow) {
    row.connect_map(fit);
    row.connect_sensitive_notify(fit);
    row.connect_model_notify(fit);
    row.connect_selected_notify(|row| {
        if let Some(shown) = shown_choice(row) {
            make_room_for_long_choices(shown.upcast_ref());
        }
    });
    if let Some(popover) = first_inside::<gtk::Popover>(row.upcast_ref()) {
        popover.connect_map(|popover| make_room_for_long_choices(popover.upcast_ref()));
    }
    if let Some(choices) = row.model() {
        choices.connect_items_changed(glib::clone!(
            #[weak]
            row,
            move |_, _, _, _| fit(&row)
        ));
    }
}

fn fit(row: &adw::ComboRow) {
    let Some(shown) = shown_choice(row) else {
        return;
    };
    make_room_for_long_choices(shown.upcast_ref());
    if let Some(frame) = shown.parent() {
        frame.set_valign(gtk::Align::Center);
    }
    let arrow = shown
        .next_sibling()
        .and_then(|beside| beside.first_child())
        .and_downcast::<gtk::Image>();
    if let Some(arrow) = arrow {
        arrow.set_visible(row.is_sensitive());
    }
    if !row.is_sensitive() {
        shown.set_width_request(-1);
        return;
    }
    let choices = row.model().and_downcast::<gtk::StringList>();
    let widest = choices
        .iter()
        .flat_map(|choices| (0..choices.n_items()).filter_map(|at| choices.string(at)))
        .map(|label| row.create_pango_layout(Some(&label)).pixel_size().0)
        .max()
        .unwrap_or_default();
    let width = (widest + ROOM_FOR_ARROW).clamp(NARROWEST, WIDEST);
    shown.set_width_request(width - ROOM_FOR_ARROW);
}

fn shown_choice(row: &adw::ComboRow) -> Option<gtk::ListView> {
    first_inside(row.upcast_ref())
}

fn make_room_for_long_choices(widget: &gtk::Widget) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(label) = current.downcast_ref::<gtk::Label>() {
            label.set_max_width_chars(LONGEST_CHOICE_IN_CHARACTERS);
        }
        make_room_for_long_choices(&current);
        child = current.next_sibling();
    }
}

fn first_inside<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(found) = current.downcast_ref::<T>() {
            return Some(found.clone());
        }
        if let Some(found) = first_inside(&current) {
            return Some(found);
        }
        child = current.next_sibling();
    }
    None
}
