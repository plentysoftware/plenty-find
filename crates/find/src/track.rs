//! The tracking modes (handover §8.1), the heart of Find's battery life. The machine takes each kept fix and the
//! clock, and says which mode the phone is in and what the shell should listen to ([`Ask`]): GPS off while still
//! (the significant-motion sensor and the passive provider wake it), a fix every minute or 100 m walking, every 15 s
//! driving, every 5 s while someone's watching, half as often on a low battery.
//!
//! ```
//! use find::track::{Machine, Mode, Rates};
//! use find::fix::Fix;
//! let mut m = Machine::new(Rates::default());
//! m.add(&Fix::at(0, -35.22, 149.2, 5.0).with_kmh(60.0));
//! m.add(&Fix::at(31_000, -35.22, 149.21, 5.0).with_kmh(62.0));
//! assert_eq!(m.mode(), Mode::Driving);
//! assert_eq!(m.ask(31_000).gps_every_s, Some(15));
//! ```

use crate::fix::Fix;
use crate::geo::metres;
use serde::{Deserialize, Serialize};

/// Driving starts at this speed (km/h) held for [`DRIVE_AFTER_MS`].
pub const DRIVE_KMH: f64 = 25.0;
/// How long the speed must stay at driving pace.
pub const DRIVE_AFTER_MS: i64 = 30_000;
/// A drive ends under this speed (km/h) held for [`STOP_AFTER_MS`].
pub const STOP_KMH: f64 = 5.0;
/// How long the phone must be that slow.
pub const STOP_AFTER_MS: i64 = 4 * 60_000;
/// Still: no fix moved more than this in [`STILL_AFTER_MS`].
pub const STILL_M: f64 = 50.0;
/// The time for still.
pub const STILL_AFTER_MS: i64 = 5 * 60_000;
/// How long a watched phone stays live after the last renewal.
pub const WATCH_FOR_MS: i64 = 10 * 60_000;

/// What the phone is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Not moving: GPS off.
    #[default]
    Still,
    /// Moving under 25 km/h.
    Walking,
    /// 25 km/h or more for 30 s.
    Driving,
}

impl Mode {
    /// The word in the `location` record's `state`.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Still => "still",
            Mode::Walking => "walking",
            Mode::Driving => "driving",
        }
    }
}

/// The rates from Settings › Sharing my location.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    /// `rate.driving`: seconds between fixes while driving (10, 15 or 30).
    pub driving_s: u32,
    /// `rate.walking`: seconds between fixes walking (60, 120 or 300).
    pub walking_s: u32,
    /// The distance that goes with it (100, 200 or 500 m).
    pub walking_m: u32,
    /// `battery.slow_below`: the low battery line in % (0 = never).
    pub slow_below: u8,
}

impl Default for Rates {
    fn default() -> Rates {
        Rates {
            driving_s: 15,
            walking_s: 60,
            walking_m: 100,
            slow_below: 15,
        }
    }
}

impl Rates {
    /// The walking choice from its setting value (`60`, `120`, `300`).
    pub fn walking(seconds: u32) -> (u32, u32) {
        match seconds {
            120 => (120, 200),
            300 => (300, 500),
            _ => (60, 100),
        }
    }
}

/// What the shell should listen to now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ask {
    /// GPS and network every this many seconds; `None` = GPS off.
    pub gps_every_s: Option<u32>,
    /// …or after this many metres.
    pub min_distance_m: u32,
    /// The passive provider (other apps' fixes, free).
    pub passive: bool,
    /// The significant-motion one-shot (wakes Find when still).
    pub significant_motion: bool,
    /// The accelerometer at 50 Hz (crash detection and harsh driving).
    pub accelerometer: bool,
    /// The screen unlocked and screen on signals (phone in use while driving).
    pub screen_signals: bool,
    /// Send what's waiting every this many seconds (0 = at once).
    pub send_every_s: u32,
    /// Live: every fix is sent at once.
    pub live: bool,
}

/// The machine.
#[derive(Debug, Clone)]
pub struct Machine {
    rates: Rates,
    mode: Mode,
    /// Recent fixes (time, point, km/h), the last 5 minutes.
    recent: Vec<(i64, crate::geo::Point, f64)>,
    fast_since: Option<i64>,
    slow_since: Option<i64>,
    watched_until: i64,
    battery: Option<(u8, bool)>,
    paused: bool,
    crash_on: bool,
    last_heard: i64,
}

impl Machine {
    /// Starting still.
    pub fn new(rates: Rates) -> Machine {
        Machine {
            rates,
            mode: Mode::Still,
            recent: Vec::new(),
            fast_since: None,
            slow_since: None,
            watched_until: 0,
            battery: None,
            paused: false,
            crash_on: true,
            last_heard: 0,
        }
    }

    /// New rates from Settings.
    pub fn set_rates(&mut self, rates: Rates) {
        self.rates = rates;
    }

    /// The battery (percent, charging).
    pub fn set_battery(&mut self, pct: u8, charging: bool) {
        self.battery = Some((pct, charging));
    }

    /// Pause sharing on or off.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Whether crash detection may run (joined, `crash.on`).
    pub fn set_crash_on(&mut self, on: bool) {
        self.crash_on = on;
    }

    /// Someone's watching until this time (a renewal, or crash and help's hour).
    pub fn watch_until(&mut self, until: i64) {
        self.watched_until = self.watched_until.max(until);
    }

    /// The mode now.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Whether someone's watching at `now`.
    pub fn watched(&self, now: i64) -> bool {
        now < self.watched_until
    }

    /// Whether the battery is under the line and not charging.
    pub fn low_battery(&self) -> bool {
        matches!(self.battery, Some((p, false)) if self.rates.slow_below > 0 && p < self.rates.slow_below)
    }

    /// Whether the battery is over 10% (crash detection needs it).
    fn battery_ok(&self) -> bool {
        self.battery.is_none_or(|(p, charging)| charging || p > 10)
    }

    /// The `location` record's state word.
    pub fn state(&self, now: i64) -> &'static str {
        if self.paused {
            "paused"
        } else if self.watched(now) {
            "watched"
        } else {
            self.mode.key()
        }
    }

    /// Takes a kept fix; gives the new mode when it changed.
    pub fn add(&mut self, f: &Fix) -> Option<Mode> {
        let kmh = f.kmh();
        self.last_heard = f.t;
        self.recent.push((f.t, f.at, kmh));
        self.recent.retain(|(t, _, _)| f.t - t <= STILL_AFTER_MS);
        let before = self.mode;
        if kmh >= DRIVE_KMH {
            self.fast_since.get_or_insert(f.t);
        } else {
            self.fast_since = None;
        }
        if kmh < STOP_KMH {
            self.slow_since.get_or_insert(f.t);
        } else {
            self.slow_since = None;
        }
        match self.mode {
            Mode::Driving => {
                if self.slow_since.is_some_and(|s| f.t - s >= STOP_AFTER_MS) {
                    self.mode = Mode::Still;
                    self.recent.clear();
                    self.recent.push((f.t, f.at, kmh));
                }
            }
            _ => {
                if self.fast_since.is_some_and(|s| f.t - s >= DRIVE_AFTER_MS) {
                    self.mode = Mode::Driving;
                } else if self.mode == Mode::Still && self.moved_from_first(f) > STILL_M {
                    self.mode = Mode::Walking;
                } else if self.mode == Mode::Walking && self.is_still(f.t) {
                    self.mode = Mode::Still;
                }
            }
        }
        (self.mode != before).then_some(self.mode)
    }

    fn moved_from_first(&self, f: &Fix) -> f64 {
        self.recent
            .first()
            .map(|(_, p, _)| metres(*p, f.at))
            .unwrap_or(0.0)
    }

    fn is_still(&self, now: i64) -> bool {
        let Some((t0, p0, _)) = self.recent.first() else {
            return false;
        };
        now - t0 >= STILL_AFTER_MS - 1
            && self
                .recent
                .iter()
                .all(|(_, p, _)| metres(*p0, *p) <= STILL_M)
    }

    /// The clock, without a fix: a walking phone with no fix moving 50 m in 5 minutes goes still.
    pub fn tick(&mut self, now: i64) -> Option<Mode> {
        if self.mode == Mode::Walking && now - self.last_heard >= STILL_AFTER_MS {
            self.mode = Mode::Still;
            self.recent.clear();
            return Some(Mode::Still);
        }
        None
    }

    /// The significant-motion sensor fired: listen again (still → walking until fixes say otherwise).
    pub fn woke(&mut self, now: i64) -> Option<Mode> {
        if self.mode == Mode::Still {
            self.mode = Mode::Walking;
            self.last_heard = now;
            self.recent.retain(|(t, _, _)| now - t <= STILL_AFTER_MS);
            return Some(Mode::Walking);
        }
        None
    }

    /// What the shell should listen to now.
    pub fn ask(&self, now: i64) -> Ask {
        let low = self.low_battery();
        let slow = |s: u32| if low { s * 2 } else { s };
        let driving = self.mode == Mode::Driving;
        let mut a = Ask {
            passive: true,
            accelerometer: driving && self.crash_on && self.battery_ok(),
            screen_signals: driving,
            ..Ask::default()
        };
        match self.mode {
            Mode::Still => {
                a.significant_motion = true;
                a.send_every_s = 0;
            }
            Mode::Walking => {
                a.gps_every_s = Some(slow(self.rates.walking_s));
                a.min_distance_m = self.rates.walking_m;
                a.send_every_s = 60;
            }
            Mode::Driving => {
                a.gps_every_s = Some(slow(self.rates.driving_s));
                a.send_every_s = 15;
            }
        }
        if self.watched(now) && !self.paused {
            a.gps_every_s = Some(if low { 15 } else { 5 });
            a.min_distance_m = 0;
            a.significant_motion = false;
            a.live = true;
            a.send_every_s = 0;
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{offset, Point};

    fn at(t: i64, north_m: f64, kmh: f64) -> Fix {
        let p = offset(Point::new(-35.22, 149.2), north_m, 0.0);
        Fix::at(t, p.lat, p.lon, 5.0).with_kmh(kmh)
    }

    #[test]
    fn still_walking_driving_still() {
        let mut m = Machine::new(Rates::default());
        assert_eq!(m.ask(0).gps_every_s, None);
        assert!(m.ask(0).significant_motion && m.ask(0).passive);
        assert_eq!(m.add(&at(0, 0.0, 0.0)), None);
        assert_eq!(m.add(&at(60_000, 80.0, 5.0)), Some(Mode::Walking));
        assert_eq!(m.ask(60_000).gps_every_s, Some(60));
        assert_eq!(m.ask(60_000).min_distance_m, 100);
        // 25 km/h for under 30 s isn't a drive yet
        assert_eq!(m.add(&at(70_000, 200.0, 30.0)), None);
        assert_eq!(m.add(&at(90_000, 400.0, 40.0)), None);
        assert_eq!(m.add(&at(100_000, 600.0, 50.0)), Some(Mode::Driving));
        let a = m.ask(100_000);
        assert_eq!(a.gps_every_s, Some(15));
        assert!(a.accelerometer && a.screen_signals);
        // stopped at lights for 3 minutes: still driving
        for i in 0..12 {
            m.add(&at(110_000 + i * 15_000, 700.0, 0.0));
        }
        assert_eq!(m.mode(), Mode::Driving);
        assert_eq!(
            m.add(&at(110_000 + 17 * 15_000, 700.0, 0.0)),
            Some(Mode::Still)
        );
    }

    #[test]
    fn walking_goes_still_after_five_quiet_minutes() {
        let mut m = Machine::new(Rates::default());
        m.add(&at(0, 0.0, 0.0));
        m.add(&at(60_000, 80.0, 4.0));
        assert_eq!(m.mode(), Mode::Walking);
        for i in 1..=5 {
            m.add(&at(60_000 + i * 60_000, 90.0, 0.0));
        }
        assert_eq!(m.mode(), Mode::Still);
        let mut m = Machine::new(Rates::default());
        m.woke(0);
        assert_eq!(m.tick(4 * 60_000), None);
        assert_eq!(m.tick(STILL_AFTER_MS), Some(Mode::Still));
    }

    #[test]
    fn watched_low_battery_and_paused() {
        let mut m = Machine::new(Rates::default());
        m.watch_until(WATCH_FOR_MS);
        let a = m.ask(1_000);
        assert_eq!((a.gps_every_s, a.live, a.send_every_s), (Some(5), true, 0));
        assert_eq!(m.state(1_000), "watched");
        assert!(!m.watched(WATCH_FOR_MS));
        m.set_battery(12, false);
        assert_eq!(m.ask(1_000).gps_every_s, Some(15));
        m.woke(0);
        assert_eq!(m.ask(WATCH_FOR_MS).gps_every_s, Some(120), "walking halved");
        m.set_battery(12, true);
        assert_eq!(m.ask(WATCH_FOR_MS).gps_every_s, Some(60));
        m.set_paused(true);
        assert_eq!(m.state(1_000), "paused");
        assert!(!m.ask(1_000).live, "paused sends nothing live");
    }

    #[test]
    fn crash_detection_needs_battery_over_ten() {
        let mut m = Machine::new(Rates::default());
        m.add(&at(0, 0.0, 60.0));
        m.add(&at(31_000, 500.0, 60.0));
        assert!(m.ask(31_000).accelerometer);
        m.set_battery(9, false);
        assert!(!m.ask(31_000).accelerometer);
        m.set_battery(9, true);
        m.set_crash_on(false);
        assert!(!m.ask(31_000).accelerometer);
        assert_eq!(Rates::walking(300), (300, 500));
    }
}
