use super::look::{Look, PROPERTIES_THAT_DECIDE_LOOK};
use super::stylesheet::stylesheet;
use crate::state::AppState;
use gtk::gdk;

pub fn follow_look(display: &gdk::Display, state: &AppState) {
    let provider = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER,
    );
    let apply = move |state: &AppState| {
        let look = Look::of(state);
        adw::StyleManager::default().set_color_scheme(if look.dark {
            adw::ColorScheme::ForceDark
        } else {
            adw::ColorScheme::ForceLight
        });
        provider.load_from_string(&stylesheet(state, &look));
    };
    apply(state);
    state.connect_properties_settled(&PROPERTIES_THAT_DECIDE_LOOK, apply);
}
