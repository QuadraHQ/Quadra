use crate::utils::{APP_ICON_PNG, create_parent_directory};
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::path::Path;

macro_rules! phosphor_icons {
    ($($name:literal,)*) => {
        const PHOSPHOR_ICONS: &[(&str, &[u8])] = &[
            $((
                concat!("quadra-", $name, "-symbolic.svg"),
                include_bytes!(concat!("../../data/icons/phosphor/", $name, ".svg")),
            ),)*
        ];
    };
}

phosphor_icons! {
    "arrow-circle-up",
    "arrow-counter-clockwise",
    "arrow-square-out",
    "bezier-curve",
    "caret-down",
    "caret-up",
    "check",
    "clipboard-text",
    "copy",
    "crosshair",
    "cube",
    "download-simple",
    "floppy-disk",
    "game-controller",
    "game-controller-fill",
    "gear-six",
    "gear-six-fill",
    "lamp",
    "lightbulb",
    "magnifying-glass",
    "map-pin",
    "mark",
    "minus",
    "paint-brush",
    "palette",
    "palette-fill",
    "play",
    "play-fill",
    "plus",
    "push-pin",
    "scales",
    "shuffle",
    "sparkle",
    "square",
    "stop",
    "sun",
    "terminal-window",
    "trash",
    "user",
    "warning",
    "x",
}

pub fn register_bundled_icons(display: &gdk::Display) {
    let directory = glib::user_cache_dir().join("quadra").join("icons");
    for (name, contents) in PHOSPHOR_ICONS {
        if let Err(error) = write_if_changed(&directory.join(name), contents) {
            eprintln!("Failed to prepare the icon {name}: {error}");
        }
    }
    gtk::IconTheme::for_display(display).add_search_path(directory);
}

fn write_if_changed(file: &Path, contents: &[u8]) -> std::io::Result<()> {
    if std::fs::read(file).ok().as_deref() == Some(contents) {
        return Ok(());
    }
    create_parent_directory(file)?;
    std::fs::write(file, contents)
}

pub fn app_icon_texture() -> Result<gdk::Texture, glib::Error> {
    gdk::Texture::from_bytes(&glib::Bytes::from_static(APP_ICON_PNG))
}

pub fn app_icon(size: i32) -> gtk::Image {
    let icon = gtk::Image::new();
    match app_icon_texture() {
        Ok(texture) => icon.set_paintable(Some(&texture)),
        Err(error) => eprintln!("Failed to load the app icon: {error}"),
    }
    icon.set_pixel_size(size);
    icon.add_css_class("app-icon");

    icon
}
