use crate::backend::themes::{self, Theme};
use crate::components::buttons::text_button;
use crate::components::color_choice;
use crate::components::color_picker::use_color;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::palette::uses_high_contrast;
use crate::components::preview_cards::{
    NARROWEST_CARD, PreviewCard, card_gallery, gallery_row, mark_chosen, show_cards,
};
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::choose_file;
use adw::prelude::*;
use gtk::{cairo, glib};
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

const PREVIEW_HEIGHT: i32 = 54;
const PANEL_SHARE: f64 = 0.2;
const ACCENT_MARK: f64 = 5.0;

pub fn themes_group(state: &AppState) -> adw::PreferencesGroup {
    let import = text_button(tr!("Import CSS theme"));
    import.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| choose_file(
            button,
            &["css"],
            glib::clone!(
                #[strong]
                state,
                move |file| {
                    if let Some(name) = crate::backend::import_theme(&state, file) {
                        color_choice::choose_theme(&state, &name);
                    }
                }
            )
        )
    ));
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Themes"))
        .header_suffix(&import)
        .build();
    group.add(&adaptive_row(state));
    group.add(&theme_gallery_row(state));
    group.add(&own_theme_row(state));
    group
}

pub fn adaptive_row(state: &AppState) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(tr!("Adaptive"))
        .use_markup(false)
        .build();
    state.follow_properties(
        &["adaptive", "theme"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                row.set_active(state.adaptive());
                row.set_subtitle(&if uses_high_contrast(state) {
                    tr!("High Contrast always keeps its own colours").to_owned()
                } else {
                    tr!(
                        "Takes its colours from the game you pick, and from {theme} when there are none",
                        theme = state.theme()
                    )
                });
            }
        ),
    );
    row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if row.is_active() != state.adaptive() {
                color_choice::use_game_colors(&state, row.is_active());
            }
        }
    ));
    row
}

pub fn theme_gallery_row(state: &AppState) -> adw::PreferencesRow {
    gallery_row(tr!("Theme gallery"), &gallery(state))
}

fn gallery(state: &AppState) -> gtk::FlowBox {
    let gallery = card_gallery();
    let cards: Rc<RefCell<Vec<PreviewCard>>> = Rc::default();
    state.follow_properties(
        &["imported-themes"],
        glib::clone!(
            #[weak]
            gallery,
            #[strong]
            cards,
            move |state| {
                let shown = themes::gallery()
                    .iter()
                    .cloned()
                    .map(|theme| theme_card(state, theme))
                    .collect::<Vec<_>>();
                show_cards(&gallery, &shown);
                mark_chosen(&shown, &state.theme());
                cards.replace(shown);
            }
        ),
    );
    state.connect_properties_notify(&["theme"], move |state| {
        mark_chosen(&cards.borrow(), &state.theme());
    });
    gallery
}

fn theme_card(state: &AppState, theme: Theme) -> PreviewCard {
    let preview = gtk::DrawingArea::builder()
        .content_height(PREVIEW_HEIGHT)
        .content_width(NARROWEST_CARD)
        .hexpand(true)
        .build();
    let name = theme.name.clone();
    preview.set_draw_func(move |_, canvas, width, height| {
        draw_theme(canvas, &theme, f64::from(width), f64::from(height))
            .unwrap_or_else(|error| eprintln!("Couldn't draw a theme's preview: {error}"));
    });
    let card = PreviewCard::new(&name, &name, &preview);
    card.button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| color_choice::choose_theme(&state, &name)
    ));
    card
}

fn draw_theme(
    canvas: &cairo::Context,
    theme: &Theme,
    width: f64,
    height: f64,
) -> Result<(), cairo::Error> {
    use_color(canvas, theme.look.window);
    canvas.paint()?;
    use_color(canvas, theme.look.surface);
    canvas.rectangle(0.0, 0.0, (width * PANEL_SHARE).round(), height);
    canvas.fill()?;
    use_color(canvas, theme.look.accent);
    canvas.arc(width - 13.0, height - 12.0, ACCENT_MARK, 0.0, TAU);
    canvas.fill()
}

fn own_theme_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .use_markup(false)
        .subtitle(tr!("Your own theme"))
        .build();
    let remove = text_button(tr!("Remove"));
    remove.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            let (state, name) = (state.clone(), state.theme());
            confirm_destruction(
                button,
                &tr!("Remove the theme {name}?", name = name),
                tr!("Its file is deleted from Quadra's themes folder."),
                tr!("Remove"),
                move || {
                    if let Err(error) = themes::remove(&state, &name) {
                        state.report_error(&tr!(
                            "Couldn't remove the theme: {error}",
                            error = format!("{error:#}")
                        ));
                    }
                },
            );
        }
    ));
    row.add_suffix(&remove);
    state.follow_properties(
        &["theme", "imported-themes"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let name = state.theme();
                row.set_visible(state.imported_themes().contains(&name));
                row.set_title(&name);
            }
        ),
    );
    row
}
