//! Find's smaller jobs: exporting this person's history (GPX, KML or CSV), the Keep setting the server's nightly
//! clean-up reads, arrive and leave events with their place, the number family Call and Message use, and which
//! country maps the household's server has.

use std::collections::BTreeMap;

use find::export::{gpx, history_csv, kml, Track, Waypoint};
use find::history::HPoint;
use find::model::{Kind, Record};
use serde_json::json;

use crate::keep::Kept;
use crate::phone::Phone;

/// Export my history's formats, in the order they're offered.
pub const FORMATS: [&str; 3] = ["GPX", "KML", "CSV"];

/// This person's history by day.
fn my_days(k: &Kept) -> BTreeMap<String, Vec<HPoint>> {
    let prefix = format!("{}.h.", k.state.me);
    let mut days: BTreeMap<String, Vec<HPoint>> = BTreeMap::new();
    for r in k.all(Kind::History) {
        let Some(rest) = r.id.strip_prefix(&prefix) else {
            continue;
        };
        let day = rest.split('.').next().unwrap_or("").to_string();
        let pts: Vec<HPoint> = r
            .fields
            .get("points")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        days.entry(day).or_default().extend(pts);
    }
    for pts in days.values_mut() {
        pts.sort_by_key(|p| p.0);
    }
    days.retain(|_, p| !p.is_empty());
    days
}

/// Export my history: (file name, type, bytes) in GPX (0), KML (1) or CSV (2), or `None` when there's none yet.
pub fn export_history(
    k: &Kept,
    format: usize,
    today: &str,
) -> Option<(String, &'static str, Vec<u8>)> {
    let days = my_days(k);
    if days.is_empty() {
        return None;
    }
    let places: Vec<Waypoint> = crate::act::places(k)
        .into_iter()
        .map(|p| Waypoint {
            name: p.name,
            lat: p.at.lat,
            lon: p.at.lon,
        })
        .collect();
    let tracks: Vec<Track> = days
        .iter()
        .map(|(d, pts)| Track {
            name: d.clone(),
            points: pts.clone(),
        })
        .collect();
    let (ext, mime, text) = match format {
        0 => ("gpx", "application/gpx+xml", gpx(&tracks, &places)),
        1 => (
            "kml",
            "application/vnd.google-earth.kml+xml",
            kml(&tracks, &places),
        ),
        _ => {
            let all: Vec<HPoint> = days.into_values().flatten().collect();
            ("csv", "text/csv", history_csv(&all))
        }
    };
    Some((
        format!("plenty-find-history-{today}.{ext}"),
        mime,
        text.into_bytes(),
    ))
}

/// How many days of history there are to export.
pub fn days_kept(k: &Kept) -> usize {
    my_days(k).len()
}

/// The Keep settings changed: the visibility record carries them for the server's nightly clean-up.
pub fn keep_changed(k: &Kept, phone: &dyn Phone) {
    crate::act::keep_visibility(k, phone, &crate::act::visibility(k));
}

/// Arrived at or left a place (`arrived`, `left`): the alert event with the place's id and name.
pub fn place_event(
    k: &Kept,
    phone: &dyn Phone,
    kind: &str,
    place_id: &str,
) -> Result<String, String> {
    let name = k
        .one(place_id)
        .and_then(|r| r.str("name").map(str::to_string))
        .unwrap_or_default();
    let id = crate::act::alert(k, phone, kind, 0.0, 0)?;
    if let Some(r) = k.one(&id) {
        let r = r
            .with("place_id", json!(place_id))
            .with("place", json!(name));
        k.put(&r, phone.now())?;
    }
    Ok(id)
}

/// A phone number as kept: digits and a leading +, or the problem in words.
pub fn clean_number(n: &str) -> Result<String, String> {
    let t = n.trim();
    let plus = t.starts_with('+');
    let digits: String = t.chars().filter(char::is_ascii_digit).collect();
    if t.is_empty() {
        return Ok(String::new());
    }
    if digits.len() < 3 || digits.len() > 15 || t.chars().any(|c| c.is_alphabetic()) {
        return Err("That doesn't look like a phone number.".into());
    }
    Ok(if plus { format!("+{digits}") } else { digits })
}

/// This person's number for the family's Call and Message (empty takes it away).
pub fn set_number(k: &Kept, phone: &dyn Phone, number: &str) -> Result<(), String> {
    let n = clean_number(number)?;
    let id = Kind::Card.person_id(&k.state.me).unwrap_or_default();
    k.put(
        &Record::new(Kind::Card, &id).with("number", json!(n)),
        phone.now(),
    )
}

/// Someone's number, when they gave one.
pub fn number_of(k: &Kept, person: &str) -> Option<String> {
    k.one(&format!("{person}.card"))?
        .str("number")
        .filter(|n| !n.is_empty())
        .map(str::to_string)
}

/// The household's country maps as last heard: (code, name, bytes, ready).
pub fn countries_line(c: &(String, String, u64, bool), here: Option<&str>) -> String {
    let mut parts = Vec::new();
    if c.3 {
        parts.push(plenty_sync::maptiles::size_words(c.2));
    } else {
        parts.push("Getting it…".to_string());
    }
    if here == Some(c.0.as_str()) {
        parts.push("You're here".to_string());
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(clean_number(" +61 400 123 456 ").unwrap(), "+61400123456");
        assert_eq!(clean_number("(07) 4771 1234").unwrap(), "0747711234");
        assert_eq!(clean_number("").unwrap(), "");
        assert!(clean_number("12").is_err());
        assert!(clean_number("call me").is_err());
    }

    #[test]
    fn country_lines() {
        let au = (
            "AU".to_string(),
            "Australia".to_string(),
            3_100_000_000,
            true,
        );
        assert_eq!(countries_line(&au, Some("AU")), "3.1 GB · You're here");
        let id = ("ID".to_string(), "Indonesia".to_string(), 0, false);
        assert_eq!(countries_line(&id, None), "Getting it…");
    }
}
