use super::logo;
use super::palette::Palette;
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
const LABEL_WIDTH: usize = 26;
const FACT_LABEL_WIDTH: usize = 10;
const POPUP_WIDTH: u16 = 62;
const POPUP_HEIGHT: u16 = 9;
const SIDE_MARGIN: u16 = 2;
pub const SCREEN_TITLES: [&str; 4] = ["home", "settings", "appearance", "log"];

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
    Settings,
    Appearance,
    Log,
}

impl Screen {
    pub const ALL: [Screen; 4] = [Self::Home, Self::Settings, Self::Appearance, Self::Log];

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

pub struct View<'a> {
    pub look: Look,
    pub screen: Screen,
    pub angle: f32,
    pub entries: Vec<String>,
    pub facts: Vec<(String, String)>,
    pub task: Option<Task>,
    pub rows: Vec<(String, String)>,
    pub selected: usize,
    pub log: &'a [String],
    pub log_offset: usize,
    pub notice: Option<String>,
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
    let [tabs, body, help] = Layout::vertical([
        Constraint::Length(tabs_height),
        Constraint::Min(0),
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
        Screen::Settings => draw_rows(frame, body, view, "settings"),
        Screen::Appearance => draw_rows(frame, body, view, "appearance"),
        Screen::Log => draw_log(frame, body, view),
    }
    frame.render_widget(
        Paragraph::new(Span::styled(&view.help, Style::new().fg(palette.dim))),
        help.inner(Margin::new(1, 0)),
    );

    if let Some(notice) = &view.notice {
        draw_notice(frame, area, notice, &palette);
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
        spans.push(Span::styled(format!(" {} {title} ", index + 1), style));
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

fn draw_rows(frame: &mut Frame, area: Rect, view: &View, title: &str) {
    let palette = view.look.palette;
    let items: Vec<ListItem> = view
        .rows
        .iter()
        .map(|(label, value)| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{label:<LABEL_WIDTH$}")),
                Span::styled(value.clone(), Style::new().fg(palette.highlight)),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(framed(&view.look, title))
        .highlight_symbol("> ")
        .highlight_style(Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED));
    let mut state = ListState::default().with_selected(Some(view.selected));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_log(frame: &mut Frame, area: Rect, view: &View) {
    let palette = view.look.palette;
    let title = if view.log_offset > 0 {
        "log (scrolled)"
    } else {
        "log"
    };
    let block = framed(&view.look, title);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if view.log.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "nothing here yet. start roblox or studio from the home screen.",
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

fn draw_notice(frame: &mut Frame, area: Rect, notice: &str, palette: &Palette) {
    let width = POPUP_WIDTH.min(area.width);
    let height = POPUP_HEIGHT.min(area.height);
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

    frame.render_widget(Clear, popup);
    let block = Block::bordered()
        .border_style(Style::new().fg(palette.error))
        .title(" notice ")
        .style(Style::new().fg(palette.text).bg(palette.background));
    let text = vec![
        Line::from(notice.to_owned()),
        Line::default(),
        Line::styled("press esc to dismiss", Style::new().fg(palette.dim)),
    ];
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(block),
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
            rows: vec![("renderer".to_owned(), "metal (via vulkan)".to_owned())],
            selected: 0,
            log,
            log_offset: 0,
            notice: Some("something went wrong".to_owned()),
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
}
