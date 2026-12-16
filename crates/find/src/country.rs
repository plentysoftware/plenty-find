//! The country a position is in, worked out on the phone (handover §8.7, outline §10 Q2): the `country-boundaries`
//! crate (Apache-2.0, Tobias Zwick's port of StreetComplete's library) with its 360 × 180 raster of OpenStreetMap's
//! borders (ODbL, © OpenStreetMap contributors, credited in About). The data is 0.98 MB, under the 2 MB the outline
//! allowed, so nothing about where anyone is goes to the server to name a country.
//!
//! Checked once per Still → moving change, never more than every 10 minutes ([`Checker`]); when the server lacks the
//! country, Find offers it at most once a day per country ([`Checker::offer`]).
//!
//! ```
//! use find::country::code_at;
//! assert_eq!(code_at(-35.22, 149.2).as_deref(), Some("AU"));
//! assert_eq!(code_at(-6.2, 106.8).as_deref(), Some("ID"));
//! assert_eq!(code_at(-30.0, -140.0), None, "the open sea");
//! ```

use std::collections::BTreeMap;
use std::sync::OnceLock;

use country_boundaries::{CountryBoundaries, LatLon, BOUNDARIES_ODBL_360X180};
use serde::{Deserialize, Serialize};

/// The least time between two checks.
pub const CHECK_EVERY_MS: i64 = 10 * 60_000;
/// The least time between two offers of the same country.
pub const OFFER_EVERY_MS: i64 = 24 * 60 * 60_000;

fn boundaries() -> Option<&'static CountryBoundaries> {
    static B: OnceLock<Option<CountryBoundaries>> = OnceLock::new();
    B.get_or_init(|| CountryBoundaries::from_reader(BOUNDARIES_ODBL_360X180).ok())
        .as_ref()
}

/// The country (ISO 3166-1 alpha-2, "AU") at a position, or `None` at sea or for a position that isn't one.
pub fn code_at(lat: f64, lon: f64) -> Option<String> {
    let at = LatLon::new(lat, lon).ok()?;
    boundaries()?
        .ids(at)
        .into_iter()
        .find(|id| id.len() == 2 && id.chars().all(|c| c.is_ascii_uppercase()))
        .map(str::to_string)
}

/// When to look again and what was offered.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checker {
    /// When the country was last worked out.
    pub checked: i64,
    /// The country last worked out.
    pub code: Option<String>,
    /// When each country was last offered.
    pub offered: BTreeMap<String, i64>,
}

impl Checker {
    /// Works the country out when it's time (a Still → moving change, or never yet), and gives it when it changed.
    pub fn moved(&mut self, now: i64, lat: f64, lon: f64, started_moving: bool) -> Option<String> {
        let due = self.checked == 0 || (started_moving && now - self.checked >= CHECK_EVERY_MS);
        if !due {
            return None;
        }
        self.checked = now;
        let code = code_at(lat, lon)?;
        if self.code.as_deref() == Some(code.as_str()) {
            return None;
        }
        self.code = Some(code.clone());
        Some(code)
    }

    /// Whether to offer this country now (the server doesn't have it); remembers the offer.
    pub fn offer(&mut self, now: i64, code: &str) -> bool {
        if self
            .offered
            .get(code)
            .is_some_and(|t| now - t < OFFER_EVERY_MS)
        {
            return false;
        }
        self.offered.insert(code.to_string(), now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countries_at_borders_and_islands() {
        assert_eq!(code_at(-33.87, 151.21).as_deref(), Some("AU"), "Sydney");
        assert_eq!(code_at(-36.85, 174.76).as_deref(), Some("NZ"), "Auckland");
        assert_eq!(code_at(-8.65, 115.22).as_deref(), Some("ID"), "Bali");
        assert_eq!(
            code_at(47.6973, 8.691).as_deref(),
            Some("DE"),
            "Büsingen, inside Switzerland"
        );
        assert_eq!(
            code_at(33.0, -97.0).as_deref(),
            Some("US"),
            "Texas gives the country, not US-TX"
        );
        assert_eq!(code_at(91.0, 0.0), None);
        assert_eq!(code_at(f64::NAN, 0.0), None);
    }

    #[test]
    fn checking_and_offering() {
        let mut c = Checker::default();
        assert_eq!(
            c.moved(1_000, -35.22, 149.2, false).as_deref(),
            Some("AU"),
            "the first time"
        );
        assert_eq!(
            c.moved(2_000, -8.65, 115.22, true),
            None,
            "not within 10 minutes"
        );
        assert_eq!(
            c.moved(1_000 + CHECK_EVERY_MS, -8.65, 115.22, false),
            None,
            "only on starting to move"
        );
        assert_eq!(
            c.moved(1_000 + CHECK_EVERY_MS, -8.65, 115.22, true)
                .as_deref(),
            Some("ID")
        );
        assert_eq!(
            c.moved(1_000 + 2 * CHECK_EVERY_MS, -8.6, 115.3, true),
            None,
            "the same country"
        );
        assert!(c.offer(5, "ID"));
        assert!(!c.offer(5 + OFFER_EVERY_MS - 1, "ID"), "once a day");
        assert!(c.offer(5 + OFFER_EVERY_MS, "ID"));
    }
}
