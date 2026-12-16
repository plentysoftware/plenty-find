//! Sync with another device (Settings › Other ways to sync): Find's records (the `find` collection) go between
//! paired phones on the same Wi-Fi through Plenty Core's runner (`plenty_sync::phone::runner`), each under the same
//! id on every phone. A phone joined to Plenty Connect leaves this to Plenty Connect, so nothing goes twice.

use plenty_store::Store;
use plenty_sync::phone::core::{Records, Store as SyncStore};
use serde_json::{Map, Value};

/// The app's key for pairing.
pub const APP: &str = find::APP_KEY;
/// The background job.
pub const JOB: &str = "other_sync";

/// Find's records as the runner sees them.
pub struct Phones<'a> {
    /// The store.
    pub store: &'a Store,
    /// This phone is joined to Plenty Connect (which keeps the records in step instead).
    pub joined: bool,
}

impl SyncStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, _collection: &str, _local: &str, _data: &Map<String, Value>) -> bool {
        !self.joined
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        // only Find's own records come in
        let whole = serde_json::json!({"id": id, "data": Value::Object(data.clone())});
        if find::model::Record::from_json(&whole).is_none() {
            return Ok(None);
        }
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
}

/// When the next background sync with the other device runs (in seconds), from how often it's set to run.
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;
    use find::model::{Kind, Record, COLLECTION};

    #[test]
    fn records_go_out_and_come_in_under_the_same_id() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::open(d.path()).unwrap();
        let p = Phones {
            store: &store,
            joined: false,
        };
        let place = Record::new(Kind::Place, "dev.p1").with("name", Value::String("Home".into()));
        let data = place.to_json()["data"].as_object().cloned().unwrap();
        assert_eq!(
            p.write(COLLECTION, Some("dev.p1"), &data)
                .unwrap()
                .as_deref(),
            Some("dev.p1")
        );
        assert_eq!(
            p.write(COLLECTION, Some("x"), &Map::new()).unwrap(),
            None,
            "rubbish isn't kept"
        );
        let all = p.records(COLLECTION).unwrap();
        assert_eq!(all.len(), 1);
        assert!(p.include(COLLECTION, "dev.p1", &data));
        let joined = Phones {
            store: &store,
            joined: true,
        };
        assert!(
            !joined.include(COLLECTION, "dev.p1", &data),
            "Plenty Connect keeps them in step instead"
        );
        p.delete(COLLECTION, "dev.p1").unwrap();
        assert!(p.records(COLLECTION).unwrap().is_empty());
    }
}
