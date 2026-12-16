//! Live mode and the Map's status line (handover §8.2, §5.2, §5.6). Opening a person sends `watch` for them through
//! Plenty Connect's live channel; the viewer renews it every 60 s while the screen is open; the watched phone goes
//! back to its normal pace 10 minutes after the last renewal. The status line says what the family sees.
//!
//! ```
//! use find::live::{ago, Status, status_line};
//! assert_eq!(ago(4_000), "4 sec ago");
//! assert_eq!(status_line(Status::Live { updated_ms_ago: 4_000 }), "Live while you're watching · updated 4 sec ago");
//! ```

/// How often the viewer renews a watch.
pub const RENEW_MS: i64 = 60_000;
/// Offline shows after this long without the server.
pub const OFFLINE_AFTER_MS: i64 = 60_000;
/// No GPS shows after this long without a fix while one is wanted.
pub const NO_GPS_AFTER_MS: i64 = 2 * 60_000;

/// Whether the viewer should renew now.
pub fn renew_due(last_sent: Option<i64>, now: i64) -> bool {
    last_sent.is_none_or(|t| now - t >= RENEW_MS)
}

/// "4 sec ago", "3 min ago", "2 h ago", "3 days ago".
pub fn ago(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    match s {
        0..=59 => format!("{} sec ago", s.max(1)),
        60..=3599 => format!("{} min ago", s / 60),
        3600..=86_399 => format!("{} h ago", s / 3600),
        _ if s < 2 * 86_400 => "1 day ago".into(),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// Short form for a card: "2 h", "5 min".
pub fn short(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    match s {
        0..=59 => "now".into(),
        60..=3599 => format!("{} min", s / 60),
        3600..=86_399 => format!("{} h", s / 3600),
        _ => format!("{} d", s / 86_400),
    }
}

/// What the Map's status line shows, worst first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Location is missing: the family can't see this person.
    CantSeeYou,
    /// Offline: showing what Find knew at a time ("2:14 pm").
    Offline {
        /// The time words.
        at: String,
    },
    /// Live while watching.
    Live {
        /// How long since the newest update.
        updated_ms_ago: i64,
    },
    /// Not live.
    Updated {
        /// How long since the newest update.
        ms_ago: i64,
    },
    /// No server: just you.
    PhoneOnly,
}

impl Status {
    /// Whether the dot is green (live) or the warning colour.
    pub fn dot(&self) -> Option<bool> {
        match self {
            Status::Live { .. } => Some(true),
            Status::CantSeeYou | Status::Offline { .. } => Some(false),
            _ => None,
        }
    }
}

/// The status line's words (the dot drawn before it by the screen).
pub fn status_line(s: Status) -> String {
    match s {
        Status::CantSeeYou => "Your family can't see you right now".into(),
        Status::Offline { at } => format!("Offline · showing what Find knew at {at}"),
        Status::Live { updated_ms_ago } => format!(
            "Live while you're watching · updated {}",
            ago(updated_ms_ago)
        ),
        Status::Updated { ms_ago } => format!("Updated {}", ago(ms_ago)),
        Status::PhoneOnly => "On this phone only".into(),
    }
}

/// The watched person's sharing notification: "Live while Sarah is watching" (or two names, or "2 people").
pub fn watched_line(watchers: &[String]) -> Option<String> {
    match watchers {
        [] => None,
        [a] => Some(format!("Live while {a} is watching")),
        [a, b] => Some(format!("Live while {a} and {b} are watching")),
        more => Some(format!("Live while {} people are watching", more.len())),
    }
}

/// The sharing notification's text when nobody's watching.
pub fn sharing_line(still: bool) -> &'static str {
    if still {
        "Find is quiet while you're still"
    } else {
        "Sharing as you move"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ago_words() {
        assert_eq!(ago(0), "1 sec ago");
        assert_eq!(ago(59_000), "59 sec ago");
        assert_eq!(ago(180_000), "3 min ago");
        assert_eq!(ago(7_200_000), "2 h ago");
        assert_eq!(ago(90_000_000), "1 day ago");
        assert_eq!(ago(3 * 86_400_000), "3 days ago");
        assert_eq!(short(7_200_000), "2 h");
        assert_eq!(short(5_000), "now");
    }

    #[test]
    fn status_lines() {
        assert_eq!(
            status_line(Status::Updated { ms_ago: 180_000 }),
            "Updated 3 min ago"
        );
        assert_eq!(
            status_line(Status::CantSeeYou),
            "Your family can't see you right now"
        );
        assert_eq!(
            status_line(Status::Offline {
                at: "2:14 pm".into()
            }),
            "Offline · showing what Find knew at 2:14 pm"
        );
        assert_eq!(Status::Live { updated_ms_ago: 0 }.dot(), Some(true));
        assert_eq!(Status::PhoneOnly.dot(), None);
        assert!(renew_due(None, 0) && renew_due(Some(0), 60_000) && !renew_due(Some(0), 59_999));
    }

    #[test]
    fn watched_words() {
        assert_eq!(watched_line(&[]), None);
        assert_eq!(
            watched_line(&["Sarah".into()]).unwrap(),
            "Live while Sarah is watching"
        );
        assert_eq!(
            watched_line(&["Sarah".into(), "Mum".into()]).unwrap(),
            "Live while Sarah and Mum are watching"
        );
        assert_eq!(
            watched_line(&["a".into(), "b".into(), "c".into()]).unwrap(),
            "Live while 3 people are watching"
        );
        assert_eq!(sharing_line(true), "Find is quiet while you're still");
    }
}
