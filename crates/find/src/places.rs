//! Places and their alerts (handover §8.4): circles from 50 m to 1 km; arriving is being inside for the wait time
//! (2 minutes), leaving is being outside the radius + 50 m for the wait time; no alert for a place someone was already
//! in when Find started. Also "not here by", "phone went quiet" and low battery once per dip, all worked out on the
//! phone that tells.
//!
//! ```
//! use find::places::{Place, Watcher, Event};
//! use find::geo::Point;
//! let home = Place::new("home", "Home", Point::new(-19.25, 146.8), 150.0);
//! let mut w = Watcher::new(120_000);
//! assert_eq!(w.add(&[home.clone()], Point::new(-19.25, 146.8), 0), vec![], "already there when Find started");
//! ```

use crate::geo::{inside, metres, Point};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The smallest place.
pub const MIN_RADIUS_M: f64 = 50.0;
/// The biggest place.
pub const MAX_RADIUS_M: f64 = 1000.0;
/// The default size.
pub const DEFAULT_RADIUS_M: f64 = 150.0;
/// Leaving needs this far past the edge.
pub const LEAVE_MARGIN_M: f64 = 50.0;

/// A place's kind (the chips on Add a place).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Home.
    Home,
    /// Work.
    Work,
    /// School.
    School,
    /// Shops.
    Shops,
    /// Anything else.
    #[default]
    Other,
}

impl Kind {
    /// Every kind in chip order.
    pub const ALL: [Kind; 5] = [
        Kind::Home,
        Kind::Work,
        Kind::School,
        Kind::Shops,
        Kind::Other,
    ];

    /// The chip's word.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Home => "Home",
            Kind::Work => "Work",
            Kind::School => "School",
            Kind::Shops => "Shops",
            Kind::Other => "Other",
        }
    }
}

/// A place (the `place` record's core).
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The middle.
    pub at: Point,
    /// Size, clamped to 50 m – 1 km.
    pub radius_m: f64,
    /// Its kind.
    pub kind: Kind,
}

impl Place {
    /// A place (size clamped).
    pub fn new(id: &str, name: &str, at: Point, radius_m: f64) -> Place {
        Place {
            id: id.into(),
            name: name.into(),
            at,
            radius_m: clamp_radius(radius_m),
            kind: Kind::Other,
        }
    }
}

/// A size kept between 50 m and 1 km.
pub fn clamp_radius(r: f64) -> f64 {
    if r.is_finite() {
        r.clamp(MIN_RADIUS_M, MAX_RADIUS_M)
    } else {
        DEFAULT_RADIUS_M
    }
}

/// Arrived or left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Arrived at the place (id).
    Arrived(String),
    /// Left the place (id).
    Left(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    In,
    Out,
    Entering(i64),
    Leaving(i64),
}

/// Watches one person's fixes against the places.
#[derive(Debug, Clone)]
pub struct Watcher {
    dwell_ms: i64,
    states: BTreeMap<String, State>,
}

impl Watcher {
    /// With the wait time (`alerts.dwell`, ms).
    pub fn new(dwell_ms: i64) -> Watcher {
        Watcher {
            dwell_ms,
            states: BTreeMap::new(),
        }
    }

    /// Which place the person is in now (the smallest that holds them).
    pub fn at_place<'a>(&self, places: &'a [Place]) -> Option<&'a Place> {
        places
            .iter()
            .filter(|p| {
                matches!(
                    self.states.get(&p.id),
                    Some(State::In) | Some(State::Leaving(_))
                )
            })
            .min_by(|a, b| a.radius_m.total_cmp(&b.radius_m))
    }

    /// A fix at `t`: gives arrivals and leavings that are now sure.
    pub fn add(&mut self, places: &[Place], at: Point, t: i64) -> Vec<Event> {
        let mut out = Vec::new();
        for p in places {
            let d = metres(at, p.at);
            let is_in = d <= p.radius_m;
            let is_out = d > p.radius_m + LEAVE_MARGIN_M;
            let st = match self.states.get(&p.id).copied() {
                // the first fix: no alert for where the person already is
                None => {
                    self.states
                        .insert(p.id.clone(), if is_in { State::In } else { State::Out });
                    continue;
                }
                Some(s) => s,
            };
            let next = match st {
                State::Out if is_in => State::Entering(t),
                State::Entering(_) if !is_in => State::Out,
                State::Entering(since) if t - since >= self.dwell_ms => {
                    out.push(Event::Arrived(p.id.clone()));
                    State::In
                }
                State::In if is_out => State::Leaving(t),
                State::Leaving(_) if !is_out => State::In,
                State::Leaving(since) if t - since >= self.dwell_ms => {
                    out.push(Event::Left(p.id.clone()));
                    State::Out
                }
                s => s,
            };
            self.states.insert(p.id.clone(), next);
        }
        self.states
            .retain(|id, _| places.iter().any(|p| &p.id == id));
        out
    }
}

/// "Not here by": at the time on the chosen days, the person hasn't arrived since midnight. Gives whether to alert.
pub fn not_here_by(
    arrived_since_midnight: bool,
    now_minute_of_day: u32,
    by_minute: u32,
    today_chosen: bool,
) -> bool {
    today_chosen && !arrived_since_midnight && now_minute_of_day >= by_minute
}

/// "Phone went quiet": no update for `after_ms` (0 = off), and not paused.
pub fn went_quiet(last_update: i64, now: i64, after_ms: i64, paused: bool) -> bool {
    after_ms > 0 && !paused && now - last_update >= after_ms
}

/// Low battery, once per dip: re-armed after charging above the line + 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LowBattery {
    /// Told for this dip.
    pub told: bool,
}

impl LowBattery {
    /// A new battery reading; gives whether to tell (`line` 0 = off).
    pub fn reading(&mut self, pct: u8, line: u8) -> bool {
        if line == 0 {
            return false;
        }
        if pct >= line.saturating_add(10) {
            self.told = false;
            return false;
        }
        if pct < line && !self.told {
            self.told = true;
            return true;
        }
        false
    }
}

/// A stay: somewhere the person was for a while (from history).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stay {
    /// Where.
    pub at: Point,
    /// From (ms).
    pub from: i64,
    /// To (ms).
    pub to: i64,
    /// Local day number (days since 1970 in the person's zone).
    pub day: i64,
    /// Local hour the stay started (0–23).
    pub start_hour: u8,
    /// A weekday (Monday to Friday).
    pub weekday: bool,
}

/// A suggested place.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    /// Its middle.
    pub at: Point,
    /// Home, Work or Other.
    pub kind: Kind,
    /// Days seen in the last 14.
    pub days: usize,
}

const DAY_MS: i64 = 86_400_000;

/// Suggestions (handover §8.4): a cluster of stays within 150 m, on 3 or more days of the last 14 with 2 or more
/// hours a day, not already a place, not hidden by Not now. Home is overnight, Work weekday daytime, else Other.
pub fn suggest(stays: &[Stay], places: &[Place], hidden: &[Point], today: i64) -> Vec<Suggestion> {
    let recent: Vec<&Stay> = stays
        .iter()
        .filter(|s| today - s.day < 14 && s.to > s.from)
        .collect();
    let mut used = vec![false; recent.len()];
    let mut out = Vec::new();
    for i in 0..recent.len() {
        if used.get(i).copied().unwrap_or(true) {
            continue;
        }
        let Some(seed) = recent.get(i) else { continue };
        let members: Vec<usize> = (0..recent.len())
            .filter(|j| {
                recent
                    .get(*j)
                    .is_some_and(|s| metres(s.at, seed.at) <= 150.0)
            })
            .collect();
        for j in &members {
            if let Some(u) = used.get_mut(*j) {
                *u = true;
            }
        }
        let mut per_day: BTreeMap<i64, i64> = BTreeMap::new();
        let (mut lat, mut lon, mut night, mut weekday_day) = (0.0, 0.0, 0, 0);
        for j in &members {
            let Some(s) = recent.get(*j) else { continue };
            *per_day.entry(s.day).or_default() += s.to - s.from;
            lat += s.at.lat;
            lon += s.at.lon;
            if s.start_hour >= 18 || s.start_hour < 5 || s.to - s.from >= 10 * 3_600_000 {
                night += 1;
            } else if s.weekday && (7..=11).contains(&s.start_hour) {
                weekday_day += 1;
            }
        }
        let days = per_day.values().filter(|ms| **ms >= 2 * 3_600_000).count();
        if days < 3 {
            continue;
        }
        let n = members.len() as f64;
        let at = Point::new(lat / n, lon / n);
        if places.iter().any(|p| inside(at, p.at, p.radius_m + 150.0))
            || hidden.iter().any(|h| metres(*h, at) <= 150.0)
        {
            continue;
        }
        let kind = if night * 2 > members.len() {
            Kind::Home
        } else if weekday_day * 2 > members.len() {
            Kind::Work
        } else {
            Kind::Other
        };
        out.push(Suggestion { at, kind, days });
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.days));
    out
}

/// Whether a suggestion may show today (at most once a day).
pub fn may_suggest(last_shown: i64, now: i64) -> bool {
    now - last_shown >= DAY_MS
}

/// How long Not now hides a spot.
pub const NOT_NOW_MS: i64 = 30 * DAY_MS;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;

    fn home() -> Place {
        Place::new("h", "Home", Point::new(-19.25, 146.8), 150.0)
    }

    #[test]
    fn arrive_and_leave_with_the_wait() {
        let h = home();
        let ps = vec![h.clone()];
        let mut w = Watcher::new(120_000);
        let away = offset(h.at, 1000.0, 0.0);
        assert!(w.add(&ps, away, 0).is_empty());
        assert!(w.add(&ps, h.at, 60_000).is_empty(), "inside, waiting");
        assert!(w.add(&ps, h.at, 120_000).is_empty());
        assert_eq!(w.add(&ps, h.at, 180_000), vec![Event::Arrived("h".into())]);
        assert_eq!(w.at_place(&ps).map(|p| p.name.as_str()), Some("Home"));
        // just past the edge isn't leaving; past edge + 50 m for 2 minutes is
        let edge = offset(h.at, 180.0, 0.0);
        assert!(w.add(&ps, edge, 200_000).is_empty());
        assert!(w.add(&ps, edge, 400_000).is_empty());
        let out = offset(h.at, 210.0, 0.0);
        assert!(w.add(&ps, out, 410_000).is_empty());
        assert_eq!(w.add(&ps, out, 530_000), vec![Event::Left("h".into())]);
    }

    #[test]
    fn driving_past_isnt_arriving() {
        let h = home();
        let ps = vec![h.clone()];
        let mut w = Watcher::new(120_000);
        w.add(&ps, offset(h.at, -1000.0, 0.0), 0);
        w.add(&ps, h.at, 30_000);
        assert!(w.add(&ps, offset(h.at, 1000.0, 0.0), 60_000).is_empty());
        assert!(w.add(&ps, offset(h.at, 1000.0, 0.0), 300_000).is_empty());
        assert_eq!(clamp_radius(10.0), 50.0);
        assert_eq!(clamp_radius(5000.0), 1000.0);
        assert_eq!(clamp_radius(f64::NAN), 150.0);
    }

    #[test]
    fn not_here_by_quiet_and_battery() {
        assert!(not_here_by(false, 8 * 60 + 45, 8 * 60 + 45, true));
        assert!(!not_here_by(true, 9 * 60, 8 * 60 + 45, true));
        assert!(!not_here_by(false, 8 * 60, 8 * 60 + 45, true));
        assert!(!not_here_by(false, 9 * 60, 8 * 60 + 45, false));
        assert!(went_quiet(0, 2 * 3_600_000, 2 * 3_600_000, false));
        assert!(!went_quiet(0, 2 * 3_600_000, 2 * 3_600_000, true));
        assert!(!went_quiet(0, 9 * 3_600_000, 0, false));
        let mut b = LowBattery::default();
        assert!(!b.reading(20, 15));
        assert!(b.reading(14, 15));
        assert!(!b.reading(12, 15), "once per dip");
        assert!(!b.reading(20, 15), "not re-armed under 25");
        assert!(!b.reading(14, 15));
        assert!(!b.reading(25, 15));
        assert!(b.reading(14, 15), "re-armed after charging to 25");
        assert!(!b.reading(5, 0));
    }

    fn stay(at: Point, day: i64, hour: u8, hours: i64, weekday: bool) -> Stay {
        let from = day * DAY_MS + i64::from(hour) * 3_600_000;
        Stay {
            at,
            from,
            to: from + hours * 3_600_000,
            day,
            start_hour: hour,
            weekday,
        }
    }

    #[test]
    fn suggestions() {
        let work = Point::new(-19.30, 146.75);
        let gym = Point::new(-19.28, 146.70);
        let mut stays: Vec<Stay> = (100..105)
            .map(|d| stay(offset(work, 20.0, 0.0), d, 8, 8, true))
            .collect();
        stays.extend((100..102).map(|d| stay(gym, d, 17, 3, true)));
        stays.push(stay(home().at, 100, 19, 11, true));
        let s = suggest(&stays, &[home()], &[], 105);
        assert_eq!(
            s.len(),
            1,
            "the gym is only 2 days; home is already a place"
        );
        assert_eq!((s[0].kind, s[0].days), (Kind::Work, 5));
        assert!(
            suggest(&stays, &[home()], &[work], 105).is_empty(),
            "Not now hides it"
        );
        assert!(
            suggest(&stays, &[home()], &[], 120).is_empty(),
            "older than 14 days"
        );
        let nights: Vec<Stay> = (100..104).map(|d| stay(gym, d, 20, 10, false)).collect();
        assert_eq!(suggest(&nights, &[], &[], 104)[0].kind, Kind::Home);
        assert!(may_suggest(0, DAY_MS) && !may_suggest(0, DAY_MS - 1));
    }
}
