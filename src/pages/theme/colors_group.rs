use crate::backend;
use crate::components::buttons::{symbol_button, text_button};
use crate::components::color_choice::{self, Slot};
use crate::components::color_picker::{ColorPicker, use_color};
use crate::components::game_names::shown_name;
use crate::components::look::PROPERTIES_THAT_DECIDE_LOOK;
use crate::components::palette::{
    Color, ThreeColors, accent_is_faint, code, from_code, pole_of, shuffled_at_random,
};
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::{glib, pango};
use std::cell::Cell;
use std::rc::Rc;

const PALETTE_HEIGHT: i32 = 118;
const PALETTE_SHARES: [i32; 3] = [60, 30, 17];
const COLOR_INPUT_WIDTH: i32 = 96;
const THEME_NAME_WIDTH: i32 = 180;

type OpenSlot = Rc<Cell<Option<Slot>>>;

pub fn colors_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .css_classes(["filled"])
        .build();
    let picker = PickerRow::new(state);
    group.add(&plain_row(
        tr!("Three colours, background, panels and accent"),
        &palette_strip(state, &picker),
    ));
    group.add(&picker.row);
    group.add(&actions_row(state));
    follow_colors(
        state,
        glib::clone!(
            #[weak]
            group,
            move |state| {
                let game = state
                    .shown_game()
                    .filter(|_| state.adaptive() && state.selected_client() == Client::Player);
                let (title, description) = match game {
                    Some(game) => (
                        tr!("Adaptive: colours from {game}", game = shown_name(&game)),
                        tr!(
                            "Changes with the game you pick. Click a colour to make it your own theme."
                        ),
                    ),
                    None => (
                        tr!("Three colours, one theme").to_owned(),
                        tr!("Click a colour to change it. Quadra keeps the text easy to read."),
                    ),
                };
                group.set_title(&glib::markup_escape_text(&title));
                group.set_description(Some(description));
            }
        ),
    );
    group
}

fn follow_colors(state: &AppState, show: impl Fn(&AppState) + 'static) {
    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_LOOK
        .into_iter()
        .chain(["color-history"])
        .collect();
    state.follow_properties(&decided_by, show);
}

fn plain_row(title: &str, child: &impl IsA<gtk::Widget>) -> adw::PreferencesRow {
    adw::PreferencesRow::builder()
        .title(title)
        .activatable(false)
        .focusable(false)
        .css_classes(["note"])
        .child(child)
        .build()
}

fn palette_strip(state: &AppState, picker: &PickerRow) -> gtk::Grid {
    let strip = gtk::Grid::builder()
        .column_homogeneous(true)
        .css_classes(["swatches"])
        .overflow(gtk::Overflow::Hidden)
        .margin_bottom(6)
        .build();
    let mut column = 0;
    for (slot, share) in Slot::ALL.into_iter().zip(PALETTE_SHARES) {
        let block = palette_block(state, slot);
        block.connect_clicked(glib::clone!(
            #[strong]
            state,
            #[strong]
            picker,
            move |_| picker.toggle(&state, slot)
        ));
        strip.attach(&block, column, 0, share, 1);
        column += share;
    }
    strip
}

fn palette_block(state: &AppState, slot: Slot) -> gtk::Button {
    let name = gtk::Label::builder()
        .label(slot.name())
        .xalign(0.0)
        .vexpand(true)
        .valign(gtk::Align::Start)
        .build();
    let hex = gtk::Label::builder()
        .css_classes(["monospace", "small"])
        .xalign(0.0)
        .build();
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["swatch-words"])
        .build();
    words.append(&name);
    words.append(&hex);
    let (fill, color) = filled_area();
    let content = gtk::Overlay::builder().child(&fill).build();
    content.add_overlay(&words);
    let block = gtk::Button::builder()
        .child(&content)
        .css_classes(["swatch"])
        .height_request(PALETTE_HEIGHT)
        .build();
    follow_colors(
        state,
        glib::clone!(
            #[weak]
            fill,
            move |state| {
                let shown = slot.of(ThreeColors::chosen(state));
                color.set(shown);
                fill.queue_draw();
                name.set_attributes(Some(&inked(shown, pango::Weight::Bold)));
                hex.set_attributes(Some(&inked(shown, pango::Weight::Normal)));
                hex.set_label(&shown.hex());
            }
        ),
    );
    block
}

fn inked(behind: Color, weight: pango::Weight) -> pango::AttrList {
    let ink = pole_of(behind);
    let channel = |value: f32| (value * f32::from(u16::MAX)) as u16;
    let attributes = pango::AttrList::new();
    attributes.insert(pango::AttrColor::new_foreground(
        channel(ink.r),
        channel(ink.g),
        channel(ink.b),
    ));
    attributes.insert(pango::AttrInt::new_weight(weight));
    attributes
}

fn filled_area() -> (gtk::DrawingArea, Rc<Cell<Color>>) {
    let color = Rc::new(Cell::new(Color::BLACK));
    let area = gtk::DrawingArea::builder()
        .hexpand(true)
        .vexpand(true)
        .build();
    area.set_draw_func(glib::clone!(
        #[strong]
        color,
        move |_, canvas, _, _| {
            use_color(canvas, color.get());
            canvas
                .paint()
                .unwrap_or_else(|error| eprintln!("Couldn't draw a colour: {error}"));
        }
    ));
    (area, color)
}

#[derive(Clone)]
struct PickerRow {
    row: adw::PreferencesRow,
    picker: ColorPicker,
    name: gtk::Label,
    entry: gtk::Entry,
    dot: gtk::DrawingArea,
    dot_color: Rc<Cell<Color>>,
    open: OpenSlot,
}

impl PickerRow {
    fn new(state: &AppState) -> Self {
        let open = OpenSlot::default();
        let picker = ColorPicker::new(glib::clone!(
            #[strong]
            state,
            #[strong]
            open,
            move |color, is_finished| {
                if let Some(slot) = open.get() {
                    color_choice::type_color(&state, slot, &color.hex());
                }
                if is_finished {
                    color_choice::finish_adjusting(&state);
                }
            }
        ));
        let name = gtk::Label::builder().xalign(0.0).hexpand(true).build();
        let (dot, dot_color) = filled_area();
        dot.set_size_request(18, 18);
        dot.set_hexpand(false);
        dot.set_vexpand(false);
        dot.set_valign(gtk::Align::Center);
        dot.set_overflow(gtk::Overflow::Hidden);
        dot.add_css_class("color-dot");
        let entry = gtk::Entry::builder()
            .css_classes(["monospace", "small"])
            .width_chars(7)
            .max_width_chars(7)
            .width_request(COLOR_INPUT_WIDTH)
            .build();
        let done = text_button(tr!("Done"));
        let controls = gtk::Box::builder().spacing(10).build();
        controls.append(&name);
        controls.append(&dot);
        controls.append(&entry);
        controls.append(&done);
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(10)
            .margin_top(8)
            .margin_bottom(8)
            .build();
        content.append(&controls);
        content.append(&picker.widget);
        let row = plain_row(tr!("Colour picker"), &content);
        row.set_visible(false);

        let shown = Self {
            row,
            picker,
            name,
            entry,
            dot,
            dot_color,
            open,
        };
        done.connect_clicked(glib::clone!(
            #[strong]
            shown,
            move |_| shown.close()
        ));
        shown.entry.connect_changed(glib::clone!(
            #[strong(rename_to = open)]
            shown.open,
            #[strong]
            state,
            move |entry| {
                let text = entry.text();
                let typed = Color::parse(&text);
                if typed.is_some() {
                    entry.remove_css_class("error");
                } else {
                    entry.add_css_class("error");
                }
                if let (Some(color), Some(slot)) = (typed, open.get())
                    && color.hex() != slot.of(ThreeColors::chosen(&state)).hex()
                {
                    color_choice::type_color(&state, slot, &text);
                }
            }
        ));
        follow_colors(
            state,
            glib::clone!(
                #[strong]
                shown,
                move |state| shown.show(state)
            ),
        );
        shown
    }

    fn toggle(&self, state: &AppState, slot: Slot) {
        if self.open.get() == Some(slot) {
            self.close();
            return;
        }
        color_choice::finish_adjusting(state);
        self.open.set(Some(slot));
        self.show(state);
        self.row.set_visible(true);
    }

    fn close(&self) {
        self.open.set(None);
        self.row.set_visible(false);
    }

    fn show(&self, state: &AppState) {
        let Some(slot) = self.open.get() else {
            return;
        };
        let color = slot.of(ThreeColors::chosen(state));
        self.name.set_label(slot.name());
        self.picker.show(color);
        self.dot_color.set(color);
        self.dot.queue_draw();
        let is_typed = Color::parse(&self.entry.text()).is_some_and(|typed| typed == color);
        if !is_typed {
            self.entry.set_text(&color.hex());
        }
    }
}

fn actions_row(state: &AppState) -> adw::PreferencesRow {
    let verdict = Verdict::new(state);
    let actions = adw::WrapBox::builder()
        .child_spacing(10)
        .line_spacing(10)
        .hexpand(true)
        .valign(gtk::Align::Center)
        .build();
    actions.append(&action(
        state,
        "quadra-shuffle-symbolic",
        tr!("Shuffle"),
        |state, _| {
            color_choice::change(state, |_| shuffled_at_random());
        },
    ));
    let undo = action(
        state,
        "quadra-arrow-counter-clockwise-symbolic",
        tr!("Undo"),
        |state, _| color_choice::undo(state),
    );
    state.follow_properties(
        &["color-history"],
        glib::clone!(
            #[weak]
            undo,
            move |state| undo.set_sensitive(!state.color_history().is_empty())
        ),
    );
    actions.append(&undo);
    actions.append(&action(
        state,
        "quadra-copy-symbolic",
        tr!("Copy code"),
        |state, button| {
            button
                .clipboard()
                .set_text(&code(ThreeColors::chosen(state)));
        },
    ));
    actions.append(&paste_button(state, &verdict));
    actions.append(&save_theme_box(state));

    let content = gtk::Box::builder()
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .build();
    content.append(&actions);
    content.append(&verdict.widget);
    plain_row(
        tr!("Colour code, shuffle, undo, copy, paste and save theme"),
        &content,
    )
}

fn action(
    state: &AppState,
    icon: &str,
    label: &str,
    perform: impl Fn(&AppState, &gtk::Button) + 'static,
) -> gtk::Button {
    let button = symbol_button(icon, label);
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| perform(&state, button)
    ));
    button
}

fn paste_button(state: &AppState, verdict: &Verdict) -> gtk::Button {
    let verdict = verdict.clone();
    action(
        state,
        "quadra-clipboard-text-symbolic",
        tr!("Paste code"),
        move |state, button| {
            let (state, verdict) = (state.clone(), verdict.clone());
            button
                .clipboard()
                .read_text_async(gtk::gio::Cancellable::NONE, move |copied| {
                    match copied.ok().flatten().and_then(|text| from_code(&text)) {
                        Some(colors) => color_choice::change(&state, |_| colors),
                        None => verdict.warn(tr!(
                            "What you copied doesn't have three colours, like #0f1117"
                        )),
                    }
                });
        },
    )
}

fn save_theme_box(state: &AppState) -> gtk::Box {
    let naming = Rc::new(Cell::new(false));
    let name = gtk::Entry::builder()
        .placeholder_text(tr!("Theme name"))
        .width_request(THEME_NAME_WIDTH)
        .visible(false)
        .build();
    let save = symbol_button("quadra-floppy-disk-symbolic", tr!("Save theme"));
    let cancel = text_button(tr!("Cancel"));
    cancel.set_visible(false);

    let set_naming = glib::clone!(
        #[weak]
        name,
        #[weak]
        cancel,
        #[strong]
        naming,
        move |is_naming: bool| {
            naming.set(is_naming);
            name.set_visible(is_naming);
            cancel.set_visible(is_naming);
            name.set_text("");
            if is_naming {
                name.grab_focus();
            }
        }
    );
    let save_named = glib::clone!(
        #[strong]
        state,
        #[weak]
        name,
        #[strong]
        set_naming,
        move || {
            let typed = name.text();
            if typed.trim().is_empty() {
                return;
            }
            if let Some(saved) = backend::save_theme(&state, &typed) {
                color_choice::choose_theme(&state, &saved);
                set_naming(false);
            }
        }
    );
    name.connect_activate(glib::clone!(
        #[strong]
        save_named,
        move |_| save_named()
    ));
    cancel.connect_clicked(glib::clone!(
        #[strong]
        set_naming,
        move |_| set_naming(false)
    ));
    save.connect_clicked(move |_| {
        if naming.get() {
            save_named();
        } else {
            set_naming(true);
        }
    });

    let content = gtk::Box::builder().spacing(10).build();
    content.append(&name);
    content.append(&save);
    content.append(&cancel);
    content
}

#[derive(Clone)]
struct Verdict {
    widget: gtk::Box,
    icon: gtk::Image,
    label: gtk::Label,
}

impl Verdict {
    fn new(state: &AppState) -> Self {
        let icon = gtk::Image::builder().pixel_size(18).build();
        let label = gtk::Label::new(None);
        let widget = gtk::Box::builder()
            .spacing(8)
            .valign(gtk::Align::Center)
            .build();
        widget.append(&icon);
        widget.append(&label);
        let verdict = Self {
            widget,
            icon,
            label,
        };
        follow_colors(
            state,
            glib::clone!(
                #[strong]
                verdict,
                move |state| {
                    if accent_is_faint(ThreeColors::chosen(state)) {
                        verdict.warn(tr!("The accent is hard to see here"));
                    } else {
                        verdict.show("quadra-check-symbolic", "success", tr!("Easy to read"));
                    }
                }
            ),
        );
        verdict
    }

    fn warn(&self, problem: &str) {
        self.show("quadra-warning-symbolic", "warning", problem);
    }

    fn show(&self, icon: &str, class: &str, text: &str) {
        self.icon.set_icon_name(Some(icon));
        self.label.set_label(text);
        self.widget.set_css_classes(&[class]);
    }
}
