//! Find's settings (handover §7): every key under `find.`, its default, and whether it stays on this phone (**P**,
//! never synced). Everything else travels in Plenty Core's settings copy (`find-<personId>` in `settings`), so a new
//! phone picks straight up. The "Stays on this phone" words on the Plenty Connect page are checked against the P list.
//!
//! ```
//! use find::settings::{default_of, phone_only};
//! assert_eq!(default_of("history.keep_days"), Some(serde_json::json!(30)));
//! assert!(phone_only("maps.copies"));
//! assert!(!phone_only("sharing.on"));
//! ```

use serde_json::{json, Map, Value};

/// One setting.
pub struct Key {
    /// The key (without `find.`).
    pub key: &'static str,
    /// Its default.
    pub default: fn() -> Value,
    /// Stays on this phone.
    pub phone: bool,
}

macro_rules! keys {
    ($($k:literal => $d:tt, $p:expr;)*) => {
        /// Every setting, in Settings order.
        pub const KEYS: &[Key] = &[$(Key { key: $k, default: || json!($d), phone: $p }),*];
    };
}

keys! {
    "sharing.on" => true, false;
    "sharing.pause_until" => 0, false;
    "sharing.battery" => true, false;
    "rate.driving" => 15, false;
    "rate.walking" => 60, false;
    "battery.slow_below" => 15, true;
    "looked.on" => true, false;
    "visibility.new_people" => true, false;
    "drives.on" => true, false;
    "drives.show_speed" => true, false;
    "drives.keep" => 0, false;
    "crash.on" => true, false;
    "crash.wait" => 60, false;
    "crash.tell" => "everyone", false;
    "crash.offer_000" => true, false;
    "reports.fast" => 110, false;
    "reports.harsh" => true, false;
    "reports.phone" => true, false;
    "reports.weekly" => true, false;
    "history.on" => true, false;
    "history.keep_days" => 30, false;
    "alerts.places" => true, false;
    "alerts.dwell" => 2, false;
    "alerts.quiet" => "22:00-06:00", true;
    "alerts.low_battery" => 15, false;
    "alerts.stopped" => true, false;
    "alerts.quiet_after" => 2, false;
    "places.suggest" => true, false;
    "maps.copies" => [], true;
    "maps.wifi_only" => true, true;
    "maps.ask_data" => true, true;
    "maps.style" => "theme", false;
    "maps.fallback" => true, false;
    "checkin.messages" => ["I'm here", "On my way home", "Running late", "Pick me up"], false;
    "checkin.requests" => true, false;
    "help.on" => true, false;
    "help.hold" => 3, false;
    "help.tell" => "everyone", false;
    "help.live" => 60, false;
    "help.power" => false, true;
    "help.notes" => "", false;
    "notify.health" => true, false;
    "notify.places" => true, false;
    "notify.checkins" => true, false;
    "notify.battery" => true, false;
    "notify.quiet" => true, false;
    "notify.maps" => true, false;
    "notify.drives" => true, false;
    "notify.looked" => false, false;
    "notify.lock_screen" => "everything", false;
}

/// A key's default.
pub fn default_of(key: &str) -> Option<Value> {
    KEYS.iter().find(|k| k.key == key).map(|k| (k.default)())
}

/// Whether a key stays on this phone.
pub fn phone_only(key: &str) -> bool {
    KEYS.iter().any(|k| k.key == key && k.phone)
}

/// The settings copy to send: every key that isn't phone-only (with the `find.` prefix).
pub fn to_copy(all: &Map<String, Value>) -> Map<String, Value> {
    all.iter()
        .filter(|(k, _)| k.strip_prefix("find.").is_some_and(|k| !phone_only(k)))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// The Plenty Connect page's "Stays on this phone" words (handover §7.9).
pub const STAYS_ON_PHONE: &str =
    "Stays on this phone, never sent: this phone's battery settings, quiet hours, map copies, \
its location permissions and the battery guide's steps.";

/// What each phone-only key is called in those words.
pub fn stays_word(key: &str) -> Option<&'static str> {
    match key {
        "battery.slow_below" => Some("battery settings"),
        "alerts.quiet" => Some("quiet hours"),
        "maps.copies" | "maps.wifi_only" | "maps.ask_data" => Some("map copies"),
        "help.power" => Some("battery settings"),
        _ => None,
    }
}

/// The emergency number for a region (000 in Australia, 111 in New Zealand, 911 in North America, else 112).
pub fn emergency_number(region: &str) -> &'static str {
    match region.to_ascii_uppercase().as_str() {
        "AU" => "000",
        "NZ" => "111",
        "US" | "CA" => "911",
        "GB" | "UK" => "999",
        _ => "112",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_phone_key_is_in_the_words() {
        for k in KEYS.iter().filter(|k| k.phone) {
            let w = stays_word(k.key).unwrap_or_else(|| panic!("{} has no words", k.key));
            assert!(STAYS_ON_PHONE.contains(w), "{} ({w})", k.key);
        }
        let mut seen = std::collections::BTreeSet::new();
        assert!(KEYS.iter().all(|k| seen.insert(k.key)), "no key twice");
    }

    #[test]
    fn the_copy_leaves_phone_keys_out() {
        let mut all = Map::new();
        all.insert("find.sharing.on".into(), json!(false));
        all.insert("find.alerts.quiet".into(), json!("off"));
        all.insert("other.thing".into(), json!(1));
        let c = to_copy(&all);
        assert_eq!(c.len(), 1);
        assert!(c.contains_key("find.sharing.on"));
        assert_eq!(
            default_of("checkin.messages")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            4
        );
        assert_eq!(emergency_number("au"), "000");
        assert_eq!(emergency_number("DE"), "112");
    }
}
