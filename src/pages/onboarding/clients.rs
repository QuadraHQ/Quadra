use super::explained;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;

#[derive(Clone)]
pub struct ClientsToInstall {
    pub widget: gtk::Box,
    rows: [(Client, adw::SwitchRow); 2],
}

impl ClientsToInstall {
    pub fn new(state: &AppState) -> Self {
        let group = adw::PreferencesGroup::new();
        let rows = Client::ALL.map(|client| (client, client_row(state, client)));
        for (_, row) in &rows {
            group.add(row);
        }
        let widget = explained(
            tr!("What do you want to use?"),
            tr!(
                "Quadra downloads what you choose, and Rosemary, which runs it on Linux. You can add more later from the Play page."
            ),
        );
        widget.append(&group);
        Self { widget, rows }
    }

    pub fn includes(&self, client: Client) -> bool {
        self.rows
            .iter()
            .any(|(listed, row)| *listed == client && row.is_active())
    }

    pub fn missing(&self, state: &AppState) -> Vec<Client> {
        self.rows
            .iter()
            .filter(|(client, row)| row.is_active() && !state.is_installed(*client))
            .map(|(client, _)| *client)
            .collect()
    }

    pub fn connect_changed(&self, handler: impl Fn() + Clone + 'static) {
        for (_, row) in &self.rows {
            let handler = handler.clone();
            row.connect_active_notify(move |_| handler());
        }
    }
}

fn client_row(state: &AppState, client: Client) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(client.name())
        .active(client == Client::Player)
        .build();
    state.follow_properties(
        &["busy", "roblox-installed", "studio-installed"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let is_installed = state.is_installed(client);
                if is_installed {
                    row.set_active(true);
                }
                row.set_sensitive(!is_installed && !state.busy());
                row.set_subtitle(if is_installed {
                    tr!("Installed")
                } else {
                    purpose(client)
                });
            }
        ),
    );
    row
}

fn purpose(client: Client) -> &'static str {
    match client {
        Client::Player => tr!("Play games"),
        Client::Studio => tr!("Make games"),
    }
}
