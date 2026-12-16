//! The people on the Map's panel and the People tab (handover §5.2, §5.3): each person's short "where" ("Driving",
//! "At Work", "Offline · 2 h"), the order (moving first, then by name, You last), and the panel's stops.
//!
//! ```
//! use find::people::{Seen, where_line};
//! let s = Seen { state: "driving".into(), place: None, kmh: 62.0, updated_ms_ago: 4_000, paused: false };
//! assert_eq!(where_line(&s), "Driving");
//! ```

use crate::live::short;

/// A person goes "offline" on the panel after this long without an update.
pub const OFFLINE_AFTER_MS: i64 = 30 * 60_000;

/// What's known of a person now.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    /// The `location` record's state (still, walking, driving, watched, paused, area).
    pub state: String,
    /// The place they're at, if any.
    pub place: Option<String>,
    /// km/h.
    pub kmh: f64,
    /// How long since the update.
    pub updated_ms_ago: i64,
    /// Paused sharing.
    pub paused: bool,
}

impl Seen {
    /// Moving (walking or driving), for the order.
    pub fn moving(&self) -> bool {
        !self.offline() && (self.state == "driving" || self.state == "walking")
    }

    /// No update for half an hour.
    pub fn offline(&self) -> bool {
        self.updated_ms_ago >= OFFLINE_AFTER_MS
    }
}

/// The short "where" on a card.
pub fn where_line(s: &Seen) -> String {
    if s.paused {
        return "Paused".into();
    }
    if s.offline() {
        return format!("Offline · {}", short(s.updated_ms_ago));
    }
    match (s.state.as_str(), &s.place) {
        ("area", _) => "Showing an area".into(),
        ("driving", _) => "Driving".into(),
        (_, Some(p)) => format!("At {p}"),
        ("walking", None) => "Walking".into(),
        _ => "Still".into(),
    }
}

/// The pin's label: speed while driving (if shown), else the place's name.
pub fn pin_label(s: &Seen, show_speed: bool, mph: bool) -> String {
    if s.state == "driving" && show_speed {
        if mph {
            format!("{} mph", (s.kmh / 1.609_344).round())
        } else {
            format!("{} km/h", s.kmh.round())
        }
    } else if s.state == "area" {
        "Showing an area".into()
    } else {
        s.place.clone().unwrap_or_default()
    }
}

/// The order: moving first, then by name; You last.
pub fn order(people: &mut [(String, Seen, bool)]) {
    people.sort_by(|a, b| {
        a.2.cmp(&b.2)
            .then(b.1.moving().cmp(&a.1.moving()))
            .then(a.0.to_lowercase().cmp(&b.0.to_lowercase()))
    });
}

/// The panel's stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stop {
    /// Two people side by side, 3 rows (6 showing).
    #[default]
    Opening,
    /// Everyone.
    Up,
    /// A full-screen map.
    Down,
}

impl Stop {
    /// The handle's words: "Show all 10", "Show the map", or "People · 10".
    pub fn handle(self, count: usize) -> String {
        match self {
            Stop::Opening if count > 6 => format!("Show all {count}"),
            Stop::Opening => "Show the map".into(),
            Stop::Up => "Show the map".into(),
            Stop::Down => format!("People · {count}"),
        }
    }

    /// Tapping the handle (or a swipe up).
    pub fn up(self, count: usize) -> Stop {
        match self {
            Stop::Opening if count > 6 => Stop::Up,
            Stop::Opening => Stop::Down,
            Stop::Up => Stop::Opening,
            Stop::Down => Stop::Opening,
        }
    }

    /// A swipe down.
    pub fn down(self) -> Stop {
        match self {
            Stop::Up => Stop::Opening,
            _ => Stop::Down,
        }
    }

    /// How many cards show.
    pub fn showing(self, count: usize) -> usize {
        match self {
            Stop::Opening => count.min(6),
            Stop::Up => count,
            Stop::Down => 0,
        }
    }
}

/// "Emily, Mum, Dad and 3 more" (setup step 1, the crash screen).
pub fn names_line(names: &[String], first: usize) -> String {
    let shown: Vec<&str> = names.iter().take(first).map(String::as_str).collect();
    let more = names.len().saturating_sub(first);
    match (shown.as_slice(), more) {
        ([], _) => String::new(),
        ([a], 0) => (*a).to_string(),
        (s, 0) => {
            let (last, rest) = s.split_last().map(|(l, r)| (*l, r)).unwrap_or(("", &[]));
            format!("{} and {last}", rest.join(", "))
        }
        (s, n) => format!("{} and {n} more", s.join(", ")),
    }
}

/// Who's told on the crash screen: the names (up to three), or "your family" past three.
pub fn told_line(names: &[String]) -> String {
    if names.len() > 3 || names.is_empty() {
        "your family".into()
    } else {
        names_line(names, 3)
    }
}

/// Initials for a person without a picture ("Aunty Jo" → "AJ", "Mum" → "M").
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(state: &str, place: Option<&str>, ago: i64) -> Seen {
        Seen {
            state: state.into(),
            place: place.map(String::from),
            kmh: 62.4,
            updated_ms_ago: ago,
            paused: false,
        }
    }

    #[test]
    fn where_words() {
        assert_eq!(where_line(&seen("still", Some("Work"), 0)), "At Work");
        assert_eq!(where_line(&seen("walking", None, 0)), "Walking");
        assert_eq!(where_line(&seen("still", None, 7_200_000)), "Offline · 2 h");
        assert_eq!(
            where_line(&seen("area", Some("Home"), 0)),
            "Showing an area"
        );
        assert_eq!(pin_label(&seen("driving", None, 0), true, false), "62 km/h");
        assert_eq!(pin_label(&seen("driving", None, 0), true, true), "39 mph");
        assert_eq!(
            pin_label(&seen("still", Some("Work"), 0), true, false),
            "Work"
        );
    }

    #[test]
    fn panel_order_and_stops() {
        let mut p = vec![
            ("You".to_string(), seen("driving", None, 0), true),
            ("Emily".to_string(), seen("still", Some("Home"), 0), false),
            ("Mum".to_string(), seen("driving", None, 0), false),
            ("dad".to_string(), seen("still", None, 0), false),
        ];
        order(&mut p);
        let names: Vec<&str> = p.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(names, ["Mum", "dad", "Emily", "You"]);
        assert_eq!(Stop::Opening.handle(10), "Show all 10");
        assert_eq!(Stop::Opening.up(10), Stop::Up);
        assert_eq!(
            Stop::Opening.up(5),
            Stop::Down,
            "no Show all with 6 or fewer"
        );
        assert_eq!(Stop::Down.handle(10), "People · 10");
        assert_eq!(Stop::Up.showing(10), 10);
        assert_eq!(Stop::Opening.showing(10), 6);
        assert_eq!(Stop::Up.down(), Stop::Opening);
    }

    #[test]
    fn names() {
        let n: Vec<String> = ["Emily", "Mum", "Dad", "Liam", "Grace", "Pop"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(names_line(&n, 3), "Emily, Mum, Dad and 3 more");
        assert_eq!(names_line(&n[..3], 3), "Emily, Mum and Dad");
        assert_eq!(told_line(&n[..3]), "Emily, Mum and Dad");
        assert_eq!(told_line(&n), "your family");
        assert_eq!(initials("Aunty Jo"), "AJ");
        assert_eq!(initials("mum"), "M");
    }
}
