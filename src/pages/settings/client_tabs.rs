use super::advanced::{advanced_tab, tetra_advanced_tab};
use super::game_tabs::{
    graphics_tab, in_game_tab, input_tab, mods_tab, tetra_graphics_tab, tetra_in_game_tab,
};
use super::studio_mcp::studio_mcp_tab;
use super::tetra::tetra_tab;
use crate::components::client_switch::client_switch;
use crate::components::runtime_switch::settings_runtime_switch;
use crate::components::tabs::Tab;
use crate::i18n::tr;
use crate::state::{AppState, Client, Runtime};
use gtk::glib;
use gtk::prelude::*;

const SWITCH_GAP: i32 = 6;
const GRAPHICS: &str = "graphics";
const IN_GAME: &str = "in-game";
const ADVANCED: &str = "advanced";
const PROPERTIES_THAT_DECIDE_TABS: [&str; 3] = [
    "settings-client",
    "settings-runtime",
    "advanced-settings-visible",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Rosemary(Client),
    Tetra,
}

impl Section {
    const ALL: [Self; 3] = [
        Self::Rosemary(Client::Player),
        Self::Tetra,
        Self::Rosemary(Client::Studio),
    ];

    fn chosen(state: &AppState) -> Self {
        match (state.settings_client(), state.settings_runtime()) {
            (Client::Player, Runtime::Tetra) => Self::Tetra,
            (client, _) => Self::Rosemary(client),
        }
    }

    fn choose(self, state: &AppState) {
        match self {
            Self::Rosemary(client) => {
                state.set_settings_client(client);
                if client == Client::Player {
                    state.set_settings_runtime(Runtime::Rosemary);
                }
            }
            Self::Tetra => {
                state.set_settings_client(Client::Player);
                state.set_settings_runtime(Runtime::Tetra);
            }
        }
    }

    fn page_name(self) -> &'static str {
        match self {
            Self::Rosemary(client) => client.page_name(),
            Self::Tetra => "tetra",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Rosemary(client) => client.short_name(),
            Self::Tetra => "Tetra",
        }
    }

    fn tab_name(self, tab: &str) -> String {
        format!("{}-{tab}", self.page_name())
    }

    fn of_tab(name: &str) -> Option<(Self, &str)> {
        let (page_name, tab) = name.split_once('-')?;
        let section = Self::ALL
            .into_iter()
            .find(|section| section.page_name() == page_name)?;
        Some((section, tab))
    }

    fn tabs(self, state: &AppState) -> Vec<Tab> {
        match self {
            Self::Rosemary(client) => self.rosemary_tabs(state, client),
            Self::Tetra => self.tetra_tabs(state),
        }
    }

    fn rosemary_tabs(self, state: &AppState, client: Client) -> Vec<Tab> {
        let mut tabs = vec![
            self.graphics(&graphics_tab(state, client)),
            self.tab(
                "input",
                tr!("Input"),
                "input-keyboard-symbolic",
                &input_tab(state, client),
            ),
        ];
        if client == Client::Player {
            tabs.push(self.tab(
                "mods",
                tr!("Mods"),
                "application-x-addon-symbolic",
                &mods_tab(state),
            ));
            tabs.push(self.in_game(&in_game_tab(state)));
        }
        if client == Client::Studio {
            tabs.push(self.tab(
                "mcp",
                tr!("MCP server"),
                "network-server-symbolic",
                &studio_mcp_tab(state),
            ));
        }
        tabs.push(self.advanced(&advanced_tab(state, client)));
        tabs
    }

    fn tetra_tabs(self, state: &AppState) -> Vec<Tab> {
        vec![
            Tab::new(
                &self.tab_name("tetra"),
                "Tetra",
                gtk::Image::from_icon_name("phone-symbolic"),
                &tetra_tab(state),
            ),
            self.graphics(&tetra_graphics_tab(state)),
            self.in_game(&tetra_in_game_tab(state)),
            self.advanced(&tetra_advanced_tab(state)),
        ]
    }

    fn graphics(self, content: &gtk::ScrolledWindow) -> Tab {
        self.tab(GRAPHICS, tr!("Graphics"), "video-display-symbolic", content)
    }

    fn in_game(self, content: &gtk::ScrolledWindow) -> Tab {
        self.tab(
            IN_GAME,
            tr!("In-game"),
            "applications-games-symbolic",
            content,
        )
    }

    fn advanced(self, content: &gtk::ScrolledWindow) -> Tab {
        self.tab(
            ADVANCED,
            tr!("Advanced"),
            "preferences-other-symbolic",
            content,
        )
    }

    fn tab(
        self,
        name: &str,
        title: &'static str,
        icon: &str,
        content: &gtk::ScrolledWindow,
    ) -> Tab {
        let icon = gtk::Image::from_icon_name(icon);
        Tab::new(&self.tab_name(name), title, icon, content).headed(&tr!(
            "{tab} for {app}",
            tab = title,
            app = self.title()
        ))
    }
}

pub fn choose_section_of_tab(state: &AppState, name: &str) {
    if let Some((section, _)) = Section::of_tab(name) {
        section.choose(state);
    }
}

pub fn can_be_shown(state: &AppState, name: &str) -> bool {
    Section::of_tab(name).is_none_or(|(_, tab)| tab != ADVANCED)
        || state.advanced_settings_visible()
}

pub fn client_tabs(state: &AppState) -> Vec<Tab> {
    let mut tabs: Vec<Tab> = Section::ALL
        .into_iter()
        .flat_map(|section| section.tabs(state))
        .collect();
    if let Some(first) = tabs.first_mut() {
        first.put_below(&section_switches(state));
    }
    tabs
}

fn section_switches(state: &AppState) -> adw::WrapBox {
    let switches = adw::WrapBox::builder()
        .child_spacing(SWITCH_GAP)
        .line_spacing(SWITCH_GAP)
        .build();
    let same_width = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
    for switch in [
        client_switch(state, "settings-client"),
        settings_runtime_switch(state),
    ] {
        same_width.add_widget(&switch);
        switches.append(&switch);
    }
    switches
}

pub fn show_tabs_of_chosen_section(state: &AppState, stack: &adw::ViewStack) {
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_TABS,
        glib::clone!(
            #[weak]
            stack,
            move |state| show_tabs_of(state, &stack, Section::chosen(state))
        ),
    );
}

fn show_tabs_of(state: &AppState, stack: &adw::ViewStack, section: Section) {
    let pages: Vec<adw::ViewStackPage> = stack
        .pages()
        .iter::<adw::ViewStackPage>()
        .filter_map(Result::ok)
        .collect();
    let belongs_here = |name: &str| {
        can_be_shown(state, name) && Section::of_tab(name).is_none_or(|(owner, _)| owner == section)
    };
    let (shown, hidden): (Vec<_>, Vec<_>) = pages
        .into_iter()
        .partition(|page| belongs_here(&page.name().unwrap_or_default()));
    for page in &shown {
        page.set_visible(true);
    }
    let current = stack.visible_child_name().unwrap_or_default();
    if !belongs_here(&current)
        && let Some((_, tab)) = Section::of_tab(&current)
    {
        let counterpart = section.tab_name(tab);
        let is_shown = shown
            .iter()
            .any(|page| page.name().as_deref() == Some(&counterpart));
        stack.set_visible_child_name(&if is_shown {
            counterpart
        } else {
            section.tab_name(GRAPHICS)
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
    fn a_tab_knows_which_section_it_belongs_to() {
        for section in Section::ALL {
            let name = section.tab_name(IN_GAME);
            assert_eq!(Section::of_tab(&name), Some((section, IN_GAME)));
        }
        assert_eq!(Section::of_tab("general"), None);
        assert_eq!(Section::of_tab("rosemary"), None);
    }

    #[test]
    fn only_the_advanced_tabs_wait_for_advanced_settings() {
        let state = AppState::default();
        assert!(can_be_shown(&state, "general"));
        assert!(can_be_shown(&state, "studio-graphics"));
        for advanced in ["roblox-advanced", "tetra-advanced", "studio-advanced"] {
            state.set_advanced_settings_visible(false);
            assert!(!can_be_shown(&state, advanced), "{advanced}");
            state.set_advanced_settings_visible(true);
            assert!(can_be_shown(&state, advanced), "{advanced}");
        }
    }

    #[test]
    fn looking_at_a_section_leaves_the_roblox_that_is_played_alone() {
        let state = AppState::default();
        for section in Section::ALL {
            section.choose(&state);
            assert_eq!(Section::chosen(&state), section);
            assert_eq!(state.runtime(), Runtime::Rosemary);
            assert_eq!(state.selected_client(), Client::Player);
        }
    }
}
