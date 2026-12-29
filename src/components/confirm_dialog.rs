use crate::i18n::tr;
use adw::prelude::*;

const CANCEL_RESPONSE: &str = "cancel";
const CONFIRM_RESPONSE: &str = "confirm";

pub fn confirm_destruction(
    parent: &impl IsA<gtk::Widget>,
    heading: &str,
    body: &str,
    confirm_label: &str,
    on_confirmed: impl Fn() + 'static,
) {
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .build();
    dialog.add_response(CANCEL_RESPONSE, tr!("Cancel"));
    dialog.add_response(CONFIRM_RESPONSE, confirm_label);
    dialog.set_response_appearance(CONFIRM_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(CANCEL_RESPONSE);
    dialog.connect_response(Some(CONFIRM_RESPONSE), move |_, _| on_confirmed());
    dialog.present(Some(parent));
}
