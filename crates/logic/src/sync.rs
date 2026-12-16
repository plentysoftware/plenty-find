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

/// One sync round: sends what's marked, takes what's new. Gives (sent, received).
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    if let Some(me) = client.person_id() {
        k.state.me = me;
    }
    match Engine::new(client, &Source(&k.store)).sync() {
        Ok(r) => {
            k.state.last_server = phone.now();
            let _ = k.save();
            phone.log(&format!("sync: sent {} got {}", r.sent, r.received));
            phone.widgets_changed();
            Ok((r.sent, r.received))
        }
        Err(e) => Err(e.message),
    }
}
