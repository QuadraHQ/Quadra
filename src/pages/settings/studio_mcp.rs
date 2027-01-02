use crate::backend;
use crate::components::boxes::boxes_page;
use crate::components::command_dialog::show_code_dialog;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

pub fn studio_mcp_tab(state: &AppState) -> gtk::ScrolledWindow {
    let group = adw::PreferencesGroup::new();
    group.add(&studio_mcp_row(state));
    boxes_page(&[group])
}

fn studio_mcp_row(state: &AppState) -> adw::ActionRow {
    let button = gtk::Button::builder()
        .label(tr!("Show how"))
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ActionRow::builder()
        .title(tr!("MCP server"))
        .subtitle(tr!(
            "Lets AI tools such as Claude Code and Cursor work in your open Studio."
        ))
        .build();
    row.add_suffix(&button);

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| match backend::studio_mcp_configuration() {
            Ok(configuration) => show_code_dialog(
                button,
                tr!("Connect an AI tool to Studio"),
                tr!(
                    "In Studio, open Assistant, choose Manage MCP Servers from its … menu and turn on Enable Studio as MCP server. Then add this to your AI tool's MCP configuration and restart it:"
                ),
                &configuration,
                tr!("Copy"),
            ),
            Err(error) => state.report_error(&format!("{error:#}")),
        }
    ));

    row
}
