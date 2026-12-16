//! The `find` collection's records (handover §9.3): one collection, the kind in the data. Records keep fields they
//! don't know (Standard §9.2: unknown fields kept, `null` clears, missing leaves alone), so an older Find never drops
//! what a newer one wrote.
//!
//! ```
//! use find::model::{Kind, Record};
//! let r = Record::new(Kind::Location, "p1.now").with("lat", serde_json::json!(-19.25)).with("future", serde_json::json!("kept"));
//! let back = Record::from_json(&r.to_json()).unwrap();
//! assert_eq!(back.kind, Kind::Location);
//! assert_eq!(back.str("future"), Some("kept"));
//! ```

use serde_json::{Map, Value};

/// The collection's name.
pub const COLLECTION: &str = "find";

/// A record's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Where a person is now (`<personId>.now`).
    Location,
    /// A batch of history points (`<personId>.h.<day>.<n>`).
    History,
    /// A drive (`<personId>.d.<start ms>`).
    Drive,
    /// A place.
    Place,
    /// Who sees what (`<personId>.vis`).
    Visibility,
    /// A pause (`<personId>.pause`).
    Pause,
    /// Show only my area (`<personId>.area`).
    Area,
    /// A group.
    Group,
    /// A check-in.
    Checkin,
    /// An alert event (crash, help, ok, arrived, left, notby, lowbattery, stopped).
    AlertEvent,
    /// Who looked (`<viewerId>.look.<personId>`).
    Look,
    /// A share-for-a-while link.
    ShareLink,
    /// Asking the server for a country's map.
    MapRequest,
    /// A per-person alert choice ("Tell me when Mum gets home").
    Alert,
    /// How the family reaches this person: the number Call and Message use (`<personId>.card`).
    Card,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Kind; 15] = [
        Kind::Location,
        Kind::History,
        Kind::Drive,
        Kind::Place,
        Kind::Visibility,
        Kind::Pause,
        Kind::Area,
        Kind::Group,
        Kind::Checkin,
        Kind::AlertEvent,
        Kind::Look,
        Kind::ShareLink,
        Kind::MapRequest,
        Kind::Alert,
        Kind::Card,
    ];

    /// The `kind` word.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Location => "location",
            Kind::History => "history",
            Kind::Drive => "drive",
            Kind::Place => "place",
            Kind::Visibility => "visibility",
            Kind::Pause => "pause",
            Kind::Area => "area",
            Kind::Group => "group",
            Kind::Checkin => "checkin",
            Kind::AlertEvent => "alertevent",
            Kind::Look => "look",
            Kind::ShareLink => "sharelink",
            Kind::MapRequest => "maprequest",
            Kind::Alert => "alert",
            Kind::Card => "card",
        }
    }

    /// From the `kind` word.
    pub fn from_key(k: &str) -> Option<Kind> {
        Kind::ALL.iter().copied().find(|x| x.key() == k)
    }

    /// The id for a person's one-per-person record (`.now`, `.vis`, `.pause`, `.area`).
    pub fn person_id(self, person: &str) -> Option<String> {
        let suffix = match self {
            Kind::Location => "now",
            Kind::Visibility => "vis",
            Kind::Pause => "pause",
            Kind::Area => "area",
            Kind::Card => "card",
            _ => return None,
        };
        Some(format!("{person}.{suffix}"))
    }

    /// Whether the person's Keep setting clears it nightly.
    pub fn kept_for_a_time(self) -> bool {
        matches!(self, Kind::History | Kind::Drive)
    }
}

/// The person a person-keyed id belongs to (`p1.now`, `p1.h.…`, `p1.d.…` → `p1`).
pub fn owner_of(id: &str) -> Option<&str> {
    let (p, rest) = id.split_once('.')?;
    matches!(
        rest.split('.').next(),
        Some("now" | "vis" | "pause" | "area" | "card" | "h" | "d")
    )
    .then_some(p)
}

/// A drive's id.
pub fn drive_id(person: &str, start: i64) -> String {
    format!("{person}.d.{start}")
}

/// A look's id.
pub fn look_id(viewer: &str, person: &str) -> String {
    format!("{viewer}.look.{person}")
}

/// One record: its id, kind and fields (unknown ones kept).
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The id.
    pub id: String,
    /// The kind.
    pub kind: Kind,
    /// Every field but `kind`.
    pub fields: Map<String, Value>,
}

impl Record {
    /// An empty record.
    pub fn new(kind: Kind, id: &str) -> Record {
        Record {
            id: id.into(),
            kind,
            fields: Map::new(),
        }
    }

    /// With a field set.
    pub fn with(mut self, k: &str, v: Value) -> Record {
        self.fields.insert(k.into(), v);
        self
    }

    /// The record's data as sent (`kind` plus the fields).
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("kind".into(), Value::String(self.kind.key().into()));
        for (k, v) in &self.fields {
            m.insert(k.clone(), v.clone());
        }
        let mut out = Map::new();
        out.insert("id".into(), Value::String(self.id.clone()));
        out.insert("data".into(), Value::Object(m));
        Value::Object(out)
    }

    /// From `{id, data: {kind, …}}`; an unknown kind is `None` (kept by the store as it is, never shown).
    pub fn from_json(v: &Value) -> Option<Record> {
        let id = v.get("id")?.as_str()?;
        let data = v.get("data")?.as_object()?;
        let kind = Kind::from_key(data.get("kind")?.as_str()?)?;
        let mut fields = data.clone();
        fields.remove("kind");
        Some(Record {
            id: id.into(),
            kind,
            fields,
        })
    }

    /// A text field.
    pub fn str(&self, k: &str) -> Option<&str> {
        self.fields.get(k)?.as_str()
    }

    /// A number field.
    pub fn num(&self, k: &str) -> Option<f64> {
        self.fields.get(k)?.as_f64().filter(|n| n.is_finite())
    }

    /// A whole-number field.
    pub fn int(&self, k: &str) -> Option<i64> {
        let v = self.fields.get(k)?;
        v.as_i64()
            .or_else(|| v.as_f64().filter(|n| n.is_finite()).map(|n| n as i64))
    }

    /// A yes/no field.
    pub fn flag(&self, k: &str) -> Option<bool> {
        self.fields.get(k)?.as_bool()
    }

    /// Merges a change: `null` clears, missing leaves alone, unknown fields kept.
    pub fn merge(&mut self, change: &Map<String, Value>) {
        for (k, v) in change {
            if k == "kind" {
                continue;
            }
            if v.is_null() {
                self.fields.remove(k);
            } else {
                self.fields.insert(k.clone(), v.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kinds_and_ids() {
        for k in Kind::ALL {
            assert_eq!(Kind::from_key(k.key()), Some(k));
        }
        assert_eq!(Kind::from_key("nope"), None);
        assert_eq!(Kind::Location.person_id("p1").unwrap(), "p1.now");
        assert_eq!(Kind::Place.person_id("p1"), None);
        assert_eq!(Kind::Card.person_id("p1").unwrap(), "p1.card");
        assert_eq!(owner_of("p1.card"), Some("p1"));
        assert_eq!(owner_of("p1.h.2026-12-14.3"), Some("p1"));
        assert_eq!(owner_of(&drive_id("p1", 5)), Some("p1"));
        assert_eq!(owner_of("dev1-abc"), None);
        assert_eq!(look_id("v", "p"), "v.look.p");
        assert!(Kind::History.kept_for_a_time() && !Kind::Place.kept_for_a_time());
    }

    #[test]
    fn merge_rules() {
        let v = json!({"id": "x", "data": {"kind": "place", "name": "Home", "radius_m": 150, "colour": "red"}});
        let mut r = Record::from_json(&v).unwrap();
        let change = json!({"radius_m": 200, "colour": null, "kind": "drive"});
        r.merge(change.as_object().unwrap());
        assert_eq!(r.kind, Kind::Place);
        assert_eq!(r.int("radius_m"), Some(200));
        assert_eq!(r.str("colour"), None);
        assert_eq!(r.str("name"), Some("Home"));
        assert!(Record::from_json(&json!({"id": "x", "data": {"kind": "spaceship"}})).is_none());
        assert_eq!(
            Record::new(Kind::Pause, "p.pause")
                .with("until", json!(1.5))
                .int("until"),
            Some(1)
        );
    }
}
