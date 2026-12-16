//! Plenty Find's app logic: everything the screens and the background need, without screens or a phone, tested on
//! a computer through the [`phone::Phone`] trait.
//!
//! - [`keep`]: the store (the `find` collection), settings, this phone's own state.
//! - [`act`]: the changes people make (places, groups, pause, area, check-ins, visibility, history).
//! - [`share`]: the sharing round: the shell's fixes through the engine into `location`, `history` and `drive`.
//! - [`data`]: backups (Plenty Core's Export everything zip, a backup a day, the newest 7 kept).
//! - [`devices`]: sync with another device (Other ways to sync), through Plenty Core's runner.
//! - [`rekey`]: records made before joining Plenty Connect take the person's and this phone's ids when it joins.
//! - [`views`]: what each screen shows (the panel, People, Places, a person, a day, drives).
//! - [`pages`]: Find's own Settings pages (§7) as data.
//! - [`words`]: Find's words.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
pub mod keep;
pub mod more;
pub mod pages;
pub mod phone;
pub mod rekey;
pub mod share;
pub mod sync;
pub mod views;
pub mod words;

/// Coral, the bars.
pub const BAR: u32 = 0xC2452D;
/// Sky, things you press.
pub const ACCENT: u32 = 0x5CC8FF;
/// The app's key.
pub const APP: &str = find::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = find::APP_ID;
/// The version.
pub const VERSION: &str = "0.1.0";

/// A word: Find's own, else Plenty Core's.
pub fn w(key: &str) -> String {
    words::get(key)
        .map(str::to_string)
        .unwrap_or_else(|| plenty_ui::words::word(key).to_string())
}

/// A word with `%1$s`, `%2$s`… filled in.
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
