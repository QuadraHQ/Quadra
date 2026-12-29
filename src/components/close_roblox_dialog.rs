use crate::i18n::tr;
use adw::prelude::*;

const KEEP_PLAYING_RESPONSE: &str = "keep-playing";
const CLOSE_RESPONSE: &str = "close";

pub fn confirm_closing_roblox(parent: &impl IsA<gtk::Widget>, on_confirmed: impl Fn() + 'static) {
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("Close Roblox too?"))
        .body(tr!(
            "Roblox is still running. Quitting Quadra closes Roblox as well."
        ))
        .build();
    dialog.add_response(KEEP_PLAYING_RESPONSE, tr!("Keep playing"));
    dialog.add_response(CLOSE_RESPONSE, tr!("Close Roblox"));
    dialog.set_response_appearance(CLOSE_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(KEEP_PLAYING_RESPONSE);
    dialog.connect_response(Some(CLOSE_RESPONSE), move |_, _| on_confirmed());
    dialog.present(Some(parent));
}
