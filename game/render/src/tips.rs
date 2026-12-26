//! The tips of the first expedition: one short text at a time, each at most one time. A tip never blocks the map or an
//! action. The HUD places its box (`place`).

use crate::layout::Rect;
use crate::view::View;
use brassblight_core::game::{COVER_SCRUB, FLANK_BONUS, TURN_LIMIT};
use brassblight_core::mutation::{KILL_MUTATION, MUTATION_LEVELS};
use brassblight_core::pod::POD_MUTATION;
use brassblight_core::{Action, apex};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    /// The first turn.
    Start,
    /// The first known track of the apex.
    Tracks,
    /// The first enemy is in sight.
    Enemy,
    /// The first mutation offer is open.
    Offer,
    /// The blight starts to rise.
    Blight,
    /// The apex comes into sight.
    Apex,
    /// The apex is dead.
    Return,
}

impl Tip {
    pub const ALL: [Tip; 7] = [Tip::Start, Tip::Tracks, Tip::Enemy, Tip::Offer, Tip::Blight, Tip::Apex, Tip::Return];

    pub fn text(self) -> String {
        match self {
            Tip::Start => "Click a hex to see the actions.".to_string(),
            Tip::Tracks => "Tracks show where the apex went. Follow the newest ones.".to_string(),
            Tip::Enemy => format!(
                "An enemy is in sight. Cover: {COVER_SCRUB:+} to hit a unit on scrub. Flank: {FLANK_BONUS:+} to hit when another \
                 squad unit is next to the target."
            ),
            Tip::Offer => format!(
                "A unit reached mutation {} or more. Choose a bonus on the left, in the turn of any squad unit. It costs {} \
                 AP. A click on a squad card with + BONUS shows the bonuses of this unit.",
                MUTATION_LEVELS[0],
                Action::MUTATE_AP
            ),
            Tip::Blight => format!(
                "The blight rises now: +1 mutation for each unit in each round. A kill gives {KILL_MUTATION} more, a pod \
                 {POD_MUTATION} more. At mutation {TURN_LIMIT} a unit turns into an enemy."
            ),
            Tip::Apex => "The apex is in sight. Its carapace takes damage off each hit. Each mutation level of the attacker ignores \
                          1 carapace point."
                .to_string(),
            Tip::Return => "The apex is dead. Go to the landing zone (white rings) and extract the squad.".to_string(),
        }
    }

    /// True when the state of the expedition is the reason for this tip.
    fn applies(self, view: &View) -> bool {
        match self {
            Tip::Start => true,
            Tip::Tracks => !view.tracks.is_empty(),
            Tip::Enemy => view.units.iter().any(|u| !u.is_squad()),
            Tip::Offer => view.units.iter().any(|u| u.has_offer()),
            Tip::Blight => view.blight.level > 0,
            Tip::Apex => view.unit(apex::APEX_ID).is_some(),
            Tip::Return => view.apex.state == "dead",
        }
    }
}

/// The tips of one campaign.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tips {
    /// False after `No more tips`, and in a screenshot.
    pub on: bool,
    /// The tips that showed already or that wait.
    seen: Vec<Tip>,
    waiting: VecDeque<Tip>,
}

impl Tips {
    pub fn new(on: bool) -> Tips {
        Tips { on, ..Tips::default() }
    }

    /// The tip that shows now.
    pub fn now(&self) -> Option<Tip> {
        self.waiting.front().copied().filter(|_| self.on)
    }

    /// Adds the new tips for this state of the first expedition. `None` for each other state: then no tip waits.
    pub fn update(&mut self, first_expedition: Option<&View>) {
        let Some(view) = first_expedition.filter(|_| self.on) else { return self.waiting.clear() };
        for tip in Tip::ALL {
            if !self.seen.contains(&tip) && tip.applies(view) {
                self.seen.push(tip);
                self.waiting.push_back(tip);
            }
        }
        if Tip::Return.applies(view) {
            // They have no use any more.
            self.waiting.retain(|t| !matches!(t, Tip::Apex | Tip::Tracks));
        }
    }

    /// The button `OK`.
    pub fn next(&mut self) {
        self.waiting.pop_front();
    }

    /// The button `No more tips`.
    pub fn stop(&mut self) {
        self.on = false;
        self.waiting.clear();
    }
}

/// A place for a box of `size` in `area`: near the top, in the middle from left to right. It covers nothing of `taken`,
/// and nothing of `better` when this is possible. `None` when there is no such place.
pub fn place(size: (i32, i32), area: Rect, taken: &[Rect], better: &[Rect], step: i32) -> Option<Rect> {
    let ((w, h), step) = (size, step.max(1) as usize);
    let (right, bottom) = (area.x + area.w - w, area.y + area.h - h);
    let middle = area.x + (area.w - w) / 2;
    let places = (area.y..=bottom).step_by(step).flat_map(|y| (area.x..=right).step_by(step).map(move |x| Rect { x, y, w, h }));
    let covers = |r: &Rect, list: &[Rect]| list.iter().filter(|t| t.overlaps(r)).count();
    places
        .filter(|r| covers(r, taken) == 0)
        .min_by_key(|r| (covers(r, better), (r.y - area.y) + (r.x - middle).abs() / 2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::Frame;
    use crate::hud::{self, Button, tests::check_places};
    use crate::input::Key;
    use crate::session::{Panel, Session};
    use crate::view::legal_actions;

    fn with_tips(seed: u64) -> Session {
        let mut s = Session::new(seed);
        s.tips = Tips::new(true);
        s.key(Key::Launch);
        s
    }

    fn tip_box(s: &Session) -> Option<Rect> {
        hud::build(s).parts.iter().find(|(name, _)| *name == "tip").map(|(_, r)| *r)
    }

    /// The best action for a game that sees all tips: fight, walk to the apex, extract at the end.
    fn play(s: &mut Session) {
        let game = s.game();
        let legal = legal_actions(game);
        let view = View::from_game(game);
        let me = view.active().unwrap().pos;
        let foe = view.units.iter().filter(|u| !u.is_squad()).map(|u| u.pos).min_by_key(|h| h.distance(me));
        let attack = legal.iter().find(|a| matches!(a, Action::Attack { .. })).cloned();
        let near = foe.and_then(|foe| {
            legal.iter().find(|a| matches!(a, Action::Move { to } if to.distance(foe) < me.distance(foe))).cloned()
        });
        let out = legal.iter().find(|a| matches!(a, Action::Move { to } if to.length_from_start() > me.length_from_start())).cloned();
        let action = attack.or(near).or(out).unwrap_or(Action::EndTurn);
        s.apply_all(&[action.to_string()]).unwrap();
    }

    trait FromStart {
        fn length_from_start(&self) -> i32;
    }

    impl FromStart for brassblight_core::Hex {
        fn length_from_start(&self) -> i32 {
            self.distance(brassblight_core::Hex::new(0, 0))
        }
    }

    #[test]
    fn each_tip_shows_one_time_and_changes_nothing() {
        let mut shown: Vec<Tip> = Vec::new();
        for seed in 1..=6 {
            let mut s = with_tips(seed);
            assert_eq!(s.tips.now(), Some(Tip::Start));
            let mut here: Vec<Tip> = Vec::new();
            for _ in 0..150 {
                while let Some(tip) = s.tips.now() {
                    assert!(!here.contains(&tip), "seed {seed}: {tip:?} again");
                    here.push(tip);
                    let before = s.campaign.snapshot();
                    s.click_button(&Button::TipOk);
                    assert_eq!((s.campaign.snapshot(), s.menu), (before, None));
                }
                if s.campaign.expedition().is_none() {
                    break;
                }
                play(&mut s);
            }
            shown.extend(here);
        }
        for tip in [Tip::Start, Tip::Tracks, Tip::Enemy, Tip::Offer, Tip::Blight, Tip::Apex] {
            assert!(shown.contains(&tip), "{tip:?}: {shown:?}");
        }
    }

    #[test]
    fn the_tip_of_the_tracks_shows_one_time_and_only_in_expedition_1() {
        let mut s = with_tips(1);
        assert!(!s.game().tracks().is_empty());
        let mut shown = 0;
        for _ in 0..40 {
            while let Some(tip) = s.tips.now() {
                if tip == Tip::Tracks {
                    shown += 1;
                    assert!(tip.text().starts_with("Tracks show where the apex went.") && tip_box(&s).is_some());
                }
                s.click_button(&Button::TipOk);
            }
            if s.campaign.expedition().is_some() {
                play(&mut s);
            }
        }
        assert_eq!(shown, 1);
        // Without a known track there is no tip.
        let mut view = View::from_game(&brassblight_core::Game::new(1));
        view.tracks.clear();
        let mut tips = Tips::new(true);
        tips.update(Some(&view));
        assert!(!tips.seen.contains(&Tip::Tracks));
        // Expedition 2 does not show it, also when it never showed before.
        let mut s = with_tips(1);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        (s.tips.seen, s.tips.waiting) = (Vec::new(), VecDeque::new());
        s.key(Key::Other);
        s.key(Key::Launch);
        assert!(!s.game().tracks().is_empty());
        assert_eq!((s.tips.now(), s.tips.seen.len()), (None, 0));
    }

    #[test]
    fn the_last_tip_needs_a_dead_apex_and_removes_the_tip_of_the_apex() {
        let mut view = View::from_game(&brassblight_core::Game::new(1));
        let mut tips = Tips::new(true);
        let mut foe = view.units[0].clone();
        (foe.id, foe.name, foe.faction) = (apex::APEX_ID, "Brassback".to_string(), "enemy".to_string());
        view.units.push(foe);
        tips.update(Some(&view));
        assert!(tips.waiting.contains(&Tip::Apex) && !tips.waiting.contains(&Tip::Return));
        view.units.pop();
        view.apex.state = "dead".to_string();
        tips.update(Some(&view));
        assert!(!tips.waiting.contains(&Tip::Apex) && tips.waiting.contains(&Tip::Return));
        // The end of the expedition removes all.
        tips.update(None);
        assert_eq!(tips.now(), None);
    }

    #[test]
    fn no_tips_after_the_button_and_in_expedition_2() {
        let mut s = with_tips(1);
        let before = s.campaign.snapshot();
        s.click_button(&Button::NoTips);
        assert_eq!((s.tips.now(), s.campaign.snapshot()), (None, before));
        for _ in 0..60 {
            if s.campaign.expedition().is_some() {
                play(&mut s);
            }
            assert_eq!(s.tips.now(), None);
        }
        // Expedition 2, with tips that did not show before.
        let mut s = with_tips(1);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        s.key(Key::Other);
        s.key(Key::Launch);
        for _ in 0..60 {
            if s.campaign.expedition().is_some() {
                play(&mut s);
            }
            assert_eq!(s.tips.now(), None);
        }
        // A restart keeps the choice of the player.
        let mut s = with_tips(1);
        s.click_button(&Button::NoTips);
        s.key(Key::Restart);
        s.key(Key::Restart);
        s.key(Key::Launch);
        assert_eq!(s.tips.now(), None);
    }

    #[test]
    fn a_tip_does_not_block_the_map() {
        let (mut with, mut without) = (with_tips(1), Session::flying(1));
        let to = legal_actions(with.game()).into_iter().find_map(|a| if let Action::Move { to } = a { Some(to) } else { None });
        for s in [&mut with, &mut without] {
            let (x, y) = s.point_of(s.map_layout().sprite_box(to.unwrap()));
            s.right_click_at(x, y);
            s.key(Key::EndTurn);
        }
        assert_eq!(with.campaign.snapshot(), without.campaign.snapshot());
        assert!(with.tips.now().is_some());
    }

    /// The box with each tip stays in the window, and covers no squad unit and no button.
    #[test]
    fn the_box_hides_no_squad_unit_and_no_button() {
        let sizes = [(1280, 720), (1920, 1080), (3024, 1800), (2560, 1440)];
        let frames = sizes.into_iter().flat_map(|(w, h)| [1.0, 2.0].map(|sf| Frame::new(w, h, sf)));
        let frames: Vec<Frame> = frames.collect();
        {
            let mut s = with_tips(3);
            for step in 0..41 {
                if s.campaign.expedition().is_none() {
                    break;
                }
                for frame in frames.iter().filter(|_| step % 20 == 0) {
                    s.set_frame(*frame);
                    for tip in Tip::ALL {
                        for panel in [None, Some(Panel::Log)] {
                            s.panel = panel;
                            s.tips = Tips { on: true, seen: Tip::ALL.to_vec(), waiting: [tip].into() };
                            // The window cannot be smaller than 1280x720 points (`MIN_SIZE`). In such a frame the other
                            // parts of the HUD have no space, and a tip without a free place waits.
                            let small = frame.w as f32 / frame.sf < 1280.0;
                            let r = match tip_box(&s) {
                                Some(r) => r,
                                None if small => continue,
                                None => panic!("no place for {tip:?} {panel:?} {frame:?}"),
                            };
                            if !small {
                                check_places(&s);
                            }
                            assert!(frame.rect().contains(&r), "{frame:?} {r:?}");
                            for w in hud::build(&s).widgets {
                                let own = matches!(w.button, Button::TipOk | Button::NoTips);
                                assert_eq!(r.contains(&w.rect), own, "{frame:?} {w:?}");
                                assert!(own || !r.overlaps(&w.rect), "{frame:?} {w:?}");
                            }
                            for u in View::from_game(s.game()).units.iter().filter(|u| u.is_squad()) {
                                assert!(!r.overlaps(&s.map_layout().sprite_box(u.pos)), "{frame:?} {tip:?} {}", u.name);
                            }
                        }
                    }
                    s.panel = None;
                }
                play(&mut s);
            }
        }
    }
}
