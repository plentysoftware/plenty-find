//! The sharing round (handover §8): what the shell heard goes through the engine, and becomes records. Each fix is
//! filtered and smoothed, moves the tracking machine, is checked against the places, adds to today's history batch
//! and the drive being recorded, and (unless paused) updates `<me>.now`. The round says what the shell should listen
//! to next, and what happened (arrived, left, a possible crash).

use find::crash::{Crash, Detector};
use find::drives::{Push, Recorder};
use find::fix::{Filter, Fix};
use find::history::{batch_id, local_day, HPoint};
use find::model::{drive_id, Kind, Record};
use find::places::{Event, LowBattery, Watcher};
use find::track::{Ask, Machine, Mode, Rates};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// Something the phone heard, in the logic's words (the app turns the shell's lines into these).
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// A fix.
    Fix(Fix),
    /// The significant-motion sensor fired.
    Motion(i64),
    /// Accelerometer readings: (ms, total g, g along the ground).
    Accel(Vec<(i64, f32, f32)>),
    /// The phone was in use (unlocked and on) from–to.
    InUse(i64, i64),
    /// The battery: percent, charging.
    Battery(u8, bool),
    /// Someone's watching until this time.
    Watched(i64),
}

/// What the round found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    /// Arrivals and leavings (place ids).
    pub places: Vec<Event>,
    /// A possible crash.
    pub crash: Option<Crash>,
    /// The mode changed to this.
    pub mode: Option<Mode>,
    /// A drive was kept (its id).
    pub drive: Option<String>,
    /// The battery went under the low line.
    pub low_battery: bool,
}

/// The engine's state between rounds (kept in memory while the app or its service runs).
pub struct Round {
    filter: Filter,
    machine: Machine,
    watcher: Watcher,
    crash: Detector,
    drive: Option<Recorder>,
    low: LowBattery,
    battery: Option<(u8, bool)>,
}

impl Round {
    /// A new round with the settings' rates.
    pub fn new(k: &Kept) -> Round {
        Round {
            filter: Filter::default(),
            machine: Machine::new(rates(k)),
            watcher: Watcher::new(k.num("alerts.dwell").max(1) * 60_000),
            crash: Detector::default(),
            drive: None,
            low: LowBattery::default(),
            battery: None,
        }
    }

    /// What the shell should listen to now.
    pub fn ask(&self, now: i64) -> Ask {
        self.machine.ask(now)
    }

    /// The mode now.
    pub fn mode(&self) -> Mode {
        self.machine.mode()
    }

    /// The `location` record's state word.
    pub fn state(&self, now: i64) -> &'static str {
        self.machine.state(now)
    }

    /// Takes what was heard; keeps records; says what happened.
    pub fn run(&mut self, k: &mut Kept, phone: &dyn Phone, heard: &[Heard]) -> Found {
        let now = phone.now();
        let mut found = Found::default();
        self.machine.set_rates(rates(k));
        self.machine.set_paused(crate::act::paused(k, now));
        let joined = !k.state.phone_only;
        self.machine.set_crash_on(joined && k.on("crash.on"));
        let places = crate::act::places(k);
        let mut kept_fixes: Vec<Fix> = Vec::new();
        for h in heard {
            match h {
                Heard::Fix(f) => {
                    let Some(f) = self.filter.add(*f) else {
                        continue;
                    };
                    if let Some(m) = self.machine.add(&f) {
                        found.mode = Some(m);
                        self.mode_changed(k, phone, m, &mut found);
                    }
                    found.places.extend(self.watcher.add(&places, f.at, f.t));
                    if let Some(d) = self.drive.as_mut() {
                        d.point(f.t, f.at, f.kmh());
                    }
                    if let Some(c) = self.crash.fix(f.t, f.at, f.kmh()) {
                        if joined && k.on("crash.on") {
                            found.crash = Some(c);
                        }
                    }
                    kept_fixes.push(f);
                }
                Heard::Motion(t) => {
                    if let Some(m) = self.machine.woke(*t) {
                        found.mode = Some(m);
                    }
                }
                Heard::Accel(samples) => {
                    let total: Vec<(i64, f64)> = samples
                        .iter()
                        .map(|(t, a, _)| (*t, f64::from(*a)))
                        .collect();
                    self.crash.accel(&total);
                    if let Some(d) = self.drive.as_mut() {
                        // the push along the ground has no sign: it's offered both ways, and the GPS speed going
                        // down or up confirms which (the engine's harsh_events)
                        let ahead: Vec<Push> = samples
                            .iter()
                            .map(|(t, _, g)| Push {
                                t: *t,
                                g: f64::from(*g),
                            })
                            .collect();
                        let back: Vec<Push> =
                            ahead.iter().map(|p| Push { t: p.t, g: -p.g }).collect();
                        d.pushes(&ahead);
                        d.pushes(&back);
                    }
                }
                Heard::InUse(from, to) => {
                    if let Some(d) = self.drive.as_mut() {
                        d.in_use(*from, *to);
                    }
                }
                Heard::Battery(p, c) => {
                    self.battery = Some((*p, *c));
                    self.machine.set_battery(*p, *c);
                    let line =
                        u8::try_from(k.num("alerts.low_battery").clamp(0, 100)).unwrap_or(15);
                    if self.low.reading(*p, line) {
                        found.low_battery = true;
                    }
                }
                Heard::Watched(until) => self.machine.watch_until(*until),
            }
        }
        if let Some(m) = self.machine.tick(now) {
            found.mode = Some(m);
            self.mode_changed(k, phone, m, &mut found);
        }
        if let Some(last) = kept_fixes.last() {
            k.state.last_fix = Some((last.t, last.at.lat, last.at.lon, last.accuracy_m));
            self.keep_location(k, phone, last, &places);
            if k.on("history.on") {
                keep_history(k, phone, &kept_fixes);
            }
        }
        let _ = k.save();
        found
    }

    fn mode_changed(&mut self, k: &mut Kept, phone: &dyn Phone, m: Mode, found: &mut Found) {
        match m {
            Mode::Driving if k.on("drives.on") => self.drive = Some(Recorder::default()),
            Mode::Still => {
                if let Some(d) = self.drive.take() {
                    let fast = k.num("reports.fast") as f64;
                    if let Some(drive) =
                        d.finish(fast, k.on("reports.harsh"), k.on("reports.phone"))
                    {
                        let id = drive_id(&k.state.me, drive.start);
                        if let Ok(Value::Object(fields)) = serde_json::to_value(&drive) {
                            let r = Record {
                                id: id.clone(),
                                kind: Kind::Drive,
                                fields,
                            };
                            if k.put(&r, phone.now()).is_ok() {
                                found.drive = Some(id);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn keep_location(&self, k: &Kept, phone: &dyn Phone, f: &Fix, places: &[find::places::Place]) {
        let now = phone.now();
        let Some(id) = Kind::Location.person_id(&k.state.me) else {
            return;
        };
        let place = self.watcher.at_place(places).map(|p| p.id.clone());
        let mut state = self.machine.state(now).to_string();
        if crate::act::area(k, now).is_some() {
            state = "area".into();
        }
        let mut r = Record::new(Kind::Location, &id)
            .with("lat", json!(f.at.lat))
            .with("lon", json!(f.at.lon))
            .with("accuracy_m", json!(f.accuracy_m.round()))
            .with("speed_kmh", json!(f.kmh().round()))
            .with(
                "heading",
                f.heading.map_or(Value::Null, |h| json!(h.round())),
            )
            .with("state", json!(state))
            .with("place_id", place.map_or(Value::Null, |p| json!(p)))
            .with("updated", json!(f.t));
        if let Some((p, c)) = self.battery.filter(|_| k.on("sharing.battery")) {
            r = r.with("battery_pct", json!(p)).with("charging", json!(c));
        }
        let _ = k.put(&r, now);
    }
}

/// The rates from Settings.
pub fn rates(k: &Kept) -> Rates {
    let (walking_s, walking_m) = Rates::walking(u32::try_from(k.num("rate.walking")).unwrap_or(60));
    Rates {
        driving_s: u32::try_from(k.num("rate.driving"))
            .unwrap_or(15)
            .clamp(10, 30),
        walking_s,
        walking_m,
        slow_below: u8::try_from(k.num("battery.slow_below").clamp(0, 100)).unwrap_or(15),
    }
}

/// Adds fixes to today's history batches (one per quarter hour of the day).
fn keep_history(k: &Kept, phone: &dyn Phone, fixes: &[Fix]) {
    let zone = tz(phone);
    let mut by_batch: std::collections::BTreeMap<String, Vec<HPoint>> =
        std::collections::BTreeMap::new();
    for f in fixes {
        let Some((day, minute)) = local_day(f.t, &zone) else {
            continue;
        };
        by_batch
            .entry(batch_id(&k.state.me, &day, minute))
            .or_default()
            .push(HPoint(
                f.t,
                (f.at.lat * 1e6).round() / 1e6,
                (f.at.lon * 1e6).round() / 1e6,
                f.accuracy_m.round(),
                f.kmh().round(),
            ));
    }
    for (id, pts) in by_batch {
        let mut all: Vec<HPoint> = k
            .one(&id)
            .and_then(|r| r.fields.get("points").cloned())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        all.extend(pts);
        all.sort_by_key(|p| p.0);
        all.dedup_by_key(|p| p.0);
        let r = Record::new(Kind::History, &id).with("points", json!(all));
        let _ = k.put(&r, phone.now());
    }
}

/// History points for one person and one day ("2026-12-14"), oldest first.
pub fn day_points(k: &Kept, person: &str, day: &str) -> Vec<HPoint> {
    let prefix = format!("{person}.h.{day}.");
    let mut all: Vec<HPoint> = k
        .all(Kind::History)
        .into_iter()
        .filter(|r| r.id.starts_with(&prefix))
        .filter_map(|r| r.fields.get("points").cloned())
        .filter_map(|v| serde_json::from_value::<Vec<HPoint>>(v).ok())
        .flatten()
        .collect();
    all.sort_by_key(|p| p.0);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use find::geo::{offset, Point};

    struct P(i64);
    impl Phone for P {
        fn now(&self) -> i64 {
            self.0
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            7
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            None
        }
    }

    #[test]
    fn a_drive_becomes_records() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let mut r = Round::new(&k);
        let start = 1_797_204_600_000;
        let o = Point::new(-19.25, 146.8);
        let mut heard = Vec::new();
        // 10 minutes at 60 km/h, then 5 minutes stopped
        for i in 0..=40 {
            let p = offset(o, f64::from(i) * 250.0, 0.0);
            heard.push(Heard::Fix(
                Fix::at(start + i64::from(i) * 15_000, p.lat, p.lon, 5.0).with_kmh(60.0),
            ));
        }
        let stop = offset(o, 10_000.0, 0.0);
        for i in 1..=20 {
            heard.push(Heard::Fix(Fix::at(
                start + 600_000 + i * 15_000,
                stop.lat,
                stop.lon,
                5.0,
            )));
        }
        let found = r.run(&mut k, &P(start + 900_000), &heard);
        assert!(found.drive.is_some(), "{found:?}");
        assert_eq!(k.all(Kind::Drive).len(), 1);
        let now = k.one("me.now").unwrap();
        assert_eq!(now.str("state"), Some("still"));
        assert!(!day_points(&k, "me", "2026-12-14").is_empty());
        assert_eq!(
            r.ask(start + 900_000).gps_every_s,
            None,
            "GPS off while still"
        );
    }
}
