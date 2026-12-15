use super::log_buffer::LogBuffer;
use super::logo::SECONDS_PER_TURN;
use super::palette::Palette;
use super::rows::{self, Row};
use super::ui::{Look, Screen, Task, View};
use crate::backend::{self, StudioTarget};
use crate::state::{
    AppState, Client, PresentationMode, Renderer, SwapInterval, TUI_ANIMATION_SPEED_STEP,
    TUI_ANIMATION_SPEEDS, TuiAccent,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

const PAGE_SCROLL: usize = 10;
const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;
const PERCENT: f32 = 100.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HomeAction {
    Start(Client),
    Stop,
}

pub struct App {
    state: AppState,
    screen: Screen,
    home_selection: usize,
    settings_selection: usize,
    appearance_selection: usize,
    settings: Vec<Row>,
    appearance: Vec<Row>,
    log: Rc<RefCell<LogBuffer>>,
    log_offset: usize,
    angle: f32,
    message: String,
    was_running: bool,
    quit: bool,
}

impl App {
    pub fn new(state: &AppState) -> Self {
        let log = Rc::new(RefCell::new(LogBuffer::default()));
        log.borrow_mut().push(&state.log());
        let appended = log.clone();
        state.connect_log_appended(move |_, text| appended.borrow_mut().push(text));
        let cleared = log.clone();
        state.connect_log_cleared(move |_| cleared.borrow_mut().clear());

        Self {
            state: state.clone(),
            screen: Screen::Home,
            home_selection: 0,
            settings_selection: 0,
            appearance_selection: 0,
            settings: settings_rows(),
            appearance: appearance_rows(),
            log,
            log_offset: 0,
            angle: 0.0,
            message: String::new(),
            was_running: false,
            quit: false,
        }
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

    pub fn advance(&mut self, elapsed: Duration) {
        self.angle = if self.state.tui_animation() {
            let speed = self.state.tui_animation_speed() as f32 / PERCENT;
            (self.angle + elapsed.as_secs_f32() / SECONDS_PER_TURN * TAU * speed) % TAU
        } else {
            0.0
        };

        let running = self.state.running();
        if running && !self.was_running {
            self.screen = Screen::Log;
            self.log_offset = 0;
        }
        self.was_running = running;
    }

    fn home_actions(&self) -> Vec<(HomeAction, String)> {
        let mut actions: Vec<(HomeAction, String)> = Client::ALL
            .into_iter()
            .map(|client| {
                let verb = match (self.state.is_installed(client), client) {
                    (false, _) => "install",
                    (true, Client::Player) => "play",
                    (true, Client::Studio) => "open",
                };
                (
                    HomeAction::Start(client),
                    format!("{verb} {}", client.name()),
                )
            })
            .collect();
        if self.state.running() {
            actions.push((
                HomeAction::Stop,
                format!("stop {}", self.state.running_client().name()),
            ));
        }
        actions
    }

    fn facts(&self) -> Vec<(String, String)> {
        let installed = |client: Client| {
            if self.state.is_installed(client) {
                self.state.version_of(client)
            } else {
                "not installed".to_owned()
            }
        };
        let status = if self.state.running() {
            format!("running {}", self.state.running_client().name())
        } else if self.state.busy() {
            "working".to_owned()
        } else {
            "ready".to_owned()
        };
        vec![
            ("status".to_owned(), status),
            ("runner".to_owned(), self.state.runner()),
            ("prefix".to_owned(), self.state.prefix()),
            ("roblox".to_owned(), installed(Client::Player)),
            ("studio".to_owned(), installed(Client::Studio)),
        ]
        .into_iter()
        .map(|(label, value)| (label, value.to_lowercase()))
        .collect()
    }

    fn notice(&self) -> Option<String> {
        let error = self.state.error_message();
        let text = if error.is_empty() {
            &self.message
        } else {
            &error
        };
        (!text.is_empty()).then(|| text.to_lowercase())
    }

    fn current_rows(&self) -> (&[Row], usize) {
        match self.screen {
            Screen::Appearance => (&self.appearance, self.appearance_selection),
            _ => (&self.settings, self.settings_selection),
        }
    }

    pub fn view<'a>(&'a self, log: &'a [String]) -> View<'a> {
        let state = &self.state;
        let (rows, selected) = self.current_rows();
        let on_rows_screen = matches!(self.screen, Screen::Settings | Screen::Appearance);
        let selected = if self.screen == Screen::Home {
            self.home_selection.min(self.home_actions().len() - 1)
        } else {
            selected
        };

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
            rows: if on_rows_screen {
                rows.iter()
                    .map(|row| (row.label.to_owned(), row.value(state)))
                    .collect()
            } else {
                Vec::new()
            },
            selected,
            log,
            log_offset: self.log_offset,
            notice: self.notice(),
            help: self.help(),
        }
    }

    pub fn log(&self) -> Rc<RefCell<LogBuffer>> {
        self.log.clone()
    }

    fn help(&self) -> String {
        let common = "tab next screen   1-4 jump   q quit";
        let screen = match self.screen {
            Screen::Home => "up/down choose   enter start   s stop",
            Screen::Settings | Screen::Appearance => {
                "up/down choose   left/right change   enter toggle"
            }
            Screen::Log => "up/down scroll   pgup/pgdn page   g/G top/end   c clear",
        };
        if self.notice().is_some() {
            "esc dismiss the notice".to_owned()
        } else {
            format!("{screen}   {common}")
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if self.notice().is_some() {
            if matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
                self.state.set_error_message("");
                self.message.clear();
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.try_to_quit(),
            KeyCode::Tab => self.move_screen(1),
            KeyCode::BackTab => self.move_screen(-1),
            KeyCode::Char(digit @ '1'..='4') => {
                self.screen = Screen::ALL[digit as usize - '1' as usize];
            }
            _ => match self.screen {
                Screen::Home => self.handle_home_key(key.code),
                Screen::Settings | Screen::Appearance => self.handle_rows_key(key.code),
                Screen::Log => self.handle_log_key(key.code),
            },
        }
    }

    fn try_to_quit(&mut self) {
        if self.state.running() {
            self.message =
                "roblox is still running. stop it first, or press ctrl-c to quit anyway."
                    .to_owned();
        } else if self.state.busy() {
            self.message =
                "quadra is still working. wait for it to finish, or press ctrl-c to quit anyway."
                    .to_owned();
        } else {
            self.quit = true;
        }
    }

    fn move_screen(&mut self, direction: i32) {
        let index = rows::cycled_index(Screen::ALL.len(), Some(self.screen.index()), direction);
        self.screen = Screen::ALL[index];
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
            KeyCode::Char('s') => self.run_home_action(HomeAction::Stop),
            _ => {}
        }
    }

    fn run_home_action(&mut self, action: HomeAction) {
        match action {
            HomeAction::Stop => backend::stop(&self.state),
            HomeAction::Start(client) if !self.state.is_installed(client) => {
                backend::install(&self.state, client);
            }
            HomeAction::Start(Client::Player) => backend::play(&self.state),
            HomeAction::Start(Client::Studio) => {
                backend::open_studio(&self.state, StudioTarget::StartPage);
            }
        }
    }

    fn handle_rows_key(&mut self, code: KeyCode) {
        let (rows, selection) = match self.screen {
            Screen::Appearance => (&self.appearance, &mut self.appearance_selection),
            _ => (&self.settings, &mut self.settings_selection),
        };
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                *selection = rows::cycled_index(rows.len(), Some(*selection), -1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                *selection = rows::cycled_index(rows.len(), Some(*selection), 1);
            }
            KeyCode::Left | KeyCode::Char('h') => rows[*selection].change(&self.state, -1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter | KeyCode::Char(' ') => {
                rows[*selection].change(&self.state, 1);
            }
            _ => {}
        }
    }

    fn handle_log_key(&mut self, code: KeyCode) {
        let length = self.log.borrow().lines().len();
        let furthest = length.saturating_sub(1);
        match code {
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
                self.state.clear_log();
                self.log_offset = 0;
            }
            _ => {}
        }
    }
}

fn settings_rows() -> Vec<Row> {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    vec![
        rows::pick("runner", "runner", "available-runners"),
        rows::pick("studio runner", "studio-runner", "available-studio-runners"),
        rows::pick("prefix", "prefix", "available-prefixes"),
        rows::pick("gpu", "gpu", "available-gpus"),
        rows::choice::<Renderer>("renderer", "renderer"),
        rows::choice::<PresentationMode>("vulkan presentation mode", "presentation-mode"),
        rows::choice::<SwapInterval>("opengl swap interval", "opengl-swap-interval"),
        rows::toggle("mangohud overlay", "mangohud"),
        rows::toggle("show what you are playing", "discord-rich-presence"),
        rows::toggle("use custom mods", "custom-mods"),
        rows::toggle("block roblox telemetry", "block-telemetry"),
        rows::toggle("track playtime", "show-playtime"),
        rows::number("limit cpu cores", "cpu-core-limit", 0..=cores, 1, "off", ""),
        rows::number(
            "video memory",
            "video-memory-mb",
            0..=MAX_VIDEO_MEMORY_MB,
            VIDEO_MEMORY_STEP_MB,
            "detect",
            " mb",
        ),
    ]
}

fn appearance_rows() -> Vec<Row> {
    vec![
        rows::toggle("transparent background", "tui-transparent"),
        rows::choice::<TuiAccent>("accent", "tui-accent"),
        rows::toggle("animate the logo", "tui-animation"),
        rows::number(
            "animation speed",
            "tui-animation-speed",
            TUI_ANIMATION_SPEEDS,
            TUI_ANIMATION_SPEED_STEP,
            "",
            "%",
        ),
        rows::toggle("compact layout", "tui-compact"),
        rows::toggle("show the logo", "tui-show-logo"),
        rows::toggle("rounded borders", "tui-rounded-borders"),
    ]
}
