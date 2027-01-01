mod animations_group;
mod appearance;
mod colors_group;
mod day_and_night_group;
mod themes_group;

use crate::components::boxes::boxes_page;
use crate::components::color_choice;
use crate::components::reset_tab_button::reset_tab_button;
use crate::components::tabs::{Tab, TabbedPage, tabbed_page};
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::unfocus_on_outside_click;
use adw::prelude::*;
use animations_group::animations_group;
use appearance::{picture_group, play_page_group, shape_group, window_group};
use colors_group::colors_group;
use day_and_night_group::day_and_night_group;
use themes_group::themes_group;
pub use themes_group::{adaptive_row, theme_gallery_row};

const COLOR_PROPERTIES: [&str; 8] = [
    "adaptive",
    "theme",
    "theme_follows_system",
    "background_color",
    "panel_color",
    "accent_color",
    "day_theme",
    "night_theme",
];
const LAYOUT_PROPERTIES: [&str; 10] = [
    "ui_font",
    "text_size",
    "corners",
    "spacing",
    "depth",
    "bar_place",
    "play_backdrop",
    "show_recent_games",
    "get_game_art",
    "blur_game_art",
];
const BACKGROUND_PROPERTIES: [&str; 3] = [
    "background_animation",
    "background_picture",
    "animated_backgrounds",
];

pub fn theme_page(state: &AppState) -> TabbedPage {
    let page = tabbed_page(
        tr!("Theme"),
        vec![
            Tab::new(
                "colours",
                tr!("Colours"),
                gtk::Image::from_icon_name("preferences-color-symbolic"),
                &colors_tab(state),
            ),
            Tab::new(
                "layout",
                tr!("Layout"),
                gtk::Image::from_icon_name("view-grid-symbolic"),
                &layout_tab(state),
            ),
            Tab::new(
                "background",
                tr!("Background"),
                gtk::Image::from_icon_name("preferences-desktop-wallpaper-symbolic"),
                &background_tab(state),
            ),
        ],
    );
    unfocus_on_outside_click(&page.stack);
    page
}

fn colors_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        colors_group(state).upcast::<gtk::Widget>(),
        themes_group(state).upcast(),
        day_and_night_group(state).upcast(),
        reset_tab_button(state, tr!("Colours"), |state| {
            color_choice::put_back(state, &COLOR_PROPERTIES);
        })
        .upcast(),
    ])
}

fn layout_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        shape_group(state).upcast::<gtk::Widget>(),
        window_group(state).upcast(),
        play_page_group(state).upcast(),
        reset_tab_button(state, tr!("Layout"), |state| {
            state.put_back(&LAYOUT_PROPERTIES)
        })
        .upcast(),
    ])
}

fn background_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        animations_group(state).upcast::<gtk::Widget>(),
        picture_group(state).upcast(),
        reset_tab_button(state, tr!("Background"), |state| {
            state.put_back(&BACKGROUND_PROPERTIES)
        })
        .upcast(),
    ])
}
