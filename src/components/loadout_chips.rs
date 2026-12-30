use super::buttons::{SMALL_ICON_SIZE, symbol_and_label};
use crate::backend::loadouts;
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;

pub const PROPERTIES_THAT_DECIDE_LOADOUT: [&str; 34] = [
    "loadout",
    "loadouts",
    "game-loadouts",
    "server-history",
    "shown-place-id",
    "environment-variables",
    "player-session",
    "roblox-version",
    "smooth-edges",
    "corner-shadows",
    "lamp-shadows",
    "sun-shadows",
    "shine",
    "lamp-glow",
    "render-scale",
    "upscaler",
    "smooth-motion",
    "renderer",
    "presentation-mode",
    "display-sync",
    "fast-color-blending",
    "opengl-swap-interval",
    "refresh-rate",
    "mangohud",
    "late-warp",
    "late-warp-ahead",
    "reflex",
    "reflex-fps",
    "tick-fps",
    "mouse-smooth",
    "tick-on-input",
    "tick-on-server",
    "background-fps",
    "running",
];

pub fn show_loadout_chips(
    chips: &gtk::Box,
    state: &AppState,
    chosen: Option<&str>,
    is_pinned: bool,
    choose: Option<fn(&AppState, &str)>,
) {
    while let Some(chip) = chips.first_child() {
        chips.remove(&chip);
    }
    for loadout in loadouts::all(state) {
        let name = loadout.name;
        let is_chosen = chosen == Some(name.as_str());
        let icon = if is_chosen && is_pinned {
            "quadra-push-pin-symbolic"
        } else {
            icon_of(&name)
        };
        let chip = gtk::ToggleButton::builder()
            .child(&symbol_and_label(
                icon,
                SMALL_ICON_SIZE,
                loadouts::shown_name(&name),
            ))
            .active(is_chosen)
            .sensitive(choose.is_some())
            .css_classes(["tab"])
            .valign(gtk::Align::Center)
            .build();
        chip.set_tooltip_text(loadouts::what_it_does(&name));
        if let Some(choose) = choose {
            chip.connect_clicked(glib::clone!(
                #[strong]
                state,
                move |chip| {
                    chip.set_active(true);
                    choose(&state, &name);
                }
            ));
        }
        chips.append(&chip);
    }
}

fn icon_of(loadout: &str) -> &'static str {
    match loadout {
        "Competitive" => "quadra-crosshair-symbolic",
        "Balanced" => "quadra-scales-symbolic",
        "Pretty" => "quadra-paint-brush-symbolic",
        _ => "quadra-user-symbolic",
    }
}
