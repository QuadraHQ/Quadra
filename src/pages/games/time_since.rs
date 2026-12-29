use std::time::{SystemTime, UNIX_EPOCH};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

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
    let counted = |count: i64, unit: &str| match count {
        1 => format!("1 {unit} ago"),
        count => format!("{count} {unit}s ago"),
    };
    if seconds < HOUR {
        counted((seconds / MINUTE).max(1), "minute")
    } else if seconds < DAY {
        counted(seconds / HOUR, "hour")
    } else if seconds < 2 * DAY {
        "yesterday".to_owned()
    } else {
        counted(seconds / DAY, "day")
    }
}

pub fn moment_in_words(timestamp: i64) -> String {
    let (Some(then), Some(now)) = (local_time(timestamp), local_time(now_or(timestamp))) else {
        return time_since(timestamp);
    };
    let seconds = (now_or(timestamp) - timestamp).max(0);
    moment_between(seconds, &then, &now)
}

fn moment_between(seconds: i64, then: &LocalTime, now: &LocalTime) -> String {
    let LocalTime {
        year,
        month,
        day,
        minutes,
    } = *then;
    let clock = format!("{:02}:{:02}", minutes / 60, minutes % 60);
    let is_today = (year, month, day) == (now.year, now.month, now.day);
    let minutes_since_midnight = i64::from(now.minutes) * MINUTE;
    if is_today {
        format!("{}, {clock}", in_words(seconds))
    } else if seconds < DAY + minutes_since_midnight {
        format!("yesterday, {clock}")
    } else {
        let month = MONTHS.get(month).copied().unwrap_or_default();
        format!("{day} {month}, {clock}")
    }
}

#[derive(Debug, Clone, Copy)]
struct LocalTime {
    year: i32,
    month: usize,
    day: i32,
    minutes: i32,
}

fn local_time(timestamp: i64) -> Option<LocalTime> {
    let mut parts = std::mem::MaybeUninit::<nix::libc::tm>::zeroed();
    let parts = unsafe {
        let filled = nix::libc::localtime_r(&raw const timestamp, parts.as_mut_ptr());
        if filled.is_null() {
            return None;
        }
        parts.assume_init()
    };
    Some(LocalTime {
        year: parts.tm_year,
        month: usize::try_from(parts.tm_mon).ok()?,
        day: parts.tm_mday,
        minutes: parts.tm_hour * 60 + parts.tm_min,
    })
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
        let at = |day, hour, minute| LocalTime {
            year: 126,
            month: 11,
            day,
            minutes: hour * 60 + minute,
        };
        let now = at(29, 16, 5);
        let told = |seconds, then: LocalTime| moment_between(seconds, &then, &now);
        assert_eq!(told(2 * HOUR, at(29, 14, 5)), "2 hours ago, 14:05");
        assert_eq!(told(18 * HOUR, at(28, 22, 5)), "yesterday, 22:05");
        assert_eq!(told(17 * DAY, at(12, 18, 2)), "12 December, 18:02");
        assert!(local_time(0).is_some());
    }
}
