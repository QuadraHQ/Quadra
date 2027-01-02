use super::moment::{Moment, moment_of};
use crate::backend::{self, playing};
use crate::components::buttons::{symbol_button, text_button};
use crate::components::game_names::{city_of, running_game, shown_name};
use crate::components::logs_dialog::logs_dialog;
use crate::components::play_action::{PlayAction, can_join};
use crate::components::roblox_edition_choice::roblox_edition_choice;
use crate::i18n::tr;
use crate::state::{AppState, Client, Game, NextGame, Session};
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const PLAY_ICON: &str = "media-playback-start-symbolic";
const STOP_ICON: &str = "media-playback-stop-symbolic";
const AGAIN_ICON: &str = "view-refresh-symbolic";
const LOGS_ICON: &str = "utilities-terminal-symbolic";
const PROGRESS_WIDTH: i32 = 260;

#[derive(Clone, PartialEq)]
enum Situation {
    WithGame {
        game: Game,
        moment: Moment,
        can_join: bool,
        can_start: bool,
        can_cancel: bool,
        can_choose_server: bool,
    },
    WithoutGame {
        client: Client,
        action: PlayAction,
        is_available: bool,
    },
    Downloading,
}

#[derive(Clone)]
pub struct HeroButtons {
    pub widget: adw::WrapBox,
    edition: gtk::DropDown,
    progress: gtk::ProgressBar,
    shown: Rc<RefCell<Option<Situation>>>,
}

impl HeroButtons {
    pub fn new(state: &AppState) -> Self {
        let widget = adw::WrapBox::builder()
            .child_spacing(10)
            .line_spacing(10)
            .align(0.0)
            .build();
        let edition = roblox_edition_choice(state);
        widget.append(&edition);
        Self {
            widget,
            edition,
            progress: gtk::ProgressBar::builder()
                .show_text(true)
                .width_request(PROGRESS_WIDTH)
                .valign(gtk::Align::Center)
                .build(),
            shown: Rc::default(),
        }
    }

    pub fn show(&self, state: &AppState, game: Option<&Game>) {
        let situation = situation_of(state, game);
        self.progress.set_fraction(state.task_progress());
        self.show_edition(state, &situation);
        if self.shown.borrow().as_ref() == Some(&situation) {
            return;
        }
        for button in self.buttons_around_edition() {
            self.widget.remove(&button);
        }
        match &situation {
            Situation::Downloading => self.widget.prepend(&self.progress),
            Situation::WithoutGame { action, .. } => {
                let label = match action {
                    PlayAction::Play(Client::Player) => tr!("Open Roblox"),
                    _ => action.label(),
                };
                self.widget
                    .prepend(&play_action_button(state, *action, label));
            }
            Situation::WithGame {
                game,
                moment,
                can_join,
                can_start,
                can_cancel,
                ..
            } => {
                let buttons = Buttons {
                    state,
                    game,
                    can_join: *can_join,
                };
                let mut buttons = buttons
                    .for_moment(moment, *can_start, *can_cancel)
                    .into_iter();
                if let Some(main) = buttons.next() {
                    self.widget.prepend(&main);
                }
                for button in buttons {
                    self.widget.append(&button);
                }
            }
        }
        let logs_button = logs_button(state);
        if matches!(situation, Situation::WithGame { .. }) {
            logs_button.add_css_class("on-picture-button");
        }
        self.widget.append(&logs_button);
        self.shown.replace(Some(situation));
    }

    fn buttons_around_edition(&self) -> Vec<gtk::Widget> {
        std::iter::successors(self.widget.first_child(), WidgetExt::next_sibling)
            .filter(|child| child != self.edition.upcast_ref::<gtk::Widget>())
            .collect()
    }

    fn show_edition(&self, state: &AppState, situation: &Situation) {
        let starts_roblox = match situation {
            Situation::WithGame { .. } => true,
            Situation::WithoutGame { client, .. } => *client == Client::Player,
            Situation::Downloading => false,
        };
        self.edition
            .set_visible(starts_roblox && state.session(Client::Player) == Session::Closed);
        self.edition.set_sensitive(!state.busy());
        if matches!(situation, Situation::WithGame { .. }) {
            self.edition.add_css_class("on-picture-button");
        } else {
            self.edition.remove_css_class("on-picture-button");
        }
    }
}

fn situation_of(state: &AppState, game: Option<&Game>) -> Situation {
    let client = state.selected_client();
    let action = PlayAction::for_client(state, client);
    let is_installing = matches!(action, PlayAction::Install(_));
    if is_installing && state.busy() && state.task_progress() > 0.0 {
        return Situation::Downloading;
    }
    match game {
        Some(game) => Situation::WithGame {
            game: game.clone(),
            moment: moment_of(state, game),
            can_join: can_join(state),
            can_start: state.can_start(Client::Player),
            can_cancel: state.can_cancel_start(),
            can_choose_server: state.can_choose_server(),
        },
        None => Situation::WithoutGame {
            client,
            action,
            is_available: action.is_available(state),
        },
    }
}

fn main_button(icon: &str, label: &str, is_suggested: bool) -> gtk::Button {
    let button = symbol_button(icon, label);
    button.add_css_class("main-action");
    if is_suggested {
        button.add_css_class("suggested-action");
    }
    button
}

fn play_action_button(state: &AppState, action: PlayAction, label: &str) -> gtk::Button {
    let is_stop = matches!(action, PlayAction::Stop(_) | PlayAction::Stopping);
    let button = main_button(action.icon_name(), label, !is_stop);
    button.set_sensitive(action.is_available(state));
    button.set_tooltip_text(action.explanation_when_unavailable(state));
    when_clicked(&button, state, move |state, _| action.perform(state));
    button
}

fn when_clicked(
    button: &gtk::Button,
    state: &AppState,
    perform: impl Fn(&AppState, &gtk::Button) + 'static,
) {
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| perform(&state, button)
    ));
}

struct Buttons<'a> {
    state: &'a AppState,
    game: &'a Game,
    can_join: bool,
}

impl Buttons<'_> {
    fn for_moment(&self, moment: &Moment, can_start: bool, can_cancel: bool) -> Vec<gtk::Button> {
        match moment {
            Moment::NotInstalled => vec![self.play_action()],
            Moment::Idle if !can_start => vec![self.play_action()],
            Moment::Idle => std::iter::once(self.start(PLAY_ICON, tr!("Play")))
                .chain(self.rejoin())
                .collect(),
            Moment::Opening => vec![waiting(PLAY_ICON, tr!("Opening…")), self.cancel(can_cancel)],
            Moment::Playing => vec![self.stop(main_button(STOP_ICON, tr!("Stop"), false))],
            Moment::Stopping => vec![waiting(STOP_ICON, tr!("Stopping…"))],
            Moment::PlayingAnother(other) => vec![
                self.start(PLAY_ICON, tr!("Switch to this game")),
                match other {
                    Some(other) => self.back_to(other),
                    None => self.stop(on_picture(symbol_button(STOP_ICON, tr!("Stop")))),
                },
            ],
            Moment::Asked { is_answerable } => self.answers(*is_answerable),
            Moment::Failed(_) => vec![self.start(AGAIN_ICON, tr!("Try again"))],
        }
    }

    fn play_action(&self) -> gtk::Button {
        let action = PlayAction::for_client(self.state, Client::Player);
        play_action_button(self.state, action, action.label())
    }

    fn start(&self, icon: &str, label: &str) -> gtk::Button {
        let button = main_button(icon, label, true);
        button.set_sensitive(self.can_join);
        let place_id = self.game.latest_place();
        when_clicked(&button, self.state, move |state, _| {
            backend::play_game(state, NextGame::any_server(place_id));
        });
        button
    }

    fn rejoin(&self) -> Option<gtk::Button> {
        let (label, next) = rejoin(self.game).filter(|_| self.state.can_choose_server())?;
        let button = on_picture(symbol_button(AGAIN_ICON, &label));
        button.set_sensitive(self.can_join);
        when_clicked(&button, self.state, move |state, _| {
            backend::play_game(state, next.clone());
        });
        Some(button)
    }

    fn stop(&self, button: gtk::Button) -> gtk::Button {
        when_clicked(&button, self.state, |state, _| {
            backend::stop(state, Client::Player)
        });
        button
    }

    fn cancel(&self, can_cancel: bool) -> gtk::Button {
        let button = on_picture(symbol_button("window-close-symbolic", tr!("Cancel")));
        button.set_sensitive(can_cancel);
        when_clicked(&button, self.state, |state, _| playing::cancel_start(state));
        button
    }

    fn back_to(&self, other: &Game) -> gtk::Button {
        let button = on_picture(text_button(&tr!(
            "Back to {game}",
            game = shown_name(other)
        )));
        let place_id = other.latest_place();
        when_clicked(&button, self.state, move |state, _| {
            state.pick_game(place_id);
        });
        button
    }

    fn answers(&self, is_answerable: bool) -> Vec<gtk::Button> {
        let stay = on_picture(text_button(tr!("Stay")));
        stay.set_sensitive(is_answerable);
        when_clicked(&stay, self.state, |state, _| playing::stay(state));
        let is_same = running_game(self.state).is_some_and(|it| it.id() == self.game.id());
        let label = if is_same {
            tr!("Rejoin")
        } else {
            tr!("Leave and play")
        };
        let leave = main_button(PLAY_ICON, label, true);
        leave.set_sensitive(is_answerable && self.can_join);
        when_clicked(&leave, self.state, |state, _| {
            playing::leave_and_play(state);
        });
        vec![stay, leave]
    }
}

fn logs_button(state: &AppState) -> gtk::Button {
    let button = symbol_button(LOGS_ICON, tr!("Show logs"));
    button.add_css_class("beside-main-action");
    when_clicked(&button, state, |state, button| {
        logs_dialog(state, state.selected_client()).present(Some(button));
    });
    button
}

fn waiting(icon: &str, label: &str) -> gtk::Button {
    let button = main_button(icon, label, true);
    button.set_sensitive(false);
    button
}

fn on_picture(button: gtk::Button) -> gtk::Button {
    button.add_css_class("on-picture-button");
    button.add_css_class("beside-main-action");
    button
}

fn rejoin(game: &Game) -> Option<(String, NextGame)> {
    let (place_id, server) = game.servers.first()?;
    if server.job_id.is_empty() {
        return None;
    }
    let label = match city_of(server) {
        Some(city) => tr!("Rejoin {city}", city = city),
        None => tr!("Rejoin last server").to_owned(),
    };
    Some((label, NextGame::server(*place_id, server.job_id.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{JoinedServer, ServerHistory};

    #[test]
    fn rejoining_names_the_place_and_needs_a_server() {
        let label = |job_id: &str, location: Option<&str>| {
            let server = JoinedServer {
                job_id: job_id.to_owned(),
                address: None,
                location: location.map(str::to_owned),
                joined_at: 0,
            };
            let game = ServerHistory::default()
                .with_join(1, server)
                .games()
                .remove(0);
            rejoin(&game).map(|(label, _)| label)
        };
        assert_eq!(
            label("a", Some("Frankfurt, Hesse, DE")).as_deref(),
            Some("Rejoin Frankfurt")
        );
        assert_eq!(label("a", None).as_deref(), Some("Rejoin last server"));
        assert_eq!(label("", None), None);
    }
}
