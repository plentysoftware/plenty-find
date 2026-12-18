//! What Find keeps on the phone: the `find` collection in Plenty Core's store (`plenty-store`, one SQLite file),
//! the settings (`find-settings.json`, every key of `find::settings`), and this phone's own state (`find-app.json`:
//! set up or not, the shared look, the engine's state between rounds). Nothing here leaves the phone by itself; the
//! sync round sends the store's marked records.

use std::path::{Path, PathBuf};

use find::model::{Kind, Record, COLLECTION};
use plenty_store::Store;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// This phone's own state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// First open and the steps are done.
    pub welcomed: bool,
    /// The person chose Find on this phone only (no server).
    pub phone_only: bool,
    /// Plenty Core's shared look and App lock.
    pub shared: Map<String, Value>,
    /// This person's id (the server's, or `me` on a phone alone).
    pub me: String,
    /// Show only my area's random seed for this session.
    pub area_seed: u64,
    /// Place suggestions hidden by Not now: (lat, lon, until).
    pub hidden: Vec<(f64, f64, i64)>,
    /// When a suggestion last showed.
    pub suggested_at: i64,
    /// Strips the person said OK to: offline, no GPS.
    pub ok_offline: bool,
    /// The no-GPS strip's OK.
    pub ok_no_gps: bool,
    /// The last fix kept (for the map and the strips): t, lat, lon, accuracy.
    pub last_fix: Option<(i64, f64, f64, f64)>,
    /// The last time the server answered.
    pub last_server: i64,
    /// The group on the map ("" = Family).
    pub group: String,
    /// The phone's time zone, kept each start for words with times.
    pub zone: String,
    /// The country this phone is in, and when each country's map was last offered.
    pub country: find::country::Checker,
    /// The household server's country maps as last heard: (code, name, bytes, ready).
    pub countries: Vec<(String, String, u64, bool)>,
    /// This phone's countries asked of the server (code), so the offer isn't made again.
    pub asked: Vec<String>,
    /// The folder the person picked for a second copy of each backup (Android's address for it), or "".
    pub backup_tree: String,
    /// How often Plenty Connect syncs, in minutes (0: every 15).
    pub sync_minutes: i64,
}

/// Everything kept.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// Settings by key (`sharing.on`…), only those changed from the default.
    pub settings: Map<String, Value>,
    /// This phone's state.
    pub state: State,
    dir: PathBuf,
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(p: &Path) -> T {
    std::fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let store = Store::open(&dir.join("store")).map_err(|e| format!("{e:?}"))?;
        let mut state: State = read_json(&dir.join("find-app.json"));
        if state.me.is_empty() {
            state.me = "me".into();
        }
        Ok(Kept {
            store,
            settings: read_json(&dir.join("find-settings.json")),
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings and the state.
    pub fn save(&self) -> Result<(), String> {
        let write = |name: &str, v: &dyn erased::Json| -> Result<(), String> {
            let tmp = self.dir.join(format!("{name}.new"));
            std::fs::write(&tmp, v.json()).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, self.dir.join(name)).map_err(|e| e.to_string())
        };
        write("find-settings.json", &self.settings)?;
        write("find-app.json", &self.state)
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A setting's value (the default when unchanged).
    pub fn get(&self, key: &str) -> Value {
        self.settings
            .get(key)
            .cloned()
            .or_else(|| find::settings::default_of(key))
            .unwrap_or(Value::Null)
    }

    /// A yes/no setting.
    pub fn on(&self, key: &str) -> bool {
        self.get(key).as_bool().unwrap_or(false)
    }

    /// A number setting.
    pub fn num(&self, key: &str) -> i64 {
        let v = self.get(key);
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f as i64))
            .unwrap_or(0)
    }

    /// A text setting.
    pub fn text(&self, key: &str) -> String {
        self.get(key).as_str().unwrap_or("").to_string()
    }

    /// Changes a setting (back to the default removes it).
    pub fn set(&mut self, key: &str, v: Value) {
        if find::settings::default_of(key).as_ref() == Some(&v) {
            self.settings.remove(key);
        } else {
            self.settings.insert(key.to_string(), v);
        }
    }

    /// Every record of a kind (not in the bin).
    pub fn all(&self, kind: Kind) -> Vec<Record> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| Record::from_json(&serde_json::json!({"id": s.id, "data": s.data})))
            .filter(|r| r.kind == kind)
            .collect()
    }

    /// One record.
    pub fn one(&self, id: &str) -> Option<Record> {
        let s = self.store.get(COLLECTION, id).ok()??;
        if s.deleted {
            return None;
        }
        Record::from_json(&serde_json::json!({"id": s.id, "data": s.data}))
    }

    /// Keeps a record (marked to be sent).
    pub fn put(&self, r: &Record, now: i64) -> Result<(), String> {
        let data = r.to_json().get("data").cloned().unwrap_or(Value::Null);
        self.store
            .put(COLLECTION, &r.id, data, now)
            .map_err(|e| format!("{e:?}"))?;
        // everyone in the household sees everything by default; the server applies each person's `visibility`
        // record before sending anything on (handover §8.3)
        self.store
            .set_share(COLLECTION, &r.id, "household")
            .map_err(|e| format!("{e:?}"))
    }

    /// To the bin (30 days).
    pub fn bin(&self, id: &str, now: i64) -> Result<(), String> {
        self.store
            .delete(COLLECTION, id, now)
            .map_err(|e| format!("{e:?}"))
    }

    /// Back from the bin, shared with the household as everything Find keeps is (a bin brought back from a backup
    /// made before Plenty Core 0.32.0 didn't say who a thing was shared with).
    pub fn put_back(&self, id: &str) -> Result<(), String> {
        self.store
            .put_back(COLLECTION, id)
            .map_err(|e| format!("{e:?}"))?;
        self.store
            .set_share(COLLECTION, id, "household")
            .map_err(|e| format!("{e:?}"))
    }

    /// What's in the bin: (id, what it is, when it went).
    pub fn in_bin(&self) -> Vec<(String, String, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .map(|s| {
                let name = s
                    .data
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let kind = s
                    .data
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let what = if name.is_empty() { kind } else { name };
                (s.id, what, s.deleted_at.unwrap_or(0))
            })
            .collect()
    }

    /// A new record id, device-prefixed as the Standard asks.
    pub fn new_id(&self, now: i64, seed: u64) -> String {
        format!("{}-{:x}{:04x}", self.state.me, now, seed & 0xffff)
    }
}

mod erased {
    /// Anything kept as JSON.
    pub trait Json {
        fn json(&self) -> Vec<u8>;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> Vec<u8> {
            serde_json::to_vec_pretty(self).unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_settings_state_and_records() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        assert!(k.on("sharing.on"));
        assert_eq!(k.num("history.keep_days"), 30);
        k.set("history.keep_days", serde_json::json!(90));
        k.state.welcomed = true;
        k.save().unwrap();
        let r = Record::new(Kind::Place, "me-1").with("name", serde_json::json!("Home"));
        k.put(&r, 1).unwrap();
        let k = Kept::open(d.path()).unwrap();
        assert_eq!(k.num("history.keep_days"), 90);
        assert!(k.state.welcomed);
        assert_eq!(k.all(Kind::Place).len(), 1);
        k.bin("me-1", 2).unwrap();
        assert!(k.all(Kind::Place).is_empty());
        assert_eq!(k.in_bin()[0].1, "Home");
        k.put_back("me-1").unwrap();
        assert!(k.one("me-1").is_some());
    }
}
