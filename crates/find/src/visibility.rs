//! Who sees what (handover §7.3, §8.3): everyone in the household sees everything by default; each person can turn
//! any kind off for anyone. Turning off "Where I am" also turns off "Where I've been". Crash and help alerts always
//! go. The server filters (a phone never receives what it may not see); this is the same rule on the phone, for the
//! Who can see me pages and for checking the server.
//!
//! ```
//! use find::visibility::{Visibility, What};
//! let mut v = Visibility::default();
//! assert!(v.sees("liam", What::Battery));
//! v.set("liam", What::Where, false);
//! assert!(!v.sees("liam", What::History), "no history without the present");
//! v.stop("liam");
//! assert_eq!(v.summary("liam"), "Nothing");
//! ```

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One kind of thing another person may see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    /// Where I am.
    Where,
    /// Where I've been.
    History,
    /// My drives and speed.
    Drives,
    /// My drive reports.
    Reports,
    /// My battery.
    Battery,
}

impl What {
    /// In page order.
    pub const ALL: [What; 5] = [
        What::Where,
        What::History,
        What::Drives,
        What::Reports,
        What::Battery,
    ];

    /// The key part (`visibility.<id>.where`).
    pub fn key(self) -> &'static str {
        match self {
            What::Where => "where",
            What::History => "history",
            What::Drives => "drives",
            What::Reports => "reports",
            What::Battery => "battery",
        }
    }

    /// The row's words.
    pub fn row(self) -> &'static str {
        match self {
            What::Where => "Where I am",
            What::History => "Where I've been",
            What::Drives => "My drives and speed",
            What::Reports => "My drive reports",
            What::Battery => "My battery",
        }
    }
}

/// What one person may see (all on by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kinds {
    /// Where I am.
    #[serde(rename = "where")]
    pub where_: bool,
    /// Where I've been.
    pub history: bool,
    /// Drives.
    pub drives: bool,
    /// Reports.
    pub reports: bool,
    /// Battery.
    pub battery: bool,
}

impl Default for Kinds {
    fn default() -> Kinds {
        Kinds {
            where_: true,
            history: true,
            drives: true,
            reports: true,
            battery: true,
        }
    }
}

impl Kinds {
    /// Nothing at all.
    pub const NOTHING: Kinds = Kinds {
        where_: false,
        history: false,
        drives: false,
        reports: false,
        battery: false,
    };

    fn get(&self, w: What) -> bool {
        match w {
            What::Where => self.where_,
            // no history without the present
            What::History => self.history && self.where_,
            What::Drives => self.drives,
            What::Reports => self.reports,
            What::Battery => self.battery,
        }
    }

    fn set(&mut self, w: What, on: bool) {
        match w {
            What::Where => {
                self.where_ = on;
                if !on {
                    self.history = false;
                }
            }
            What::History => {
                self.history = on;
                if on {
                    self.where_ = true;
                }
            }
            What::Drives => self.drives = on,
            What::Reports => self.reports = on,
            What::Battery => self.battery = on,
        }
    }
}

/// The `visibility` record: the default, per-person overrides, and whether new people start with everything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visibility {
    /// For anyone without an override.
    #[serde(default)]
    pub default: Kinds,
    /// Per person id.
    #[serde(default)]
    pub people: BTreeMap<String, Kinds>,
    /// `visibility.new_people`.
    #[serde(default = "yes")]
    pub new_people: bool,
}

fn yes() -> bool {
    true
}

impl Default for Visibility {
    fn default() -> Visibility {
        Visibility {
            default: Kinds::default(),
            people: BTreeMap::new(),
            new_people: true,
        }
    }
}

impl Visibility {
    /// What `person` may see.
    pub fn kinds(&self, person: &str) -> Kinds {
        match self.people.get(person) {
            Some(k) => *k,
            None if self.new_people => self.default,
            None => Kinds::NOTHING,
        }
    }

    /// Whether `person` may see `what`.
    pub fn sees(&self, person: &str, what: What) -> bool {
        self.kinds(person).get(what)
    }

    /// Changes one switch for one person.
    pub fn set(&mut self, person: &str, what: What, on: bool) {
        let mut k = self.kinds(person);
        k.set(what, on);
        self.people.insert(person.to_string(), k);
    }

    /// Stop sharing with someone: all five off.
    pub fn stop(&mut self, person: &str) {
        self.people.insert(person.to_string(), Kinds::NOTHING);
    }

    /// Someone already in the household when the person set up Find (so `new_people` off doesn't hide them).
    pub fn known(&mut self, person: &str) {
        self.people
            .entry(person.to_string())
            .or_insert(self.default);
    }

    /// The row's summary on Who can see me.
    pub fn summary(&self, person: &str) -> &'static str {
        let k = self.kinds(person);
        let on: Vec<bool> = What::ALL.iter().map(|w| k.get(*w)).collect();
        match on.as_slice() {
            [true, true, true, true, true] => "Everything",
            [false, false, false, false, false] => "Nothing",
            [true, true, true, false, true] => "No drive reports",
            [true, false, false, false, false] => "Where I am only",
            _ => "Some things",
        }
    }

    /// Settings › Sharing my location's line: "Everyone, everything" when nobody is limited.
    pub fn line(&self) -> &'static str {
        if self.people.values().all(|k| *k == Kinds::default()) && self.new_people {
            "Everyone, everything"
        } else {
            "Changed for some people"
        }
    }
}

/// Crash and help alerts go to everyone who'd see the person by default, whatever the switches; with "People I
/// choose", to those people only.
pub fn alert_goes_to(household: &[String], me: &str, chosen: Option<&[String]>) -> Vec<String> {
    household
        .iter()
        .filter(|p| p.as_str() != me)
        .filter(|p| chosen.is_none_or(|c| c.contains(p)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_and_summaries() {
        let mut v = Visibility::default();
        assert_eq!(v.summary("mum"), "Everything");
        assert_eq!(v.line(), "Everyone, everything");
        v.set("mum", What::Reports, false);
        assert_eq!(v.summary("mum"), "No drive reports");
        assert_eq!(v.line(), "Changed for some people");
        v.set("dad", What::History, false);
        v.set("dad", What::Drives, false);
        v.set("dad", What::Reports, false);
        v.set("dad", What::Battery, false);
        assert_eq!(v.summary("dad"), "Where I am only");
        v.set("dad", What::History, true);
        assert!(v.sees("dad", What::Where) && v.sees("dad", What::History));
        v.stop("liam");
        assert!(What::ALL.iter().all(|w| !v.sees("liam", *w)));
    }

    #[test]
    fn new_people() {
        let mut v = Visibility::default();
        v.known("mum");
        v.new_people = false;
        assert!(v.sees("mum", What::Where));
        assert!(!v.sees("newcomer", What::Where));
        let json = serde_json::to_string(&v).unwrap();
        assert!(json.contains("\"where\":true"));
        let back: Visibility = serde_json::from_str(&json).unwrap();
        assert_eq!(back, v);
        let empty: Visibility = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, Visibility::default());
    }

    #[test]
    fn alerts_always_go() {
        let h: Vec<String> = ["me", "mum", "dad"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            alert_goes_to(&h, "me", None),
            vec!["mum".to_string(), "dad".to_string()]
        );
        let chosen = vec!["dad".to_string()];
        assert_eq!(
            alert_goes_to(&h, "me", Some(&chosen)),
            vec!["dad".to_string()]
        );
    }
}
