use super::SettingsMessage;
use super::bound_rows::{SpinRange, choice_row, segments_row, slider_row, switch_row};
use super::colors::color_input;
use crate::components::boxes::content_width;
use crate::components::choices::{Arrows, Item, choices};
use crate::components::color_choice;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::file_row::{ChosenPath, Pick, file_row};
use crate::components::gpu_or::gpu_or;
use crate::components::gradient_backdrop::gradient_backdrop;
use crate::components::icon::Symbol;
use crate::components::one_line::one_line;
use crate::components::outlined::{framed, outlined};
use crate::components::picker::{
    Card, Opener, adding_card, choosing, picker_card, picker_grid, picker_row,
};
use crate::components::preferences::{
    PreferenceRow, icon_button, preference_group, preference_row, push_button, searchable,
};
use crate::components::scene_backdrop::Scene;
use crate::components::sizes::{BODY, SMALL};
use crate::components::style::{
    self, ARCHIVO, Emphasis, JETBRAINS_MONO, Look, theme_card as theme_card_style,
};
use crate::components::theme_backdrop::{
    Still, ThemeChoice, backdrop_for_theme, chosen_scene, picked_colors, theme_colors_for,
    theme_has_grid,
};
use crate::quadra::{Message, act};
use crate::state::{
    AppState, BACKGROUND_DIMMING_STEP, BACKGROUND_DIMMINGS, BackgroundAnimation,
    CURSOR_EFFECT_SIZE_STEP, CURSOR_EFFECT_SIZES, Choice, CursorEffect, Picker, TEXT_SIZE_STEP,
    TEXT_SIZES, Theme,
};
use crate::utils::{PRESET_FONTS, lasting_name};
use iced::widget::{Column, button, column, container, row, space, text};
use iced::{Background, Color, Element, Font, Length, border};

const CARDS_PER_ROW: usize = 2;
const NARROWEST_THEME_CARD: f32 = 118.0;
const CARD_GAP: f32 = 10.0;
const BOX_SIDES: f32 = 40.0;
const PREVIEW_HEIGHT: f32 = 54.0;
const ACCENT_MARK: f32 = 10.0;
const GAMES_IN_PREVIEW: usize = 4;
const ANIMATIONS_PER_ROW: usize = 4;
const ANIMATION_PREVIEW_HEIGHT: f32 = 58.0;
const FONT_PREVIEW_HEIGHT: f32 = 62.0;
const THEMES_OWN_FONT: &str = "Theme's own";
const PICTURE_FILES: &[Pick] = &[Pick::File(&["png", "jpg", "jpeg", "webp"])];

#[derive(Debug, Clone, PartialEq, Eq)]
enum ThemeOption {
    Adaptive,
    BuiltIn(Theme),
    Imported(String),
}

impl ThemeOption {
    fn name(&self) -> &str {
        match self {
            Self::Adaptive => "Adaptive",
            Self::BuiltIn(theme) => theme.label(),
            Self::Imported(name) => name,
        }
    }

    fn choice<'a>(&'a self, state: &AppState) -> ThemeChoice<'a> {
        match self {
            Self::Adaptive => ThemeChoice::BuiltIn(state.theme()),
            Self::BuiltIn(theme) => ThemeChoice::BuiltIn(*theme),
            Self::Imported(name) => ThemeChoice::Imported(name),
        }
    }

    fn look(&self, state: &AppState) -> Look {
        match self {
            Self::Adaptive => Look::of_theme(state),
            Self::BuiltIn(theme) => Look::for_theme(*theme),
            Self::Imported(name) => state
                .imported_themes()
                .named(name)
                .map_or_else(|| Look::of(state), |theme| theme.look),
        }
    }

    fn apply(&self) -> Message {
        let option = self.clone();
        act(move |state| match &option {
            ThemeOption::Adaptive => color_choice::choose_adaptive(state),
            ThemeOption::BuiltIn(theme) => color_choice::choose_theme(state, *theme),
            ThemeOption::Imported(name) => color_choice::choose_imported_theme(state, name),
        })
    }
}

pub fn themes_group<'a>(state: &AppState, look: Look, width: f32) -> Element<'a, Message> {
    preference_group(look)
        .title("Themes")
        .description(
            "Adaptive takes its colours from the game you pick. Every other theme always stays the same.",
        )
        .header_suffix(
            push_button(look, "Import CSS theme", Emphasis::Normal)
                .on_press(Message::Settings(SettingsMessage::ImportTheme)),
        )
        .push(searchable(
            gallery(state, look, width),
            "App theme gallery import css",
        ))
        .push_maybe(own_theme_row(state, look))
        .into()
}

pub fn shape_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .filled()
        .title("Shape")
        .push(segments_row(
            look,
            "Corners",
            state.corners(),
            |state, corners| state.set_corners(corners),
        ))
        .push(segments_row(
            look,
            "Spacing",
            state.spacing(),
            |state, spacing| state.set_spacing(spacing),
        ))
        .push(
            segments_row(look, "Depth", state.depth(), |state, depth| {
                state.set_depth(depth)
            })
            .subtitle("Soft raises buttons and sinks fields a little"),
        )
        .push(picker_row(
            state,
            look,
            Opener {
                picker: Picker::AppFont,
                title: "Font",
                subtitle: "The font Quadra's own text uses",
                shown: one_line(
                    app_font_label(state),
                    look.font,
                    look.sized(BODY),
                    look.line(),
                )
                .fills()
                .into(),
            },
        ))
        .push_maybe(
            (state.open_picker() == Picker::AppFont)
                .then(|| searchable(app_font_picker(state, look), "Font typeface import font")),
        )
        .push(
            slider_row(
                state,
                look,
                "Text size",
                state.text_size(),
                SpinRange {
                    values: TEXT_SIZES,
                    step: TEXT_SIZE_STEP,
                    unit: "%",
                },
                |state, size| state.set_text_size(size),
                true,
            )
            .subtitle("Makes Quadra's text larger or smaller"),
        )
        .push_maybe(own_font_row(state, look))
        .into()
}

pub fn play_page_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Play page")
        .description("What greets you.")
        .push(segments_row(
            look,
            "Backdrop",
            state.play_backdrop(),
            |state, backdrop| state.set_play_backdrop(backdrop),
        ))
        .push(switch_row(
            look,
            "Recent games",
            state.show_recent_games(),
            |state, on| state.set_show_recent_games(on),
        ))
        .push(switch_row(
            look,
            "Loadouts",
            state.show_loadouts(),
            |state, on| state.set_show_loadouts(on),
        ))
        .push(
            switch_row(
                look,
                "Get game art from Roblox",
                state.get_game_art(),
                |state, on| state.set_get_game_art(on),
            )
            .subtitle("Only for games you've played, without signing in"),
        )
        .into()
}

pub fn window_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Window")
        .push(
            segments_row(look, "Places", state.bar_place(), |state, place| {
                state.set_bar_place(place)
            })
            .subtitle("Narrow windows always have it at the bottom"),
        )
        .push(
            switch_row(
                look,
                "Use the system title bar",
                state.system_title_bar(),
                |state, on| state.set_system_title_bar(on),
            )
            .subtitle("Let your desktop draw the window's title bar and borders"),
        )
        .into()
}

pub fn animation_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .filled()
        .title("Background")
        .push(picker_row(
            state,
            look,
            Opener {
                picker: Picker::Animation,
                title: "Background animation",
                subtitle: if has_picture(state) {
                    "Plays over your background picture. Hover one to play it"
                } else {
                    "Pick any animation for any theme. Hover one to play it"
                },
                shown: one_line(
                    state.background_animation().label(),
                    look.font,
                    look.sized(BODY),
                    look.line(),
                )
                .fills()
                .into(),
            },
        ))
        .push_maybe((state.open_picker() == Picker::Animation).then(|| {
            searchable(
                animation_picker(state, look),
                "Background animation picker preview",
            )
        }))
        .extend(color_rows(state, look))
        .push(
            choice_row(
                look,
                "Animations",
                state.animations(),
                |state, animations| state.set_animations(animations),
            )
            .subtitle(if state.system_reduces_motion() {
                "Your desktop asks for less motion, so Full plays as Reduced"
            } else {
                "Off keeps everything still"
            }),
        )
        .into()
}

pub fn picture_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Picture")
        .push(file_row(
            state,
            look,
            ChosenPath::BackgroundPicture,
            "Background picture",
            PICTURE_FILES,
        ))
        .push_maybe(has_picture(state).then(|| {
            slider_row(
                state,
                look,
                "Picture dimming",
                state.background_dimming(),
                SpinRange {
                    values: BACKGROUND_DIMMINGS,
                    step: BACKGROUND_DIMMING_STEP,
                    unit: "%",
                },
                |state, dimming| state.set_background_dimming(dimming),
                true,
            )
            .subtitle("Shades the picture so text stays readable")
            .details("Shades the picture in your theme's window colour so text stays readable")
        }))
        .into()
}

pub fn cursor_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Pointer")
        .push(
            choice_row(
                look,
                "Cursor effect",
                state.cursor_effect(),
                |state, effect| state.set_cursor_effect(effect),
            )
            .subtitle(cursor_effect_description(state.cursor_effect())),
        )
        .push(
            slider_row(
                state,
                look,
                "Cursor effect size",
                state.cursor_effect_size(),
                SpinRange {
                    values: CURSOR_EFFECT_SIZES,
                    step: CURSOR_EFFECT_SIZE_STEP,
                    unit: "%",
                },
                |state, size| state.set_cursor_effect_size(size),
                state.cursor_effect() != CursorEffect::None,
            )
            .subtitle("How far the effect reaches around the pointer"),
        )
        .push_maybe(theme_has_grid(state).then(|| {
            switch_row(
                look,
                "Grid bulges around the pointer",
                state.grid_bulge(),
                |state, on| state.set_grid_bulge(on),
            )
            .subtitle("The grid swells under the pointer")
            .details("The grid swells under the pointer, unless animations are reduced")
        }))
        .into()
}

fn has_picture(state: &AppState) -> bool {
    !state.background_picture().is_empty()
}

fn animation_picker<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let chosen = state.background_animation();
    picker_grid(
        BackgroundAnimation::ALL.iter().map(|&animation| {
            picker_card(
                look,
                Card {
                    preview: animation_scenery(state, look, animation),
                    preview_height: ANIMATION_PREVIEW_HEIGHT,
                    preview_background: Background::Color(look.window),
                    label: animation.label().to_owned(),
                    is_chosen: animation == chosen,
                    on_press: choosing(move |state| state.set_background_animation(animation)),
                },
            )
        }),
        ANIMATIONS_PER_ROW,
    )
}

fn app_font_label(state: &AppState) -> String {
    match state.ui_font().as_str() {
        "" => THEMES_OWN_FONT.to_owned(),
        family => family.to_owned(),
    }
}

fn app_font_picker<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let chosen = state.ui_font();
    let theme_font = Look::of_theme(state).font;
    let imported = state.imported_fonts();
    let built_in = std::iter::once((String::new(), theme_font))
        .chain(
            [("Archivo", ARCHIVO), ("JetBrains Mono", JETBRAINS_MONO)]
                .into_iter()
                .map(|(family, font)| (family.to_owned(), font)),
        )
        .chain(
            PRESET_FONTS
                .iter()
                .map(|preset| (preset.family.to_owned(), Font::with_name(preset.family))),
        )
        .chain(imported.0.iter().map(|font| {
            (
                font.family.clone(),
                Font {
                    weight: style::weight_of(font.weight),
                    ..Font::with_name(lasting_name(&font.family))
                },
            )
        }));
    let mut cards: Vec<Element<'a, Message>> = built_in
        .map(|(family, font)| {
            let label = if family.is_empty() {
                THEMES_OWN_FONT.to_owned()
            } else {
                family.clone()
            };
            let is_chosen = family == chosen;
            picker_card(
                look,
                Card {
                    preview: font_sample(font, look),
                    preview_height: FONT_PREVIEW_HEIGHT,
                    preview_background: Background::Color(look.window),
                    label,
                    is_chosen,
                    on_press: choosing(move |state| state.set_ui_font(family.as_str())),
                },
            )
        })
        .collect();
    cards.push(adding_card(
        look,
        "Import font",
        FONT_PREVIEW_HEIGHT,
        Message::Settings(SettingsMessage::ImportFont),
    ));
    picker_grid(cards, CARDS_PER_ROW)
}

pub fn font_sample<'a>(font: Font, look: Look) -> Element<'a, Message> {
    container(
        column![
            text("Aa")
                .font(font)
                .size(look.sized(24.0))
                .color(look.text),
            text("Quick brown fox")
                .font(font)
                .size(look.sized(SMALL))
                .color(look.dimmed)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(2),
    )
    .padding([8, 10])
    .into()
}

fn animation_scenery<'a>(
    state: &AppState,
    look: Look,
    animation: BackgroundAnimation,
) -> Element<'a, Message> {
    let own = backdrop_for_theme(state, theme_beneath(state).choice(state), &look);
    let still: Element<'a, Message> = match &own.still {
        Still::Gradient(glow) => gradient_backdrop(glow),
        Still::Nothing | Still::Grid(_) | Still::LineField | Still::Scanlines(_) => {
            space().width(Length::Fill).height(Length::Fill).into()
        }
    };
    let scene_and_palette = match animation {
        BackgroundAnimation::None => None,
        BackgroundAnimation::ThemeDefault => own.scene,
        animation => Scene::chosen(animation).map(|scene| {
            let theme_colors = theme_colors_for(state, scene);
            let picked = picked_colors(state);
            let colors: Vec<Option<Color>> = theme_colors
                .iter()
                .enumerate()
                .map(|(index, &theme_color)| {
                    let typed = picked.get(index).copied().flatten();
                    Some(
                        typed
                            .filter(|_| state.background_animation() == animation)
                            .unwrap_or(theme_color),
                    )
                })
                .collect();
            (scene, scene.palette(look.window, &colors))
        }),
    };
    match scene_and_palette {
        Some((scene, palette)) => gpu_or(scene.preview(palette, own.motion), still),
        None => still,
    }
}

fn cursor_effect_description(effect: CursorEffect) -> &'static str {
    match effect {
        CursorEffect::None => "Nothing follows the pointer",
        CursorEffect::Glow => "A soft light in your theme's accent follows the pointer",
        CursorEffect::Spotlight => "Dims the window outside a circle around the pointer",
        CursorEffect::Ring => "A thin ring in your theme's accent circles the pointer",
        CursorEffect::Ripples => "Clicks send out rings, unless animations are reduced",
        CursorEffect::Trail => {
            "Dots trail behind the moving pointer, unless animations are reduced"
        }
    }
}

fn chosen_option(state: &AppState) -> ThemeOption {
    if state.adaptive() {
        ThemeOption::Adaptive
    } else {
        theme_beneath(state)
    }
}

fn theme_beneath(state: &AppState) -> ThemeOption {
    let imported = state.imported_themes();
    match imported.named(&state.imported_theme()) {
        Some(theme) => ThemeOption::Imported(theme.name.clone()),
        None => ThemeOption::BuiltIn(state.theme()),
    }
}

fn gallery<'a>(state: &AppState, look: Look, width: f32) -> Element<'a, Message> {
    let chosen = chosen_option(state);
    let imported = state.imported_themes();
    let options: Vec<ThemeOption> = std::iter::once(ThemeOption::Adaptive)
        .chain(Theme::ALL.iter().copied().map(ThemeOption::BuiltIn))
        .chain(
            imported
                .0
                .iter()
                .map(|theme| ThemeOption::Imported(theme.name.clone())),
        )
        .collect();
    let inside = content_width(look, width) - BOX_SIDES;
    let across = ((inside + CARD_GAP) / (NARROWEST_THEME_CARD + CARD_GAP)).max(1.0) as usize;
    let at = options.iter().position(|option| *option == chosen);
    let items = options
        .iter()
        .enumerate()
        .map(|(position, option)| Item {
            path: vec![position / across, position % across],
            press: Some(option.apply()),
        })
        .collect();
    let rows = options.chunks(across).map(|options| {
        let cards = (0..across).map(|position| match options.get(position) {
            Some(option) => theme_card(state, option, *option == chosen, look),
            None => space().width(Length::Fill).into(),
        });
        row(cards).spacing(CARD_GAP).into()
    });
    let rows = Column::with_children(rows).spacing(CARD_GAP);
    choices(look, rows, items, at, Arrows::Move)
        .across(across)
        .into()
}

fn own_theme_row<'a>(state: &AppState, look: Look) -> Option<PreferenceRow<'a>> {
    let ThemeOption::Imported(name) = chosen_option(state) else {
        return None;
    };
    let remove = Message::Alert(confirm_destruction(
        format!("Remove the theme {name}?"),
        "Its file is deleted from Quadra's themes folder.",
        "Remove",
        Message::Settings(SettingsMessage::RemoveTheme(name.clone())),
    ));
    Some(
        preference_row(look, name)
            .subtitle("Your own theme")
            .suffix(push_button(look, "Remove", Emphasis::Normal).on_press(remove))
            .not_a_setting(),
    )
}

fn own_font_row<'a>(state: &AppState, look: Look) -> Option<PreferenceRow<'a>> {
    let family = state.ui_font();
    let is_imported = state
        .imported_fonts()
        .0
        .iter()
        .any(|font| font.family == family);
    is_imported.then(|| {
        preference_row(look, family.clone())
            .subtitle("Your own font")
            .suffix(
                push_button(look, "Remove", Emphasis::Normal)
                    .on_press(Message::Settings(SettingsMessage::RemoveFont(family))),
            )
            .not_a_setting()
    })
}

fn colored_part<'a>(color: Color, corners: border::Radius) -> container::Container<'a, Message> {
    container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::background(color).border(border::rounded(corners)))
}

fn games_preview<'a>(state: &AppState, radius: f32) -> Element<'a, Message> {
    let art = state.game_art();
    let games = state.server_history().games();
    let mut accents: Vec<Color> = games
        .iter()
        .filter_map(|game| art.of(game.universe_id?).map(|art| art.dark_colors.accent))
        .take(GAMES_IN_PREVIEW)
        .collect();
    if accents.is_empty() {
        accents = [Theme::Midnight, Theme::Ember, Theme::Forest, Theme::Sakura]
            .map(|theme| Look::for_theme(theme).accent)
            .to_vec();
    }
    let last = accents.len() - 1;
    let stripes = accents.into_iter().enumerate().map(|(position, accent)| {
        let corners = border::Radius::default()
            .top_left(if position == 0 { radius } else { 0.0 })
            .top_right(if position == last { radius } else { 0.0 });
        colored_part(accent, corners).into()
    });
    row(stripes).into()
}

fn theme_card<'a>(
    state: &AppState,
    option: &ThemeOption,
    is_chosen: bool,
    look: Look,
) -> Element<'a, Message> {
    let shown = option.look(state);
    let preview: Element<'a, Message> = if *option == ThemeOption::Adaptive {
        games_preview(state, look.radius)
    } else {
        let corner = border::Radius::default().top_left(look.radius);
        let panel = colored_part(shown.surface, corner);
        let accent = container(
            container(space().width(ACCENT_MARK).height(ACCENT_MARK)).style(move |_| {
                container::background(shown.accent).border(border::rounded(ACCENT_MARK / 2.0))
            }),
        )
        .align_right(Length::FillPortion(4))
        .align_bottom(Length::Fill)
        .padding(iced::padding::right(8).bottom(7));
        row![panel, accent].into()
    };
    let preview = container(preview)
        .height(PREVIEW_HEIGHT)
        .width(Length::Fill)
        .clip(true)
        .style(move |_| {
            container::background(shown.window).border(border::rounded(border::top(look.radius)))
        });
    let name = one_line(option.name(), look.font, look.sized(SMALL), look.line())
        .color(look.text)
        .fills();
    let card = button(column![preview, container(name).padding([5, 9])])
        .padding(0)
        .width(Length::Fill)
        .clip(true)
        .on_press(option.apply())
        .style(theme_card_style(look));
    outlined(look, framed(look, card), is_chosen)
}

fn color_rows<'a>(state: &AppState, look: Look) -> Vec<PreferenceRow<'a>> {
    let Some(scene) = chosen_scene(state) else {
        return Vec::new();
    };
    let typed = state.animation_colors();
    let defaults = theme_colors_for(state, scene);
    let names = scene.light_names();
    let anything_typed = typed.iter().any(|color| !color.is_empty());

    names
        .iter()
        .enumerate()
        .map(|(index, &name)| {
            let text = typed.get(index).cloned().unwrap_or_default();
            let input = color_input(look, &text, defaults[index], move |text| {
                Message::Settings(SettingsMessage::AnimationColorEdited(index, text))
            });
            let mut color_row =
                preference_row(look, format!("Animation colour: {name}")).suffix(input);
            if index == 0 {
                color_row =
                    color_row.subtitle("Leave empty for the theme's colour. Use #rrggbb or rgb(…)");
                if anything_typed {
                    color_row = color_row.suffix(icon_button(
                        look,
                        Symbol::Clear,
                        "Use the theme's colours",
                        Some(act(|state| state.set_animation_colors(Vec::new()))),
                    ));
                }
            }
            color_row
        })
        .collect()
}
