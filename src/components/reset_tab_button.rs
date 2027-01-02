use super::buttons::text_button;
use super::confirm_dialog::confirm_destruction;
use crate::i18n::tr;
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;

pub fn reset_tab_button(
    state: &AppState,
    tab: &'static str,
    reset: impl Fn(&AppState) + Clone + 'static,
) -> gtk::Button {
    let button = text_button(tr!("Reset settings in this tab"));
    button.set_halign(gtk::Align::Start);
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            let (state, reset) = (state.clone(), reset.clone());
            confirm_destruction(
                button,
                &tr!("Reset the settings in {tab}?", tab = tab),
                tr!("Every setting on this tab goes back to what Quadra starts with."),
                tr!("Reset"),
                move || reset(&state),
            );
        }
    ));
    button
}
