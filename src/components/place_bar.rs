use super::icon::app_icon;
use gtk::glib;
use gtk::prelude::*;

#[derive(Clone, Copy)]
pub struct Place {
    pub name: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub icon_when_shown: &'static str,
}

pub fn side_bar(places: &[Place], stack: &adw::ViewStack) -> gtk::Box {
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(4)
        .css_classes(["side-bar"])
        .build();
    let logo = app_icon(38);
    logo.add_css_class("logo");
    bar.append(&logo);
    let items = place_items(places, stack);
    let above = items.len().saturating_sub(1);
    for item in &items[..above] {
        bar.append(item);
    }
    bar.append(&gtk::Box::builder().vexpand(true).build());
    if let Some(last) = items.last() {
        bar.append(last);
    }
    bar
}

pub fn bottom_bar(places: &[Place], stack: &adw::ViewStack) -> gtk::Box {
    let bar = gtk::Box::builder()
        .homogeneous(true)
        .css_classes(["bottom-bar"])
        .build();
    for item in place_items(places, stack) {
        item.set_halign(gtk::Align::Center);
        bar.append(&item);
    }
    bar
}

fn place_items(places: &[Place], stack: &adw::ViewStack) -> Vec<gtk::ToggleButton> {
    let mut items: Vec<gtk::ToggleButton> = Vec::new();
    for &place in places {
        let item = place_item(place, stack);
        item.set_group(items.first());
        items.push(item);
    }
    items
}

fn place_item(place: Place, stack: &adw::ViewStack) -> gtk::ToggleButton {
    let icon = gtk::Image::builder().pixel_size(24).build();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .valign(gtk::Align::Center)
        .build();
    content.append(&icon);
    content.append(&gtk::Label::new(Some(place.title)));
    let item = gtk::ToggleButton::builder()
        .child(&content)
        .css_classes(["side-item"])
        .build();
    item.update_property(&[gtk::accessible::Property::Label(place.title)]);

    let show = glib::clone!(
        #[weak]
        item,
        #[weak]
        icon,
        move |stack: &adw::ViewStack| {
            let is_shown = stack.visible_child_name().as_deref() == Some(place.name);
            icon.set_icon_name(Some(if is_shown {
                place.icon_when_shown
            } else {
                place.icon
            }));
            item.set_active(is_shown);
        }
    );
    show(stack);
    stack.connect_visible_child_name_notify(show);
    item.connect_toggled(glib::clone!(
        #[weak]
        stack,
        move |item| {
            if item.is_active() {
                stack.set_visible_child_name(place.name);
            }
        }
    ));
    item
}
