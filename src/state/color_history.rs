use super::Theme;

const MOST_REMEMBERED: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorChoice {
    pub background: String,
    pub panels: String,
    pub accent: String,
    pub is_adaptive: bool,
    pub theme: Theme,
    pub imported_theme: String,
    pub follows_system: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColorHistory {
    choices: Vec<ColorChoice>,
    typing_in: Option<&'static str>,
}

impl ColorHistory {
    pub fn is_empty(&self) -> bool {
        self.choices.is_empty()
    }

    pub fn with(mut self, before: ColorChoice, typing_in: Option<&'static str>) -> Self {
        let keeps_typing = typing_in.is_some() && typing_in == self.typing_in;
        if !keeps_typing {
            self.choices.push(before);
            let too_many = self.choices.len().saturating_sub(MOST_REMEMBERED);
            self.choices.drain(..too_many);
        }
        self.typing_in = typing_in;
        self
    }

    pub fn without_latest(mut self) -> (Self, Option<ColorChoice>) {
        let latest = self.choices.pop();
        self.typing_in = None;
        (self, latest)
    }
}
