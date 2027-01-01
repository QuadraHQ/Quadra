use crate::backend::{animations, fonts};
use crate::components::bound_rows::{
    Steps, explain, segments_row, show_when, slider_row, switch_row,
};
use crate::components::buttons::{TRASH_ICON, icon_button};
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::file_row::{Pick, file_row};
use crate::i18n::{tr, tr_noop};
use crate::state::{
    AppState, BarPlace, Corners, Depth, PlayBackdrop, Spacing, TEXT_SIZE_STEP, TEXT_SIZES,
};
use crate::utils::choose_file;
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

const DEFAULT_FONT_LABEL: &str = tr_noop!("Theme's own");

pub fn shape_group(state: &AppState) -> adw::PreferencesGroup {
    let depth_row = segments_row::<Depth>(state, "depth", tr!("Depth"));
    depth_row.set_subtitle(tr!("Soft raises buttons and sinks fields a little"));
    let text_size_row = slider_row(
        state,
        "text-size",
        tr!("Text size"),
        Steps {
            range: TEXT_SIZES,
            step: TEXT_SIZE_STEP,
            unit: "%",
        },
    );
    text_size_row.set_subtitle(tr!("Makes Quadra's text larger or smaller"));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Shape"))
        .css_classes(["filled"])
        .build();
    group.add(&segments_row::<Corners>(state, "corners", tr!("Corners")));
    group.add(&segments_row::<Spacing>(state, "spacing", tr!("Spacing")));
    group.add(&depth_row);
    group.add(&font_row(state));
    group.add(&text_size_row);
    group
}

pub fn window_group(state: &AppState) -> adw::PreferencesGroup {
    let row = segments_row::<BarPlace>(state, "bar-place", tr!("Places"));
    row.set_subtitle(tr!("Narrow windows always have it at the bottom"));
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Window"))
        .build();
    group.add(&row);
    group
}

pub fn play_page_group(state: &AppState) -> adw::PreferencesGroup {
    let art_row = switch_row(state, "get-game-art", tr!("Get game art from Roblox"));
    art_row.set_subtitle(tr!("Only for games you've played, without signing in"));
    let blur_row = switch_row(state, "blur-game-art", tr!("Blur game art"));
    blur_row.set_subtitle(tr!("Only behind the Play page, covers stay sharp"));
    show_when(
        &blur_row,
        state,
        "play-backdrop",
        |backdrop: PlayBackdrop| backdrop == PlayBackdrop::GameArt,
    );
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Play page"))
        .description(tr!("What greets you."))
        .build();
    group.add(&segments_row::<PlayBackdrop>(
        state,
        "play-backdrop",
        tr!("Backdrop"),
    ));
    group.add(&blur_row);
    group.add(&switch_row(state, "show-recent-games", tr!("Recent games")));
    group.add(&art_row);
    group
}

pub fn animation_group(state: &AppState) -> adw::PreferencesGroup {
    let animated_row = switch_row(state, "animated-backgrounds", tr!("Animated backgrounds"));
    explain(
        &animated_row,
        tr!("Off saves power"),
        tr!("Plays the animation behind the window. Restart Quadra after turning it on"),
    );
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Background"))
        .css_classes(["filled"])
        .build();
    group.add(&animation_row(state));
    group.add(&animated_row);
    group
}

pub fn picture_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Picture"))
        .build();
    group.add(&file_row(
        state,
        "background-picture",
        tr!("Background picture"),
        &[Pick::File(&["png", "jpg", "jpeg"])],
    ));
    group
}

fn animation_row(state: &AppState) -> adw::ComboRow {
    let names: Vec<&str> = std::iter::once("")
        .chain(animations::bundled_names())
        .collect();
    let labels: Vec<String> = names.iter().map(|name| animation_label(name)).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let row = adw::ComboRow::builder()
        .title(tr!("Background animation"))
        .subtitle(tr!("Pick any animation for any theme"))
        .model(&gtk::StringList::new(&labels))
        .build();
    fit_to_widest_choice(&row);
    let position_of = {
        let names = names.clone();
        move |chosen: &str| names.iter().position(|name| *name == chosen)
    };
    state
        .bind_property("background-animation", &row, "selected")
        .transform_to(move |_, chosen: String| {
            Some(position_of(&chosen).map_or(gtk::INVALID_LIST_POSITION, |at| at as u32))
        })
        .transform_from(move |_, position: u32| {
            names.get(position as usize).map(|name| (*name).to_owned())
        })
        .bidirectional()
        .sync_create()
        .build();
    row
}

fn animation_label(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => tr!("Theme's own").to_owned(),
    }
}

fn font_row(state: &AppState) -> adw::ComboRow {
    let model = gtk::StringList::new(&[crate::i18n::translate(DEFAULT_FONT_LABEL)]);
    let row = adw::ComboRow::builder()
        .title(tr!("Font"))
        .subtitle(tr!("The font Quadra's own text uses"))
        .model(&model)
        .build();
    fit_to_widest_choice(&row);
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
                let back = families
                    .iter()
                    .position(|family| *family == state.ui_font())
                    .map_or(0, |position| position as u32 + 1);
                updating.set(true);
                row.set_selected(back);
                updating.set(false);
                choose_file(
                    row,
                    &["ttf", "otf"],
                    glib::clone!(
                        #[strong]
                        state,
                        move |file| {
                            if let Err(error) = fonts::import(&state, file) {
                                state.report_error(&tr!(
                                    "Couldn't import {path}: {error}",
                                    path = file.display(),
                                    error = format!("{error:#}")
                                ));
                            }
                        }
                    ),
                );
            }
        }
    ));

    let remove = icon_button(TRASH_ICON, tr!("Remove this font"));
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
