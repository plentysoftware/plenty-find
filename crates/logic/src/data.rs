//! Backups (Settings › Backups): Find's backup is Plenty Core's Export everything zip with every record of the `find`
//! collection (with its id and share), the recycle bin (Plenty Core's `bin.json`) and the settings. A backup a day goes
//! to the app's own `backups` folder, the newest 7 kept; a second copy can go to a folder the person picks. Bringing a
//! backup back in adds only what isn't already here (records by id, settings by key), opens a locked backup (Plenty
//! Core's `PLNTYLK` file) with its password, and says what it did.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry as ZipEntry, Info, Part};
use plenty_store::binfile;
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

/// Find's backup: every record, the recycle bin (Plenty Core's `bin.json`, each with its deletion day) and the
/// settings.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let now = phone.now();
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
        everything::bin_part(|| {
            binfile::write(&k.store, &[find::model::COLLECTION], now).map_err(|e| e.to_string())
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

/// Why a backup didn't come back in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// It's locked: ask for its password.
    NeedsPassword,
    /// The password didn't open it.
    WrongPassword,
    /// It isn't a Find backup.
    NotABackup,
    /// A newer Find made it.
    Newer,
}

impl Problem {
    /// What to tell the person.
    pub fn words(self) -> String {
        crate::w(match self {
            Problem::NeedsPassword => "fd_backup_locked",
            Problem::WrongPassword => "fd_backup_wrong_password",
            Problem::NotABackup => "fd_not_a_backup",
            Problem::Newer => "fd_backup_newer",
        })
    }
}

/// What bringing a backup back in did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Brought {
    /// Records added.
    pub added: usize,
    /// Records left alone because they're already here.
    pub already: usize,
    /// Settings added (ones not set here).
    pub settings: usize,
}

impl Brought {
    /// What it did, in words ("Brought back 12 things from the backup. 3 were already here.").
    pub fn words(&self) -> String {
        let mut s = match self.added {
            0 => crate::w("fd_restored_nothing"),
            1 => crate::w("fd_restored_one"),
            n => crate::fill("fd_restored", &[&n.to_string()]),
        };
        // "nothing new" already says it's all here
        if self.added > 0 {
            match self.already {
                0 => {}
                1 => s = format!("{s} {}", crate::w("fd_restored_already_one")),
                n => {
                    s = format!(
                        "{s} {}",
                        crate::fill("fd_restored_already", &[&n.to_string()])
                    )
                }
            }
        }
        match self.settings {
            0 => {}
            1 => s = format!("{s} {}", crate::w("fd_restored_setting_one")),
            n => {
                s = format!(
                    "{s} {}",
                    crate::fill("fd_restored_settings", &[&n.to_string()])
                )
            }
        }
        s
    }
}

/// Whether a picked file is locked (it needs its password before it can come in).
pub fn is_locked(file: &[u8]) -> bool {
    plenty_crypto::locked::is_locked(file)
}

/// Opens a locked backup with its password (slow on purpose: run it away from the screen). A file that isn't locked
/// comes back as it is.
pub fn unlock(file: &[u8], password: &str) -> Result<Vec<u8>, Problem> {
    if !is_locked(file) {
        return Ok(file.to_vec());
    }
    plenty_crypto::locked::unlock(file, password).map_err(|e| match e {
        plenty_crypto::CryptoError::NotThisFormat => Problem::NotABackup,
        _ => Problem::WrongPassword,
    })
}

/// The ids of Find's records in a backup's `bin.json`.
fn bin_ids(bin: &[u8]) -> Vec<String> {
    serde_json::from_slice::<Value>(bin)
        .ok()
        .and_then(|v| v.get("bin").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .filter(|i| i.get("collection").and_then(Value::as_str) == Some(find::model::COLLECTION))
        .filter_map(|i| i.get("id").and_then(Value::as_str).map(str::to_string))
        .collect()
}

/// Brings a backup back in: records that aren't here are added (with their share), the bin's go back into the bin
/// with their own deletion day (Plenty Core's `bin.json`; a backup made before it kept them in `data/find.json`
/// marked as deleted, and those still come back to the bin), and settings not set here are taken in. Nothing already here is changed. A locked file needs `password`.
pub fn restore(
    k: &mut Kept,
    phone: &dyn Phone,
    file: &[u8],
    password: Option<&str>,
) -> Result<Brought, Problem> {
    let zip = match (is_locked(file), password) {
        (true, None) => return Err(Problem::NeedsPassword),
        (true, Some(p)) => unlock(file, p)?,
        (false, _) => file.to_vec(),
    };
    let mut data = Vec::new();
    let opened = match everything::open(Cursor::new(&zip), &mut data) {
        Ok(Some(o)) => o,
        Ok(None) => return Err(Problem::NotABackup),
        Err(plenty_backup::BackupError::Newer) => return Err(Problem::Newer),
        Err(_) => return Err(Problem::NotABackup),
    };
    let v: Value = serde_json::from_slice(&data).map_err(|_| Problem::NotABackup)?;
    if v.get("collection").and_then(Value::as_str) != Some(find::model::COLLECTION) {
        return Err(Problem::NotABackup);
    }
    let mut b = Brought::default();
    let now = phone.now();
    for r in v
        .get("records")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let (Some(id), Some(d)) = (r.get("id").and_then(Value::as_str), r.get("data")) else {
            continue;
        };
        if id.is_empty() || id.len() > 128 {
            continue;
        }
        if find::model::Record::from_json(&json!({"id": id, "data": d})).is_none() {
            continue;
        }
        if k.store
            .get(find::model::COLLECTION, id)
            .ok()
            .flatten()
            .is_some()
        {
            b.already += 1;
            continue;
        }
        if k.store
            .put(find::model::COLLECTION, id, d.clone(), now)
            .is_err()
        {
            continue;
        }
        let share = r
            .get("share")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("household");
        let _ = k.store.set_share(find::model::COLLECTION, id, share);
        // a backup made before bin.json kept the bin's records here, marked as deleted
        if r.get("deleted").and_then(Value::as_bool) == Some(true) {
            let _ = k.store.delete(find::model::COLLECTION, id, now);
        }
        b.added += 1;
    }
    if let Some(bin) = opened.bin() {
        let c = find::model::COLLECTION;
        let before: Vec<String> = k
            .store
            .bin(c)
            .unwrap_or_default()
            .into_iter()
            .map(|s| s.id)
            .collect();
        b.already += bin_ids(bin)
            .iter()
            .filter(|id| k.store.get(c, id).ok().flatten().is_some())
            .count();
        b.added += binfile::restore(&k.store, bin, &[c], now).unwrap_or(0);
        // everyone in the household sees everything by default, as when it was kept (Kept::put)
        for s in k.store.bin(c).unwrap_or_default() {
            if !before.contains(&s.id) {
                let _ = k.store.set_share(c, &s.id, "household");
            }
        }
    }
    if let Some(Value::Object(set)) = opened
        .files
        .get("settings.json")
        .and_then(|s| serde_json::from_slice::<Value>(s).ok())
    {
        for (key, value) in set {
            if !k.settings.contains_key(&key) {
                k.settings.insert(key, value);
                b.settings += 1;
            }
        }
    }
    let _ = k.save();
    if b.added > 0 {
        phone.run_job(crate::phone::jobs::SYNC, true);
    }
    Ok(b)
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
    use crate::act::{save_place, PlaceForm};
    use find::geo::Point;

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

    fn place(id: &str, name: &str) -> PlaceForm {
        PlaceForm {
            id: Some(id.into()),
            name: name.into(),
            kind: find::places::Kind::Other,
            at: Point::new(-35.22, 149.2),
            radius_m: 100.0,
            family: true,
            arrives: true,
            leaves: false,
        }
    }

    /// A phone with two places (one in the bin) and a setting, and its backup.
    fn made() -> (tempfile::TempDir, Kept, P, Vec<u8>) {
        let d = tempfile::tempdir().unwrap();
        let p = P(d.path().to_path_buf());
        let mut k = Kept::open(d.path()).unwrap();
        save_place(&k, &p, &place("me-home", "Home")).unwrap();
        save_place(&k, &p, &place("me-pool", "Pool")).unwrap();
        k.bin("me-pool", p.now()).unwrap();
        k.settings.insert("history.keep_days".into(), json!(90));
        k.save().unwrap();
        let zip = backup(&k, &p).unwrap();
        (d, k, p, zip)
    }

    fn empty() -> (tempfile::TempDir, Kept, P) {
        let d = tempfile::tempdir().unwrap();
        let p = P(d.path().to_path_buf());
        let k = Kept::open(d.path()).unwrap();
        (d, k, p)
    }

    #[test]
    fn a_backup_comes_back_adding_only_what_is_missing() {
        let (_a, _k, _p, zip) = made();
        let (_b, mut k2, p2) = empty();
        k2.settings.insert("history.keep_days".into(), json!(30));
        let got = restore(&mut k2, &p2, &zip, None).unwrap();
        assert_eq!(got.added, 2);
        assert_eq!(got.already, 0);
        let names: Vec<String> = crate::act::places(&k2)
            .into_iter()
            .map(|x| x.name)
            .collect();
        assert_eq!(names, vec!["Home"], "the bin's stays in the bin");
        assert_eq!(k2.in_bin().len(), 1);
        assert_eq!(
            k2.settings.get("history.keep_days"),
            Some(&json!(30)),
            "a setting already here is left as it is"
        );
        let again = restore(&mut k2, &p2, &zip, None).unwrap();
        assert_eq!(
            again,
            Brought {
                added: 0,
                already: 2,
                settings: 0
            }
        );
        assert_eq!(
            again.words(),
            "Nothing new in that backup: it's all here already."
        );
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let (_a, _k, p, zip) = made();
        // in Plenty Core's bin.json, not in the data file
        let mut data = Vec::new();
        let opened = everything::open(Cursor::new(&zip), &mut data)
            .unwrap()
            .unwrap();
        assert!(opened.bin().is_some());
        assert!(!String::from_utf8(data).unwrap().contains("me-pool"));
        let (_b, mut k2, p2) = empty();
        restore(&mut k2, &p2, &zip, None).unwrap();
        let bin = k2.in_bin();
        assert_eq!(bin.len(), 1, "back in the bin");
        assert_eq!(bin[0].0, "me-pool");
        assert_eq!(bin[0].2, p.now(), "with the day it went");
        let s = k2
            .store
            .get(find::model::COLLECTION, "me-pool")
            .unwrap()
            .unwrap();
        assert_eq!(s.share, "household");
    }

    #[test]
    fn a_backup_from_before_bin_json_still_brings_its_bin_back() {
        let (_a, k, p, _zip) = made();
        // the backup as Find wrote it before bin.json: the bin's records in data/find.json, marked as deleted
        let records: Vec<Value> = k
            .store
            .list(find::model::COLLECTION)
            .unwrap()
            .into_iter()
            .chain(k.store.bin(find::model::COLLECTION).unwrap())
            .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "data": s.data}))
            .collect();
        let data =
            serde_json::to_vec(&json!({"collection": find::model::COLLECTION, "records": records}))
                .unwrap();
        let parts = vec![Part::new("data:find", &["data"], move || {
            Ok(ZipEntry::bytes("data/find.json", data))
        })];
        let info = Info {
            app: crate::APP_ID.into(),
            app_name: "Plenty Find".into(),
            version: Some("0.1.0".into()),
            made: p.now(),
        };
        let mut out = Cursor::new(Vec::new());
        everything::write(&mut out, parts, &info).unwrap();
        let (_b, mut k2, p2) = empty();
        let got = restore(&mut k2, &p2, &out.into_inner(), None).unwrap();
        assert_eq!(got.added, 2);
        assert_eq!(
            k2.in_bin().len(),
            1,
            "the old file's binned place is in the bin"
        );
        assert_eq!(crate::act::places(&k2).len(), 1);
    }

    #[test]
    fn a_record_here_is_never_changed() {
        let (_a, _k, _p, zip) = made();
        let (_b, mut k2, p2) = empty();
        save_place(&k2, &p2, &place("me-home", "Our house")).unwrap();
        let got = restore(&mut k2, &p2, &zip, None).unwrap();
        assert_eq!((got.added, got.already), (1, 1));
        let here = crate::act::places(&k2)
            .into_iter()
            .find(|x| x.id == "me-home")
            .unwrap();
        assert_eq!(here.name, "Our house");
        assert_eq!(
            got.words(),
            "Brought back 1 thing from the backup. 1 was already here and stayed as it is. 1 setting you hadn't set came with it."
        );
    }

    #[test]
    fn settings_not_set_here_come_in() {
        let (_a, _k, _p, zip) = made();
        let (_b, mut k2, p2) = empty();
        let got = restore(&mut k2, &p2, &zip, None).unwrap();
        assert_eq!(got.settings, 1);
        assert_eq!(k2.settings.get("history.keep_days"), Some(&json!(90)));
        assert_eq!(
            got.words(),
            "Brought back 2 things from the backup. 1 setting you hadn't set came with it."
        );
    }

    #[test]
    fn a_locked_backup_asks_for_its_password() {
        let (_a, _k, _p, zip) = made();
        let locked = plenty_crypto::locked::lock("kettle reef", &zip, 10_000).unwrap();
        assert!(is_locked(&locked));
        assert!(!is_locked(&zip));
        let (_b, mut k2, p2) = empty();
        assert_eq!(
            restore(&mut k2, &p2, &locked, None),
            Err(Problem::NeedsPassword)
        );
        assert_eq!(
            restore(&mut k2, &p2, &locked, Some("wrong")),
            Err(Problem::WrongPassword)
        );
        assert!(crate::act::places(&k2).is_empty(), "nothing came in yet");
        assert_eq!(unlock(&locked, "wrong"), Err(Problem::WrongPassword));
        assert_eq!(unlock(&locked, "kettle reef").unwrap(), zip);
        let got = restore(&mut k2, &p2, &locked, Some("kettle reef")).unwrap();
        assert_eq!(got.added, 2);
        assert!(!Problem::WrongPassword.words().is_empty());
    }

    #[test]
    fn other_files_are_turned_away() {
        let (_b, mut k2, p2) = empty();
        assert_eq!(
            restore(&mut k2, &p2, b"not a zip", None),
            Err(Problem::NotABackup)
        );
        // another app's Export everything file
        let other = serde_json::to_vec(&json!({"collection": "notes", "records": []})).unwrap();
        let parts = vec![Part::new("data:notes", &["data"], move || {
            Ok(ZipEntry::bytes("data/notes.json", other))
        })];
        let info = Info {
            app: "org.plentysoftware.notes".into(),
            app_name: "Plenty Notes".into(),
            version: None,
            made: p2.now(),
        };
        let mut out = Cursor::new(Vec::new());
        everything::write(&mut out, parts, &info).unwrap();
        assert_eq!(
            restore(&mut k2, &p2, &out.into_inner(), None),
            Err(Problem::NotABackup)
        );
        assert_eq!(
            Problem::NotABackup.words(),
            "That file isn't a Find backup."
        );
    }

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
