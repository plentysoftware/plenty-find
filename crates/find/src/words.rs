//! Find's own words that aren't on one screen's code: the notification channels (handover §5.7, §10) and each
//! notification's words. Plain Australian English, no full stop on titles.
//!
//! ```
//! use find::words::{arrived, Channel};
//! assert_eq!(arrived("Emily", "Home"), ("Emily got home".to_string(), "Arrived at Home".to_string()));
//! assert_eq!(Channel::Alerts.id(), "find_alerts");
//! ```

/// A notification channel (ids kept for good: Android remembers them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Sharing your location (ongoing, low).
    Sharing,
    /// Crash and help (high, full screen).
    Alerts,
    /// Find isn't working properly.
    Health,
    /// Arrive, leave and not here by.
    Places,
    /// Check-ins.
    Checkins,
    /// Low battery.
    Battery,
    /// Phone went quiet.
    Quiet,
    /// Maps for a country.
    Maps,
    /// Weekly drives.
    Drives,
    /// Someone looked (off by default).
    Looked,
}

impl Channel {
    /// Every channel.
    pub const ALL: [Channel; 10] = [
        Channel::Sharing,
        Channel::Alerts,
        Channel::Health,
        Channel::Places,
        Channel::Checkins,
        Channel::Battery,
        Channel::Quiet,
        Channel::Maps,
        Channel::Drives,
        Channel::Looked,
    ];

    /// Its id.
    pub fn id(self) -> &'static str {
        match self {
            Channel::Sharing => "find_sharing",
            Channel::Alerts => "find_alerts",
            Channel::Health => "find_health",
            Channel::Places => "find_places",
            Channel::Checkins => "find_checkins",
            Channel::Battery => "find_battery",
            Channel::Quiet => "find_quiet",
            Channel::Maps => "find_maps",
            Channel::Drives => "find_drives",
            Channel::Looked => "find_looked",
        }
    }

    /// Its name in Android's settings and Find's Notifications page.
    pub fn name(self) -> &'static str {
        match self {
            Channel::Sharing => "Sharing your location",
            Channel::Alerts => "Crash and help alerts",
            Channel::Health => "Find isn't working properly",
            Channel::Places => "Arrivals and leaving",
            Channel::Checkins => "Check-ins",
            Channel::Battery => "Low battery",
            Channel::Quiet => "Phone went quiet",
            Channel::Maps => "Maps for a new country",
            Channel::Drives => "Drive reports",
            Channel::Looked => "Someone looked at you",
        }
    }

    /// The Settings key that turns it off (`None`: Sharing and Alerts, which Android or safety need; their ⓘ says so).
    pub fn key(self) -> Option<&'static str> {
        match self {
            Channel::Sharing | Channel::Alerts => None,
            Channel::Health => Some("notify.health"),
            Channel::Places => Some("notify.places"),
            Channel::Checkins => Some("notify.checkins"),
            Channel::Battery => Some("notify.battery"),
            Channel::Quiet => Some("notify.quiet"),
            Channel::Maps => Some("notify.maps"),
            Channel::Drives => Some("notify.drives"),
            Channel::Looked => Some("notify.looked"),
        }
    }
}

/// "Emily got home · Arrived at Home" (Home is "got home"; other places "got to Work").
pub fn arrived(who: &str, place: &str) -> (String, String) {
    let title = if place.eq_ignore_ascii_case("home") {
        format!("{who} got home")
    } else {
        format!("{who} got to {place}")
    };
    (title, format!("Arrived at {place}"))
}

/// "Emily left Home · Left at 3:12 pm".
pub fn left(who: &str, place: &str, time: &str) -> (String, String) {
    (format!("{who} left {place}"), format!("Left at {time}"))
}

/// "Grace isn't at School yet · Expected by 8:45 am. Last seen at Home, 8:20 am".
pub fn not_here_by(
    who: &str,
    place: &str,
    by: &str,
    last_seen: Option<(&str, &str)>,
) -> (String, String) {
    let mut text = format!("Expected by {by}.");
    if let Some((where_, when)) = last_seen {
        text.push_str(&format!(" Last seen at {where_}, {when}"));
    }
    (format!("{who} isn't at {place} yet"), text)
}

/// "Mum checked in · "On my way home" · Woolworths Thuringowa".
pub fn checked_in(who: &str, message: &str, place: &str) -> (String, String) {
    let mut text = format!("\u{201c}{message}\u{201d}");
    if !place.is_empty() {
        text.push_str(&format!(" · {place}"));
    }
    (format!("{who} checked in"), text)
}

/// "Dad's phone is on 12% · Last seen at Home".
pub fn low_battery(who: &str, pct: u8, last_seen: &str) -> (String, String) {
    (
        format!("{who}'s phone is on {pct}%"),
        format!("Last seen at {last_seen}"),
    )
}

/// "Nan's phone has gone quiet · No location for 2 hours. Last seen at the shops".
pub fn went_quiet(who: &str, hours: i64, last_seen: &str) -> (String, String) {
    let h = if hours == 1 {
        "1 hour".to_string()
    } else {
        format!("{hours} hours")
    };
    (
        format!("{who}'s phone has gone quiet"),
        format!("No location for {h}. Last seen at {last_seen}"),
    )
}

/// "Mum may have been in a crash · Ross River Rd, Kirwan, 9:58 am. She didn't answer."
pub fn crash(who: &str, where_: &str, time: &str) -> (String, String) {
    (
        format!("{who} may have been in a crash"),
        format!("{where_}, {time}. They didn't answer."),
    )
}

/// "Liam needs help · Hold on Hervey Range Rd · location live for an hour".
pub fn help(who: &str, where_: &str, live: &str) -> (String, String) {
    (
        format!("{who} needs help"),
        format!("{where_} · location live for {live}"),
    )
}

/// "Mum says she's OK" (after a crash alert) or "Liam is OK now" (after help).
pub fn ok(who: &str, after_crash: bool) -> String {
    if after_crash {
        format!("{who} says they're OK")
    } else {
        format!("{who} is OK now")
    }
}

/// "You're in Indonesia · Get maps for Indonesia? The server at home downloads them."
pub fn maps_for(country: &str) -> (String, String) {
    (
        format!("You're in {country}"),
        format!("Get maps for {country}? The server at home downloads them."),
    )
}

/// "Emily looked at where you are".
pub fn looked(who: &str) -> String {
    format!("{who} looked at where you are")
}

/// "Sharing your location with Family".
pub fn sharing_title(group: &str) -> String {
    format!("Sharing your location with {group}")
}

/// The crash screen's words: "It looks like you've been in a crash. If you don't answer, Find tells Emily, Mum and
/// Dad where you are."
pub fn are_you_ok(told: &str) -> String {
    format!("It looks like you've been in a crash. If you don't answer, Find tells {told} where you are.")
}

/// The family alert's words (Pic 31).
pub fn crash_detail(who: &str, time: &str, where_: &str, kmh: f64) -> String {
    format!(
        "At {time} on {where_}, {who} was going about {} km/h and didn't answer their phone. Their location is live for the next hour.",
        (kmh / 5.0).round() * 5.0
    )
}

/// The help screen's "Help sent to Emily, Mum and Dad".
pub fn help_sent(told: &str) -> String {
    format!("Help sent to {told}")
}

/// Crash detection's honest note.
pub const CRASH_NOTE: &str =
    "Crash detection can miss a crash or mistake a bump for one. It doesn't call 000 for you.";

/// Rows that need a server, greyed with this ⓘ.
pub const NEEDS_SERVER: &str = "Needs Plenty Connect: there's nobody to tell yet";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels() {
        let ids: std::collections::BTreeSet<&str> = Channel::ALL.iter().map(|c| c.id()).collect();
        assert_eq!(ids.len(), 10);
        assert!(Channel::ALL.iter().all(|c| c.id().starts_with("find_")));
        assert_eq!(Channel::Sharing.key(), None);
        for c in Channel::ALL {
            if let Some(k) = c.key() {
                assert!(crate::settings::default_of(k).is_some(), "{k}");
            }
        }
    }

    #[test]
    fn notification_words() {
        assert_eq!(arrived("Mum", "Work").0, "Mum got to Work");
        assert_eq!(
            not_here_by("Grace", "School", "8:45 am", Some(("Home", "8:20 am"))).1,
            "Expected by 8:45 am. Last seen at Home, 8:20 am"
        );
        assert_eq!(
            checked_in("Mum", "On my way home", "Woolworths").1,
            "\u{201c}On my way home\u{201d} · Woolworths"
        );
        assert_eq!(
            went_quiet("Nan", 2, "the shops").1,
            "No location for 2 hours. Last seen at the shops"
        );
        assert_eq!(low_battery("Dad", 12, "Home").0, "Dad's phone is on 12%");
        assert!(crash_detail("Mum", "9:58 am", "Ross River Rd", 71.0).contains("about 70 km/h"));
        assert_eq!(ok("Liam", false), "Liam is OK now");
    }
}
