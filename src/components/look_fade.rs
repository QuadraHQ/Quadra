use super::look::{Look, PROPERTIES_THAT_DECIDE_LOOK};
use crate::pages::play::shown_art;
use crate::state::AppState;
use adw::prelude::*;
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::rc::Rc;

const FADE_MILLISECONDS: u32 = 320;

pub fn look_fade(state: &AppState) -> gtk::Overlay {
    let previous_look = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Fill)
        .can_shrink(true)
        .can_target(false)
        .visible(false)
        .build();
    let fade = gtk::Overlay::new();
    fade.add_overlay(&previous_look);

    let last_frame = gtk::WidgetPaintable::new(Some(&fade));
    let captured: Rc<RefCell<Option<gdk::Paintable>>> = Rc::default();
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_LOOK,
        glib::clone!(
            #[weak]
            fade,
            #[strong]
            captured,
            move |state| {
                let is_first_change = captured.borrow().is_none();
                if is_first_change && fade.is_mapped() && !state.color_history().is_adjusting() {
                    captured.replace(Some(last_frame.current_image()));
                }
            }
        ),
    );

    let shown = RefCell::new(look_and_art(state));
    let fading: RefCell<Option<adw::TimedAnimation>> = RefCell::default();
    state.connect_properties_settled(
        &PROPERTIES_THAT_DECIDE_LOOK,
        glib::clone!(
            #[weak]
            previous_look,
            move |state| {
                let shown_before = captured.take();
                let next = look_and_art(state);
                let is_unchanged = *shown.borrow() == next;
                shown.replace(next);
                if is_unchanged || shown_before.is_none() {
                    return;
                }
                if let Some(animation) = fading.take() {
                    animation.pause();
                }
                previous_look.set_paintable(shown_before.as_ref());
                previous_look.set_visible(true);
                fading.replace(Some(fade_out(&previous_look)));
            }
        ),
    );
    fade
}

fn look_and_art(state: &AppState) -> (Look, Option<u64>) {
    let game_with_art = shown_art(state).map(|(universe_id, _)| universe_id);
    (Look::of(state), game_with_art)
}

fn fade_out(picture: &gtk::Picture) -> adw::TimedAnimation {
    let target = adw::PropertyAnimationTarget::new(picture, "opacity");
    let animation = adw::TimedAnimation::new(picture, 1.0, 0.0, FADE_MILLISECONDS, target);
    animation.connect_done(glib::clone!(
        #[weak]
        picture,
        move |_| {
            picture.set_visible(false);
            picture.set_paintable(gdk::Paintable::NONE);
        }
    ));
    picture.set_opacity(1.0);
    animation.play();
    animation
}
