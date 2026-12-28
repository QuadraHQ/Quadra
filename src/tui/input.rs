use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Editing,
    Submit,
    Cancel,
}

pub struct TextInput {
    pub prompt: String,
    text: Vec<char>,
    cursor: usize,
    pub error: Option<String>,
}

impl TextInput {
    pub fn new(prompt: &str, initial: &str) -> Self {
        let text: Vec<char> = initial.chars().collect();
        Self {
            prompt: prompt.to_owned(),
            cursor: text.len(),
            text,
            error: None,
        }
    }

    pub fn text(&self) -> String {
        self.text.iter().collect()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn handle(&mut self, key: KeyEvent) -> Outcome {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => return Outcome::Submit,
            KeyCode::Esc => return Outcome::Cancel,
            KeyCode::Char('u') if control => {
                self.text.drain(..self.cursor);
                self.cursor = 0;
            }
            KeyCode::Char('a') if control => self.cursor = 0,
            KeyCode::Char('e') if control => self.cursor = self.text.len(),
            KeyCode::Char(character) if !control => {
                self.text.insert(self.cursor, character);
                self.cursor += 1;
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.text.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < self.text.len() => {
                self.text.remove(self.cursor);
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.text.len()),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.text.len(),
            _ => {}
        }
        self.error = None;
        Outcome::Editing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(input: &mut TextInput, code: KeyCode) -> Outcome {
        input.handle(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn typing_inserts_at_the_cursor() {
        let mut input = TextInput::new("name", "ac");
        press(&mut input, KeyCode::Left);
        press(&mut input, KeyCode::Char('b'));
        assert_eq!(input.text(), "abc");
        assert_eq!(input.cursor(), 2);
    }

    #[test]
    fn backspace_and_delete_remove_around_the_cursor() {
        let mut input = TextInput::new("name", "abcd");
        press(&mut input, KeyCode::Left);
        press(&mut input, KeyCode::Backspace);
        assert_eq!(input.text(), "abd");
        press(&mut input, KeyCode::Delete);
        assert_eq!(input.text(), "ab");
        press(&mut input, KeyCode::Home);
        press(&mut input, KeyCode::Backspace);
        assert_eq!(input.text(), "ab");
    }

    #[test]
    fn enter_submits_and_escape_cancels() {
        let mut input = TextInput::new("name", "x");
        assert_eq!(press(&mut input, KeyCode::Enter), Outcome::Submit);
        assert_eq!(press(&mut input, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(press(&mut input, KeyCode::Char('y')), Outcome::Editing);
    }

    #[test]
    fn control_u_clears_before_the_cursor_and_keeps_the_rest() {
        let mut input = TextInput::new("name", "abcdef");
        press(&mut input, KeyCode::Left);
        input.handle(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
        assert_eq!(input.text(), "f");
        assert_eq!(input.cursor(), 0);
    }

    #[test]
    fn handles_non_ascii_text() {
        let mut input = TextInput::new("name", "caf\u{e9}");
        press(&mut input, KeyCode::Backspace);
        assert_eq!(input.text(), "caf");
    }

    #[test]
    fn typing_clears_the_previous_error() {
        let mut input = TextInput::new("name", "");
        input.error = Some("bad".to_owned());
        press(&mut input, KeyCode::Char('a'));
        assert!(input.error.is_none());
    }
}
