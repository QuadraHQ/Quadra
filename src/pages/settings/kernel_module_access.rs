use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use crate::i18n::tr;
use adw::prelude::*;

pub fn kernel_module_access_row() -> Option<adw::ActionRow> {
    let command = backend::missing_kernel_module_access()?;

    let button = gtk::Button::builder()
        .label(tr!("Show how"))
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ActionRow::builder()
        .title(tr!("Run Roblox without emulation"))
        .subtitle(tr!("Rosemary's kernel module is loaded, but Quadra runs as a Flatpak and can only use it once you allow it."))
        .build();
    row.add_suffix(&button);

    button.connect_clicked(move |button| {
        show_command_dialog(
            button,
            tr!("Let Quadra use Rosemary's kernel module"),
            tr!("Run this in a terminal to let Quadra and Roblox use your devices, including the kernel module, then restart Quadra:"),
            &command,
        );
    });

    Some(row)
}
