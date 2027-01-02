use crate::i18n::tr;
use gtk::glib;
use std::time::{SystemTime, UNIX_EPOCH};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

fn now_or(timestamp: i64) -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since_epoch| i64::try_from(since_epoch.as_secs()).ok())
        .unwrap_or(timestamp)
}

pub fn time_since(timestamp: i64) -> String {
    let seconds = (now_or(timestamp) - timestamp).max(0);

    in_words(seconds)
}

fn in_words(seconds: i64) -> String {
    if seconds < HOUR {
        match (seconds / MINUTE).max(1) {
            1 => tr!("1 minute ago").to_owned(),
            minutes => tr!("{minutes} minutes ago", minutes = minutes),
        }
    } else if seconds < DAY {
        match seconds / HOUR {
            1 => tr!("1 hour ago").to_owned(),
            hours => tr!("{hours} hours ago", hours = hours),
        }
    } else if seconds < 2 * DAY {
        tr!("yesterday").to_owned()
    } else {
        tr!("{days} days ago", days = seconds / DAY)
    }
}

pub fn moment_in_words(timestamp: i64) -> String {
    let local = |timestamp| glib::DateTime::from_unix_local(timestamp).ok();
    match (local(timestamp), local(now_or(timestamp))) {
        (Some(then), Some(now)) => moment_between(&then, &now),
        _ => time_since(timestamp),
    }
}

fn moment_between(then: &glib::DateTime, now: &glib::DateTime) -> String {
    let written = |format| then.format(format).map(String::from).unwrap_or_default();
    let clock = written("%H:%M");
    let is_yesterday = now
        .add_days(-1)
        .is_ok_and(|yesterday| yesterday.ymd() == then.ymd());
    if then.ymd() == now.ymd() {
        let since = now.to_unix() - then.to_unix();
        format!("{}, {clock}", in_words(since))
    } else if is_yesterday {
        tr!("yesterday, {clock}", clock = clock)
    } else {
        format!("{}, {clock}", written("%-d %B"))
    }
}

pub fn starting_a_line(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_when_in_words() {
        assert_eq!(in_words(10), "1 minute ago");
        assert_eq!(in_words(5 * MINUTE), "5 minutes ago");
        assert_eq!(in_words(2 * HOUR), "2 hours ago");
        assert_eq!(in_words(DAY + HOUR), "yesterday");
        assert_eq!(in_words(3 * DAY), "3 days ago");
        assert_eq!(starting_a_line("yesterday in Paris"), "Yesterday in Paris");
    }

    #[test]
    fn servers_joined_close_together_can_be_told_apart() {
        let at = |day, hour, minute| {
            glib::DateTime::from_local(2026, 12, day, hour, minute, 0.0).unwrap()
        };
        let now = at(29, 16, 5);
        let told = |then| moment_between(&then, &now);
        assert_eq!(told(at(29, 14, 5)), "2 hours ago, 14:05");
        assert_eq!(told(at(28, 22, 5)), "yesterday, 22:05");
        assert!(told(at(12, 18, 2)).ends_with(", 18:02"));
    }
}
