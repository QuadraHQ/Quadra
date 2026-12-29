//! A grid of theme preview cards, in place of a drop-down.

use crate::backend::themes::{self, Swatch};
use crate::i18n::tr;
use crate::state::{AppState, Theme};
use adw::prelude::*;
use gtk::{gdk, glib};
use std::f64::consts::{FRAC_PI_2, PI};

const PREVIEW_WIDTH: i32 = 132;
const PREVIEW_HEIGHT: i32 = 76;

#[derive(Clone, PartialEq)]
enum Pick {
    Built(Theme),
    Named(String),
}

struct Card {
    pick: Pick,
    label: String,
    swatch: Swatch,
}

fn rgba(red: f32, green: f32, blue: f32) -> gdk::RGBA {
    gdk::RGBA::new(red / 255.0, green / 255.0, blue / 255.0, 1.0)
}

fn built_in_cards() -> Vec<Card> {
    vec![
        Card {
            pick: Pick::Built(Theme::Adwaita),
            label: "Adwaita".to_owned(),
            swatch: Swatch {
                window: rgba(250.0, 250.0, 250.0),
                card: rgba(255.0, 255.0, 255.0),
                accent: rgba(53.0, 132.0, 228.0),
                text: rgba(36.0, 31.0, 49.0),
            },
        },
        Card {
            pick: Pick::Built(Theme::Grid),
            label: tr!("Grid").to_owned(),
            swatch: Swatch {
                window: rgba(16.0, 20.0, 27.0),
                card: rgba(24.0, 33.0, 44.0),
                accent: rgba(156.0, 195.0, 255.0),
                text: rgba(237.0, 242.0, 248.0),
            },
        },
        Card {
            pick: Pick::Built(Theme::Monochrome),
            label: tr!("Monochrome").to_owned(),
            swatch: Swatch {
                window: rgba(0.0, 0.0, 0.0),
                card: rgba(30.0, 30.0, 30.0),
                accent: rgba(240.0, 240.0, 240.0),
                text: rgba(232.0, 232.0, 232.0),
            },
        },
    ]
}

fn cards() -> Vec<Card> {
    let mut cards = built_in_cards();
    cards.extend(themes::gallery().into_iter().map(|theme| Card {
        pick: Pick::Named(theme.name.clone()),
        label: theme.name,
        swatch: theme.swatch,
    }));
    cards
}

fn current(state: &AppState) -> Pick {
    match state.theme() {
        Theme::Imported => Pick::Named(state.imported_theme()),
        built => Pick::Built(built),
    }
}

pub fn theme_gallery(state: &AppState) -> gtk::FlowBox {
    let gallery = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .activate_on_single_click(true)
        .homogeneous(true)
        .min_children_per_line(2)
        .max_children_per_line(4)
        .column_spacing(8)
        .row_spacing(8)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    let shown = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Pick>::new()));
    let updating = std::rc::Rc::new(std::cell::Cell::new(false));

    let select_current = glib::clone!(
        #[weak]
        gallery,
        #[strong]
        shown,
        #[strong]
        updating,
        move |state: &AppState| {
            let wanted = current(state);
            let position = shown.borrow().iter().position(|pick| *pick == wanted);
            updating.set(true);
            match position.and_then(|position| gallery.child_at_index(position as i32)) {
                Some(child) => gallery.select_child(&child),
                None => gallery.unselect_all(),
            }
            updating.set(false);
        }
    );

    let rebuild = glib::clone!(
        #[weak]
        gallery,
        #[strong]
        shown,
        #[strong]
        updating,
        #[strong]
        select_current,
        move |state: &AppState| {
            updating.set(true);
            gallery.remove_all();
            let mut picks = Vec::new();
            for card in cards() {
                let child = gtk::FlowBoxChild::new();
                child.set_child(Some(&card_widget(&card)));
                child.set_tooltip_text(Some(&card.label));
                gallery.append(&child);
                picks.push(card.pick);
            }
            shown.replace(picks);
            updating.set(false);
            select_current(state);
        }
    );
    state.follow_properties(&["imported-themes"], rebuild);
    state.connect_properties_notify(&["theme", "imported-theme"], select_current);

    gallery.connect_selected_children_changed(glib::clone!(
        #[weak]
        state,
        #[strong]
        shown,
        #[strong]
        updating,
        move |gallery| {
            if updating.get() {
                return;
            }
            let Some(child) = gallery.selected_children().into_iter().next() else {
                return;
            };
            let Some(pick) = shown.borrow().get(child.index() as usize).cloned() else {
                return;
            };
            if pick == current(&state) {
                return;
            }
            match pick {
                Pick::Built(theme) => state.set_theme(theme),
                Pick::Named(name) => {
                    state.set_imported_theme(name);
                    state.set_theme(Theme::Imported);
                }
            }
        }
    ));
    gallery
}

fn card_widget(card: &Card) -> gtk::Box {
    let preview = gtk::DrawingArea::builder()
        .content_width(PREVIEW_WIDTH)
        .content_height(PREVIEW_HEIGHT)
        .build();
    let swatch = card.swatch;
    preview.set_draw_func(move |_, cr, width, height| {
        draw_preview(cr, f64::from(width), f64::from(height), &swatch)
    });

    let label = gtk::Label::builder()
        .label(&card.label)
        .ellipsize(pango::EllipsizeMode::End)
        .css_classes(["caption"])
        .build();
    let container = gtk::Box::new(gtk::Orientation::Vertical, 4);
    container.set_margin_top(6);
    container.set_margin_bottom(6);
    container.set_margin_start(6);
    container.set_margin_end(6);
    container.append(&preview);
    container.append(&label);
    container
}

fn colour(cr: &gtk::cairo::Context, colour: &gdk::RGBA) {
    cr.set_source_rgba(
        f64::from(colour.red()),
        f64::from(colour.green()),
        f64::from(colour.blue()),
        f64::from(colour.alpha()),
    );
}

fn rounded(cr: &gtk::cairo::Context, x: f64, y: f64, width: f64, height: f64, radius: f64) {
    let radius = radius.min(width / 2.0).min(height / 2.0);
    cr.new_sub_path();
    cr.arc(x + width - radius, y + radius, radius, -FRAC_PI_2, 0.0);
    cr.arc(
        x + width - radius,
        y + height - radius,
        radius,
        0.0,
        FRAC_PI_2,
    );
    cr.arc(x + radius, y + height - radius, radius, FRAC_PI_2, PI);
    cr.arc(x + radius, y + radius, radius, PI, PI + FRAC_PI_2);
    cr.close_path();
}

fn draw_preview(cr: &gtk::cairo::Context, width: f64, height: f64, swatch: &Swatch) {
    colour(cr, &swatch.window);
    rounded(cr, 0.0, 0.0, width, height, 8.0);
    let _ = cr.fill();

    let margin = 10.0;
    let card_height = height * 0.5;
    colour(cr, &swatch.card);
    rounded(cr, margin, margin, width - 2.0 * margin, card_height, 6.0);
    let _ = cr.fill();

    let mut text = swatch.text;
    text.set_alpha(0.85);
    colour(cr, &text);
    rounded(
        cr,
        margin + 8.0,
        margin + 9.0,
        (width - 2.0 * margin) * 0.55,
        5.0,
        2.5,
    );
    let _ = cr.fill();
    text.set_alpha(0.45);
    colour(cr, &text);
    rounded(
        cr,
        margin + 8.0,
        margin + 20.0,
        (width - 2.0 * margin) * 0.35,
        4.0,
        2.0,
    );
    let _ = cr.fill();

    colour(cr, &swatch.accent);
    rounded(
        cr,
        margin,
        height - margin - 14.0,
        (width - 2.0 * margin) * 0.45,
        14.0,
        7.0,
    );
    let _ = cr.fill();
}
