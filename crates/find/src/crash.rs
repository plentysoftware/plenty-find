//! Crash detection (handover §8.6), worked out on the phone. Active only while driving with 30 km/h or more in the
//! last 30 s, a battery over 10%, joined to a server, and `crash.on` (the caller's [`may_run`]). **All three** must
//! happen:
//! 1. a jolt: the accelerometer's magnitude at **4 g or more**, held over 60 ms;
//! 2. the speed falls from 30 km/h or more to **under 5 km/h within 10 s** of the jolt;
//! 3. the phone then stays put (no fix more than 30 m away) for **20 s**.
//!
//! One detection per 5 minutes. It can miss a crash or mistake a bump for one: the words say so everywhere. The tests
//! play recorded-style traces (driving, potholes, speed bumps, a dropped phone, a slammed door, hard braking) and
//! none may give a detection.
//!
//! ```
//! use find::crash::may_run;
//! assert!(may_run(true, 42.0, 60, true, true));
//! assert!(!may_run(true, 42.0, 9, true, true), "battery at 9%");
//! ```

use crate::geo::{metres, Point};

/// The jolt (g).
pub const JOLT_G: f64 = 4.0;
/// Held over this long (ms).
pub const JOLT_MS: i64 = 60;
/// The speed before (km/h).
pub const FROM_KMH: f64 = 30.0;
/// The speed after (km/h).
pub const TO_KMH: f64 = 5.0;
/// Within this long of the jolt.
pub const STOP_WITHIN_MS: i64 = 10_000;
/// Then still for this long.
pub const STILL_MS: i64 = 20_000;
/// Still means within this many metres.
pub const STILL_M: f64 = 30.0;
/// One detection per this long.
pub const GAP_MS: i64 = 5 * 60_000;

/// Whether the detector may run: driving, 30 km/h or more in the last 30 s, battery over 10%, joined, switched on.
pub fn may_run(
    driving: bool,
    top_kmh_last_30s: f64,
    battery_pct: u8,
    joined: bool,
    on: bool,
) -> bool {
    driving && top_kmh_last_30s >= FROM_KMH && battery_pct > 10 && joined && on
}

/// A possible crash.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crash {
    /// The jolt's time (ms).
    pub t: i64,
    /// Where the phone stopped.
    pub at: Point,
    /// The speed just before (km/h).
    pub kmh: f64,
    /// The jolt's peak (g).
    pub peak_g: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    Watching,
    /// A jolt at t with the speed before it.
    Jolted {
        t: i64,
        before: f64,
        peak: f64,
    },
    /// Stopped at `at` since `since`.
    Stopped {
        t: i64,
        before: f64,
        peak: f64,
        at: Point,
        since: i64,
    },
}

/// The detector.
#[derive(Debug, Clone)]
pub struct Detector {
    stage: Stage,
    run: Option<(i64, i64, f64)>,
    last_speed: Option<(i64, f64)>,
    last_detection: Option<i64>,
}

impl Default for Detector {
    fn default() -> Detector {
        Detector {
            stage: Stage::Watching,
            run: None,
            last_speed: None,
            last_detection: None,
        }
    }
}

impl Detector {
    /// Accelerometer readings: (ms, magnitude in g). Gives nothing; a jolt moves the detector on.
    pub fn accel(&mut self, samples: &[(i64, f64)]) {
        for &(t, g) in samples {
            if g >= JOLT_G {
                let (from, _, peak) = self.run.unwrap_or((t, t, g));
                self.run = Some((from, t, peak.max(g)));
            } else if let Some((from, to, peak)) = self.run.take() {
                self.jolt(from, to, peak);
            }
        }
    }

    fn jolt(&mut self, from: i64, to: i64, peak: f64) {
        if to - from < JOLT_MS {
            return;
        }
        if self.last_detection.is_some_and(|d| from - d < GAP_MS) {
            return;
        }
        let before = self
            .last_speed
            .filter(|(t, _)| from - t <= 30_000)
            .map(|(_, k)| k)
            .unwrap_or(0.0);
        if before >= FROM_KMH && matches!(self.stage, Stage::Watching) {
            self.stage = Stage::Jolted {
                t: from,
                before,
                peak,
            };
        }
    }

    /// A kept fix (ms, where, km/h). Gives a possible crash once all three have happened.
    pub fn fix(&mut self, t: i64, at: Point, kmh: f64) -> Option<Crash> {
        let out = match self.stage {
            Stage::Watching => None,
            Stage::Jolted {
                t: jt,
                before,
                peak,
            } => {
                if kmh < TO_KMH && t - jt <= STOP_WITHIN_MS {
                    self.stage = Stage::Stopped {
                        t: jt,
                        before,
                        peak,
                        at,
                        since: t,
                    };
                } else if t - jt > STOP_WITHIN_MS {
                    self.stage = Stage::Watching;
                }
                None
            }
            Stage::Stopped {
                t: jt,
                before,
                peak,
                at: stop,
                since,
            } => {
                if metres(stop, at) > STILL_M || kmh >= TO_KMH {
                    self.stage = Stage::Watching;
                    None
                } else if t - since >= STILL_MS {
                    self.stage = Stage::Watching;
                    self.last_detection = Some(jt);
                    Some(Crash {
                        t: jt,
                        at: stop,
                        kmh: before,
                        peak_g: peak,
                    })
                } else {
                    None
                }
            }
        };
        self.last_speed = Some((t, kmh));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;

    /// A trace: 50 Hz accelerometer magnitudes and fixes every second.
    struct Trace {
        accel: Vec<(i64, f64)>,
        fixes: Vec<(i64, f64, f64)>,
    }

    /// Driving at `kmh` for `secs`, road noise around 1 g.
    fn drive(start: i64, secs: i64, kmh: f64) -> Trace {
        let accel = (0..secs * 50)
            .map(|i| (start + i * 20, 1.0 + 0.3 * ((i % 7) as f64 / 7.0 - 0.5)))
            .collect();
        let fixes = (0..secs).map(|i| (start + i * 1000, kmh, 0.0)).collect();
        Trace { accel, fixes }
    }

    fn spike(t: &mut Trace, at: i64, ms: i64, g: f64) {
        for s in t.accel.iter_mut().filter(|s| s.0 >= at && s.0 < at + ms) {
            s.1 = g;
        }
    }

    /// Plays a trace into a detector, fixes moving north by speed; gives every detection.
    fn play(t: &Trace) -> Vec<Crash> {
        let mut d = Detector::default();
        let mut out = Vec::new();
        let mut north = 0.0;
        let mut ai = 0;
        for &(ft, kmh, _) in &t.fixes {
            let upto = t.accel.iter().skip(ai).take_while(|s| s.0 <= ft).count();
            d.accel(t.accel.get(ai..ai + upto).unwrap_or(&[]));
            ai += upto;
            north += kmh / 3.6;
            if let Some(c) = d.fix(ft, offset(Point::new(-19.25, 146.8), north, 0.0), kmh) {
                out.push(c);
            }
        }
        out
    }

    /// Speeds from `a` to `b` over `secs`, then held.
    fn speeds(t: &mut Trace, from: i64, secs: i64, a: f64, b: f64) {
        for f in t.fixes.iter_mut().filter(|f| f.0 >= from) {
            let k = ((f.0 - from) as f64 / (secs * 1000) as f64).min(1.0);
            f.1 = a + (b - a) * k;
        }
    }

    #[test]
    fn a_crash_is_found_once() {
        let mut t = drive(0, 90, 60.0);
        spike(&mut t, 30_000, 120, 7.5);
        speeds(&mut t, 30_000, 3, 60.0, 0.0);
        let found = play(&t);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].t, found[0].kmh, found[0].peak_g),
            (30_000, 60.0, 7.5)
        );
    }

    #[test]
    fn no_false_alarms() {
        // plain driving
        assert!(play(&drive(0, 120, 80.0)).is_empty());
        // a pothole: 5 g for 20 ms
        let mut t = drive(0, 60, 60.0);
        spike(&mut t, 20_000, 20, 5.0);
        assert!(play(&t).is_empty());
        // a speed bump taken slowly: 2.5 g for 200 ms, then stopping at the lights
        let mut t = drive(0, 60, 40.0);
        spike(&mut t, 20_000, 200, 2.5);
        speeds(&mut t, 20_000, 6, 40.0, 0.0);
        assert!(play(&t).is_empty());
        // the phone dropped in the footwell: 8 g for 40 ms
        let mut t = drive(0, 60, 60.0);
        spike(&mut t, 20_000, 40, 8.0);
        speeds(&mut t, 20_000, 6, 60.0, 0.0);
        assert!(play(&t).is_empty());
        // a slammed door, parked
        let mut t = drive(0, 60, 0.0);
        spike(&mut t, 20_000, 100, 4.5);
        assert!(play(&t).is_empty());
        // hard braking to a stop, no jolt
        let mut t = drive(0, 60, 70.0);
        speeds(&mut t, 20_000, 4, 70.0, 0.0);
        assert!(play(&t).is_empty());
        // a big jolt but driving on (a kerb at speed)
        let mut t = drive(0, 60, 60.0);
        spike(&mut t, 20_000, 100, 5.0);
        assert!(play(&t).is_empty());
        // a jolt and a stop, but moving off again inside 20 s
        let mut t = drive(0, 60, 60.0);
        spike(&mut t, 20_000, 100, 5.0);
        speeds(&mut t, 20_000, 3, 60.0, 0.0);
        speeds(&mut t, 30_000, 5, 0.0, 30.0);
        assert!(play(&t).is_empty());
    }

    #[test]
    fn one_per_five_minutes() {
        let mut t = drive(0, 120, 60.0);
        spike(&mut t, 10_000, 100, 6.0);
        speeds(&mut t, 10_000, 3, 60.0, 0.0);
        let mut later = drive(45_000, 75, 60.0);
        spike(&mut later, 60_000, 100, 6.0);
        speeds(&mut later, 60_000, 3, 60.0, 0.0);
        t.accel.retain(|a| a.0 < 45_000);
        t.fixes.retain(|f| f.0 < 45_000);
        t.accel.extend(later.accel);
        t.fixes.extend(later.fixes);
        assert_eq!(play(&t).len(), 1);
        assert!(!may_run(false, 60.0, 80, true, true));
        assert!(!may_run(true, 25.0, 80, true, true));
        assert!(
            !may_run(true, 60.0, 80, false, true),
            "no server: nobody to tell"
        );
    }
}
