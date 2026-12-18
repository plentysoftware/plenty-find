//! Plenty Connect's sync for the `find` collection: Plenty Core's engine with the store as its source. The server
//! filters what each person may see (handover §12.2), so what comes back is only what this person is allowed.

use std::io::Read;

use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};

use crate::keep::Kept;
use crate::phone::Phone;

/// The store as the sync engine's source, for the `find` collection.
pub struct Source<'a>(pub &'a Store);

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![find::model::COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        self.0.pending(collection)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.0.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.0.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.0.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.0.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.0.stays_here(change)
    }
}

/// This phone's own id before joining, in ids and in fields (`crate::keep`).
const BEFORE: &str = "me";

/// The fields that name a person (`crate::act`): the place's owner, who made a group, who checked in, whose alert.
const PERSON_FIELDS: [&str; 3] = ["owner", "made_by", "person"];

/// A record's id once the phone has joined, for one made before (`plenty_store::rekey`): a person-keyed one (`me.now`,
/// `me.h.…`, `me.look.…`) becomes the person's; any other (`me-…`, `Kept::new_id`) takes the phone's prefix.
pub fn joined_id(id: &str, person: &str, prefix: &str) -> Option<String> {
    if person.is_empty() || person == BEFORE {
        return None;
    }
    if let Some(rest) = id.strip_prefix(BEFORE).and_then(|r| r.strip_prefix('.')) {
        return Some(format!("{person}.{rest}"));
    }
    id.strip_prefix(BEFORE)
        .filter(|r| r.starts_with('-'))
        .map(|_| format!("{prefix}{id}"))
}

/// Records made before joining take the person's and this phone's ids (`plenty_store::rekey`), and the fields that named
/// this phone's own id (`me`) name the person.
pub fn own_ids(k: &Kept, prefix: &str, person: &str) -> Result<plenty_store::rekey::Moves, String> {
    let moves =
        plenty_store::rekey::on_join(&k.store, find::model::COLLECTION, prefix, |id, _| {
            joined_id(id, person, prefix)
        })?;
    for id in moves.values() {
        let Some(s) = k
            .store
            .get(find::model::COLLECTION, id)
            .map_err(|e| e.to_string())?
        else {
            continue;
        };
        let mut data = s.data.clone();
        if let Some(m) = data.as_object_mut() {
            for f in PERSON_FIELDS {
                if m.get(f).and_then(serde_json::Value::as_str) == Some(BEFORE) {
                    m.insert(f.into(), person.into());
                }
            }
            if let Some(serde_json::Value::Array(a)) = m.get_mut("members") {
                for x in a.iter_mut() {
                    if x.as_str() == Some(BEFORE) {
                        *x = person.into();
                    }
                }
            }
        }
        if data != s.data && !s.deleted {
            k.store
                .put(find::model::COLLECTION, id, data, 0)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(moves)
}

/// One sync round: before the first push to a server what's there comes down first (a paired phone's records,
/// already sent under its prefix) and the records made before joining take their ids (Plenty Core's
/// `Engine::ready_to_push`); then your own things come back after a reinstall or on a new phone
/// (`Engine::sync_restoring`), what's marked is sent and what's new taken. Gives (sent, received).
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    if let Some(me) = client.person_id() {
        k.state.me = me;
    }
    let prefix = client.prefix().unwrap_or_default();
    let source = Source(&k.store);
    let engine = Engine::new(client, &source);
    engine
        .ready_to_push(
            plenty_store::rekey::due(&k.store, find::model::COLLECTION, &prefix),
            || own_ids(k, &prefix, &client.person_id().unwrap_or_default()).map(|_| ()),
        )
        .map_err(|e| e.message)?;
    let restore = plenty_store::StoreRestore::new(&k.store, &prefix, &[find::model::COLLECTION]);
    match engine.sync_restoring(&restore) {
        Ok((r, _)) => {
            k.state.last_server = phone.now();
            let _ = k.save();
            phone.log(&format!("sync: sent {} got {}", r.sent, r.received));
            phone.widgets_changed();
            Ok((r.sent, r.received))
        }
        Err(e) => Err(e.message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use find::model::{Kind, Record};
    use serde_json::json;

    #[test]
    fn records_made_before_joining_sync_under_the_persons_and_phones_ids() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let place = Record::new(Kind::Place, "me-19a2b3c4d5e0001")
            .with("name", json!("Home"))
            .with("owner", json!("me"));
        k.put(&place, 1).unwrap();
        let group = Record::new(Kind::Group, "me-19a2b3c4d5e0002")
            .with("name", json!("Us"))
            .with("members", json!(["me", "per_bbbbbbbb"]))
            .with("made_by", json!("me"));
        k.put(&group, 1).unwrap();
        let checkin = Record::new(Kind::Checkin, "me-19a2b3c4d5e0003")
            .with("person", json!("me"))
            .with("place_id", json!("me-19a2b3c4d5e0001"));
        k.put(&checkin, 1).unwrap();
        let vis = Record::new(Kind::Visibility, "me.vis");
        k.put(&vis, 1).unwrap();
        let p = "dev_abcdefgh.";
        let per = "per_aaaaaaaa";
        own_ids(&k, p, per).unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(find::model::COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        assert_eq!(
            sent,
            vec![
                format!("{p}me-19a2b3c4d5e0001"),
                format!("{p}me-19a2b3c4d5e0002"),
                format!("{p}me-19a2b3c4d5e0003"),
                format!("{per}.vis"),
            ]
        );
        // the check-in still names its place, and everything names the person
        let c = k.one(&format!("{p}me-19a2b3c4d5e0003")).unwrap();
        assert_eq!(
            c.fields["place_id"],
            json!(format!("{p}me-19a2b3c4d5e0001"))
        );
        assert_eq!(c.fields["person"], json!(per));
        let g = k.one(&format!("{p}me-19a2b3c4d5e0002")).unwrap();
        assert_eq!(g.fields["members"], json!([per, "per_bbbbbbbb"]));
        assert_eq!(g.fields["made_by"], json!(per));
        let h = k.one(&format!("{p}me-19a2b3c4d5e0001")).unwrap();
        assert_eq!(h.fields["owner"], json!(per));
        assert_eq!(joined_id("per_bbbbbbbb.now", per, p), None);
        assert_eq!(joined_id("meadow", per, p), None);
    }
}
