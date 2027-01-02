use gtk::pango;
use gtk::prelude::*;

pub const NARROWEST_CARD: i32 = 118;
const CARD_GAP: u32 = 8;
const MOST_ACROSS: u32 = 24;

pub struct PreviewCard {
    pub name: String,
    pub button: gtk::Button,
}

impl PreviewCard {
    pub fn new(name: &str, title: &str, preview: &impl IsA<gtk::Widget>) -> Self {
        let label = gtk::Label::builder()
            .label(title)
            .ellipsize(pango::EllipsizeMode::End)
            .xalign(0.0)
            .margin_start(9)
            .margin_end(9)
            .margin_top(6)
            .margin_bottom(6)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(preview);
        content.append(&label);
        let button = gtk::Button::builder()
            .child(&content)
            .css_classes(["preview-card"])
            .overflow(gtk::Overflow::Hidden)
            .build();
        button.update_property(&[gtk::accessible::Property::Label(title)]);
        Self {
            name: name.to_owned(),
            button,
        }
    }
}

pub fn card_gallery() -> gtk::FlowBox {
    gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(1)
        .max_children_per_line(MOST_ACROSS)
        .column_spacing(CARD_GAP)
        .row_spacing(CARD_GAP)
        .margin_bottom(8)
        .css_classes(["card-gallery"])
        .build()
}

pub fn show_cards(gallery: &gtk::FlowBox, cards: &[PreviewCard]) {
    gallery.remove_all();
    for card in cards {
        gallery.append(&card.button);
        if let Some(child) = card.button.parent() {
            child.set_focusable(false);
        }
    }
}

pub fn mark_chosen(cards: &[PreviewCard], chosen: &str) {
    for card in cards {
        if card.name == chosen {
            card.button.add_css_class("chosen");
        } else {
            card.button.remove_css_class("chosen");
        }
    }
}

pub fn gallery_row(title: &str, gallery: &gtk::FlowBox) -> adw::PreferencesRow {
    adw::PreferencesRow::builder()
        .title(title)
        .activatable(false)
        .focusable(false)
        .css_classes(["note"])
        .child(gallery)
        .build()
}
