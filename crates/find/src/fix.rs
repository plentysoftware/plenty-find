//! Fixes and the filter every fix goes through (handover §8.1): fixes worse than 100 m are dropped, jumps faster than
//! 300 km/h are dropped, and the rest are smoothed by a simple Kalman filter (our own: position with a variance that
//! grows with time at a speed-dependent rate, and shrinks with each fix's accuracy).
//!
//! ```
//! use find::fix::{Filter, Fix};
//! let mut f = Filter::default();
//! assert!(f.add(Fix::at(0, -19.25, 146.80, 10.0)).is_some());
//! assert!(f.add(Fix::at(1_000, -19.25, 146.80, 250.0)).is_none(), "too rough");
//! assert!(f.add(Fix::at(2_000, -18.25, 146.80, 10.0)).is_none(), "111 km in a second");
//! ```

use crate::geo::{from_xy, metres, to_xy, Point};
use serde::{Deserialize, Serialize};

/// Fixes rougher than this are dropped.
pub const MAX_ACCURACY_M: f64 = 100.0;
/// Fixes implying a speed over this are dropped.
pub const MAX_JUMP_KMH: f64 = 300.0;

/// Where a fix came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The GPS.
    #[default]
    Gps,
    /// The network (Wi-Fi and towers).
    Network,
    /// Another app's fix, heard for free.
    Passive,
}

/// One position from the phone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fix {
    /// When, ms since 1970.
    pub t: i64,
    /// Where.
    pub at: Point,
    /// Accuracy in metres (68%).
    pub accuracy_m: f64,
    /// Speed in m/s, when the phone gave one.
    pub speed_ms: Option<f64>,
    /// Heading in degrees, when moving.
    pub heading: Option<f64>,
    /// Where it came from.
    pub source: Source,
}

impl Fix {
    /// A GPS fix without speed (tests and imports).
    pub fn at(t: i64, lat: f64, lon: f64, accuracy_m: f64) -> Fix {
        Fix {
            t,
            at: Point::new(lat, lon),
            accuracy_m,
            speed_ms: None,
            heading: None,
            source: Source::Gps,
        }
    }

    /// The same fix with a speed in km/h.
    pub fn with_kmh(mut self, kmh: f64) -> Fix {
        self.speed_ms = Some(kmh / 3.6);
        self
    }

    /// Speed in km/h (0 without one).
    pub fn kmh(&self) -> f64 {
        self.speed_ms.map(|s| s * 3.6).unwrap_or(0.0)
    }

    /// From the shell's line: `t lat lon accuracy speed heading source` (speed and heading `-` when missing).
    pub fn from_line(line: &str) -> Option<Fix> {
        let mut it = line.split_whitespace();
        let t = it.next()?.parse().ok()?;
        let lat = it.next()?.parse().ok()?;
        let lon = it.next()?.parse().ok()?;
        let accuracy_m: f64 = it.next()?.parse().ok()?;
        let num = |s: Option<&str>| {
            s.and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite())
        };
        let speed_ms = num(it.next());
        let heading = num(it.next());
        let source = match it.next() {
            Some("network") => Source::Network,
            Some("passive") => Source::Passive,
            _ => Source::Gps,
        };
        let f = Fix {
            t,
            at: Point::new(lat, lon),
            accuracy_m,
            speed_ms,
            heading,
            source,
        };
        (f.at.is_valid() && accuracy_m.is_finite() && accuracy_m >= 0.0).then_some(f)
    }
}

/// The filter: drops bad fixes and smooths the rest.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    last: Option<Fix>,
    /// The smoothed estimate and its variance (m²).
    est: Option<(Point, f64, i64)>,
}

impl Filter {
    /// Takes a fix; gives the smoothed fix to keep, or `None` when it's dropped.
    pub fn add(&mut self, f: Fix) -> Option<Fix> {
        if !f.at.is_valid() || f.accuracy_m.is_nan() || f.accuracy_m > MAX_ACCURACY_M {
            return None;
        }
        if let Some(last) = self.last {
            if f.t <= last.t {
                return None;
            }
            let secs = (f.t - last.t) as f64 / 1000.0;
            let d = (metres(last.at, f.at) - f.accuracy_m.max(last.accuracy_m)).max(0.0);
            if d / secs * 3.6 > MAX_JUMP_KMH {
                return None;
            }
        }
        self.last = Some(f);
        let r = f.accuracy_m.max(1.0).powi(2);
        let out = match self.est {
            None => (f.at, r),
            Some((p, var, t0)) => {
                let secs = ((f.t - t0) as f64 / 1000.0).max(0.0);
                // how far it could have moved: walking pace, or the fix's own speed
                let q = f.speed_ms.unwrap_or(1.5).max(1.5);
                let var = var + (secs * q).powi(2);
                let k = var / (var + r);
                let (x, y) = to_xy(p, f.at);
                (from_xy(p, x * k, y * k), (1.0 - k) * var)
            }
        };
        self.est = Some((out.0, out.1, f.t));
        Some(Fix {
            at: out.0,
            accuracy_m: out.1.sqrt(),
            ..f
        })
    }

    /// The last fix kept, before smoothing.
    pub fn last(&self) -> Option<Fix> {
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;

    #[test]
    fn lines_from_the_shell() {
        let f = Fix::from_line("1000 -19.25 146.8 8.5 16.7 90 gps").unwrap();
        assert_eq!(f.t, 1000);
        assert!((f.kmh() - 60.12).abs() < 0.01);
        let f = Fix::from_line("1000 -19.25 146.8 30 - - network").unwrap();
        assert_eq!((f.speed_ms, f.source), (None, Source::Network));
        assert!(Fix::from_line("1000 -99 146.8 8").is_none());
        assert!(Fix::from_line("garbage").is_none());
    }

    #[test]
    fn smoothing_pulls_rough_fixes_toward_good_ones() {
        let o = Point::new(-19.25, 146.8);
        let mut f = Filter::default();
        f.add(Fix::at(0, o.lat, o.lon, 5.0)).unwrap();
        let rough = offset(o, 60.0, 0.0);
        let s = f.add(Fix::at(1_000, rough.lat, rough.lon, 60.0)).unwrap();
        let moved = metres(o, s.at);
        assert!(
            moved < 10.0,
            "a rough fix moves the estimate a little: {moved}"
        );
        // a good fix far enough along is mostly believed
        let good = offset(o, 100.0, 0.0);
        let s = f.add(Fix::at(60_000, good.lat, good.lon, 5.0)).unwrap();
        assert!(metres(good, s.at) < 5.0);
    }

    #[test]
    fn old_and_repeated_fixes_are_dropped() {
        let mut f = Filter::default();
        f.add(Fix::at(5_000, -19.25, 146.8, 5.0)).unwrap();
        assert!(f.add(Fix::at(5_000, -19.25, 146.8, 5.0)).is_none());
        assert!(f.add(Fix::at(4_000, -19.25, 146.8, 5.0)).is_none());
        // 100 km/h is fine
        let p = offset(Point::new(-19.25, 146.8), 278.0, 0.0);
        assert!(f.add(Fix::at(15_000, p.lat, p.lon, 5.0)).is_some());
    }
}
