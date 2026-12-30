use super::place_bar::Place;
use super::tabs::PageParts;
use super::window_buttons::{Side, window_buttons};
use crate::components::buttons::{SMALL_ICON_SIZE, symbol_and_label};
use crate::i18n::tr;
use gtk::prelude::*;

pub struct TitleBar {
    pub widget: gtk::WindowHandle,
    pub search: gtk::Button,
    pub search_label: gtk::Widget,
}

pub fn title_bar(
    window: &impl IsA<gtk::Window>,
    pages: &adw::ViewStack,
    parts: &[(Place, PageParts)],
) -> TitleBar {
    let headers = gtk::Stack::builder()
        .hexpand(true)
        .hhomogeneous(false)
        .build();
    for (place, parts) in parts {
        headers.add_named(&parts.header, Some(place.name));
    }
    pages
        .bind_property("visible-child-name", &headers, "visible-child-name")
        .sync_create()
        .build();

    let content = symbol_and_label(
        "quadra-magnifying-glass-symbolic",
        SMALL_ICON_SIZE,
        tr!("Search"),
    );
    let search = gtk::Button::builder()
        .child(&content)
        .tooltip_text(tr!("Search"))
        .css_classes(["search-button"])
        .valign(gtk::Align::Center)
        .build();

    let bar = gtk::Box::builder()
        .css_classes(["title-bar"])
        .spacing(14)
        .build();
    bar.append(&window_buttons(window, Side::Start));
    bar.append(&shrinkable(&headers));
    bar.append(&search);
    bar.append(&window_buttons(window, Side::End));
    TitleBar {
        widget: gtk::WindowHandle::builder().child(&bar).build(),
        search,
        search_label: content.last_child().unwrap_or_else(|| content.upcast()),
    }
}

fn shrinkable(headers: &gtk::Stack) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .hexpand(true)
        .child(headers)
        .build()
}

pub fn mark_over_art(bar: &gtk::WindowHandle, is_over_art: bool) {
    if is_over_art {
        bar.add_css_class("over-art");
    } else {
        bar.remove_css_class("over-art");
    }
}
