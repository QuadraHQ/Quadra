use crate::backend::themes::{self, Theme};
use crate::components::buttons::text_button;
use crate::components::color_choice;
use crate::components::color_picker::use_color;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::palette::uses_high_contrast;
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::choose_file;
use adw::prelude::*;
use gtk::{cairo, glib, pango};
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

const NARROWEST_CARD: i32 = 118;
const CARD_GAP: u32 = 8;
const MOST_ACROSS: u32 = 24;
const PREVIEW_HEIGHT: i32 = 54;
const PANEL_SHARE: f64 = 0.2;
const ACCENT_MARK: f64 = 5.0;

struct Card {
    theme: String,
    button: gtk::Button,
}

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
    group.add(
        &adw::PreferencesRow::builder()
            .title(tr!("Theme gallery"))
            .activatable(false)
            .focusable(false)
            .css_classes(["note"])
            .child(&gallery(state))
            .build(),
    );
    group.add(&own_theme_row(state));
    group
}

fn adaptive_row(state: &AppState) -> adw::SwitchRow {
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

fn gallery(state: &AppState) -> gtk::FlowBox {
    let gallery = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(1)
        .max_children_per_line(MOST_ACROSS)
        .column_spacing(CARD_GAP)
        .row_spacing(CARD_GAP)
        .margin_bottom(8)
        .css_classes(["theme-gallery"])
        .build();
    let cards: Rc<RefCell<Vec<Card>>> = Rc::default();
    state.follow_properties(
        &["imported-themes"],
        glib::clone!(
            #[weak]
            gallery,
            #[strong]
            cards,
            move |state| {
                gallery.remove_all();
                let shown = themes::gallery()
                    .iter()
                    .cloned()
                    .map(|theme| theme_card(state, theme))
                    .collect::<Vec<_>>();
                for card in &shown {
                    gallery.append(&card.button);
                    if let Some(child) = card.button.parent() {
                        child.set_focusable(false);
                    }
                }
                cards.replace(shown);
                mark_chosen(&cards.borrow(), state);
            }
        ),
    );
    state.connect_properties_notify(&["theme"], move |state| {
        mark_chosen(&cards.borrow(), state);
    });
    gallery
}

fn mark_chosen(cards: &[Card], state: &AppState) {
    let chosen = state.theme();
    for card in cards {
        if card.theme == chosen {
            card.button.add_css_class("chosen");
        } else {
            card.button.remove_css_class("chosen");
        }
    }
}

fn theme_card(state: &AppState, theme: Theme) -> Card {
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
    let label = gtk::Label::builder()
        .label(&name)
        .ellipsize(pango::EllipsizeMode::End)
        .xalign(0.0)
        .margin_start(9)
        .margin_end(9)
        .margin_top(6)
        .margin_bottom(6)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&preview);
    content.append(&label);
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["theme-card"])
        .overflow(gtk::Overflow::Hidden)
        .build();
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[strong]
        name,
        move |_| color_choice::choose_theme(&state, &name)
    ));
    Card {
        theme: name,
        button,
    }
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
