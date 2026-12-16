//! Plenty Find's engine: everything Find knows and works out, without screens or a phone, so it's all tested on a
//! computer. Times are ms since 1970 (UTC); positions are degrees; distances metres; speeds km/h unless named.
//!
//! - [`geo`]: distances, circles, Douglas–Peucker, moving a point (our own, small).
//! - [`country`]: the country a position is in, offline, and when to offer its map (§8.7).
//! - [`fix`]: fixes from the shell and the filter (accuracy, jumps, the Kalman smoother) (§8.1).
//! - [`track`]: Still, Walking, Driving, Watched, Low battery and Paused, and what the shell listens to (§8.1).
//! - [`send`]: batching and the offline queue (§8.1, §5.6).
//! - [`places`]: arrive, leave, not here by, phone went quiet, low battery, place suggestions (§8.4).
//! - [`drives`]: drives, top speed, fast driving, hard braking, fast starts, phone use, the week (§8.5).
//! - [`crash`]: crash detection (§8.6).
//! - [`visibility`]: who sees what, crash and help always (§7.3, §8.3).
//! - [`area`]: Show only my area (§5.2, §8.3).
//! - [`history`]: day batches, stays, keeping and Delete history (§7.5).
//! - [`live`]: live mode's renewals and the Map's status line (§8.2).
//! - [`health`]: Find isn't working properly, and the offline and no-GPS strips (§5.6).
//! - [`people`]: the panel's words, order and stops (§5.2, §5.3).
//! - [`model`]: the `find` collection's records (§9.3).
//! - [`settings`]: every key, its default, what stays on this phone (§7).
//! - [`export`]: GPX, KML, CSV, OwnTracks and the `.plentyfind` parts (§9.3).
//! - [`words`]: the notification channels and words (§5.7).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod area;
pub mod country;
pub mod crash;
pub mod drives;
pub mod export;
pub mod fix;
pub mod geo;
pub mod health;
pub mod history;
pub mod live;
pub mod model;
pub mod people;
pub mod places;
pub mod send;
pub mod settings;
pub mod track;
pub mod visibility;
pub mod words;

/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.find";
/// The app's key (Plenty Connect, backups, the Keystore).
pub const APP_KEY: &str = "find";
