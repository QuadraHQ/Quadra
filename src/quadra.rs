use crate::backend::{self, LaunchRequest};
use crate::command_line::{self, Invocation};
use crate::components::boxes::page_padding;
use crate::components::close_roblox_dialog::confirm_closing_roblox;
use crate::components::color_choice::use_theme_of_the_hour;
use crate::components::color_shift::ColorShift;
use crate::components::cursor_effect::{Pointer, cursor_effect};
use crate::components::dialog::Response;
use crate::components::dialog::{self, Alert, Dialog};
use crate::components::error_dialog::error_dialog;
use crate::components::file_dialog;
use crate::components::file_row::{ChosenPath, Pick};
use crate::components::finder::{self, Entry, Finder, FinderMessage, search_button};
use crate::components::finder_entries;
use crate::components::flat_stack::flat_stack;
use crate::components::focus::{self, inert_when};
use crate::components::gpu_or::gpu_or;
use crate::components::gradient_backdrop::gradient_backdrop;
use crate::components::grid_backdrop::GridBackdrop;
use crate::components::grid_bulge::grid_bulge;
use crate::components::icon::app_icon_rgba;
use crate::components::launch_window::{self, Pulse};
use crate::components::line_field_backdrop::line_field_backdrop;
use crate::components::logs::LiveLog;
use crate::components::motion::{self, Kind, arrives, key_of};
use crate::components::picker::opener_id;
use crate::components::place_bar;
use crate::components::play_action::PlayAction;
use crate::components::preferences::page_title;
use crate::components::scanline_backdrop::ScanlineBackdrop;
use crate::components::software_probe::software_probe;
use crate::components::style::Look;
use crate::components::theme_backdrop::{Backdrop, PatternColors, Still, chosen_backdrop};
use crate::components::title_bar::{self, ButtonLayout, TitleBar};
use crate::components::tray::{TrayIcon, TrayRequest};
use crate::components::update_banner::update_banner;
use crate::main_loop;
use crate::pages::games::can_join;
use crate::pages::games::{Games, GamesMessage};
use crate::pages::play::{PageParts, covers_the_background, play_page, shows_game_art};
use crate::pages::settings::TYPED_NUMBER;
use crate::pages::settings::{self, Settings, SettingsMessage};
use crate::single_instance;
use crate::state::EditedNumber;
use crate::state::NextGame;
use crate::state::{Animations, AppState, Client, Interface, LaunchMode, LogChange, Picker};
use crate::utils::{BUNDLED_FONTS, PRESET_FONTS, declared_bold, open_with_default_app};
use iced::futures::StreamExt;
use iced::widget::{
    Column, column, container, image, operation, responsive, row, scrollable, space, stack,
    text_editor,
};
use iced::{
    Alignment, Background, Color, ContentFit, Element, Length, Size, Subscription, Task, keyboard,
    system, theme, window,
};
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

const PROPERTIES_THAT_DECIDE_STAYING_OPEN: [&str; 5] = [
    "busy",
    "running",
    "run-in-background",
    "launch-mode",
    "hide-launcher-while-playing",
];
const PROPERTIES_THAT_DECIDE_TRAY_ICON: [&str; 2] = ["run-in-background", "launch-mode"];
const PROPERTIES_THAT_DECIDE_LAUNCH_FINISHED: [&str; 4] = [
    "busy",
    "player-session",
    "studio-session",
    "selected-client",
];
const PAGE_RISES: f32 = 6.0;
const SEARCH_LABEL_FITS_FROM: f32 = 620.0;
const LINEAR_LIGHT_GAMMA: f32 = 2.2;
const PROPERTIES_THAT_DECIDE_LOOK: [&str; 26] = [
    "animations",
    "system-reduces-motion",
    "cursor-effect",
    "cursor-effect-size",
    "grid-bulge",
    "ui-font",
    "text-size",
    "background-color",
    "panel-color",
    "accent-color",
    "adaptive",
    "selected-client",
    "previewed-colors",
    "game-art",
    "server-history",
    "shown-place-id",
    "corners",
    "spacing",
    "depth",
    "draws-in-software",
    "theme",
    "system-prefers-dark",
    "imported-theme",
    "imported-themes",
    "background-animation",
    "animation-colors",
];
const MAIN_WINDOW_SIZE: Size = Size::new(800.0, 600.0);
const MAIN_WINDOW_MINIMUM_SIZE: Size = Size::new(360.0, 420.0);
const PULSE_EVERY: Duration = Duration::from_millis(50);

#[derive(Clone)]
pub struct Act(Arc<dyn Fn(&AppState) + Send + Sync>);

impl fmt::Debug for Act {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Act")
    }
}

pub fn act(change: impl Fn(&AppState) + Send + Sync + 'static) -> Message {
    Message::Act(Act(Arc::new(change)))
}

#[derive(Debug, Clone, Copy)]
pub enum WindowAction {
    Grab,
    Move,
    Release,
    ToggleMaximize,
    Minimize,
    ShowMenu,
    Resize(window::Direction),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    Play,
    Games,
    Tune,
    Theme,
    Settings,
}

impl Page {
    pub const ALL: [Self; 5] = [
        Self::Play,
        Self::Games,
        Self::Tune,
        Self::Theme,
        Self::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::Games => "Games",
            Self::Tune => "Tune",
            Self::Theme => "Theme",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    MainLoop,
    Ignored,
    Act(Act),
    Invoked(Invocation),
    SystemTheme(theme::Mode),
    CloseRequested(window::Id),
    WindowClosed(window::Id),
    Window(window::Id, WindowAction),
    WindowSizeJumped(window::Id),
    WindowMaximized(window::Id, bool),
    MonitorMeasured(window::Id, Option<Size>),
    ShowPage(Page),
    ShowFoundSetting(Page),
    StayInGame,
    Alert(Alert),
    Respond(usize),
    DismissDialog,
    ShowLogs(Client),
    ShowAbout,
    ShowFlagImport(Client),
    ShowFlagExport(Client),
    ImportFlags,
    CopyExportedFlags,
    SaveExportedFlags,
    ExportPathChosen(Option<PathBuf>),
    LogAction(text_editor::Action),
    LogScrolled(scrollable::Viewport),
    DialogEditor(text_editor::Action, bool),
    CopyToClipboard(String),
    Open(String),
    PickPath(ChosenPath, Pick),
    PathPicked(ChosenPath, Option<PathBuf>),
    Settings(SettingsMessage),
    Games(GamesMessage),
    QuitClosingRoblox,
    SwitchToTerminal,
    Finder(FinderMessage),
    PlayGame(NextGame),
    LeaveAndPlay(NextGame),
    TypeNumber(&'static str, u32),
    MoveFocus(bool),
    RevealFocus,
    ColorsFlow,
    Pulse,
}

enum Reaction {
    ErrorReported,
    StartProblemReported,
    LeavingAsked,
    RunningChanged,
    StayingOpenMayHaveChanged,
    TrayIconMayBeWanted,
    LaunchProgressChanged,
    LookChanged,
    FontsImported,
    TitleBarChanged,
    ButtonLayoutChanged,
    Log(Client, Option<String>),
    Tray(TrayRequest),
}

type Reactions = Rc<RefCell<VecDeque<Reaction>>>;

struct ColorFlow {
    shift: ColorShift,
    started: Instant,
    time: Duration,
}

pub struct Quadra {
    state: AppState,
    reactions: Reactions,
    main_window: Option<window::Id>,
    launch_window: Option<window::Id>,
    page: Page,
    games: Games,
    settings: Settings,
    dialogs: Vec<Dialog>,
    finder: Option<Finder>,
    look: Look,
    color_flow: Option<ColorFlow>,
    iced_theme: iced::Theme,
    backdrop: Backdrop,
    grid_backdrop: GridBackdrop,
    scanline_backdrop: ScanlineBackdrop,
    pulse: Pulse,
    tray_icon: Option<TrayIcon>,
    launched_directly: bool,
    quits_once_roblox_exits: bool,
    grabbed_window: Option<window::Id>,
    loaded_fonts: HashSet<String>,
    main_window_is_maximized: bool,
    button_layout: ButtonLayout,
}

pub fn run(invocation: Invocation) -> iced::Result {
    let mut daemon = iced::daemon(
        move || Quadra::start(invocation.clone()),
        Quadra::update,
        Quadra::view,
    )
    .title(Quadra::title)
    .theme(Quadra::theme)
    .style(Quadra::style)
    .subscription(Quadra::subscription);
    let presets = PRESET_FONTS.iter().map(|preset| preset.bytes);
    for font in BUNDLED_FONTS.into_iter().chain(presets) {
        daemon = daemon.font(font);
        if let Some(bold) = declared_bold(font) {
            daemon = daemon.font(bold);
        }
    }
    daemon.run()
}

impl Quadra {
    fn start(invocation: Invocation) -> (Self, Task<Message>) {
        let state = AppState::load();
        let reactions = Reactions::default();
        backend::initialize(&state);
        backend::load_window_button_layout(&state);
        backend::load_motion_preference(&state);
        settings::keep_choices_valid(&state);
        react_to_state(&state, &reactions);

        let look = Look::of(&state);
        let backdrop = chosen_backdrop(&state, &look);
        let patterns = pattern_colors(&backdrop);
        let mut quadra = Self {
            games: Games::default(),
            settings: Settings::new(&state),
            state,
            reactions,
            main_window: None,
            launch_window: None,
            page: Page::Play,
            dialogs: Vec::new(),
            finder: None,
            iced_theme: look.iced_theme(),
            look,
            color_flow: None,
            backdrop,
            grid_backdrop: GridBackdrop::new(patterns),
            scanline_backdrop: ScanlineBackdrop::new(patterns),
            pulse: Pulse::default(),
            tray_icon: None,
            launched_directly: false,
            quits_once_roblox_exits: false,
            grabbed_window: None,
            loaded_fonts: HashSet::new(),
            main_window_is_maximized: false,
            button_layout: ButtonLayout::parse(""),
        };
        quadra.restyle();
        quadra.show_tray_icon_when_wanted();

        let handled = quadra.handle(invocation);
        let reacted = quadra.react();
        let fonts = quadra.load_imported_fonts();
        let system_theme = system::theme().map(Message::SystemTheme);
        (quadra, Task::batch([system_theme, handled, reacted, fonts]))
    }

    fn handle(&mut self, invocation: Invocation) -> Task<Message> {
        match command_line::launch_requested_by(&invocation) {
            Some(request) => self.launch_directly(request),
            None => self.activate(),
        }
    }

    fn activate(&mut self) -> Task<Message> {
        if self.state.launch_mode() == LaunchMode::LaunchRoblox {
            self.launch_directly(LaunchRequest::Roblox { link: None })
        } else {
            self.show(Page::Play)
        }
    }

    fn launch_directly(&mut self, request: LaunchRequest) -> Task<Message> {
        if backend::finish_sign_in(&self.state, &request) {
            return Task::none();
        }
        if self.state.is_running(request.client()) || self.state.busy() {
            return self.show(Page::Play);
        }

        self.launched_directly = true;
        self.state.set_selected_client(request.client());
        backend::launch(&self.state, request);
        if self.state.busy() {
            self.open_launch_window()
        } else {
            Task::none()
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let task = match message {
            Message::MainLoop => {
                main_loop::run_pending();
                Task::none()
            }
            Message::Ignored => Task::none(),
            Message::Act(Act(change)) => {
                let picker = self.state.open_picker();
                change(&self.state);
                let has_closed = picker != Picker::None && self.state.open_picker() == Picker::None;
                if has_closed && motion::is_after_a_key() {
                    operation::focus(opener_id(picker))
                } else {
                    Task::none()
                }
            }
            Message::Invoked(invocation) => self.handle(invocation),
            Message::SystemTheme(mode) => {
                let prefers_dark = mode == theme::Mode::Dark;
                if self.state.system_prefers_dark() != prefers_dark {
                    self.state.set_system_prefers_dark(prefers_dark);
                }
                use_theme_of_the_hour(&self.state);
                Task::none()
            }
            Message::CloseRequested(id) if Some(id) == self.main_window => self.close_main_window(),
            Message::CloseRequested(id) if Some(id) == self.launch_window => {
                self.close_launch_window()
            }
            Message::CloseRequested(id) => window::close(id),
            Message::Window(id, action) => self.act_on_window(id, action),
            Message::WindowSizeJumped(id) => window::is_maximized(id)
                .map(move |maximized| Message::WindowMaximized(id, maximized)),
            Message::MonitorMeasured(id, monitor) => {
                if let Some(monitor) = monitor {
                    title_bar::remember_monitor(id, monitor);
                }
                Task::none()
            }
            Message::WindowMaximized(id, maximized) => {
                if Some(id) == self.main_window {
                    self.main_window_is_maximized = maximized;
                }
                Task::none()
            }
            Message::WindowClosed(id) => {
                if Some(id) == self.main_window {
                    self.main_window = None;
                    self.main_window_is_maximized = false;
                    return Task::batch([self.quit_if_nothing_keeps_it_open(), self.react()]);
                }
                if Some(id) == self.launch_window {
                    self.launch_window = None;
                }
                Task::none()
            }
            Message::ShowPage(page) => {
                self.state.set_previewed_colors(None);
                self.settings.show_whole_tab();
                self.show(page)
            }
            Message::ShowFoundSetting(page) => self.show(page),
            Message::StayInGame => {
                backend::playing::stay(&self.state);
                Task::none()
            }
            Message::Alert(alert) => {
                self.dialogs.push(Dialog::alert(alert));
                Task::none()
            }
            Message::Respond(position) => {
                let response = self
                    .dialogs
                    .pop()
                    .and_then(|dialog| dialog.responses().get(position).cloned())
                    .and_then(|response| response.then);
                match response {
                    Some(message) => self.update(message),
                    None => Task::none(),
                }
            }
            Message::DismissDialog => {
                self.dialogs.pop();
                Task::none()
            }
            Message::ShowLogs(client) => {
                let log = LiveLog::showing(&self.state.log(client));
                self.dialogs.push(Dialog::Logs(client, log));
                LiveLog::scroll_to_end()
            }
            Message::ShowAbout => {
                self.dialogs.push(Dialog::About);
                Task::none()
            }
            Message::ShowFlagImport(client) => {
                self.dialogs
                    .push(Dialog::ImportFlags(client, text_editor::Content::new()));
                Task::none()
            }
            Message::ShowFlagExport(client) => {
                self.dialogs.push(Dialog::ExportFlags(
                    client,
                    settings::export_dialog(&self.state, client),
                ));
                Task::none()
            }
            Message::ImportFlags => {
                if let Some(&Dialog::ImportFlags(client, ref content)) = self.dialogs.last()
                    && settings::import_flags(&self.state, client, &content.text())
                {
                    self.dialogs.pop();
                    self.settings.reload_custom_flags(&self.state, client);
                }
                Task::none()
            }
            Message::CopyExportedFlags => match self.exported_flags() {
                Some(json) => iced::clipboard::write(json),
                None => Task::none(),
            },
            Message::SaveExportedFlags => {
                file_dialog::save_file("Save FastFlags", settings::EXPORT_FILE_NAME)
                    .map(Message::ExportPathChosen)
            }
            Message::ExportPathChosen(chosen) => {
                if let (Some(path), Some(json)) = (chosen, self.exported_flags()) {
                    settings::save_exported(&self.state, &path, &json);
                }
                Task::none()
            }
            Message::LogScrolled(viewport) => {
                if let Some(Dialog::Logs(_, log)) = self.dialogs.last_mut() {
                    log.scrolled(viewport);
                }
                Task::none()
            }
            Message::LogAction(action) => {
                if let Some(Dialog::Logs(_, log)) = self.dialogs.last_mut() {
                    log.perform(action);
                }
                Task::none()
            }
            Message::DialogEditor(action, editable) => {
                if let Some(
                    Dialog::ImportFlags(_, content)
                    | Dialog::ExportFlags(_, content)
                    | Dialog::Alert(_, Some(content)),
                ) = self.dialogs.last_mut()
                    && (editable || !action.is_edit())
                {
                    content.perform(action);
                }
                Task::none()
            }
            Message::CopyToClipboard(text) => iced::clipboard::write(text),
            Message::Open(uri) => {
                open_with_default_app(uri);
                Task::none()
            }
            Message::PickPath(chosen_path, pick) => {
                let picked = match pick {
                    Pick::File(extensions) => file_dialog::pick_file("Choose a file", extensions),
                    Pick::Folder => file_dialog::pick_folder("Choose a folder"),
                };
                picked.map(move |path| Message::PathPicked(chosen_path, path))
            }
            Message::PathPicked(chosen_path, path) => {
                if let Some(path) = path {
                    chosen_path.set(&self.state, path.display().to_string());
                }
                Task::none()
            }
            Message::Settings(message) => self.settings.update(&self.state, message),
            Message::Games(message) => self.games.update(&self.state, message),
            Message::QuitClosingRoblox => self.quit(),
            Message::SwitchToTerminal => self.switch_to_terminal(),
            Message::Finder(message) => self.update_finder(message),
            Message::TypeNumber(title, number) => {
                let typed = EditedNumber::Typed(title.to_owned(), number.to_string());
                self.state.set_edited_number(typed);
                operation::focus(TYPED_NUMBER).chain(operation::select_all(TYPED_NUMBER))
            }
            Message::MoveFocus(_) if self.finder.is_some() && self.dialogs.is_empty() => {
                Finder::focus()
            }
            Message::MoveFocus(backwards) => focus::move_focus(backwards),
            Message::RevealFocus => focus::reveal_focus(),
            Message::ColorsFlow => {
                self.flow_colors();
                Task::none()
            }
            Message::PlayGame(game) => {
                self.state.set_selected_client(Client::Player);
                self.state.set_shown_place_id(game.place_id);
                if can_join(&self.state) {
                    backend::play_game(&self.state, game);
                }
                self.show(Page::Play)
            }
            Message::LeaveAndPlay(game) => {
                backend::playing::leave_for(&self.state, game);
                Task::none()
            }
            Message::Pulse => {
                self.pulse.advance();
                Task::none()
            }
        };
        backend::set_log_watched(
            self.dialogs
                .iter()
                .any(|dialog| matches!(dialog, Dialog::Logs(..))),
        );
        Task::batch([task, self.react()])
    }

    fn play_shows(&self, place_id: Option<u64>) -> bool {
        self.main_window.is_some()
            && self.page == Page::Play
            && place_id.is_some_and(|place_id| backend::playing::is_shown(&self.state, place_id))
    }

    fn tell_start_problem(&mut self) -> Task<Message> {
        let Some(problem) = self.state.start_problem() else {
            return Task::none();
        };
        if self.play_shows(problem.place_id) {
            return Task::none();
        }
        self.state.set_start_problem(None);
        let explanation = problem.failure.explanation();
        self.dialogs.push(Dialog::alert(error_dialog(&explanation)));
        self.present_main_window()
    }

    fn ask_about_an_unknown_game(&mut self) -> Task<Message> {
        let Some(question) = self.state.leaving_question() else {
            return Task::none();
        };
        if self.play_shows(Some(question.next.place_id)) {
            return Task::none();
        }
        self.state.set_leaving_question(None);
        self.dialogs.push(Dialog::alert(
            Alert::new(
                "Leave the game you're in?",
                "Roblox closes and starts again with the other game.",
            )
            .with_response(Response::close("Stay"))
            .with_response(Response::suggested(
                "Leave and play",
                Message::LeaveAndPlay(question.next),
            )),
        ));
        self.present_main_window()
    }

    fn update_finder(&mut self, message: FinderMessage) -> Task<Message> {
        if matches!(message, FinderMessage::Open) {
            if self.main_window.is_none() || !self.dialogs.is_empty() {
                return Task::none();
            }
            if self.finder.is_none() {
                self.state.set_previewed_colors(None);
                self.finder = Some(Finder::new(self.finder_entries()));
            }
            return Finder::focus();
        }
        let Some(finder) = &mut self.finder else {
            return Task::none();
        };
        let chosen = match message {
            FinderMessage::Open => None,
            FinderMessage::Close => {
                self.finder = None;
                None
            }
            FinderMessage::Typed(query) => {
                finder.typed(query);
                None
            }
            FinderMessage::Up => {
                finder.select_previous();
                return Task::batch([Finder::focus(), finder.show_selected()]);
            }
            FinderMessage::Down => {
                finder.select_next();
                return Task::batch([Finder::focus(), finder.show_selected()]);
            }
            FinderMessage::Choose(position) => {
                motion::follows_a_key(false);
                finder.chosen(position)
            }
            FinderMessage::ChooseSelected => {
                motion::follows_a_key(true);
                finder.selected()
            }
        };
        match chosen {
            Some(message) => {
                self.finder = None;
                Task::done(message)
            }
            None => Task::none(),
        }
    }

    fn finder_entries(&self) -> Vec<Entry> {
        let mut entries = finder_entries::entries(&self.state, self.page);
        entries.extend(self.settings.finder_entries(&self.state, self.look));
        entries.sort_by_key(Entry::group);
        entries
    }

    fn react(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        loop {
            let Some(reaction) = self.reactions.borrow_mut().pop_front() else {
                break;
            };
            tasks.push(match reaction {
                Reaction::ErrorReported => {
                    let message = self.state.error_message();
                    self.dialogs.push(Dialog::alert(error_dialog(&message)));
                    self.present_main_window()
                }
                Reaction::StartProblemReported => self.tell_start_problem(),
                Reaction::LeavingAsked => self.ask_about_an_unknown_game(),
                Reaction::RunningChanged => self.adjust_window_to_running_roblox(),
                Reaction::StayingOpenMayHaveChanged => self.quit_if_nothing_keeps_it_open(),
                Reaction::TrayIconMayBeWanted => {
                    self.show_tray_icon_when_wanted();
                    Task::none()
                }
                Reaction::LaunchProgressChanged => {
                    if launch_window::launch_finished(&self.state) {
                        self.close_launch_window()
                    } else {
                        Task::none()
                    }
                }
                Reaction::LookChanged => {
                    self.restyle();
                    Task::none()
                }
                Reaction::FontsImported => self.load_imported_fonts(),
                Reaction::TitleBarChanged => self.redecorate_windows(),
                Reaction::ButtonLayoutChanged => {
                    self.button_layout = ButtonLayout::parse(&self.state.window_button_layout());
                    Task::none()
                }
                Reaction::Log(client, appended) => self.follow_log(
                    client,
                    appended
                        .as_deref()
                        .map_or(LogChange::Cleared, LogChange::Appended),
                ),
                Reaction::Tray(request) => self.handle_tray(request),
            });
        }
        Task::batch(tasks)
    }

    fn follow_log(&mut self, client: Client, change: LogChange<'_>) -> Task<Message> {
        self.dialogs
            .iter_mut()
            .find_map(|dialog| match dialog {
                Dialog::Logs(shown, log) if *shown == client => Some(log.follow(change)),
                _ => None,
            })
            .unwrap_or_else(Task::none)
    }

    fn exported_flags(&self) -> Option<String> {
        self.dialogs.iter().rev().find_map(|dialog| match dialog {
            Dialog::ExportFlags(client, _) => Some(self.state.fast_flags_of(*client).as_json()),
            _ => None,
        })
    }

    fn switch_to_terminal(&mut self) -> Task<Message> {
        backend::set_interface(&self.state, Interface::Terminal);
        if self.state.interface() != Interface::Terminal {
            return Task::none();
        }
        if let Err(error) = backend::open_quadra_shortcut(&self.state) {
            self.state
                .report_error(&format!("Couldn't open the terminal interface: {error:#}"));
            return Task::none();
        }
        let roblox_would_close_too = self.state.running();
        if roblox_would_close_too {
            Task::none()
        } else {
            self.exit()
        }
    }

    fn load_imported_fonts(&mut self) -> Task<Message> {
        let fonts = self.state.imported_fonts();
        let loads: Vec<Task<Message>> = fonts
            .0
            .iter()
            .filter(|font| self.loaded_fonts.insert(font.family.clone()))
            .flat_map(|font| [Some(font.bytes.to_vec()), declared_bold(&font.bytes)])
            .flatten()
            .map(|bytes| iced::font::load(bytes).map(|_| Message::Ignored))
            .collect();
        Task::batch(loads)
    }

    fn act_on_window(&mut self, id: window::Id, action: WindowAction) -> Task<Message> {
        match action {
            WindowAction::Grab => {
                self.grabbed_window = Some(id);
                Task::none()
            }
            WindowAction::Move => {
                if self.grabbed_window.take() == Some(id) {
                    window::drag(id)
                } else {
                    Task::none()
                }
            }
            WindowAction::Release => {
                self.grabbed_window = None;
                Task::none()
            }
            WindowAction::ToggleMaximize => {
                self.grabbed_window = None;
                window::toggle_maximize(id)
            }
            WindowAction::Minimize => window::minimize(id, true),
            WindowAction::ShowMenu => window::show_system_menu(id),
            WindowAction::Resize(direction) => window::drag_resize(id, direction),
            WindowAction::Close => self.update(Message::CloseRequested(id)),
        }
    }

    fn redecorate_windows(&mut self) -> Task<Message> {
        Task::batch(
            [self.main_window, self.launch_window]
                .into_iter()
                .flatten()
                .map(window::toggle_decorations),
        )
    }

    fn uses_own_title_bar(&self) -> bool {
        !self.state.system_title_bar()
    }

    fn flow_colors(&mut self) {
        let Some(flow) = &self.color_flow else {
            return;
        };
        let progress = flow.started.elapsed().as_secs_f32() / flow.time.as_secs_f32();
        self.look = flow.shift.at(progress);
        if progress >= 1.0 {
            self.color_flow = None;
        }
        self.iced_theme = self.look.iced_theme();
    }

    fn restyle(&mut self) {
        motion::allow(if self.state.draws_in_software() {
            Animations::Off
        } else {
            self.state.motion()
        });
        let look = Look::of(&self.state);
        let target = self
            .color_flow
            .as_ref()
            .map_or(self.look, |flow| flow.shift.target());
        if look != target {
            let is_dragging_a_color = self.state.previewed_colors().is_some();
            let time = motion::allowed_time(Kind::FadeAfterKeysToo, motion::SHIFT)
                .filter(|_| !is_dragging_a_color && self.main_window.is_some());
            self.color_flow = time.map(|time| ColorFlow {
                shift: ColorShift::between(self.look, look),
                started: Instant::now(),
                time,
            });
            if self.color_flow.is_none() {
                self.look = look;
            }
            self.flow_colors();
            self.iced_theme = self.look.iced_theme();
        }
        self.backdrop = chosen_backdrop(&self.state, &look);
        match &self.backdrop.still {
            Still::Grid(colors) => self.grid_backdrop.paint_with(*colors),
            Still::Scanlines(colors) => self.scanline_backdrop.paint_with(*colors),
            Still::Nothing | Still::Gradient(_) | Still::LineField => {}
        }
    }

    fn handle_tray(&mut self, request: TrayRequest) -> Task<Message> {
        match request {
            TrayRequest::OpenHome => self.show(Page::Play),
            TrayRequest::OpenSettings => self.show(Page::Settings),
            TrayRequest::PerformPlayAction => {
                let action = PlayAction::for_client(&self.state, self.state.current_client());
                if action.is_available(&self.state) {
                    action.perform(&self.state);
                }
                Task::none()
            }
            TrayRequest::Quit => self.confirm_quit(),
        }
    }

    fn show(&mut self, page: Page) -> Task<Message> {
        self.launched_directly = false;
        self.page = page;
        match page {
            Page::Play => {}
            Page::Games => self.games.shown(&self.state),
            Page::Tune | Page::Theme | Page::Settings => self.settings.shown(&self.state, page),
        }
        self.present_main_window()
    }

    fn present_main_window(&mut self) -> Task<Message> {
        if let Some(id) = self.main_window {
            return window::gain_focus(id);
        }
        let (id, opened) = window::open(window_settings(
            MAIN_WINDOW_SIZE,
            true,
            self.state.system_title_bar(),
        ));
        self.main_window = Some(id);
        opened.then(|id| {
            window::monitor_size(id).map(move |monitor| Message::MonitorMeasured(id, monitor))
        })
    }

    fn hide_main_window(&mut self) -> Task<Message> {
        self.finder = None;
        let closed = match self.main_window.take() {
            Some(id) => window::close(id),
            None => Task::none(),
        };
        Task::batch([closed, self.quit_if_nothing_keeps_it_open()])
    }

    fn open_launch_window(&mut self) -> Task<Message> {
        if let Some(id) = self.launch_window {
            return window::gain_focus(id);
        }
        let (id, opened) = window::open(window_settings(
            launch_window::SIZE,
            false,
            self.state.system_title_bar(),
        ));
        self.launch_window = Some(id);
        opened.discard()
    }

    fn close_launch_window(&mut self) -> Task<Message> {
        match self.launch_window.take() {
            Some(id) => window::close(id),
            None => Task::none(),
        }
    }

    fn close_main_window(&mut self) -> Task<Message> {
        if self.state.running() && !self.should_keep_running_without_window() {
            self.confirm_quit()
        } else {
            self.hide_main_window()
        }
    }

    fn confirm_quit(&mut self) -> Task<Message> {
        if !self.state.running() {
            return self.exit();
        }
        self.dialogs.push(Dialog::alert(confirm_closing_roblox()));
        self.present_main_window()
    }

    fn quit(&mut self) -> Task<Message> {
        if !self.state.running() {
            return self.exit();
        }
        self.quits_once_roblox_exits = true;
        self.state.set_next_game(None);
        let hidden = self.hide_main_window();
        for client in Client::ALL {
            backend::stop(&self.state, client);
        }
        hidden
    }

    fn exit(&mut self) -> Task<Message> {
        self.state.save_pending_changes();
        self.tray_icon.take();
        iced::exit()
    }

    fn adjust_window_to_running_roblox(&mut self) -> Task<Message> {
        if self.quits_once_roblox_exits && !self.state.running() {
            return self.exit();
        }
        if self.state.running() && self.state.hide_launcher_while_playing() {
            self.hide_main_window()
        } else if !self.state.running() && self.state.open_after_exit() {
            self.show(Page::Play)
        } else {
            Task::none()
        }
    }

    fn wants_tray_icon(&self) -> bool {
        self.state.run_in_background() || self.state.launch_mode() == LaunchMode::LaunchRoblox
    }

    fn should_keep_running_without_window(&self) -> bool {
        let can_be_reopened_from_tray = self.tray_icon.is_some();
        let launches_without_window =
            self.state.launch_mode() == LaunchMode::LaunchRoblox || self.launched_directly;
        let is_launching_right_away =
            launches_without_window && (self.state.busy() || self.state.running());
        let is_hidden_while_playing =
            self.state.hide_launcher_while_playing() && self.state.running();

        (self.state.run_in_background() && can_be_reopened_from_tray)
            || is_launching_right_away
            || is_hidden_while_playing
            || self.quits_once_roblox_exits
            || self.state.next_game().is_some()
    }

    fn quit_if_nothing_keeps_it_open(&mut self) -> Task<Message> {
        if self.main_window.is_none() && !self.should_keep_running_without_window() {
            self.exit()
        } else {
            Task::none()
        }
    }

    fn show_tray_icon_when_wanted(&mut self) {
        let wants_tray_icon = self.wants_tray_icon();
        if wants_tray_icon && self.tray_icon.is_none() {
            let reactions = self.reactions.clone();
            let tray_icon = TrayIcon::show(&self.state, move |request| {
                reactions.borrow_mut().push_back(Reaction::Tray(request));
            });
            match tray_icon {
                Ok(tray_icon) => self.tray_icon = Some(tray_icon),
                Err(error) => eprintln!("Failed to show the tray icon: {error}"),
            }
        } else if !wants_tray_icon {
            self.tray_icon.take();
        }
    }

    fn title(&self, id: window::Id) -> String {
        if Some(id) == self.launch_window {
            launch_window::starting_text(&self.state)
        } else {
            "Quadra".to_owned()
        }
    }

    fn theme(&self, _id: window::Id) -> iced::Theme {
        self.iced_theme.clone()
    }

    fn style(&self, _theme: &iced::Theme) -> theme::Style {
        self.look.app_style()
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        if Some(id) == self.main_window {
            self.main_view()
        } else if Some(id) == self.launch_window {
            self.launch_view(id)
        } else {
            space().into()
        }
    }

    fn main_view(&self) -> Element<'_, Message> {
        let look = self.look;
        let window = self.main_window.filter(|_| self.uses_own_title_bar());
        let mut layers = stack![]
            .push(self.background().unwrap_or_else(nothing))
            .push(inert_when(
                self.finder.is_some() || !self.dialogs.is_empty(),
                responsive(move |size| self.places(size, window)),
            ))
            .push(software_probe(self.state.draws_in_software()));
        if let Some(finder) = &self.finder {
            layers = layers.push(inert_when(!self.dialogs.is_empty(), finder.view(look)));
        }
        if let Some(dialog) = self.dialogs.last() {
            layers = layers.push(dialog::view(dialog, look));
            if let Some(window) = window {
                layers = layers.push(responsive(move |size| {
                    self.title_bar(window, self.page_width(size)).view(None)
                }));
            }
        }
        if let Some(window) = window
            && !self.main_window_is_maximized
        {
            layers = layers
                .push(title_bar::outline(look))
                .push(title_bar::resize_edges(window));
        }
        layers.into()
    }

    fn page_width(&self, window: Size) -> f32 {
        if place_bar::is_at_bottom(window.width, self.state.bar_place()) {
            window.width
        } else {
            window.width - place_bar::WIDTH
        }
    }

    fn title_bar(&self, window: window::Id, width: f32) -> TitleBar<'_> {
        TitleBar {
            window,
            look: self.look,
            layout: &self.button_layout,
            is_maximized: self.main_window_is_maximized,
            is_grabbed: self.grabbed_window == Some(window),
            edge: page_padding(width),
            is_over_art: self.page == Page::Play && shows_game_art(&self.state),
            ink: if self.page == Page::Play {
                self.look.text
            } else {
                self.look.dimmed
            },
        }
    }

    fn places(&self, size: Size, window: Option<window::Id>) -> Element<'_, Message> {
        let look = self.look;
        let state = &self.state;
        let has_bottom_bar = place_bar::is_at_bottom(size.width, state.bar_place());
        let width = self.page_width(size);
        let page_size = Size::new(
            width,
            if has_bottom_bar {
                size.height - place_bar::BOTTOM_HEIGHT
            } else {
                size.height
            },
        );
        let PageParts {
            header,
            content,
            backdrop,
        } = match self.page {
            Page::Play => play_page(state, look, size, page_size),
            Page::Games => PageParts {
                header: page_title(look, Page::Games),
                content: self.games.view(state, look, width),
                backdrop: None,
            },
            page @ (Page::Tune | Page::Theme | Page::Settings) => {
                let (header, content) = self.settings.view(state, look, page, width);
                PageParts {
                    header,
                    content,
                    backdrop: None,
                }
            }
        };
        let shown_key = match self.page {
            Page::Play | Page::Games => key_of(self.page),
            page @ (Page::Tune | Page::Theme | Page::Settings) => {
                key_of((page, self.settings.shown_key(state, page)))
            }
        };
        let header = row![
            container(header).width(Length::Fill),
            search_button(look, look.fits(width, SEARCH_LABEL_FITS_FROM)),
        ]
        .spacing(if look.fits(width, SEARCH_LABEL_FITS_FROM) {
            16
        } else {
            6
        })
        .align_y(Alignment::Center);
        let header = match window {
            Some(window) => self.title_bar(window, width).view(Some(header.into())),
            None => container(header)
                .padding([0.0, page_padding(width)])
                .center_y(title_bar::HEIGHT)
                .into(),
        };
        let page = Column::new()
            .push(header)
            .push(update_banner(state, look).unwrap_or_else(|| space().into()))
            .push(container(arrives(content, shown_key, PAGE_RISES)).height(Length::Fill))
            .width(Length::Fill);
        let page = stack![]
            .push(backdrop.unwrap_or_else(nothing))
            .push(page)
            .width(Length::Fill);
        if has_bottom_bar {
            stack![
                column![page, place_bar::bottom_bar(look, self.page)],
                place_bar::bottom_bar_shadow(look)
            ]
            .into()
        } else {
            stack![
                row![place_bar::side_bar(look, self.page), page],
                place_bar::side_bar_shadow(look)
            ]
            .into()
        }
    }

    fn background(&self) -> Option<Element<'_, Message>> {
        if self.page == Page::Play && covers_the_background(&self.state) {
            return None;
        }
        let layers: Vec<Element<'_, Message>> = [self.backdrop(), self.cursor_effect()]
            .into_iter()
            .flatten()
            .collect();
        (!layers.is_empty()).then(|| flat_stack(layers))
    }

    fn cursor_effect(&self) -> Option<Element<'_, Message>> {
        cursor_effect(
            Pointer {
                effect: self.state.cursor_effect(),
                size: self.state.cursor_effect_size() as f32 / 100.0,
                color: self.look.accent,
                window: self.look.window,
            },
            self.backdrop.motion,
        )
    }

    fn grid_bulges(&self) -> bool {
        self.state.grid_bulge() && self.backdrop.motion == Animations::Full
    }

    fn picture(&self) -> Option<Element<'_, Message>> {
        let handle = self.state.background_image().0?;
        let dimming = self.state.background_dimming() as f32 / 100.0;
        let window = self.look.window;
        Some(
            container(
                image(handle)
                    .content_fit(ContentFit::Cover)
                    .opacity((1.0 - dimming).powf(LINEAR_LIGHT_GAMMA))
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .style(move |_| container::Style {
                background: Some(Background::Color(window)),
                ..container::Style::default()
            })
            .into(),
        )
    }

    fn backdrop(&self) -> Option<Element<'_, Message>> {
        if let Some(picture) = self.picture() {
            return Some(match self.backdrop.scene {
                Some((scene, palette)) => stack![
                    picture,
                    gpu_or(
                        scene.over_picture(palette, self.backdrop.motion),
                        Element::from(space()),
                    ),
                ]
                .into(),
                None => picture,
            });
        }
        let still = match &self.backdrop.still {
            Still::Nothing => None,
            Still::Gradient(glow) => Some(gradient_backdrop(glow)),
            Still::Grid(colors) if self.grid_bulges() => Some(gpu_or(
                grid_bulge(colors.background, colors.line, self.look.accent),
                self.grid_backdrop.view(),
            )),
            Still::Grid(_) => Some(self.grid_backdrop.view()),
            Still::LineField => Some(line_field_backdrop(self.backdrop.motion)),
            Still::Scanlines(_) => Some(self.scanline_backdrop.view()),
        };
        match self.backdrop.scene {
            Some((scene, palette)) => Some(gpu_or(
                scene.view(palette, self.backdrop.motion),
                still.unwrap_or_else(|| space().into()),
            )),
            None => still,
        }
    }

    fn launch_view(&self, window: window::Id) -> Element<'_, Message> {
        let content = launch_window::view(&self.state, self.pulse);
        if !self.uses_own_title_bar() {
            return content;
        }
        stack![
            title_bar::grab_area(window, self.grabbed_window == Some(window), content),
            title_bar::close_button(window, self.look),
            title_bar::outline(self.look),
        ]
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            Subscription::run(|| main_loop::wakeups().map(|()| Message::MainLoop)),
            Subscription::run(|| single_instance::forwarded_invocations().map(Message::Invoked)),
            window::close_requests().map(Message::CloseRequested),
            window::close_events().map(Message::WindowClosed),
            system::theme_changes().map(Message::SystemTheme),
        ];

        if self.uses_own_title_bar() {
            subscriptions.push(title_bar::size_jumps().map(Message::WindowSizeJumped));
        }

        if self.main_window.is_some() {
            subscriptions.push(iced::event::listen_with(finder::opening_keys));
            subscriptions.push(iced::event::listen_with(focus::moving_keys));
        }
        if self.finder.is_some() && self.dialogs.is_empty() {
            subscriptions.push(iced::event::listen_with(finder::moving_keys));
        }

        if !self.dialogs.is_empty() {
            subscriptions.push(keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::DismissDialog),
                _ => None,
            }));
        }

        let is_asked_on_the_page = self.dialogs.is_empty()
            && self.finder.is_none()
            && self.state.leaving_question().is_some();
        if is_asked_on_the_page {
            subscriptions.push(keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::StayInGame),
                _ => None,
            }));
        }

        if self.color_flow.is_some() {
            subscriptions.push(
                Subscription::run_with(motion::FRAME, main_loop::ticks)
                    .map(|()| Message::ColorsFlow),
            );
        }

        let is_pulsing =
            self.launch_window.is_some() && !launch_window::has_measurable_progress(&self.state);
        if is_pulsing {
            subscriptions.push(
                Subscription::run_with(PULSE_EVERY, main_loop::ticks).map(|()| Message::Pulse),
            );
        }

        Subscription::batch(subscriptions)
    }
}

fn nothing<'a>() -> Element<'a, Message> {
    space().width(Length::Fill).height(Length::Fill).into()
}

fn pattern_colors(backdrop: &Backdrop) -> PatternColors {
    match &backdrop.still {
        Still::Grid(colors) | Still::Scanlines(colors) => *colors,
        Still::Nothing | Still::Gradient(_) | Still::LineField => PatternColors {
            background: Color::TRANSPARENT,
            line: Color::TRANSPARENT,
        },
    }
}

fn react_to_state(state: &AppState, reactions: &Reactions) {
    let push = |reaction: fn() -> Reaction| {
        let reactions = reactions.clone();
        move |_: &AppState| reactions.borrow_mut().push_back(reaction())
    };

    state.connect_property_notify("error-message", push(|| Reaction::ErrorReported));
    state.connect_property_notify("start-problem", push(|| Reaction::StartProblemReported));
    state.connect_property_notify("leaving-question", push(|| Reaction::LeavingAsked));
    state.connect_property_notify("running", push(|| Reaction::RunningChanged));
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_STAYING_OPEN,
        push(|| Reaction::StayingOpenMayHaveChanged),
    );
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_TRAY_ICON,
        push(|| Reaction::TrayIconMayBeWanted),
    );
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_LAUNCH_FINISHED,
        push(|| Reaction::LaunchProgressChanged),
    );
    state.connect_properties_notify(&PROPERTIES_THAT_DECIDE_LOOK, push(|| Reaction::LookChanged));
    state.connect_property_notify("system-title-bar", push(|| Reaction::TitleBarChanged));
    state.connect_property_notify("imported-fonts", push(|| Reaction::FontsImported));
    state.connect_property_notify(
        "window-button-layout",
        push(|| Reaction::ButtonLayoutChanged),
    );

    let reactions = reactions.clone();
    state.connect_log_changed(move |_, client, change| {
        let appended = match change {
            LogChange::Appended(text) => Some(text.to_owned()),
            LogChange::Cleared => None,
        };
        reactions
            .borrow_mut()
            .push_back(Reaction::Log(client, appended));
    });
}

fn window_settings(size: Size, resizable: bool, decorations: bool) -> window::Settings {
    window::Settings {
        size,
        min_size: resizable.then_some(MAIN_WINDOW_MINIMUM_SIZE),
        resizable,
        decorations,
        exit_on_close_request: false,
        icon: app_icon_rgba()
            .and_then(|(rgba, width, height)| window::icon::from_rgba(rgba, width, height).ok()),
        platform_specific: window::settings::PlatformSpecific {
            application_id: crate::APP_ID.to_owned(),
            ..Default::default()
        },
        ..window::Settings::default()
    }
}
