use super::imported_theme::hex;
use super::palette::{ThreeColors, matched_colors};
use super::style::Look;
use crate::state::{AppState, ColorChoice, EditedNumber, Theme};
use iced::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Background,
    Panels,
    Accent,
}

impl Slot {
    pub const ALL: [Self; 3] = [Self::Background, Self::Panels, Self::Accent];

    pub fn name(self) -> &'static str {
        match self {
            Self::Background => "Background",
            Self::Panels => "Panels",
            Self::Accent => "Accent",
        }
    }

    pub fn of(self, colors: ThreeColors) -> Color {
        match self {
            Self::Background => colors.background,
            Self::Panels => colors.panels,
            Self::Accent => colors.accent,
        }
    }

    pub fn put(self, colors: ThreeColors, color: Color) -> ThreeColors {
        match self {
            Self::Background => ThreeColors {
                background: color,
                ..colors
            },
            Self::Panels => ThreeColors {
                panels: color,
                ..colors
            },
            Self::Accent => ThreeColors {
                accent: color,
                ..colors
            },
        }
    }

    pub fn typed(self, state: &AppState) -> String {
        match self {
            Self::Background => state.background_color(),
            Self::Panels => state.panel_color(),
            Self::Accent => state.accent_color(),
        }
    }

    fn set_typed(self, state: &AppState, text: &str) {
        match self {
            Self::Background => state.set_background_color(text),
            Self::Panels => state.set_panel_color(text),
            Self::Accent => state.set_accent_color(text),
        }
    }
}

fn present(state: &AppState) -> ColorChoice {
    ColorChoice {
        background: state.background_color(),
        panels: state.panel_color(),
        accent: state.accent_color(),
        is_adaptive: state.adaptive(),
        theme: state.theme(),
        imported_theme: state.imported_theme(),
        follows_system: state.theme_follows_system(),
    }
}

fn remember(state: &AppState, typing_in: Option<&'static str>) {
    if typing_in.is_none() {
        state.set_edited_number(EditedNumber::None);
    }
    state.set_color_history(state.color_history().with(present(state), typing_in));
}

pub fn undo(state: &AppState) {
    let (history, latest) = state.color_history().without_latest();
    state.set_color_history(history);
    state.set_edited_number(EditedNumber::None);
    if let Some(before) = latest {
        state.set_background_color(before.background);
        state.set_panel_color(before.panels);
        state.set_accent_color(before.accent);
        state.set_adaptive(before.is_adaptive);
        state.set_theme(before.theme);
        state.set_imported_theme(before.imported_theme);
        state.set_theme_follows_system(before.follows_system);
        use_theme_of_the_hour(state);
    }
}

pub fn change(state: &AppState, changed: impl FnOnce(ThreeColors) -> ThreeColors) {
    let colors = changed(ThreeColors::chosen(state));
    remember(state, None);
    write(state, colors);
    state.set_adaptive(false);
}

pub fn type_color(state: &AppState, slot: Slot, text: &str) {
    let colors = ThreeColors::chosen(state);
    remember(state, Some(slot.name()));
    let shows_game_colors = matched_colors(state, Look::of_theme(state).dark).is_some();
    if state.adaptive() {
        if shows_game_colors {
            write(state, colors);
        }
        state.set_adaptive(false);
    }
    slot.set_typed(state, text.trim());
}

fn write(state: &AppState, colors: ThreeColors) {
    for slot in Slot::ALL {
        slot.set_typed(state, &hex(slot.of(colors)));
    }
}

fn clear(state: &AppState) {
    for slot in Slot::ALL {
        slot.set_typed(state, "");
    }
}

pub fn put_back(state: &AppState, properties: &[&str]) {
    remember(state, None);
    state.put_back(properties);
    use_theme_of_the_hour(state);
}

pub fn choose_adaptive(state: &AppState) {
    remember(state, None);
    state.set_adaptive(true);
}

pub fn choose_theme(state: &AppState, theme: Theme) {
    remember(state, None);
    clear(state);
    state.set_adaptive(false);
    state.set_imported_theme("");
    state.set_theme_follows_system(false);
    state.set_theme(theme);
}

pub fn choose_imported_theme(state: &AppState, name: &str) {
    remember(state, None);
    clear(state);
    state.set_adaptive(false);
    state.set_theme_follows_system(false);
    state.set_imported_theme(name);
}

pub fn follow_day_and_night(state: &AppState, follows: bool) {
    remember(state, None);
    state.set_theme_follows_system(follows);
    if follows {
        clear(state);
        state.set_imported_theme("");
        use_theme_of_the_hour(state);
    }
}

pub fn use_theme_of_the_hour(state: &AppState) {
    if state.theme_follows_system() {
        state.set_theme(if state.system_prefers_dark() {
            state.night_theme()
        } else {
            state.day_theme()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::palette::contrast_of;
    use crate::components::palette::shuffled;
    use crate::state::{Art, GameArt, JoinedServer, ServerHistory};
    use iced::widget::image::Handle;

    fn state_with_a_game() -> AppState {
        let state = AppState::default();
        state.set_theme(Theme::Niko);
        let server = JoinedServer {
            job_id: "a".to_owned(),
            address: None,
            location: None,
            joined_at: 1,
        };
        state.set_server_history(
            ServerHistory::default()
                .with_join(1, server)
                .with_universe(1, 7),
        );
        state.set_game_art(GameArt::default().with([(
            7,
            Art {
                cover: Handle::from_rgba(1, 1, vec![0; 4]),
                dark_colors: shuffled(1),
                light_colors: shuffled(2),
                sample: std::sync::Arc::default(),
            },
        )]));
        state
    }

    fn window(state: &AppState) -> Color {
        Look::of(state).window
    }

    #[test]
    fn only_adaptive_follows_the_game_shown() {
        let state = state_with_a_game();
        let niko = Look::of_theme(&state).window;
        assert_eq!(window(&state), niko);
        choose_adaptive(&state);
        assert_eq!(window(&state), shuffled(1).background);
        choose_theme(&state, Theme::Niko);
        assert_eq!(window(&state), niko);
    }

    #[test]
    fn studio_and_games_without_art_use_the_theme_from_before() {
        let state = state_with_a_game();
        choose_adaptive(&state);
        state.set_selected_client(crate::state::Client::Studio);
        assert_eq!(window(&state), Look::of_theme(&state).window);
        state.set_selected_client(crate::state::Client::Player);
        state.set_game_art(GameArt::default());
        assert_eq!(window(&state), Look::of_theme(&state).window);
    }

    #[test]
    fn changing_a_color_keeps_the_others_and_leaves_adaptive() {
        let state = state_with_a_game();
        choose_adaptive(&state);
        type_color(&state, Slot::Accent, "#ff0000");
        assert!(!state.adaptive());
        let colors = ThreeColors::chosen(&state);
        assert_eq!(colors.background, shuffled(1).background);
        assert_eq!(hex(colors.accent), "#ff0000");
    }

    #[test]
    fn undo_restores_exactly_what_was_there() {
        let state = state_with_a_game();
        state.set_accent_color("#4b55d6");
        let before = (present(&state), Look::of(&state));
        change(&state, |_| shuffled(5));
        choose_adaptive(&state);
        choose_theme(&state, Theme::Paper);
        for _ in 0..3 {
            undo(&state);
        }
        assert_eq!((present(&state), Look::of(&state)), before);
        undo(&state);
        assert_eq!(present(&state), before.0);
    }

    #[test]
    fn typing_one_color_is_one_step_back() {
        let state = state_with_a_game();
        let before = present(&state);
        for typed in ["#", "#1", "#123456"] {
            type_color(&state, Slot::Panels, typed);
        }
        undo(&state);
        assert_eq!(present(&state), before);
        assert!(state.color_history().is_empty());
    }

    #[test]
    fn only_the_last_ten_changes_can_be_undone() {
        let state = state_with_a_game();
        for random in 0..15 {
            change(&state, |_| shuffled(random));
        }
        for _ in 0..15 {
            undo(&state);
        }
        assert_eq!(ThreeColors::chosen(&state), shuffled(4));
    }

    #[test]
    fn day_and_night_have_a_theme_each() {
        let state = state_with_a_game();
        state.set_day_theme(Theme::Paper);
        state.set_night_theme(Theme::Ember);
        state.set_system_prefers_dark(true);
        follow_day_and_night(&state, true);
        assert_eq!(state.theme(), Theme::Ember);
        state.set_system_prefers_dark(false);
        use_theme_of_the_hour(&state);
        assert_eq!(state.theme(), Theme::Paper);
        follow_day_and_night(&state, false);
        state.set_system_prefers_dark(true);
        use_theme_of_the_hour(&state);
        assert_eq!(state.theme(), Theme::Paper);
    }

    #[test]
    fn a_typed_accent_can_be_read_too() {
        let state = AppState::default();
        choose_theme(&state, Theme::GridDark);
        for accent in ["#ff8000", "#201060", "#ffffff", "#808080"] {
            type_color(&state, Slot::Accent, accent);
            let look = Look::of(&state);
            let on_accent = contrast_of(look.on_accent, look.accent);
            assert!(on_accent >= 4.5, "{accent}: {on_accent}");
            assert!(
                contrast_of(look.accent_text, look.window) >= 4.5,
                "{accent}"
            );
        }
    }

    #[test]
    fn undo_in_the_evening_shows_the_evening_theme() {
        let state = AppState::default();
        state.set_day_theme(Theme::Paper);
        state.set_night_theme(Theme::Niko);
        state.set_system_prefers_dark(false);
        follow_day_and_night(&state, true);
        choose_theme(&state, Theme::Ember);
        state.set_system_prefers_dark(true);
        undo(&state);
        assert_eq!(state.theme(), Theme::Niko);
    }

    #[test]
    fn undo_also_undoes_the_text_being_typed() {
        let state = AppState::default();
        state.set_edited_number(EditedNumber::Typed(
            "Accent".to_owned(),
            "#ff0000".to_owned(),
        ));
        type_color(&state, Slot::Accent, "#ff0000");
        assert_ne!(state.edited_number(), EditedNumber::None);
        undo(&state);
        assert_eq!(state.edited_number(), EditedNumber::None);
    }
}
