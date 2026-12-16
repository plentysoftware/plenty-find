//! Show only my area (handover §5.2, §8.3): family sees a circle instead of the exact spot. The circle's centre is a
//! random point within the radius of the person, fixed for the session, so the middle never gives them away. Crash
//! and help still carry the real position. It ends by itself.
//!
//! ```
//! use find::area::{Area, centre};
//! use find::geo::{metres, Point};
//! let me = Point::new(-19.25, 146.8);
//! let c = centre(me, 2000.0, 42);
//! assert!(metres(me, c) <= 2000.0);
//! let a = Area { radius_m: 2000.0, centre: c, until: 10_000 };
//! assert!(a.on(9_999) && !a.on(10_000));
//! ```

use crate::geo::{offset, Point};
use serde::{Deserialize, Serialize};

/// How big (km), Show only my area's chips.
pub const SIZES_KM: [u32; 4] = [1, 2, 5, 10];
/// The default size.
pub const DEFAULT_KM: u32 = 2;
/// For how long (hours); "Until" is a time.
pub const HOURS: [u32; 3] = [1, 3, 6];
/// The default.
pub const DEFAULT_HOURS: u32 = 3;

/// The `area` record.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Area {
    /// The circle's size.
    pub radius_m: f64,
    /// Its centre (offset at random, never the person's spot).
    pub centre: Point,
    /// When it ends (ms).
    pub until: i64,
}

impl Area {
    /// Whether it's still on at `now`.
    pub fn on(&self, now: i64) -> bool {
        now < self.until
    }
}

fn splitmix(mut x: u64) -> (u64, u64) {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x, z ^ (z >> 31))
}

/// The circle's centre: a point spread evenly within `radius_m` of `me`, from a random `seed` (the app takes it
/// from the phone's random source once per session).
pub fn centre(me: Point, radius_m: f64, seed: u64) -> Point {
    let (s, a) = splitmix(seed);
    let (_, b) = splitmix(s);
    let u = (a >> 11) as f64 / (1u64 << 53) as f64;
    let v = (b >> 11) as f64 / (1u64 << 53) as f64;
    let r = radius_m * u.sqrt();
    let th = v * std::f64::consts::TAU;
    offset(me, r * th.cos(), r * th.sin())
}

/// The panel's line: "Ends at 9:12 pm. Family sees "Showing an area" on your pin."
pub fn ends_line(time: &str) -> String {
    format!("Ends at {time}. Family sees \u{201c}Showing an area\u{201d} on your pin.")
}

/// Settings' line for the row.
pub fn row_line(km: u32, hours: u32) -> String {
    format!("A {km} km circle instead of the exact spot, for up to {hours} hours")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::metres;

    #[test]
    fn centres_stay_inside_and_spread() {
        let me = Point::new(-19.25, 146.8);
        let mut far = 0;
        for seed in 0..2000u64 {
            let c = centre(me, 1000.0, seed);
            let d = metres(me, c);
            assert!(d <= 1000.5, "{d}");
            if d > 500.0 {
                far += 1;
            }
        }
        // evenly over the disc: about 3/4 are past half the radius
        assert!((1300..1700).contains(&far), "{far}");
        assert_ne!(centre(me, 1000.0, 1), centre(me, 1000.0, 2));
        assert_eq!(
            centre(me, 1000.0, 7),
            centre(me, 1000.0, 7),
            "fixed for the session"
        );
    }

    #[test]
    fn words() {
        assert_eq!(
            ends_line("9:12 pm"),
            "Ends at 9:12 pm. Family sees \u{201c}Showing an area\u{201d} on your pin."
        );
        assert_eq!(
            row_line(2, 6),
            "A 2 km circle instead of the exact spot, for up to 6 hours"
        );
    }
}
