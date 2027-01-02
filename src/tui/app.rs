use super::input::{Outcome, TextInput};
use super::lists::{self, EXPORT_FILE_NAME};
use super::log_buffer::LogBuffer;
use super::logo::SECONDS_PER_TURN;
use super::palette::Palette;
use super::rows::{self, Apply, CommandToRun, Count, Notices, Page, Perform, Row, Run, Selection};
use super::sections::{self, Category};
use super::servers::{self, ExpandedGames};
use super::targets::{self, launch_problem};
use super::ui::{InputView, ListView, Look, RowKind, RowView, Screen, Task, View};
use crate::backend::{self, LaunchRequest};
use crate::components::play_action::PlayAction;
use crate::i18n::tr;
use crate::state::{
    AppState, Choice, Client, NextGame, Runtime, Session, TUI_ANIMATION_SPEED_STEP,
    TUI_ANIMATION_SPEEDS, TuiAccent,
};
use crate::utils::format_playtime;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

const PAGE_SCROLL: usize = 10;
const PERCENT: f32 = 100.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HomeAction {
    PlayOrStop(Client),
    JoinLink,
    JoinPlace,
    StudioTarget,
}

enum Modal {
    Input { input: TextInput, apply: Apply },
    Confirm { message: String, perform: Perform },
}

#[derive(Default, Debug, PartialEq)]
pub struct Start {
    pub screen: Option<Screen>,
    pub category: Option<Category>,
    pub page: Option<Page>,
}

impl Start {
    pub fn parse(arguments: &[String]) -> Result<Self, String> {
        let mut start = Self::default();
        let mut index = 0;
        while index < arguments.len() {
            let argument = arguments[index].as_str();
            index += 1;
            if matches!(argument, "tui" | "--tui") {
                continue;
            }
            if !matches!(argument, "--screen" | "--category" | "--page") {
                return Err(tr!("unknown option {argument}", argument = argument));
            }
            let name = arguments
                .get(index)
                .ok_or_else(|| tr!("{argument} needs a value", argument = argument))?
                .as_str();
            index += 1;
            let unknown = || {
                tr!(
                    "no {argument} called {name}",
                    argument = &argument[2..],
                    name = name
                )
            };
            match argument {
                "--screen" => {
                    start.screen = Some(
                        Screen::ALL
                            .into_iter()
                            .find(|screen| screen.title() == name)
                            .ok_or_else(unknown)?,
                    );
                }
                "--category" => {
                    start.category = Some(
                        Category::ALL
                            .into_iter()
                            .find(|category| category.title() == name)
                            .ok_or_else(unknown)?,
                    );
                }
                _ => {
                    start.page = Some(
                        Page::ALL
                            .into_iter()
                            .find(|page| page.name() == name)
                            .ok_or_else(unknown)?,
                    );
                }
            }
        }
        Ok(start)
    }
}

pub fn is_interrupt(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c')
}

pub struct App {
    state: AppState,
    screen: Screen,
    home_selection: usize,
    category: Category,
    selections: [Selection; Category::ALL.len()],
    appearance_selection: Selection,
    servers_selection: Selection,
    expanded_games: ExpandedGames,
    page: Option<(Page, usize)>,
    modal: Option<Modal>,
    logs: HashMap<Client, Rc<RefCell<LogBuffer>>>,
    shown_log: Client,
    log_offset: usize,
    angle: f32,
    notices: Notices,
    running_clients: Vec<Client>,
    quit: bool,
}

impl App {
    pub fn new(state: &AppState, start: Start) -> Self {
        let logs = HashMap::from(Client::ALL.map(|client| {
            let mut log = LogBuffer::default();
            log.push(&state.log(client));
            (client, Rc::new(RefCell::new(log)))
        }));
        let appended = logs.clone();
        state.connect_log_appended(move |_, client, text| {
            appended[&client].borrow_mut().push(text);
        });
        let cleared = logs.clone();
        state.connect_log_cleared(move |_, client| cleared[&client].borrow_mut().clear());

        let mut app = Self {
            state: state.clone(),
            screen: Screen::Home,
            home_selection: 0,
            category: Category::General,
            selections: Default::default(),
            appearance_selection: Selection::default(),
            servers_selection: Selection::default(),
            expanded_games: ExpandedGames::default(),
            page: None,
            modal: None,
            logs,
            shown_log: Client::default(),
            log_offset: 0,
            angle: 0.0,
            notices: Notices::default(),
            running_clients: Vec::new(),
            quit: false,
        };
        if let Some(screen) = start.screen {
            app.screen = screen;
        }
        if let Some(category) = start.category {
            app.category = category;
        }
        if let Some(page) = start.page {
            app.screen = Screen::Settings;
            app.page = Some((page, 0));
        }
        app.show(app.screen);
        app
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn is_animating(&self) -> bool {
        self.state.tui_animation() && self.screen == Screen::Home && self.logo_is_shown()
    }

    fn logo_is_shown(&self) -> bool {
        self.state.tui_show_logo() && !self.state.tui_compact()
    }

    pub fn log(&self) -> Rc<RefCell<LogBuffer>> {
        self.logs[&self.shown_log].clone()
    }

    pub fn advance(&mut self, elapsed: Duration) {
        self.angle = if self.state.tui_animation() {
            let speed = self.state.tui_animation_speed() as f32 / PERCENT;
            (self.angle + elapsed.as_secs_f32() / SECONDS_PER_TURN * TAU * speed) % TAU
        } else {
            0.0
        };

        let running_clients = self.running_clients();
        let started = running_clients
            .iter()
            .find(|client| !self.running_clients.contains(client));
        if let Some(&client) = started {
            self.screen = Screen::Log;
            self.show_log(client);
            self.page = None;
            self.modal = None;
        }
        self.running_clients = running_clients;
    }

    fn running_clients(&self) -> Vec<Client> {
        Client::ALL
            .into_iter()
            .filter(|client| self.state.is_running(*client))
            .collect()
    }

    fn show_log(&mut self, client: Client) {
        self.shown_log = client;
        self.log_offset = 0;
    }

    fn home_actions(&self) -> Vec<(HomeAction, String)> {
        let mut actions: Vec<(HomeAction, String)> = Client::ALL
            .into_iter()
            .map(|client| {
                let verb = match PlayAction::for_client(&self.state, client) {
                    PlayAction::Install(_) => tr!("install"),
                    PlayAction::Play(Client::Player) => tr!("play"),
                    PlayAction::Play(Client::Studio) => tr!("open"),
                    PlayAction::Opening => tr!("opening"),
                    PlayAction::Stop(_) => tr!("stop"),
                    PlayAction::Stopping => tr!("stopping"),
                };
                (
                    HomeAction::PlayOrStop(client),
                    format!("{verb} {}", client.name()),
                )
            })
            .collect();
        actions.push((
            HomeAction::JoinLink,
            tr!("join with a roblox link").to_owned(),
        ));
        actions.push((
            HomeAction::JoinPlace,
            tr!("join a game by place id or link").to_owned(),
        ));
        actions.push((
            HomeAction::StudioTarget,
            tr!("open a studio link or place file").to_owned(),
        ));
        actions
    }

    fn status(&self) -> String {
        let sessions: Vec<String> = Client::ALL
            .into_iter()
            .filter_map(|client| {
                let activity = match self.state.session(client) {
                    Session::Closed => return None,
                    Session::Opening => tr!("opening"),
                    Session::Open => tr!("running"),
                    Session::Stopping => tr!("stopping"),
                };
                Some(format!("{activity} {}", client.name()))
            })
            .collect();
        if !sessions.is_empty() {
            sessions.join(", ")
        } else if self.state.busy() {
            tr!("working").to_owned()
        } else {
            tr!("ready").to_owned()
        }
    }

    fn facts(&self) -> Vec<(String, String)> {
        let installed = |client: Client| {
            if self.state.is_installed(client) {
                self.state.version_of(client)
            } else {
                tr!("not installed").to_owned()
            }
        };
        let mut facts = vec![
            (tr!("status").to_owned(), self.status()),
            match self.state.runtime() {
                Runtime::Rosemary => (tr!("runner").to_owned(), self.state.runner()),
                Runtime::Tetra => (tr!("runtime").to_owned(), Runtime::Tetra.label().to_owned()),
            },
            (
                tr!("prefix").to_owned(),
                crate::i18n::built_in(&self.state.prefix()).to_owned(),
            ),
            (tr!("roblox").to_owned(), installed(Client::Player)),
            (tr!("studio").to_owned(), installed(Client::Studio)),
        ];
        let playtime = self.state.playtime_seconds();
        if self.state.show_playtime() && playtime > 0 {
            facts.push((tr!("played").to_owned(), format_playtime(playtime)));
        }
        facts
            .into_iter()
            .map(|(label, value)| (label, value.to_lowercase()))
            .collect()
    }

    fn notice(&self) -> Option<String> {
        let error = self.state.error_message();
        let current = self.notices.current();
        let text = if error.is_empty() { &current } else { &error };
        (!text.is_empty()).then(|| text.to_lowercase())
    }

    fn appearance_rows(&self) -> Vec<Row> {
        let state = &self.state;
        vec![
            rows::toggle(state, tr!("transparent background"), "tui-transparent")
                .hint(tr!("transparent uses your terminal's own background")),
            rows::choice::<TuiAccent>(state, tr!("accent"), "tui-accent"),
            rows::toggle(state, tr!("animate the logo"), "tui-animation"),
            rows::number(
                state,
                tr!("animation speed"),
                "tui-animation-speed",
                Count {
                    range: TUI_ANIMATION_SPEEDS,
                    step: TUI_ANIMATION_SPEED_STEP,
                    zero_means: "",
                    suffix: "%",
                },
            ),
            rows::toggle(state, tr!("compact layout"), "tui-compact"),
            rows::toggle(state, tr!("show the logo"), "tui-show-logo"),
            rows::toggle(state, tr!("rounded borders"), "tui-rounded-borders"),
        ]
    }

    fn current_rows(&self) -> Vec<Row> {
        match self.screen {
            Screen::Appearance => self.appearance_rows(),
            Screen::Servers => servers::rows(&self.state, &self.expanded_games),
            _ => sections::rows(&self.state, self.category),
        }
    }

    fn selection(&self, rows: &[Row]) -> usize {
        let selection = match self.screen {
            Screen::Appearance => &self.appearance_selection,
            Screen::Servers => &self.servers_selection,
            _ => &self.selections[self.category.index()],
        };
        selection.index_in(rows)
    }

    fn select(&mut self, rows: &[Row], index: usize) {
        let selection = Selection::at(rows, index);
        match self.screen {
            Screen::Appearance => self.appearance_selection = selection,
            Screen::Servers => self.servers_selection = selection,
            _ => self.selections[self.category.index()] = selection,
        }
    }

    fn select_first_row(&mut self) {
        let rows = self.current_rows();
        let selected = self.selection(&rows);
        if rows.get(selected).is_none_or(|row| !row.is_selectable()) {
            self.select(&rows, rows::first_selectable(&rows));
        }
    }

    fn page_entries(&self) -> Option<(Page, Vec<lists::Entry>, usize)> {
        let (page, selection) = self.page?;
        let entries = lists::entries(&self.state, page);
        let selection = selection.min(entries.len().saturating_sub(1));
        Some((page, entries, selection))
    }

    pub fn view<'a>(&'a self, log: &'a [String]) -> View<'a> {
        let state = &self.state;
        let on_rows_screen = matches!(
            self.screen,
            Screen::Servers | Screen::Settings | Screen::Appearance
        );
        let rows = if on_rows_screen && self.page.is_none() {
            self.current_rows()
        } else {
            Vec::new()
        };
        let selected = match self.screen {
            Screen::Home => self.home_selection.min(self.home_actions().len() - 1),
            _ => self.selection(&rows).min(rows.len().saturating_sub(1)),
        };
        let hint = rows
            .get(selected)
            .map(|row| row.hint.clone())
            .unwrap_or_default();
        let visible = sections::visible(state);

        View {
            look: Look {
                palette: Palette::new(state.tui_accent(), state.tui_transparent()),
                compact: state.tui_compact(),
                rounded: state.tui_rounded_borders(),
                show_logo: state.tui_show_logo(),
            },
            screen: self.screen,
            angle: self.angle,
            entries: self
                .home_actions()
                .into_iter()
                .map(|(_, label)| label.to_lowercase())
                .collect(),
            facts: self.facts(),
            task: state.busy().then(|| Task {
                description: state.task_description().to_lowercase(),
                fraction: state.task_progress(),
            }),
            categories: if self.screen == Screen::Settings && self.page.is_none() {
                visible
                    .iter()
                    .map(|c| crate::i18n::translate(c.title()).to_owned())
                    .collect()
            } else {
                Vec::new()
            },
            category: visible
                .iter()
                .position(|category| *category == self.category)
                .unwrap_or(0),
            rows: rows
                .iter()
                .map(|row| RowView {
                    label: row.label.clone(),
                    value: row.value.clone(),
                    kind: if row.header {
                        RowKind::Header
                    } else if row.enabled {
                        RowKind::Item
                    } else {
                        RowKind::Disabled
                    },
                })
                .collect(),
            selected,
            list: self.list_view(),
            log,
            log_title: tr!("{name} log", name = self.shown_log.name()).to_lowercase(),
            log_offset: self.log_offset,
            input: match &self.modal {
                Some(Modal::Input { input, .. }) => Some(InputView {
                    prompt: input.prompt.clone(),
                    text: input.text(),
                    cursor: input.cursor(),
                    error: input.error.clone(),
                }),
                _ => None,
            },
            confirm: match &self.modal {
                Some(Modal::Confirm { message, .. }) => Some(message.clone()),
                _ => None,
            },
            notice: self.notice(),
            hint,
            help: self.help(),
        }
    }

    fn list_view(&self) -> Option<ListView> {
        let (page, entries, selected) = self.page_entries()?;
        Some(ListView {
            title: crate::i18n::translate(page.title()).to_owned(),
            entries: entries.into_iter().map(|entry| entry.text).collect(),
            selected,
        })
    }

    fn help(&self) -> String {
        if self.notice().is_some() {
            return tr!("esc dismiss the notice").to_owned();
        }
        match &self.modal {
            Some(Modal::Input { .. }) => {
                return tr!("type, left/right move, enter confirm, esc cancel").to_owned();
            }
            Some(Modal::Confirm { .. }) => return tr!("y confirm   n cancel").to_owned(),
            None => {}
        }
        if let Some((page, ..)) = self.page {
            return if page.is_environment() {
                tr!("a add   e edit   d delete   space enable or disable   esc back").to_owned()
            } else {
                tr!("a add   e edit   d delete   space flip   i import   x export   esc back")
                    .to_owned()
            };
        }
        let common = tr!("tab next screen   1-5 jump   q quit");
        let screen = match self.screen {
            Screen::Home => tr!("up/down choose   enter start   s stop"),
            Screen::Servers => tr!("up/down choose   enter join   left/right hide or show servers"),
            Screen::Settings if self.category == Category::Rosemary => {
                tr!(
                    "up/down choose   left/right change   enter install, use or edit   d remove   [ ] category"
                )
            }
            Screen::Settings => {
                tr!("up/down choose   left/right change   enter edit   [ ] category")
            }
            Screen::Appearance => tr!("up/down choose   left/right change   enter edit"),
            Screen::Log => {
                tr!(
                    "left/right switch log   up/down scroll   pgup/pgdn page   home top   end latest   c clear"
                )
            }
        };
        format!("{screen}   {common}")
    }

    pub fn take_command_to_run(&self) -> Option<CommandToRun> {
        self.notices.take_command()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if is_interrupt(key) {
            self.quit = true;
            return;
        }
        if self.notice().is_some() {
            if matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
                self.state.set_error_message("");
                self.notices.clear();
            }
            return;
        }
        if self.modal.is_some() {
            self.handle_modal_key(key);
            return;
        }
        if self.page.is_some() {
            self.handle_page_key(key.code);
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.try_to_quit(),
            KeyCode::Tab => self.move_screen(1),
            KeyCode::BackTab => self.move_screen(-1),
            KeyCode::Char(digit @ '1'..='5') => {
                self.show(Screen::ALL[digit as usize - '1' as usize]);
            }
            _ => match self.screen {
                Screen::Home => self.handle_home_key(key.code),
                Screen::Servers | Screen::Settings | Screen::Appearance => {
                    self.handle_rows_key(key.code);
                }
                Screen::Log => self.handle_log_key(key.code),
            },
        }
    }

    fn show(&mut self, screen: Screen) {
        self.screen = screen;
        match screen {
            Screen::Settings => self.refresh_category(),
            Screen::Servers => self.select_first_row(),
            Screen::Home | Screen::Appearance | Screen::Log => {}
        }
    }

    fn refresh_category(&mut self) {
        match self.category {
            Category::General | Category::Roblox => backend::reload_roblox_settings(&self.state),
            Category::Rosemary => backend::load_rosemary_releases(&self.state),
            _ => {}
        }
        self.select_first_row();
    }

    fn handle_modal_key(&mut self, key: KeyEvent) {
        let Some(modal) = self.modal.take() else {
            return;
        };
        match modal {
            Modal::Input { mut input, apply } => match input.handle(key) {
                Outcome::Editing => self.modal = Some(Modal::Input { input, apply }),
                Outcome::Cancel => {}
                Outcome::Submit => match apply(&self.state, &self.notices, &input.text()) {
                    Ok(()) => {}
                    Err(error) => {
                        input.error = Some(error);
                        self.modal = Some(Modal::Input { input, apply });
                    }
                },
            },
            Modal::Confirm { message, perform } => match key.code {
                KeyCode::Char('y') => perform(&self.state, &self.notices),
                KeyCode::Char('n') | KeyCode::Esc => {}
                _ => self.modal = Some(Modal::Confirm { message, perform }),
            },
        }
    }

    fn ask(&mut self, prompt: &str, initial: &str, apply: Apply) {
        self.modal = Some(Modal::Input {
            input: TextInput::new(prompt, initial),
            apply,
        });
    }

    fn try_to_quit(&mut self) {
        if self.state.running() {
            self.notices.say(tr!(
                "roblox is still running. stop it first, or press ctrl-c to quit anyway."
            ));
        } else if self.state.busy() {
            self.notices.say(tr!(
                "quadra is still working. wait for it to finish, or press ctrl-c to quit anyway."
            ));
        } else {
            self.quit = true;
        }
    }

    fn move_screen(&mut self, direction: i32) {
        let index = rows::cycled_index(Screen::ALL.len(), Some(self.screen.index()), direction);
        self.show(Screen::ALL[index]);
    }

    fn handle_home_key(&mut self, code: KeyCode) {
        let actions = self.home_actions();
        let selected = self.home_selection.min(actions.len() - 1);
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.home_selection = rows::cycled_index(actions.len(), Some(selected), -1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.home_selection = rows::cycled_index(actions.len(), Some(selected), 1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.run_home_action(actions[selected].0),
            KeyCode::Char('s') => self.stop_from_home(actions[selected].0),
            _ => {}
        }
    }

    fn stop_from_home(&mut self, selected: HomeAction) {
        let running = self.running_clients();
        match (selected, running.as_slice()) {
            (HomeAction::PlayOrStop(client), _) if running.contains(&client) => {
                backend::stop(&self.state, client);
            }
            (_, []) => {}
            (_, [only]) => backend::stop(&self.state, *only),
            _ => self.notices.say(tr!(
                "roblox and roblox studio are both running. choose the one to stop first."
            )),
        }
    }

    fn play_or_stop(&mut self, client: Client) {
        let action = PlayAction::for_client(&self.state, client);
        if action.is_available(&self.state) {
            action.perform(&self.state);
            return;
        }
        let problem = launch_problem(&self.state, client).or_else(|| {
            action
                .explanation_when_unavailable(&self.state)
                .map(str::to_owned)
        });
        if let Some(problem) = problem {
            self.notices.say(problem);
        }
    }

    fn run_home_action(&mut self, action: HomeAction) {
        match action {
            HomeAction::PlayOrStop(client) => self.play_or_stop(client),
            HomeAction::JoinLink => self.ask_to_launch(
                Client::Player,
                tr!("roblox link, like roblox://placeid=920587237"),
                Rc::new(|state, _, text| {
                    let link = targets::roblox_link(text)?;
                    backend::launch(state, LaunchRequest::Roblox { link: Some(link) });
                    Ok(())
                }),
            ),
            HomeAction::JoinPlace => self.ask_to_launch(
                Client::Player,
                tr!("place id or roblox.com link of the game"),
                Rc::new(|state, _, text| {
                    backend::play_game(state, NextGame::any_server(targets::place_id(text)?));
                    Ok(())
                }),
            ),
            HomeAction::StudioTarget => self.ask_to_launch(
                Client::Studio,
                tr!("studio link, or the path of a place file"),
                Rc::new(|state, _, text| {
                    let target = targets::studio_target(text)?;
                    backend::launch(state, LaunchRequest::Studio(target));
                    Ok(())
                }),
            ),
        }
    }

    fn ask_to_launch(&mut self, client: Client, prompt: &str, apply: Apply) {
        if let Some(problem) = launch_problem(&self.state, client) {
            self.notices.say(problem);
            return;
        }
        self.ask(prompt, "", apply);
    }

    fn handle_rows_key(&mut self, code: KeyCode) {
        let rows = self.current_rows();
        if rows.is_empty() {
            return;
        }
        let selected = self.selection(&rows).min(rows.len() - 1);
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.select(&rows, rows::next_selectable(&rows, selected, -1));
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.select(&rows, rows::next_selectable(&rows, selected, 1));
            }
            KeyCode::Char('[') => self.move_category(-1),
            KeyCode::Char(']') => self.move_category(1),
            KeyCode::Left | KeyCode::Char('h') => self.adjust(&rows[selected], -1),
            KeyCode::Right | KeyCode::Char('l') => self.adjust(&rows[selected], 1),
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(&rows[selected]),
            KeyCode::Char('d') | KeyCode::Delete => self.remove(&rows[selected]),
            _ => {}
        }
    }

    fn move_category(&mut self, direction: i32) {
        if self.screen != Screen::Settings {
            return;
        }
        let visible = sections::visible(&self.state);
        let position = visible
            .iter()
            .position(|category| *category == self.category);
        self.category = visible[rows::cycled_index(visible.len(), position, direction)];
        self.refresh_category();
    }

    fn adjust(&mut self, row: &Row, direction: i32) {
        if row.enabled
            && let Some(adjust) = &row.adjust
        {
            adjust(&self.state, direction);
            if let Some(perform) = &row.after_adjusting {
                perform(&self.state, &self.notices);
            }
        }
    }

    fn activate(&mut self, row: &Row) {
        if !row.enabled {
            return;
        }
        if let Some(run) = &row.run {
            self.run_or_confirm(run);
        } else if let Some(page) = row.open {
            self.page = Some((page, 0));
        } else if let Some(edit) = &row.edit {
            self.ask(&edit.prompt, &edit.initial, edit.apply.clone());
        } else {
            self.adjust(row, 1);
        }
    }

    fn remove(&mut self, row: &Row) {
        if row.enabled
            && let Some(removal) = &row.removal
        {
            self.run_or_confirm(removal);
        }
    }

    fn run_or_confirm(&mut self, run: &Run) {
        match &run.confirm {
            Some(message) => {
                self.modal = Some(Modal::Confirm {
                    message: message.clone(),
                    perform: run.perform.clone(),
                });
            }
            None => (run.perform)(&self.state, &self.notices),
        }
    }

    fn handle_page_key(&mut self, code: KeyCode) {
        let Some((page, entries, selected)) = self.page_entries() else {
            return;
        };
        let current = entries.get(selected);
        match code {
            KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => {
                self.page = None;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let moved = rows::cycled_index(entries.len(), Some(selected), -1);
                self.page = Some((page, moved));
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let moved = rows::cycled_index(entries.len(), Some(selected), 1);
                self.page = Some((page, moved));
            }
            KeyCode::Char('a') => self.ask(
                &tr!("new entry, {item_prompt}", item_prompt = page.item_prompt()),
                "",
                Rc::new(move |state, _, text| lists::add(state, page, text)),
            ),
            KeyCode::Char('e') | KeyCode::Enter => {
                if let Some(entry) = current {
                    let key = entry.key.clone();
                    self.ask(
                        &tr!("edit, {item}", item = page.item_prompt()),
                        &entry.editable_text,
                        Rc::new(move |state, _, text| {
                            lists::edit(state, page, selected, &key, text)
                        }),
                    );
                }
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(entry) = current {
                    lists::remove(&self.state, page, selected, &entry.key);
                }
            }
            KeyCode::Char(' ') => {
                if let Some(entry) = current {
                    lists::toggle(&self.state, page, selected, &entry.key);
                }
            }
            KeyCode::Char('i') if !page.is_environment() => self.ask(
                tr!("path of a json file to import"),
                "",
                Rc::new(move |state, notices, text| {
                    notices.say(lists::import(state, page, text)?);
                    Ok(())
                }),
            ),
            KeyCode::Char('x') if !page.is_environment() => self.ask(
                tr!("path to save the flags as json"),
                EXPORT_FILE_NAME,
                Rc::new(move |state, notices, text| {
                    notices.say(lists::export(state, page, text)?);
                    Ok(())
                }),
            ),
            _ => {}
        }
    }

    fn handle_log_key(&mut self, code: KeyCode) {
        let length = self.log().borrow().lines().len();
        let furthest = length.saturating_sub(1);
        match code {
            KeyCode::Left | KeyCode::Right | KeyCode::Char('h' | 'l') => {
                self.show_log(match self.shown_log {
                    Client::Player => Client::Studio,
                    Client::Studio => Client::Player,
                });
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.log_offset = (self.log_offset + 1).min(furthest);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.log_offset = self.log_offset.saturating_sub(1);
            }
            KeyCode::PageUp => self.log_offset = (self.log_offset + PAGE_SCROLL).min(furthest),
            KeyCode::PageDown => self.log_offset = self.log_offset.saturating_sub(PAGE_SCROLL),
            KeyCode::Char('g') | KeyCode::Home => self.log_offset = furthest,
            KeyCode::Char('G') | KeyCode::End => self.log_offset = 0,
            KeyCode::Char('c') => {
                self.state.clear_log(self.shown_log);
                self.log_offset = 0;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{EnvironmentVariables, Renderer};
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn app() -> (App, AppState) {
        let state: AppState = glib::Object::new();
        state.set_property("available-runners", vec!["Quadra".to_owned()]);
        (App::new(&state, Start::default()), state)
    }

    fn press(app: &mut App, code: KeyCode) {
        app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
    }

    fn type_text(app: &mut App, text: &str) {
        for character in text.chars() {
            press(app, KeyCode::Char(character));
        }
    }

    fn drawn(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let log = app.log();
        let log = log.borrow();
        terminal
            .draw(|frame| super::super::ui::draw(frame, &app.view(log.lines())))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    fn is_lowercase_outside_the_mcp_command(screen: &str, width: u16) -> bool {
        let characters: Vec<char> = screen.chars().collect();
        characters
            .chunks(usize::from(width))
            .map(String::from_iter)
            .filter(|line| !line.contains("mcp server command"))
            .all(|line| !line.chars().any(char::is_uppercase))
    }

    fn selected_label(app: &App) -> String {
        let rows = app.current_rows();
        rows[app.selection(&rows)].label.clone()
    }

    fn arguments(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn start_options_choose_the_first_screen() {
        let start = Start::parse(&arguments("tui --screen settings --category mods")).unwrap();
        assert_eq!(start.screen, Some(Screen::Settings));
        assert_eq!(start.category, Some(Category::Mods));
        assert_eq!(Start::parse(&arguments("tui")).unwrap(), Start::default());
        let start = Start::parse(&arguments("--page studio-flags")).unwrap();
        assert_eq!(start.page, Some(Page::StudioFlags));
    }

    #[test]
    fn bad_start_options_are_rejected() {
        for bad in [
            "--screen",
            "--screen nowhere",
            "--category x",
            "--page x",
            "--nope",
        ] {
            assert!(Start::parse(&arguments(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn starting_on_a_page_opens_its_list() {
        let state: AppState = glib::Object::new();
        let start = Start {
            page: Some(Page::PlayerEnvironment),
            ..Start::default()
        };
        let app = App::new(&state, start);
        assert_eq!(app.screen, Screen::Settings);
        assert_eq!(
            app.page.map(|(page, _)| page),
            Some(Page::PlayerEnvironment)
        );
    }

    #[test]
    fn tab_and_digits_switch_screens() {
        let (mut app, _) = app();
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.screen, Screen::Servers);
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.screen, Screen::Settings);
        press(&mut app, KeyCode::Char('5'));
        assert_eq!(app.screen, Screen::Log);
        press(&mut app, KeyCode::BackTab);
        assert_eq!(app.screen, Screen::Appearance);
    }

    #[test]
    fn selection_skips_headers_and_arrows_change_values() {
        let (mut app, state) = app();
        press(&mut app, KeyCode::Char('3'));
        assert_ne!(selected_label(&app), "quadra");
        let mut seen = vec![selected_label(&app)];
        for _ in 0..40 {
            press(&mut app, KeyCode::Down);
            seen.push(selected_label(&app));
        }
        assert!(seen.iter().any(|label| label == "renderer"));

        while selected_label(&app) != "renderer" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Right);
        assert_eq!(state.renderer(), Renderer::OpenGl);
        press(&mut app, KeyCode::Left);
        assert_eq!(state.renderer(), Renderer::Metal);
    }

    #[test]
    fn disabled_rows_ignore_changes() {
        let (mut app, state) = app();
        press(&mut app, KeyCode::Char('3'));
        state.set_renderer(Renderer::OpenGl);
        let rows = app.current_rows();
        let presentation_mode = rows
            .iter()
            .position(|row| row.label == "vulkan presentation mode")
            .unwrap();
        app.select(&rows, presentation_mode);
        press(&mut app, KeyCode::Right);
        assert_eq!(
            state.presentation_mode(),
            crate::state::PresentationMode::Default
        );
    }

    #[test]
    fn brackets_move_between_categories_and_advanced_unlocks_more() {
        let (mut app, state) = app();
        app.category = Category::Roblox;
        press(&mut app, KeyCode::Char('3'));
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.category, Category::Mods);
        press(&mut app, KeyCode::Char('['));
        assert_eq!(app.category, Category::Roblox);
        app.category = Category::General;
        press(&mut app, KeyCode::Char('['));
        assert_eq!(app.category, Category::Integration);
        state.set_advanced_settings_visible(true);
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.category, Category::Advanced);
    }

    #[test]
    fn text_rows_open_an_editor_that_saves_on_enter() {
        let (mut app, state) = app();
        press(&mut app, KeyCode::Char('3'));
        while selected_label(&app) != "refresh rate" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        assert!(app.modal.is_some());
        type_text(&mut app, "144");
        press(&mut app, KeyCode::Enter);
        assert!(app.modal.is_none());
        assert_eq!(state.refresh_rate(), 144);
    }

    #[test]
    fn a_rejected_edit_keeps_the_editor_open_with_the_reason() {
        let (mut app, state) = app();
        press(&mut app, KeyCode::Char('3'));
        while selected_label(&app) != "refresh rate" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        type_text(&mut app, "fast");
        press(&mut app, KeyCode::Enter);
        assert!(matches!(&app.modal, Some(Modal::Input { input, .. }) if input.error.is_some()));
        assert_eq!(state.refresh_rate(), 0);
        press(&mut app, KeyCode::Esc);
        assert!(app.modal.is_none());
    }

    #[test]
    fn environment_variables_can_be_added_edited_toggled_and_deleted() {
        let (mut app, state) = app();
        press(&mut app, KeyCode::Char('3'));
        while app.category != Category::Studio {
            press(&mut app, KeyCode::Char('['));
        }
        while selected_label(&app) != "environment variables" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        assert_eq!(
            app.page.map(|(page, _)| page),
            Some(Page::StudioEnvironment)
        );

        press(&mut app, KeyCode::Char('a'));
        type_text(&mut app, "DXVK_HUD=fps");
        press(&mut app, KeyCode::Enter);
        let variables = || {
            state
                .property::<EnvironmentVariables>("studio-environment-variables")
                .0
        };
        assert_eq!(variables().len(), 1);
        assert!(variables()[0].enabled);

        press(&mut app, KeyCode::Char(' '));
        assert!(!variables()[0].enabled);

        press(&mut app, KeyCode::Char('e'));
        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Backspace);
        type_text(&mut app, "full");
        press(&mut app, KeyCode::Enter);
        assert_eq!(variables()[0].value, "full");

        press(&mut app, KeyCode::Char('d'));
        assert!(variables().is_empty());
        press(&mut app, KeyCode::Esc);
        assert!(app.page.is_none());
    }

    #[test]
    fn removing_a_row_waits_for_a_yes() {
        let (mut app, state) = app();
        state.set_available_prefixes(vec![
            "Quadra".to_owned(),
            "Made up by a Quadra test".to_owned(),
        ]);
        state.imp().running.replace(true);
        app.screen = Screen::Settings;
        app.category = Category::Rosemary;
        app.select_first_row();
        while selected_label(&app) != "quadra" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Char('d'));
        assert!(app.modal.is_none());

        press(&mut app, KeyCode::Down);
        assert_eq!(selected_label(&app), "made up by a quadra test");
        for refusal in [KeyCode::Char('n'), KeyCode::Esc] {
            press(&mut app, KeyCode::Char('d'));
            assert!(drawn(&app, 100, 30).contains("delete the prefix made up by a quadra test?"));
            press(&mut app, KeyCode::Enter);
            assert!(app.modal.is_some());
            press(&mut app, refusal);
            assert!(app.modal.is_none());
            assert_eq!(state.error_message(), "");
        }

        press(&mut app, KeyCode::Delete);
        press(&mut app, KeyCode::Char('y'));
        assert!(app.modal.is_none());
        assert!(state.error_message().contains("Close Roblox"));
    }

    #[test]
    fn custom_flags_are_added_through_the_advanced_page() {
        let (mut app, state) = app();
        state.set_advanced_settings_visible(true);
        press(&mut app, KeyCode::Char('3'));
        press(&mut app, KeyCode::Char('['));
        assert_eq!(app.category, Category::Advanced);
        while selected_label(&app) != "custom fastflags" {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('a'));
        type_text(&mut app, "FFlagMine=true");
        press(&mut app, KeyCode::Enter);
        assert!(state.fast_flags().get("FFlagMine").is_some());
        assert!(
            drawn(&app, 100, 30).contains("fflagmine")
                || drawn(&app, 100, 30).contains("FFlagMine")
        );
        press(&mut app, KeyCode::Char(' '));
        assert_eq!(
            state.fast_flags().get("FFlagMine"),
            Some(crate::state::FastFlagValue::Toggle(false))
        );
    }

    #[test]
    fn changing_a_row_can_show_a_command_once() {
        let (mut app, _) = app();
        let command_to_run = CommandToRun {
            reason: "to reach your headset".to_owned(),
            command: "flatpak override --user org.quadrahq.Quadra".to_owned(),
        };
        let shown = command_to_run.clone();
        let row = Row::adjustable("play in vr", "off", |_, _| {})
            .after_adjusting(move |_, notices| notices.show_command(shown.clone()));
        assert_eq!(app.take_command_to_run(), None);
        app.adjust(&row, 1);
        assert_eq!(app.take_command_to_run(), Some(command_to_run));
        assert_eq!(app.take_command_to_run(), None);
    }

    #[test]
    fn quitting_waits_while_quadra_is_busy_but_ctrl_c_always_quits() {
        let (mut app, state) = app();
        state.set_busy(true);
        press(&mut app, KeyCode::Char('q'));
        assert!(!app.should_quit());
        assert!(app.notice().is_some());
        press(&mut app, KeyCode::Esc);
        assert!(app.notice().is_none());
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.should_quit());
    }

    #[test]
    fn q_quits_when_idle_and_is_text_while_typing() {
        let (mut app, _) = app();
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Enter);
        assert!(app.modal.is_some());
        type_text(&mut app, "q");
        assert!(!app.should_quit());
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Char('q'));
        assert!(app.should_quit());
    }

    #[test]
    fn launching_by_link_is_refused_while_busy() {
        let (mut app, state) = app();
        state.set_busy(true);
        app.home_selection = app
            .home_actions()
            .iter()
            .position(|(action, _)| *action == HomeAction::JoinLink)
            .unwrap();
        press(&mut app, KeyCode::Enter);
        assert!(app.modal.is_none());
        assert_eq!(app.notices.current(), targets::BUSY_MESSAGE);
    }

    fn installed_app() -> (App, AppState) {
        let state: AppState = glib::Object::builder()
            .property("roblox-installed", true)
            .property("studio-installed", true)
            .build();
        (App::new(&state, Start::default()), state)
    }

    fn home_labels(app: &App) -> Vec<String> {
        app.home_actions()
            .into_iter()
            .map(|(_, label)| label.to_lowercase())
            .collect()
    }

    #[test]
    fn player_and_studio_are_offered_separately_while_one_runs() {
        let (mut app, state) = installed_app();
        assert_eq!(
            home_labels(&app)[..2],
            ["play roblox", "open roblox studio"]
        );

        state.set_session(Client::Player, Session::Open);
        assert_eq!(
            home_labels(&app)[..2],
            ["stop roblox", "open roblox studio"]
        );
        state.set_session(Client::Studio, Session::Opening);
        assert_eq!(
            home_labels(&app)[..2],
            ["stop roblox", "opening roblox studio"]
        );
        assert!(drawn(&app, 100, 40).contains("running roblox, opening roblox studio"));

        press(&mut app, KeyCode::Enter);
        assert_eq!(state.session(Client::Player), Session::Stopping);
        assert_eq!(state.session(Client::Studio), Session::Opening);
    }

    #[test]
    fn a_studio_target_can_be_opened_while_only_the_player_runs() {
        let (mut app, state) = installed_app();
        state.set_session(Client::Player, Session::Open);
        app.run_home_action(HomeAction::JoinLink);
        assert!(app.modal.is_none());
        assert_eq!(app.notices.current(), "roblox is already running.");
        app.notices.clear();

        app.run_home_action(HomeAction::StudioTarget);
        assert!(app.modal.is_some());
        assert_eq!(app.notices.current(), "");
    }

    #[test]
    fn s_stops_the_only_running_client_and_asks_when_both_run() {
        let (mut app, state) = installed_app();
        state.set_session(Client::Player, Session::Open);
        state.set_session(Client::Studio, Session::Open);
        app.home_selection = 2;
        press(&mut app, KeyCode::Char('s'));
        assert_eq!(state.session(Client::Player), Session::Open);
        assert_eq!(state.session(Client::Studio), Session::Open);
        assert!(app.notice().is_some());
        press(&mut app, KeyCode::Esc);

        state.set_session(Client::Player, Session::Closed);
        press(&mut app, KeyCode::Char('s'));
        assert_eq!(state.session(Client::Studio), Session::Stopping);
    }

    #[test]
    fn each_client_has_its_own_log_and_starting_one_shows_it() {
        let (mut app, state) = installed_app();
        state.append_log(Client::Player, "player line\n");
        state.append_log(Client::Studio, "studio line\n");

        state.set_session(Client::Player, Session::Opening);
        app.advance(Duration::ZERO);
        assert_eq!(app.screen, Screen::Log);
        let shown = drawn(&app, 100, 20);
        assert!(shown.contains("player line") && !shown.contains("studio line"));

        press(&mut app, KeyCode::Char('1'));
        state.set_session(Client::Player, Session::Open);
        app.advance(Duration::ZERO);
        assert_eq!(app.screen, Screen::Home);

        state.set_session(Client::Studio, Session::Opening);
        app.advance(Duration::ZERO);
        assert_eq!(app.screen, Screen::Log);
        let shown = drawn(&app, 100, 20);
        assert!(shown.contains("roblox studio log") && shown.contains("studio line"));

        press(&mut app, KeyCode::Char('c'));
        assert_eq!(state.log(Client::Studio), "");
        press(&mut app, KeyCode::Left);
        assert!(drawn(&app, 100, 20).contains("player line"));
    }

    #[test]
    fn playtime_is_shown_on_home_unless_turned_off() {
        let (app, state) = installed_app();
        state.set_show_playtime(true);
        assert!(!drawn(&app, 100, 40).contains("played"));
        state.set_playtime_seconds(3 * 60 * 60);
        assert!(drawn(&app, 100, 40).contains("3 h"));
        state.set_show_playtime(false);
        assert!(!drawn(&app, 100, 40).contains("played"));
    }

    #[test]
    fn the_home_menu_offers_links_place_ids_and_place_files() {
        let (app, _) = app();
        let labels: Vec<String> = app
            .home_actions()
            .into_iter()
            .map(|(_, label)| label)
            .collect();
        assert!(
            labels
                .iter()
                .any(|label| label == "join with a roblox link")
        );
        assert!(
            labels
                .iter()
                .any(|label| label == "join a game by place id or link")
        );
        assert!(
            labels
                .iter()
                .any(|label| label == "open a studio link or place file")
        );
    }

    #[test]
    fn a_bad_studio_target_is_reported_in_the_editor() {
        let (mut app, _) = app();
        app.home_selection = app
            .home_actions()
            .iter()
            .position(|(action, _)| *action == HomeAction::StudioTarget)
            .unwrap();
        press(&mut app, KeyCode::Enter);
        type_text(&mut app, "/no/such/place.rbxl");
        press(&mut app, KeyCode::Enter);
        assert!(matches!(&app.modal, Some(Modal::Input { input, .. }) if input.error.is_some()));
    }

    #[test]
    fn every_screen_and_category_renders_in_lowercase_at_several_sizes() {
        let (mut app, state) = app();
        state.set_advanced_settings_visible(true);
        state.set_property("available-gpus", vec!["Automatic".to_owned()]);
        for size in [(120, 50), (80, 24), (30, 10)] {
            for screen in Screen::ALL {
                app.screen = screen;
                for category in Category::ALL {
                    app.category = category;
                    let text = drawn(&app, size.0, size.1);
                    let allowed = category == Category::Advanced && screen == Screen::Settings;
                    assert!(
                        allowed || is_lowercase_outside_the_mcp_command(&text, size.0),
                        "{screen:?} {category:?} {size:?}: {text}"
                    );
                }
            }
        }
    }
}
