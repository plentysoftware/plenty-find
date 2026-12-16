//! The changes people make, each kept as a `find` record (marked to be sent; the bin for 30 days on delete).

use find::area::{centre, Area};
use find::geo::Point;
use find::model::{Kind, Record};
use find::visibility::{Visibility, What};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::Phone;

/// Where this person is now (the last fix kept), if known.
pub fn here(k: &Kept) -> Option<Point> {
    k.state
        .last_fix
        .map(|(_, lat, lon, _)| Point::new(lat, lon))
}

/// Pause sharing until a time (0 = resume).
pub fn pause(k: &mut Kept, phone: &dyn Phone, until: i64) {
    let id = Kind::Pause.person_id(&k.state.me).unwrap_or_default();
    let v = if until > 0 { json!(until) } else { Value::Null };
    let r = Record::new(Kind::Pause, &id).with("until", v);
    let _ = k.put(&r, phone.now());
    k.set("sharing.pause_until", json!(until.max(0)));
    let _ = k.save();
}

/// Whether sharing is paused now.
pub fn paused(k: &Kept, now: i64) -> bool {
    k.num("sharing.pause_until") > now
}

/// Show only my area: a circle of `km` until `until`.
pub fn show_area(k: &mut Kept, phone: &dyn Phone, km: u32, until: i64) -> Option<Area> {
    let me = here(k)?;
    if k.state.area_seed == 0 {
        k.state.area_seed = phone.seed().max(1);
    }
    let radius_m = f64::from(km.max(1)) * 1000.0;
    let a = Area {
        radius_m,
        centre: centre(me, radius_m, k.state.area_seed),
        until,
    };
    let id = Kind::Area.person_id(&k.state.me).unwrap_or_default();
    let r = Record::new(Kind::Area, &id)
        .with("radius_m", json!(a.radius_m))
        .with("centre", json!([a.centre.lat, a.centre.lon]))
        .with("until", json!(until));
    let _ = k.put(&r, phone.now());
    let _ = k.save();
    Some(a)
}

/// The area on now, if any.
pub fn area(k: &Kept, now: i64) -> Option<Area> {
    let r = k.one(&Kind::Area.person_id(&k.state.me)?)?;
    let c = r.fields.get("centre")?.as_array()?;
    let a = Area {
        radius_m: r.num("radius_m")?,
        centre: Point::new(c.first()?.as_f64()?, c.get(1)?.as_f64()?),
        until: r.int("until")?,
    };
    a.on(now).then_some(a)
}

/// A new place (or a change to one).
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceForm {
    /// The id when changing one.
    pub id: Option<String>,
    /// Name.
    pub name: String,
    /// Kind.
    pub kind: find::places::Kind,
    /// Where.
    pub at: Point,
    /// Size.
    pub radius_m: f64,
    /// Family's (else mine).
    pub family: bool,
    /// Tell me when anyone arrives.
    pub arrives: bool,
    /// Tell me when anyone leaves.
    pub leaves: bool,
}

/// Keeps a place; gives its id.
pub fn save_place(k: &Kept, phone: &dyn Phone, f: &PlaceForm) -> Result<String, String> {
    if f.name.trim().is_empty() {
        return Err(crate::w("fd_need_a_name"));
    }
    let id =
        f.id.clone()
            .unwrap_or_else(|| k.new_id(phone.now(), phone.seed()));
    let mut alerts = Vec::new();
    if f.arrives {
        alerts.push(json!({"who": "everyone", "on": "arrive"}));
    }
    if f.leaves {
        alerts.push(json!({"who": "everyone", "on": "leave"}));
    }
    let kind = serde_json::to_value(f.kind).unwrap_or(json!("other"));
    let r = Record::new(Kind::Place, &id)
        .with("name", json!(f.name.trim()))
        .with("kind_of", kind)
        .with("lat", json!(f.at.lat))
        .with("lon", json!(f.at.lon))
        .with("radius_m", json!(find::places::clamp_radius(f.radius_m)))
        .with(
            "owner",
            json!(if f.family {
                "household".to_string()
            } else {
                k.state.me.clone()
            }),
        )
        .with("alerts", Value::Array(alerts));
    k.put(&r, phone.now())?;
    Ok(id)
}

/// The places as the engine's.
pub fn places(k: &Kept) -> Vec<find::places::Place> {
    k.all(Kind::Place)
        .into_iter()
        .filter_map(|r| {
            let mut p = find::places::Place::new(
                &r.id,
                r.str("name")?,
                Point::new(r.num("lat")?, r.num("lon")?),
                r.num("radius_m").unwrap_or(150.0),
            );
            p.kind = r
                .fields
                .get("kind_of")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            Some(p)
        })
        .collect()
}

/// A group (`ends` 0 = no end).
pub fn save_group(
    k: &Kept,
    phone: &dyn Phone,
    name: &str,
    members: &[String],
    ends: i64,
) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err(crate::w("fd_need_a_name"));
    }
    let id = k.new_id(phone.now(), phone.seed());
    let r = Record::new(Kind::Group, &id)
        .with("name", json!(name.trim()))
        .with("members", json!(members))
        .with("ends", if ends > 0 { json!(ends) } else { Value::Null })
        .with("made_by", json!(k.state.me));
    k.put(&r, phone.now())?;
    Ok(id)
}

/// Groups that haven't ended: (id, name, members, ends).
pub fn groups(k: &Kept, now: i64) -> Vec<(String, String, Vec<String>, i64)> {
    k.all(Kind::Group)
        .into_iter()
        .filter_map(|r| {
            let ends = r.int("ends").unwrap_or(0);
            if ends > 0 && ends <= now {
                return None;
            }
            let members = r
                .fields
                .get("members")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|m| m.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            Some((r.id.clone(), r.str("name")?.to_string(), members, ends))
        })
        .collect()
}

/// A check-in to the current group.
pub fn check_in(
    k: &Kept,
    phone: &dyn Phone,
    message: &str,
    note: &str,
    place: Option<&str>,
) -> Result<(), String> {
    let at = here(k);
    let id = k.new_id(phone.now(), phone.seed());
    let r = Record::new(Kind::Checkin, &id)
        .with("person", json!(k.state.me))
        .with("message", json!(message))
        .with("note", json!(note))
        .with("lat", at.map_or(Value::Null, |p| json!(p.lat)))
        .with("lon", at.map_or(Value::Null, |p| json!(p.lon)))
        .with("place_id", place.map_or(Value::Null, |p| json!(p)))
        .with(
            "to",
            json!(if k.state.group.is_empty() {
                "family"
            } else {
                k.state.group.as_str()
            }),
        )
        .with("t", json!(phone.now()));
    k.put(&r, phone.now())
}

/// An alert event (help, ok, crash…) sent at once.
pub fn alert(
    k: &Kept,
    phone: &dyn Phone,
    kind: &str,
    kmh: f64,
    live_for_ms: i64,
) -> Result<String, String> {
    let at = here(k);
    let id = k.new_id(phone.now(), phone.seed());
    let r = Record::new(Kind::AlertEvent, &id)
        .with("type", json!(kind))
        .with("person", json!(k.state.me))
        .with("lat", at.map_or(Value::Null, |p| json!(p.lat)))
        .with("lon", at.map_or(Value::Null, |p| json!(p.lon)))
        .with("speed", json!(kmh))
        .with("t", json!(phone.now()))
        .with("live_until", json!(phone.now() + live_for_ms))
        .with("notes", json!(k.text("help.notes")));
    k.put(&r, phone.now())?;
    Ok(id)
}

/// Who sees what (this person's `visibility` record).
pub fn visibility(k: &Kept) -> Visibility {
    Kind::Visibility
        .person_id(&k.state.me)
        .and_then(|id| k.one(&id))
        .and_then(|r| serde_json::from_value(Value::Object(r.fields)).ok())
        .unwrap_or_default()
}

/// Changes one switch for one person.
pub fn set_visibility(k: &Kept, phone: &dyn Phone, person: &str, what: Option<What>, on: bool) {
    let mut v = visibility(k);
    match what {
        Some(w) => v.set(person, w, on),
        None => v.stop(person),
    }
    keep_visibility(k, phone, &v);
}

/// Keeps the visibility record.
pub fn keep_visibility(k: &Kept, phone: &dyn Phone, v: &Visibility) {
    let id = Kind::Visibility.person_id(&k.state.me).unwrap_or_default();
    if let Ok(Value::Object(mut fields)) = serde_json::to_value(v) {
        // the Keep settings ride along: the server's nightly clean-up reads them (only the owner gets this record)
        fields.insert("keep_days".into(), json!(k.num("history.keep_days")));
        fields.insert("drives_keep_days".into(), json!(k.num("drives.keep")));
        let r = Record {
            id,
            kind: Kind::Visibility,
            fields,
        };
        let _ = k.put(&r, phone.now());
    }
}

/// Delete history: every own batch for a day before `first_kept` goes to the bin (None: all of it). Gives how many.
pub fn delete_history(k: &Kept, phone: &dyn Phone, first_kept: Option<jiff::civil::Date>) -> usize {
    let me = format!("{}.h.", k.state.me);
    let mut n = 0;
    for r in k.all(Kind::History) {
        if r.id.starts_with(&me)
            && find::history::batch_day(&r.id)
                .is_some_and(|d| find::history::day_goes(d, first_kept))
            && k.bin(&r.id, phone.now()).is_ok()
        {
            n += 1;
        }
    }
    n
}

/// "I was a passenger" on one of this person's drives (or not).
pub fn passenger(k: &Kept, phone: &dyn Phone, drive_id: &str, yes: bool) {
    if let Some(r) = k.one(drive_id) {
        let r = r.with("passenger", json!(yes));
        let _ = k.put(&r, phone.now());
    }
}

/// The nightly clean-up: own history and drives older than the Keep settings go to the bin.
pub fn tidy(k: &Kept, phone: &dyn Phone) -> usize {
    let now = phone.now();
    let keep = find::history::Keep::from_days(k.num("history.keep_days"));
    let Some(cut) = keep.cutoff(now) else {
        return 0;
    };
    let first = jiff::Timestamp::from_millisecond(cut)
        .ok()
        .map(|t| t.to_zoned(crate::phone::tz(phone)).date());
    let n = delete_history(k, phone, first);
    let drives_keep = match k.num("drives.keep") {
        0 => keep,
        d => find::history::Keep::from_days(d),
    };
    let mut m = 0;
    if let Some(cut) = drives_keep.cutoff(now) {
        let me = format!("{}.d.", k.state.me);
        for r in k.all(Kind::Drive) {
            let start = r.id.strip_prefix(&me).and_then(|s| s.parse::<i64>().ok());
            if start.is_some_and(|s| s < cut) && k.bin(&r.id, now).is_ok() {
                m += 1;
            }
        }
    }
    n + m
}

#[cfg(test)]
mod tests {
    use super::*;

    struct P(std::path::PathBuf);
    impl Phone for P {
        fn now(&self) -> i64 {
            1_797_204_600_000
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            42
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            Some(self.0.clone())
        }
    }

    #[test]
    fn places_groups_pause_area_and_visibility() {
        let d = tempfile::tempdir().unwrap();
        let p = P(d.path().to_path_buf());
        let mut k = Kept::open(d.path()).unwrap();
        let f = PlaceForm {
            id: None,
            name: "Home".into(),
            kind: find::places::Kind::Home,
            at: Point::new(-35.22, 149.2),
            radius_m: 10.0,
            family: true,
            arrives: true,
            leaves: false,
        };
        save_place(&k, &p, &f).unwrap();
        let ps = places(&k);
        assert_eq!(
            (ps.len(), ps[0].radius_m, ps[0].kind),
            (1, 50.0, find::places::Kind::Home)
        );
        assert!(save_place(
            &k,
            &p,
            &PlaceForm {
                name: " ".into(),
                ..f
            }
        )
        .is_err());
        save_group(&k, &p, "Weekend away", &["mum".into()], p.now() + 1000).unwrap();
        assert_eq!(groups(&k, p.now()).len(), 1);
        assert!(groups(&k, p.now() + 1000).is_empty(), "ended by itself");
        pause(&mut k, &p, p.now() + 3_600_000);
        assert!(paused(&k, p.now()));
        pause(&mut k, &p, 0);
        assert!(!paused(&k, p.now()));
        assert!(
            show_area(&mut k, &p, 2, p.now() + 1000).is_none(),
            "no fix yet"
        );
        k.state.last_fix = Some((p.now(), -35.22, 149.2, 5.0));
        let a = show_area(&mut k, &p, 2, p.now() + 1000).unwrap();
        assert!(find::geo::metres(a.centre, Point::new(-35.22, 149.2)) <= 2000.0);
        assert!(area(&k, p.now()).is_some());
        set_visibility(&k, &p, "liam", Some(What::Battery), false);
        assert!(!visibility(&k).sees("liam", What::Battery));
        assert!(visibility(&k).sees("mum", What::Battery));
    }
}
