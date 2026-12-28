use super::dialog::{Alert, Response};
use crate::quadra::Message;

pub fn confirm_destruction(
    heading: String,
    body: &str,
    confirm_label: &'static str,
    when_confirmed: Message,
) -> Alert {
    Alert::new(heading, body)
        .with_response(Response::close("Cancel"))
        .with_response(Response::destructive(confirm_label, when_confirmed))
}
