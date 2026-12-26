//! Tracks of the apex (design 3.2): each hex that the apex leaves shows where it went. At the launch there is an old
//! trail from the area of the landing zone to the spawn of the apex. The squad learns a track when it sees the hex, and
//! it keeps the last data that it saw. `Game` lays the tracks and shows only the known ones.

use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use crate::vision;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// The glyph of a known track on plain terrain in the text map.
pub const TRACK_GLYPH: char = ':';
/// How many tracks the TRACKS line shows.
pub const TRACKS_SHOWN: usize = 3;
/// A known track of this age in rounds, or older, is cold: a fresh track after it is news for a `march`
/// (`Tracks::has_fresh_news`).
pub const TRACK_COLD_ROUNDS: u32 = 3;
/// The old trail starts at a distance in this range from (0, 0).
pub const TRAIL_MIN_DISTANCE: i32 = 3;
pub const TRAIL_MAX_DISTANCE: i32 = 4;
/// Mixed into the seed of the trail rng (the text "track" in ASCII).
const TRACK_SEED: u64 = 0x74_7261_636b;

const ORIGIN: Hex = Hex::new(0, 0);

/// One track of the apex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Track {
    pub pos: Hex,
    /// Where the apex went from this hex: `E`, `NE`, `NW`, `W`, `SW` or `SE` (see `vision::direction`).
    pub direction: &'static str,
    /// The round of the step. 0 means before the landing.
    pub round: u32,
    /// The order of the tracks: a newer track has a higher number. Not in the JSON.
    #[serde(skip)]
    pub(crate) order: u32,
}

/// The age of a track of round `round` in the round `now`: `before the landing`, `this round`, `1 round ago` or
/// `N rounds ago`.
pub fn age_text(round: u32, now: u32) -> String {
    match (round, now.saturating_sub(round)) {
        (0, _) => "before the landing".to_string(),
        (_, 0) => "this round".to_string(),
        (_, 1) => "1 round ago".to_string(),
        (_, n) => format!("{n} rounds ago"),
    }
}

/// The random generator of the old trail. It comes from the seed, but it is separate from the other generators, so
/// the trail changes nothing else.
pub fn track_rng(seed: u64) -> Rng {
    Rng::new(seed ^ TRACK_SEED)
}

/// The old trail: a shortest passable path to `spawn`, without `spawn` itself. `rng` selects the start from the
/// passable hexes at a distance from `TRAIL_MIN_DISTANCE` to `TRAIL_MAX_DISTANCE` from (0, 0) that have a path. When
/// some of them are in `visible`, it selects only from these. Empty without such a hex.
pub fn old_trail(map: &HexMap, spawn: Hex, visible: &BTreeSet<Hex>, rng: &mut Rng) -> Vec<Hex> {
    let reached = map.bfs(spawn, |h| map.is_passable(h));
    // BTreeMap keys are in `Hex` order, so the choice is deterministic.
    let mut starts: Vec<Hex> = reached
        .keys()
        .copied()
        .filter(|h| *h != spawn && (TRAIL_MIN_DISTANCE..=TRAIL_MAX_DISTANCE).contains(&h.distance(ORIGIN)))
        .collect();
    if starts.iter().any(|h| visible.contains(h)) {
        starts.retain(|h| visible.contains(h));
    }
    if starts.is_empty() {
        return Vec::new();
    }
    let mut at = starts[rng.below(starts.len() as u32) as usize];
    let mut path = Vec::new();
    // The search started at the spawn, so each hex knows the next hex on the way to it.
    while at != spawn {
        path.push(at);
        at = reached[&at].1;
    }
    path
}

/// All tracks on the map, and what the squad knows about them.
#[derive(Clone, Debug, Default)]
pub struct Tracks {
    real: BTreeMap<Hex, Track>,
    /// The last data that the squad saw. It can be older than `real`.
    known: BTreeMap<Hex, Track>,
    laid: u32,
}

impl Tracks {
    /// The apex goes from `pos` to `to` in this round. The track replaces the old one on `pos`.
    pub fn lay(&mut self, pos: Hex, to: Hex, round: u32) {
        let Some(direction) = vision::direction(pos, to) else { return };
        self.laid += 1;
        self.real.insert(pos, Track { pos, direction, round, order: self.laid });
    }

    /// The squad learns the tracks on the visible hexes. Returns the newest of them when it is newer than all tracks
    /// that the squad knew before.
    pub fn learn(&mut self, visible: impl Fn(Hex) -> bool) -> Option<Track> {
        let newest_before = self.newest_known();
        for (h, track) in self.real.iter().filter(|(h, _)| visible(**h)) {
            self.known.insert(*h, *track);
        }
        self.newer_than(newest_before)
    }

    /// The known tracks, the newest first.
    pub fn known(&self) -> Vec<Track> {
        let mut out: Vec<Track> = self.known.values().copied().collect();
        out.sort_by_key(|t| Reverse(t.order));
        out
    }

    /// The newest known track.
    pub fn newest_known(&self) -> Option<Track> {
        self.known.values().max_by_key(|t| t.order).copied()
    }

    /// The newest known track when it is newer than `before`, the newest known track at an earlier time.
    pub fn newer_than(&self, before: Option<Track>) -> Option<Track> {
        self.newest_known().filter(|t| before.is_none_or(|b| t.order > b.order))
    }

    /// True when the squad learned a track since `before` (see `newer_than`) that is worth a stop of a `march` in the
    /// round `now`: its first track, or a track from after the landing when `before` was from before the landing or
    /// `TRACK_COLD_ROUNDS` or more rounds old. So the old trail stops nobody who knows a track already, and a fresh
    /// trail stops a march one time and not at each hex.
    pub fn has_fresh_news(&self, before: Option<Track>, now: u32) -> bool {
        self.newer_than(before).is_some_and(|new| {
            before.is_none_or(|b| {
                new.round > 0 && (b.round == 0 || now.saturating_sub(b.round) >= TRACK_COLD_ROUNDS)
            })
        })
    }

    /// True when the squad knows a track on `h`.
    pub fn is_known(&self, h: Hex) -> bool {
        self.known.contains_key(&h)
    }

    /// The number of hexes with a known track.
    pub fn found(&self) -> u32 {
        self.known.len() as u32
    }

    /// Tests only: all real tracks in their order, the oldest first, also the ones that the squad does not know.
    #[cfg(test)]
    pub(crate) fn test_all(&self) -> Vec<Track> {
        let mut out: Vec<Track> = self.real.values().copied().collect();
        out.sort_by_key(|t| t.order);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;
    use crate::mission::Planet;

    #[test]
    fn ages() {
        let old = "before the landing";
        let cases = [(0, 0, old), (0, 9, old), (3, 3, "this round"), (3, 4, "1 round ago"), (3, 9, "6 rounds ago")];
        for (round, now, text) in cases {
            assert_eq!(age_text(round, now), text, "{round} {now}");
        }
    }

    #[test]
    fn a_trail_prefers_a_visible_start_and_needs_a_start() {
        let mut map = HexMap::generate(12, Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        let (spawn, seen) = (Hex::new(10, 0), Hex::new(-3, 0));
        let visible = BTreeSet::from([seen, Hex::new(1, 0)]);
        for seed in 1..=10 {
            let trail = old_trail(&map, spawn, &visible, &mut track_rng(seed));
            assert_eq!((trail[0], trail.len()), (seen, 13));
            // Without a visible hex in the ring, each hex of the ring can be the start.
            let start = old_trail(&map, spawn, &BTreeSet::new(), &mut track_rng(seed))[0];
            assert!((3..=4).contains(&start.distance(ORIGIN)), "{start}");
        }
        for (h, _) in map.clone().iter().filter(|(h, _)| (3..=4).contains(&h.distance(ORIGIN))) {
            map.set(h, Terrain::Rock);
        }
        assert!(old_trail(&map, spawn, &visible, &mut track_rng(1)).is_empty());
    }

    #[test]
    fn known_tracks_keep_their_data_until_the_hex_is_visible_again() {
        let (a, b) = (Hex::new(0, 0), Hex::new(1, 0));
        let mut t = Tracks::default();
        t.lay(a, b, 0);
        t.lay(b, Hex::new(1, 1), 1);
        assert_eq!((t.learn(|_| false), t.found()), (None, 0));
        assert_eq!(t.learn(|h| h == b).map(|t| (t.pos, t.direction, t.round)), Some((b, "SE", 1)));
        // The older track is new for the squad, but it is not newer.
        assert_eq!(t.learn(|h| h == a), None);
        assert_eq!(t.known().iter().map(|t| t.pos).collect::<Vec<_>>(), [b, a]);
        t.lay(a, Hex::new(-1, 0), 5);
        assert_eq!((t.learn(|_| false), t.known()[1].direction, t.known()[1].round), (None, "E", 0));
        assert_eq!(t.learn(|_| true).map(|t| (t.pos, t.direction, t.round)), Some((a, "W", 5)));
        assert_eq!((t.found(), t.known()[0].pos), (2, a));
    }

    #[test]
    fn fresh_news_is_a_first_track_or_a_fresh_one_after_an_old_or_cold_one() {
        // The round of the known track, the round of the newer track, the round now, and the result.
        for (known, new, now, news) in [
            (None, 0, 1, true),
            (None, 4, 4, true),
            (Some(0), 0, 1, false),
            (Some(0), 1, 1, true),
            (Some(2), 3, 4, false),
            (Some(2), 3, 5, true),
            (Some(5), 5, 5, false),
        ] {
            let mut t = Tracks::default();
            if let Some(round) = known {
                t.lay(Hex::new(0, 0), Hex::new(1, 0), round);
                t.learn(|_| true);
            }
            let before = t.newest_known();
            assert_eq!(before.map(|b| b.round), known);
            assert!(!t.has_fresh_news(before, now) && t.newer_than(before).is_none(), "nothing new yet");
            t.lay(Hex::new(1, 0), Hex::new(2, 0), new);
            t.learn(|_| true);
            assert_eq!(t.newer_than(before).map(|n| n.round), Some(new));
            assert_eq!(t.has_fresh_news(before, now), news, "{known:?} {new} {now}");
        }
        const { assert!(TRACK_COLD_ROUNDS == 3) };
    }
}
