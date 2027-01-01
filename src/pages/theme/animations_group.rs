use crate::backend::animations;
use crate::components::bound_rows::{explain, switch_row};
use crate::components::preview_cards::{
    NARROWEST_CARD, PreviewCard, card_gallery, gallery_row, mark_chosen, show_cards,
};
use crate::components::scene_backdrop::scene_preview;
use crate::components::square::Square;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const THEMES_OWN: &str = "";

pub fn animations_group(state: &AppState) -> adw::PreferencesGroup {
    let animated_row = switch_row(state, "animated-backgrounds", tr!("Animated backgrounds"));
    explain(
        &animated_row,
        tr!("Off saves power"),
        tr!("Plays the animation behind the window. Restart Quadra after turning it on"),
    );
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Background"))
        .css_classes(["filled"])
        .build();
    group.add(&animated_row);
    group.add(&gallery_row(tr!("Background animation"), &gallery(state)));
    group
}

fn gallery(state: &AppState) -> gtk::FlowBox {
    let gallery = card_gallery();
    let cards: Vec<PreviewCard> = std::iter::once(THEMES_OWN)
        .chain(animations::bundled_names())
        .map(|name| animation_card(state, name))
        .collect();
    show_cards(&gallery, &cards);
    state.follow_properties(&["background-animation"], move |state| {
        mark_chosen(&cards, &state.background_animation());
    });
    gallery
}

fn animation_card(state: &AppState, name: &'static str) -> PreviewCard {
    let scene = scene_preview(state, name);
    let square = Square::new(NARROWEST_CARD, scene.area());
    square.add_css_class("animation-preview");
    let card = PreviewCard::new(name, &animation_title(name), &square);
    card.button.connect_state_flags_changed(move |button, _| {
        let is_pointed_at = button
            .state_flags()
            .intersects(gtk::StateFlags::PRELIGHT | gtk::StateFlags::FOCUS_VISIBLE);
        scene.play(is_pointed_at);
    });
    card.button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| state.set_background_animation(name)
    ));
    card
}

fn animation_title(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => tr!("Theme's own").to_owned(),
    }
}
