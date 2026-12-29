use super::bound_rows::{number_row, switch_row};
use super::theme_gallery::theme_gallery;
use crate::backend::{fonts, themes};
use crate::components::file_row::{Pick, file_row};
use crate::i18n::{tr, tr_noop};
use crate::state::{AppState, TEXT_SIZE_STEP, TEXT_SIZES, Theme};
use adw::prelude::*;
use gtk::{gio, glib};
use std::cell::Cell;
use std::rc::Rc;

const DEFAULT_FONT_LABEL: &str = tr_noop!("Default");

pub fn appearance_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Appearance"))
        .description(tr!("How Quadra itself looks"))
        .build();

    let gallery_row = adw::PreferencesRow::builder()
        .title(tr!("Theme"))
        .activatable(false)
        .focusable(false)
        .child(&theme_gallery(state))
        .build();
    group.add(&gallery_row);

    let text_size = number_row(
        state,
        "text-size",
        tr!("Text size (%)"),
        TEXT_SIZES,
        TEXT_SIZE_STEP,
    );
    text_size.set_subtitle(tr!("Scales the text in Quadra's own windows"));
    group.add(&text_size);

    let animated = switch_row(state, "animated-backgrounds", tr!("Animated backgrounds"));
    animated.set_subtitle(tr!("Plays the theme's animation behind the window. Off saves power; restart Quadra after turning it on"));
    group.add(&animated);
    group.add(&import_theme_row(state));
    group.add(&remove_theme_row(state));
    group.add(&font_row(state));

    let picture = file_row(
        state,
        "background-picture",
        tr!("Background picture"),
        &[Pick::File(&["png", "jpg", "jpeg"])],
    );
    group.add(&picture);
    group
}

fn import_theme_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr!("Import a theme"))
        .subtitle(tr!("A CSS file that sets --window, --accent and friends"))
        .activatable(true)
        .build();
    row.add_suffix(&gtk::Image::from_icon_name("document-open-symbolic"));
    row.connect_activated(glib::clone!(
        #[weak]
        state,
        move |row| {
            choose_file(row, &["css"], &state, |state, file| {
                // Importing selects the new theme, so show it.
                themes::import(state, file)?;
                state.set_theme(Theme::Imported);
                Ok(())
            })
        }
    ));
    row
}

fn remove_theme_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr!("Remove this theme"))
        .subtitle(tr!("Deletes the imported file from Quadra's themes folder"))
        .activatable(true)
        .build();
    row.add_suffix(&gtk::Image::from_icon_name("user-trash-symbolic"));
    row.connect_activated(glib::clone!(
        #[weak]
        state,
        move |_| {
            let name = state.imported_theme();
            if name.is_empty() {
                return;
            }
            if let Err(error) = themes::remove(&state, &name) {
                state.report_error(&tr!(
                    "Couldn't remove the theme: {error}",
                    error = format!("{:#}", error)
                ));
            }
        }
    ));
    // Only themes the user imported can be removed, not the ones that ship.
    state.follow_properties(
        &["theme", "imported-theme", "imported-themes"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let name = state.imported_theme();
                row.set_visible(
                    state.theme() == Theme::Imported && state.imported_themes().contains(&name),
                );
            }
        ),
    );
    row
}

fn font_row(state: &AppState) -> adw::ComboRow {
    let model = gtk::StringList::new(&[crate::i18n::translate(DEFAULT_FONT_LABEL)]);
    let row = adw::ComboRow::builder()
        .title(tr!("Interface font"))
        .subtitle(tr!("Choose an imported .ttf or .otf, or import another"))
        .model(&model)
        .build();
    let updating = Rc::new(Cell::new(false));

    let show = glib::clone!(
        #[weak]
        row,
        #[weak]
        model,
        #[strong]
        updating,
        move |state: &AppState| {
            let families = state.imported_fonts();
            let mut labels = vec![crate::i18n::translate(DEFAULT_FONT_LABEL)];
            labels.extend(families.iter().map(String::as_str));
            labels.push(tr!("Import a font…"));
            let current = state.ui_font();
            let position = families
                .iter()
                .position(|family| *family == current)
                .map_or(0, |position| position as u32 + 1);
            updating.set(true);
            model.splice(0, model.n_items(), &labels);
            row.set_selected(position);
            updating.set(false);
        }
    );
    state.follow_properties(&["imported-fonts", "ui-font"], show);

    row.connect_selected_notify(glib::clone!(
        #[weak]
        state,
        #[strong]
        updating,
        move |row| {
            if updating.get() {
                return;
            }
            let families = state.imported_fonts();
            let selected = row.selected() as usize;
            if selected == 0 {
                state.set_ui_font("");
            } else if let Some(family) = families.get(selected - 1) {
                state.set_ui_font(family.clone());
            } else if selected == families.len() + 1 {
                // The last entry is the import action; put the selection back.
                let back = families
                    .iter()
                    .position(|family| *family == state.ui_font())
                    .map_or(0, |position| position as u32 + 1);
                updating.set(true);
                row.set_selected(back);
                updating.set(false);
                choose_file(row, &["ttf", "otf"], &state, |state, file| {
                    fonts::import(state, file)
                });
            }
        }
    ));

    let remove = gtk::Button::builder()
        .icon_name("user-trash-symbolic")
        .tooltip_text(tr!("Remove this font"))
        .css_classes(["flat"])
        .valign(gtk::Align::Center)
        .build();
    remove.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            let family = state.ui_font();
            if let Err(error) = fonts::remove(&state, &family) {
                state.report_error(&tr!(
                    "Couldn't remove the font: {error}",
                    error = format!("{:#}", error)
                ));
            }
        }
    ));
    state
        .bind_property("ui-font", &remove, "visible")
        .transform_to(|_, family: String| Some(!family.is_empty()))
        .sync_create()
        .build();
    row.add_suffix(&remove);
    row
}

fn choose_file(
    widget: &impl IsA<gtk::Widget>,
    extensions: &'static [&'static str],
    state: &AppState,
    import: impl Fn(&AppState, &std::path::Path) -> anyhow::Result<()> + 'static,
) {
    let filter = gtk::FileFilter::new();
    for extension in extensions {
        filter.add_suffix(extension);
    }
    let dialog = gtk::FileDialog::builder()
        .modal(true)
        .default_filter(&filter)
        .build();
    let window = widget.root().and_downcast::<gtk::Window>();
    let state = state.clone();
    dialog.open(
        window.as_ref(),
        gio::Cancellable::NONE,
        move |chosen: Result<gio::File, glib::Error>| {
            let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                return;
            };
            if let Err(error) = import(&state, &path) {
                state.report_error(&tr!(
                    "Couldn't import {path}: {error}",
                    path = path.display(),
                    error = format!("{:#}", error)
                ));
            }
        },
    );
}
