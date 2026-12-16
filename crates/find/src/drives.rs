//! Drives and drive reports (handover §8.5). A drive starts at Driving and ends at Still, and is kept only at 1 km and
//! 3 minutes or more. Its points are simplified (Douglas–Peucker, 10 m) when it ends. Top speed is the best 10-second
//! average, not a single fix. Reports: fast driving (over the setting for 30 s, one event per stretch), hard braking
//! and fast starts (the accelerometer's sustained push, confirmed by the GPS speed going the same way) and phone use
//! (the screen unlocked and on above 15 km/h for 10 s or more, in minutes).
//!
//! **Decided for Declan:** while driving the GPS gives a fix every 15 s, so a 15 km/h change "within 1 s" can't be
//! seen from GPS alone. The accelerometer leads (−0.4 g for 0.4 s braking, +0.35 g starting) and the GPS confirms the
//! speed fell or rose. These are starting values, tuned with recorded drives on the Pixel (part B).
//!
//! ```
//! use find::drives::top_speed;
//! assert_eq!(top_speed(&[(0, 50.0), (5_000, 90.0), (10_000, 70.0), (20_000, 40.0)]), 75.0);
//! ```

use crate::geo::{metres, simplify, Point};
use serde::{Deserialize, Serialize};

/// A drive is kept at this many metres or more…
pub const MIN_KM: f64 = 1.0;
/// …and this many ms or more.
pub const MIN_MS: i64 = 3 * 60_000;
/// Points are simplified to within this.
pub const SIMPLIFY_M: f64 = 10.0;
/// Fast driving must last this long.
pub const FAST_FOR_MS: i64 = 30_000;
/// Hard braking: the push (g, backwards).
pub const BRAKE_G: f64 = 0.4;
/// Fast start: the push (g, forwards).
pub const START_G: f64 = 0.35;
/// The push must last this long.
pub const PUSH_MS: i64 = 400;
/// Phone use counts above this speed…
pub const PHONE_KMH: f64 = 15.0;
/// …for this long or more.
pub const PHONE_MS: i64 = 10_000;

/// What happened on a drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    /// Over the fast-driving speed for 30 s.
    Fast,
    /// Hard braking.
    Braking,
    /// A fast start.
    Start,
    /// The phone in use while moving.
    Phone,
}

impl EventType {
    /// The words in a drive's list and the weekly card.
    pub fn word(self) -> &'static str {
        match self {
            EventType::Fast => "Fast driving",
            EventType::Braking => "Hard braking",
            EventType::Start => "Fast start",
            EventType::Phone => "Phone use",
        }
    }
}

/// One event on a drive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// What.
    #[serde(rename = "type")]
    pub kind: EventType,
    /// When (ms).
    pub t: i64,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Top km/h (fast), g (braking, start) or minutes (phone).
    pub value: f64,
}

/// A point on a drive: time, where, km/h.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrivePoint {
    /// When (ms).
    pub t: i64,
    /// Where.
    pub at: Point,
    /// km/h.
    pub kmh: f64,
}

/// A finished drive (the `drive` record's numbers).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Drive {
    /// Start (ms).
    pub start: i64,
    /// End (ms).
    pub end: i64,
    /// Distance in km (one decimal).
    pub km: f64,
    /// Minutes.
    pub minutes: i64,
    /// Average km/h.
    pub avg: f64,
    /// Top km/h (best 10-second average).
    pub top: f64,
    /// Simplified points.
    pub points: Vec<DrivePoint>,
    /// Events.
    pub events: Vec<Event>,
    /// "I was a passenger": out of reports, kept as a trip.
    #[serde(default)]
    pub passenger: bool,
}

/// The best 10-second average speed from (t, km/h) samples (time-weighted between samples).
pub fn top_speed(samples: &[(i64, f64)]) -> f64 {
    let mut best: f64 = 0.0;
    for (i, (t0, _)) in samples.iter().enumerate() {
        let end = t0 + 10_000;
        let (mut area, mut covered) = (0.0, 0i64);
        for w in samples.get(i..).unwrap_or(&[]).windows(2) {
            let (Some(a), Some(b)) = (w.first(), w.get(1)) else {
                continue;
            };
            if a.0 >= end {
                break;
            }
            let to = b.0.min(end);
            let span = to - a.0;
            if span <= 0 {
                continue;
            }
            // straight line between the two speeds
            let frac = span as f64 / (b.0 - a.0) as f64;
            let v_to = a.1 + (b.1 - a.1) * frac;
            area += (a.1 + v_to) / 2.0 * span as f64;
            covered += span;
        }
        if covered >= 10_000 {
            best = best.max(area / covered as f64);
        }
    }
    if best == 0.0 {
        best = samples.iter().map(|s| s.1).fold(0.0, f64::max);
    }
    best.round()
}

/// Fast driving stretches: over `limit` km/h for 30 s or more, one event per stretch (its top speed).
pub fn fast_events(points: &[DrivePoint], limit: f64) -> Vec<Event> {
    let mut out = Vec::new();
    let mut stretch: Option<(usize, f64)> = None;
    let close = |out: &mut Vec<Event>, from: usize, top: f64, last_t: i64| {
        if let Some(p) = points.get(from) {
            if last_t - p.t >= FAST_FOR_MS {
                out.push(Event {
                    kind: EventType::Fast,
                    t: p.t,
                    lat: p.at.lat,
                    lon: p.at.lon,
                    value: top.round(),
                });
            }
        }
    };
    let mut last_t = 0;
    for (i, p) in points.iter().enumerate() {
        if limit > 0.0 && p.kmh > limit {
            stretch = Some(match stretch {
                Some((from, top)) => (from, top.max(p.kmh)),
                None => (i, p.kmh),
            });
            last_t = p.t;
        } else if let Some((from, top)) = stretch.take() {
            close(&mut out, from, top, last_t);
        }
    }
    if let Some((from, top)) = stretch {
        close(&mut out, from, top, last_t);
    }
    out
}

/// One accelerometer reading along the direction of travel (g, + forwards), from Core's motion piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Push {
    /// When (ms).
    pub t: i64,
    /// g along the travel (forwards +).
    pub g: f64,
}

/// Hard braking and fast starts: a push held 0.4 s, confirmed by the speed before and after.
pub fn harsh_events(pushes: &[Push], points: &[DrivePoint]) -> Vec<Event> {
    let mut out = Vec::new();
    let mut run: Option<(i64, f64, bool)> = None;
    let speed_at = |t: i64, after: bool| -> Option<&DrivePoint> {
        if after {
            points.iter().find(|p| p.t >= t)
        } else {
            points.iter().rev().find(|p| p.t <= t)
        }
    };
    let finish = |from: i64, to: i64, peak: f64, braking: bool, out: &mut Vec<Event>| {
        if to - from < PUSH_MS {
            return;
        }
        let (Some(b), Some(a)) = (speed_at(from, false), speed_at(to, true)) else {
            return;
        };
        let confirmed = if braking {
            a.kmh < b.kmh
        } else {
            a.kmh > b.kmh
        };
        if confirmed && out.last().is_none_or(|e: &Event| from - e.t > 5_000) {
            let kind = if braking {
                EventType::Braking
            } else {
                EventType::Start
            };
            out.push(Event {
                kind,
                t: from,
                lat: b.at.lat,
                lon: b.at.lon,
                value: (peak.abs() * 100.0).round() / 100.0,
            });
        }
    };
    let mut last_t = 0;
    for p in pushes {
        let braking = p.g <= -BRAKE_G;
        let starting = p.g >= START_G;
        match run {
            Some((from, peak, b)) if (b && braking) || (!b && starting) => {
                run = Some((from, if b { peak.min(p.g) } else { peak.max(p.g) }, b));
            }
            Some((from, peak, b)) => {
                finish(from, last_t, peak, b, &mut out);
                run = (braking || starting).then_some((p.t, p.g, braking));
            }
            None if braking || starting => run = Some((p.t, p.g, braking)),
            None => {}
        }
        last_t = p.t;
    }
    if let Some((from, peak, b)) = run {
        finish(from, last_t, peak, b, &mut out);
    }
    out
}

/// The screen: unlocked and on from `from` to `to` (ms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InUse {
    /// Unlocked at.
    pub from: i64,
    /// Off (or locked) at.
    pub to: i64,
}

/// Phone use: each time the phone was in use above 15 km/h for 10 s or more becomes one event (value: minutes,
/// rounded up).
pub fn phone_events(uses: &[InUse], points: &[DrivePoint]) -> Vec<Event> {
    let mut out = Vec::new();
    for u in uses {
        // the moving part of the use: time between points above 15 km/h, clipped to the use
        let mut moving = 0;
        let mut first: Option<&DrivePoint> = None;
        for w in points.windows(2) {
            let (Some(a), Some(b)) = (w.first(), w.get(1)) else {
                continue;
            };
            if a.kmh.min(b.kmh) <= PHONE_KMH {
                continue;
            }
            let from = a.t.max(u.from);
            let to = b.t.min(u.to);
            if to > from {
                moving += to - from;
                first.get_or_insert(a);
            }
        }
        if moving >= PHONE_MS {
            let at = first.map(|p| p.at).unwrap_or(Point::new(0.0, 0.0));
            let minutes = ((moving + 59_999) / 60_000) as f64;
            out.push(Event {
                kind: EventType::Phone,
                t: u.from,
                lat: at.lat,
                lon: at.lon,
                value: minutes,
            });
        }
    }
    out
}

/// Records a drive as it happens.
#[derive(Debug, Clone, Default)]
pub struct Recorder {
    points: Vec<DrivePoint>,
    pushes: Vec<Push>,
    uses: Vec<InUse>,
}

impl Recorder {
    /// A kept fix during the drive.
    pub fn point(&mut self, t: i64, at: Point, kmh: f64) {
        self.points.push(DrivePoint { t, at, kmh });
    }

    /// Accelerometer readings along the travel (only near pushes are kept, to stay small).
    pub fn pushes(&mut self, ps: &[Push]) {
        self.pushes.extend(
            ps.iter()
                .filter(|p| p.g.abs() >= START_G.min(BRAKE_G) * 0.8),
        );
    }

    /// The phone was in use from–to.
    pub fn in_use(&mut self, from: i64, to: i64) {
        if to > from {
            self.uses.push(InUse { from, to });
        }
    }

    /// The points so far.
    pub fn points(&self) -> &[DrivePoint] {
        &self.points
    }

    /// The drive ends: the drive to keep, or `None` when it's under 1 km or 3 minutes. `fast_limit` 0 = off;
    /// `harsh` and `phone` are the report switches.
    pub fn finish(self, fast_limit: f64, harsh: bool, phone: bool) -> Option<Drive> {
        let (first, last) = (self.points.first()?, self.points.last()?);
        let km: f64 = self
            .points
            .windows(2)
            .filter_map(|w| Some(metres(w.first()?.at, w.get(1)?.at)))
            .sum::<f64>()
            / 1000.0;
        let ms = last.t - first.t;
        if km < MIN_KM || ms < MIN_MS {
            return None;
        }
        let samples: Vec<(i64, f64)> = self.points.iter().map(|p| (p.t, p.kmh)).collect();
        let mut events = fast_events(&self.points, fast_limit);
        if harsh {
            events.extend(harsh_events(&self.pushes, &self.points));
        }
        if phone {
            events.extend(phone_events(&self.uses, &self.points));
        }
        events.sort_by_key(|e| e.t);
        let pts: Vec<Point> = self.points.iter().map(|p| p.at).collect();
        let points = simplify(&pts, SIMPLIFY_M)
            .into_iter()
            .filter_map(|i| self.points.get(i).copied())
            .collect();
        Some(Drive {
            start: first.t,
            end: last.t,
            km: (km * 10.0).round() / 10.0,
            minutes: (ms + 30_000) / 60_000,
            avg: (km / (ms as f64 / 3_600_000.0)).round(),
            top: top_speed(&samples),
            points,
            events,
            passenger: false,
        })
    }
}

/// The weekly card's numbers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Week {
    /// Drives.
    pub drives: usize,
    /// km.
    pub km: f64,
    /// Change on last week (km).
    pub change_km: f64,
    /// Top km/h.
    pub top: f64,
    /// Fast driving events.
    pub fast: usize,
    /// Hard braking.
    pub braking: usize,
    /// Fast starts.
    pub starts: usize,
    /// Phone use.
    pub phone: usize,
}

/// The week's numbers (passenger drives left out of reports, still counted as trips is the app's choice: here out).
pub fn week(this: &[Drive], last: &[Drive]) -> Week {
    let driver = |d: &&Drive| !d.passenger;
    let km = |ds: &[Drive]| ds.iter().filter(driver).map(|d| d.km).sum::<f64>();
    let count = |t: EventType| {
        this.iter()
            .filter(driver)
            .flat_map(|d| &d.events)
            .filter(|e| e.kind == t)
            .count()
    };
    let k = km(this);
    Week {
        drives: this.iter().filter(driver).count(),
        km: (k * 10.0).round() / 10.0,
        change_km: ((k - km(last)) * 10.0).round() / 10.0,
        top: this
            .iter()
            .filter(driver)
            .map(|d| d.top)
            .fold(0.0, f64::max),
        fast: count(EventType::Fast),
        braking: count(EventType::Braking),
        starts: count(EventType::Start),
        phone: count(EventType::Phone),
    }
}

/// The weekly notification's words: "11 drives, 186 km. 2 times over 110 km/h".
pub fn week_line(w: &Week, fast_limit: f64) -> String {
    let drives = if w.drives == 1 {
        "1 drive".to_string()
    } else {
        format!("{} drives", w.drives)
    };
    let mut s = format!("{drives}, {} km", w.km.round());
    if w.fast > 0 && fast_limit > 0.0 {
        let times = if w.fast == 1 {
            "1 time".to_string()
        } else {
            format!("{} times", w.fast)
        };
        s.push_str(&format!(". {times} over {} km/h", fast_limit.round()));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;

    fn o() -> Point {
        Point::new(-35.22, 149.2)
    }

    /// A drive at a steady speed, a point every 15 s.
    fn steady(kmh: f64, minutes: i64) -> Recorder {
        let mut r = Recorder::default();
        let step = kmh / 3.6 * 15.0;
        for i in 0..=(minutes * 4) {
            r.point(i * 15_000, offset(o(), step * i as f64, 0.0), kmh);
        }
        r
    }

    #[test]
    fn short_drives_arent_kept() {
        assert!(
            steady(60.0, 2).finish(110.0, true, true).is_none(),
            "2 minutes"
        );
        assert!(steady(15.0, 3).finish(110.0, true, true).is_none(), "750 m");
        let d = steady(60.0, 10).finish(110.0, true, true).unwrap();
        assert_eq!((d.km, d.minutes, d.avg, d.top), (10.0, 10, 60.0, 60.0));
        assert_eq!(d.points.len(), 2, "a straight road is two points");
        assert!(d.events.is_empty());
    }

    #[test]
    fn top_speed_is_ten_seconds_not_one_fix() {
        // one wild 150 between 60s doesn't make the top 150
        let s = [(0, 60.0), (1_000, 150.0), (2_000, 60.0), (12_000, 60.0)];
        assert!(top_speed(&s) < 75.0);
        assert_eq!(top_speed(&[(0, 50.0)]), 50.0);
    }

    #[test]
    fn fast_driving_is_one_event_per_stretch() {
        let mut pts = Vec::new();
        let kmh = [100.0, 115.0, 118.0, 121.0, 116.0, 100.0, 112.0, 100.0];
        for (i, v) in kmh.iter().enumerate() {
            pts.push(DrivePoint {
                t: i as i64 * 15_000,
                at: o(),
                kmh: *v,
            });
        }
        let e = fast_events(&pts, 110.0);
        assert_eq!(e.len(), 1, "the second stretch is one point (under 30 s)");
        assert_eq!((e[0].t, e[0].value), (15_000, 121.0));
        assert!(fast_events(&pts, 0.0).is_empty(), "off");
    }

    #[test]
    fn harsh_needs_the_push_and_the_speed() {
        let pts = vec![
            DrivePoint {
                t: 0,
                at: o(),
                kmh: 60.0,
            },
            DrivePoint {
                t: 15_000,
                at: o(),
                kmh: 20.0,
            },
            DrivePoint {
                t: 30_000,
                at: o(),
                kmh: 50.0,
            },
        ];
        let brake: Vec<Push> = (0..30)
            .map(|i| Push {
                t: 10_000 + i * 20,
                g: -0.5,
            })
            .collect();
        let e = harsh_events(&brake, &pts);
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].kind, e[0].value), (EventType::Braking, 0.5));
        // a pothole: a short jolt isn't braking
        let jolt: Vec<Push> = (0..5)
            .map(|i| Push {
                t: 10_000 + i * 20,
                g: -1.2,
            })
            .collect();
        assert!(harsh_events(&jolt, &pts).is_empty());
        // a push forwards while the speed fell isn't a fast start
        let push: Vec<Push> = (0..30)
            .map(|i| Push {
                t: 5_000 + i * 20,
                g: 0.4,
            })
            .collect();
        assert!(harsh_events(&push, &pts).is_empty());
        let start: Vec<Push> = (0..30)
            .map(|i| Push {
                t: 20_000 + i * 20,
                g: 0.4,
            })
            .collect();
        assert_eq!(harsh_events(&start, &pts)[0].kind, EventType::Start);
    }

    #[test]
    fn phone_use_counts_moving_minutes() {
        let r = steady(60.0, 10);
        let pts = r.points().to_vec();
        let e = phone_events(
            &[InUse {
                from: 60_000,
                to: 150_000,
            }],
            &pts,
        );
        assert_eq!((e.len(), e[0].value), (1, 2.0), "90 s is 2 minutes");
        assert!(
            phone_events(
                &[InUse {
                    from: 60_000,
                    to: 65_000
                }],
                &pts
            )
            .is_empty(),
            "5 s isn't use"
        );
        let parked: Vec<DrivePoint> = pts.iter().map(|p| DrivePoint { kmh: 0.0, ..*p }).collect();
        assert!(
            phone_events(
                &[InUse {
                    from: 0,
                    to: 600_000
                }],
                &parked
            )
            .is_empty(),
            "at the lights"
        );
    }

    #[test]
    fn the_week() {
        let mut a = steady(60.0, 10).finish(110.0, true, true).unwrap();
        a.events.push(Event {
            kind: EventType::Fast,
            t: 0,
            lat: 0.0,
            lon: 0.0,
            value: 121.0,
        });
        let mut p = a.clone();
        p.passenger = true;
        let w = week(&[a.clone(), a.clone(), p], &[a]);
        assert_eq!((w.drives, w.km, w.change_km, w.fast), (2, 20.0, 10.0, 2));
        assert_eq!(
            week_line(&w, 110.0),
            "2 drives, 20 km. 2 times over 110 km/h"
        );
        assert_eq!(
            week_line(
                &Week {
                    drives: 1,
                    km: 4.0,
                    ..Week::default()
                },
                110.0
            ),
            "1 drive, 4 km"
        );
    }
}
