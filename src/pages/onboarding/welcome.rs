use super::explained;
use crate::components::icon::app_icon;
use crate::i18n::tr;
use gtk::prelude::*;

const ICON_SIZE: i32 = 96;

pub fn welcome() -> gtk::Box {
    let content = explained(
        tr!("Welcome to Quadra"),
        tr!("Quadra runs Roblox and Roblox Studio on Linux. Setting it up takes a few clicks."),
    );
    let icon = app_icon(ICON_SIZE);
    icon.set_halign(gtk::Align::Start);
    content.prepend(&icon);
    content
}
