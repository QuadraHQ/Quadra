use adw::prelude::*;
use gtk::glib;

const ROOM_FOR_ARROW: i32 = 55;
const NARROWEST: i32 = 140;
const WIDEST: i32 = 280;

pub fn fit_to_widest_choice(row: &adw::ComboRow) {
    row.connect_map(fit);
    row.connect_sensitive_notify(fit);
    row.connect_model_notify(fit);
    if let Some(choices) = row.model() {
        choices.connect_items_changed(glib::clone!(
            #[weak]
            row,
            move |_, _, _, _| fit(&row)
        ));
    }
}

fn fit(row: &adw::ComboRow) {
    let Some(shown) = shown_choice(row.upcast_ref()) else {
        return;
    };
    if let Some(frame) = shown.parent() {
        frame.set_valign(gtk::Align::Center);
    }
    let arrow = shown
        .next_sibling()
        .and_then(|beside| beside.first_child())
        .and_downcast::<gtk::Image>();
    if let Some(arrow) = arrow {
        arrow.set_icon_name(Some("quadra-caret-down-symbolic"));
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

fn shown_choice(widget: &gtk::Widget) -> Option<gtk::ListView> {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(list) = current.downcast_ref::<gtk::ListView>() {
            return Some(list.clone());
        }
        if let Some(list) = shown_choice(&current) {
            return Some(list);
        }
        child = current.next_sibling();
    }
    None
}
