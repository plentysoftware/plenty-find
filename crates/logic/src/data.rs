//! Backups (Settings › Backups): Find's backup is Plenty Core's Export everything zip with every record of the
//! `find` collection (with its id, share and whether it's in the bin) and the settings. A backup a day goes to the
//! app's own `backups` folder, the newest 7 kept; a second copy can go to a folder the person picks.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry as ZipEntry, Info, Part};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The start of every backup file's name.
pub const PREFIX: &str = "plenty-find-";

/// The backup file's name for now ("plenty-find-2026-12-17-0302.zip").
pub fn backup_name(phone: &dyn Phone) -> String {
    let when = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).strftime("%Y-%m-%d-%H%M").to_string())
        .unwrap_or_else(|_| "backup".into());
    format!("{PREFIX}{when}.zip")
}

/// Find's backup: every record and the settings.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let records: Vec<Value> = k
        .store
        .list(find::model::COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "data": s.data}))
        .collect();
    let data =
        serde_json::to_vec(&json!({"collection": find::model::COLLECTION, "records": records}))
            .map_err(|e| e.to_string())?;
    let settings = serde_json::to_vec(&k.settings).map_err(|e| e.to_string())?;
    let parts = vec![
        Part::new("data:find", &["data"], move || {
            Ok(ZipEntry::bytes("data/find.json", data))
        }),
        Part::new("settings", &["settings"], move || {
            Ok(ZipEntry::bytes("settings.json", settings))
        }),
    ];
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: crate::w("app_name"),
        version: Some(crate::VERSION.into()),
        made: phone.now(),
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// A backup is due a day after the last one.
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= 86_400_000
}

/// The newest backup's time in `dir` (ms), or 0.
pub fn last_backup(dir: &std::path::Path) -> i64 {
    std::fs::read_dir(dir)
        .ok()
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The backup names to remove so the newest 7 stay (oldest first).
pub fn too_many(names: &[String]) -> Vec<String> {
    let mut mine: Vec<String> = names
        .iter()
        .filter(|n| n.starts_with(PREFIX) && n.ends_with(".zip"))
        .cloned()
        .collect();
    mine.sort();
    let extra = mine.len().saturating_sub(7);
    mine.into_iter().take(extra).collect()
}

/// Writes a daily backup into `dir`, keeping the newest 7.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = backup(k, phone)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    for old in too_many(&names) {
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_seven_stay() {
        let names: Vec<String> = (1..=9)
            .map(|d| format!("{PREFIX}2026-12-0{d}-0300.zip"))
            .chain(["other.zip".to_string()])
            .collect();
        assert_eq!(
            too_many(&names),
            vec![
                format!("{PREFIX}2026-12-01-0300.zip"),
                format!("{PREFIX}2026-12-02-0300.zip")
            ]
        );
        assert!(backup_due(0, 86_400_000));
        assert!(!backup_due(1, 86_400_000));
    }
}
