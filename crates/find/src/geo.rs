//! Small geometry on the Earth (our own, instead of `geo`): distances, a point in a place's circle, the
//! Douglas–Peucker simplifier for drives (handover §8.5), and moving a point by metres (Show only my area).
//!
//! ```
//! use find::geo::{metres, Point};
//! let home = Point::new(-35.2290, 149.2169);
//! let work = Point::new(-35.2390, 149.2169);
//! assert!((metres(home, work) - 1112.0).abs() < 2.0);
//! ```

use serde::{Deserialize, Serialize};

/// The Earth's mean radius in metres.
pub const EARTH_M: f64 = 6_371_008.8;

/// A position in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    /// Latitude, degrees north.
    pub lat: f64,
    /// Longitude, degrees east.
    pub lon: f64,
}

impl Point {
    /// A point.
    pub fn new(lat: f64, lon: f64) -> Point {
        Point { lat, lon }
    }

    /// Whether it's a real place on Earth (not NaN, in range).
    pub fn is_valid(self) -> bool {
        self.lat.is_finite()
            && self.lon.is_finite()
            && self.lat.abs() <= 90.0
            && self.lon.abs() <= 180.0
    }
}

/// Distance in metres along the Earth's surface (haversine).
pub fn metres(a: Point, b: Point) -> f64 {
    let (la1, la2) = (a.lat.to_radians(), b.lat.to_radians());
    let dla = la2 - la1;
    let dlo = (b.lon - a.lon).to_radians();
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    2.0 * EARTH_M * h.sqrt().min(1.0).asin()
}

/// Whether `p` is inside the circle around `centre` with `radius_m`.
pub fn inside(p: Point, centre: Point, radius_m: f64) -> bool {
    metres(p, centre) <= radius_m
}

/// The point `north_m` metres north and `east_m` metres east of `p` (fine for the few kilometres Find moves).
pub fn offset(p: Point, north_m: f64, east_m: f64) -> Point {
    let dlat = (north_m / EARTH_M).to_degrees();
    let cos = p.lat.to_radians().cos().max(1e-6);
    let dlon = (east_m / (EARTH_M * cos)).to_degrees();
    Point::new(p.lat + dlat, p.lon + dlon)
}

/// Local flat x/y in metres around `origin` (for the simplifier and the smoother).
pub fn to_xy(origin: Point, p: Point) -> (f64, f64) {
    let y = (p.lat - origin.lat).to_radians() * EARTH_M;
    let x = (p.lon - origin.lon).to_radians() * EARTH_M * origin.lat.to_radians().cos();
    (x, y)
}

/// Back from local x/y in metres to degrees.
pub fn from_xy(origin: Point, x: f64, y: f64) -> Point {
    offset(origin, y, x)
}

fn seg_dist(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

/// Douglas–Peucker: which of `points` to keep so the line stays within `tolerance_m` (the first and last always).
pub fn simplify(points: &[Point], tolerance_m: f64) -> Vec<usize> {
    let n = points.len();
    if n <= 2 {
        return (0..n).collect();
    }
    let origin = points.first().copied().unwrap_or(Point::new(0.0, 0.0));
    let xy: Vec<(f64, f64)> = points.iter().map(|p| to_xy(origin, *p)).collect();
    let mut keep = vec![false; n];
    if let Some(k) = keep.first_mut() {
        *k = true;
    }
    if let Some(k) = keep.last_mut() {
        *k = true;
    }
    let mut stack = vec![(0usize, n - 1)];
    while let Some((s, e)) = stack.pop() {
        if e <= s + 1 {
            continue;
        }
        let (Some(&a), Some(&b)) = (xy.get(s), xy.get(e)) else {
            continue;
        };
        let mut best = (0.0, 0usize);
        for (i, p) in xy.iter().enumerate().take(e).skip(s + 1) {
            let d = seg_dist(*p, a, b);
            if d > best.0 {
                best = (d, i);
            }
        }
        if best.0 > tolerance_m {
            if let Some(k) = keep.get_mut(best.1) {
                *k = true;
            }
            stack.push((s, best.1));
            stack.push((best.1, e));
        }
    }
    keep.iter()
        .enumerate()
        .filter(|(_, k)| **k)
        .map(|(i, _)| i)
        .collect()
}

/// Which way `to` is from `from`, as words ("north", "south-east"), for the map's spoken summary.
pub fn direction(from: Point, to: Point) -> &'static str {
    let (x, y) = to_xy(from, to);
    let deg = x.atan2(y).to_degrees().rem_euclid(360.0);
    const NAMES: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let i = (((deg + 22.5) / 45.0) as usize) % 8;
    NAMES.get(i).copied().unwrap_or("north")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_and_circles() {
        let a = Point::new(-35.22, 149.2);
        assert_eq!(metres(a, a), 0.0);
        let b = offset(a, 150.0, 0.0);
        assert!((metres(a, b) - 150.0).abs() < 0.5);
        let c = offset(a, 0.0, 300.0);
        assert!((metres(a, c) - 300.0).abs() < 0.5);
        assert!(inside(b, a, 150.5));
        assert!(!inside(c, a, 150.0));
        assert!(!Point::new(f64::NAN, 0.0).is_valid());
        assert!(!Point::new(91.0, 0.0).is_valid());
    }

    #[test]
    fn simplify_keeps_corners_and_drops_the_straight() {
        let o = Point::new(-35.22, 149.2);
        let mut pts: Vec<Point> = (0..=10)
            .map(|i| offset(o, 0.0, f64::from(i) * 100.0))
            .collect();
        pts.push(offset(o, 500.0, 1000.0));
        let kept = simplify(&pts, 10.0);
        assert_eq!(kept, vec![0, 10, 11]);
        // a 5 m wobble is dropped, a 20 m one kept
        let wobble = vec![o, offset(o, 5.0, 500.0), offset(o, 0.0, 1000.0)];
        assert_eq!(simplify(&wobble, 10.0), vec![0, 2]);
        let bump = vec![o, offset(o, 20.0, 500.0), offset(o, 0.0, 1000.0)];
        assert_eq!(simplify(&bump, 10.0), vec![0, 1, 2]);
        assert_eq!(simplify(&[o], 10.0), vec![0]);
    }

    #[test]
    fn directions() {
        let o = Point::new(-35.22, 149.2);
        assert_eq!(direction(o, offset(o, 2000.0, 0.0)), "north");
        assert_eq!(direction(o, offset(o, -2000.0, 2000.0)), "south-east");
        assert_eq!(direction(o, offset(o, 0.0, -2000.0)), "west");
    }
}
