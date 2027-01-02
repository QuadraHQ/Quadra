use super::background::run_quietly;
use super::game_activity::{self, GameEvent};
use super::req_agent::api_agent;
use super::server_history;
use crate::i18n::tr;
use crate::state::AppState;
use anyhow::Context;
use gtk::gio;
use gtk::gio::prelude::*;
use serde_json::Value;
use std::cell::RefCell;
use std::net::Ipv4Addr;

const GEOLOCATION_URL: &str = "https://ipinfo.io";
const NOTIFICATION_ID: &str = "server-location";
const MAX_PART_LENGTH: usize = 64;

thread_local! {
    static CURRENT_JOB_ID: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn initialize(state: &AppState) {
    state.connect_log_appended(|state, _, output| {
        for event in game_activity::events_in(output) {
            match event {
                GameEvent::Joining { job_id, .. } => {
                    CURRENT_JOB_ID.replace(Some(job_id));
                }
                GameEvent::Connected { server_ip } if state.notify_server_location() => {
                    look_up(state, &server_ip);
                }
                GameEvent::Connected { .. }
                | GameEvent::JoinReported { .. }
                | GameEvent::Entering
                | GameEvent::Disconnected
                | GameEvent::ReturnedToApp
                | GameEvent::PresenceUpdated(_) => {}
            }
        }
    });
}

fn look_up(state: &AppState, server_ip: &str) {
    let Some(address) = server_ip.parse().ok().filter(is_public) else {
        return;
    };
    let job_id = CURRENT_JOB_ID.with_borrow(Clone::clone);

    let state = state.clone();
    run_quietly(
        move || fetch_location(address),
        move |location| match location {
            Ok(location) => {
                notify(&location);
                if let Some(job_id) = job_id {
                    server_history::remember_location(&state, &job_id, &location);
                }
            }
            Err(error) => eprintln!("Couldn't find where the server is: {error:#}"),
        },
    );
}

fn fetch_location(address: Ipv4Addr) -> anyhow::Result<String> {
    let response: Value = api_agent()
        .get(format!("{GEOLOCATION_URL}/{address}/json"))
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .context(tr!("The location lookup failed"))?;

    location_in(&response).with_context(|| {
        tr!(
            "ipinfo.io doesn't know where {address} is",
            address = address
        )
    })
}

/// "City, Region, Country" from an ipinfo.io answer, with whichever of the
/// three it has. A city that shares its region's name is written once.
fn location_in(response: &Value) -> Option<String> {
    let mut parts: Vec<String> = ["city", "region", "country"]
        .iter()
        .filter_map(|part| response[*part].as_str())
        .filter(|part| !part.is_empty())
        .map(|part| part.chars().take(MAX_PART_LENGTH).collect())
        .collect();
    parts.dedup();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn notify(location: &str) {
    let Some(application) = gio::Application::default() else {
        return;
    };
    let notification = gio::Notification::new(tr!("Server joined"));
    notification.set_body(Some(&tr!(
        "Your server is located in {location}",
        location = location
    )));
    notification.set_icon(&gio::ThemedIcon::new(crate::APP_ID));
    application.send_notification(Some(NOTIFICATION_ID), &notification);
}

fn is_public(address: &Ipv4Addr) -> bool {
    let is_shared = address.octets()[0] == 100 && (64..128).contains(&address.octets()[1]);
    !(address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_unspecified()
        || address.is_broadcast()
        || address.is_multicast()
        || address.is_documentation()
        || is_shared)
}

#[cfg(test)]
mod tests {
    use super::{is_public, location_in};
    use serde_json::json;

    #[test]
    fn a_location_is_read_from_an_ipinfo_answer() {
        let location = |response| location_in(&response);
        assert_eq!(
            location(json!({"city": "Chicago", "region": "Illinois", "country": "US"})).as_deref(),
            Some("Chicago, Illinois, US")
        );
        assert_eq!(
            location(json!({"city": "Singapore", "region": "Singapore", "country": "SG"}))
                .as_deref(),
            Some("Singapore, SG")
        );
        assert_eq!(
            location(json!({"city": "", "country": "DE"})).as_deref(),
            Some("DE")
        );
        assert_eq!(location(json!({"error": "rate limited"})), None);
    }

    #[test]
    fn only_public_addresses_are_looked_up() {
        assert!(is_public(&"128.116.48.33".parse().unwrap()));
        assert!(!is_public(&"10.17.3.215".parse().unwrap()));
        assert!(!is_public(&"192.168.1.5".parse().unwrap()));
        assert!(!is_public(&"100.64.0.1".parse().unwrap()));
        assert!(!is_public(&"127.0.0.1".parse().unwrap()));
    }
}
