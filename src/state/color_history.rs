use gtk::glib;

const MOST_REMEMBERED: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorChoice {
    pub background: String,
    pub panels: String,
    pub accent: String,
    pub is_adaptive: bool,
    pub theme: String,
    pub follows_system: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraColorHistory")]
pub struct ColorHistory {
    choices: Vec<ColorChoice>,
    adjusting: Option<&'static str>,
}

impl ColorHistory {
    pub fn is_empty(&self) -> bool {
        self.choices.is_empty()
    }

    pub fn is_adjusting(&self) -> bool {
        self.adjusting.is_some()
    }

    pub fn with(mut self, before: ColorChoice, adjusting: Option<&'static str>) -> Self {
        let keeps_adjusting = adjusting.is_some() && adjusting == self.adjusting;
        if !keeps_adjusting {
            self.choices.push(before);
            let too_many = self.choices.len().saturating_sub(MOST_REMEMBERED);
            self.choices.drain(..too_many);
        }
        self.adjusting = adjusting;
        self
    }

    pub fn with_adjusting_finished(mut self) -> Self {
        self.adjusting = None;
        self
    }

    pub fn without_latest(mut self) -> (Self, Option<ColorChoice>) {
        let latest = self.choices.pop();
        self.adjusting = None;
        (self, latest)
    }
}
