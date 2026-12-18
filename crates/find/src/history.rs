//! Location history (handover §7.5, §9.3): points kept in day batches (`<personId>.h.<YYYY-MM-DD>.<n>`, one per 15
//! minutes of the day, so each stays small), stays worked out from them, how long it's kept (30 days by default, 60,
//! 90, 365, a typed 1 to 3650, or until deleted), and Delete history's "how far back", into the bin for 30 days.
//!
//! ```
//! use find::history::{batch_id, Keep};
//! assert_eq!(batch_id("p1", "2026-12-14", 9 * 60 + 41), "p1.h.2026-12-14.38");
//! assert_eq!(Keep::from_days(0), Keep::UntilDeleted);
//! assert_eq!(Keep::Days(30).line(), "30 days");
//! ```

use crate::geo::{metres, Point};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

/// One history point: [t, lat, lon, accuracy, km/h].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HPoint(pub i64, pub f64, pub f64, pub f64, pub f64);

impl HPoint {
    /// Where.
    pub fn at(&self) -> Point {
        Point::new(self.1, self.2)
    }
}

/// The batch a point goes in: the day and its quarter hour.
pub fn batch_id(person: &str, day: &str, minute_of_day: u32) -> String {
    format!("{person}.h.{day}.{}", minute_of_day / 15)
}

/// How long history is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// This many days.
    Days(u32),
    /// Until I delete it.
    UntilDeleted,
}

/// The choices on the Keep it for page.
pub const KEEP_CHOICES: [u32; 4] = [30, 60, 90, 365];

impl Keep {
    /// From `history.keep_days` (0 = until deleted; a typed number is kept within 1 to 3650).
    pub fn from_days(d: i64) -> Keep {
        if d <= 0 {
            Keep::UntilDeleted
        } else {
            Keep::Days(d.clamp(1, 3650) as u32)
        }
    }

    /// The row's value.
    pub fn line(self) -> String {
        match self {
            Keep::Days(1) => "1 day".into(),
            Keep::Days(d) => format!("{d} days"),
            Keep::UntilDeleted => "Until I delete it".into(),
        }
    }

    /// The oldest time kept at `now` (nightly clean-up clears older), or `None` to keep everything.
    pub fn cutoff(self, now: i64) -> Option<i64> {
        match self {
            Keep::Days(d) => Some(now - i64::from(d) * 86_400_000),
            Keep::UntilDeleted => None,
        }
    }

    /// Changing to a shorter keep asks once: "History older than 30 days will be cleared tonight."
    pub fn shorter_question(old: Keep, new: Keep) -> Option<String> {
        let shorter = match (old, new) {
            (Keep::UntilDeleted, Keep::Days(_)) => true,
            (Keep::Days(a), Keep::Days(b)) => b < a,
            _ => false,
        };
        match new {
            Keep::Days(d) if shorter => Some(format!(
                "History older than {} will be cleared tonight.",
                Keep::Days(d).line()
            )),
            _ => None,
        }
    }
}

/// Delete history's "How far back?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// Older than 6 months.
    Months6,
    /// Older than 1 year (the default).
    Year1,
    /// Older than 2 years.
    Years2,
    /// Older than 3 years.
    Years3,
    /// Before a date I pick.
    Before(Date),
    /// All of it.
    All,
}

impl Back {
    /// The radios, in order (Before a date is picked separately).
    pub fn word(self) -> &'static str {
        match self {
            Back::Months6 => "Older than 6 months",
            Back::Year1 => "1 year",
            Back::Years2 => "2 years",
            Back::Years3 => "3 years",
            Back::Before(_) => "Before a date I pick",
            Back::All => "All of it",
        }
    }

    /// The first day kept (everything before it goes), or `None` for all of it.
    pub fn first_kept(self, today: Date) -> Option<Date> {
        let span = match self {
            Back::Months6 => 6.months(),
            Back::Year1 => 1.year(),
            Back::Years2 => 2.years(),
            Back::Years3 => 3.years(),
            Back::Before(d) => return Some(d),
            Back::All => return None,
        };
        today.checked_sub(span).ok()
    }

    /// The card under the radios: "Everything before 14 December 2025", or "All of your history".
    pub fn card(self, today: Date) -> String {
        match self.first_kept(today) {
            Some(d) => format!("Everything before {}", long_date(d)),
            None => "All of your history".into(),
        }
    }
}

/// "14 December 2025".
pub fn long_date(d: Date) -> String {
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
    let m = MONTHS
        .get((d.month() as usize).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{} {m} {}", d.day(), d.year())
}

/// The local day of a time ("2026-12-14") and its minute of the day.
pub fn local_day(t: i64, tz: &TimeZone) -> Option<(String, u32)> {
    let z = Timestamp::from_millisecond(t).ok()?.to_zoned(tz.clone());
    let minute = u32::try_from(i32::from(z.hour()) * 60 + i32::from(z.minute())).ok()?;
    Some((z.date().to_string(), minute))
}

/// The day part of a batch id (`p1.h.2026-12-14.38` → `2026-12-14`).
pub fn batch_day(id: &str) -> Option<&str> {
    let rest = id.split_once(".h.")?.1;
    rest.split('.').next()
}

/// Whether a batch for `day` is cleared when everything before `first_kept` goes.
pub fn day_goes(day: &str, first_kept: Option<Date>) -> bool {
    match (day.parse::<Date>(), first_kept) {
        (Ok(d), Some(k)) => d < k,
        (Ok(_), None) => true,
        _ => false,
    }
}

/// A stay worked out from points: within 100 m for 10 minutes or more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StaySpan {
    /// Where (the middle).
    pub at: Point,
    /// From (ms).
    pub from: i64,
    /// To (ms).
    pub to: i64,
}

/// Stays: runs of points within 100 m of the run's first point lasting 10 minutes or more.
pub fn stays(points: &[HPoint]) -> Vec<StaySpan> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(first) = points.get(i) {
        let mut j = i;
        let (mut lat, mut lon, mut n) = (0.0, 0.0, 0.0);
        while let Some(p) = points.get(j) {
            if metres(first.at(), p.at()) > 100.0 {
                break;
            }
            lat += p.1;
            lon += p.2;
            n += 1.0;
            j += 1;
        }
        let last = points.get(j.saturating_sub(1)).unwrap_or(first);
        if last.0 - first.0 >= 10 * 60_000 {
            out.push(StaySpan {
                at: Point::new(lat / n, lon / n),
                from: first.0,
                to: last.0,
            });
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Kilometres along the points.
pub fn km(points: &[HPoint]) -> f64 {
    let km = points
        .windows(2)
        .filter_map(|w| Some(metres(w.first()?.at(), w.get(1)?.at())))
        .sum::<f64>()
        / 1000.0;
    // an empty sum is -0.0, which showed as "Travelled -0 km" (the phone check of 18 Dec)
    if km > 0.0 {
        km
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;
    use jiff::civil::date;

    #[test]
    fn no_points_is_nought_not_minus_nought() {
        assert_eq!(format!("{:.0} km", km(&[])), "0 km");
    }

    #[test]
    fn keeping() {
        assert_eq!(Keep::from_days(9999), Keep::Days(3650));
        assert_eq!(Keep::from_days(-3), Keep::UntilDeleted);
        assert_eq!(Keep::Days(30).cutoff(31 * 86_400_000), Some(86_400_000));
        assert_eq!(Keep::UntilDeleted.cutoff(5), None);
        assert_eq!(Keep::UntilDeleted.line(), "Until I delete it");
        assert_eq!(
            Keep::shorter_question(Keep::Days(90), Keep::Days(30)).as_deref(),
            Some("History older than 30 days will be cleared tonight.")
        );
        assert_eq!(Keep::shorter_question(Keep::Days(30), Keep::Days(90)), None);
        assert!(Keep::shorter_question(Keep::UntilDeleted, Keep::Days(365)).is_some());
    }

    #[test]
    fn delete_how_far_back() {
        let today = date(2026, 12, 14);
        assert_eq!(
            Back::Year1.card(today),
            "Everything before 14 December 2025"
        );
        assert_eq!(Back::Months6.first_kept(today), Some(date(2026, 6, 14)));
        assert_eq!(Back::All.card(today), "All of your history");
        assert_eq!(
            Back::Before(date(2026, 1, 2)).card(today),
            "Everything before 2 January 2026"
        );
        assert!(day_goes("2025-12-13", Back::Year1.first_kept(today)));
        assert!(!day_goes("2025-12-14", Back::Year1.first_kept(today)));
        assert!(day_goes("2020-01-01", None));
        assert!(!day_goes("nonsense", None));
        assert_eq!(batch_day("p1.h.2026-12-14.38"), Some("2026-12-14"));
    }

    #[test]
    fn local_days() {
        let tz = TimeZone::fixed(jiff::tz::offset(10));
        // 2026-12-13 23:30 UTC is 9:30 am on the 14th in Townsville
        let t = Timestamp::from_second(1_797_204_600)
            .unwrap()
            .as_millisecond();
        let (day, minute) = local_day(t, &tz).unwrap();
        assert_eq!(day, "2026-12-14");
        assert_eq!(batch_id("p1", &day, minute), "p1.h.2026-12-14.38");
    }

    #[test]
    fn stays_from_points() {
        let home = Point::new(-19.25, 146.8);
        let mut pts = Vec::new();
        for i in 0..12 {
            let p = offset(home, f64::from(i % 3) * 10.0, 0.0);
            pts.push(HPoint(i64::from(i) * 60_000, p.lat, p.lon, 10.0, 0.0));
        }
        for i in 0..5 {
            let p = offset(home, 1000.0 + f64::from(i) * 500.0, 0.0);
            pts.push(HPoint(
                720_000 + i64::from(i) * 60_000,
                p.lat,
                p.lon,
                10.0,
                30.0,
            ));
        }
        let s = stays(&pts);
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].from, s[0].to), (0, 660_000));
        assert!(km(&pts) > 2.9);
    }
}
