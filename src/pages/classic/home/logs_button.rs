use crate::components::logs_dialog::logs_dialog;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;

pub fn logs_button(state: &AppState, client: Client) -> gtk::Button {
    let content = adw::ButtonContent::builder()
        .label(tr!("Show Logs"))
        .icon_name("utilities-terminal-symbolic")
        .build();

    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["flat"])
        .halign(gtk::Align::Center)
        .margin_top(12)
        .build();

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| logs_dialog(&state, client).present(Some(button))
    ));

    button
}
