//! The help screen: one box in the middle of the window with short sections. All numbers come from the constants of
//! the core.

use crate::areas::ship_frame;
use crate::frame::Frame;
use crate::hud::{Hit, button};
use crate::layout::Rect;
use crate::paint::{Canvas, LARGE, NORMAL, row_h, wrapped};
use crate::session::Session;
use brassblight_core::campaign::Analysis;
use brassblight_core::cards::CARD_AP;
use brassblight_core::game::{
    BASE_HIT, COVER_SCRUB, DISTANCE_PENALTY, FLANK_BONUS, HEIGHT_BONUS, MARCH_ROUNDS, MAX_HIT, MIN_HIT, MUTATION_LIMIT,
    MUTATION_PER_ROUND_AFTER, REPAIR_AP, REPAIR_HP, TURN_LIMIT,
};
use brassblight_core::gear::SLOTS;
use brassblight_core::mutation::{KILL_MUTATION, MUTATION_LEVELS, OFFER_SIZE};
use brassblight_core::pod::POD_MUTATION;
use brassblight_core::{Action, Game};

/// The largest size of the box, in points. It fits in the smallest window.
const BOX_W: i32 = 1160;
const PAD: i32 = 16;
/// The space between two sections, and the space between the two columns.
const GAP: i32 = 10;
/// The size of the button `Close`.
const CLOSE: (i32, i32) = (120, 32);
const TITLE: f32 = 16.0;

/// A heading with its short texts.
pub struct Section {
    pub title: &'static str,
    pub texts: Vec<String>,
}

/// All sections in their order.
pub fn sections() -> Vec<Section> {
    let levels = MUTATION_LEVELS.map(|l| l.to_string()).join(", ");
    let analyses = Analysis::ALL.map(|a| a.to_string()).join(", ");
    let section = |title, texts: &[String]| Section { title, texts: texts.to_vec() };
    vec![
        section(
            "GOAL",
            &[
                "Destroy the apex monster of the planet. Then bring the squad back to the landing zone and extract it.".to_string(),
                "VICTORY: the apex is dead, and at least 1 unit extracted.".to_string(),
                "The top bar shows the direction of the apex: this is its sign. Tracks show where it went, and newer tracks are nearer to it.".to_string(),
            ],
        ),
        section(
            "MOUSE AND RADIAL MENU",
            &[
                "Left click on a hex: a radial menu with all actions for this hex. A click outside closes it.".to_string(),
                "Right click on a hex: attack an enemy, or walk there, also into unseen ground. An action with a warning opens the menu first.".to_string(),
                format!("March in the menu: the whole squad walks there for up to {MARCH_ROUNDS} rounds, only without an enemy in sight. It costs mutation time."),
                "Drag moves the map. The mouse wheel changes the scale. The mouse on a hex shows its values.".to_string(),
                "During an animation, a click only skips it.".to_string(),
            ],
        ),
        section(
            "TURNS AND ACTION POINTS (AP)",
            &[
                format!(
                    "Move {} AP, climb a ridge {} AP, attack {} AP, card {CARD_AP} AP, extract {} AP. Repair costs {REPAIR_AP} AP and gives up to {REPAIR_HP} HP.",
                    Action::MOVE_AP,
                    Action::CLIMB_AP,
                    Action::ATTACK_AP,
                    Action::EXTRACT_AP
                ),
                "The turn ends by itself at 0 AP. The enemies act between your units. The top bar shows the order.".to_string(),
                format!("An enemy sleeps until a unit comes within {} hexes or hits it.", Game::ALERT_RANGE),
            ],
        ),
        section(
            "HIT CHANCE",
            &[
                format!("Each attack starts at {BASE_HIT}%. The result is always between {MIN_HIT}% and {MAX_HIT}%."),
                format!("Cover: {COVER_SCRUB:+} when the target stands on scrub."),
                format!("Flank: {FLANK_BONUS:+} when another unit of the attacker's side is next to the target."),
                format!("Distance: {DISTANCE_PENALTY:+} for each hex after the first one."),
                format!("Height: {HEIGHT_BONUS:+} from a ridge down, {:+} up to a ridge.", -HEIGHT_BONUS),
            ],
        ),
        section(
            "MUTATION AND BLIGHT",
            &[
                format!(
                    "The blight rises by 1 each round from round {} on. The mutation of a unit is the blight, plus {KILL_MUTATION} for each own kill and {POD_MUTATION} for each blight pod.",
                    MUTATION_PER_ROUND_AFTER + 1
                ),
                format!(
                    "At mutation {levels} a unit gets a level: choose 1 of {OFFER_SIZE} bonuses for {} AP, in the turn of any squad unit. Click a squad card with + BONUS to see them.",
                    Action::MUTATE_AP
                ),
                "Each level also ignores 1 carapace point of the apex, with any bonus.".to_string(),
                format!("From {MUTATION_LIMIT} on a unit is unstable. At {TURN_LIMIT} it turns into an enemy."),
            ],
        ),
        section(
            "EXTRACTION",
            &[
                "The hexes with a white ring are the landing zone. Extract works only there.".to_string(),
                "While the apex lives, a turn that starts on the landing zone ends at 0 AP: extract before that.".to_string(),
                "The ship gets the materials only when at least 1 unit extracted.".to_string(),
            ],
        ),
        section(
            "THE SHIP",
            &[
                format!("1. Analyse a material ({analyses}). This unlocks research."),
                "2. Research an upgrade.".to_string(),
                format!("3. Fit it on a mech. Each mech has {SLOTS} slots."),
                "The black market has new mechs and pilots. Then launch the next expedition.".to_string(),
            ],
        ),
    ]
}

/// The open help screen: its box, the button `Close` and the shapes.
pub struct HelpView {
    pub rect: Rect,
    pub close: Rect,
    pub canvas: Canvas,
}

/// The title of a section, its rows, and its height with the gap below it.
type Block = (&'static str, Vec<(String, char)>, i32);

/// The size of the texts: as the screen behind it, but the box always fits in the window.
fn frame_of(session: &Session) -> Frame {
    let frame = session.ui_frame();
    Frame { sf: frame.sf.min(ship_frame(&frame).sf), ..frame }
}

/// Puts the help screen in the middle of the window.
pub fn build(session: &Session) -> HelpView {
    let f = frame_of(session);
    let (pad, gap, title_h) = (f.px(PAD), f.px(GAP), f.px(28));
    let w = f.px(BOX_W);
    let column_w = (w - 3 * pad) / 2;
    let (head_h, text_h) = (row_h(&f, LARGE) + f.px(3), row_h(&f, NORMAL));
    // Each section with its rows and its height.
    let blocks: Vec<Block> = sections()
        .into_iter()
        .map(|s| {
            let texts: Vec<(String, char)> = s.texts.into_iter().map(|t| (t, 'w')).collect();
            let rows = wrapped(&f, column_w, NORMAL, &texts);
            let h = head_h + text_h * rows.len() as i32 + gap;
            (s.title, rows, h)
        })
        .collect();
    // The number of sections in the left column that makes the box as low as possible.
    let height = |part: &[Block]|part.iter().map(|b| b.2).sum::<i32>();
    let columns = |n: usize| height(&blocks[..n]).max(height(&blocks[n..]));
    let split = (0..=blocks.len()).min_by_key(|n| columns(*n)).unwrap_or(0);
    let (bw, bh) = (f.px(CLOSE.0), f.px(CLOSE.1));
    let h = pad + title_h + columns(split) + bh + pad;
    let rect = Rect { x: (f.w - w) / 2, y: (f.h - h) / 2, w, h };
    let close = Rect { x: rect.x + (w - bw) / 2, y: rect.y + h - pad - bh, w: bw, h: bh };

    let mut canvas = Canvas::new(f);
    canvas.fill(f.rect(), 'k', 0.65);
    canvas.fill(rect, 'k', 1.0);
    canvas.border(rect, 'B', 2);
    canvas.centered(rect, rect.y + f.px(12), TITLE, 'B', "HELP");
    let top = rect.y + pad + title_h;
    let (mut x, mut y) = (rect.x + pad, top);
    for (i, (title, rows, h)) in blocks.into_iter().enumerate() {
        if i == split {
            (x, y) = (rect.x + 2 * pad + column_w, top);
        }
        canvas.text(x, y, LARGE, 'T', title);
        canvas.rows(x, y + head_h, NORMAL, rows);
        y += h;
    }
    let hot = session.pointer.is_some_and(|(x, y)| close.has(x, y));
    button(&mut canvas, close, "Close", hot, false);
    HelpView { rect, close, canvas }
}

/// What is under the point `(x, y)` (pixels) while the help screen is open.
pub fn hit(session: &Session, x: f32, y: f32) -> Hit {
    let view = build(session);
    if view.close.has(x, y) {
        Hit::Button(crate::hud::Button::CloseHelp)
    } else if view.rect.has(x, y) {
        Hit::Blocked
    } else {
        Hit::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{self, Button};
    use crate::input::Key;
    use crate::paint::Shape;
    use crate::session::Screen;

    /// The sizes of the acceptance criteria, each also with the scale factor 2, and the smallest window with it.
    fn frames() -> Vec<Frame> {
        let sizes = [(1280, 720), (1920, 1080), (3024, 1800), (2560, 1440)];
        sizes.into_iter().flat_map(|(w, h)| [1.0, 2.0].map(|sf| Frame::new(w, h, sf))).collect()
    }

    /// The ship, the market and an expedition.
    fn screens() -> Vec<Session> {
        let mut market = Session::new(1);
        market.open_market().unwrap();
        vec![Session::new(1), market, Session::flying(1)]
    }

    #[test]
    fn the_help_fits_in_the_window_and_no_text_is_cut() {
        for mut s in screens() {
            for frame in frames() {
                s.set_frame(frame);
                let v = build(&s);
                assert!(frame.rect().contains(&v.rect) && v.rect.contains(&v.close), "{frame:?}: {:?}", v.rect);
                let mut texts: Vec<Rect> = Vec::new();
                for p in &v.canvas.paints {
                    let Shape::Text { text, .. } = &p.shape else { continue };
                    assert!(v.rect.contains(&p.rect), "{frame:?} '{text}' {:?}", p.rect);
                    assert!(texts.iter().all(|o| !o.overlaps(&p.rect)), "{frame:?} '{text}'");
                    let on_close = p.rect.overlaps(&v.close);
                    assert_eq!(on_close, text == "Close", "{frame:?} '{text}'");
                    texts.push(p.rect);
                }
                assert!(texts.len() > 30);
            }
        }
    }

    #[test]
    fn the_help_button_opens_it_and_each_way_closes_it_without_a_change() {
        for mut s in screens() {
            for frame in frames().into_iter().filter(|f| f.w as f32 / f.sf >= 1280.0) {
                s.set_frame(frame);
                let (before, screen, events) = (s.campaign.snapshot(), s.screen(), s.campaign.events().len());
                for way in 0..6 {
                    if way == 0 {
                        s.key(Key::Help);
                    } else {
                        s.click_button(&Button::Help);
                    }
                    assert!(s.help, "{frame:?}");
                    // The other keys and a click on the box do nothing.
                    s.key(Key::EndTurn);
                    s.key(Key::Launch);
                    let r = build(&s).rect;
                    s.click_rect(Rect { w: 4, h: 4, ..r });
                    assert!(s.help);
                    match way {
                        0 => s.key(Key::Help),
                        1 => s.key(Key::Cancel),
                        2 => s.right_click_at(5.0, 5.0),
                        3 => s.click_at(2.0, 2.0),
                        4 => {
                            let close = build(&s).close;
                            s.click_rect(close);
                        }
                        // A press on the place of the button `End turn`.
                        _ => {
                            let (x, y) = (frame.w as f32 / frame.sf - 230.0, frame.h as f32 / frame.sf - 5.0);
                            s.mouse_down(crate::session::Grab::Left, x, y);
                            s.mouse_up(crate::session::Grab::Left);
                        }
                    }
                    assert!(!s.help, "{frame:?} {way}");
                    assert!(s.menu.is_none() && s.tile_menu.is_none());
                    assert_eq!((s.campaign.snapshot(), s.screen()), (before.clone(), screen));
                    assert_eq!(s.campaign.events().len(), events);
                }
            }
        }
    }

    /// The button `Help` is in the window and overlaps no other button, on each screen.
    #[test]
    fn the_help_button_has_its_own_place() {
        for mut s in screens() {
            for frame in frames() {
                s.set_frame(frame);
                let widgets = hud::build(&s).widgets;
                let help = widgets.iter().find(|w| w.button == Button::Help).unwrap().rect;
                assert!(frame.rect().contains(&help), "{frame:?}");
                assert!(widgets.iter().all(|w| w.button == Button::Help || !w.rect.overlaps(&help)), "{frame:?}");
                let label = Canvas::new(s.ui_frame()).text_w("Help", LARGE);
                assert!(label < help.w, "{frame:?}");
            }
        }
    }

    #[test]
    fn the_first_input_on_the_result_view_does_not_open_the_help() {
        let mut s = Session::flying(1);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        assert_eq!(s.screen(), Screen::Result);
        s.key(Key::Help);
        assert_eq!((s.screen(), s.help), (Screen::Ship, false));
    }

    #[test]
    fn the_help_names_no_key_and_has_the_numbers_of_the_core() {
        let mut s = Session::flying(1);
        s.key(Key::Help);
        let texts: Vec<String> = hud::overlay(&s)
            .into_iter()
            .filter_map(|p| if let Shape::Text { text, .. } = p.shape { Some(text.to_lowercase()) } else { None })
            .collect();
        assert!(texts.iter().all(|t| !t.contains("key ") && !t.contains("press ")));
        let all: String = sections().into_iter().flat_map(|s| s.texts).collect::<Vec<_>>().join(" ");
        for part in ["75%", "-25 when", "+10 when", "-10 for", "+15 from", "round 6", "3, 6, 9", "From 12", "At 15", "2 slots"] {
            assert!(all.contains(part), "{part}: {all}");
        }
    }
}
