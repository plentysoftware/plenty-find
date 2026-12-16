//! "Find isn't working properly" (handover §5.6): what Find needs, checked in order on every resume and every 15
//! minutes; the strip across every main screen shows the first missing one and how many more, with Fix it; Fix Find
//! lists them all. Also the offline and no-GPS strips, worst first, one at a time.
//!
//! ```
//! use find::health::{Need, strip_line};
//! assert_eq!(strip_line(&[Need::AllTheTime, Need::Battery, Need::Notifications]),
//!     Some("Location all the time is off · 2 more".to_string()));
//! ```

/// Something Find needs, in the order they're checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    /// Location turned on.
    LocationOn,
    /// Location all the time.
    AllTheTime,
    /// Precise location.
    Precise,
    /// Battery optimisation off for Find.
    Battery,
    /// Notifications allowed.
    Notifications,
    /// Find's sharing notice not blocked.
    SharingNotice,
    /// Android keeps stopping Find (some brands): the battery guide.
    Stopped,
}

impl Need {
    /// In order.
    pub const ALL: [Need; 7] = [
        Need::LocationOn,
        Need::AllTheTime,
        Need::Precise,
        Need::Battery,
        Need::Notifications,
        Need::SharingNotice,
        Need::Stopped,
    ];

    /// The strip's words when it's missing.
    pub fn missing(self) -> &'static str {
        match self {
            Need::LocationOn => "Location is turned off",
            Need::AllTheTime => "Location all the time is off",
            Need::Precise => "Precise location is off",
            Need::Battery => "Battery optimisation is on for Find",
            Need::Notifications => "Notifications are off",
            Need::SharingNotice => "Find's sharing notice is blocked",
            Need::Stopped => "Android keeps stopping Find",
        }
    }

    /// Fix Find's row: name and why.
    pub fn row(self) -> (&'static str, &'static str) {
        match self {
            Need::LocationOn => (
                "Turn on location",
                "Without it, Find can't tell where you are",
            ),
            Need::AllTheTime => (
                "Location all the time",
                "So your family sees you with the screen off",
            ),
            Need::Precise => ("Precise location", "So arriving and leaving is right"),
            Need::Battery => ("Battery optimisation", "So Android doesn't stop Find"),
            Need::Notifications => ("Notifications", "For alerts and the sharing notice"),
            Need::SharingNotice => (
                "Sharing notice",
                "Android needs it while Find shares your location",
            ),
            Need::Stopped => (
                "If Android keeps stopping Find",
                "Steps for your phone's brand",
            ),
        }
    }

    /// Whether the family can't see this person while it's missing.
    pub fn hides_me(self) -> bool {
        matches!(self, Need::LocationOn | Need::AllTheTime)
    }
}

/// The strip's line: the first missing thing and how many more.
pub fn strip_line(missing: &[Need]) -> Option<String> {
    let mut m = missing.to_vec();
    m.sort();
    m.dedup();
    let first = m.first()?;
    Some(match m.len() - 1 {
        0 => first.missing().to_string(),
        n => format!("{} · {n} more", first.missing()),
    })
}

/// Fix Find's count: "3 things to fix".
pub fn to_fix(n: usize) -> String {
    if n == 1 {
        "1 thing to fix".into()
    } else {
        format!("{n} things to fix")
    }
}

/// Which strip shows, worst first, one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    /// Find isn't working properly.
    Health,
    /// You're offline (after 60 s without the server).
    Offline,
    /// No GPS signal (wanted a fix for 2 minutes, none came).
    NoGps,
    /// Not connected to a server.
    NoServer,
}

/// The strip to show, if any. `hidden_*` are the strips the person said OK to (until the state changes).
pub fn strip(
    missing: &[Need],
    joined: bool,
    offline_ms: i64,
    no_fix_ms: i64,
    hidden_offline: bool,
    hidden_no_gps: bool,
) -> Option<Strip> {
    if !missing.is_empty() {
        Some(Strip::Health)
    } else if !joined {
        Some(Strip::NoServer)
    } else if offline_ms >= crate::live::OFFLINE_AFTER_MS && !hidden_offline {
        Some(Strip::Offline)
    } else if no_fix_ms >= crate::live::NO_GPS_AFTER_MS && !hidden_no_gps {
        Some(Strip::NoGps)
    } else {
        None
    }
}

/// The offline strip's words.
pub fn offline_line(at: &str) -> String {
    format!(
        "Family sees where you were at {at}. Find keeps a record and sends it when you're back."
    )
}

/// The no-GPS strip's words.
pub const NO_GPS_LINE: &str = "Your family sees your last known place. Find tries again by itself.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_words() {
        assert_eq!(strip_line(&[]), None);
        assert_eq!(
            strip_line(&[Need::Notifications]).unwrap(),
            "Notifications are off"
        );
        assert_eq!(
            strip_line(&[Need::Notifications, Need::LocationOn]).unwrap(),
            "Location is turned off · 1 more"
        );
        assert_eq!(to_fix(3), "3 things to fix");
        assert_eq!(to_fix(1), "1 thing to fix");
        assert!(Need::AllTheTime.hides_me() && !Need::Battery.hides_me());
    }

    #[test]
    fn worst_first() {
        assert_eq!(
            strip(&[Need::Battery], true, 99_999, 0, false, false),
            Some(Strip::Health)
        );
        assert_eq!(strip(&[], false, 0, 0, false, false), Some(Strip::NoServer));
        assert_eq!(
            strip(&[], true, 59_999, 0, false, false),
            None,
            "a short blip"
        );
        assert_eq!(
            strip(&[], true, 60_000, 200_000, false, false),
            Some(Strip::Offline)
        );
        assert_eq!(
            strip(&[], true, 60_000, 200_000, true, false),
            Some(Strip::NoGps)
        );
        assert_eq!(strip(&[], true, 0, 120_000, false, true), None);
    }
}
