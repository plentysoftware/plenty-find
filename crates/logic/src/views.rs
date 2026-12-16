//! What each screen shows, worked out from what's kept (no Slint here: the app copies these into the screens).

use find::drives::Drive;
use find::live::{ago, status_line, Status};
use find::model::Kind;
use find::people::{initials, order, pin_label, where_line, Seen};
use serde_json::Value;

use crate::keep::Kept;
use crate::{fill, w};

/// One person on the panel, People and the map.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PersonCard {
    /// Their id.
    pub id: String,
    /// Their name ("You" for this person).
    pub name: String,
    /// Initials for the round picture.
    pub initials: String,
    /// Their colour.
    pub colour: u32,
    /// Where, short ("Driving", "At Work").
    pub where_: String,
    /// "Updated 4 sec ago".
    pub updated: String,
    /// "41%" or "".
    pub battery: String,
    /// Offline: dimmed.
    pub dim: bool,
    /// Paused sharing.
    pub paused: bool,
    /// Where on the map.
    pub at: Option<(f64, f64)>,
    /// The label under the pin.
    pub label: String,
    /// This person.
    pub me: bool,
}

/// A row of a page (the Slint `PageItem`): 0 label, 1 row, 2 note, 3 number card, 4 main button, 5 tonal button,
/// 6 a warning card, 7 a step.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    /// Its kind.
    pub kind: i32,
    /// What a tap hands back.
    pub id: String,
    /// Title.
    pub title: String,
    /// Line.
    pub line: String,
    /// Value.
    pub value: String,
}

impl Item {
    /// A label.
    pub fn label(t: &str) -> Item {
        Item {
            kind: 0,
            title: t.into(),
            ..Item::default()
        }
    }
    /// A row (tappable when `id` isn't empty).
    pub fn row(id: &str, t: &str, line: &str, value: &str) -> Item {
        Item {
            kind: 1,
            id: id.into(),
            title: t.into(),
            line: line.into(),
            value: value.into(),
        }
    }
    /// A note.
    pub fn note(t: &str) -> Item {
        Item {
            kind: 2,
            title: t.into(),
            ..Item::default()
        }
    }
    /// A number card.
    pub fn number(t: &str, value: &str, line: &str) -> Item {
        Item {
            kind: 3,
            title: t.into(),
            value: value.into(),
            line: line.into(),
            ..Item::default()
        }
    }
    /// The main button.
    pub fn main(id: &str, t: &str) -> Item {
        Item {
            kind: 4,
            id: id.into(),
            title: t.into(),
            ..Item::default()
        }
    }
    /// A tonal button.
    pub fn button(id: &str, t: &str) -> Item {
        Item {
            kind: 5,
            id: id.into(),
            title: t.into(),
            ..Item::default()
        }
    }
    /// A warning card.
    pub fn warning(id: &str, t: &str, line: &str, button: &str) -> Item {
        Item {
            kind: 6,
            id: id.into(),
            title: t.into(),
            line: line.into(),
            value: button.into(),
        }
    }
}

/// The family's colours for people without a picture.
pub const COLOURS: [u32; 8] = [
    0xC2452D, 0x2E7D5B, 0x3A5BA0, 0x8E44AD, 0xB7791F, 0x00838F, 0xAD1457, 0x5D6D7E,
];

/// A steady colour for a person id.
pub fn colour_for(id: &str) -> u32 {
    let h = id
        .bytes()
        .fold(5381u32, |h, b| h.wrapping_mul(33) ^ u32::from(b));
    COLOURS
        .get(h as usize % COLOURS.len())
        .copied()
        .unwrap_or(0xC2452D)
}

/// Everyone Find knows about: the household's people (`names`: id and name) with their `location` records, and
/// this person last as "You".
pub fn people(
    k: &Kept,
    names: &[(String, String)],
    now: i64,
    show_speed: bool,
    mph: bool,
) -> Vec<PersonCard> {
    let places: Vec<(String, String)> = k
        .all(Kind::Place)
        .into_iter()
        .filter_map(|r| Some((r.id.clone(), r.str("name")?.to_string())))
        .collect();
    let place_name = |id: Option<&str>| {
        id.and_then(|i| places.iter().find(|(p, _)| p == i).map(|(_, n)| n.clone()))
    };
    let mut out: Vec<(String, Seen, bool, PersonCard)> = Vec::new();
    let me = k.state.me.clone();
    let mut ids: Vec<(String, String)> =
        names.iter().filter(|(id, _)| *id != me).cloned().collect();
    ids.push((me.clone(), w("fd_you")));
    for (id, name) in ids {
        let rec = k.one(&format!("{id}.now"));
        let paused = k
            .one(&format!("{id}.pause"))
            .and_then(|r| r.int("until"))
            .is_some_and(|u| u > now);
        let updated = rec.as_ref().and_then(|r| r.int("updated"));
        let seen = Seen {
            state: rec
                .as_ref()
                .and_then(|r| r.str("state"))
                .unwrap_or("still")
                .to_string(),
            place: place_name(rec.as_ref().and_then(|r| r.str("place_id"))),
            kmh: rec.as_ref().and_then(|r| r.num("speed_kmh")).unwrap_or(0.0),
            updated_ms_ago: updated.map_or(i64::MAX / 2, |u| now - u),
            paused,
        };
        let at = rec
            .as_ref()
            .and_then(|r| Some((r.num("lat")?, r.num("lon")?)));
        let card = PersonCard {
            id: id.clone(),
            name: name.clone(),
            initials: initials(&name),
            colour: colour_for(&id),
            where_: if updated.is_none() {
                w("fd_waiting")
            } else {
                where_line(&seen)
            },
            updated: updated
                .map(|u| format!("Updated {}", ago(now - u)))
                .unwrap_or_default(),
            battery: rec
                .as_ref()
                .and_then(|r| r.int("battery_pct"))
                .map(|b| format!("{b}%"))
                .unwrap_or_default(),
            dim: seen.offline(),
            paused,
            at,
            label: pin_label(&seen, show_speed, mph),
            me: id == me,
        };
        out.push((name, seen, id == me, card));
    }
    let mut sortable: Vec<(String, Seen, bool)> = out
        .iter()
        .map(|(n, s, m, _)| (n.clone(), s.clone(), *m))
        .collect();
    order(&mut sortable);
    sortable
        .iter()
        .filter_map(|(n, _, m)| {
            out.iter()
                .find(|(n2, _, m2, _)| n2 == n && m2 == m)
                .map(|x| x.3.clone())
        })
        .collect()
}

/// The Map's status line under the title, and whether its dot is green (Some(true)), warning (Some(false)) or none.
pub fn status(
    k: &Kept,
    joined: bool,
    live: bool,
    cant_see_me: bool,
    offline_since: Option<i64>,
    now: i64,
) -> (String, Option<bool>) {
    let newest = k
        .all(Kind::Location)
        .iter()
        .filter_map(|r| r.int("updated"))
        .max()
        .unwrap_or(now);
    let s = if !joined {
        Status::PhoneOnly
    } else if cant_see_me {
        Status::CantSeeYou
    } else if let Some(t) = offline_since {
        Status::Offline { at: clock(t, k) }
    } else if live {
        Status::Live {
            updated_ms_ago: now - newest,
        }
    } else {
        Status::Updated {
            ms_ago: now - newest,
        }
    };
    let dot = s.dot();
    (status_line(s), dot)
}

/// "2:14 pm" in the phone's zone (kept in the state each start).
pub fn clock(t: i64, k: &Kept) -> String {
    let z = jiff::tz::TimeZone::get(&k.state.zone).unwrap_or(jiff::tz::TimeZone::UTC);
    jiff::Timestamp::from_millisecond(t)
        .map(|ts| {
            let d = ts.to_zoned(z);
            let h = d.hour();
            let (h12, ampm) = match h {
                0 => (12, "am"),
                1..=11 => (h, "am"),
                12 => (12, "pm"),
                _ => (h - 12, "pm"),
            };
            format!("{h12}:{:02} {ampm}", d.minute())
        })
        .unwrap_or_default()
}

/// Places for the Places tab: (id, title, line, chips), with `filter` 0 all, 1 family's, 2 mine.
pub fn places(k: &Kept, filter: usize, search: &str) -> Vec<(String, String, String, String)> {
    let s = search.trim().to_lowercase();
    let mut out: Vec<(String, String, String, String)> = k
        .all(Kind::Place)
        .into_iter()
        .filter(|r| {
            let family = r.str("owner") == Some("household");
            match filter {
                1 => family,
                2 => !family,
                _ => true,
            }
        })
        .filter(|r| s.is_empty() || r.str("name").is_some_and(|n| n.to_lowercase().contains(&s)))
        .map(|r| {
            let name = r.str("name").unwrap_or("").to_string();
            let size = r.num("radius_m").unwrap_or(150.0).round();
            let whose = if r.str("owner") == Some("household") {
                w("fd_familys")
            } else {
                w("fd_mine")
            };
            let line = format!("{} · {whose}", fill("fd_around", &[&size.to_string()]));
            let chips: Vec<String> = r
                .fields
                .get("alerts")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| match x.get("on")?.as_str()? {
                            "arrive" => Some("Arrives · everyone".to_string()),
                            "leave" => Some("Leaves · everyone".to_string()),
                            "notby" => Some(format!(
                                "Not by {}",
                                x.get("time").and_then(Value::as_str).unwrap_or("")
                            )),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            (r.id.clone(), name, line, chips.join("  ·  "))
        })
        .collect();
    out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
    out
}

/// A person's page (Pic 22) as items.
pub fn person(card: &PersonCard, top_today: Option<f64>, kmh: f64) -> Vec<Item> {
    let mut v = vec![
        Item::number(&w("fd_now"), &card.where_, &card.updated),
        Item::number(
            &w("fd_speed"),
            &format!("{} km/h", kmh.round()),
            &top_today
                .map(|t| format!("Top {} today", t.round()))
                .unwrap_or_default(),
        ),
    ];
    if !card.battery.is_empty() {
        v.push(Item::number(&w("fd_battery"), &card.battery, ""));
    }
    if !card.me {
        v.push(Item::button("call", &w("fd_call")));
        v.push(Item::button("message", &w("fd_message")));
    }
    v.push(Item::button("directions", &w("fd_directions")));
    v.push(Item::row("day", &w("fd_other_days"), "", ""));
    v.push(Item::row("drives", &w("fd_drives_reports"), "", ""));
    if !card.me {
        v.push(Item::row(
            "tell_home",
            &fill("fd_tell_home", &[&card.name]),
            "",
            "",
        ));
        v.push(Item::row(
            "tell_battery",
            &fill("fd_tell_battery", &[&card.name]),
            "",
            "15%",
        ));
    }
    v
}

/// A day (Pic 23): number cards and the timeline of stays and drives.
pub fn day(points: &[find::history::HPoint], drives: &[Drive], k: &Kept) -> Vec<Item> {
    let stays = find::history::stays(points);
    let mut v = vec![
        Item::number(&w("fd_places_count"), &stays.len().to_string(), ""),
        Item::number(&w("fd_drives_count"), &drives.len().to_string(), ""),
        Item::number(
            &w("fd_travelled"),
            &format!("{:.0} km", find::history::km(points)),
            "",
        ),
    ];
    if stays.is_empty() && drives.is_empty() {
        v.push(Item::note(&w("fd_nothing_today")));
        return v;
    }
    let places = crate::act::places(k);
    let mut timeline: Vec<(i64, Item)> = stays
        .iter()
        .map(|s| {
            let name = places
                .iter()
                .find(|p| find::geo::inside(s.at, p.at, p.radius_m))
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "A stop".into());
            (
                s.from,
                Item::row(
                    "",
                    &name,
                    &format!("{} – {}", clock(s.from, k), clock(s.to, k)),
                    "",
                ),
            )
        })
        .collect();
    timeline.extend(drives.iter().map(|d| {
        (
            d.start,
            Item::row(
                &format!("drive:{}", d.start),
                "Drive",
                &format!("{} · {} km · {} min", clock(d.start, k), d.km, d.minutes),
                "",
            ),
        )
    }));
    timeline.sort_by_key(|(t, _)| *t);
    v.extend(timeline.into_iter().map(|(_, i)| i));
    v
}

/// Drives and the weekly card (Pic 24).
pub fn drives(this_week: &[Drive], last_week: &[Drive], fast_limit: f64, k: &Kept) -> Vec<Item> {
    let wk = find::drives::week(this_week, last_week);
    let mut v = vec![
        Item::label(&w("fd_this_week")),
        Item::number(
            &w("fd_drives_count"),
            &wk.drives.to_string(),
            &format!("{} km ({:+} on last week)", wk.km, wk.change_km),
        ),
        Item::row("", "Fast driving", "", &wk.fast.to_string()),
        Item::row("", "Hard braking", "", &wk.braking.to_string()),
        Item::row("", "Fast starts", "", &wk.starts.to_string()),
        Item::row("", "Phone use", "", &wk.phone.to_string()),
    ];
    if this_week.is_empty() {
        v.push(Item::note(&w("fd_no_drives")));
    }
    for d in this_week {
        let flags: Vec<&str> = d.events.iter().map(|e| e.kind.word()).collect();
        let line = format!("{} km · {} min · top {} km/h", d.km, d.minutes, d.top);
        let value = if flags.is_empty() {
            w("fd_nothing_flagged")
        } else {
            flags.join(", ")
        };
        v.push(Item::row(
            &format!("drive:{}", d.start),
            &clock(d.start, k),
            &line,
            &value,
        ));
    }
    let _ = fast_limit;
    v
}

/// A drive (Pic 25).
pub fn drive(d: &Drive, fast_limit: f64, k: &Kept) -> Vec<Item> {
    let mut v = vec![
        Item::number("Distance", &format!("{} km", d.km), ""),
        Item::number("Time", &format!("{} min", d.minutes), ""),
        Item::number("Average", &format!("{} km/h", d.avg), ""),
        Item::number(
            "Top speed",
            &format!("{} km/h", d.top),
            if fast_limit > 0.0 && d.top > fast_limit {
                "Over your fast-driving speed"
            } else {
                ""
            },
        ),
        Item::number(
            "Hard braking",
            &d.events
                .iter()
                .filter(|e| e.kind == find::drives::EventType::Braking)
                .count()
                .to_string(),
            "",
        ),
        Item::number(
            "Fast starts",
            &d.events
                .iter()
                .filter(|e| e.kind == find::drives::EventType::Start)
                .count()
                .to_string(),
            "",
        ),
    ];
    if !d.events.is_empty() {
        v.push(Item::label("On this drive"));
        for e in &d.events {
            v.push(Item::row(
                "",
                e.kind.word(),
                &clock(e.t, k),
                &format!("{}", e.value),
            ));
        }
    }
    v.push(Item::button("passenger", &w("fd_passenger")));
    v.push(Item::note(&w("fd_speeds_note")));
    v
}

/// This person's drives between two times (from the store).
pub fn drives_between(k: &Kept, person: &str, from: i64, to: i64) -> Vec<Drive> {
    let prefix = format!("{person}.d.");
    let mut v: Vec<Drive> = k
        .all(Kind::Drive)
        .into_iter()
        .filter(|r| r.id.starts_with(&prefix))
        .filter_map(|r| serde_json::from_value::<Drive>(Value::Object(r.fields)).ok())
        .filter(|d| d.start >= from && d.start < to)
        .collect();
    v.sort_by_key(|d| std::cmp::Reverse(d.start));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_and_places() {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::open(d.path()).unwrap();
        let names = vec![("mum".to_string(), "Mum".to_string())];
        let now = 1_000_000;
        let r = find::model::Record::new(Kind::Location, "mum.now")
            .with("lat", serde_json::json!(-19.25))
            .with("lon", serde_json::json!(146.8))
            .with("state", serde_json::json!("driving"))
            .with("speed_kmh", serde_json::json!(62))
            .with("updated", serde_json::json!(now - 4_000));
        k.put(&r, now).unwrap();
        let p = people(&k, &names, now, true, false);
        assert_eq!(p.len(), 2);
        assert_eq!(
            (
                p[0].name.as_str(),
                p[0].where_.as_str(),
                p[0].label.as_str()
            ),
            ("Mum", "Driving", "62 km/h")
        );
        assert!(p[1].me);
        assert_eq!(p[0].updated, "Updated 4 sec ago");
        assert!(places(&k, 0, "").is_empty());
        assert_eq!(colour_for("mum"), colour_for("mum"));
    }
}
