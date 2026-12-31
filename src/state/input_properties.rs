use super::Client;

pub struct InputProperties {
    pub title_bar: &'static str,
    pub show_menu_bar: &'static str,
    pub command_key: &'static str,
    pub ctrl_for_edit_shortcuts: &'static str,
    pub plain_ctrl_click: &'static str,
    pub web_compositing: &'static str,
}

impl InputProperties {
    pub fn of(client: Client) -> Self {
        match client {
            Client::Player => Self {
                title_bar: "title-bar",
                show_menu_bar: "show-menu-bar",
                command_key: "command-key",
                ctrl_for_edit_shortcuts: "ctrl-for-edit-shortcuts",
                plain_ctrl_click: "plain-ctrl-click",
                web_compositing: "web-compositing",
            },
            Client::Studio => Self {
                title_bar: "studio-title-bar",
                show_menu_bar: "studio-show-menu-bar",
                command_key: "studio-command-key",
                ctrl_for_edit_shortcuts: "studio-ctrl-for-edit-shortcuts",
                plain_ctrl_click: "studio-plain-ctrl-click",
                web_compositing: "studio-web-compositing",
            },
        }
    }
}
