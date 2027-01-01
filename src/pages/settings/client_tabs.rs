use super::advanced::advanced_tab;
use super::game_tabs::{graphics_tab, in_game_tab, input_tab, mods_tab};
use crate::components::client_switch::client_switch;
use crate::components::logo::{roblox_logo, roblox_studio_logo};
use crate::components::tabs::Tab;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use gtk::glib;
use gtk::prelude::*;

const GRAPHICS: &str = "graphics";
const ADVANCED: &str = "advanced";

fn tab_name(client: Client, tab: &str) -> String {
    format!("{}-{tab}", client.page_name())
}

fn client_and_tab(name: &str) -> Option<(Client, &str)> {
    let (client, tab) = name.split_once('-')?;
    Some((Client::with_page_name(client)?, tab))
}

pub fn client_of_tab(name: &str) -> Option<Client> {
    client_and_tab(name).map(|(client, _)| client)
}

pub fn can_be_shown(state: &AppState, name: &str) -> bool {
    client_and_tab(name).is_none_or(|(_, tab)| tab != ADVANCED || state.advanced_settings_visible())
}

pub fn client_tabs(state: &AppState) -> Vec<Tab> {
    let mut tabs: Vec<Tab> = Client::ALL
        .into_iter()
        .flat_map(|client| tabs_of(state, client))
        .collect();
    if let Some(first) = tabs.first_mut() {
        first.put_below(&client_switch(state, "settings-client", logo_and_name));
    }
    tabs
}

fn logo_and_name(client: Client) -> gtk::Widget {
    let face = gtk::Box::builder().spacing(6).build();
    face.append(&match client {
        Client::Player => roblox_logo(),
        Client::Studio => roblox_studio_logo(),
    });
    face.append(&gtk::Label::new(Some(client.short_name())));
    face.upcast()
}

fn tabs_of(state: &AppState, client: Client) -> Vec<Tab> {
    let tab = |name: &str, title: &'static str, icon: &str, content: gtk::ScrolledWindow| {
        let icon = gtk::Image::from_icon_name(icon);
        Tab::new(&tab_name(client, name), title, icon, &content).headed(&tr!(
            "{tab} for {app}",
            tab = title,
            app = client.short_name()
        ))
    };
    let mut tabs = vec![
        tab(
            GRAPHICS,
            tr!("Graphics"),
            "video-display-symbolic",
            graphics_tab(state, client),
        ),
        tab(
            "input",
            tr!("Input"),
            "input-keyboard-symbolic",
            input_tab(state, client),
        ),
    ];
    if client == Client::Player {
        tabs.push(tab(
            "mods",
            tr!("Mods"),
            "application-x-addon-symbolic",
            mods_tab(state),
        ));
        tabs.push(tab(
            "in-game",
            tr!("In-game"),
            "applications-games-symbolic",
            in_game_tab(state),
        ));
    }
    tabs.push(tab(
        ADVANCED,
        tr!("Advanced"),
        "preferences-other-symbolic",
        advanced_tab(state, client),
    ));
    tabs
}

pub fn show_tabs_of_chosen_client(state: &AppState, stack: &adw::ViewStack) {
    state.follow_properties(
        &["settings-client", "advanced-settings-visible"],
        glib::clone!(
            #[weak]
            stack,
            move |state| show_tabs_of(state, &stack, state.settings_client())
        ),
    );
}

fn show_tabs_of(state: &AppState, stack: &adw::ViewStack, client: Client) {
    let pages: Vec<adw::ViewStackPage> = stack
        .pages()
        .iter::<adw::ViewStackPage>()
        .filter_map(Result::ok)
        .collect();
    let belongs_here = |name: &str| {
        can_be_shown(state, name) && client_of_tab(name).is_none_or(|owner| owner == client)
    };
    let (shown, hidden): (Vec<_>, Vec<_>) = pages
        .into_iter()
        .partition(|page| belongs_here(&page.name().unwrap_or_default()));
    for page in &shown {
        page.set_visible(true);
    }
    let current = stack.visible_child_name().unwrap_or_default();
    if !belongs_here(&current)
        && let Some((_, tab)) = client_and_tab(&current)
    {
        let counterpart = tab_name(client, tab);
        let is_shown = shown
            .iter()
            .any(|page| page.name().as_deref() == Some(&counterpart));
        stack.set_visible_child_name(&if is_shown {
            counterpart
        } else {
            tab_name(client, GRAPHICS)
        });
    }
    for page in &hidden {
        page.set_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_knows_which_app_it_belongs_to() {
        for client in Client::ALL {
            let name = tab_name(client, "in-game");
            assert_eq!(client_and_tab(&name), Some((client, "in-game")));
        }
        assert_eq!(client_of_tab("general"), None);
        assert_eq!(client_of_tab("rosemary"), None);
    }

    #[test]
    fn only_the_advanced_tabs_wait_for_advanced_settings() {
        let state = AppState::default();
        assert!(can_be_shown(&state, "general"));
        assert!(can_be_shown(&state, "studio-graphics"));
        assert!(!can_be_shown(&state, "studio-advanced"));
        state.set_advanced_settings_visible(true);
        assert!(can_be_shown(&state, "studio-advanced"));
    }
}
