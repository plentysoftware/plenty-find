//! Find's files (handover §9.3, §7.12): GPX (history and drives as tracks, places as waypoints), KML (the same), CSV
//! (history points and drives, with Plenty's formula guard), OwnTracks JSON in, and the `.plentyfind` file's parts
//! (`PLENTYFIND1`: one JSON list per kind; the zip around them is the app's). Bringing in only adds what isn't there.
//! GPX and KML are written and read by our own small code (the formats are simple).
//!
//! ```
//! use find::export::{gpx, read_gpx, Track};
//! use find::history::HPoint;
//! let t = Track { name: "Monday".into(), points: vec![HPoint(1_797_204_600_000, -35.22, 149.2, 5.0, 0.0)] };
//! let back = read_gpx(&gpx(&[t], &[]));
//! assert_eq!(back.tracks[0].points[0].1, -35.22);
//! ```

use crate::history::HPoint;
use jiff::Timestamp;
use serde_json::Value;

/// The `.plentyfind` tag.
pub const TAG: &str = "PLENTYFIND1";

/// A track (a day of history or a drive).
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    /// Its name.
    pub name: String,
    /// Its points.
    pub points: Vec<HPoint>,
}

/// A waypoint (a place).
#[derive(Debug, Clone, PartialEq)]
pub struct Waypoint {
    /// Its name.
    pub name: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

/// What a file held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Read {
    /// Tracks.
    pub tracks: Vec<Track>,
    /// Waypoints.
    pub waypoints: Vec<Waypoint>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn unesc(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn iso(t: i64) -> String {
    Timestamp::from_millisecond(t)
        .map(|t| t.to_string())
        .unwrap_or_default()
}

fn parse_iso(s: &str) -> Option<i64> {
    s.trim()
        .parse::<Timestamp>()
        .ok()
        .map(|t| t.as_millisecond())
}

/// A GPX file.
pub fn gpx(tracks: &[Track], places: &[Waypoint]) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"Plenty Find\" xmlns=\"http://www.topografix.com/GPX/1/1\">\n",
    );
    for w in places {
        s.push_str(&format!(
            "<wpt lat=\"{}\" lon=\"{}\"><name>{}</name></wpt>\n",
            w.lat,
            w.lon,
            esc(&w.name)
        ));
    }
    for t in tracks {
        s.push_str(&format!("<trk><name>{}</name><trkseg>\n", esc(&t.name)));
        for p in &t.points {
            s.push_str(&format!(
                "<trkpt lat=\"{}\" lon=\"{}\"><time>{}</time><hdop>{}</hdop><speed>{}</speed></trkpt>\n",
                p.1,
                p.2,
                iso(p.0),
                p.3,
                p.4 / 3.6
            ));
        }
        s.push_str("</trkseg></trk>\n");
    }
    s.push_str("</gpx>\n");
    s
}

fn attr(tag: &str, name: &str) -> Option<f64> {
    let k = format!("{name}=\"");
    let i = tag.find(&k)? + k.len();
    let rest = tag.get(i..)?;
    rest.get(..rest.find('"')?)?
        .trim()
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
}

fn inner<'a>(s: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let i = s.find(&open)? + open.len();
    let rest = s.get(i..)?;
    rest.get(..rest.find(&format!("</{tag}>"))?)
}

/// Splits `s` into the pieces starting at each `<tag` (a longer name such as `<trkseg>` for `<trk>` isn't the tag),
/// each running to the next one.
fn pieces<'a>(s: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}");
    let starts: Vec<usize> = s
        .match_indices(&open)
        .map(|(i, _)| i)
        .filter(|i| {
            s.get(i + open.len()..)
                .and_then(|r| r.chars().next())
                .is_some_and(|c| c == ' ' || c == '>' || c == '/')
        })
        .collect();
    let mut out = Vec::new();
    for (n, start) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(s.len());
        if let Some(p) = s.get(*start..end) {
            out.push(p);
        }
    }
    out
}

/// Reads a GPX file (tracks and waypoints); anything it can't read is skipped.
pub fn read_gpx(s: &str) -> Read {
    let mut r = Read::default();
    for w in pieces(s, "wpt") {
        if let (Some(lat), Some(lon)) = (attr(w, "lat"), attr(w, "lon")) {
            let name = inner(w, "name")
                .map(unesc)
                .unwrap_or_else(|| "Place".into());
            r.waypoints.push(Waypoint { name, lat, lon });
        }
    }
    for t in pieces(s, "trk") {
        let name = inner(t, "name").map(unesc).unwrap_or_default();
        let mut points = Vec::new();
        for p in pieces(t, "trkpt") {
            let (Some(lat), Some(lon)) = (attr(p, "lat"), attr(p, "lon")) else {
                continue;
            };
            let Some(time) = inner(p, "time").and_then(parse_iso) else {
                continue;
            };
            let acc = inner(p, "hdop")
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(10.0);
            let kmh = inner(p, "speed")
                .and_then(|v| v.trim().parse::<f64>().ok())
                .map(|v| v * 3.6)
                .unwrap_or(0.0);
            points.push(HPoint(time, lat, lon, acc, (kmh * 10.0).round() / 10.0));
        }
        if !points.is_empty() {
            r.tracks.push(Track { name, points });
        }
    }
    r
}

/// A KML file.
pub fn kml(tracks: &[Track], places: &[Waypoint]) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<kml xmlns=\"http://www.opengis.net/kml/2.2\" xmlns:gx=\"http://www.google.com/kml/ext/2.2\"><Document><name>Plenty Find</name>\n",
    );
    for w in places {
        s.push_str(&format!(
            "<Placemark><name>{}</name><Point><coordinates>{},{}</coordinates></Point></Placemark>\n",
            esc(&w.name),
            w.lon,
            w.lat
        ));
    }
    for t in tracks {
        s.push_str(&format!(
            "<Placemark><name>{}</name><gx:Track>\n",
            esc(&t.name)
        ));
        for p in &t.points {
            s.push_str(&format!("<when>{}</when>\n", iso(p.0)));
        }
        for p in &t.points {
            s.push_str(&format!("<gx:coord>{} {} 0</gx:coord>\n", p.2, p.1));
        }
        s.push_str("</gx:Track></Placemark>\n");
    }
    s.push_str("</Document></kml>\n");
    s
}

/// Reads a KML file (points as places, `gx:Track` as tracks).
pub fn read_kml(s: &str) -> Read {
    let mut r = Read::default();
    for pm in pieces(s, "Placemark") {
        let name = inner(pm, "name").map(unesc).unwrap_or_default();
        if let Some(c) = inner(pm, "coordinates").filter(|_| pm.contains("<Point")) {
            let mut it = c.trim().split(',').map(|v| v.trim().parse::<f64>());
            if let (Some(Ok(lon)), Some(Ok(lat))) = (it.next(), it.next()) {
                r.waypoints.push(Waypoint {
                    name: if name.is_empty() {
                        "Place".into()
                    } else {
                        name
                    },
                    lat,
                    lon,
                });
            }
            continue;
        }
        let whens: Vec<i64> = pieces(pm, "when")
            .iter()
            .filter_map(|w| inner(w, "when").and_then(parse_iso))
            .collect();
        let coords: Vec<(f64, f64)> = pieces(pm, "gx:coord")
            .iter()
            .filter_map(|c| {
                let v: Vec<f64> = inner(c, "gx:coord")?
                    .split_whitespace()
                    .filter_map(|x| x.parse().ok())
                    .collect();
                Some((*v.get(1)?, *v.first()?))
            })
            .collect();
        let points: Vec<HPoint> = whens
            .iter()
            .zip(coords)
            .map(|(t, (lat, lon))| HPoint(*t, lat, lon, 10.0, 0.0))
            .collect();
        if !points.is_empty() {
            r.tracks.push(Track { name, points });
        }
    }
    r
}

/// Plenty's formula guard: a cell starting with = + - @ gets a leading '.
fn cell(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@']) && s.parse::<f64>().is_err() {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// History points as CSV: time, latitude, longitude, accuracy, km/h.
pub fn history_csv(points: &[HPoint]) -> String {
    let mut s = String::from("time,latitude,longitude,accuracy_m,speed_kmh\n");
    for p in points {
        s.push_str(&format!("{},{},{},{},{}\n", iso(p.0), p.1, p.2, p.3, p.4));
    }
    s
}

/// Reads history CSV (ours, or any with time, latitude and longitude columns).
pub fn read_history_csv(s: &str) -> Vec<HPoint> {
    let mut lines = s.lines();
    let Some(head) = lines.next() else {
        return Vec::new();
    };
    let cols: Vec<String> = head.split(',').map(|c| c.trim().to_lowercase()).collect();
    let find = |names: &[&str]| cols.iter().position(|c| names.contains(&c.as_str()));
    let (Some(ti), Some(la), Some(lo)) = (
        find(&["time", "timestamp"]),
        find(&["latitude", "lat"]),
        find(&["longitude", "lon", "lng"]),
    ) else {
        return Vec::new();
    };
    let acc = find(&["accuracy_m", "accuracy"]);
    let spd = find(&["speed_kmh"]);
    lines
        .filter_map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            let num = |i: Option<usize>| {
                i.and_then(|i| f.get(i))
                    .and_then(|v| v.trim().parse::<f64>().ok())
            };
            let t = f.get(ti).and_then(|v| parse_iso(v))?;
            Some(HPoint(
                t,
                num(Some(la))?,
                num(Some(lo))?,
                num(acc).unwrap_or(10.0),
                num(spd).unwrap_or(0.0),
            ))
        })
        .filter(|p| crate::geo::Point::new(p.1, p.2).is_valid())
        .collect()
}

/// Drives as CSV: start, end, from, to, km, minutes, average, top, passenger.
pub fn drives_csv(rows: &[(i64, i64, String, String, &crate::drives::Drive)]) -> String {
    let mut s = String::from("start,end,from,to,km,minutes,average_kmh,top_kmh,passenger\n");
    for (start, end, from, to, d) in rows {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            iso(*start),
            iso(*end),
            cell(from),
            cell(to),
            d.km,
            d.minutes,
            d.avg,
            d.top,
            if d.passenger { "yes" } else { "no" }
        ));
    }
    s
}

/// OwnTracks JSON (an export of `_type: location` objects, as a list or one per line) as history points.
pub fn read_owntracks(s: &str) -> Vec<HPoint> {
    let one = |v: &Value| -> Option<HPoint> {
        if v.get("_type")?.as_str()? != "location" {
            return None;
        }
        let t = v.get("tst")?.as_i64()? * 1000;
        let lat = v.get("lat")?.as_f64()?;
        let lon = v.get("lon")?.as_f64()?;
        let acc = v.get("acc").and_then(Value::as_f64).unwrap_or(10.0);
        let vel = v.get("vel").and_then(Value::as_f64).unwrap_or(0.0);
        crate::geo::Point::new(lat, lon)
            .is_valid()
            .then_some(HPoint(t, lat, lon, acc, vel))
    };
    match serde_json::from_str::<Value>(s) {
        Ok(Value::Array(a)) => a.iter().filter_map(one).collect(),
        Ok(v) => v
            .get("locations")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(one).collect())
            .or_else(|| one(&v).map(|p| vec![p]))
            .unwrap_or_default(),
        Err(_) => s
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter_map(|v| one(&v))
            .collect(),
    }
}

/// Bringing in only adds what isn't there: points at a time already kept are left out.
pub fn only_new(have: &[HPoint], incoming: Vec<HPoint>) -> Vec<HPoint> {
    let times: std::collections::BTreeSet<i64> = have.iter().map(|p| p.0).collect();
    incoming
        .into_iter()
        .filter(|p| !times.contains(&p.0))
        .collect()
}

/// "Added 3 places and 41 days of history".
pub fn added_line(places: usize, days: usize, drives: usize) -> String {
    let n = |c: usize, one: &str, many: &str| {
        if c == 1 {
            format!("1 {one}")
        } else {
            format!("{c} {many}")
        }
    };
    let mut parts = Vec::new();
    if places > 0 {
        parts.push(n(places, "place", "places"));
    }
    if days > 0 {
        parts.push(n(days, "day of history", "days of history"));
    }
    if drives > 0 {
        parts.push(n(drives, "drive", "drives"));
    }
    match parts.len() {
        0 => "Nothing new to add".into(),
        1 => format!("Added {}", parts.join("")),
        _ => {
            let last = parts.pop().unwrap_or_default();
            format!("Added {} and {last}", parts.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts() -> Vec<HPoint> {
        vec![
            HPoint(1_797_204_600_000, -35.22, 149.2, 5.0, 36.0),
            HPoint(1_797_204_660_000, -35.23, 149.21, 8.0, 0.0),
        ]
    }

    #[test]
    fn gpx_both_ways() {
        let t = Track {
            name: "Mum & Dad's <day>".into(),
            points: pts(),
        };
        let w = Waypoint {
            name: "Home".into(),
            lat: -35.22,
            lon: 149.2,
        };
        let r = read_gpx(&gpx(std::slice::from_ref(&t), std::slice::from_ref(&w)));
        assert_eq!(r.waypoints, vec![w]);
        assert_eq!(r.tracks.len(), 1);
        assert_eq!(r.tracks[0].name, t.name);
        assert_eq!(r.tracks[0].points, t.points);
        assert_eq!(
            read_gpx("<gpx><trk><trkseg><trkpt lat=\"x\"/></trkseg></trk></gpx>"),
            Read::default()
        );
    }

    #[test]
    fn kml_both_ways() {
        let t = Track {
            name: "Drive".into(),
            points: pts(),
        };
        let w = Waypoint {
            name: "Work".into(),
            lat: -35.3,
            lon: 149.15,
        };
        let r = read_kml(&kml(&[t], std::slice::from_ref(&w)));
        assert_eq!(r.waypoints, vec![w]);
        assert_eq!(r.tracks[0].points.len(), 2);
        assert_eq!(
            (r.tracks[0].points[1].1, r.tracks[0].points[1].2),
            (-35.23, 149.21)
        );
    }

    #[test]
    fn csv_both_ways_and_the_guard() {
        assert_eq!(read_history_csv(&history_csv(&pts())), pts());
        assert!(read_history_csv("a,b\n1,2").is_empty());
        assert_eq!(cell("=SUM(A1)"), "'=SUM(A1)");
        assert_eq!(cell("-12.5"), "-12.5");
        assert_eq!(cell("Home, sweet"), "\"Home, sweet\"");
    }

    #[test]
    fn owntracks_in() {
        let list = r#"[{"_type":"location","tst":1797204600,"lat":-35.22,"lon":149.2,"acc":12,"vel":40},{"_type":"waypoint"}]"#;
        let p = read_owntracks(list);
        assert_eq!(
            p,
            vec![HPoint(1_797_204_600_000, -35.22, 149.2, 12.0, 40.0)]
        );
        let lines = "{\"_type\":\"location\",\"tst\":1,\"lat\":1,\"lon\":2}\nnot json\n";
        assert_eq!(read_owntracks(lines).len(), 1);
        let rec = r#"{"locations":[{"_type":"location","tst":2,"lat":1,"lon":2}]}"#;
        assert_eq!(read_owntracks(rec).len(), 1);
        assert_eq!(only_new(&pts(), pts()).len(), 0);
    }

    #[test]
    fn added_words() {
        assert_eq!(
            added_line(3, 41, 0),
            "Added 3 places and 41 days of history"
        );
        assert_eq!(added_line(1, 0, 0), "Added 1 place");
        assert_eq!(
            added_line(1, 1, 2),
            "Added 1 place, 1 day of history and 2 drives"
        );
        assert_eq!(added_line(0, 0, 0), "Nothing new to add");
    }
}
