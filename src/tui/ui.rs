use super::logo;
use super::palette::Palette;
use crate::i18n::{tr, tr_noop};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

const MIN_LOGO_HEIGHT: u16 = 8;
const ROOM_FOR_WORDMARK: u16 = 20;
const WORDMARK_ROWS: u16 = logo::WORDMARK_HEIGHT as u16 + 1;
const COLUMN_WIDTH: u16 = 58;
const LABEL_WIDTH: usize = 44;
const FACT_LABEL_WIDTH: usize = 10;
const POPUP_WIDTH: u16 = 62;
const POPUP_HEIGHT: u16 = 9;
const INPUT_HEIGHT: u16 = 7;
const SIDE_MARGIN: u16 = 2;
pub const SCREEN_TITLES: [&str; 5] = [
    tr_noop!("home"),
    tr_noop!("servers"),
    tr_noop!("settings"),
    tr_noop!("appearance"),
    tr_noop!("log"),
];

#[derive(Clone, Copy)]
pub struct Look {
    pub palette: Palette,
    pub compact: bool,
    pub rounded: bool,
    pub show_logo: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Home,
    Servers,
    Settings,
    Appearance,
    Log,
}

impl Screen {
    pub const ALL: [Screen; 5] = [
        Self::Home,
        Self::Servers,
        Self::Settings,
        Self::Appearance,
        Self::Log,
    ];

    pub fn title(self) -> &'static str {
        SCREEN_TITLES[self.index()]
    }

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|screen| *screen == self)
            .expect("ALL lists every screen")
    }
}

pub struct Task {
    pub description: String,
    pub fraction: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowKind {
    Item,
    Header,
    Disabled,
}

pub struct RowView {
    pub label: String,
    pub value: String,
    pub kind: RowKind,
}

pub struct ListView {
    pub title: String,
    pub entries: Vec<String>,
    pub selected: usize,
}

pub struct InputView {
    pub prompt: String,
    pub text: String,
    pub cursor: usize,
    pub error: Option<String>,
}

pub struct View<'a> {
    pub look: Look,
    pub screen: Screen,
    pub angle: f32,
    pub entries: Vec<String>,
    pub facts: Vec<(String, String)>,
    pub task: Option<Task>,
    pub categories: Vec<String>,
    pub category: usize,
    pub rows: Vec<RowView>,
    pub selected: usize,
    pub list: Option<ListView>,
    pub log: &'a [String],
    pub log_title: String,
    pub log_offset: usize,
    pub input: Option<InputView>,
    pub confirm: Option<String>,
    pub notice: Option<String>,
    pub hint: String,
    pub help: String,
}

pub fn draw(frame: &mut Frame, view: &View) {
    let palette = view.look.palette;
    let area = frame.area();
    frame.render_widget(
        Block::new().style(Style::new().fg(palette.text).bg(palette.background)),
        area,
    );

    let tabs_height = if view.look.compact { 1 } else { 2 };
    let [tabs, body, hint, help] = Layout::vertical([
        Constraint::Length(tabs_height),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    frame.render_widget(tab_bar(view), tabs.inner(Margin::new(1, 0)));
    let body = if view.look.compact {
        body
    } else {
        body.inner(Margin::new(SIDE_MARGIN, 0))
    };
    match view.screen {
        Screen::Home => draw_home(frame, body, view),
        Screen::Servers | Screen::Settings | Screen::Appearance => draw_rows(frame, body, view),
        Screen::Log => draw_log(frame, body, view),
    }
    frame.render_widget(
        Paragraph::new(Span::styled(&view.hint, Style::new().fg(palette.highlight))),
        hint.inner(Margin::new(1, 0)),
    );
    frame.render_widget(
        Paragraph::new(Span::styled(&view.help, Style::new().fg(palette.dim))),
        help.inner(Margin::new(1, 0)),
    );

    if let Some(notice) = &view.notice {
        draw_popup(
            frame,
            area,
            tr!(" notice "),
            notice,
            tr!("press esc to dismiss"),
            &palette,
        );
    } else if let Some(input) = &view.input {
        draw_input(frame, area, input, &palette);
    } else if let Some(message) = &view.confirm {
        draw_popup(
            frame,
            area,
            tr!(" are you sure "),
            message,
            tr!("press y to confirm, n to cancel"),
            &palette,
        );
    }
}

fn tab_bar<'a>(view: &View) -> Paragraph<'a> {
    let palette = view.look.palette;
    let mut spans = vec![Span::styled(
        "quadra ",
        Style::new()
            .fg(palette.highlight)
            .add_modifier(Modifier::BOLD),
    )];
    for (index, title) in SCREEN_TITLES.iter().enumerate() {
        let style = if index == view.screen.index() {
            Style::new()
                .fg(palette.highlight)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else {
            Style::new().fg(palette.dim)
        };
        spans.push(Span::styled(
            format!(" {} {} ", index + 1, crate::i18n::translate(title)),
            style,
        ));
    }
    Paragraph::new(Line::from(spans))
}

fn draw_home(frame: &mut Frame, area: Rect, view: &View) {
    let palette = view.look.palette;
    let task_rows = if view.task.is_some() { 2 } else { 0 };
    let below = view.entries.len() as u16 + view.facts.len() as u16 + task_rows + 2;
    let spare = area.height.saturating_sub(below);

    let wants_logo = view.look.show_logo && !view.look.compact;
    let wordmark_height = if wants_logo && spare >= ROOM_FOR_WORDMARK {
        WORDMARK_ROWS
    } else {
        0
    };
    let mut logo_height = (spare - wordmark_height).min(logo::FULL_HEIGHT as u16);
    if !wants_logo || logo_height < MIN_LOGO_HEIGHT {
        logo_height = 0;
    }

    let [logo_area, wordmark_area, menu_area] = Layout::vertical([
        Constraint::Length(logo_height),
        Constraint::Length(wordmark_height),
        Constraint::Min(0),
    ])
    .areas(area);

    if logo_height > 0 {
        let (mut width, mut height) = logo::size_for_height(usize::from(logo_height));
        if width > usize::from(logo_area.width) {
            width = usize::from(logo_area.width);
            height = (width * logo::FULL_HEIGHT / logo::FULL_WIDTH).max(1);
        }
        let lines = logo::render(view.angle, width, height, &palette);
        frame.render_widget(Paragraph::new(lines).centered(), logo_area);
    }
    if wordmark_height > 0 {
        let lines = logo::wordmark_lines("quadrahq", &palette);
        frame.render_widget(Paragraph::new(lines), wordmark_area);
    }

    let column = centered_column(menu_area);
    let [entries_area, _, facts_area, _, task_area] = Layout::vertical([
        Constraint::Length(view.entries.len() as u16),
        Constraint::Length(1),
        Constraint::Length(view.facts.len() as u16),
        Constraint::Length(1),
        Constraint::Length(task_rows),
    ])
    .areas(column);

    let entries: Vec<Line> = view
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            if index == view.selected {
                Line::styled(
                    format!("> {entry}"),
                    Style::new()
                        .fg(palette.highlight)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Line::from(format!("  {entry}"))
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(entries), entries_area);

    let facts: Vec<Line> = view
        .facts
        .iter()
        .map(|(label, value)| {
            Line::from(vec![
                Span::styled(
                    format!("  {label:<FACT_LABEL_WIDTH$}"),
                    Style::new().fg(palette.dim),
                ),
                Span::raw(value.clone()),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(facts), facts_area);

    if let Some(task) = &view.task {
        let [description_area, gauge_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(task_area);
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("  {}", task.description),
                Style::new().fg(palette.dim),
            )),
            description_area,
        );
        frame.render_widget(
            Gauge::default()
                .ratio(task.fraction.clamp(0.0, 1.0))
                .gauge_style(Style::new().fg(palette.highlight).bg(palette.background))
                .label(format!("{:.0}%", task.fraction.clamp(0.0, 1.0) * 100.0)),
            gauge_area,
        );
    }
}

fn centered_column(area: Rect) -> Rect {
    let width = COLUMN_WIDTH.min(area.width);
    let [_, column, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ])
    .areas(area);
    column
}

fn framed<'a>(look: &Look, title: &'a str) -> Block<'a> {
    if look.compact {
        return Block::new();
    }
    Block::bordered()
        .border_type(if look.rounded {
            BorderType::Rounded
        } else {
            BorderType::Plain
        })
        .border_style(Style::new().fg(look.palette.highlight))
        .title(format!(" {title} "))
}

fn draw_rows(frame: &mut Frame, area: Rect, view: &View) {
    if let Some(list) = &view.list {
        draw_list(frame, area, view, list);
        return;
    }
    let (bar, list_area) = if view.categories.is_empty() {
        (None, area)
    } else {
        let [bar, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        (Some(bar), rest)
    };
    if let Some(bar) = bar {
        frame.render_widget(category_bar(view), bar);
    }

    let palette = view.look.palette;
    let label_width = usize::from(list_area.width / 2).clamp(20, LABEL_WIDTH) - 1;
    let items: Vec<ListItem> = view
        .rows
        .iter()
        .map(|row| match row.kind {
            RowKind::Header => ListItem::new(Line::styled(
                row.label.clone(),
                Style::new()
                    .fg(palette.highlight)
                    .add_modifier(Modifier::BOLD),
            )),
            RowKind::Disabled => ListItem::new(Line::styled(
                format!("{:<label_width$} {}", row.label, row.value),
                Style::new().fg(palette.dim),
            )),
            RowKind::Item => ListItem::new(Line::from(vec![
                Span::raw(format!("{:<label_width$} ", row.label)),
                Span::styled(row.value.clone(), Style::new().fg(palette.highlight)),
            ])),
        })
        .collect();
    let list = List::new(items)
        .block(framed(
            &view.look,
            crate::i18n::translate(view.screen.title()),
        ))
        .highlight_symbol("> ")
        .highlight_style(Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED));
    let mut state = ListState::default().with_selected(Some(view.selected));
    frame.render_stateful_widget(list, list_area, &mut state);
}

fn category_bar<'a>(view: &View) -> Paragraph<'a> {
    let palette = view.look.palette;
    let spans: Vec<Span> = view
        .categories
        .iter()
        .enumerate()
        .map(|(index, title)| {
            let style = if index == view.category {
                Style::new()
                    .fg(palette.highlight)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
            } else {
                Style::new().fg(palette.dim)
            };
            Span::styled(format!(" {title} "), style)
        })
        .collect();
    Paragraph::new(Line::from(spans))
}

fn draw_list(frame: &mut Frame, area: Rect, view: &View, list: &ListView) {
    let palette = view.look.palette;
    let items: Vec<ListItem> = if list.entries.is_empty() {
        vec![ListItem::new(Line::styled(
            tr!("nothing here yet. press a to add one."),
            Style::new().fg(palette.dim),
        ))]
    } else {
        list.entries
            .iter()
            .map(|entry| ListItem::new(entry.as_str()))
            .collect()
    };
    let widget = List::new(items)
        .block(framed(&view.look, &list.title))
        .highlight_symbol("> ")
        .highlight_style(Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED));
    let selected = (!list.entries.is_empty()).then_some(list.selected);
    let mut state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(widget, area, &mut state);
}

fn draw_log(frame: &mut Frame, area: Rect, view: &View) {
    let palette = view.look.palette;
    let title = if view.log_offset > 0 {
        tr!("{title} (scrolled)", title = view.log_title)
    } else {
        view.log_title.clone()
    };
    let block = framed(&view.look, &title);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if view.log.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                tr!("nothing here yet. start it from the home screen."),
                Style::new().fg(palette.dim),
            )),
            inner,
        );
        return;
    }
    let height = usize::from(inner.height);
    let end = view.log.len().saturating_sub(view.log_offset);
    let start = end.saturating_sub(height);
    let lines: Vec<Line> = view.log[start..end]
        .iter()
        .map(|line| Line::from(line.as_str()))
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn popup_area(area: Rect, height: u16) -> Rect {
    let width = POPUP_WIDTH.min(area.width);
    let height = height.min(area.height);
    let [_, row, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, popup, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ])
    .areas(row);
    popup
}

fn popup_block<'a>(title: &'a str, border: ratatui::style::Color, palette: &Palette) -> Block<'a> {
    Block::bordered()
        .border_style(Style::new().fg(border))
        .title(title)
        .style(Style::new().fg(palette.text).bg(palette.background))
}

fn draw_popup(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    message: &str,
    footer: &str,
    palette: &Palette,
) {
    let popup = popup_area(area, POPUP_HEIGHT);
    frame.render_widget(Clear, popup);
    let text = vec![
        Line::from(message.to_owned()),
        Line::default(),
        Line::styled(footer.to_owned(), Style::new().fg(palette.dim)),
    ];
    frame.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: true })
            .block(popup_block(title, palette.error, palette)),
        popup,
    );
}

fn draw_input(frame: &mut Frame, area: Rect, input: &InputView, palette: &Palette) {
    let popup = popup_area(area, INPUT_HEIGHT);
    frame.render_widget(Clear, popup);

    let characters: Vec<char> = input.text.chars().collect();
    let before: String = characters.iter().take(input.cursor).collect();
    let at: String = characters
        .get(input.cursor)
        .map_or(" ".to_owned(), char::to_string);
    let after: String = characters.iter().skip(input.cursor + 1).collect();
    let mut lines = vec![
        Line::from(vec![
            Span::raw(before),
            Span::styled(at, Style::new().add_modifier(Modifier::REVERSED)),
            Span::raw(after),
        ]),
        Line::default(),
    ];
    match &input.error {
        Some(error) => lines.push(Line::styled(error.clone(), Style::new().fg(palette.error))),
        None => lines.push(Line::styled(
            tr!("enter to confirm, esc to cancel"),
            Style::new().fg(palette.dim),
        )),
    }
    let title = format!(" {} ", input.prompt);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(popup_block(&title, palette.highlight, palette)),
        popup,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::TuiAccent;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::style::Color;

    fn view(screen: Screen, transparent: bool, compact: bool, log: &[String]) -> View<'_> {
        View {
            look: Look {
                palette: Palette::new(TuiAccent::Quadra, transparent),
                compact,
                rounded: true,
                show_logo: true,
            },
            screen,
            angle: 0.4,
            entries: vec!["play roblox".to_owned(), "open studio".to_owned()],
            facts: vec![("runner".to_owned(), "quadra".to_owned())],
            task: Some(Task {
                description: "downloading".to_owned(),
                fraction: 0.4,
            }),
            categories: vec!["general".to_owned(), "mods".to_owned()],
            category: 0,
            rows: vec![
                RowView {
                    label: "graphics".to_owned(),
                    value: String::new(),
                    kind: RowKind::Header,
                },
                RowView {
                    label: "renderer".to_owned(),
                    value: "metal (via vulkan)".to_owned(),
                    kind: RowKind::Item,
                },
                RowView {
                    label: "gpu".to_owned(),
                    value: "automatic".to_owned(),
                    kind: RowKind::Disabled,
                },
            ],
            selected: 1,
            list: None,
            log,
            log_title: "roblox log".to_owned(),
            log_offset: 0,
            input: None,
            confirm: None,
            notice: Some("something went wrong".to_owned()),
            hint: "a hint".to_owned(),
            help: "q quit".to_owned(),
        }
    }

    fn render(width: u16, height: u16, view: &View) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, view)).unwrap();
        terminal.backend().buffer().clone()
    }

    fn text(buffer: &Buffer) -> String {
        buffer.content().iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn no_screen_draws_a_capital_letter() {
        let log = vec!["a log line".to_owned()];
        for screen in Screen::ALL {
            for (width, height, compact) in [(100, 50, false), (80, 24, false), (40, 12, true)] {
                let buffer = render(width, height, &view(screen, false, compact, &log));
                assert!(
                    !text(&buffer).chars().any(char::is_uppercase),
                    "{screen:?} at {width}x{height}"
                );
            }
        }
    }

    #[test]
    fn tiny_terminals_do_not_panic() {
        for screen in Screen::ALL {
            for (width, height) in [(1, 1), (10, 3), (20, 5)] {
                render(width, height, &view(screen, false, false, &[]));
            }
        }
    }

    #[test]
    fn transparent_background_leaves_the_terminal_colors_alone() {
        let buffer = render(80, 40, &view(Screen::Home, true, false, &[]));
        assert!(buffer.content().iter().all(|cell| cell.bg == Color::Reset));
    }

    #[test]
    fn opaque_background_fills_every_cell() {
        let buffer = render(80, 40, &view(Screen::Settings, false, false, &[]));
        assert!(buffer.content().iter().all(|cell| cell.bg != Color::Reset));
    }

    #[test]
    fn tall_terminals_show_the_logo_and_wordmark() {
        let mut shown = view(Screen::Home, false, false, &[]);
        shown.notice = None;
        let drawn = text(&render(100, 60, &shown));
        assert!(drawn.contains('@'));
        assert!(drawn.contains("| (_| |"));
    }

    #[test]
    fn compact_layout_hides_the_logo() {
        let buffer = render(100, 60, &view(Screen::Home, false, true, &[]));
        assert!(!text(&buffer).contains('@'));
    }

    #[test]
    fn the_log_shows_its_newest_lines() {
        let log: Vec<String> = (0..100).map(|number| format!("line {number}")).collect();
        let mut shown = view(Screen::Log, false, false, &log);
        shown.notice = None;
        let drawn = text(&render(60, 10, &shown));
        assert!(drawn.contains("line 99"));
        assert!(!drawn.contains("line 5 "));
    }

    fn shown(width: u16, height: u16, view: &View) -> String {
        text(&render(width, height, view))
    }

    #[test]
    fn category_bar_and_headers_are_drawn() {
        let mut view = view(Screen::Settings, false, false, &[]);
        view.notice = None;
        let drawn = shown(100, 30, &view);
        assert!(drawn.contains("general") && drawn.contains("mods"));
        assert!(drawn.contains("graphics") && drawn.contains("renderer"));
    }

    #[test]
    fn disabled_rows_are_dimmed() {
        let mut view = view(Screen::Settings, false, false, &[]);
        view.notice = None;
        let buffer = render(100, 30, &view);
        let dim = view.look.palette.dim;
        let gpu_cells = buffer
            .content()
            .iter()
            .filter(|cell| cell.symbol() == "g" && cell.fg == dim)
            .count();
        assert!(gpu_cells > 0);
    }

    #[test]
    fn the_input_popup_shows_the_prompt_text_and_errors() {
        let mut view = view(Screen::Home, false, false, &[]);
        view.notice = None;
        view.input = Some(InputView {
            prompt: "name=value".to_owned(),
            text: "dxvk_hud=fps".to_owned(),
            cursor: 4,
            error: Some("a variable needs a name".to_owned()),
        });
        let drawn = shown(100, 40, &view);
        assert!(drawn.contains("name=value") && drawn.contains("dxvk_hud=fps"));
        assert!(drawn.contains("a variable needs a name"));
        assert!(!drawn.chars().any(char::is_uppercase));
    }

    #[test]
    fn the_confirm_popup_asks_before_acting() {
        let mut view = view(Screen::Settings, false, false, &[]);
        view.notice = None;
        view.confirm = Some("sign out of roblox?".to_owned());
        let drawn = shown(100, 40, &view);
        assert!(drawn.contains("sign out of roblox?") && drawn.contains("press y to confirm"));
    }

    #[test]
    fn list_pages_show_entries_or_an_empty_message() {
        let mut view = view(Screen::Settings, false, false, &[]);
        view.notice = None;
        view.list = Some(ListView {
            title: "environment variables".to_owned(),
            entries: vec!["[x] a=1".to_owned(), "[ ] b=2".to_owned()],
            selected: 1,
        });
        let drawn = shown(100, 30, &view);
        assert!(drawn.contains("[x] a=1") && drawn.contains("[ ] b=2"));
        assert!(!drawn.contains("renderer"));

        view.list = Some(ListView {
            title: "custom fastflags".to_owned(),
            entries: Vec::new(),
            selected: 0,
        });
        assert!(shown(100, 30, &view).contains("press a to add one"));
    }

    #[test]
    fn long_row_lists_scroll_to_the_selection() {
        let mut view = view(Screen::Settings, false, false, &[]);
        view.notice = None;
        view.rows = (0..100)
            .map(|number| RowView {
                label: format!("row {number}"),
                value: String::new(),
                kind: RowKind::Item,
            })
            .collect();
        view.selected = 90;
        assert!(shown(80, 20, &view).contains("row 90"));
    }
}
