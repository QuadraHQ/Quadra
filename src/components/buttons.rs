use gtk::prelude::*;

pub const TRASH_ICON: &str = "user-trash-symbolic";
pub const ADD_ICON: &str = "list-add-symbolic";

pub fn text_button(label: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(label)
        .valign(gtk::Align::Center)
        .build()
}

pub fn symbol_button(icon: &str, label: &str) -> gtk::Button {
    gtk::Button::builder()
        .child(&symbol_and_label(icon, label))
        .valign(gtk::Align::Center)
        .build()
}

pub fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .css_classes(["flat", "image-button"])
        .valign(gtk::Align::Center)
        .build()
}

pub fn quiet_button(label: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(label)
        .css_classes(["quiet"])
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build()
}

pub fn symbol_and_label(icon: &str, label: &str) -> gtk::Box {
    let content = gtk::Box::builder()
        .halign(gtk::Align::Center)
        .spacing(8)
        .build();
    content.append(&gtk::Image::builder().icon_name(icon).build());
    content.append(&gtk::Label::new(Some(label)));
    content
}
