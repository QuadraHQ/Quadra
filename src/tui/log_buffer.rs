const MAX_LINES: usize = 5000;

#[derive(Default)]
pub struct LogBuffer {
    lines: Vec<String>,
    last_line_is_open: bool,
}

impl LogBuffer {
    pub fn push(&mut self, text: &str) {
        let mut pieces = text.split('\n').peekable();
        while let Some(piece) = pieces.next() {
            if piece.is_empty() && pieces.peek().is_none() {
                break;
            }
            if !self.last_line_is_open {
                self.lines.push(String::new());
                self.last_line_is_open = true;
            }
            self.lines
                .last_mut()
                .expect("a line is open")
                .push_str(piece.trim_end_matches('\r'));
            if pieces.peek().is_some() {
                self.last_line_is_open = false;
            }
        }
        if self.lines.len() > MAX_LINES * 2 {
            self.lines.drain(..self.lines.len() - MAX_LINES);
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.last_line_is_open = false;
    }

    pub fn lines(&self) -> &[String] {
        let start = self.lines.len().saturating_sub(MAX_LINES);
        &self.lines[start..]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_output_into_lines() {
        let mut log = LogBuffer::default();
        log.push("one\ntwo\n");
        assert_eq!(log.lines(), ["one", "two"]);
    }

    #[test]
    fn joins_a_line_split_across_pushes() {
        let mut log = LogBuffer::default();
        log.push("hel");
        log.push("lo\nwor");
        log.push("ld\n");
        assert_eq!(log.lines(), ["hello", "world"]);
    }

    #[test]
    fn keeps_only_the_newest_lines() {
        let mut log = LogBuffer::default();
        for number in 0..(MAX_LINES * 3) {
            log.push(&format!("{number}\n"));
        }
        assert_eq!(log.lines().len(), MAX_LINES);
        assert_eq!(
            log.lines().last().unwrap(),
            &(MAX_LINES * 3 - 1).to_string()
        );
    }

    #[test]
    fn clearing_starts_a_fresh_line() {
        let mut log = LogBuffer::default();
        log.push("partial");
        log.clear();
        log.push("fresh\n");
        assert_eq!(log.lines(), ["fresh"]);
    }
}
