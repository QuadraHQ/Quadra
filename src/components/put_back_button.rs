use super::buttons::quiet_button;
use super::confirm_dialog::confirm_destruction;
use crate::i18n::tr;
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;

pub fn put_back_button(
    state: &AppState,
    tab: &'static str,
    put_back: impl Fn(&AppState) + Clone + 'static,
) -> gtk::Button {
    let button = quiet_button(tr!("Put this tab back to usual"));
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            let (state, put_back) = (state.clone(), put_back.clone());
            confirm_destruction(
                button,
                &tr!("Put {tab} back to usual?", tab = tab),
                tr!("Every setting on this tab goes back to what Quadra starts with."),
                tr!("Put back"),
                move || put_back(&state),
            );
        }
    ));
    button
}
