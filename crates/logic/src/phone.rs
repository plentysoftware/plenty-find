//! What Find's logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests a fake
//! answers. Everything has a harmless default, so a fake only answers what a test needs.

use std::path::PathBuf;

/// A notification to show.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// Its number (the same number replaces it).
    pub id: i32,
    /// Its channel (`find::words::Channel`).
    pub channel: String,
    /// Title.
    pub title: String,
    /// Text.
    pub text: String,
    /// Where a tap opens the app.
    pub open: String,
}

/// The phone.
pub trait Phone {
    /// Now, ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone ("Australia/Brisbane").
    fn zone(&self) -> String;
    /// A random number (Show only my area's centre).
    fn seed(&self) -> u64;
    /// The app's own folder.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Runs a background job soon.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a job every so many minutes (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// The widgets should redraw.
    fn widgets_changed(&self) {}
    /// A line in the app's log (ids and counts only).
    fn log(&self, _line: &str) {}
}

/// The phone's zone.
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// Background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// A backup a day.
    pub const BACKUP: &str = "backup";
    /// The nightly clean-up of old history.
    pub const TIDY: &str = "tidy";
}
