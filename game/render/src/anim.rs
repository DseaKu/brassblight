//! The playback of the last action: the cues of the core (`Game::cues`) one after the other on a timeline. The timeline
//! is a pure function of the state before the action, the cues and the time, so the tests need no window. It changes
//! nothing in the campaign: the action is done already when its playback starts.

use crate::layout::{Layout, Rect, TILE};
use crate::view::{UnitView, View};
use brassblight_core::{ActionInfo, Card, Cue, CueUnit, Hex};

/// The length of one part, in seconds.
pub const STEP: f32 = 0.12;
pub const ATTACK: f32 = 0.4;
/// A unit that leaves the map fades.
pub const LEAVE: f32 = 0.25;
/// A pilot turns into an enemy.
pub const TURN: f32 = 0.3;
/// A playback is never longer than this: then all parts are faster.
pub const MAX_SECONDS: f32 = 6.0;
/// The part of an attack or a trap before its hit. The HP bar changes and the number appears at the hit.
pub const HIT: f32 = 0.4;
/// How long a number shows after the hit, in parts of the length of its attack.
const NUMBER: f32 = 0.9;
/// How far a unit goes to its target in an attack from the next hex, in parts of the way.
const LUNGE: f32 = 0.4;

/// One cue with its time.
#[derive(Clone, Debug, PartialEq)]
struct Clip {
    cue: Cue,
    start: f32,
    /// 0 for a cue without an animation and for a cue out of the window.
    length: f32,
}

/// A unit at one moment: between the hexes `from` and `to`.
#[derive(Clone, Debug)]
pub struct UnitShot {
    /// The sprite, the label, the HP at this moment. Its `pos` is `to`.
    pub unit: UnitView,
    pub from: Hex,
    pub to: Hex,
    /// The part of the way from `from` (0) to `to` (1).
    pub part: f32,
    pub alpha: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// A short line that flies from the attacker to the target. `head` is its place on the way, 0 to 1.
    Line { from: Hex, to: Hex, head: f32 },
    /// The damage or `MISS` above the unit on `at`. `rise` goes from 0 to 1.
    Number { at: Hex, text: String, miss: bool, rise: f32 },
    /// The trap on this hex, until it snaps. The state after the action does not have it.
    Trap { at: Hex },
}

/// The map at one moment of the playback.
#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub units: Vec<UnitShot>,
    pub effects: Vec<Effect>,
}

/// All cues of one action on a timeline.
#[derive(Clone, Debug)]
pub struct Timeline {
    /// The units before the action.
    before: Vec<UnitView>,
    /// The units after the action, for the looks of enemies that come into sight.
    after: Vec<UnitView>,
    clips: Vec<Clip>,
    total: f32,
}

/// The length of a cue at normal speed.
fn length(cue: &Cue) -> f32 {
    match cue {
        Cue::Step { .. } => STEP,
        Cue::Attack { .. } | Cue::Trap { .. } => ATTACK,
        Cue::Leave { .. } => LEAVE,
        Cue::Turn { .. } => TURN,
        Cue::Seen { .. } | Cue::Lost { .. } => 0.0,
    }
}

/// The look of an enemy that is only in the cues: it came into sight and left it again in the same playback.
fn enemy(unit: &CueUnit, pos: Hex) -> UnitView {
    // The ids 1 to 3 are pilots, so an enemy with such an id is a turned pilot.
    let statuses = if unit.id <= 3 { vec!["turned".to_string()] } else { Vec::new() };
    UnitView {
        id: unit.id,
        name: unit.name.clone(),
        faction: "enemy".to_string(),
        pos,
        terrain: String::new(),
        hp: unit.hp,
        max_hp: unit.max_hp,
        ap: 0,
        max_ap: 0,
        speed: 0,
        damage: 0,
        range: 0,
        active: false,
        cards: None,
        statuses,
        mutation: None,
        mutation_offer: None,
        mech: None,
        skill: None,
        perks: None,
        items: Vec::new(),
        turns_in: None,
    }
}

impl Timeline {
    /// The timeline of `cues`. `shown` says if a hex is in the window: a cue that is completely out of it takes no time.
    pub fn new(before: &View, after: &View, cues: &[Cue], shown: impl Fn(Hex) -> bool) -> Timeline {
        let mut time = 0.0;
        let mut total: f32 = 0.0;
        let mut clips = Vec::new();
        for cue in cues {
            let length = if cue.hexes().into_iter().any(&shown) { length(cue) } else { 0.0 };
            clips.push(Clip { cue: cue.clone(), start: time, length });
            time += length;
            let number = matches!(cue, Cue::Attack { .. } | Cue::Trap { .. });
            total = total.max(if number { time + length * (HIT + NUMBER - 1.0) } else { time });
        }
        if total > MAX_SECONDS {
            let speed = MAX_SECONDS / total;
            for clip in &mut clips {
                (clip.start, clip.length) = (clip.start * speed, clip.length * speed);
            }
            total = MAX_SECONDS;
        }
        Timeline { before: before.units.clone(), after: after.units.clone(), clips, total }
    }

    /// The length of the playback in seconds: 0 when there is nothing to show.
    pub fn total(&self) -> f32 {
        self.total
    }

    /// The map after `time` seconds.
    pub fn at(&self, time: f32) -> Shot {
        let stay = |u: &UnitView| UnitShot { unit: u.clone(), from: u.pos, to: u.pos, part: 1.0, alpha: 1.0 };
        let mut units: Vec<UnitShot> = self.before.iter().map(stay).collect();
        let mut effects = Vec::new();
        for clip in &self.clips {
            let passed = time - clip.start;
            // The sum of the times is not exact, so the end of the timeline is the end of each clip.
            let begun = passed >= 0.0 || time >= self.total;
            let over = clip.length == 0.0 || time >= self.total;
            let part = if over { f32::from(begun) } else { (passed / clip.length).clamp(0.0, 1.0) };
            // A trap shows from the start of the playback until it snaps.
            if let Cue::Trap { at: Some(at), .. } = clip.cue
                && (!begun || part < HIT)
            {
                effects.push(Effect::Trap { at });
            }
            if begun {
                self.play(&clip.cue, part, &mut units, &mut effects);
                self.number(clip, passed, &mut effects);
            }
        }
        Shot { units, effects }
    }

    /// The unit of a cue on `hex`. When the map does not have it, it comes into sight now.
    fn unit<'a>(&self, units: &'a mut Vec<UnitShot>, cue: &CueUnit, hex: Hex) -> &'a mut UnitShot {
        let i = units.iter().position(|u| u.unit.id == cue.id).unwrap_or_else(|| {
            let known = self.after.iter().find(|u| u.id == cue.id && !u.is_squad());
            let unit = UnitView { pos: hex, ..known.cloned().unwrap_or_else(|| enemy(cue, hex)) };
            units.push(UnitShot { unit, from: hex, to: hex, part: 1.0, alpha: 1.0 });
            units.len() - 1
        });
        let shot = &mut units[i];
        (shot.unit.hp, shot.unit.max_hp) = (cue.hp, cue.max_hp);
        shot
    }

    /// Changes the units with one cue. `part` is 1 after its end.
    fn play(&self, cue: &Cue, part: f32, units: &mut Vec<UnitShot>, effects: &mut Vec<Effect>) {
        let done = part >= 1.0;
        match cue {
            Cue::Step { unit, from, to } => {
                let Some(hex) = to.or(*from) else { return };
                let shot = self.unit(units, unit, hex);
                (shot.from, shot.to, shot.part, shot.unit.pos) = (from.unwrap_or(hex), hex, part, hex);
                shot.alpha = match (from, to) {
                    (Some(_), Some(_)) => 1.0,
                    // It comes out of the fog, or goes into it.
                    (None, _) => part,
                    (_, None) => 1.0 - part,
                };
                if done && to.is_none() {
                    units.retain(|u| u.unit.id != unit.id);
                }
            }
            Cue::Attack { attacker, from, target, at, .. } => {
                // Before the hit the bar has the old value.
                if part >= HIT {
                    self.unit(units, target, *at);
                }
                let Some(from) = from.filter(|_| !done) else { return };
                if from.distance(*at) > 1 {
                    if part < HIT {
                        effects.push(Effect::Line { from, to: *at, head: part / HIT });
                    }
                } else if let Some(shot) = units.iter_mut().find(|u| u.unit.id == *attacker) {
                    // To the target until the hit, then back.
                    let way = if part < HIT { part / HIT } else { (1.0 - part) / (1.0 - HIT) };
                    (shot.from, shot.to, shot.part) = (from, *at, LUNGE * way);
                }
                if let Some(shot) = units.iter_mut().find(|u| u.unit.id == *attacker) {
                    shot.unit.pos = from;
                }
            }
            Cue::Trap { unit, hex: Some(hex), .. } if part >= HIT => {
                self.unit(units, unit, *hex);
            }
            Cue::Trap { .. } => {}
            Cue::Leave { unit, .. } if done => units.retain(|u| u.unit.id != *unit),
            Cue::Leave { unit, .. } => {
                if let Some(shot) = units.iter_mut().find(|u| u.unit.id == *unit) {
                    shot.alpha = 1.0 - part;
                }
            }
            Cue::Turn { unit, at } => {
                if part >= 0.5 {
                    units.retain(|u| u.unit.id != unit.id);
                    self.unit(units, unit, *at);
                }
            }
            Cue::Seen { unit, at } => {
                self.unit(units, unit, *at);
            }
            Cue::Lost { unit } => units.retain(|u| u.unit.id != *unit),
        }
    }

    /// The number of an attack or a trap. It stays for a short time after its cue.
    fn number(&self, clip: &Clip, passed: f32, effects: &mut Vec<Effect>) {
        let (at, damage) = match &clip.cue {
            Cue::Attack { at, damage, .. } => (*at, *damage),
            Cue::Trap { hex: Some(hex), damage, .. } => (*hex, Some(*damage)),
            _ => return,
        };
        let since = passed - HIT * clip.length;
        let long = NUMBER * clip.length;
        if clip.length > 0.0 && since >= 0.0 && since < long {
            let text = damage.map_or("MISS".to_string(), |d| format!("-{d}"));
            effects.push(Effect::Number { at, text, miss: damage.is_none(), rise: since / long });
        }
    }
}

impl UnitShot {
    /// How far the unit is away from the hex `from`, in pixels.
    pub fn offset(&self, layout: &Layout) -> (i32, i32) {
        let ((ax, ay), (bx, by)) = (layout.hex_top_left(self.from), layout.hex_top_left(self.to));
        let way = |a: i32, b: i32| ((b - a) as f32 * self.part).round() as i32;
        (way(ax, bx), way(ay, by))
    }

    /// The place of the sprite, in pixels.
    pub fn sprite_box(&self, layout: &Layout) -> Rect {
        let (dx, dy) = self.offset(layout);
        let r = layout.sprite_box(self.from);
        Rect { x: r.x + dx, y: r.y + dy, ..r }
    }
}

/// The place of a number above the unit on `at`, for a text of `w` x `h` pixels.
pub fn number_box(layout: &Layout, at: Hex, rise: f32, (w, h): (i32, i32)) -> Rect {
    let r = layout.sprite_box(at);
    let up = (rise * (TILE / 4 * layout.scale) as f32).round() as i32;
    Rect { x: r.x + (r.w - w) / 2, y: r.y - h - up, w, h }
}

/// A running playback, with the parts of the HUD that stay as they were before the action.
#[derive(Clone, Debug)]
pub struct Playback {
    pub timeline: Timeline,
    /// The seconds since its start.
    pub time: f32,
    /// The state before the action.
    pub before: Before,
    /// The camera goes to this hex at the end: another unit starts its turn there.
    pub center: Option<Hex>,
}

/// What the HUD shows of the state before an action.
#[derive(Clone, Debug)]
pub struct Before {
    pub view: View,
    pub infos: Vec<ActionInfo>,
    /// The warnings at the top right.
    pub warnings: Vec<(String, char)>,
    /// The cards of the active unit that did not work, with the reason.
    pub problems: Vec<(Card, String)>,
}

impl Playback {
    pub fn shot(&self) -> Shot {
        self.timeline.at(self.time)
    }

    /// The state for the HUD: as before the action, but the units have their places and their HP of this moment.
    pub fn view(&self) -> View {
        let units = self.shot().units.into_iter().map(|u| u.unit).collect();
        View { units, ..self.before.view.clone() }
    }

    /// Everything that the HUD shows of the units. The HUD is drawn again when it changes.
    pub fn hud_state(&self) -> Vec<(u32, u32, Hex, String)> {
        self.shot().units.into_iter().map(|u| (u.unit.id, u.unit.hp, u.unit.pos, u.unit.faction)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::legal_actions;
    use brassblight_core::{Action, Fate, Game, Rng};

    fn view() -> View {
        View::from_game(&Game::new(1))
    }

    fn unit(id: u32, name: &str, hp: u32) -> CueUnit {
        CueUnit { id, name: name.to_string(), hp, max_hp: 12 }
    }

    fn everywhere(_: Hex) -> bool {
        true
    }

    fn shot_of(shot: &Shot, id: u32) -> Option<&UnitShot> {
        shot.units.iter().find(|u| u.unit.id == id)
    }

    const A: Hex = Hex::new(0, 0);
    const B: Hex = Hex::new(-1, 0);
    const C: Hex = Hex::new(-2, 0);

    #[test]
    fn a_step_goes_from_its_start_to_its_end() {
        let v = view();
        let ada = unit(1, "Ada", 12);
        let cues =
            [Cue::Step { unit: ada.clone(), from: Some(A), to: Some(B) }, Cue::Step { unit: ada, from: Some(B), to: Some(C) }];
        let t = Timeline::new(&v, &v, &cues, everywhere);
        assert!((t.total() - 2.0 * STEP).abs() < 0.001);
        let l = Layout { scale: 5, origin: (500, 500), sf: 1.0 };
        let place = |time: f32| shot_of(&t.at(time), 1).unwrap().sprite_box(&l);
        assert_eq!((place(0.0), place(t.total())), (l.sprite_box(A), l.sprite_box(C)));
        // In the middle of the first step it is between the two hexes.
        assert_eq!(place(STEP / 2.0).x, (l.sprite_box(A).x + l.sprite_box(B).x) / 2);
        assert_eq!(place(STEP * 1.001).x, l.sprite_box(B).x);
    }

    #[test]
    fn a_unit_without_a_start_or_an_end_appears_or_disappears() {
        let v = view();
        let foe = unit(4, "Blightling a", 9);
        let cues = [Cue::Step { unit: foe.clone(), from: None, to: Some(C) }, Cue::Step { unit: foe, from: Some(C), to: None }];
        let t = Timeline::new(&v, &v, &cues, everywhere);
        let alpha = |time: f32| t.at(time).units.iter().find(|u| u.unit.id == 4).map(|u| (u.to, (u.alpha * 10.0).round()));
        assert_eq!((alpha(STEP / 2.0), alpha(STEP * 1.5)), (Some((C, 5.0)), Some((C, 5.0))));
        assert_eq!(alpha(t.total()), None);
        let shot = t.at(STEP / 2.0);
        let look = &shot_of(&shot, 4).unwrap().unit;
        assert_eq!((look.sprite_id(), look.glyph().as_str(), look.hp), ("blightling", "a", 9));
    }

    #[test]
    fn a_target_that_dies_stays_until_its_cue_and_its_bar_changes_at_the_hit() {
        let v = view();
        let foe = |hp| unit(4, "Blightling a", hp);
        let cues = [
            Cue::Seen { unit: foe(12), at: B },
            Cue::Attack { attacker: 1, from: Some(A), target: foe(3), at: B, damage: Some(9) },
            Cue::Attack { attacker: 1, from: Some(A), target: foe(3), at: B, damage: None },
            Cue::Attack { attacker: 1, from: Some(A), target: foe(0), at: B, damage: Some(3) },
            Cue::Leave { unit: 4, at: B, fate: Fate::Dead },
        ];
        // The state after the action does not have the unit.
        let t = Timeline::new(&v, &v, &cues, everywhere);
        let hp = |time: f32| shot_of(&t.at(time), 4).map(|u| u.unit.hp);
        let hit = HIT * ATTACK;
        assert_eq!([hp(0.0), hp(hit - 0.01), hp(hit + 0.01)], [Some(12), Some(12), Some(3)]);
        let last = 2.0 * ATTACK + hit;
        assert_eq!([hp(last - 0.01), hp(last + 0.01), hp(3.0 * ATTACK + 0.01)], [Some(3), Some(0), Some(0)]);
        assert_eq!(hp(3.0 * ATTACK + LEAVE + 0.001), None);
        let numbers = |time: f32| -> Vec<String> {
            let text = |e: Effect| if let Effect::Number { text, .. } = e { Some(text) } else { None };
            t.at(time).effects.into_iter().filter_map(text).collect()
        };
        assert!(numbers(hit - 0.01).is_empty());
        assert_eq!(numbers(hit + 0.01), ["-9"]);
        assert_eq!(numbers(ATTACK + hit + 0.01), ["MISS"]);
        // The attacker goes to the target and comes back.
        let part = |time: f32| shot_of(&t.at(time), 1).unwrap().part;
        assert!(part(hit * 0.9) > 0.3 && part(ATTACK * 0.99) < 0.05);
    }

    #[test]
    fn only_an_attack_from_a_visible_far_hex_has_a_line() {
        let v = view();
        let attack = |from| Cue::Attack { attacker: 10, from, target: unit(1, "Ada", 8), at: A, damage: Some(4) };
        let line = |from| {
            let shot = Timeline::new(&v, &v, &[attack(from)], everywhere).at(0.1);
            shot.effects.iter().any(|e| matches!(e, Effect::Line { .. }))
        };
        assert_eq!([line(Some(C)), line(Some(B)), line(None)], [true, false, false]);
    }

    #[test]
    fn a_trap_shows_until_it_snaps_and_a_pilot_turns() {
        let v = view();
        let cues = [
            Cue::Step { unit: unit(4, "Blightling a", 12), from: None, to: Some(C) },
            Cue::Trap { at: Some(B), unit: unit(4, "Blightling a", 6), hex: Some(C), damage: 6 },
            Cue::Turn { unit: unit(1, "Turned Ada", 12), at: A },
        ];
        let t = Timeline::new(&v, &v, &cues, everywhere);
        let trap = |time: f32| t.at(time).effects.contains(&Effect::Trap { at: B });
        let snap = STEP + HIT * ATTACK;
        assert_eq!([trap(0.0), trap(snap - 0.01), trap(snap + 0.01)], [true, true, false]);
        assert_eq!(shot_of(&t.at(snap + 0.01), 4).unwrap().unit.hp, 6);
        let (start, end) = (t.at(0.0), t.at(t.total()));
        let ada = |s: &Shot| shot_of(s, 1).map(|u| (u.unit.is_squad(), u.unit.glyph())).unwrap();
        assert_eq!((ada(&start), ada(&end)), ((true, "1".to_string()), (false, "X".to_string())));
    }

    #[test]
    fn a_long_playback_is_faster_and_cues_out_of_the_window_take_no_time() {
        let v = view();
        let attack = Cue::Attack { attacker: 2, from: Some(C), target: unit(1, "Ada", 8), at: A, damage: None };
        let step = Cue::Step { unit: unit(1, "Ada", 8), from: Some(A), to: Some(B) };
        let mut cues = vec![attack; 40];
        cues.push(step);
        let t = Timeline::new(&v, &v, &cues, everywhere);
        assert_eq!(t.total(), MAX_SECONDS);
        assert_eq!(shot_of(&t.at(0.0), 1).unwrap().to, A);
        assert_eq!(shot_of(&t.at(MAX_SECONDS), 1).unwrap().to, B);
        // Out of the window: the same end at once.
        let t = Timeline::new(&v, &v, &cues, |_| false);
        assert_eq!((t.total(), shot_of(&t.at(0.0), 1).unwrap().to), (0.0, B));
        // One hex in the window is sufficient.
        assert!(Timeline::new(&v, &v, &cues, |h| h == B).total() > 0.0);
    }

    /// Random games: at the end of each playback the map has the units of the state after the action.
    #[test]
    fn the_end_of_each_playback_agrees_with_the_state_after_the_action() {
        let (mut played, mut left) = (0, 0);
        for seed in 1..=5 {
            let mut game = Game::new(seed);
            let mut rng = Rng::new(seed);
            for _ in 0..120 {
                let before = View::from_game(&game);
                let mut legal = legal_actions(&game);
                legal.retain(|a| *a != Action::Extract);
                let fight = legal.iter().find(|a| matches!(a, Action::Attack { .. })).cloned();
                let action = fight.unwrap_or_else(|| legal[rng.below(legal.len() as u32) as usize].clone());
                game.act(&action).unwrap();
                if game.outcome().is_some() {
                    break;
                }
                let after = View::from_game(&game);
                let t = Timeline::new(&before, &after, game.cues(), everywhere);
                assert!(t.total() <= MAX_SECONDS);
                let places = |units: &mut dyn Iterator<Item = &UnitView>| {
                    let mut out: Vec<_> = units.map(|u| (u.id, u.pos, u.glyph(), u.sprite_id())).collect();
                    out.sort();
                    out
                };
                let (start, end) = (t.at(0.0), t.at(t.total()));
                assert!(end.units.iter().all(|u| u.to == u.unit.pos && u.alpha == 1.0), "seed {seed} {action}");
                let shown = places(&mut end.units.iter().map(|u| &u.unit));
                assert_eq!(shown, places(&mut after.units.iter()), "seed {seed} {action}: {:?}", game.cues());
                for u in end.units.iter().filter(|u| !u.unit.is_squad() && !u.unit.is_turned()) {
                    assert_eq!(u.unit.hp, after.unit(u.unit.id).unwrap().hp, "seed {seed} {action}");
                }
                // All units of the state before are still there at the start.
                if t.total() > 0.0 {
                    assert!(before.units.iter().filter(|u| u.is_squad()).all(|u| shot_of(&start, u.id).is_some()));
                    played += 1;
                }
                left += usize::from(end.units.len() < before.units.len());
            }
        }
        assert!(played > 50 && left > 0, "{played} {left}");
    }
}
