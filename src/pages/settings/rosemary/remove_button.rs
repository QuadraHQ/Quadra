use adw::prelude::*;

pub fn remove_button(description: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name("user-trash-symbolic")
        .tooltip_text(description)
        .css_classes(["flat"])
        .valign(gtk::Align::Center)
        .build();
    button.update_property(&[gtk::accessible::Property::Label(description)]);
    button
}
