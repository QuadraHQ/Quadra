use crate::i18n::tr;
use std::rc::Rc;

const MOST_RESULTS: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Games,
    Loadouts,
    Settings,
    Themes,
    Actions,
    Places,
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Self::Games => tr!("Games"),
            Self::Loadouts => tr!("Loadouts"),
            Self::Settings => tr!("Settings"),
            Self::Themes => tr!("Themes"),
            Self::Actions => tr!("Actions"),
            Self::Places => tr!("Places"),
        }
    }

    fn most_results(self) -> usize {
        match self {
            Self::Settings => 5,
            Self::Games | Self::Loadouts => 3,
            Self::Themes | Self::Actions | Self::Places => 2,
        }
    }

    fn shows_before_typing(self) -> bool {
        matches!(self, Self::Games | Self::Loadouts | Self::Places)
    }
}

#[derive(Clone)]
pub struct Entry {
    pub group: Group,
    pub label: String,
    pub detail: String,
    pub choose: Rc<dyn Fn()>,
    words: String,
}

impl Entry {
    pub fn new(group: Group, label: impl Into<String>, choose: impl Fn() + 'static) -> Self {
        let label = label.into();
        Self {
            group,
            words: format!("{} {label}", group.title()).to_lowercase(),
            label,
            detail: String::new(),
            choose: Rc::new(choose),
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn also_found_by(mut self, words: &str) -> Self {
        self.words.push(' ');
        self.words.push_str(&words.to_lowercase());
        self
    }
}

pub fn matching<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut found: Vec<&Entry> = entries
        .iter()
        .filter(|entry| {
            if words.is_empty() {
                entry.group.shows_before_typing()
            } else {
                words.iter().all(|word| entry.words.contains(word))
            }
        })
        .collect();
    found.sort_by_key(|entry| {
        let label = entry.label.to_lowercase();
        let is_in_label = words.iter().all(|word| label.contains(word));
        (entry.group, !is_in_label)
    });
    let mut group = None;
    let mut shown_of_group = 0;
    found.retain(|entry| {
        if group != Some(entry.group) {
            group = Some(entry.group);
            shown_of_group = 0;
        }
        shown_of_group += 1;
        shown_of_group <= entry.group.most_results()
            || (words.is_empty() && entry.group == Group::Places)
    });
    if !words.is_empty() {
        found.truncate(MOST_RESULTS);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(query: &str) -> Vec<String> {
        let entry = |group, label: &str| Entry::new(group, label, || {});
        let mut entries = vec![
            entry(Group::Settings, "Late warp").also_found_by("mouse movement"),
            entry(Group::Settings, "Video memory (MB)").also_found_by("warp"),
            entry(Group::Themes, "Wave"),
            entry(Group::Actions, "Open Roblox"),
            entry(Group::Places, "Theme"),
        ];
        for number in 0..12 {
            entries.push(entry(Group::Games, &format!("Warp Racers {number}")));
        }
        matching(&entries, query)
            .into_iter()
            .map(|entry| entry.label.clone())
            .collect()
    }

    #[test]
    fn words_match_in_any_order() {
        assert_eq!(labels("warp late"), ["Late warp"]);
        assert_eq!(labels("MOUSE late"), ["Late warp"]);
        assert!(labels("nothing like this").is_empty());
    }

    #[test]
    fn games_come_first_and_titles_before_descriptions() {
        assert_eq!(
            labels("warp"),
            [
                "Warp Racers 0",
                "Warp Racers 1",
                "Warp Racers 2",
                "Late warp",
                "Video memory (MB)"
            ]
        );
    }

    #[test]
    fn before_typing_there_are_games_and_places() {
        assert_eq!(
            labels(""),
            ["Warp Racers 0", "Warp Racers 1", "Warp Racers 2", "Theme"]
        );
    }
}
