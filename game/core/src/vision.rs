//! Fog of war: what the squad can see.
//!
//! Rule: a living squad unit sees a map hex when the hex distance is at most `VISION_RANGE` and
//! no hex strictly between the two on the straight hex line (`hex_line`) is rock or ridge
//! (`Terrain::blocks_sight`). The unit's own hex and the target hex never block, so a unit always
//! sees its neighbours, and it sees a rock or ridge itself, just not what lies behind it. Units
//! never block sight. The squad sees the union of what its living units see.
//!
//! Every map hex is `unseen` (never seen), `remembered` (seen before, not in sight now) or
//! `visible`. The squad remembers the terrain of a remembered hex, but not the units on it.

use crate::hex::Hex;
use crate::map::HexMap;
use serde::Serialize;
use std::collections::BTreeSet;

/// How far a squad unit sees, in hexes.
pub const VISION_RANGE: i32 = 5;

/// How far a squad unit senses hidden enemies (signs), in hexes. Enemies start 8-10 hexes from
/// (0, 0), so the squad must scout before the first sign appears.
pub const SENSE_RANGE: i32 = 6;

/// The six sectors of `direction`, counter-clockwise from east, as on the text map.
pub const DIRECTION_NAMES: [&str; 6] = ["E", "NE", "NW", "W", "SW", "SE"];

/// The compass sector of `to` seen from `from`, as on the text map (x = 2q + r, y = √3·r, so
/// north is up): one of six 60° sectors centred on the six neighbour directions, `E` (1, 0),
/// `NE` (1, -1), `NW` (0, -1), `W` (-1, 0), `SW` (-1, 1), `SE` (0, 1). The sector is the order of
/// the cube coordinates of `to - from` (`E` is q > r > s); a hex on a boundary between two
/// sectors belongs to the next sector counter-clockwise. Integer only, so it is deterministic.
/// `None` when `from == to`.
pub fn direction(from: Hex, to: Hex) -> Option<&'static str> {
    let (q, r) = (to.q - from.q, to.r - from.r);
    let s = -q - r;
    let i = if q >= r && r > s {
        0
    } else if q > s && s >= r {
        1
    } else if s >= q && q > r {
        2
    } else if s > r && r >= q {
        3
    } else if r >= s && s > q {
        4
    } else if r > q && q >= s {
        5
    } else {
        return None;
    };
    Some(DIRECTION_NAMES[i])
}

/// The distance band of a sign: `1-3` or `4-6` (bands of 3 hexes). `None` for 0 or beyond
/// `SENSE_RANGE`.
pub fn distance_band(d: i32) -> Option<&'static str> {
    match d {
        1..=3 => Some("1-3"),
        4..=SENSE_RANGE => Some("4-6"),
        _ => None,
    }
}

/// The distance bands of a far sign (beyond `SENSE_RANGE`): 3 hexes each, the last one open.
pub const FAR_BANDS: [&str; 3] = ["7-9", "10-12", "13+"];

/// The distance band of a far sign: `7-9`, `10-12` or `13+` (`FAR_BANDS`). `None` within
/// `SENSE_RANGE` (a normal sign covers those distances).
pub fn far_band(d: i32) -> Option<&'static str> {
    match d {
        _ if d <= SENSE_RANGE => None,
        _ if d <= SENSE_RANGE + 3 => Some(FAR_BANDS[0]),
        _ if d <= SENSE_RANGE + 6 => Some(FAR_BANDS[1]),
        _ => Some(FAR_BANDS[2]),
    }
}

/// The fog state of one hex, as the squad knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sight {
    /// Never seen.
    Unseen,
    /// Seen before, not in sight now.
    Remembered,
    /// In sight of a living squad unit now.
    Visible,
}

impl Sight {
    pub fn name(self) -> &'static str {
        match self {
            Sight::Unseen => "unseen",
            Sight::Remembered => "remembered",
            Sight::Visible => "visible",
        }
    }
}

/// Rounds fractional cube coordinates to the nearest hex: round each coordinate, then fix the one
/// with the largest rounding error so that q + r + s = 0.
fn cube_round(q: f64, r: f64, s: f64) -> Hex {
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }
    Hex::new(rq as i32, rr as i32)
}

/// The straight hex line from `a` to `b`, both included: `distance + 1` hexes, each one step from
/// the last. Hex `i` is the hex nearest to the point `i / distance` of the way between the two
/// hex centres (cube interpolation and rounding). Both ends are nudged by the same tiny fixed
/// offset, so a line along the edge between two hexes always picks the same side: the result is
/// deterministic.
pub fn hex_line(a: Hex, b: Hex) -> Vec<Hex> {
    let n = a.distance(b);
    if n == 0 {
        return vec![a];
    }
    const NUDGE: (f64, f64, f64) = (1e-6, 2e-6, -3e-6);
    let cube = |h: Hex| (h.q as f64 + NUDGE.0, h.r as f64 + NUDGE.1, h.s() as f64 + NUDGE.2);
    let (aq, ar, as_) = cube(a);
    let (bq, br, bs) = cube(b);
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            cube_round(aq + (bq - aq) * t, ar + (br - ar) * t, as_ + (bs - as_) * t)
        })
        .collect()
}

/// True when a viewer on `from` sees `to`: `to` is a map hex within `VISION_RANGE`, and no hex
/// strictly between them on `hex_line(from, to)` is rock or ridge.
pub fn line_of_sight(map: &HexMap, from: Hex, to: Hex) -> bool {
    if map.get(to).is_none() || from.distance(to) > VISION_RANGE {
        return false;
    }
    let line = hex_line(from, to);
    let between = line.get(1..line.len().saturating_sub(1)).unwrap_or_default();
    between.iter().all(|h| !map.get(*h).is_some_and(|t| t.blocks_sight()))
}

/// Every map hex that a viewer on `from` sees.
pub fn visible_from(map: &HexMap, from: Hex) -> BTreeSet<Hex> {
    let mut out = BTreeSet::new();
    for dq in -VISION_RANGE..=VISION_RANGE {
        for dr in (-VISION_RANGE).max(-dq - VISION_RANGE)..=VISION_RANGE.min(-dq + VISION_RANGE) {
            let h = Hex::new(from.q + dq, from.r + dr);
            if line_of_sight(map, from, h) {
                out.insert(h);
            }
        }
    }
    out
}

/// What the squad sees now and what it has seen before.
#[derive(Clone, Debug, Default)]
pub struct Fog {
    visible: BTreeSet<Hex>,
    seen: BTreeSet<Hex>,
}

impl Fog {
    /// Sets the visible hexes to the union of what viewers on `viewers` see, and remembers them.
    pub fn update(&mut self, map: &HexMap, viewers: impl IntoIterator<Item = Hex>) {
        self.visible = viewers.into_iter().flat_map(|v| visible_from(map, v)).collect();
        self.seen.extend(self.visible.iter().copied());
    }

    /// Tests only: makes `h` unseen again (until the next `update` sees it).
    #[cfg(test)]
    pub(crate) fn test_forget(&mut self, h: Hex) {
        self.visible.remove(&h);
        self.seen.remove(&h);
    }

    pub fn is_visible(&self, h: Hex) -> bool {
        self.visible.contains(&h)
    }

    pub fn sight(&self, h: Hex) -> Sight {
        if self.visible.contains(&h) {
            Sight::Visible
        } else if self.seen.contains(&h) {
            Sight::Remembered
        } else {
            Sight::Unseen
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;
    use crate::rng::Rng;

    fn open_map(radius: i32) -> HexMap {
        let mut map = HexMap::generate(radius, &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        map
    }

    const O: Hex = Hex::new(0, 0);

    #[test]
    fn hex_lines_are_connected_and_deterministic() {
        for b in [Hex::new(3, 0), Hex::new(2, 1), Hex::new(-4, 2), Hex::new(1, -5), Hex::new(0, 0)] {
            let line = hex_line(O, b);
            assert_eq!(line.len() as i32, O.distance(b) + 1, "{b}");
            assert_eq!((line[0], *line.last().unwrap()), (O, b));
            for w in line.windows(2) {
                assert_eq!(w[0].distance(w[1]), 1, "{b}: {line:?}");
            }
            assert_eq!(line, hex_line(O, b));
        }
        // A straight row is exactly the hexes of that row.
        assert_eq!(hex_line(O, Hex::new(3, 0)), [O, Hex::new(1, 0), Hex::new(2, 0), Hex::new(3, 0)]);
        // A line along a hex edge picks one fixed side: (0, 0) -> (1, 1) passes (1, 0) or (0, 1).
        let edge = hex_line(O, Hex::new(1, 1));
        assert!(edge[1] == Hex::new(1, 0) || edge[1] == Hex::new(0, 1), "{edge:?}");
    }

    #[test]
    fn sees_in_the_open_within_range() {
        let map = open_map(8);
        assert!(line_of_sight(&map, O, Hex::new(3, 0)));
        assert!(line_of_sight(&map, O, Hex::new(VISION_RANGE, 0)));
        assert!(line_of_sight(&map, O, O));
        // Out of range.
        assert!(!line_of_sight(&map, O, Hex::new(VISION_RANGE + 1, 0)));
        // Off the map.
        assert!(!line_of_sight(&map, O, Hex::new(9, 0)));
        // In the open a viewer sees every hex within range: 3R(R + 1) + 1 = 91.
        assert_eq!(visible_from(&map, O).len(), HexMap::hex_count(VISION_RANGE));
    }

    #[test]
    fn rock_and_ridge_block_the_line() {
        for blocker in [Terrain::Rock, Terrain::Ridge] {
            let mut map = open_map(8);
            map.set(Hex::new(1, 0), blocker);
            // The hex behind is hidden; the blocker itself is seen.
            assert!(!line_of_sight(&map, O, Hex::new(3, 0)), "{blocker:?}");
            assert!(!line_of_sight(&map, O, Hex::new(2, 0)), "{blocker:?}");
            assert!(line_of_sight(&map, O, Hex::new(1, 0)), "{blocker:?}");
            // Other directions are free.
            assert!(line_of_sight(&map, O, Hex::new(-3, 0)), "{blocker:?}");
            // The viewer's own hex never blocks: from the blocker, the hex behind is seen.
            assert!(line_of_sight(&map, Hex::new(1, 0), Hex::new(3, 0)), "{blocker:?}");
        }
        // Scrub does not block.
        let mut map = open_map(8);
        map.set(Hex::new(1, 0), Terrain::Scrub);
        assert!(line_of_sight(&map, O, Hex::new(3, 0)));
    }

    #[test]
    fn directions_follow_the_text_map() {
        // The six neighbours are the sector centres.
        let names: Vec<_> = crate::hex::DIRECTIONS.iter().map(|d| direction(O, *d).unwrap()).collect();
        assert_eq!(names, DIRECTION_NAMES);
        assert_eq!(direction(O, O), None);
        // Far hexes: east along the row, straight up the text map (a boundary, NW), and others.
        assert_eq!(direction(O, Hex::new(7, 0)), Some("E"));
        assert_eq!(direction(O, Hex::new(1, -2)), Some("NW"));
        assert_eq!(direction(O, Hex::new(-1, 2)), Some("SE"));
        assert_eq!(direction(O, Hex::new(2, -1)), Some("NE"));
        assert_eq!(direction(O, Hex::new(1, 1)), Some("E"));
        assert_eq!(direction(O, Hex::new(-2, 1)), Some("SW"));
        assert_eq!(direction(O, Hex::new(-1, -1)), Some("W"));
        // Each hex gets the sector whose centre angle is nearest (boundaries counter-clockwise).
        for q in -9..=9 {
            for r in -9..=9 {
                let h = Hex::new(q, r);
                let Some(name) = direction(O, h) else { continue };
                let (x, y) = (2.0 * q as f64 + r as f64, -(3f64.sqrt()) * r as f64);
                let deg = y.atan2(x).to_degrees().rem_euclid(360.0);
                let i = DIRECTION_NAMES.iter().position(|n| *n == name).unwrap() as f64;
                let off = (deg - 60.0 * i + 540.0).rem_euclid(360.0) - 180.0;
                assert!((-30.0 - 1e-9..=30.0 + 1e-9).contains(&off), "{h}: {name} at {deg}");
            }
        }
        // Bands.
        assert_eq!(SENSE_RANGE, 6);
        let bands: Vec<_> = (0..=10).map(distance_band).collect();
        assert_eq!(bands[0], None);
        assert_eq!(bands[1..4], [Some("1-3"); 3]);
        assert_eq!(bands[4..7], [Some("4-6"); 3]);
        assert_eq!(bands[7..], [None; 4]);
    }

    #[test]
    fn far_band_edges() {
        assert_eq!(far_band(6), None);
        assert_eq!(far_band(0), None);
        assert_eq!((far_band(7), far_band(9)), (Some("7-9"), Some("7-9")));
        assert_eq!((far_band(10), far_band(12)), (Some("10-12"), Some("10-12")));
        assert_eq!((far_band(13), far_band(24)), (Some("13+"), Some("13+")));
        // A far band never overlaps a normal band.
        for d in 0..=30 {
            assert!(!(distance_band(d).is_some() && far_band(d).is_some()), "{d}");
        }
    }

    #[test]
    fn fog_remembers_seen_hexes() {
        let map = open_map(12);
        let mut fog = Fog::default();
        let far = Hex::new(8, 0);
        assert_eq!(fog.sight(far), Sight::Unseen);
        fog.update(&map, [Hex::new(4, 0)]);
        assert_eq!(fog.sight(far), Sight::Visible);
        assert_eq!(fog.sight(Hex::new(10, 0)), Sight::Unseen);
        // The viewer walks away: the hex is remembered.
        fog.update(&map, [Hex::new(-4, 0)]);
        assert_eq!(fog.sight(far), Sight::Remembered);
        assert!(!fog.is_visible(far));
        // Two viewers: the union.
        fog.update(&map, [Hex::new(-4, 0), Hex::new(4, 0)]);
        assert!(fog.is_visible(far) && fog.is_visible(Hex::new(-8, 0)));
        // No viewers: nothing is visible, everything seen is remembered.
        fog.update(&map, []);
        assert_eq!(fog.sight(far), Sight::Remembered);
        assert_eq!(Sight::Remembered.name(), "remembered");
        assert_eq!(serde_json::to_value(Sight::Unseen).unwrap(), serde_json::json!("unseen"));
    }
}
