use super::style::{self, Look};
use super::wheel_passthrough::wheel_passthrough;
use crate::quadra::Message;
use crate::state::LogChange;
use iced::Task;
use iced::widget::operation;
use iced::widget::scrollable;
use iced::widget::scrollable::Viewport;
use iced::widget::text::Wrapping;
use iced::widget::text_editor;
use iced::widget::text_editor::{Action, Content, Edit, Motion};
use iced::{Element, Length};
use std::sync::Arc;

pub struct LiveLog {
    content: Content,
    is_following: bool,
}

const SHOWN_LINES: usize = 2_000;
const TRIMMED_FROM_LINES: usize = 2_500;
const FOLLOWING_WITHIN: f32 = 4.0;
const SCROLLER: &str = "live-log";
const SCROLLBAR_GAP: f32 = 4.0;

fn newest_lines(log: &str) -> &str {
    let ends_mid_line = !log.ends_with('\n');
    let older_line_ends = SHOWN_LINES - usize::from(ends_mid_line);
    log.rmatch_indices('\n')
        .nth(older_line_ends)
        .map_or(log, |(line_end, _)| &log[line_end + 1..])
}

impl LiveLog {
    pub fn showing(log: &str) -> Self {
        Self {
            content: Content::with_text(newest_lines(log)),
            is_following: true,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    pub fn follow(&mut self, change: LogChange<'_>) -> Task<Message> {
        match change {
            LogChange::Cleared => {
                self.content = Content::new();
                self.is_following = true;
            }
            LogChange::Appended(text) => self.append(text),
        }
        if self.is_following {
            Self::scroll_to_end()
        } else {
            Task::none()
        }
    }

    fn append(&mut self, text: &str) {
        let reading_position = self.content.cursor();
        self.content.perform(Action::Move(Motion::DocumentEnd));
        self.content
            .perform(Action::Edit(Edit::Paste(Arc::new(text.to_owned()))));
        self.content.move_to(reading_position);
        if self.is_following && self.content.line_count() > TRIMMED_FROM_LINES {
            self.content = Content::with_text(newest_lines(&self.content.text()));
        }
    }

    pub fn scroll_to_end() -> Task<Message> {
        operation::snap_to_end(SCROLLER)
    }

    pub fn scrolled(&mut self, viewport: Viewport) {
        self.is_following = viewport.absolute_offset_reversed().y <= FOLLOWING_WITHIN;
    }

    pub fn perform(&mut self, action: Action) {
        if !action.is_edit() {
            self.content.perform(action);
        }
    }

    pub fn view(&self, look: Look) -> Element<'_, Message> {
        let log = text_editor(&self.content)
            .on_action(Message::LogAction)
            .font(look.mono)
            .size(look.sized(12.5))
            .height(Length::Shrink)
            .wrapping(Wrapping::WordOrGlyph)
            .padding(12)
            .style(style::log(look));
        scrollable(wheel_passthrough(log))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().spacing(SCROLLBAR_GAP),
            ))
            .id(SCROLLER)
            .on_scroll(Message::LogScrolled)
            .height(Length::Fill)
            .style(style::scrollbar(look))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered_lines(count: usize) -> String {
        (1..=count).map(|number| format!("{number}\n")).collect()
    }

    #[test]
    fn a_long_log_opens_at_its_newest_lines() {
        let log = numbered_lines(SHOWN_LINES + 5);
        assert_eq!(newest_lines(&log).lines().count(), SHOWN_LINES);
        assert!(newest_lines(&log).starts_with("6\n"));

        let unfinished = format!("{log}last");
        assert_eq!(newest_lines(&unfinished).lines().count(), SHOWN_LINES);
        assert!(newest_lines(&unfinished).ends_with("last"));

        assert_eq!(newest_lines("short\n"), "short\n");
        assert_eq!(newest_lines(""), "");
    }

    #[test]
    fn a_followed_log_stays_bounded_while_it_grows() {
        let mut log = LiveLog::showing("");
        for _ in 0..4 {
            let _ = log.follow(LogChange::Appended(&numbered_lines(1_000)));
        }
        assert!(log.content.line_count() <= TRIMMED_FROM_LINES);
        assert!(log.content.text().trim_end().ends_with("\n1000"));
    }
}
