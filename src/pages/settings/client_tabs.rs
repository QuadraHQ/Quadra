use super::advanced::advanced_tab;
use super::game_tabs::{graphics_tab, in_game_tab, input_tab, mods_tab};
use crate::components::client_switch::client_switch;
use crate::components::tabs::Tab;
use crate::i18n::tr;
use crate::state::{AppState, Client, Runtime};
use gtk::glib;
use gtk::prelude::*;

const GRAPHICS: &str = "graphics";
const ADVANCED: &str = "advanced";
const INPUT: &str = "input";
const MODS: &str = "mods";
const ONLY_WITH_ROSEMARY: [&str; 2] = [INPUT, MODS];
const PROPERTIES_THAT_DECIDE_TABS: [&str; 3] =
    ["settings-client", "advanced-settings-visible", "runtime"];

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
    let Some((client, tab)) = client_and_tab(name) else {
        return true;
    };
    match tab {
        ADVANCED => state.advanced_settings_visible(),
        tab if ONLY_WITH_ROSEMARY.contains(&tab) => state.runtime_of(client) == Runtime::Rosemary,
        _ => true,
    }
}

pub fn client_tabs(state: &AppState) -> Vec<Tab> {
    let mut tabs: Vec<Tab> = Client::ALL
        .into_iter()
        .flat_map(|client| tabs_of(state, client))
        .collect();
    if let Some(first) = tabs.first_mut() {
        first.put_below(&client_switch(state, "settings-client"));
    }
    tabs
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
            INPUT,
            tr!("Input"),
            "input-keyboard-symbolic",
            input_tab(state, client),
        ),
    ];
    if client == Client::Player {
        tabs.push(tab(
            MODS,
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
        &PROPERTIES_THAT_DECIDE_TABS,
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

    #[test]
    fn tetra_hides_only_the_roblox_tabs_it_cannot_use() {
        let state = AppState::default();
        state.set_runtime(Runtime::Tetra);

        for hidden in ["roblox-input", "roblox-mods"] {
            assert!(client_of_tab(hidden).is_some(), "{hidden}");
            assert!(!can_be_shown(&state, hidden), "{hidden}");
        }
        for shown in ["roblox-graphics", "roblox-in-game", "studio-input"] {
            assert!(can_be_shown(&state, shown), "{shown}");
        }
    }
}
