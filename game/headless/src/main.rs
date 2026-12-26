//! Brassblight headless game as an MCP server over stdio.
//! One process = one campaign: it starts on the ship, and `launch` starts an expedition. Player agents
//! see only these tools: observe, actions, act, log.
//!
//! Usage: brassblight-headless [--seed N] [--log PATH] [--max-calls N] [--max-actions N]
//! After a limit is reached, every tool answers with SESSION OVER.

use brassblight_core::{Action, Campaign, Game};
use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;

const DEFAULT_PROTOCOL: &str = "2025-06-18";

struct Session {
    campaign: Campaign,
    log: Option<File>,
    calls: u64,
    actions: u64,
    max_calls: u64,
    max_actions: u64,
    /// Finished expeditions that have a `game_over` entry in the log.
    game_overs_logged: usize,
}

const SESSION_OVER: &str = "SESSION OVER: the limit for this session is reached. Stop playing and write your report now.";

/// Number of events that `observe` shows before the state.
const RECENT_EVENTS: usize = 15;

/// The MCP `instructions` string for player agents.
const INSTRUCTIONS: &str = "You play Brassblight, a turn-based hex game. The session starts on the ship, and 'launch' starts the expedition. The campaign has two phases: ship and expedition. ON THE SHIP you pay for mech upgrades, new mechs and new pilots with materials (minerals, bio material, apex parts); a new campaign has 4 minerals and 2 bio material. 'analyse <minerals|bio|apex>' unlocks research; 'research <plating|lens|piston|piercer|escape|springs|seismograph>' unlocks the upgrade; 'fit <key> <unit id>' (1 mineral) puts it on one mech (2 slots for each mech, no upgrade two times on one mech). Each analysis and each research works once. plating = +3 max HP, lens = +5 to hit on attack, jab and harpoon, piston = +1 damage on the basic attack, piercer = the attacks of this mech ignore 1 carapace point of the apex, escape = the escape device: the action 'escape' in an expedition, one use (needs 'analyse minerals', research 1 mineral), springs = 2 cards 'leap' in the deck of this unit (needs 'analyse bio', research 1 bio material). seismograph is different: it is a ship upgrade (needs 'analyse minerals', research 2 minerals). It works at once and in each later expedition, needs no 'fit' and no slot, and stays after a DEFEAT: the APEX SIGN line then also gives the exact hex of the apex. The ship state shows it in SHIP UPGRADES (JSON 'ship_upgrades'). The black market (MARKET in the ship state) sells mechs and pilots. 'buy <strider|bulwark|tinker|rampart|ripper> <unit id>' changes the mech of one unit: the mech model sets max HP, damage, range, speed and deck, the upgrades move to the new mech, and the old mech is gone. rampart (6 minerals) = 15 max HP but speed 2, ripper (8 minerals, 1 bio material) = 4 damage; the start mechs strider (range 4), bulwark and tinker cost 3 minerals each. 'hire <agna|corvin|sabeth> <unit id>' (3 minerals) puts a pilot with a trait in the place of one unit: the old pilot leaves the crew, and the mech and its upgrades stay; you can hire each pilot one time in a campaign. agna = gunner (+5 to hit on attack, jab and harpoon), corvin = veteran (+2 max HP), sabeth = mechanic ('repair' restores up to 6 HP). 'select <rustmoor|fumefen|ironreach>' (costs nothing) sets the planet of the next launch, and the selection stays after an expedition. PLANETS in the ship state shows the level, the terrain, the apex with its values, the rewards and the lock of each planet: rustmoor (Rustmoor, easy, selected at the start, apex Brassback), fumefen (Fume Fen, easy, much scrub, apex Sporemaw), ironreach (Iron Reach, hard, many ridges, apex Gearhorn, more pay; it opens after 1 VICTORY on Rustmoor or Fume Fen). A VICTORY also adds the pay of the planet to the stock (3 minerals on an easy planet, 8 minerals and 3 bio material on Iron Reach); RETREAT and DEFEAT give no pay. A good first call on the ship: act \"analyse minerals; research plating; fit plating 1; launch\". The actions tool lists the ship actions with costs, and the locked ones with the reason. When an expedition ends, you are on the ship again: the collected materials go to the stock only when at least 1 unit extracted at the landing zone; a DEFEAT, or a RETREAT with only escapes, loses them (the stock stays). LAST EXPEDITION in the ship state shows the result of each unit (extracted, escaped, dead or turned, the round, the damage taken, the mutation, the kills and the absorbed pods; JSON 'units'). Then 'launch' starts the next expedition on a new map, so the session goes on after an expedition. An extracted pilot keeps the trait, the mech and its upgrades; an escaped pilot keeps them too, but the used escape device is gone; a dead or turned pilot is lost with the mech and its upgrades, and a free recruit gets the place (same id, new name) with the start mech of the place (1 strider, 2 bulwark, 3 tinker), no upgrades and no trait. Mutation, bonuses, new cards, perks and HP loss do not go to the next expedition. Materials of an expedition: 'mine' = 1 mineral, 'salvage' = 2 minerals, a destroyed Blightling or Spitter = 1 bio material (a turned pilot gives none), an absorbed blight pod = 1 bio material, the destroyed apex = apex parts (Brassback 2, Sporemaw 2, Gearhorn 3). IN AN EXPEDITION: your squad of 3 units lands on a large hex map (radius 12) with 6 Blightlings [4] to [9] ('a' to 'f' on the map), 2 Spitters [11] and [12] ('s' and 't' on the map; 8 HP, 3 damage, they attack from up to 3 hexes away) and one apex monster [10] (the apex, 'A' on the map; its name and values depend on the planet, see the APEX rules in observe), somewhere on it. Goal: destroy the apex, then bring every living squad unit back to the landing zone (L on the map) and use 'extract' (0 AP) there; an extracted unit leaves the map for good. A unit with the escape device can also use 'escape' (1 AP, on any hex): it leaves the map at once, the device is used, and an escape carries no materials. The expedition ends when no squad unit is left on the map: VICTORY when the apex is dead and at least 1 squad unit extracted (an escape does not count for VICTORY), DEFEAT when all squad units are destroyed or turned into enemies, RETREAT (not a win) in all other cases (at least 1 unit extracted or escaped). Kills of other enemies are optional: they give mutation. The apex is strong: it has much more HP than a Blightling, and its carapace takes damage off each squad hit (Brassback 1, Sporemaw none, Gearhorn 3; minimum 1 damage; the texts show it as '(carapace C, mutation level L ignores M, piercer ignores P: damage -N)': C is the carapace, M and P are the points that the attacker ignores, N is the damage that the carapace takes off, and the parts show only when they apply; when the carapace takes nothing off, the texts show the reason: 'carapace 1 ignored: Ada has mutation level 1' (or the piercer upgrade), or 'carapace 1 does not reduce this hit (minimum 1 damage)'; the HP of the apex does not change its carapace); the Sporemaw attacks from up to 2 hexes away; each mutation level of the attacker ignores 1 point of the carapace (an effect of the level, not of the bonus; UNITS shows it: 'level ignores 1 apex carapace'), so grow before you hunt. At the start it roams: it moves 1 hex per turn, stays 6 or more hexes away from (0, 0) and does not attack. It starts to hunt when a squad unit comes within 4 hexes of it or when it is damaged; then it hunts for the rest of the game. The events always say when its hunt starts and why (e.g. 'The Brassback notices the squad and starts hunting (out of sight).'). While it is alive and out of sight, the APEX SIGN line gives its direction and distance band (1-3, 4-6, 7-9, 10-12 or 13+ hexes) from the nearest squad unit; ', hidden by rock or ridge' in this line means that the apex is at most 5 hexes from this unit, but the terrain blocks the line of sight; with the ship upgrade seismograph it also gives the exact hex (e.g. 'seismograph: at (5, -4)'), and 'go' accepts this hex. The apex leaves a track on each hex that it leaves, and an old trail leads from the area of the landing zone to its first place. The TRACKS line gives the newest tracks that the squad found: where the apex went from the hex (E, NE, NW, W, SW or SE), the hex and the age (e.g. 'TRACKS: the Brassback went NE at (2, -3), 1 round ago'). Tracks show where the apex went, and newer tracks are nearer to it, so follow the newest ones to find it. Fog of war: the squad sees only hexes within 5 of a living squad unit, and rock (#) and ridges (^) block the line of sight; remembered hexes show their terrain only as lowercase letters (p plain, s scrub, r ridge, k rock), unseen hexes are blank (a wreck that is not salvaged shows as W, a supply cache that is not searched as C and a full blight pod as *, also there; a steam trap of the squad shows as T, and a known track of the apex on plain terrain as ':'); each map hex is 2 characters wide and the '(q a..b drawn)' suffix gives the q of the first and last glyph of the row. Enemies out of sight are hidden ('unknown enemy' in the turn order); the ENEMIES line says how many remain. The SIGNS line shows signs of hidden enemies within 6 hexes of the squad: a direction as on the text map (E, NE, NW, W, SW, SE) and a distance band (1-3 or 4-6 hexes), never the exact hex; hidden enemies with the same unit, direction and band share one sign, with '(N hidden)' at its end when N is 2 or more. If no sign shows, a far sign shows the nearest hidden enemy, from the first turn on. The FAR SIGN line gives a direction and a distance band (7-9, 10-12 or 13+ hexes). SIGNS and FAR SIGN never show the apex: the FAR SIGN line ends with '(not the Brassback)' (the name of the apex) while the apex lives. Blightlings start 8-10 hexes from the landing zone and Spitters nearer (at least 6 hexes from each unit), so scout outward to find the first sign. The first line of the state shows the number of KILLS, the state of the apex (APEX roaming, hunting or dead) and the BLIGHT counter ('BLIGHT 5/15 (rises each round; ...)', and in rounds 1-5 'BLIGHT 0/15 (starts to rise in round 6, then rises each round; ...)'): it rises by 1 at the start of each round from round 6 (round 6 = 1) up to 15 (round 20); at 15 each squad unit turns into an enemy at the start of its turn, so do not stay on the planet too long. Mutation makes your units stronger, but too much mutation turns them into enemies: the mutation of a squad unit (in UNITS: 'mutation 5/15, turns in 10 rounds, counting only the blight: each kill or pod makes it shorter (level 1, next at 6)'; the number counts from this round; JSON 'turns_in') is the BLIGHT level plus 2 for each enemy that this unit destroyed itself (the last hit) and 3 for each blight pod that it absorbed. At mutation 3, 6 and 9 the unit reaches a mutation level and gets an offer of 3 bonuses; 'mutate <key>' (0 AP, e.g. 'mutate hide') chooses one for the active unit, and 'mutate <key> <unit id>' (0 AP, e.g. 'mutate hide 2') chooses one for another squad unit on the map. So in the turn of any squad unit you can choose for each squad unit: choose at once, because an enemy can act before the unit has its turn. The offer stays until you choose. The keys: hide (+4 max HP and +4 HP), claw (+1 damage on the basic attack), eye (+10 to hit), plates (each enemy hit does 1 less damage), heart (+1 max AP (UNITS shows it at once; the unit gets the extra AP from its next turn); -2 speed at once (speed sets only the turn order, which changes from the next round)), regrow (+1 HP at the start of each turn, only below mutation 12). From mutation 12 on a unit is unstable ('mutation 13, turns in 2 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3)'). A unit whose own mutation is 15 or more at the start of its turn turns into an enemy, so a unit with kills or absorbed pods turns earlier than the BLIGHT counter says. A kill or an absorb during a turn does not turn the unit at once: it can still act and extract in that turn. An attack, jab or harpoon in the actions list that can kill ends with a warning when the mutation after the kill is 12 or more, e.g. '[a kill gives Ada mutation 15: Ada turns at the start of its next turn, before it can act]'. A turned pilot (e.g. 'Turned Ada [1]', X, Y or Z on the map for unit 1, 2 or 3) stays on its hex, keeps its HP, damage, range, AP, trait and bonuses, has no cards, gives no sight and hunts the squad from the same turn on; you can attack it, and its kill is a normal kill. A BLIGHT WARNING line names a unit that turns into an enemy this round, next round, or before the unit can reach the landing zone, with the round in which it turns (at the start of its turn, before it can act) and the number of turns to the landing zone; for a unit with the escape device it also names 'escape'. The LANDING ZONE line under the map lists the landing hexes and the units on them. Blightlings and Spitters start dormant and do nothing until a squad unit comes within 4 hexes or they are damaged; then they hunt for the rest of the game. 'go <q> <r>' walks the active unit toward a hex of the map, seen or unseen, for example into the unseen ground in the direction of the APEX SIGN: one move (1 AP) per step along the shortest path around known rock, known ridges and units in sight, up to its AP; the path treats unseen hexes as open, and when new ground blocks the way, go takes a new path in the same action (the result then says 'The route changed'); it stops early when an enemy comes into sight or wakes, when the apex starts hunting (also out of sight), or when the target turns out to be rock or a ridge; when the way is longer than the straight distance, the result says so ('Whole route: 7 steps, 3 done (straight distance 4).'). go is not in the actions list. 'march <q> <r>' is go for the whole squad, turn after turn, in one action: use it to travel through quiet ground. From the active unit on, each unit walks toward the hex in its own turn and then its turn ends, for up to 3 rounds; one unit walks onto the hex and the others next to it (the hex of a squad unit gathers a split squad). A march costs rounds, and so it costs mutation time: the blight rises and enemies act as always. It works only with no enemy in sight, no unstable unit, no open offer of the active unit and a way to the hex that known rock and known ridges do not close. It stops when an enemy or the apex comes into sight, when the apex starts hunting, when a unit loses HP, gets a mutation level or becomes unstable, when the squad finds its first track, or a track from after the landing while its newest known track is from before the landing or 3 or more rounds old (it passes other newer tracks, and then the result ends with the newest one, e.g. 'Newest track: (2, 3) going E, before the landing.'), when the squad arrives, when the target turns out to be rock or a ridge, at the turn of a unit with an open offer, when no unit can get closer, and with a target on the landing zone also when a unit there has 0 AP (then use 'extract'). The result names all reasons. A march never attacks, plays a card, searches or extracts, and it is not in the actions list. Each squad unit has its own deck and draws up to 2 cards at the start of its turn; when an awake enemy in sight of the squad is 6 hexes or less from the unit, unplayed cards are discarded at the end of its turn, so play them or lose them; a dormant enemy and a roaming apex are not awake; with no awake enemy in sight within 6 hexes the unit keeps them and only tops up to 2; it also keeps them when no awake enemy in sight was within 6 hexes at the start of its turn and it has fewer than 2 AP left (an enemy came near or woke during the turn); a card costs 1 AP (aim, brace, jab, harpoon, patch, leap). 'play aim' works only when the unit can hit an enemy from its hex after it: 3 or more AP and an attack target, or 2 or more AP and a target for a jab or harpoon in the hand. So move into range first, then play aim. 3 crashed mechs lie 5-8 hexes from (0, 0). The WRECKS line shows the hex and the content of each one from the start (W on the map), also on unseen hexes. 'salvage' (1 AP, squad only) works on the hex of a wreck that is not salvaged: the unit discards its hand and takes 2 cards of the wreck (2 harpoon or 2 patch) into its hand; the cards stay in its deck for this expedition, the squad gets +2 minerals, and each wreck works once. A unit gets harpoon and patch only from a wreck, but it can play them on any hex. Harpoon: 'play harpoon <unit id>' on an enemy in sight within 3 hexes, 4 damage with the normal hit chance, and it ignores the carapace of the apex. Patch: 'play patch <unit id>' gives +4 HP (up to the max HP) to the unit itself or to an adjacent squad unit that has lost HP. Leap (only from the mech upgrade springs): 'play leap <q> <r>' jumps to a hex exactly 2 hexes away that the squad has seen; it must be passable, free and not a ridge; the hex between can be a rock, a ridge or a unit. A leap can wake an enemy as a move does, and 'go' never plays a leap. 4 supply caches lie 3-6 hexes from (0, 0). The CACHES line shows the hex and the content of each one from the start (C on the map), also on unseen hexes. 'search' (1 AP, squad only) works on the hex of a cache that is not searched, one time for each cache, and it always gives the unit +4 HP (up to the max HP). 2 caches hold a one-use item, surge or trap: the unit that searches gets 3 uses, and only this unit can play them. One-use items are not cards: they are not in the hand, they do not count for the hand limit, and no rule discards them. UNITS shows them ('items: trap x2'; JSON 'items' of the unit). Each play costs 1 AP and removes 1 use. Surge: 'play surge': this unit gets 2 AP (net +1 AP after the cost) in this turn. Trap: 'play trap <q> <r>' places a steam trap on an adjacent passable hex without a unit and without a trap, also on a ridge; the actions list shows each legal target hex. The trap stays on the map (T, TRAPS line, JSON 'traps') until an enemy triggers it: an enemy that moves onto the trap hex or next to it takes 6 damage (it ignores the carapace), loses its remaining AP and its turn ends, so it does not attack in this turn. A dormant or roaming enemy starts to hunt then. Squad units never trigger a trap, and one move triggers only one trap. An event always says that a trap snaps, also out of sight ('The trap at (2, -1) snaps: Brassback [10] takes 6 damage. HP 22/28.'). The unit that placed the trap gets the kill and its mutation; a unit that left the map gets nothing. So place a trap between your unit and an enemy that hunts it. 2 caches hold a perk for the unit that searches: boiler = +1 max AP (UNITS shows it at once; the unit gets the extra AP from its next turn); -2 speed at once (speed sets only the turn order, which changes from the next round); barrel = +1 attack range. Items and perks of a cache last only for this expedition; UNITS shows the perks; a turned pilot keeps its perks and loses its items. 3 blight pods grow 3-7 hexes from (0, 0). The PODS line shows the hex and the state (full or empty) of each one from the start (* on the map), also on unseen hexes. 'absorb' (1 AP, squad only) works on the hex of a full pod, one time for each pod: this unit gets +3 mutation for this expedition, and the squad gets +1 bio material. absorb gives power and costs time: the unit reaches its next mutation level earlier (with 0 mutation it gets a level 1 offer at once), but it also turns into an enemy earlier. An absorb ends with a warning in the actions list when the new mutation is 12 or more ('[this pod gives Ada mutation 12: unstable]'). A pod does not block movement, and enemies ignore it. 'repair' (2 AP, squad only, on any hex, no card): the active unit restores up to 4 HP to itself (a pilot with the trait mechanic: up to 6 HP), not above its max HP; it is legal only below max HP and when no awake enemy in sight is 6 hexes or less from the unit (a dormant enemy and a roaming apex are not awake), so repair between fights. 'piles: draw X, discard Y' = the sizes of the active unit's draw and discard piles. The actions list ends with HAND NOTE and NOTE lines when the end of the turn would discard cards or when too few AP are left for an attack, with a NOTE that names the awake enemy that stops a repair ('NOTE: no repair: ...'), and with a MUTATION line that names each squad unit with a free bonus to choose, also when the unit is not active. Ridges (^) are high ground: 'climb <q> <r>' (2 AP) steps onto an adjacent free ridge, and height changes hit chances (see HIT CHANCE in observe). 'mine <q> <r>' (1 AP, squad only) breaks an adjacent rock (#) into scrub (\") and gives the squad +1 mineral (materials are not used in the fight; they go to the ship when at least 1 unit extracts; an escape alone or a defeat loses them); scrub is passable and gives cover. 'flank <q> <r>' (1 AP, squad only) dashes exactly 2 hexes, through a free hex, onto a free hex (no rock or ridge on the way or at the end) next to an enemy that another squad unit already stands next to, so squad attacks on that enemy get the flank bonus. The flank works for both sides: an enemy next to your unit gives +10 to another enemy that attacks this unit. An attack (2 AP) reaches enemies in sight within the unit's range (it comes from the mech, see 'range' in UNITS; 1 = adjacent only); terrain and units do not block it, and each hex beyond the first costs hit chance. Jab is adjacent only. The state has a THREATS section that shows, for each enemy in sight, which squad unit it will attack next, the 1-hex move it makes first (if any), and at what hit chance; '(lethal)' = one hit takes all HP of that unit; '[trap at (q, r) stops it]' = a steam trap stops this enemy on its way, so it does not attack. In the JSON of observe, 'tiles' lists only visible and remembered hexes, and 'unseen_tiles' is the number of the other hexes. Call observe to see the full state with the rules, actions to list legal actions, act to do one action (e.g. 'move 1 0', 'go 3 -2', 'climb 1 -1', 'mine 1 -1', 'flank 2 -1', 'attack 4', 'play aim', 'play brace', 'play jab 4', 'play harpoon 10', 'play patch 2', 'play surge', 'play trap 2 -1', 'play leap 2 -1', 'salvage', 'search', 'absorb', 'repair', 'mutate hide', 'mutate hide 2', 'extract', 'escape', 'end_turn'), log for recent events. Several actions in one call: act \"go 0 5; go 1 4\" (max 6, separated by ';', run in order as separate actions for whichever unit is active); the batch stops early when an action is rejected, after 'launch', after 'march', after 'escape', when the expedition ends, an enemy in sight wakes, the apex starts hunting (also out of sight), an awake enemy comes into sight, the apex comes into sight, a squad unit loses HP, dies or turns into an enemy, an enemy dies, or a squad unit reaches a new mutation level; the result says 'BATCH STOPPED after k of n' and lists the actions that did not run. When an action is rejected, the first line of the result says how many actions are done, e.g. 'PARTIAL: 3 of 4 actions done; action 4 was rejected.'; the done actions stay done. A turn ends by itself when AP are 0. Do not add end_turn after such an action. Exception: on a landing-zone hex (L) the turn goes on at 0 AP when the unit started this turn outside the landing zone or the apex is dead; then an OPEN TURN note shows; use 'extract' or 'end_turn'. The batch also stops before an end_turn, a play, a mutate, a salvage, a search, an absorb, a repair, an escape or an extract when the turn ended by itself since the previous action, also when the same unit gets the new turn because it is the only squad unit on the map (not after an end_turn; a 'mutate <key> <unit id>' names its unit, so it still runs; 'extract; extract' extracts two units; BATCH STOPPED names the new active unit); go, move, attack and the other actions still run for the next unit, so 'go 0 5; go 1 4; go -1 3' moves three units. But a go directly after a go with the same target does not run when the turn ended: 'go 2 -6; go 2 -6' never moves the next unit. After the death of the apex, a RETURN line at the end of the actions list gives the next call that brings the squad to the landing zone (send it, then read the new RETURN line). A 'salvage' that leaves no AP for the new cards when the end of the turn discards them ends with '[AP after the salvage: 0; the end of this turn discards the new cards: patch, patch]'. In the actions list, a move, climb, flank or leap that would wake a dormant enemy in sight ends with '[wakes <enemy name>]'. An action that uses the last AP and so ends the turn on a landing-zone hex ends with '[ends the turn: no extract in this turn]'. Speed only sets the turn order; every unit has 3 AP (Steam Heart and the perk boiler each give 1 more) and an enemy moves up to 3 hexes per turn (a turned pilot with Steam Heart or boiler: 1 more for each). When a squad unit has 0 AP left after an action, its turn ends automatically (unplayed cards are discarded if an awake enemy in sight is 6 hexes or less from it) and enemy turns run; end_turn is only needed to end a turn with AP left. The act result already ends with the legal actions for the next step. When an action is rejected and no action was done, nothing changed: the result is short and has only the reason and one line with the legal action texts ('Nothing changed. Legal now for Ada [1], AP 3/3: ...'); the actions tool gives the details. On the ship a rejection shows the full list of ship actions. EVENTS in the act result lists what happened besides the RESULT texts. The act result shows the state without the rules ('Rules: call observe.') and with short headers, a short legend and a short mutation clock ('turns in 10 rounds at the latest'), and it leaves out map rows with nothing seen; observe shows the rules and the long texts.";

/// The most actions in one `act` call (separated by `;`).
const MAX_BATCH: usize = 6;

/// The end of the first line of the legal actions: `go` and `march` are never listed, `extract` only on L, and
/// several actions fit in one `act` call.
const ALSO_AVAILABLE: &str =
    "ALSO: go q r, march q r (no enemy in sight), extract (on L); batch: act \"go 0 5; go 1 4\" (max 6)";

/// The end of a rejection text. The short rejection of an expedition lists the legal actions itself.
const CALL_ACTIONS: &str = " Call the actions tool for the list.";

/// The legal actions of the active unit as text, for the `actions` tool and after `act`.
/// `None` when the game is over.
fn legal_actions_text(game: &Game) -> Option<String> {
    let label = game.active_label()?;
    let (ap, max_ap) = game.active_ap()?;
    let piles = game.active_piles().map(|(d, x)| format!(" | piles: draw {d}, discard {x}")).unwrap_or_default();
    let mut text = format!(
        "LEGAL ACTIONS for {label}, AP {ap}/{max_ap} (pass the 'action' text to the act tool; coordinates are \
         absolute){piles} | {ALSO_AVAILABLE}\n"
    );
    for a in &game.legal_actions() {
        text += &format!("  {:<14} AP {}  {}\n", a.action, a.ap_cost, a.description);
    }
    // Warnings about cards and AP that the end of the turn would waste.
    for note in game.action_notes() {
        text += &format!("{note}\n");
    }
    // The turn is open at 0 AP on the landing zone.
    if let Some(note) = game.open_turn_note() {
        text += &format!("{note}\n");
    }
    // After the death of the apex: the way back to the landing zone as one batch.
    if let Some(hint) = game.return_hint() {
        text += &format!("{hint}\n");
    }
    // Last: the squad units with a mutation bonus to choose, active or not.
    if let Some(note) = game.mutation_note() {
        text += &format!("{note}\n");
    }
    Some(text)
}

/// `Nothing changed. Legal now for Ada [1], AP 3/3: move 1 -3, play aim, end_turn (details: actions).`, for a rejected
/// call that did nothing. `None` when the game is over.
fn legal_now_text(game: &Game) -> Option<String> {
    let label = game.active_label()?;
    let (ap, max_ap) = game.active_ap()?;
    let actions: Vec<String> = game.legal_actions().into_iter().map(|a| a.action).collect();
    Some(format!("Nothing changed. Legal now for {label}, AP {ap}/{max_ap}: {} (details: actions).", actions.join(", ")))
}

/// Shortens the JSON state of `observe`: `tiles` keeps only the visible and remembered hexes, and
/// `unseen_tiles` is the number of the others. The state of the ship has no tiles and does not change.
fn count_unseen_tiles(state: &mut Value) {
    let Some(tiles) = state.get_mut("tiles").and_then(Value::as_array_mut) else {
        return;
    };
    let all = tiles.len();
    tiles.retain(|t| t["visibility"] != "unseen");
    let unseen = all - tiles.len();
    state["unseen_tiles"] = json!(unseen);
}

impl Session {
    fn write_log(&mut self, entry: Value) {
        if let Some(f) = self.log.as_mut() {
            // A failed log write must not stop the game.
            let _ = writeln!(f, "{entry}");
        }
    }

    /// Texts of all events from index `first` on.
    fn event_texts(&self, first: usize) -> Vec<String> {
        self.campaign.events()[first..].iter().map(|e| e.text.clone()).collect()
    }

    /// Writes one `game_over` entry for each expedition that has ended since the last call. The
    /// materials are the ones that the squad collected in this expedition (they are lost when no unit
    /// extracted). `pay` is what the planet paid in addition (0 without a VICTORY). `tracks_found` is the
    /// number of hexes with a known track of the apex, and `apex_seen_round` the first round with the apex in sight
    /// (or `null`). `units` has the result of each squad unit.
    fn log_game_over(&mut self) {
        let entries: Vec<Value> = self.campaign.reports()[self.game_overs_logged..]
            .iter()
            .map(|r| {
                json!({
                    "type": "game_over", "expedition": r.expedition, "planet": r.planet.key(),
                    "outcome": r.outcome.to_string(), "round": r.round,
                    "minerals": r.materials.minerals, "bio": r.materials.bio, "apex_parts": r.materials.apex_parts,
                    "pay": { "minerals": r.pay.minerals, "bio": r.pay.bio },
                    "apex_destroyed": r.apex_destroyed, "tracks_found": r.tracks_found,
                    "apex_seen_round": r.apex_seen_round, "units": r.units
                })
            })
            .collect();
        self.game_overs_logged += entries.len();
        for entry in entries {
            self.write_log(entry);
        }
    }

    /// The legal actions now: of the active unit in an expedition, else of the ship.
    fn list_text(&self) -> String {
        match self.campaign.expedition() {
            Some(game) => legal_actions_text(game).unwrap_or_default(),
            None => self.campaign.ship_actions_text(),
        }
    }

    /// The answer to a rejected call in which no action was done. In an expedition: the error, then one line with
    /// the legal actions (`legal_now_text`). On the ship: the error, then the list of the ship actions.
    fn rejection(&self, error: &str) -> (String, bool) {
        let text = match self.campaign.expedition().and_then(legal_now_text) {
            Some(legal) => format!("{}\n{legal}\n", error.replace(CALL_ACTIONS, "")),
            None => format!("{error}\n\n{}", self.list_text()),
        };
        (text, true)
    }

    /// Does one action and writes its `act` line to the log (with every event it caused,
    /// including enemy turns that ran after it; round 0 on the ship). Counts toward `max_actions`.
    /// Returns the result or error text and whether the action was done.
    fn run_action(&mut self, raw: &str) -> (String, bool) {
        let round = self.campaign.round();
        let first_event = self.campaign.events().len();
        self.actions += 1;
        let (text, ok) = match self.campaign.act_text(raw) {
            Ok(t) => (t, true),
            Err(e) => (e, false),
        };
        let events = self.event_texts(first_event);
        self.write_log(json!({ "type": "act", "round": round, "action": raw, "ok": ok, "result": text, "events": events }));
        self.log_game_over();
        (text, ok)
    }

    /// The EVENTS section, the compact state (of the expedition or the ship) and the legal actions. `results`: for
    /// each done action the number of events before it and its result text. EVENTS leaves out one event for each
    /// result, the one with the same text. Without other events there is no section.
    fn events_state_and_list(&self, results: &[(usize, String)]) -> String {
        let events = self.campaign.events();
        let start = results.first().map_or(events.len(), |(first, _)| *first);
        let mut shown = vec![true; events.len()];
        for (first, result) in results {
            // The result of an action that leaves the turn open has the OPEN TURN note after the event text.
            let same = |text: &str| result.strip_prefix(text).is_some_and(|rest| rest.is_empty() || rest.starts_with(" OPEN TURN: "));
            if let Some(i) = (*first..events.len()).find(|i| shown[*i] && same(&events[*i].text)) {
                shown[i] = false;
            }
        }
        let mut out = String::new();
        for (e, _) in events.iter().zip(&shown).skip(start).filter(|(_, shown)| **shown) {
            out += &format!("  {} {}\n", e.tag(), e.text);
        }
        if !out.is_empty() {
            out = format!("EVENTS (everything else that happened, including enemy turns; the results are above):\n{out}\n");
        }
        out += &match self.campaign.expedition() {
            Some(game) => game.render_text_compact(),
            None => self.campaign.ship_text(false) + "Rules: call observe.\n",
        };
        // The next legal actions follow, so no extra `actions` call is needed.
        out + "\n" + &self.list_text()
    }

    /// One action: `RESULT: ...`, the other events, the compact state and the legal actions; or
    /// `ERROR: ...` and what is legal now (`rejection`).
    fn act_single(&mut self, raw: &str) -> (String, bool) {
        let first_event = self.campaign.events().len();
        let (text, ok) = self.run_action(raw);
        if ok {
            let head = format!("RESULT: {text}\n\n");
            (head + &self.events_state_and_list(&[(first_event, text)]), false)
        } else {
            self.rejection(&format!("ERROR: {text}"))
        }
    }

    /// Several actions in one call, in order, each exactly like its own `act` call (own log
    /// line, own count toward `max_actions`). The batch stops after an action that is rejected,
    /// starts or ends an expedition, wakes an enemy in sight, starts the hunt of the apex, brings an awake enemy or
    /// the apex into sight, costs a squad unit HP or its life, turns a squad unit into an enemy, kills
    /// an enemy, or brings a squad unit to a new mutation level (`Campaign::batch_stop_reason`), and
    /// before an action when the session's action limit is reached. It also stops before an
    /// `end_turn`, a `play ...`, a `mutate ...`, a `salvage`, a `search`, an `absorb`, a `repair` or an `extract` when the turn
    /// of the previous action is over (it ended by itself at 0 AP, or the unit extracted), also when
    /// the same unit has the new turn: such an action was meant for the turn before. An `extract`
    /// directly after an `extract` still runs: the next unit is meant. A `mutate <key> <unit id>` names its unit, so it
    /// always runs, and the actions after it are checked as if it was not there.
    /// After an explicit `end_turn` the next unit's turn is meant, so nothing stops there.
    /// Other actions (`go`, `move`, `attack`, ...) still run after a turn change, but not a `go` directly after a
    /// `go` with the same target: it was meant for the same unit. Done actions
    /// stay done. The batch always stops after a `march`, so that the player reads why it stopped, and after an `escape`: the unit left the map and the device is used, so
    /// the player must see the new state. When an action is rejected, the first line is `PARTIAL: ...`; when it is the
    /// first one, nothing changed and the answer is short (`rejection`).
    fn act_batch(&mut self, parts: &[&str]) -> (String, bool) {
        let mut lines: Vec<String> = Vec::new();
        let mut stop: Option<(usize, String)> = None;
        // The number of events before each done action, and its result text.
        let mut results: Vec<(usize, String)> = Vec::new();
        let mut any_error = false;
        // `(turn number, label, name)` of the unit that did the previous action, unless that action was an
        // explicit `end_turn` (then the next turn is meant: 'end_turn; end_turn' is fine). The turn
        // number also changes when the same unit gets the next turn.
        let mut previous: Option<(u64, String, String)> = None;
        // True when the previous action was an `extract`.
        let mut after_extract = false;
        // The target of the previous action when it was a `go`.
        let mut last_go = None;
        for (i, part) in parts.iter().enumerate() {
            if self.actions >= self.max_actions {
                stop = Some((i, "the action limit of this session is reached".to_string()));
                break;
            }
            // `None` on the ship.
            let actor = self.campaign.expedition().and_then(|g| Some((g.turn_number(), g.active_label()?, g.active_name()?)));
            let action = Action::parse(part);
            if let (Some((was_turn, was, was_name)), Some((now_turn, now, now_name))) = (&previous, &actor)
                && was_turn != now_turn
                && match action {
                    Ok(
                        Action::EndTurn
                        | Action::Play { .. }
                        | Action::PlaceTrap { .. }
                        | Action::Leap { .. }
                        | Action::Mutate { target: None, .. }
                        | Action::Salvage
                        | Action::Search
                        | Action::Absorb
                        | Action::Repair
                        | Action::Escape,
                    ) => true,
                    // The second 'go 2 -6' of 'go 2 -6; go 2 -6' is meant for the same unit.
                    Ok(Action::Go { to }) => last_go == Some(to),
                    // 'extract; extract' is meant for two units.
                    Ok(Action::Extract) => !after_extract,
                    _ => false,
                }
            {
                let next = if was == now {
                    format!("a new turn of {now_name} started")
                } else {
                    format!("{now_name} is now active")
                };
                stop = Some((i, format!("the turn of {was_name} ended; {next}")));
                break;
            }
            // A `mutate` with a unit id says nothing about the unit that the next action is meant for.
            if !matches!(action, Ok(Action::Mutate { target: Some(_), .. })) {
                previous = if matches!(action, Ok(Action::EndTurn)) { None } else { actor };
                after_extract = matches!(action, Ok(Action::Extract));
                last_go = if let Ok(Action::Go { to }) = action { Some(to) } else { None };
            }
            // The name of the unit that escapes with this action.
            let escapes = match (&action, &previous) {
                (Ok(Action::Escape), Some((_, _, name))) => Some(name.clone()),
                _ => None,
            };
            let watch = self.campaign.batch_watch();
            let first_event = self.campaign.events().len();
            let (text, ok) = self.run_action(part);
            let n = i + 1;
            if !ok {
                any_error = true;
                lines.insert(0, format!("PARTIAL: {i} of {} actions done; action {n} was rejected.", parts.len()));
                lines.push(format!("{n}) ERROR: {text}"));
                stop = Some((n, format!("action {n} ('{part}') was rejected")));
                break;
            }
            lines.push(format!("{n}) RESULT: {text}"));
            results.push((first_event, text));
            if matches!(action, Ok(Action::March { .. })) {
                stop = Some((n, "a march always stops the batch; its result says why the march stopped".to_string()));
                break;
            }
            if let Some(why) = self.campaign.batch_stop_reason(&watch) {
                stop = Some((n, why));
                break;
            }
            if let Some(name) = escapes {
                let next = self.campaign.expedition().and_then(Game::active_name).unwrap_or_default();
                stop = Some((n, format!("the turn of {name} ended; {next} is now active")));
                break;
            }
        }
        if let Some((done, why)) = stop
            && done < parts.len()
        {
            lines.push(format!(
                "BATCH STOPPED after {done} of {}: {why}. Not run: {}",
                parts.len(),
                parts[done..].join("; ")
            ));
        }
        let head = lines.join("\n");
        if results.is_empty() {
            self.rejection(&head)
        } else {
            (format!("{head}\n\n{}", self.events_state_and_list(&results)), any_error)
        }
    }

    /// Returns a response, or None for a notification.
    fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id")?.clone();
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => json!({
                "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(DEFAULT_PROTOCOL),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "brassblight", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let (text, is_error) = self.call(name, &args);
                json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
            }
            _ => {
                return Some(json!({
                    "jsonrpc": "2.0", "id": id,
                    "error": { "code": -32601, "message": format!("method not found: {method}") }
                }));
            }
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn call(&mut self, name: &str, args: &Value) -> (String, bool) {
        self.calls += 1;
        if self.calls > self.max_calls || self.actions >= self.max_actions {
            self.write_log(json!({ "type": "limit", "calls": self.calls, "actions": self.actions }));
            return (SESSION_OVER.to_string(), false);
        }
        match name {
            "observe" => {
                // The opening events of an expedition are visible here from the first call.
                let events = self.campaign.events();
                let start = events.len().saturating_sub(RECENT_EVENTS);
                let mut out = format!("RECENT EVENTS (last {RECENT_EVENTS}; use the log tool for more)\n");
                for e in &events[start..] {
                    out += &format!("  {} {}\n", e.tag(), e.text);
                }
                let state = match self.campaign.expedition() {
                    Some(game) => format!(
                        "EXPEDITION {} | SHIP STOCK: {}\n{}",
                        self.campaign.reports().len() + 1,
                        self.campaign.stock(),
                        game.render_text()
                    ),
                    None => self.campaign.ship_text(true),
                };
                let mut json = self.campaign.snapshot();
                count_unseen_tiles(&mut json);
                out += &format!("\n{state}\nJSON STATE\n{json}");
                (out, false)
            }
            "actions" => (self.list_text(), false),
            "act" => {
                let Some(raw) = args.get("action").and_then(Value::as_str) else {
                    return self.rejection("Missing argument 'action'.");
                };
                let parts: Vec<&str> = raw.split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
                if parts.len() > MAX_BATCH {
                    let text = format!(
                        "ERROR: {} actions in one call; the maximum is {MAX_BATCH}. No action was done.",
                        parts.len()
                    );
                    return self.rejection(&text);
                }
                match parts.as_slice() {
                    [] => self.rejection("ERROR: the 'action' text is empty."),
                    [one] => self.act_single(one),
                    _ => self.act_batch(&parts),
                }
            }
            "log" => {
                let n = args.get("n").and_then(Value::as_u64).unwrap_or(20) as usize;
                let events = self.campaign.events();
                let start = events.len().saturating_sub(n);
                let text = events[start..]
                    .iter()
                    .map(|e| format!("{} {}", e.tag(), e.text))
                    .collect::<Vec<_>>()
                    .join("\n");
                (text, false)
            }
            _ => (format!("Unknown tool: {name}"), true),
        }
    }
}

fn tools() -> Value {
    json!([
        {
            "name": "observe",
            "description": "Show the last 15 events, then the state. The session starts on the ship, and 'launch' starts the expedition. On the ship the state is the stock of materials, the analysis, the research, the ship upgrades, the roster with the values, the mech, the trait, the deck and the upgrades of each unit, the planets (level, terrain, apex values, rewards, lock state, victories), the market (mechs and pilots with values and costs), the result of the last expedition with one line for each unit (fate, round, damage taken, mutation, kills, absorbed pods) and the ship rules (JSON 'phase': 'ship', with 'stock', 'analysis', 'research', 'ship_upgrades', 'roster', 'planet' (the selected one), 'planets', 'market', 'actions' and 'last_expedition'). In an expedition (JSON 'phase': 'expedition', with 'expedition' = its number and 'ship_stock') it is the game state the squad can see: round, outcome, the PLANET line (JSON 'planet'), the ENEMIES line (enemies remaining, the goal, enemies in sight, extracted units, escaped units (JSON 'extracted' and 'escaped')), rules, hit chance, card, vision, dormant and sensing rules, turn order (from the active unit on; enemies out of sight as 'unknown enemy'), all squad units and the enemies in sight (HP, AP ('AP -/3' for each unit that is not active; the JSON has the number), the terrain each one stands on, dormant or hunting; a turned pilot such as 'Turned Ada [1]' is an enemy with the statuses hunting and turned, X, Y or Z on the map), each squad unit's hand, draw and discard pile sizes and statuses (aimed, braced), each squad unit's one-use items (JSON 'items': item and uses), each squad unit's mutation, the rounds until it turns into an enemy (counting only the blight: each new kill or pod makes it shorter), mutation level, bonuses and open offer (JSON 'mutation', 'turns_in', 'mutation_level', 'mutations' and 'mutation_offer'), the mech model, the trait, the upgrades and the perks of each squad unit (JSON 'mech', 'trait', 'upgrades' and 'perks'), the materials of this expedition (JSON 'minerals', 'bio' and 'apex_parts'), and the hex map as text with fog of war (visible, remembered and unseen hexes) and the landing zone (L), plus the same state as JSON ('tiles' has only the visible and remembered hexes, each with 'visibility' and, on the landing zone, 'landing': true; 'unseen_tiles' = the number of all other hexes of the map). The state has a THREATS section that shows which squad unit each enemy in sight will attack next, the 1-hex move it makes first (if any), at what hit chance, and '(lethal)' when one hit takes all HP of the unit (JSON 'lethal'), or '[trap at (q, r) stops it]' when a steam trap stops the enemy before it attacks (JSON 'trap': the hex of the trap or null), and a SIGNS line (when there are signs) with the direction and distance band of hidden enemies within 6 hexes (merged, with '(N hidden)' for 2 or more), or a FAR SIGN line when there are no signs (JSON 'far_sign'), a WRECKS line with the hex, content and direction of each wreck, also on unseen hexes (JSON 'wrecks': pos, content, salvaged; W on the map), a CACHES line with the same for each supply cache (JSON 'caches': pos, content, searched; C on the map), a PODS line with the hex and the state (full or empty) of each blight pod, also on unseen hexes (JSON 'pods': pos, absorbed; * on the map),a TRAPS line (when there are traps) with the hex of each steam trap and the unit that placed it (JSON 'traps': pos and owner, the unit id; T on the map), an APEX SIGN line with the direction and distance band of the apex while it is alive and out of sight, and with the ship upgrade seismograph also its exact hex (JSON 'pos' in the sign; absent without the upgrade), with ', hidden by rock or ridge' when the apex is at most 5 hexes from this unit (JSON 'blocked': true in the sign; absent otherwise), a TRACKS line with the 3 newest known tracks of the apex: they show where the apex went, and newer tracks are nearer to it (JSON 'tracks': all known tracks, the newest first, with pos, direction and round, 0 = before the landing; ':' on the map on plain terrain; no tracks after the death of the apex) (JSON 'apex': name, state 'roaming', 'hunting' or 'dead', sign, and hp when it is in sight), BLIGHT WARNING lines for units that soon turn into enemies, which name 'escape' for a unit with the escape device (JSON 'blight_warnings': unit, mutation, turn_round and arrival_round at the landing zone) and the LANDING ZONE line under the map. The first line also shows the number of KILLS, the state of the apex (APEX) and the BLIGHT counter (JSON 'blight': level, limit and rounds_left). JSON 'repair' has the values of the repair action (ap_cost, hp, enemy_range) and 'legal' for the active unit. Only observe shows the rules; the act result shows the same state in a short form without them.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "actions",
            "description": "On the ship: list the legal ship actions with their costs ('analyse <key>', 'research <key>', 'fit <key> <unit id>', 'buy <key> <unit id>', 'hire <key> <unit id>', 'select <planet key>', 'launch'), then the locked ones with the reason. A buy or hire line has '<unit id>' and names the legal unit ids: write one of them in its place. In an expedition: list all legal actions for the active unit, with AP cost: mutation bonuses to choose from an open offer (0 AP, listed first with the effect: 'mutate <key>' for the active unit, then 'mutate <key> <unit id>' for each other squad unit with an offer), moves, climbs onto adjacent ridges (e.g. 'climb 1 -1', 2 AP), mines of adjacent rocks ('mine <q> <r>', 1 AP: the rock becomes scrub, +1 squad mineral), flanks ('flank <q> <r>', 1 AP, squad only: dash exactly 2 hexes through a free hex onto a free hex next to an enemy that another squad unit already stands next to; no rock or ridge on the way or at the end), attacks on enemies in sight within the unit's range (it comes from the mech, 1 = adjacent only; with distance, damage (on the apex also what its carapace takes off, e.g. '(carapace 1: damage -1)', 'carapace 1 ignored: Ada has mutation level 1' or 'carapace 1 does not reduce this hit (minimum 1 damage)'), hit chance and its modifiers), cards in hand ('play aim' only with a target now: 3 or more AP and an attack target, or 2 or more AP and a target for a jab or harpoon in the hand,'play brace', 'play jab <unit id>' on an adjacent enemy only and 'play harpoon <unit id>' on an enemy in sight within 3 hexes, with hit chance, 'play patch <unit id>' on this unit or an adjacent squad unit that has lost HP, 'play leap <q> <r>' (only with the mech upgrade springs) onto a free seen hex exactly 2 hexes away, one line for each legal hex), one-use items of this unit (1 AP, each play removes 1 use; 'play surge': this unit gets 2 AP (net +1 AP after the cost) in this turn, 'play trap <q> <r>': place a steam trap on an adjacent passable hex without a unit and without a trap, one line for each legal hex; an enemy that moves onto it or next to it takes 6 damage and its turn ends), 'salvage' (1 AP, only on a wreck that is not salvaged: discard the hand, take 2 cards of the wreck, +2 squad minerals), 'search' (1 AP, only on a supply cache that is not searched: get 3 uses of its one-use item or its perk, and +4 HP up to the max HP), 'absorb' (1 AP, only on a full blight pod: this unit gets +3 mutation and the squad gets +1 bio material; it gives power and costs time, because the unit turns into an enemy earlier), 'repair' (2 AP: the active unit restores up to 4 HP to itself, a mechanic up to 6 HP, only below max HP and with no awake enemy in sight within 6 hexes of it; a dormant enemy and a roaming apex are not awake), 'escape' (1 AP, only with the escape device, on any hex: the unit leaves the map, the device is used, and an escape carries no materials), 'extract' (0 AP, only on a landing-zone hex L: the unit leaves the map for good), end_turn. The header also shows the active unit's draw and discard pile sizes ('piles: draw X, discard Y') and the actions that are always available (go, march without an enemy in sight, extract on L). HAND NOTE and NOTE lines at the end warn when the end of the turn would discard cards or when too few AP are left for an attack; 'NOTE: no repair: ...' names the awake enemy that stops a repair. An OPEN TURN note says that the turn of a unit with 0 AP on a landing-zone hex stays open for 'extract'. A MUTATION line at the end names each squad unit with a free bonus to choose, also when the unit is not active. An attack, jab or harpoon that can kill ends with a warning when the mutation of the unit after the kill is 12 or more ('[a kill gives Ada mutation 15: ...]'), and an absorb has the same warning ('[this pod gives Ada mutation 12: ...]'). A move, climb, flank or leap that would wake a dormant enemy in sight ends with '[wakes <enemy name>]'.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "act",
            "description": "The session starts on the ship, and 'launch' starts the expedition. On the ship: 'analyse <minerals|bio|apex>', 'research <plating|lens|piston|piercer|escape|springs|seismograph>' (seismograph is a ship upgrade: it works without 'fit'), 'fit <key> <unit id>', 'buy <strider|bulwark|tinker|rampart|ripper> <unit id>' (a new mech for this unit), 'hire <agna|corvin|sabeth> <unit id>' (a new pilot with a trait for this place), 'select <rustmoor|fumefen|ironreach>' (the planet of the next launch, costs nothing) and 'launch', e.g. 'select fumefen; launch', 'analyse minerals; research plating; fit plating 1; launch' or 'hire sabeth 1; launch'. The end of an expedition returns to the ship, and then 'launch' starts the next one. In an expedition: do one action for the active unit. Both phases accept several actions separated by ';' (e.g. 'go 0 5; go 1 4'; max 6; each runs for whichever unit is active then, exactly like its own act call; the batch stops early when an action is rejected, after 'launch', after 'march', after 'escape', when the expedition ends, an enemy in sight wakes, the apex starts hunting (also out of sight), an awake enemy comes into sight, the apex comes into sight, a squad unit loses HP, dies or turns into an enemy, an enemy dies, or a squad unit reaches a new mutation level, and the result says 'BATCH STOPPED after k of n' with the actions that did not run; done actions stay done; when an action is rejected, the first line says so, e.g. 'PARTIAL: 3 of 4 actions done; action 4 was rejected.'). A turn ends by itself when AP are 0. Do not add end_turn after such an action. Exception: on a landing-zone hex (L) the turn goes on at 0 AP when the unit started this turn outside the landing zone or the apex is dead; then use 'extract' or 'end_turn'. The batch also stops before an end_turn, a play, a mutate, a salvage, a search, an absorb, a repair, an escape or an extract when the turn ended by itself since the previous action, also when the same unit gets the new turn because it is the only squad unit on the map (not after an end_turn; a 'mutate <key> <unit id>' names its unit, so it still runs; 'extract; extract' extracts two units); other actions (go, move, attack, ...) run for the new active unit, but not a go directly after a go with the same target ('go 2 -6; go 2 -6' never moves the next unit). Use the exact action text from the actions tool, e.g. 'move 1 0', 'climb 1 -1', 'mine 1 -1', 'attack 4', 'play aim', 'play brace', 'play jab 4', 'play harpoon 10', 'play patch 2', 'play surge', 'play trap 2 -1', 'play leap 2 -1', 'salvage', 'search', 'absorb', 'repair', 'mutate hide', 'extract', 'escape' or 'end_turn'. 'play leap <q> <r>' (1 AP, a card of the mech upgrade springs) jumps to a free seen hex exactly 2 hexes away, not a rock and not a ridge; the hex between does not matter. 'repair' (2 AP) restores up to 4 HP to the active unit itself (a mechanic: up to 6 HP); it is legal only below max HP and with no awake enemy in sight within 6 hexes of the unit. 'mutate <key>' (0 AP) chooses a bonus from the open mutation offer of the active unit, and 'mutate <key> <unit id>' (0 AP, e.g. 'mutate hide 2') from the offer of another squad unit on the map, in any squad turn. 'salvage' (1 AP) on a wreck (W) that is not salvaged discards the hand and gives 2 cards of the wreck and +2 squad minerals. 'search' (1 AP) on a supply cache (C) that is not searched gives 3 uses of its one-use item (surge or trap; not in the hand) or its perk (boiler or barrel), and +4 HP (up to the max HP). Only the unit that searches can play the item, and each play removes 1 use: 'play surge': this unit gets 2 AP (net +1 AP after the cost) in this turn, and 'play trap <q> <r>' places a steam trap on an adjacent passable hex without a unit and without a trap: an enemy that moves onto it or next to it takes 6 damage and its turn ends. 'absorb' (1 AP) on a full blight pod (*) gives this unit +3 mutation for this expedition and the squad +1 bio material: it gives power (an earlier mutation level) and costs time (the unit turns into an enemy earlier). 'go <q> <r>' (not listed) repeats moves toward a hex of the map, seen or unseen (for example toward the APEX SIGN), along the shortest path around known rock, known ridges and units in sight, up to the unit's AP. It treats unseen hexes as free and takes a new path when new ground blocks the way. It stops early when an enemy comes into sight or wakes, when the apex starts hunting, or when the target turns out to be rock or a ridge. 'march <q> <r>' (not listed) is go for the whole squad in one action: each unit walks toward the hex in its own turn, for up to 3 rounds, so it costs rounds and mutation time. It works only with no enemy in sight, no unstable unit, no open offer of the active unit and a way that known rock and known ridges do not close, and it stops at each important event (not for old tracks when the squad knows a track already); the result names the reasons. A batch always stops after a march. 'mine <q> <r>' costs 1 AP and breaks an adjacent rock into scrub (passable, cover) for +1 squad mineral. 'extract' (0 AP) on a landing-zone hex (L) takes the unit off the map for good; the expedition ends when no squad unit is left on the map (VICTORY only when the apex is dead and at least 1 unit extracted). 'escape' (1 AP, only with the escape device from the ship, on any hex) takes the unit off the map at once: the device is used, the pilot and the mech come back, but an escape carries no materials and does not count for VICTORY. An attack reaches enemies within the unit's range (it comes from the mech, 1 = adjacent only); jab is adjacent only; harpoon reaches 3 hexes. An action that uses the unit's last AP ends its turn automatically (unplayed cards are discarded if an awake enemy in sight is 6 hexes or less from it), so end_turn is only needed with AP left. Enemy turns run automatically after end_turn or after such an automatic end; the result gives the RESULT texts, then every other event, then the new state in a short form without the rules (call observe for the rules), then the legal actions for the next step (LEGAL ACTIONS for <name> [id] ...). In an expedition, a call that is rejected before any action was done changes nothing and returns only the reason and one line with the legal action texts ('Nothing changed. Legal now for ...'); call the actions tool for the details. A partial batch returns the state and the full list, and a rejection on the ship returns the list of ship actions. After the end of an expedition the result shows the ship and the ship actions.",
            "inputSchema": {
                "type": "object",
                "properties": { "action": { "type": "string", "description": "Action text, or up to 6 action texts separated by ';' (e.g. 'go 0 5; go 1 4'). On the ship: 'analyse <minerals|bio|apex>', 'research <plating|lens|piston|piercer|escape|springs|seismograph>', 'fit <plating|lens|piston|piercer|escape|springs> <unit id>' (unit id 1, 2 or 3), 'buy <strider|bulwark|tinker|rampart|ripper> <unit id>', 'hire <agna|corvin|sabeth> <unit id>', 'select <rustmoor|fumefen|ironreach>' or 'launch'. In an expedition: 'move <q> <r>' (absolute target hex), 'go <q> <r>' (absolute hex, seen or unseen, not a known rock or ridge; repeated moves up to the unit's AP), 'march <q> <r>' (the same kind of hex; the whole squad walks there for up to 3 rounds, only with no enemy in sight), 'climb <q> <r>' (absolute hex of an adjacent ridge, e.g. 'climb 1 -1'), 'mine <q> <r>' (absolute hex of an adjacent rock; 1 AP, it becomes scrub, +1 mineral), 'flank <q> <r>' (absolute hex exactly 2 steps away, free, no rock or ridge, next to an enemy that another squad unit stands next to; 1 AP, squad only, dashes through a free hex), 'attack <unit id>' (an enemy within the unit's range), 'play aim' (a target now: 3 or more AP and an attack target, or 2 or more AP and a target for a jab or harpoon in the hand),'play brace', 'play jab <unit id>' (an adjacent enemy), 'play harpoon <unit id>' (an enemy in sight within 3 hexes), 'play patch <unit id>' (this unit or an adjacent squad unit that has lost HP), 'play leap <q> <r>' (absolute hex exactly 2 steps away, seen, free, no rock or ridge; the hex between does not matter), 'play surge' (one-use item: this unit gets 2 AP (net +1 AP after the cost) in this turn), 'play trap <q> <r>' (one-use item: a steam trap on this absolute hex, adjacent and passable, without a unit and without a trap), 'salvage' (on a wreck that is not salvaged; 1 AP), 'search' (on a supply cache that is not searched; 1 AP), 'absorb' (on a full blight pod; 1 AP, +3 mutation for this unit), 'repair' (the active unit restores up to 4 HP to itself, a mechanic up to 6 HP; 2 AP, below max HP, no awake enemy in sight within 6 hexes), 'mutate <key>' (a key of the active unit's offer: hide, claw, eye, plates, heart or regrow; 0 AP), 'mutate <key> <unit id>' (the same for the offer of another squad unit), 'extract' (on a landing-zone hex), 'escape' (only with the escape device, on any hex; 1 AP, one use) or 'end_turn'." } },
                "required": ["action"]
            }
        },
        {
            "name": "log",
            "description": "Show the last events of the campaign, each with its round ('[round 3]') or with '[ship]'.",
            "inputSchema": {
                "type": "object",
                "properties": { "n": { "type": "integer", "description": "Number of events (default 20)." } }
            }
        }
    ])
}

fn main() {
    let mut seed: u64 = 1;
    let mut log_path: Option<String> = None;
    let mut max_calls: u64 = u64::MAX;
    let mut max_actions: u64 = u64::MAX;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" => seed = args.next().and_then(|v| v.parse().ok()).expect("--seed needs a number"),
            "--log" => log_path = Some(args.next().expect("--log needs a path")),
            "--max-calls" => max_calls = args.next().and_then(|v| v.parse().ok()).expect("--max-calls needs a number"),
            "--max-actions" => max_actions = args.next().and_then(|v| v.parse().ok()).expect("--max-actions needs a number"),
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }

    let log = log_path.map(|p| {
        if let Some(dir) = Path::new(&p).parent() {
            std::fs::create_dir_all(dir).expect("create log folder");
        }
        OpenOptions::new().create(true).append(true).open(&p).expect("open log file")
    });

    let mut session = Session {
        campaign: Campaign::new(seed),
        log,
        calls: 0,
        actions: 0,
        max_calls,
        max_actions,
        game_overs_logged: 0,
    };
    let events = session.event_texts(0);
    session.write_log(json!({ "type": "start", "seed": seed, "events": events }));

    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => session.handle(&msg),
            Err(e) => Some(json!({
                "jsonrpc": "2.0", "id": null,
                "error": { "code": -32700, "message": format!("parse error: {e}") }
            })),
        };
        if let Some(r) = response
            && writeln!(out, "{r}").and_then(|_| out.flush()).is_err()
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::{Hex, Planet};
    use brassblight_core::game::{MUTATION_PER_ROUND_AFTER, REPAIR_AP, REPAIR_HP, TURN_LIMIT};

    /// A new session on the ship.
    fn ship_session(seed: u64) -> Session {
        Session {
            campaign: Campaign::new(seed),
            log: None,
            calls: 0,
            actions: 0,
            max_calls: u64::MAX,
            max_actions: u64::MAX,
            game_overs_logged: 0,
        }
    }

    /// A session in expedition 1 without upgrades. The launch does not count as a call or an action.
    fn session(seed: u64) -> Session {
        let mut s = ship_session(seed);
        s.campaign.act_text("launch").expect("launch");
        s
    }

    impl Session {
        /// The running expedition.
        fn game(&self) -> &Game {
            self.campaign.expedition().expect("an expedition")
        }

        /// True when the campaign is on the ship.
        fn on_ship(&self) -> bool {
            self.campaign.expedition().is_none()
        }
    }

    fn act(s: &mut Session, action: &str) -> (String, bool) {
        s.call("act", &json!({ "action": action }))
    }

    #[test]
    fn first_observe_shows_opening_events() {
        let mut s = session(1);
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error);
        assert!(text.starts_with("RECENT EVENTS (last 15; use the log tool for more)\n"), "{text}");
        assert!(text.contains("[round 0] The squad lands on the planet"), "{text}");
        assert!(text.contains("Destroy the Brassback and extract at the landing zone.\n"), "{text}");
        // Blightling a (speed 6) had its turn before Ada, but it is dormant and out of sight.
        assert!(!text.contains("Blightling a's turn"), "{text}");
        assert!(text.contains("[round 1] Round 1: Ada's turn (3 AP)."), "{text}");
        // The events come before the state, and the state is still complete.
        let events_at = text.find("Round 1: Ada's turn").unwrap();
        assert!(events_at < text.find("ROUND 1 | active unit: Ada").unwrap());
        assert!(text.contains("RULES: "));
        assert!(text.contains("\nJSON STATE\n"));
    }

    #[test]
    fn observe_shows_at_most_15_events() {
        let mut s = session(1);
        for _ in 0..6 {
            act(&mut s, "end_turn");
        }
        assert!(s.game().events().len() > RECENT_EVENTS);
        let (text, _) = s.call("observe", &json!({}));
        let section = text.split("\n\n").next().unwrap();
        assert_eq!(section.lines().count(), 1 + RECENT_EVENTS, "{section}");
        let last = s.game().events().last().unwrap();
        assert!(section.ends_with(&format!("  [round {}] {}", last.round, last.text)), "{section}");
    }

    #[test]
    fn rejected_attack_gives_reason() {
        let mut s = session(1);
        // Two moves leave Ada with 1 AP.
        for _ in 0..2 {
            let mv = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
            let (_, is_error) = act(&mut s, &mv.action);
            assert!(!is_error);
        }
        // Blightling c is out of sight: the same reason as an unknown id, nothing about where it is.
        let (text, is_error) = act(&mut s, "attack 6");
        assert!(is_error);
        let first_line = text.lines().next().unwrap();
        assert_eq!(first_line, "ERROR: 'attack 6' is not a legal action now: no living unit in sight has id 6.");
        // A squad unit as target: that reason alone.
        let (text, is_error) = act(&mut s, "attack 2");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'attack 2' is not a legal action now: Brask [2] is on your side."), "{text}");
    }

    /// The `LEGAL ACTIONS` part of a tool output, from its header to the end.
    fn legal_list(text: &str) -> &str {
        let at = text.find("LEGAL ACTIONS for ").unwrap_or_else(|| panic!("no legal actions list: {text}"));
        &text[at..]
    }

    #[test]
    fn act_output_lists_next_legal_actions() {
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error);
        assert!(text.contains("LEGAL ACTIONS for"), "{text}");
        // The list comes after the result and the state, and is for the next active unit, Cog.
        assert!(text.find("RESULT: ").unwrap() < text.find("LEGAL ACTIONS for").unwrap());
        assert!(text.find("\nUNITS\n").unwrap() < text.find("LEGAL ACTIONS for").unwrap());
        let list = legal_list(&text);
        assert!(list.starts_with("LEGAL ACTIONS for Cog [3], AP 3/3 "), "{list}");
        assert!(list.contains("\n  end_turn "), "{list}");
        // The same list as the actions tool gives.
        let (actions, _) = s.call("actions", &json!({}));
        assert_eq!(list, actions);
        assert!(actions.starts_with("LEGAL ACTIONS for Cog [3]"), "{actions}");

        // Card plays are listed and can be done.
        let (mut s, name) = active_with_card("brace");
        let label = s.game().active_label().unwrap();
        let (text, is_error) = act(&mut s, "play brace");
        assert!(!is_error, "{text}");
        assert!(text.contains(&format!("{name} plays Brace")), "{text}");
        assert!(legal_list(&text).starts_with(&format!("LEGAL ACTIONS for {label}, AP 2/3 ")), "{text}");
    }

    /// Checks a short rejection: the error, then as the last line all legal action texts for `unit` (for example
    /// `Ada [1], AP 3/3`), and no list with descriptions, no events and no state.
    fn assert_short_rejection(s: &Session, text: &str, unit: &str) {
        let actions: Vec<String> = s.game().legal_actions().into_iter().map(|a| a.action).collect();
        let legal = format!("Nothing changed. Legal now for {unit}: {} (details: actions).", actions.join(", "));
        assert_eq!(text.lines().last(), Some(legal.as_str()), "{text}");
        for part in ["LEGAL ACTIONS", "Call the actions tool", "EVENTS (", "\nUNITS", "\nMAP ("] {
            assert!(!text.contains(part), "{part}: {text}");
        }
    }

    #[test]
    fn a_rejection_names_the_legal_actions_in_one_line() {
        let mut s = session(1);
        let before = s.campaign.snapshot();
        let events = s.campaign.events().len();
        for bad in ["attack 99", "fly 1 2", "play fly", "play jab", "repair", "go 99 99", "fly 1 2; end_turn"] {
            let (text, is_error) = act(&mut s, bad);
            assert!(is_error, "{bad}");
            assert!(text.contains("ERROR: "), "{text}");
            assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
            assert!(text.contains(", extract, end_turn (details: actions)."), "{text}");
        }
        // No action text, and an empty one.
        let (text, is_error) = s.call("act", &json!({}));
        assert!(is_error && text.starts_with("Missing argument 'action'.\n"), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
        let (text, is_error) = act(&mut s, " ; ");
        assert!(is_error && text.starts_with("ERROR: the 'action' text is empty.\n"), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
        // Nothing changed.
        assert_eq!((s.campaign.snapshot(), s.campaign.events().len()), (before, events));
        // The texts for players do not promise the full list.
        assert!(INSTRUCTIONS.contains("'Nothing changed. Legal now for Ada [1], AP 3/3: ...'"));
        assert!(!INSTRUCTIONS.contains("also after a rejected action"));
        assert!(tool_description("act").contains("'Nothing changed. Legal now for ...'"));
        assert!(!tool_description("act").contains("the same list"));
    }

    /// The EVENTS section of an `act` result, or an empty text.
    fn events_section(text: &str) -> &str {
        text.split("\n\n").nth(1).filter(|t| t.starts_with("EVENTS (")).unwrap_or_default()
    }

    #[test]
    fn events_do_not_repeat_the_results() {
        let (mut s, path) = session_with_log(1, "slice28-events");
        // This card (Ada holds it on seed 1) has no other event: no section.
        let (text, is_error) = act(&mut s, "play brace");
        assert!(!is_error, "{text}");
        let result = text.lines().next().unwrap().strip_prefix("RESULT: ").unwrap();
        assert_eq!(text.matches(result).count(), 1, "{text}");
        assert_eq!(events_section(&text), "", "{text}");
        assert!(!text.contains("EVENTS (") && text.contains("\n\nROUND 1 | "), "{text}");
        // The other events of an end_turn still show.
        let (text, _) = act(&mut s, "end_turn");
        let result = text.lines().next().unwrap().strip_prefix("RESULT: ").unwrap();
        assert_eq!(text.matches(result).count(), 1, "{text}");
        assert!(events_section(&text).contains("] Round 1: Cog's turn (3 AP)."), "{text}");
        // One event for each result of a batch.
        let first = s.campaign.events().len();
        let (text, _) = act(&mut s, "end_turn; end_turn");
        let shown = events_section(&text).lines().count() - 1;
        assert_eq!(shown, s.campaign.events().len() - first - 2, "{text}");
        assert!(!events_section(&text).contains(" ends the turn ("), "{text}");
        // The log file and the log tool still have all events.
        let lines = act_lines(&path);
        let _ = std::fs::remove_file(path);
        assert!(lines.iter().all(|l| l["events"].as_array().unwrap().contains(&l["result"])), "{lines:?}");
        assert!(s.call("log", &json!({ "n": 100 })).0.contains(" Ada ends the turn ("));
    }

    /// An action that leaves the turn open at 0 AP: the OPEN TURN note is only in the result, and the event is not
    /// repeated.
    #[test]
    fn events_do_not_repeat_a_result_with_an_open_turn_note() {
        let mut s = session(1);
        let away = go_three_steps(1, &[]);
        act(&mut s, &away);
        act(&mut s, "end_turn; end_turn");
        let (text, _) = act(&mut s, "go 0 0");
        assert!(text.lines().next().unwrap().contains(" OPEN TURN: "), "{text}");
        assert_eq!(text.matches("Ada goes toward (0, 0): ").count(), 1, "{text}");
    }

    #[test]
    fn enemy_events_still_show() {
        // Everybody waits until an enemy attacks in the enemy turns after an end_turn.
        let mut s = session(1);
        for _ in 0..120 {
            let first = s.campaign.events().len();
            let (text, _) = act(&mut s, "end_turn");
            let attack = s.campaign.events()[first..].iter().find(|e| {
                ["Blightling ", "Spitter ", "Brassback ", "Turned "].iter().any(|name| e.text.starts_with(name))
                    && e.text.contains(" attacks ")
            });
            if let Some(event) = attack {
                assert!(events_section(&text).contains(&event.text), "{}: {text}", event.text);
                return;
            }
            assert!(!s.on_ship(), "no enemy attacked");
        }
        panic!("no enemy attacked");
    }

    /// The description of the MCP tool `name`.
    fn tool_description(name: &str) -> String {
        let tools = tools();
        let tool = tools.as_array().unwrap().iter().find(|t| t["name"] == name).expect("tool");
        tool["description"].as_str().unwrap().to_string()
    }

    #[test]
    fn tools_mention_climb() {
        // The four tool names stay as they are.
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);

        let act_desc = tool_description("act");
        assert!(act_desc.contains("climb"), "{act_desc}");
        assert!(act_desc.contains("'climb 1 -1'"), "{act_desc}");
        assert!(tool_description("actions").contains("'climb 1 -1'"));
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'climb <q> <r>'"), "{arg}");

        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("'climb 1 -1'"), "{instructions}");
    }

    #[test]
    fn tools_mention_range() {
        // No fixed range for a pilot: the range comes from the mech.
        let from_mech = "it comes from the mech";
        let act_desc = tool_description("act");
        assert!(act_desc.contains("range"), "{act_desc}");
        assert!(act_desc.contains(from_mech), "{act_desc}");
        assert!(act_desc.contains("jab is adjacent only"), "{act_desc}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("within the unit's range"), "{actions_desc}");
        assert!(actions_desc.contains(from_mech), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'attack <unit id>' (an enemy within the unit's range)"), "{arg}");

        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("within the unit's range"), "{instructions}");
        assert!(instructions.contains(from_mech) && !instructions.contains("others 1"), "{instructions}");
        assert!(instructions.contains("Jab is adjacent only"), "{instructions}");

        // observe shows the range of each unit and the distance rule.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("  range 4"), "{text}");
        assert!(text.contains("distance -10 per hex beyond the first"), "{text}");
        assert!(text.contains("\"range\":4"), "{text}");
    }

    #[test]
    fn tools_mention_mine() {
        let act_desc = tool_description("act");
        assert!(act_desc.contains("mine"), "{act_desc}");
        assert!(act_desc.contains("'mine <q> <r>' costs 1 AP"), "{act_desc}");
        assert!(act_desc.contains("'mine 1 -1'"), "{act_desc}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("'mine <q> <r>', 1 AP"), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'mine <q> <r>' (absolute hex of an adjacent rock"), "{arg}");

        let mut s = session(8);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("'mine <q> <r>' (1 AP"), "{instructions}");
        assert!(instructions.contains("+1 mineral"), "{instructions}");

        // observe shows the minerals as text and JSON.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("SQUAD MATERIALS: minerals 0, bio material 0, apex parts 0 ("), "{text}");
        assert!(text.contains("\"minerals\":0"), "{text}");
        assert!(text.contains("mine = 1 AP"), "{text}");

        // The landing zone is plain, so Ada first steps next to a rock: the first seed where one
        // of her moves ends next to a visible rock.
        let (mut s, step, rock) = (1..=50)
            .find_map(|seed| {
                let s = session(seed);
                let snap = s.game().snapshot();
                let rocks: Vec<Hex> = snap["tiles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|t| t["terrain"] == "rock")
                    .map(|t| Hex::new(t["q"].as_i64().unwrap() as i32, t["r"].as_i64().unwrap() as i32))
                    .collect();
                let found = s
                    .game()
                    .legal_actions()
                    .iter()
                    .filter_map(|a| match Action::parse(&a.action) {
                        Ok(Action::Move { to }) => Some(to),
                        _ => None,
                    })
                    .find_map(|to| to.neighbors().into_iter().find(|n| rocks.contains(n)).map(|r| (to, r)));
                found.map(|(to, r)| (s, to, r))
            })
            .expect("a seed with a rock next to one of Ada's moves");
        let (text, is_error) = act(&mut s, &format!("move {} {}", step.q, step.r));
        assert!(!is_error, "{text}");
        let mine = format!("mine {} {}", rock.q, rock.r);
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.contains(&format!("\n  {mine} ")), "{list}");
        let (text, is_error) = act(&mut s, &mine);
        assert!(!is_error, "{text}");
        assert!(
            text.starts_with(&format!(
                "RESULT: Ada mines the rock at {rock}: it breaks into scrub (passable, cover -25). Squad minerals: 1. \
                 AP left: 1."
            )),
            "{text}"
        );
        assert!(!text.contains("rubble"), "{text}");
        assert!(text.contains("SQUAD MATERIALS: minerals 1, bio material 0, apex parts 0\n"), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 1/3 "), "{text}");

        // A mine without coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "mine");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'mine' needs two coordinates. Use 'mine <q> <r>'"), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 1/3");
    }

    #[test]
    fn tools_mention_flank() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("flank <q> <r>"), "{instructions}");
        assert!(instructions.contains("'flank <q> <r>' (1 AP, squad only) dashes exactly 2 hexes"), "{instructions}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("flank <q> <r>"), "{actions_desc}");
        assert!(actions_desc.contains("('flank <q> <r>', 1 AP, squad only: dash exactly 2 hexes"), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("flank <q> <r>"), "{arg}");
        assert!(arg.contains("'flank <q> <r>' (absolute hex exactly 2 steps away"), "{arg}");

        // A flank without coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "flank");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'flank' needs two coordinates"), "{text}");
        assert!(text.starts_with("ERROR: 'flank' needs two coordinates. Use 'flank <q> <r>'"), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
    }

    #[test]
    fn instructions_mention_discard() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("discard"), "{instructions}");
        assert!(instructions.contains("unplayed cards are discarded at the end of its turn"), "{instructions}");
        assert!(instructions.contains("with no awake enemy in sight within 6 hexes the unit keeps them and only tops up to 2"), "{instructions}");
        assert!(instructions.contains("a dormant enemy and a roaming apex are not awake"), "{instructions}");

        // No enemy in sight: the end_turn event list shows the kept hand; the result line stays the same.
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error);
        assert!(text.starts_with("RESULT: Ada ends the turn (3 AP unused, lost).\n"), "{text}");
        assert!(text.contains("] Ada keeps the unplayed hand (no awake enemy in sight within 6 hexes): "), "{text}");
        assert!(!text.contains("discards the unplayed hand"), "{text}");
    }

    #[test]
    fn observe_shows_height_rules() {
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nHIT CHANCE: base 75; "), "{text}");
        assert!(text.contains("^ ridge (high ground, enter with climb)"), "{text}");
        assert!(text.contains("at (0, 0)   on plain  HP"), "{text}");
        assert!(text.contains("\"terrain\":\"plain\""), "{text}");

        // A climb without both coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "climb 1");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'climb 1' needs two coordinates. Use 'climb <q> <r>'"), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
    }

    #[test]
    fn tools_mention_threats() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("THREATS"), "{instructions}");
        let observe_desc = tool_description("observe");
        assert!(observe_desc.contains("THREATS"), "{observe_desc}");

        // observe on a new session shows the THREATS section as text and the threats as JSON.
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error);
        assert!(text.contains("THREATS ("), "{text}");
        assert!(text.contains("\"threats\":["), "{text}");
        // The section comes after the minerals and before the map.
        let threats = text.find("\nTHREATS (").unwrap();
        assert!(text.find("SQUAD MATERIALS: ").unwrap() < threats);
        assert!(threats < text.find("\nMAP (").unwrap());
    }

    #[test]
    fn a_retreat_returns_to_the_ship_and_a_second_launch_works() {
        // The whole squad extracts at once, without kills: a retreat.
        let mut s = session(1);
        let mut last = String::new();
        for _ in 0..3 {
            last = act(&mut s, "extract").0;
        }
        assert!(s.on_ship());
        assert_eq!(s.campaign.reports()[0].outcome, brassblight_core::Outcome::Retreat);
        assert!(last.contains("] RETREAT: 3 squad units extracted"), "{last}");
        assert!(last.contains("\nLAST EXPEDITION: number 1, RETREAT in round 1: "), "{last}");
        // The result ends with the ship actions, not with the actions of a unit.
        assert!(!last.contains("LEGAL ACTIONS"), "{last}");
        let (list, _) = s.call("actions", &json!({}));
        assert!(last.ends_with(&list) && list.starts_with("SHIP ACTIONS "), "{last}");
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(is_error && text.starts_with("ERROR: 'end_turn' is an expedition action"), "{text}");
        let (text, is_error) = act(&mut s, "launch");
        assert!(!is_error, "{text}");
        let start = "RESULT: Expedition 2 starts: Ada, Brask, Cog leave the ship. Planet: Rustmoor. Apex: Brassback.\n";
        assert!(text.starts_with(start), "{text}");
        assert!(text.contains("\nROUND 1 | active unit: Ada [1] | AP 3/3 "), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 3/3 "), "{text}");
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nEXPEDITION 2 | SHIP STOCK: minerals 4, bio material 2, apex parts 0\nROUND 1 "), "{text}");
        assert_ne!(s.game().seed(), 1);
    }

    #[test]
    fn observe_shows_fog_landing_zone_and_enemy_count() {
        let mut s = session(1);
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error);
        // Six Blightlings, two Spitters and the Brassback.
        let line = "\nENEMIES: 9 remain (goal: destroy the Brassback, then extract) | in sight: 0 | extracted: none\n";
        assert!(text.contains(line), "{text}");
        assert!(
            text.contains(
                "ROUND 1 | active unit: Ada [1] | AP 3/3 | piles: draw 4, discard 0 | KILLS 0 | APEX roaming | BLIGHT 0/15 \
                 (starts to rise in round 6, then rises each round; mutation of a squad unit = blight + 2 per own kill + 3 per \
                 absorbed pod; a unit turns into an enemy at mutation 15)\n"
            ),
            "{text}"
        );
        assert!(text.contains("\nBLIGHT: a squad-wide level"), "{text}");
        assert!(text.contains("\nFog: remembered hexes"), "{text}");
        assert!(text.contains("L landing zone"), "{text}");
        assert!(text.contains("\nVISION: "), "{text}");
        assert!(text.contains("\nDORMANT: "), "{text}");
        assert!(text.contains("unknown enemy"), "{text}");
        // The text map: radius 12 (25 rows), the landing zone around the squad.
        let rows: Vec<&str> = text.lines().filter(|l| l.starts_with("  r=")).collect();
        assert_eq!(rows.len(), 25);
        assert!(rows.iter().all(|r| r.len() <= 80), "{rows:?}");
        let r0 = rows.iter().find(|r| r.starts_with("  r=  0 |")).unwrap();
        assert!(r0.contains("L 1 2 L"), "{r0}");
        // JSON: fog per tile, the landing zone, the enemy count; no enemy in the unit list.
        let json: Value = serde_json::from_str(text.split("\nJSON STATE\n").nth(1).unwrap()).unwrap();
        let tiles = json["tiles"].as_array().unwrap();
        assert_eq!(tiles.len() as u64 + json["unseen_tiles"].as_u64().unwrap(), 469);
        assert!(tiles.iter().all(|t| t["visibility"] != "unseen" && t["terrain"].is_string()));
        assert!(tiles.iter().any(|t| t["visibility"] == "visible" && t["terrain"].is_string()));
        assert_eq!(tiles.iter().filter(|t| t["landing"] == true).count(), 12);
        assert_eq!(json["enemies_remaining"], 9);
        assert!(json.get("kills_required").is_none());
        assert_eq!(json["blight"], json!({ "level": 0, "limit": 15, "rounds_left": 19 }));
        assert_eq!(json["units"].as_array().unwrap().len(), 3);
        // The actions header shows the piles of the active unit, and extract is listed.
        let (list, _) = s.call("actions", &json!({}));
        assert!(
            list.starts_with(
                "LEGAL ACTIONS for Ada [1], AP 3/3 (pass the 'action' text to the act tool; coordinates are absolute) | \
                 piles: draw 4, discard 0 | ALSO: go q r, march q r (no enemy in sight), extract (on L); batch: act \
                 \"go 0 5; go 1 4\" (max 6)\n"
            ),
            "{list}"
        );
        assert_eq!(list.matches("absolute").count(), 1, "{list}");
        assert!(ALSO_AVAILABLE.contains(&format!("(max {MAX_BATCH})")));
        // No enemy in sight: no HAND NOTE and no NOTE.
        assert!(!list.contains("NOTE: "), "{list}");
        assert!(list.contains("\n  extract "), "{list}");
    }

    /// The target hex of a `move` action text.
    fn move_target(action: &str) -> Option<Hex> {
        match Action::parse(action) {
            Ok(Action::Move { to }) => Some(to),
            _ => None,
        }
    }

    #[test]
    fn scripted_session_walks_out_returns_and_extracts() {
        let mut s = session(1);
        let origin = Hex::new(0, 0);
        let listed = |s: &Session, action: &str| s.game().legal_actions().iter().any(|a| a.action == action);
        // Round 1: Ada walks away from the landing zone (the move that ends farthest from (0, 0));
        // her third move ends her turn. Cog and Brask wait.
        for _ in 0..3 {
            let to = s
                .game()
                .legal_actions()
                .iter()
                .filter_map(|a| move_target(&a.action))
                .min_by_key(|to| std::cmp::Reverse(to.distance(origin)))
                .expect("a move");
            let (text, is_error) = act(&mut s, &format!("move {} {}", to.q, to.r));
            assert!(!is_error, "{text}");
        }
        let mut ada_round = 0;
        for _ in 0..2 {
            let (text, is_error) = act(&mut s, "end_turn");
            assert!(!is_error, "{text}");
        }
        assert_eq!(s.game().active_label().as_deref(), Some("Ada [1]"));
        assert_eq!(s.game().round(), 2);
        // Off the landing zone: no extract, and a rejection with the reason.
        assert!(!listed(&s, "extract"));
        let (text, is_error) = act(&mut s, "extract");
        assert!(is_error);
        assert!(text.contains("is not on the landing zone"), "{text}");
        // Back toward (0, 0) until extract is listed.
        for _ in 0..20 {
            if listed(&s, "extract") && s.game().active_label().as_deref() == Some("Ada [1]") {
                break;
            }
            let action = if s.game().active_label().as_deref() == Some("Ada [1]") {
                let to = s
                    .game()
                    .legal_actions()
                    .iter()
                    .filter_map(|a| move_target(&a.action))
                    .min_by_key(|to| to.distance(origin))
                    .expect("a move");
                format!("move {} {}", to.q, to.r)
            } else {
                "end_turn".to_string()
            };
            let (text, is_error) = act(&mut s, &action);
            assert!(!is_error, "{text}");
            ada_round = s.game().round();
        }
        assert!(listed(&s, "extract"), "Ada is back on the landing zone");
        let (text, is_error) = act(&mut s, "extract");
        assert!(!is_error, "{text}");
        assert!(text.starts_with("RESULT: Ada extracts at "), "{text}");
        assert!(text.contains("| extracted: Ada\n"), "{text}");
        assert!(!text.contains("  [1] Ada"), "{text}");
        // Cog and Brask never left the landing zone: they extract too. No kills: a retreat.
        let (text, _) = act(&mut s, "extract");
        assert!(text.starts_with("RESULT: Cog extracts at "), "{text}");
        let (text, _) = act(&mut s, "extract");
        assert!(text.starts_with("RESULT: Brask extracts at "), "{text}");
        assert!(text.contains("] RETREAT: 3 squad units extracted"), "{text}");
        assert!(ada_round >= 2);
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\"outcome\":\"retreat\""), "{text}");
        assert!(text.contains("\"extracted\":[\"Ada\",\"Brask\",\"Cog\"]"), "{text}");
    }

    /// The `(q, r)` of a JSON tile.
    fn tile_hex(t: &Value) -> Hex {
        Hex::new(t["q"].as_i64().unwrap() as i32, t["r"].as_i64().unwrap() as i32)
    }

    #[test]
    fn scripted_session_goes_out_and_back_then_extracts() {
        let mut s = session(1);
        let origin = Hex::new(0, 0);
        let instructions = INSTRUCTIONS;
        assert!(instructions.contains("'go <q> <r>' walks the active unit toward a hex of the map, seen or unseen"), "{instructions}");
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.lines().next().unwrap().contains("ALSO: go q r, march q r"), "{list}");
        assert!(!list.contains("\n  go "), "{list}");

        // Ada goes to a visible plain or scrub hex 3 steps from (0, 0): the first one the walk reaches.
        let snap = s.game().snapshot();
        let targets: Vec<Hex> = snap["tiles"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["visibility"] == "visible" && (t["terrain"] == "plain" || t["terrain"] == "scrub"))
            .map(tile_hex)
            .filter(|h| h.distance(origin) == 3)
            .collect();
        let (text, to) = targets
            .iter()
            .find_map(|to| {
                let (text, is_error) = act(&mut s, &format!("go {} {}", to.q, to.r));
                (!is_error && text.contains(&format!("Stopped: reached {to}"))).then_some((text, *to))
            })
            .expect("a known hex 3 steps away that go reaches");
        assert!(text.starts_with(&format!("RESULT: Ada goes toward {to}: 3 steps, now at {to}, AP left: 0.")), "{text}");
        // The events of all steps, in order, then the automatic end of the turn.
        let events = text.split("\n\n").nth(1).expect("an EVENTS section");
        assert_eq!(events.matches("] Ada moves to ").count(), 3, "{events}");
        assert!(events.rfind("] Ada moves to ").unwrap() < events.find("] Ada ends the turn").unwrap(), "{events}");
        assert!(!events.contains("] Ada goes toward "), "the result is not repeated: {events}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Cog [3]"), "{text}");

        // Cog and Brask wait; next round Ada goes back to (0, 0), then the whole squad extracts.
        for _ in 0..2 {
            assert!(!act(&mut s, "end_turn").1);
        }
        assert_eq!((s.game().active_label().as_deref(), s.game().round()), (Some("Ada [1]"), 2));
        let (text, is_error) = act(&mut s, "go 0 0");
        assert!(!is_error, "{text}");
        assert!(text.starts_with("RESULT: Ada goes toward (0, 0): 3 steps, now at (0, 0), AP left: 0."), "{text}");
        // She came to the landing zone with her last AP: she can still extract in this turn.
        let list = legal_list(&text);
        assert!(list.starts_with("LEGAL ACTIONS for Ada [1], AP 0/3 "), "{list}");
        assert!(list.contains("\n  extract ") && list.contains("\n  end_turn "), "{list}");
        let mut last = String::new();
        for name in ["Ada", "Cog", "Brask"] {
            let (text, is_error) = act(&mut s, "extract");
            assert!(!is_error && text.starts_with(&format!("RESULT: {name} extracts at ")), "{text}");
            last = text;
        }
        assert!(last.contains("] RETREAT: 3 squad units extracted"), "{last}");
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\"extracted\":[\"Ada\",\"Brask\",\"Cog\"]"), "{text}");
    }

    #[test]
    fn observe_shows_signs() {
        // Many seeds have a Spitter 6 hexes from a squad unit, so with a sign at the start. This is a seed without one.
        let mut s = (1..=20).map(session).find(|s| s.game().snapshot()["signs"] == json!([])).expect("no sign at the start");
        let seed = s.game().seed();
        let (text, _) = s.call("observe", &json!({}));
        assert!(!text.contains("\nSIGNS: "), "{text}");
        // Ada scouts 3 hexes in one of the six directions until a sign appears.
        let found = brassblight_core::hex::DIRECTIONS.iter().find_map(|d| {
            let mut s = session(seed);
            let (_, is_error) = act(&mut s, &format!("go {} {}", 3 * d.q, 3 * d.r));
            let signs = s.game().snapshot()["signs"].as_array().unwrap().clone();
            (!is_error && !signs.is_empty()).then_some(s)
        });
        let mut s = found.expect("a sign after Ada scouts 3 hexes in some direction");
        let (text, _) = s.call("observe", &json!({}));
        let line = text.lines().find(|l| l.starts_with("SIGNS: ")).expect("a SIGNS line");
        assert!(line.contains(" senses movement to the "), "{line}");
        assert!(!line.contains("7-9"), "{line}");
        assert!(!line.contains("Blightling") && !line.contains("Spitter"), "{line}");
        // One part per sign; '(N hidden)' only on merged signs.
        let signs = s.game().snapshot()["signs"].as_array().unwrap().clone();
        let parts: Vec<&str> = line["SIGNS: ".len()..].split("; ").collect();
        assert_eq!(parts.len(), signs.len(), "{line}");
        for (part, sign) in parts.iter().zip(&signs) {
            let n = sign["count"].as_u64().unwrap();
            assert!(n >= 1, "{sign}");
            if n >= 2 {
                assert!(part.ends_with(&format!(" hexes away ({n} hidden)")), "{part}");
            } else {
                assert!(part.ends_with(" hexes away"), "{part}");
            }
        }
        assert!(text.contains("\"signs\":[{"), "{text}");
        assert!(text.contains("\"count\":"), "{text}");
        // The rule is explained in observe and in the instructions.
        assert!(text.contains("\nSENSING: "), "{text}");
        assert!(INSTRUCTIONS.contains("The SIGNS line shows signs of hidden enemies within 6 hexes"));
        assert!(INSTRUCTIONS.contains("'(N hidden)'"));
        assert!(INSTRUCTIONS.contains("BLIGHT"));
        assert!(tool_description("observe").contains("SIGNS"));
    }

    #[test]
    fn actions_list_warns_about_cards_and_ap() {
        // Each squad unit walks away from the landing zone until an enemy is in sight; then the
        // list ends with the notes.
        for seed in 1..=20 {
            let mut s = session(seed);
            for _ in 0..40 {
                if s.on_ship() {
                    break;
                }
                let snap = s.game().snapshot();
                let enemy_in_sight = snap["units"].as_array().unwrap().iter().any(|u| u["faction"] == "enemy");
                let hand = snap["units"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|u| u["active"] == true)
                    .map(|u| u["cards"]["hand"].as_array().unwrap().len())
                    .unwrap_or(0);
                let (list, _) = s.call("actions", &json!({}));
                if !enemy_in_sight {
                    assert!(!list.contains("NOTE: "), "{list}");
                } else if hand > 0 && list.contains("HAND NOTE: ") {
                    let note = list.lines().find(|l| l.starts_with("HAND NOTE: ")).unwrap();
                    assert!(note.starts_with("HAND NOTE: at end of turn these cards would be discarded ("), "{note}");
                    assert!(note.contains(" is awake, ") && note.contains(" away): "), "{note}");
                    // The notes come after the listed actions.
                    assert!(list.find("  end_turn ").unwrap() < list.find("HAND NOTE: ").unwrap(), "{list}");
                    return;
                }
                // The move that ends farthest from (0, 0); with no move, end the turn.
                let action = s
                    .game()
                    .legal_actions()
                    .into_iter()
                    .filter_map(|a| match Action::parse(&a.action) {
                        Ok(Action::Move { to }) => Some(to),
                        _ => None,
                    })
                    .max_by_key(|to| (to.distance(Hex::new(0, 0)), std::cmp::Reverse(*to)))
                    .map_or("end_turn".to_string(), |to| format!("move {} {}", to.q, to.r));
                act(&mut s, &action);
            }
        }
        panic!("no seed showed a HAND NOTE");
    }

    #[test]
    fn act_auto_ends_turn_at_zero_ap() {
        let mut s = session(1);
        // Three moves use Ada's 3 AP; the first two keep the turn with Ada.
        let mut text = String::new();
        for ap_left in [2, 1, 0] {
            let mv = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
            let is_error;
            (text, is_error) = act(&mut s, &mv.action);
            assert!(!is_error, "{text}");
            let first_line = text.lines().next().unwrap();
            assert!(first_line.starts_with("RESULT: Ada moves to "), "{text}");
            assert!(first_line.ends_with(&format!("AP left: {ap_left}.")), "{text}");
            if ap_left > 0 {
                assert!(!text.contains("ends the turn (all AP used)."), "{text}");
                assert!(legal_list(&text).starts_with(&format!("LEGAL ACTIONS for Ada [1], AP {ap_left}/3 ")), "{text}");
            }
        }
        // The last move ended Ada's turn: the EVENTS section shows it, and the list is for Cog.
        let events = text.split("\n\n").nth(1).expect("an EVENTS section");
        assert!(events.starts_with("EVENTS "), "{events}");
        assert!(events.contains("] Ada ends the turn (all AP used)."), "{events}");
        assert!(events.contains("] Ada keeps the unplayed hand (no awake enemy in sight within 6 hexes): "), "{events}");
        let list = legal_list(&text);
        assert!(list.starts_with("LEGAL ACTIONS for "), "{list}");
        assert!(!list.starts_with("LEGAL ACTIONS for Ada [1]"), "{list}");
        assert!(list.starts_with("LEGAL ACTIONS for Cog [3], AP 3/3 "), "{list}");
    }

    #[test]
    fn instructions_mention_auto_end() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("ends automatically"), "{instructions}");
        assert!(instructions.contains("When a squad unit has 0 AP left after an action, its turn ends automatically"));
        let act_desc = tool_description("act");
        assert!(act_desc.contains("last AP"), "{act_desc}");
        assert!(act_desc.contains("An action that uses the unit's last AP ends its turn automatically"), "{act_desc}");
        // The tool names stay as they are.
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);
    }

    // ----- Slice 4: batched act, compact act output -----

    /// A session that writes its log to a new file in the temp folder.
    fn session_with_log(seed: u64, name: &str) -> (Session, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!("bb-headless-{}-{name}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut s = session(seed);
        s.log = Some(OpenOptions::new().create(true).append(true).open(&path).unwrap());
        (s, path)
    }

    /// The `act` lines of a log file.
    fn act_lines(path: &Path) -> Vec<Value> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter(|v| v["type"] == "act")
            .collect()
    }

    /// `(id, pos)` of the active unit and the hexes of all units in sight.
    fn active_and_taken(s: &Session) -> ((u64, Hex), Vec<Hex>) {
        let snap = s.game().snapshot();
        let units = snap["units"].as_array().unwrap();
        let pos = |u: &Value| Hex::new(u["pos"]["q"].as_i64().unwrap() as i32, u["pos"]["r"].as_i64().unwrap() as i32);
        let active = units.iter().find(|u| u["active"] == true).expect("an active squad unit");
        ((active["id"].as_u64().unwrap(), pos(active)), units.iter().map(pos).collect())
    }

    /// Visible plain or scrub hexes without a unit at distance `1..=max` from the active unit,
    /// farthest from (0, 0) first (tie: lowest hex).
    fn go_candidates(s: &Session, max: i32) -> Vec<Hex> {
        let ((_, here), taken) = active_and_taken(s);
        let snap = s.game().snapshot();
        let mut out: Vec<Hex> = snap["tiles"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["visibility"] == "visible" && (t["terrain"] == "plain" || t["terrain"] == "scrub"))
            .map(tile_hex)
            .filter(|h| (1..=max).contains(&h.distance(here)) && !taken.contains(h))
            .collect();
        out.sort_by_key(|h| (std::cmp::Reverse(h.distance(Hex::new(0, 0))), *h));
        out
    }

    /// Runs `action`. True when it succeeds and gives no reason to stop a batch, for example an enemy in sight.
    fn runs_quietly(s: &mut Session, action: &str) -> bool {
        let watch = s.campaign.batch_watch();
        s.campaign.act_text(action).is_ok() && s.campaign.batch_stop_reason(&watch).is_none()
    }

    /// A `go` for the active unit after `done` (on seed `seed`) that walks exactly 3 steps and stops no batch.
    fn go_three_steps(seed: u64, done: &[String]) -> String {
        let replay = || {
            let mut s = session(seed);
            for d in done {
                assert!(!act(&mut s, d).1, "{d}");
            }
            s
        };
        let candidates = go_candidates(&replay(), 3);
        candidates
            .into_iter()
            .map(|to| format!("go {} {}", to.q, to.r))
            .find(|go| {
                let (text, is_error) = act(&mut replay(), go);
                !is_error && text.contains(": 3 steps, now at ") && runs_quietly(&mut replay(), go)
            })
            .expect("a go of 3 steps")
    }

    #[test]
    fn batch_of_three_goes_is_one_call_and_three_actions() {
        let mut done: Vec<String> = Vec::new();
        for _ in 0..3 {
            let go = go_three_steps(1, &done);
            done.push(go);
        }
        // The same actions in separate calls.
        let mut a = session(1);
        for d in &done {
            assert!(!act(&mut a, d).1);
        }
        let (mut b, path) = session_with_log(1, "three-goes");
        let (text, is_error) = act(&mut b, &done.join("; "));
        assert!(!is_error, "{text}");
        assert_eq!((b.calls, b.actions), (1, 3));
        assert!(text.starts_with("1) RESULT: Ada goes toward "), "{text}");
        assert!(text.contains("\n2) RESULT: Cog goes toward "), "{text}");
        assert!(text.contains("\n3) RESULT: Brask goes toward "), "{text}");
        assert!(!text.contains("BATCH STOPPED"), "{text}");
        // One EVENTS section, one state and one list.
        assert_eq!(text.matches("EVENTS (everything else that happened").count(), 1, "{text}");
        assert_eq!(text.matches("\nUNITS\n").count(), 1, "{text}");
        assert_eq!(text.matches("LEGAL ACTIONS for ").count(), 1, "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 3/3 "), "{text}");
        assert_eq!(a.campaign.snapshot(), b.campaign.snapshot());
        assert_eq!(a.campaign.events(), b.campaign.events());
        // One log line per action, with the same fields as before.
        let lines = act_lines(&path);
        assert_eq!(lines.len(), 3);
        for (line, d) in lines.iter().zip(&done) {
            assert_eq!(line["action"], d.as_str());
            assert_eq!(line["ok"], true);
            let keys: Vec<&String> = line.as_object().unwrap().keys().collect();
            assert_eq!(keys, ["action", "events", "ok", "result", "round", "type"]);
        }
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn batch_stops_when_an_enemy_wakes() {
        // Each call: the active unit goes as far out as it can, then ends its turn. Stop when a go
        // wakes an enemy in sight: the end_turn after it must not run.
        for seed in 1..=30 {
            let mut s = session(seed);
            for _ in 0..60 {
                if s.on_ship() {
                    break;
                }
                let ap = s.game().active_ap().unwrap().0 as i32;
                let Some(to) = go_candidates(&s, ap).first().copied() else {
                    act(&mut s, "end_turn");
                    continue;
                };
                let before = s.actions;
                let (text, _) = act(&mut s, &format!("go {} {}; end_turn", to.q, to.r));
                if text.starts_with("1) ERROR: ") {
                    act(&mut s, "end_turn");
                    continue;
                }
                if text.contains("BATCH STOPPED after 1 of 2: enemy woke: ") {
                    assert!(text.contains(". Not run: end_turn\n"), "{text}");
                    assert_eq!(s.actions - before, 1);
                    assert!(!text.contains("\n2) "), "{text}");
                    // Only the go ran: no turn ended with AP left (a turn may end at 0 AP).
                    assert!(!text.contains(" AP unused, lost)"), "{text}");
                    // The stop names only an enemy in sight.
                    let stopped = text.lines().find(|l| l.starts_with("BATCH STOPPED")).unwrap();
                    let woke = stopped.split("enemy woke: ").nth(1).unwrap().split(". Not run").next().unwrap();
                    let woke = woke.split(';').next().unwrap();
                    let id: u64 = woke.rsplit_once('[').unwrap().1.trim_end_matches(']').parse().unwrap();
                    let units = s.game().snapshot()["units"].as_array().unwrap().clone();
                    assert!(units.iter().any(|u| u["id"] == id && u["statuses"] == json!(["hunting"])), "{woke}");
                    println!("seed {seed}: {stopped}");
                    return;
                }
            }
        }
        panic!("no batch stopped after a wake in seeds 1-30");
    }

    #[test]
    fn batch_stops_after_a_rejected_action() {
        let mut s = session(1);
        let mv = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move").action;
        let (text, is_error) = act(&mut s, &format!("{mv}; attack 99; end_turn"));
        assert!(is_error);
        let head = "PARTIAL: 1 of 3 actions done; action 2 was rejected.\n1) RESULT: Ada moves to ";
        assert!(text.starts_with(head), "{text}");
        assert!(text.contains("\n2) ERROR: 'attack 99' is not a legal action now"), "{text}");
        assert!(text.contains("\nBATCH STOPPED after 2 of 3: action 2 ('attack 99') was rejected. Not run: end_turn\n"), "{text}");
        // The move stays done; end_turn did not run.
        assert_eq!(s.game().active_label().as_deref(), Some("Ada [1]"));
        assert_eq!(s.game().active_ap(), Some((2, 3)));
        assert_eq!((s.calls, s.actions), (1, 2));
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 2/3 "), "{text}");
        assert!(text.contains(&s.game().render_text_compact()) && text.ends_with(&s.list_text()), "{text}");
        // A first action that is rejected: nothing is done, the answer is short.
        let (text, is_error) = act(&mut s, "fly 1 2; end_turn");
        assert!(is_error);
        assert!(text.starts_with("PARTIAL: 0 of 2 actions done; action 1 was rejected.\n1) ERROR: "), "{text}");
        assert!(text.contains("BATCH STOPPED after 1 of 2: "), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 2/3");
    }

    #[test]
    fn batch_of_seven_runs_nothing() {
        let mut s = session(1);
        let events = s.game().events().len();
        let seven = ["end_turn"; 7].join("; ");
        let (text, is_error) = act(&mut s, &seven);
        assert!(is_error);
        assert!(text.starts_with("ERROR: 7 actions in one call; the maximum is 6. No action was done."), "{text}");
        assert_short_rejection(&s, &text, "Ada [1], AP 3/3");
        assert_eq!((s.actions, s.game().events().len(), s.game().round()), (0, events, 1));
        // Six is allowed.
        let six = ["end_turn"; 6].join("; ");
        let (text, is_error) = act(&mut s, &six);
        assert!(!is_error, "{text}");
        assert_eq!(s.actions, 6);
        assert!(text.contains("\n6) RESULT: "), "{text}");
        assert_eq!(s.game().round(), 3);
    }

    #[test]
    fn batch_counts_each_action_and_one_call() {
        // The action limit stops the batch before the next action.
        let mut s = session(1);
        s.max_actions = 2;
        let (text, _) = act(&mut s, "end_turn; end_turn; end_turn");
        assert!(
            text.contains("\nBATCH STOPPED after 2 of 3: the action limit of this session is reached. Not run: end_turn\n"),
            "{text}"
        );
        assert_eq!((s.calls, s.actions), (1, 2));
        assert_eq!(act(&mut s, "end_turn").0, SESSION_OVER);
        // The call limit counts a batch once.
        let mut s = session(1);
        s.max_calls = 1;
        let (text, is_error) = act(&mut s, "end_turn; end_turn; end_turn");
        assert!(!is_error, "{text}");
        assert_eq!((s.calls, s.actions), (1, 3));
        assert_eq!(act(&mut s, "end_turn").0, SESSION_OVER);
    }

    #[test]
    fn act_result_has_no_rules_but_observe_has() {
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error);
        for prefix in ["RULES: ", "HIT CHANCE: ", "CARDS: ", "SENSING: ", "BLIGHT: ", "VISION: ", "DORMANT: "] {
            assert!(!text.contains(&format!("\n{prefix}")), "{prefix}: {text}");
        }
        assert!(text.contains("\nRules: call observe.\n"), "{text}");
        for part in ["\nENEMIES: ", "\nUNITS\n", "\nTHREATS (", "\nMAP (", "\n  r=  0 | ", "\nLEGAL ACTIONS for "] {
            assert!(text.contains(part), "{part}: {text}");
        }
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nRULES: ") && text.contains("\nCARDS: ") && text.contains("\nSENSING: "), "{text}");
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);
        // The texts for players name the batch and the speed rule.
        assert!(tool_description("act").contains("several actions separated by ';'"));
        assert!(INSTRUCTIONS.contains("Several actions in one call: act \"go 0 5; go 1 4\" (max 6"));
        assert!(INSTRUCTIONS.to_lowercase().contains(&brassblight_core::SPEED_RULE.to_lowercase()));
    }

    // ----- Slice 5: batch safety for the active unit, RETURN line -----

    /// The `BATCH STOPPED` line of an `act` result.
    fn stop_line(text: &str) -> &str {
        text.lines().find(|l| l.starts_with("BATCH STOPPED")).unwrap_or_else(|| panic!("no BATCH STOPPED line: {text}"))
    }

    /// A session (seeds 1-20, round 1) in which the active unit holds `card`, after `end_turn`s
    /// of the units before it. Returns the session and the name of the active unit.
    fn active_with_card(card: &str) -> (Session, String) {
        for seed in 1..=20 {
            let mut s = session(seed);
            for _ in 0..3 {
                if s.game().legal_actions().iter().any(|a| a.action == format!("play {card}")) {
                    let name = s.game().active_name().unwrap();
                    return (s, name);
                }
                act(&mut s, "end_turn");
            }
        }
        panic!("no squad unit holds {card} in round 1 of seeds 1-20");
    }

    /// Two moves of the active unit (it has 1 AP left after them).
    fn two_moves(s: &mut Session) {
        for _ in 0..2 {
            let mv = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move").action;
            assert!(!act(s, &mv).1, "{mv}");
        }
        assert_eq!(s.game().active_ap().unwrap().0, 1);
    }

    #[test]
    fn batch_stops_before_end_turn_after_a_go_that_used_all_ap() {
        let go = go_three_steps(1, &[]);
        let (mut s, path) = session_with_log(1, "go-end-turn");
        let (text, is_error) = act(&mut s, &format!("{go}; end_turn"));
        assert!(!is_error, "{text}");
        assert!(text.starts_with("1) RESULT: Ada goes toward "), "{text}");
        assert!(!text.contains("\n2) "), "{text}");
        assert_eq!(stop_line(&text), "BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: end_turn");
        // Cog keeps all AP: the list is for Cog with 3 AP, and no turn ended with AP lost.
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Cog [3], AP 3/3 "), "{text}");
        assert!(!text.contains("] Cog ends the turn"), "{text}");
        assert_eq!((s.calls, s.actions), (1, 1));
        // The log has the go only, with the same fields as before.
        let lines = act_lines(&path);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["action"], go.as_str());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn batch_stops_before_end_turn_after_a_card_that_used_the_last_ap() {
        // The p3 case (cycle 20, log lines 40-41): 'play brace; end_turn' with 1 AP before the card.
        let (mut s, name) = active_with_card("brace");
        two_moves(&mut s);
        let (text, is_error) = act(&mut s, "play brace; end_turn");
        assert!(!is_error, "{text}");
        assert!(text.starts_with(&format!("1) RESULT: {name} plays Brace: ")), "{text}");
        let next = s.game().active_name().unwrap();
        assert_ne!(next, name);
        assert_eq!(
            stop_line(&text),
            format!("BATCH STOPPED after 1 of 2: the turn of {name} ended; {next} is now active. Not run: end_turn")
        );
        assert_eq!(s.game().active_ap().unwrap(), (3, 3), "the next unit keeps all AP");
        assert!(!text.contains(&format!("] {next} ends the turn")), "{text}");
    }

    #[test]
    fn batch_with_end_turn_last_and_no_turn_change_runs_both() {
        // 'play brace; end_turn' with 3 AP: brace leaves 2 AP, so end_turn ends the same unit's turn.
        let (mut s, name) = active_with_card("brace");
        let (text, is_error) = act(&mut s, "play brace; end_turn");
        assert!(!is_error, "{text}");
        assert!(!text.contains("BATCH STOPPED"), "{text}");
        assert!(text.contains(&format!("\n2) RESULT: {name} ends the turn (2 AP unused, lost).")), "{text}");
        assert_eq!(s.actions, 2);
    }

    #[test]
    fn batch_stops_before_a_card_after_a_turn_change() {
        // p1's case: 'go ...; play aim' after the go used all AP would play the card of the next unit.
        let go = go_three_steps(1, &[]);
        let mut s = session(1);
        let (text, _) = act(&mut s, &format!("{go}; play aim; end_turn"));
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 1 of 3: the turn of Ada ended; Cog is now active. Not run: play aim; end_turn"
        );
        assert!(!text.contains("plays Aim"), "{text}");
        assert_eq!(s.game().active_ap().unwrap(), (3, 3));
        assert_eq!(s.actions, 1);
    }

    #[test]
    fn batch_stops_before_salvage_and_extract_after_a_turn_change() {
        // Cog stands on the landing zone, so without the stop the extract would take Cog off the map.
        let go = go_three_steps(1, &[]);
        for late in ["extract", "salvage", "search"] {
            let mut s = session(1);
            let (text, _) = act(&mut s, &format!("{go}; {late}"));
            assert_eq!(
                stop_line(&text),
                format!("BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: {late}")
            );
            assert!(s.game().extracted().is_empty(), "{text}");
            assert_eq!((s.game().active_name().unwrap(), s.game().active_ap().unwrap()), ("Cog".to_string(), (3, 3)));
            assert_eq!(s.actions, 1);
        }
        // After an explicit end_turn or extract, the next unit is meant.
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "end_turn; extract; extract");
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert_eq!(s.game().extracted(), ["Cog", "Brask"]);
        // Only an extract may follow an extract.
        let mut s = session(1);
        let (text, _) = act(&mut s, "extract; salvage");
        assert!(stop_line(&text).ends_with("the turn of Ada ended; Cog is now active. Not run: salvage"), "{text}");
    }

    /// Seed 1 after `extract; extract`: Brask is the only squad unit on the map, with a full turn.
    fn one_unit_left() -> Session {
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "extract; extract");
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert_eq!(s.game().extracted(), ["Ada", "Cog"]);
        assert_eq!(s.game().active_name().as_deref(), Some("Brask"));
        assert_eq!(s.game().active_ap(), Some((3, 3)));
        s
    }

    #[test]
    fn batch_stops_before_end_turn_when_the_only_unit_gets_a_new_turn() {
        let go = go_three_steps(1, &["extract; extract".to_string()]);
        let mut s = one_unit_left();
        let actions = s.actions;
        let (text, is_error) = act(&mut s, &format!("{go}; end_turn"));
        assert!(!is_error, "{text}");
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 1 of 2: the turn of Brask ended; a new turn of Brask started. Not run: end_turn"
        );
        // The end_turn did not run: the new turn has all its AP.
        assert_eq!(s.actions, actions + 1);
        assert_eq!((s.game().active_name().as_deref(), s.game().active_ap()), (Some("Brask"), Some((3, 3))));
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Brask [2], AP 3/3 "), "{text}");
    }

    #[test]
    fn two_end_turns_of_the_only_unit_run_in_one_batch() {
        let mut s = one_unit_left();
        let (round, actions) = (s.game().round(), s.actions);
        let (text, is_error) = act(&mut s, "end_turn; end_turn");
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert!(text.contains("\n2) RESULT: Brask ends the turn (3 AP unused, lost)."), "{text}");
        assert_eq!((s.game().round(), s.actions), (round + 2, actions + 2));
    }

    /// Plays seeds 1-60 with Ada as the only squad unit on the map until she has exactly 2 AP, `repair` is
    /// legal and nothing else stops a batch after it. Returns the session before the repair, and her name.
    fn only_unit_can_repair_with_its_last_ap() -> (Session, String) {
        for seed in 1..=60 {
            let replay = |done: &[String]| {
                let mut s = session(seed);
                // Directly, because the text of each `act` result takes most of the time.
                for d in done {
                    s.campaign.act_text(d).unwrap_or_else(|e| panic!("seed {seed}: {d}: {e}"));
                }
                s
            };
            let mut done = ["end_turn", "extract", "extract"].map(String::from).to_vec();
            let mut s = replay(&done);
            for _ in 0..100 {
                if s.on_ship() {
                    break;
                }
                let legal: Vec<String> = s.game().legal_actions().into_iter().map(|a| a.action).collect();
                let can_repair = legal.iter().any(|a| a == "repair");
                let ap = s.game().active_ap().unwrap().0;
                if can_repair && ap == REPAIR_AP {
                    let mut probe = replay(&done);
                    let watch = probe.campaign.batch_watch();
                    probe.campaign.act_text("repair").expect("a legal repair");
                    if !probe.on_ship() && probe.campaign.batch_stop_reason(&watch).is_none() {
                        let name = s.game().active_name().unwrap();
                        return (s, name);
                    }
                }
                let first = |verb: &str| legal.iter().find(|a| a.starts_with(verb)).cloned();
                let snap = s.game().snapshot();
                let wreck = snap["wrecks"].as_array().unwrap().iter().find(|w| w["salvaged"] == false);
                let go = wreck.map(|w| format!("go {} {}", w["pos"]["q"], w["pos"]["r"]));
                // With 3 AP and damage, one move leaves the 2 AP for the repair.
                let action = first("attack ")
                    .or_else(|| first("move ").filter(|_| can_repair))
                    .or_else(|| first("salvage"))
                    .or(go)
                    .or_else(|| first("move "))
                    .unwrap_or_else(|| "end_turn".to_string());
                if s.campaign.act_text(&action).is_ok() {
                    done.push(action);
                } else {
                    s.campaign.act_text("end_turn").expect("end_turn");
                    done.push("end_turn".to_string());
                }
            }
        }
        panic!("no repair with the last AP in seeds 1-60");
    }

    /// The case of player p1 (cycle 31): `repair; end_turn` with 2 AP, and one squad unit on the map.
    #[test]
    fn batch_stops_before_end_turn_after_a_repair_of_the_only_unit() {
        let (mut s, name) = only_unit_can_repair_with_its_last_ap();
        let (text, is_error) = act(&mut s, "repair; end_turn");
        assert!(!is_error && text.starts_with(&format!("1) RESULT: {name} repairs itself: +")), "{text}");
        assert_eq!(
            stop_line(&text),
            format!("BATCH STOPPED after 1 of 2: the turn of {name} ended; a new turn of {name} started. Not run: end_turn")
        );
        assert_eq!((s.game().active_name(), s.game().active_ap()), (Some(name), Some((3, 3))));
    }

    #[test]
    fn go_and_extract_of_the_same_unit_run_in_one_batch() {
        // Ada leaves the landing zone and ends her turn. In her next turn she comes back and extracts.
        let mut s = session(1);
        let away = go_three_steps(1, &[]);
        act(&mut s, &away);
        while s.game().active_name().unwrap() != "Ada" {
            act(&mut s, "end_turn");
        }
        let (ada, _) = active_and_taken(&s);
        assert!(!Game::landing_zone().contains(&ada.1), "{ada:?}");
        let home = go_candidates(&s, 3).into_iter().chain(Game::landing_zone()).find(|h| {
            let mut t = session(1);
            act(&mut t, &away);
            while t.game().active_name().unwrap() != "Ada" {
                act(&mut t, "end_turn");
            }
            Game::landing_zone().contains(h) && act(&mut t, &format!("go {} {}", h.q, h.r)).0.contains("| AP 0/3 |")
        });
        let home = home.expect("a landing hex that Ada reaches with her last AP");
        let (text, is_error) = act(&mut s, &format!("go {} {}; extract", home.q, home.r));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert_eq!(s.game().extracted(), ["Ada"]);
    }

    #[test]
    fn instructions_explain_the_complete_mutation() {
        for part in [
            "'BLIGHT 5/15 ",
            "from round 6 (round 6 = 1) up to 15 (round 20)",
            "'mutation 13, turns in 2 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3)'",
            "'Turned Ada [1]'",
            "X, Y or Z on the map",
            "destroyed or turned into enemies",
            "the apex starts hunting (also out of sight)",
            "a mutate, a salvage, a search, an absorb, a repair, an escape or an extract",
        ] {
            assert!(INSTRUCTIONS.contains(part), "{part}");
        }
        assert!(!INSTRUCTIONS.contains("/12") && !INSTRUCTIONS.contains("loses 1 HP"));
        assert!(tool_description("act").contains("a mutate, a salvage, a search, an absorb, a repair, an escape or an extract"));
        // The clock in the text is the clock of the rules.
        let (first, last) = (MUTATION_PER_ROUND_AFTER + 1, MUTATION_PER_ROUND_AFTER + TURN_LIMIT);
        let clock = format!("from round {first} (round {first} = 1) up to {TURN_LIMIT} (round {last})");
        assert!(INSTRUCTIONS.contains(&clock), "{clock}");
        assert!(tool_description("observe").contains("'Turned Ada [1]'"));
    }

    #[test]
    fn batch_of_goes_for_three_units_has_no_turn_change_stop() {
        let mut done: Vec<String> = Vec::new();
        for _ in 0..3 {
            let go = go_three_steps(1, &done);
            done.push(go);
        }
        let mut s = session(1);
        let (text, is_error) = act(&mut s, &done.join("; "));
        assert!(!is_error, "{text}");
        assert!(!text.contains("BATCH STOPPED"), "{text}");
        for (n, name) in [(1, "Ada"), (2, "Cog"), (3, "Brask")] {
            assert!(text.contains(&format!("{n}) RESULT: {name} goes toward ")), "{text}");
        }
        assert_eq!(s.actions, 3);
    }

    /// Plays seed `seed` with a simple script (attack when possible, else go next to an awake
    /// enemy in sight, else go outward) and returns the actions of the first state in which the
    /// active unit has exactly 2 AP and can attack an enemy, with that enemy's id.
    fn first_attack_with_two_ap(seed: u64) -> Option<(Vec<String>, u64)> {
        let mut s = session(seed);
        let mut done: Vec<String> = Vec::new();
        for _ in 0..200 {
            if s.on_ship() {
                return None;
            }
            let attack = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("attack "));
            let ap = s.game().active_ap()?.0;
            let action = match attack {
                Some(a) if ap == 2 => {
                    let id = a.action["attack ".len()..].parse().unwrap();
                    return Some((done, id));
                }
                Some(a) => a.action,
                None => {
                    let ((_, here), _) = active_and_taken(&s);
                    let snap = s.game().snapshot();
                    let foe = snap["units"].as_array().unwrap().iter().find(|u| u["faction"] == "enemy").map(|u| {
                        Hex::new(u["pos"]["q"].as_i64().unwrap() as i32, u["pos"]["r"].as_i64().unwrap() as i32)
                    });
                    let mut options = go_candidates(&s, ap as i32);
                    if let Some(foe) = foe {
                        options.sort_by_key(|h| (h.distance(foe), h.distance(here), *h));
                    }
                    options.first().map_or("end_turn".to_string(), |to| format!("go {} {}", to.q, to.r))
                }
            };
            let (_, is_error) = act(&mut s, &action);
            if is_error {
                act(&mut s, "end_turn");
                done.push(action);
                done.push("end_turn".to_string());
                continue;
            }
            done.push(action);
        }
        None
    }

    #[test]
    fn batch_of_attacks_runs_across_a_turn_change() {
        // Focus fire: 'attack N; attack N; attack N' after the first attack used the last AP.
        // The turn change alone never stops attacks.
        let mut runs = 0;
        for seed in 1..=30 {
            let Some((done, id)) = first_attack_with_two_ap(seed) else { continue };
            let mut s = session(seed);
            for d in &done {
                act(&mut s, d);
            }
            // With one squad unit on the map the same unit would get the next turn.
            let snap = s.game().snapshot();
            if snap["units"].as_array().unwrap().iter().filter(|u| u["faction"] == "squad").count() < 2 {
                continue;
            }
            let first = s.game().active_name().unwrap();
            let (text, _) = act(&mut s, &format!("attack {id}; attack {id}; attack {id}"));
            // A PARTIAL line comes first when a later attack is rejected.
            let results = if text.starts_with("PARTIAL: ") { text.split_once('\n').unwrap().1 } else { &text };
            assert!(results.starts_with(&format!("1) RESULT: {first} attacks ")), "{text}");
            assert!(!text.contains(" is now active."), "a turn change stopped attacks: {text}");
            if text.contains("\n2) ") {
                // The second attack ran for another unit.
                assert!(!text.contains(&format!("\n2) RESULT: {first} ")), "{text}");
                runs += 1;
                if !text.contains("BATCH STOPPED") {
                    assert!(text.contains("\n3) "), "{text}");
                    println!("seed {seed}: all three attacks ran");
                }
            }
        }
        assert!(runs > 0, "no seed ran a second attack after a turn change");
    }

    #[test]
    fn texts_say_that_a_turn_ends_by_itself() {
        let sentence = "A turn ends by itself when AP are 0. Do not add end_turn after such an action.";
        assert!(INSTRUCTIONS.contains(sentence));
        assert!(tool_description("act").contains(sentence));
        // The batch guard also works when the same unit gets the new turn.
        let guard = "when the turn ended by itself since the previous action, also when the same unit gets the new turn";
        assert!(INSTRUCTIONS.contains(guard) && tool_description("act").contains(guard));
        assert!(INSTRUCTIONS.contains("RETURN line"));
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);
    }

    /// Slice 4 number: the size of an `act` result in round 3, with the full state (before) and
    /// with the compact state (now). Run with `--nocapture` to see it.
    #[test]
    fn slice4_act_result_size() {
        let mut s = session(1);
        while s.game().round() < 3 {
            let ap = s.game().active_ap().unwrap().0 as i32;
            let action = go_candidates(&s, ap).first().map_or("end_turn".to_string(), |to| format!("go {} {}", to.q, to.r));
            act(&mut s, &action);
        }
        let ap = s.game().active_ap().unwrap().0 as i32;
        let action = go_candidates(&s, ap).first().map_or("end_turn".to_string(), |to| format!("go {} {}", to.q, to.r));
        let (text, is_error) = act(&mut s, &action);
        assert!(!is_error, "{text}");
        let (compact, full) = (s.game().render_text_compact(), s.game().render_text());
        assert!(text.contains(&compact));
        let before = text.len() - compact.len() + full.len();
        println!("act result in round 3 ({action}): {before} characters before, {} now", text.len());
        assert!(text.len() < before);
    }

    // ----- Slice 28: short results and rejections -----

    /// Slice 28 numbers: the sizes of an `end_turn` result and of a rejected action on seed 1. Run with
    /// `--nocapture` to see them.
    #[test]
    fn slice28_act_result_sizes() {
        let (result, _) = act(&mut session(1), "end_turn");
        let (rejected, _) = act(&mut session(1), "attack 99");
        // Before slice 28: 7273 and 1469 characters.
        let (result, rejected) = (result.chars().count(), rejected.chars().count());
        println!("end_turn: {result} characters, rejected: {rejected}");
        assert!(result < 5000 && rejected < 300, "{result} {rejected}");
    }

    // ----- Slice 6: discard line after a go, new texts -----

    #[test]
    fn go_that_uses_the_last_ap_shows_the_discard() {
        // Real play on seeds 1-30, going outward. At a turn start with an awake enemy in sight and 2
        // cards in hand, a go that uses all AP (with an awake enemy still in sight) discards them.
        for seed in 1..=30 {
            let mut s = session(seed);
            let mut done: Vec<String> = Vec::new();
            for _ in 0..60 {
                if s.on_ship() {
                    break;
                }
                let snap = s.game().snapshot();
                let units = snap["units"].as_array().unwrap();
                let awake = units.iter().any(|u| u["statuses"][0] == "hunting");
                let active = units.iter().find(|u| u["active"] == true).unwrap();
                let hand: Vec<&str> =
                    active["cards"]["hand"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
                let name = s.game().active_name().unwrap();
                let ap = s.game().active_ap().unwrap().0;
                let options = go_candidates(&s, ap as i32);
                if awake && ap == 3 && hand.len() == 2 {
                    let (start, end) = (format!("] {name} discards the unplayed hand ("), format!(" away): {}.\n", hand.join(", ")));
                    for to in options.iter().take(12) {
                        let mut t = session(seed);
                        for d in &done {
                            act(&mut t, d);
                        }
                        let (text, is_error) = act(&mut t, &format!("go {} {}", to.q, to.r));
                        let first = text.lines().next().unwrap();
                        if is_error || !first.ends_with("out of AP.") {
                            continue;
                        }
                        if let Some(at) = text.find(&start)
                            && text[at..].split_inclusive('\n').next().unwrap().ends_with(&end)
                        {
                            // After the RESULT line, before the state.
                            assert!(first.starts_with(&format!("RESULT: {name} goes toward ")), "{text}");
                            assert!(at > first.len() && at < text.find("\nROUND ").unwrap(), "{text}");
                            return;
                        }
                    }
                }
                let mut action = options.first().map_or("end_turn".to_string(), |to| format!("go {} {}", to.q, to.r));
                if act(&mut s, &action).1 {
                    action = "end_turn".to_string();
                    act(&mut s, &action);
                }
                done.push(action);
            }
        }
        panic!("no seed showed a discard after a go that used all AP");
    }

    #[test]
    fn slice6_texts_and_minerals_in_the_log() {
        assert!(INSTRUCTIONS.contains("If no sign shows, a far sign shows the nearest hidden enemy, from the first turn on."));
        // Slice 9: the far sign does not need a kill.
        assert!(!INSTRUCTIONS.contains("first kill") && !tool_description("observe").contains("first kill"));
        for part in ["BLIGHT WARNING", "LANDING ZONE line"] {
            assert!(INSTRUCTIONS.contains(part), "{part}");
        }
        // Slice 30: `play aim` is legal only with a target, so its old warnings are gone.
        assert!(!INSTRUCTIONS.contains("no target in range now") && !INSTRUCTIONS.contains("[AP after this card"));
        // The game_over log line has the planet, the minerals and the pay.
        let (mut s, path) = session_with_log(1, "slice6-minerals");
        act(&mut s, "extract; extract; extract");
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let over: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
        let unit = |id: u32, name: &str| {
            json!({
                "id": id, "name": name, "fate": "extracted", "round": 1, "damage_taken": 0, "mutation": 0,
                "mutation_level": 0, "kills": 0, "pods": 0
            })
        };
        assert_eq!(
            over,
            json!({
                "type": "game_over", "expedition": 1, "planet": "rustmoor", "outcome": "retreat", "round": 1,
                "minerals": 0, "bio": 0, "apex_parts": 0, "pay": { "minerals": 0, "bio": 0 },
                "apex_destroyed": false, "tracks_found": s.campaign.reports()[0].tracks_found, "apex_seen_round": null,
                "units": [unit(1, "Ada"), unit(2, "Brask"), unit(3, "Cog")]
            })
        );
    }

    // ----- Slice 24: tracks of the apex -----

    #[test]
    fn act_shows_the_tracks_and_the_texts_explain_them() {
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error, "{text}");
        let line = text.lines().find(|l| l.starts_with("TRACKS: ")).expect("a TRACKS line");
        assert!(line.starts_with("TRACKS: the Brassback went ") && line.contains(", before the landing"), "{line}");
        // The JSON of observe has the same tracks.
        let (text, _) = s.call("observe", &json!({}));
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let tracks = state["tracks"].as_array().unwrap();
        assert_eq!(tracks.len(), s.game().tracks().len());
        let first = &tracks[0];
        let at = format!("{} at ({}, {})", first["direction"].as_str().unwrap(), first["pos"]["q"], first["pos"]["r"]);
        assert!(line.contains(&at) && first["round"] == 0, "{line} {first}");
        for text in [INSTRUCTIONS.to_string(), tool_description("observe")] {
            for part in ["TRACKS line", "where the apex went", "newer tracks are nearer to it"] {
                assert!(text.contains(part), "{part}");
            }
        }
    }

    #[test]
    fn the_game_over_entry_has_the_tracks_and_the_first_sight_of_the_apex() {
        let (mut s, path) = session_with_log(1, "slice24-tracks");
        let found = s.game().tracks().len();
        assert!(found > 0);
        act(&mut s, "extract; extract; extract");
        // An expedition that waits until the apex or the blight ends it, or 40 rounds.
        act(&mut s, "launch");
        for _ in 0..120 {
            if s.on_ship() {
                break;
            }
            act(&mut s, "end_turn");
        }
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let overs: Vec<Value> =
            log.lines().map(|l| serde_json::from_str(l).unwrap()).filter(|v: &Value| v["type"] == "game_over").collect();
        assert_eq!(overs.len(), 2);
        assert_eq!((&overs[0]["tracks_found"], &overs[0]["apex_seen_round"]), (&json!(found), &Value::Null));
        for (over, report) in overs.iter().zip(s.campaign.reports()) {
            assert_eq!(over["tracks_found"], json!(report.tracks_found));
            assert_eq!(over["apex_seen_round"], json!(report.apex_seen_round));
        }
    }

    // ----- Slice 21: the escape device, the unit results, PARTIAL -----

    /// The ship actions that give the mechs of Ada and Cog the escape device, then the launch. They cost all
    /// 4 minerals of the start.
    const LAUNCH_WITH_DEVICES: &str = "analyse minerals; research escape; fit escape 1; fit escape 3; launch";

    #[test]
    fn a_batch_stops_after_an_escape() {
        let mut s = ship_session(1);
        assert!(!act(&mut s, LAUNCH_WITH_DEVICES).1);
        // Without the stop, the go runs for the next unit, as after an extract.
        let (text, is_error) = act(&mut s, "escape; go 0 2");
        assert!(!is_error, "{text}");
        assert!(text.starts_with("1) RESULT: Ada escapes from (0, 0) and leaves the planet."), "{text}");
        assert_eq!(stop_line(&text), "BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: go 0 2");
        assert_eq!((s.actions, s.game().active_ap()), (6, Some((3, 3))));
        // A second escape needs its own call.
        let (text, _) = act(&mut s, "escape; escape");
        assert_eq!(stop_line(&text), "BATCH STOPPED after 1 of 2: the turn of Cog ended; Brask is now active. Not run: escape");
        // An escape after an automatic end of the turn is meant for the unit before.
        let mut s = ship_session(1);
        act(&mut s, LAUNCH_WITH_DEVICES);
        two_moves(&mut s);
        let last = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).unwrap().action;
        let (text, _) = act(&mut s, &format!("{last}; escape"));
        assert!(stop_line(&text).ends_with("the turn of Ada ended; Cog is now active. Not run: escape"), "{text}");
        assert!(s.game().escaped().is_empty());
    }

    #[test]
    fn the_game_over_entry_has_the_result_of_each_unit() {
        let (mut s, path) = session_with_log(1, "slice21-units");
        // The log of an expedition without a device, then one with it.
        act(&mut s, "extract; extract; extract");
        act(&mut s, LAUNCH_WITH_DEVICES);
        act(&mut s, "escape");
        act(&mut s, "escape");
        while !s.on_ship() {
            act(&mut s, "extract");
        }
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let overs: Vec<Value> =
            log.lines().map(|l| serde_json::from_str(l).unwrap()).filter(|v: &Value| v["type"] == "game_over").collect();
        assert_eq!(overs.len(), 2);
        assert_eq!((&overs[1]["apex_destroyed"], &overs[1]["outcome"]), (&json!(false), &json!("retreat")));
        let units = overs[1]["units"].as_array().unwrap();
        let fates: Vec<&str> = units.iter().map(|u| u["fate"].as_str().unwrap()).collect();
        assert_eq!(fates, ["escaped", "extracted", "escaped"]);
        for unit in units {
            for field in ["id", "round", "damage_taken", "mutation", "mutation_level", "kills", "pods"] {
                assert!(unit[field].is_u64(), "{field}: {unit}");
            }
            assert!(unit["name"].is_string());
        }
        // The ship shows the same results, in the text and in the JSON.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\n  Ada [1]: escaped in round 1 | damage taken 0 | "), "{text}");
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        assert_eq!(state["last_expedition"]["units"], overs[1]["units"]);
    }

    #[test]
    fn a_batch_with_a_rejected_action_starts_with_partial() {
        let mut s = ship_session(1);
        let (text, is_error) = act(&mut s, "analyse minerals; analyse bio; research escape; research piercer");
        assert!(is_error, "{text}");
        assert_eq!(text.lines().next(), Some("PARTIAL: 3 of 4 actions done; action 4 was rejected."));
        assert!(text.contains("\n4) ERROR: "), "{text}");
        // All other batches start with the first result.
        let (text, is_error) = act(&mut s, "fit escape 1; launch");
        assert!(!is_error && text.starts_with("1) RESULT: "), "{text}");
    }

    #[test]
    fn slice21_texts_explain_the_escape_device() {
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act")] {
            assert!(text.contains("'escape' (1 AP"), "{text}");
            assert!(text.contains("escape device"), "{text}");
        }
        for text in [INSTRUCTIONS.to_string(), tool_description("act"), tools()[2]["inputSchema"].to_string()] {
            assert!(text.contains("<plating|lens|piston|piercer|escape|springs|seismograph>"), "{text}");
        }
        for text in [INSTRUCTIONS.to_string(), tool_description("act")] {
            assert!(text.contains("PARTIAL: 3 of 4 actions done; action 4 was rejected."), "{text}");
        }
        assert!(INSTRUCTIONS.contains("flank works for both sides"));
    }

    // ----- Slice 7: mutation levels in the texts and batches -----

    /// A session on seed 1 in round 8 (blight 3) after `end_turn`s: each squad unit has an offer.
    fn session_with_offers() -> Session {
        let mut s = session(1);
        while s.game().round() < 8 {
            assert!(!act(&mut s, "end_turn").1);
        }
        s
    }

    /// The `mutation_offer` of the active unit in the JSON state.
    fn active_offer(s: &Session) -> Vec<String> {
        let snap = s.game().snapshot();
        let active = snap["units"].as_array().unwrap().iter().find(|u| u["active"] == true).unwrap();
        active["mutation_offer"].as_array().unwrap().iter().map(|b| b.as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn batch_stops_at_a_new_mutation_level() {
        let mut s = session(1);
        while s.game().round() < 7 {
            act(&mut s, "end_turn");
        }
        // The third end_turn starts round 8 with blight 3.
        let (text, is_error) = act(&mut s, "end_turn; end_turn; end_turn; end_turn");
        assert!(!is_error, "{text}");
        let line = stop_line(&text);
        assert!(line.starts_with("BATCH STOPPED after 3 of 4: "), "{line}");
        assert!(line.contains("Ada [1] reached mutation level 1"), "{line}");
        assert!(line.ends_with(". Not run: end_turn"), "{line}");
        assert_eq!(s.game().round(), 8);
        let event = "] Ada reaches mutation level 1 (mutation 3 = blight 3 + 0 from kills + 0 from pods) (level effect, not \
                     the bonus: its hits now ignore 1 carapace point of the apex). Choose: mutate ";
        assert!(text.contains(event), "{text}");
    }

    #[test]
    fn mutate_after_an_automatic_turn_change_does_not_run() {
        let mut s = session_with_offers();
        let name = s.game().active_name().unwrap();
        two_moves(&mut s);
        let last = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).unwrap().action;
        let key = active_offer(&s).remove(0);
        let (text, _) = act(&mut s, &format!("{last}; mutate {key}"));
        let next = s.game().active_name().unwrap();
        assert_eq!(
            stop_line(&text),
            format!("BATCH STOPPED after 1 of 2: the turn of {name} ended; {next} is now active. Not run: mutate {key}")
        );
        assert!(!text.contains(" mutates: "), "{text}");
        // After an explicit end_turn, and before an action of the same unit, it runs.
        let mut s = session_with_offers();
        let key = active_offer(&s).remove(0);
        let (text, is_error) = act(&mut s, &format!("mutate {key}; end_turn"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        let key = active_offer(&s).remove(0);
        let (text, is_error) = act(&mut s, &format!("mutate {key}; end_turn"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        let mut s = session_with_offers();
        let mut t = session_with_offers();
        act(&mut t, "end_turn");
        let key = active_offer(&t).remove(0);
        let (text, is_error) = act(&mut s, &format!("end_turn; mutate {key}"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert!(text.contains("\n2) RESULT: ") && text.contains(" mutates: "), "{text}");
    }

    #[test]
    fn observe_and_actions_show_the_offer() {
        let mut s = session_with_offers();
        let name = s.game().active_name().unwrap();
        let offer = active_offer(&s);
        assert_eq!(offer.len(), 3);
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("  mutation 3/15, turns in 12 rounds, counting only the blight: each kill or pod makes it shorter (level 1, next at 6, 1 bonus to choose)  level ignores 1 apex carapace <- active"), "{text}");
        let choices: Vec<String> = offer.iter().map(|k| format!("mutate {k}")).collect();
        assert!(text.contains(&format!("\n      bonuses: none | offer: {}\n", choices.join(", "))), "{text}");
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let active = state["units"].as_array().unwrap().iter().find(|u| u["active"] == true).unwrap();
        assert_eq!(active["mutation_offer"], json!(offer));
        assert_eq!((&active["mutation"], &active["mutation_level"]), (&json!(3), &json!(1)));
        assert_eq!(active["mutations"], json!([]));

        // The list: the choices first, end_turn as the last action, then the MUTATION line last.
        let (list, _) = s.call("actions", &json!({}));
        let lines: Vec<&str> = list.lines().collect();
        for (line, choice) in lines[1..4].iter().zip(&choices) {
            assert!(line.starts_with(&format!("  {choice} ")) && line.contains(" AP 0  "), "{line}");
        }
        let last_action = lines.iter().rfind(|l| l.starts_with("  ")).unwrap();
        assert!(last_action.starts_with("  end_turn "), "{list}");
        assert_eq!(name, "Ada");
        let others = "Brask ('mutate <key> 2'), Cog ('mutate <key> 3')";
        let note = format!("MUTATION: free bonus to choose now (0 AP): Ada ('mutate <key>'), {others}.");
        assert_eq!(*lines.last().unwrap(), note);

        // A wrong key and a missing key both show the offer.
        for wrong in ["mutate wings", "mutate"] {
            let (text, is_error) = act(&mut s, wrong);
            assert!(is_error, "{text}");
            assert!(text.lines().next().unwrap().contains(&format!("Offer of {name}: {}", offer.join(", "))), "{text}");
        }
        let (text, is_error) = act(&mut s, &choices[0]);
        assert!(!is_error && text.starts_with(&format!("RESULT: {name} mutates: ")), "{text}");
        // The active unit has no offer now, but the other units have one.
        assert!(text.contains(&format!("\nMUTATION: free bonus to choose now (0 AP): {others}.")), "{text}");
        assert!(text.contains(&format!("\n      bonuses: {}\n", offer[0])), "{text}");
        // The actions with an id from the list: for Brask and Cog, in the turn of Ada.
        for id in [2, 3] {
            let action = s.game().legal_actions().into_iter().map(|a| a.action).find(|a| a.ends_with(&format!(" {id}"))).unwrap();
            assert!(action.starts_with("mutate "), "{action}");
            let (text, is_error) = act(&mut s, &action);
            assert!(!is_error && text.contains(" mutates: "), "{text}");
        }
        assert!(!s.call("actions", &json!({})).0.contains("\nMUTATION: "));
        assert_eq!(s.game().active_name().unwrap(), "Ada");
    }

    /// The first `mutate` action with this unit id, for the offer that the state shows.
    fn mutate_for(s: &Session, id: u32) -> String {
        let snap = s.game().snapshot();
        let unit = snap["units"].as_array().unwrap().iter().find(|u| u["id"] == id).unwrap();
        format!("mutate {} {id}", unit["mutation_offer"][0].as_str().unwrap())
    }

    #[test]
    fn mutate_with_an_id_runs_after_a_turn_change() {
        // After an explicit end_turn.
        let mut s = session_with_offers();
        let choice = mutate_for(&s, 2);
        let (text, is_error) = act(&mut s, &format!("end_turn; {choice}"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert!(text.contains("\n2) RESULT: Brask mutates: "), "{text}");
        assert_eq!(s.game().active_name().unwrap(), "Cog");
        // After a turn that ended by itself. The end_turn after the choice was meant for Ada.
        let mut s = session_with_offers();
        two_moves(&mut s);
        let last = s.game().legal_actions().into_iter().find(|a| a.action.starts_with("move")).unwrap().action;
        let choice = mutate_for(&s, 1);
        let (text, is_error) = act(&mut s, &format!("{last}; {choice}; end_turn"));
        assert!(!is_error && text.contains("\n2) RESULT: Ada mutates: "), "{text}");
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 2 of 3: the turn of Ada ended; Cog is now active. Not run: end_turn"
        );
    }

    #[test]
    fn the_texts_explain_the_choice_for_another_unit() {
        for text in [INSTRUCTIONS.to_string(), tool_description("act")] {
            assert!(text.contains("'mutate hide 2'"), "{text}");
            assert!(text.contains("a 'mutate <key> <unit id>' names its unit, so it still runs"), "{text}");
            assert!(!text.contains("only the active unit"), "{text}");
        }
        assert!(tool_description("actions").contains("'mutate <key> <unit id>' for each other squad unit with an offer"));
        let (rules, _) = session(1).call("observe", &json!({}));
        assert!(rules.contains("'mutate <key> <unit id>' for another squad unit on the map"), "{rules}");
        assert!(!rules.contains("only for the active unit"), "{rules}");
    }

    // ----- Slice 8: the apex monster -----

    #[test]
    fn batch_stops_when_the_brassback_comes_into_sight() {
        // Each call: the active unit goes to the reachable hex nearest to the apex sign direction, then
        // ends its turn. The scripts read only what players see.
        for seed in 1..=30 {
            let mut s = session(seed);
            for _ in 0..60 {
                if s.on_ship() {
                    break;
                }
                let ap = s.game().active_ap().unwrap().0 as i32;
                let ((_, here), _) = active_and_taken(&s);
                let sign = s.game().snapshot()["apex"]["sign"]["direction"].as_str().map(str::to_string);
                let names = ["E", "NE", "NW", "W", "SW", "SE"];
                let step = names.iter().position(|n| Some(*n) == sign.as_deref()).map(|i| brassblight_core::hex::DIRECTIONS[i]);
                let mut options = go_candidates(&s, ap);
                if let Some(d) = step {
                    let goal = Hex::new(here.q + 9 * d.q, here.r + 9 * d.r);
                    options.sort_by_key(|h| (h.distance(goal), *h));
                }
                let Some(to) = options.first().copied() else {
                    act(&mut s, "end_turn");
                    continue;
                };
                let before = s.actions;
                let (text, _) = act(&mut s, &format!("go {} {}; end_turn; end_turn", to.q, to.r));
                if text.starts_with("1) ERROR: ") {
                    act(&mut s, "end_turn");
                    continue;
                }
                if text.contains("the Brassback came into sight") {
                    let stopped = stop_line(&text);
                    assert!(stopped.contains(". Not run: ") && stopped.ends_with("end_turn"), "{stopped}");
                    assert!(s.actions - before < 3, "{text}");
                    // It is on the map, in the list of units and no longer a sign.
                    let snap = s.game().snapshot();
                    assert!(snap["units"].as_array().unwrap().iter().any(|u| u["id"] == 10 && u["name"] == "Brassback"));
                    assert!(snap["apex"]["sign"].is_null() && snap["apex"]["hp"].is_u64(), "{}", snap["apex"]);
                    assert!(!text.contains("\nAPEX SIGN: "), "{text}");
                    println!("seed {seed}: {stopped}");
                    return;
                }
            }
        }
        panic!("no batch stopped for the Brassback in seeds 1-30");
    }

    #[test]
    fn observe_shows_the_apex_sign() {
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        let line = text.lines().find(|l| l.starts_with("APEX SIGN: ")).expect("an APEX SIGN line");
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let apex = &state["apex"];
        assert_eq!(apex["state"], "roaming");
        assert!(apex["hp"].is_null(), "{apex}");
        let sign = &apex["sign"];
        let unit = state["units"].as_array().unwrap().iter().find(|u| u["id"] == sign["unit"]).unwrap();
        assert_eq!(
            line,
            format!(
                "APEX SIGN: the Brassback is to the {} of {} [{}], {} hexes away",
                sign["direction"].as_str().unwrap(),
                unit["name"].as_str().unwrap(),
                sign["unit"],
                sign["band"].as_str().unwrap()
            )
        );
        // The rules of the apex are in observe, and the act result has the sign without the rules.
        assert!(text.contains("\nAPEX: the Brassback [10]"), "{text}");
        let (text, _) = act(&mut s, "end_turn");
        assert!(text.contains("\nAPEX SIGN: ") && !text.contains("\nAPEX: "), "{text}");
    }

    #[test]
    fn slice8_texts_explain_the_apex() {
        for part in ["destroy the apex", "APEX SIGN", "carapace", "grow before you hunt", "the apex comes into sight"] {
            assert!(INSTRUCTIONS.contains(part), "{part}");
        }
        assert!(tool_description("observe").contains("APEX SIGN"));
        assert!(tool_description("actions").contains("carapace"));
        let exception = "on a landing-zone hex (L) the turn goes on at 0 AP";
        for text in [INSTRUCTIONS.to_string(), tool_description("act")] {
            assert!(text.contains(exception) && text.contains("the apex comes into sight"), "{text}");
        }
        // The old goal is gone from all texts for players.
        for text in [INSTRUCTIONS.to_string(), tools().to_string()] {
            assert!(!text.contains("3 kills") && !text.contains("k/3") && !text.contains("kills still needed"), "{text}");
        }
        // The numbers in the text are the ones of the rules.
        for planet in Planet::ALL {
            let apex = planet.apex();
            let text = match apex.carapace {
                0 => format!("{} none", apex.name),
                n => format!("{} {n}", apex.name),
            };
            assert!(INSTRUCTIONS.contains(&text), "{text}");
            let parts = format!("{} {}", apex.name, apex.parts);
            assert!(INSTRUCTIONS.split_once("the destroyed apex = apex parts (").unwrap().1[..60].contains(&parts), "{parts}");
        }
    }

    /// Plays seeds 1-30 with a simple policy until an action that starts with `wanted` is legal:
    /// salvage the wrecks with `card`, attack, walk to these wrecks, else walk outward. Returns the
    /// session and that action. Every action goes through `act`.
    fn play_until(card: &str, wanted: &str) -> (Session, String) {
        for seed in 1..=30 {
            let mut s = session(seed);
            for _ in 0..150 {
                if s.on_ship() {
                    break;
                }
                let legal: Vec<String> = s.game().legal_actions().into_iter().map(|a| a.action).collect();
                if let Some(a) = legal.iter().find(|a| a.starts_with(wanted)) {
                    return (s, a.clone());
                }
                let snap = s.game().snapshot();
                let wreck = snap["wrecks"].as_array().unwrap().iter().find(|w| w["content"] == card && w["salvaged"] == false);
                let go = wreck.map(|w| format!("go {} {}", w["pos"]["q"], w["pos"]["r"]));
                let first = |verb: &str| legal.iter().find(|a| a.starts_with(verb)).cloned();
                let on_card_wreck = go.is_some().then(|| first("salvage")).flatten();
                let action = on_card_wreck.or_else(|| first("attack ")).or(go).or_else(|| first("move "));
                if action.is_none_or(|a| act(&mut s, &a).1) {
                    act(&mut s, "end_turn");
                }
            }
        }
        panic!("no '{wanted}' in seeds 1-30");
    }

    #[test]
    fn observe_shows_the_wrecks() {
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        let line = text.lines().find(|l| l.starts_with("WRECKS: ")).expect("a WRECKS line").to_string();
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let wrecks = state["wrecks"].as_array().unwrap();
        assert_eq!(wrecks.len(), 3);
        for w in wrecks {
            assert_eq!(w["salvaged"], false);
            let part = format!("({}, {}) {}, ", w["pos"]["q"], w["pos"]["r"], w["content"].as_str().unwrap());
            assert!(line.contains(&part), "{part}: {line}");
        }
        assert!(text.contains("\nWRECK SALVAGE: "), "{text}");
        // The act result has the line without the rules.
        let (text, _) = act(&mut s, "end_turn");
        assert!(text.contains("\nWRECKS: ") && !text.contains("\nWRECK SALVAGE: "), "{text}");
    }

    #[test]
    fn act_accepts_salvage() {
        let (mut s, action) = play_until("harpoon", "salvage");
        let name = s.game().active_name().unwrap();
        let (text, is_error) = act(&mut s, &action);
        assert!(!is_error && text.starts_with(&format!("RESULT: {name} salvages the wreck at ")), "{text}");
        assert!(text.contains(") salvaged"), "{text}");
        let (text, is_error) = act(&mut session(1), "salvage");
        assert!(is_error && text.contains("is not on a wreck"), "{text}");
    }

    #[test]
    fn act_accepts_harpoon() {
        let (mut s, action) = play_until("harpoon", "play harpoon ");
        let name = s.game().active_name().unwrap();
        let (text, is_error) = act(&mut s, &action);
        assert!(!is_error && text.starts_with(&format!("RESULT: {name} harpoons ")), "{action}: {text}");
    }

    #[test]
    fn act_accepts_patch() {
        let (mut s, action) = play_until("patch", "play patch ");
        let name = s.game().active_name().unwrap();
        let (text, is_error) = act(&mut s, &action);
        assert!(!is_error && text.starts_with(&format!("RESULT: {name} plays Patch on ")), "{action}: {text}");
    }

    /// Seed 1: Ada uses all AP with `go`, so her turn ends by itself, and Cog is next. The `repair` was
    /// meant for Ada, so it does not run (and is not a rejected action of Cog).
    #[test]
    fn batch_stops_before_repair_after_a_turn_change() {
        let go = go_three_steps(1, &[]);
        let mut s = session(1);
        let (text, is_error) = act(&mut s, &format!("{go}; repair"));
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: repair"
        );
        assert!(!is_error && !text.contains("repairs itself"), "{text}");
        assert_eq!((s.actions, s.game().active_ap().unwrap()), (1, (3, 3)));
        // After an explicit end_turn the next unit is meant: the action runs (and Cog has full HP).
        let (text, is_error) = act(&mut session(1), "end_turn; repair");
        assert!(is_error && text.contains("2) ERROR: 'repair' is not a legal action now: Cog has full HP"), "{text}");
    }

    #[test]
    fn act_accepts_repair() {
        let (mut s, action) = play_until("harpoon", "repair");
        let name = s.game().active_name().unwrap();
        let (text, _) = s.call("actions", &json!({}));
        assert!(text.contains(&format!("AP {REPAIR_AP}  Repair {name} [")), "{text}");
        let (text, is_error) = act(&mut s, &action);
        assert!(!is_error && text.starts_with(&format!("RESULT: {name} repairs itself: +")), "{text}");
    }

    #[test]
    fn slice11_texts_explain_repair_and_the_kill_warning() {
        let hp = format!("restores up to {REPAIR_HP} HP to itself");
        let ap = format!("'repair' ({REPAIR_AP} AP");
        assert!(INSTRUCTIONS.contains(&ap) && INSTRUCTIONS.contains(&hp));
        assert!(tool_description("actions").contains(&ap) && tool_description("actions").contains(&hp));
        assert!(tool_description("act").contains(&format!("{ap}) restores up to {REPAIR_HP} HP")));
        let schema = tools()[2]["inputSchema"].to_string();
        assert!(schema.contains("'repair'") && schema.contains(&hp), "{schema}");
        assert!(tool_description("observe").contains("JSON 'repair'"));
        for text in [INSTRUCTIONS.to_string(), tool_description("actions")] {
            assert!(text.contains("[a kill gives Ada mutation 15: "), "{text}");
        }
        assert!(INSTRUCTIONS.contains("only from a wreck, but it can play them on any hex"));
        assert!(INSTRUCTIONS.contains("(at the start of its turn, before it can act)"));
    }

    // ----- Slice 12: the ship -----

    #[test]
    fn a_new_session_starts_on_the_ship() {
        let mut s = ship_session(1);
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error && text.starts_with("RECENT EVENTS "), "{text}");
        for part in [
            "\nSHIP | expeditions finished: 0 |",
            "\nSTOCK: minerals 4, bio material 2, apex parts 0\n",
            "\nANALYSIS: ",
            "\nRESEARCH: ",
            "\nROSTER ",
            "\nLAST EXPEDITION: none\n",
            "\nSHIP RULES: ",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        assert_eq!((&state["phase"], &state["stock"]["minerals"]), (&json!("ship"), &json!(4)));
        assert_eq!(state["roster"].as_array().unwrap().len(), 3);
        for key in ["analysis", "research", "actions", "last_expedition"] {
            assert!(state.get(key).is_some(), "{key}: {state}");
        }
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.starts_with("SHIP ACTIONS ") && list.contains("\n  analyse minerals   cost: 1 mineral. "), "{list}");
        assert!(list.contains("Locked: it needs 'analyse apex' first; it costs 2 minerals, 1 apex part"), "{list}");
        // A rejected ship action gives the reason and the list, also for a batch and an empty text.
        let (text, is_error) = act(&mut s, "research lens");
        assert!(is_error && text.starts_with("ERROR: 'research lens' is not a legal action now: it needs 'analyse bio' first."));
        assert!(text.ends_with(&list), "{text}");
        assert!(act(&mut s, "").0.ends_with(&list));
        // The texts say how the session starts.
        let start = "The session starts on the ship, and 'launch' starts the expedition.";
        for text in [INSTRUCTIONS.to_string(), tool_description("observe"), tool_description("act")] {
            assert!(text.contains(start), "{text}");
        }
        let schema = tools()[2]["inputSchema"].to_string();
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act"), schema] {
            for verb in ["'analyse <", "'research <", "'fit <", "'buy <", "'hire <", "'launch'"] {
                assert!(text.contains(verb), "{verb}: {text}");
            }
        }
    }

    #[test]
    fn a_batch_buys_plating_and_launches() {
        let (_, path) = session_with_log(1, "plating");
        let mut s = ship_session(1);
        s.log = Some(OpenOptions::new().append(true).open(&path).unwrap());
        let (text, is_error) = act(&mut s, "analyse minerals; research plating; fit plating 1; launch; go 1 1");
        assert!(!is_error, "{text}");
        // The batch stops after the launch.
        assert_eq!(stop_line(&text), "BATCH STOPPED after 4 of 5: expedition 1 started. Not run: go 1 1");
        assert_eq!((s.calls, s.actions), (1, 4));
        let snap = s.game().snapshot();
        let hp: Vec<u64> = snap["units"].as_array().unwrap().iter().map(|u| u["max_hp"].as_u64().unwrap()).collect();
        assert_eq!(hp, [13, 10, 10]);
        assert!(text.contains("  HP 13/13 ") && text.contains("\n      upgrades: plating\n"), "{text}");
        // The log: round 0 on the ship, the same fields as in an expedition.
        let lines = act_lines(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(lines.len(), 4);
        for line in &lines {
            assert_eq!((&line["round"], &line["ok"]), (&json!(0), &json!(true)));
            let keys: Vec<&String> = line.as_object().unwrap().keys().collect();
            assert_eq!(keys, ["action", "events", "ok", "result", "round", "type"]);
        }
        assert!(lines[3]["events"].to_string().contains("The squad lands on the planet"));
    }

    // ----- Slice 22: springs, leap and the seismograph -----

    #[test]
    fn slice22_texts_explain_springs_leap_and_the_seismograph() {
        let schema = tools()[2]["inputSchema"].to_string();
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act"), schema.clone()] {
            assert!(text.contains("'play leap <q> <r>'") && text.contains("exactly 2 "), "{text}");
        }
        for text in [INSTRUCTIONS.to_string(), tool_description("observe"), tool_description("act"), schema] {
            assert!(text.contains("seismograph"), "{text}");
        }
        for text in [INSTRUCTIONS.to_string(), tool_description("observe")] {
            assert!(text.contains("'ship_upgrades'") && text.contains("exact hex"), "{text}");
        }
        assert!(INSTRUCTIONS.contains("starts to rise in round 6, then rises each round"));
        assert!(INSTRUCTIONS.contains("notices the squad and starts hunting (out of sight)."));
        let heart = brassblight_core::Bonus::Heart.effect();
        assert!(INSTRUCTIONS.contains(&heart), "{heart}");
    }

    #[test]
    fn a_batch_researches_the_seismograph_and_the_expedition_shows_the_apex_hex() {
        let mut s = ship_session(1);
        let (text, is_error) = act(&mut s, "analyse minerals; research seismograph; fit seismograph 1");
        assert!(is_error && text.contains("seismograph is a ship upgrade; it works without 'fit'"), "{text}");
        assert!(text.contains("\nSHIP UPGRADES: seismograph\n"), "{text}");
        let (text, is_error) = act(&mut s, "launch");
        assert!(!is_error, "{text}");
        let pos = s.game().apex_sign().unwrap().pos.unwrap();
        let line = text.lines().find(|l| l.starts_with("APEX SIGN: ")).unwrap();
        assert!(line.ends_with(&format!(" hexes away; seismograph: at {pos}")), "{line}");
        assert_eq!(s.game().snapshot()["apex"]["sign"]["pos"], json!(pos));
        // `go` accepts the hex, also when it is unseen.
        let (text, is_error) = act(&mut s, &format!("go {} {}", pos.q, pos.r));
        assert!(!is_error, "{text}");
        // Without the upgrade there is no hex.
        let mut s = ship_session(1);
        let (text, _) = act(&mut s, "launch");
        assert!(text.contains("\nAPEX SIGN: ") && !text.contains("seismograph: at"), "{text}");
        assert!(s.game().snapshot()["apex"]["sign"].get("pos").is_none());
    }

    #[test]
    fn act_accepts_go_to_an_unseen_hex() {
        for part in ["seen or unseen", "The route changed", "in the direction of the APEX SIGN"] {
            assert!(INSTRUCTIONS.contains(part), "{part}");
        }
        assert!(tool_description("act").contains("toward a hex of the map, seen or unseen"));
        let mut s = session(1);
        // An edge of the map: no unit has seen it, and it is no site.
        let seen = |s: &Session, h: Hex| s.game().snapshot()["tiles"].as_array().unwrap().iter().any(|t| {
            tile_hex(t) == h && t["visibility"] != "unseen"
        });
        let to = Hex::new(-12, 6);
        assert!(!seen(&s, to));
        let (text, is_error) = act(&mut s, "go -12 6");
        assert!(!is_error && text.starts_with(&format!("RESULT: Ada goes toward {to}: ")), "{text}");
        let events = text.split("\n\n").nth(1).expect("an EVENTS section");
        assert!(events.contains("] Ada moves to "), "{events}");
        // A hex off the map is still a rejection.
        let (text, is_error) = act(&mut s, "go -13 6");
        assert!(is_error && text.contains("(-13, 6) is off the map"), "{text}");
    }

    // ----- Slice 26: `march` -----

    #[test]
    fn act_march_shows_the_walk_and_the_stop_reason() {
        for text in [INSTRUCTIONS.to_string(), tool_description("act")] {
            assert!(text.contains("'march <q> <r>'") && text.contains("mutation time") && text.contains("after 'march'"));
        }
        assert!(tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().contains("'march <q> <r>'"));
        let (mut s, path) = session_with_log(1, "march");
        let (text, is_error) = act(&mut s, "march -12 6");
        assert!(!is_error && text.starts_with("RESULT: March toward (-12, 6) stopped:"), "{text}");
        let events = text.split("\n\n").nth(1).expect("an EVENTS section");
        assert!(events.contains("] Ada moves to ") && !events.contains("] March toward (-12, 6) stopped:"), "{events}");
        let active = s.game().active_label().unwrap();
        assert!(legal_list(&text).starts_with(&format!("LEGAL ACTIONS for {active}")), "{text}");
        // One action and one line in the log, with all events.
        let lines = act_lines(&path);
        assert_eq!((s.calls, s.actions, lines.len()), (1, 1, 1));
        assert_eq!(lines[0]["action"], "march -12 6");
        // The log also has the event of the result, and EVENTS has a header line in its place.
        assert_eq!(lines[0]["events"].as_array().unwrap().len(), events.lines().count());
        let _ = std::fs::remove_file(path);
        // A rejection gives the reason.
        let (text, is_error) = act(&mut session(1), "march 0 0");
        assert!(is_error && text.contains("the squad has already arrived at (0, 0)"), "{text}");
    }

    #[test]
    fn a_batch_always_stops_after_a_march() {
        let (mut s, mut alone) = (session(1), session(1));
        let (text, is_error) = act(&mut s, "march -12 6; end_turn");
        assert!(!is_error && text.starts_with("1) RESULT: March toward (-12, 6) stopped:"), "{text}");
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 1 of 2: a march always stops the batch; its result says why the march stopped. Not run: end_turn"
        );
        assert_eq!(s.actions, 1);
        act(&mut alone, "march -12 6");
        assert_eq!(s.game().snapshot(), alone.game().snapshot(), "end_turn did not run");
    }

    #[test]
    fn a_batch_stops_when_a_leap_wakes_an_enemy() {
        for seed in 1..=30 {
            let mut s = ship_session(seed);
            act(&mut s, "analyse bio; research springs; fit springs 1; fit springs 2; fit springs 3; launch");
            for _ in 0..60 {
                if s.on_ship() {
                    break;
                }
                let wakes = |i: &&brassblight_core::ActionInfo| {
                    i.action.starts_with("play leap ") && i.warning.as_deref().is_some_and(|w| w.starts_with("[wakes "))
                };
                if let Some(leap) = s.game().legal_actions().iter().find(wakes).map(|i| i.action.clone()) {
                    let before = s.actions;
                    let (text, is_error) = act(&mut s, &format!("{leap}; end_turn"));
                    assert!(!is_error, "{text}");
                    assert!(text.contains("BATCH STOPPED after 1 of 2: enemy woke: "), "{text}");
                    assert!(text.contains(". Not run: end_turn\n") && text.contains(" leaps to ("), "{text}");
                    assert_eq!(s.actions - before, 1);
                    return;
                }
                let ap = s.game().active_ap().unwrap().0 as i32;
                match go_candidates(&s, ap).first().copied() {
                    Some(to) if !act(&mut s, &format!("go {} {}", to.q, to.r)).1 => {}
                    _ => drop(act(&mut s, "end_turn")),
                }
            }
        }
        panic!("no leap wakes an enemy in seeds 1-30");
    }

    // ----- Slice 14: the black market -----

    #[test]
    fn a_batch_hires_sabeth_and_launches() {
        let mut s = ship_session(1);
        let (text, is_error) = act(&mut s, "hire sabeth 1; launch");
        assert!(!is_error, "{text}");
        assert!(text.starts_with("1) RESULT: Sabeth [1] joins the squad with the trait mechanic "), "{text}");
        assert!(text.contains("\n  [1] Sabeth ") && text.contains("\n      mech: strider | trait: mechanic\n"), "{text}");
        let unit = s.game().snapshot()["units"][0].clone();
        assert_eq!((&unit["id"], &unit["name"]), (&json!(1), &json!("Sabeth")));
        assert_eq!((&unit["mech"], &unit["trait"]), (&json!("strider"), &json!("mechanic")));
        assert_eq!(s.campaign.stock().minerals, 1);
    }

    #[test]
    fn actions_on_the_ship_show_buy_and_hire() {
        let mut s = ship_session(1);
        let (list, _) = s.call("actions", &json!({}));
        let (legal, locked) = list.split_once("LOCKED").unwrap();
        let line = |part: &str, start: &str| {
            part.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("no '{start}': {list}")).to_string()
        };
        let text = line(legal, "  buy bulwark <unit id> ");
        assert!(text.contains("cost: 3 minerals. ") && text.ends_with("Legal unit ids: 1, 3."), "{text}");
        let text = line(legal, "  hire sabeth <unit id> ");
        assert!(text.contains("cost: 3 minerals. ") && text.ends_with("Legal unit ids: 1, 2, 3."), "{text}");
        let text = line(locked, "  buy ripper <unit id> ");
        assert!(text.contains("cost: 8 minerals, 1 bio material. "), "{text}");
        assert!(text.contains("Locked: it costs 8 minerals, 1 bio material, and the stock is minerals 4"), "{text}");
        act(&mut s, "hire sabeth 2");
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.contains("Locked: Sabeth is hired already (one time in a campaign)"), "{list}");
        // The state has the market.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nMARKET ") && text.contains("\n  mech rampart ") && text.contains("\n  pilot agna "), "{text}");
        let market = s.campaign.snapshot()["market"].clone();
        assert_eq!((market["mechs"].as_array().unwrap().len(), market["pilots"].as_array().unwrap().len()), (5, 3));
        assert_eq!((&market["pilots"][2]["hired"], &market["mechs"][3]["max_hp"]), (&json!(true), &json!(15)));
    }

    // ----- Slice 15: the planets -----

    /// The JSON state at the end of `observe`.
    fn observe_json(s: &mut Session) -> Value {
        let (text, _) = s.call("observe", &json!({}));
        serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap()
    }

    #[test]
    fn a_batch_selects_fume_fen_and_launches() {
        let mut s = ship_session(1);
        let (text, is_error) = act(&mut s, "select fumefen; launch");
        assert!(!is_error, "{text}");
        assert!(text.contains("\nPLANET: Fume Fen | apex: Sporemaw\n"), "{text}");
        assert!(text.contains("The apex monster Sporemaw roams") && !text.contains("Brassback"), "{text}");
        assert_eq!(s.game().planet(), Planet::Fumefen);
        let json = observe_json(&mut s);
        assert_eq!((&json["planet"], &json["apex"]["name"]), (&json!("fumefen"), &json!("Sporemaw")));
    }

    #[test]
    fn actions_on_the_ship_show_select_and_the_lock() {
        let mut s = ship_session(1);
        let (list, _) = s.call("actions", &json!({}));
        let (legal, locked) = list.split_once("LOCKED").unwrap();
        let line = |part: &str, start: &str| {
            part.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("no '{start}': {list}")).to_string()
        };
        assert!(line(legal, "  select fumefen ").contains("Sporemaw"), "{list}");
        assert!(line(locked, "  select rustmoor ").contains("Locked: Rustmoor is selected already"), "{list}");
        let reason = "Iron Reach is locked: it opens after 1 VICTORY on Rustmoor or Fume Fen";
        assert!(line(locked, "  select ironreach ").contains(reason), "{list}");
        let (text, is_error) = act(&mut s, "select ironreach");
        assert!(is_error && text.lines().next().unwrap().contains(reason), "{text}");
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nPLANETS (") && text.contains(reason), "{text}");
        assert_eq!(observe_json(&mut s)["planets"].as_array().unwrap().len(), 3);
        let schema = tools()[2]["inputSchema"].to_string();
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act"), schema] {
            assert!(text.contains("'select <"), "{text}");
        }
    }

    #[test]
    fn the_tiles_of_observe_have_no_unseen_hex() {
        let mut s = ship_session(1);
        assert!(observe_json(&mut s).get("unseen_tiles").is_none(), "the ship has no map");
        act(&mut s, "launch");
        for _ in 0..4 {
            let json = observe_json(&mut s);
            let tiles = json["tiles"].as_array().unwrap();
            assert!(!tiles.is_empty() && tiles.iter().all(|t| t["visibility"] != "unseen"));
            assert_eq!(tiles.len() as u64 + json["unseen_tiles"].as_u64().unwrap(), 469);
            // The state of the core still has each hex.
            assert_eq!(s.game().snapshot()["tiles"].as_array().unwrap().len(), 469);
            let to = go_candidates(&s, 3)[0];
            act(&mut s, &format!("go {} {}", to.q, to.r));
        }
        for text in [INSTRUCTIONS.to_string(), tool_description("observe")] {
            assert!(text.contains("'unseen_tiles'"), "{text}");
        }
    }

    /// Everybody waits on the planet until all three pilots turn: three recruits fill the places.
    #[test]
    fn the_ship_state_shows_the_deck_of_a_recruit() {
        let mut s = ship_session(1);
        act(&mut s, "buy tinker 1; launch");
        for _ in 0..100 {
            if s.on_ship() {
                break;
            }
            act(&mut s, "end_turn");
        }
        assert!(s.on_ship() && s.campaign.reports()[0].recruits.len() == 3);
        let (text, _) = s.call("observe", &json!({}));
        // The recruit in place 1 has the start mech again.
        assert!(text.contains("\n  [1] Tilda "), "{text}");
        assert!(text.contains("\n      mech: strider | trait: none | deck: aim x3, brace x1, jab x2\n"), "{text}");
        let recruit = &s.campaign.snapshot()["roster"][0];
        assert_eq!((&recruit["mech"], &recruit["trait"]), (&json!("strider"), &Value::Null));
        assert_eq!(recruit["deck"], json!(["aim", "aim", "aim", "jab", "jab", "brace"]));
    }

    #[test]
    fn ship_events_have_the_ship_tag_in_the_texts_and_round_0_in_the_log_file() {
        let (_, path) = session_with_log(1, "ship-tag");
        let mut s = ship_session(1);
        s.log = Some(OpenOptions::new().append(true).open(&path).unwrap());
        let (text, _) = act(&mut s, "analyse minerals");
        assert!(text.starts_with("RESULT: The ship analyses minerals.") && !text.contains("[ship] "), "{text}");
        act(&mut s, "launch");
        let lines = act_lines(&path);
        let _ = std::fs::remove_file(&path);
        assert!(lines.iter().all(|l| l["round"] == 0), "{lines:?}");
        let (text, _) = s.call("log", &json!({}));
        assert!(text.contains("\n[ship] The ship analyses minerals.") && text.contains("\n[ship] Expedition 1 starts"), "{text}");
        assert!(text.contains("\n[round 0] The squad lands on the planet"), "{text}");
        assert!(text.contains("\n[round 1] Round 1: Ada's turn"), "{text}");
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\n  [ship] The ship analyses minerals."), "{text}");
    }

    #[test]
    fn a_batch_stops_after_the_end_of_an_expedition() {
        let mut s = session(1);
        let (text, _) = act(&mut s, "extract; extract; extract; launch");
        assert_eq!(
            stop_line(&text),
            "BATCH STOPPED after 3 of 4: expedition 1 is over (retreat); the squad is on the ship. Not run: launch"
        );
        assert!(s.on_ship());
    }

    #[test]
    fn the_log_has_one_game_over_for_each_expedition() {
        let (mut s, path) = session_with_log(1, "two-expeditions");
        act(&mut s, "extract; extract; extract");
        act(&mut s, "analyse bio");
        act(&mut s, "select fumefen; launch");
        act(&mut s, "extract; extract; extract");
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let overs: Vec<Value> =
            log.lines().map(|l| serde_json::from_str(l).unwrap()).filter(|v: &Value| v["type"] == "game_over").collect();
        assert_eq!(overs.iter().map(|v| v["expedition"].as_u64().unwrap()).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(overs.iter().map(|v| v["planet"].as_str().unwrap()).collect::<Vec<_>>(), ["rustmoor", "fumefen"]);
        for over in overs {
            // A retreat gives no pay.
            assert_eq!(over["pay"], json!({ "minerals": 0, "bio": 0 }));
            assert_eq!(over["outcome"], "retreat");
            assert!(over["minerals"].is_u64() && over["bio"].is_u64() && over["apex_parts"].is_u64(), "{over}");
        }
    }

    #[test]
    fn an_open_turn_at_0_ap_shows_a_note() {
        let mut s = session(1);
        let away = go_three_steps(1, &[]);
        act(&mut s, &away);
        act(&mut s, "end_turn; end_turn");
        let (text, is_error) = act(&mut s, "go 0 0");
        assert!(!is_error, "{text}");
        assert_eq!(s.game().active_ap(), Some((0, 3)), "{text}");
        let note = "OPEN TURN: Ada has 0 AP on a landing-zone hex. The turn stays open for 'extract'. Use 'extract' or 'end_turn'.";
        assert!(text.lines().next().unwrap().ends_with(note), "{text}");
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.lines().any(|l| l == note), "{list}");
        // A normal turn has no note.
        let (text, _) = act(&mut s, "end_turn");
        assert!(!text.contains("OPEN TURN"), "{text}");
    }

    #[test]
    fn slice9_texts_explain_the_wrecks() {
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tools()[2].to_string()] {
            for part in ["'salvage'", "'play harpoon <unit id>'", "'play patch <unit id>'"] {
                assert!(text.contains(part), "{part}: {text}");
            }
        }
        assert!(INSTRUCTIONS.contains("WRECKS line") && tool_description("observe").contains("WRECKS line"));
        assert!(INSTRUCTIONS.contains("So move into range first, then play aim."));
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tools()[2].to_string()] {
            assert!(text.contains("3 or more AP and an attack target, or 2 or more AP and a target for a jab or harpoon"), "{text}");
            assert!(!text.contains("enemy in sight and 3 or more AP"), "the old aim rule: {text}");
        }
        assert!(INSTRUCTIONS.contains("2 Spitters [11] and [12]"));
        for part in ["go q r", "march q r", "extract", "\"go 0 5; go 1 4\""] {
            assert!(ALSO_AVAILABLE.contains(part), "{part}");
        }
    }

    #[test]
    fn slice18_texts_explain_the_caches() {
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tools()[2].to_string()] {
            for part in ["'search'", "'play surge'", "'play trap <q> <r>'", "supply cache"] {
                assert!(text.contains(part), "{part}: {text}");
            }
        }
        let boiler = format!("boiler = {}", brassblight_core::cache::Perk::Boiler.effect());
        for part in ["CACHES line", &boiler, "barrel = +1 attack range", "mutation level L ignores M"] {
            assert!(INSTRUCTIONS.contains(part), "{part}");
        }
        let observe = tool_description("observe");
        for part in ["a CACHES line", "JSON 'caches': pos, content, searched", "'upgrades' and 'perks'", "'AP -/3'"] {
            assert!(observe.contains(part), "{part}");
        }
    }

    /// The numbers and the words of slice 19 agree with the rules.
    #[test]
    fn slice19_texts_explain_items_estimate_and_carapace() {
        use brassblight_core::cache::{CACHE_MAX_DISTANCE, CACHE_MIN_DISTANCE, ITEM_USES, SEARCH_HP};
        for part in [
            format!("4 supply caches lie {CACHE_MIN_DISTANCE}-{CACHE_MAX_DISTANCE} hexes from (0, 0)"),
            format!("gives the unit +{SEARCH_HP} HP (up to the max HP)"),
            format!("the unit that searches gets {ITEM_USES} uses, and only this unit can play them"),
            "they are not in the hand".to_string(),
            "'items: trap x2'".to_string(),
            "'carapace 1 ignored: Ada has mutation level 1'".to_string(),
        ] {
            assert!(INSTRUCTIONS.contains(&part), "{part}");
        }
        for text in [tool_description("actions"), tool_description("act")] {
            assert!(text.contains(&format!("{ITEM_USES} uses of its one-use item")), "{text}");
            assert!(text.contains(&format!("+{SEARCH_HP} HP")), "{text}");
        }
        for text in [INSTRUCTIONS.to_string(), tools().to_string()] {
            assert!(!text.contains("damage -0") && !text.contains("does not count)"), "{text}");
        }
        let observe = tool_description("observe");
        assert!(observe.contains("JSON 'items'") && observe.contains("'turns_in'"), "{observe}");
        // The state has both fields for a squad unit.
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let ada = state["units"].as_array().unwrap().iter().find(|u| u["id"] == 1).unwrap();
        assert_eq!((&ada["items"], &ada["turns_in"]), (&json!([]), &json!(19)));
        assert!(text.contains("  mutation 0/15, turns in 19 rounds, counting only the blight: each kill or pod makes it shorter (level 0, next at 3)"), "{text}");
    }

    /// The texts of slice 20 explain the steam trap with the damage of the rules, and no text names the bore.
    #[test]
    fn slice20_texts_explain_the_trap() {
        use brassblight_core::cards::TRAP_DAMAGE;
        let damage = format!("takes {TRAP_DAMAGE} damage");
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act")] {
            assert!(text.contains(&damage) && text.contains("'play trap <q> <r>'"), "{text}");
        }
        assert!(tools()[2]["inputSchema"].to_string().contains("'play trap <q> <r>'"));
        let hp = brassblight_core::Planet::Rustmoor.apex().hp;
        let event = format!("Brassback [10] takes {TRAP_DAMAGE} damage. HP {}/{hp}.", hp - TRAP_DAMAGE);
        assert!(INSTRUCTIONS.contains(&event), "{event}");
        for text in [INSTRUCTIONS.to_string(), tool_description("observe")] {
            for part in ["TRAPS line", "[trap at (q, r) stops it]", "JSON 'traps'"] {
                assert!(text.contains(part), "{part}: {text}");
            }
        }
        assert!(!format!("{INSTRUCTIONS}{}", tools()).to_lowercase().contains("bore"));
    }

    #[test]
    fn act_accepts_search() {
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let caches = state["caches"].as_array().unwrap();
        assert_eq!(caches.len(), 4);
        assert!(caches.iter().all(|c| c["searched"] == false && c["content"].is_string()));
        assert!(state["units"].as_array().unwrap().iter().all(|u| u["perks"] == json!([])));
        assert!(text.contains("\nCACHES: ") && text.contains("\nSUPPLY CACHES: "), "{text}");
        let (text, is_error) = act(&mut s, "search");
        assert!(is_error && text.contains("is not on a supply cache"), "{text}");
        // The first seed on which a unit reaches the nearest cache.
        let found = (1..=20).find_map(|seed| {
            let mut s = session(seed);
            let near = s.game().caches().iter().map(|c| c.pos).min_by_key(|h| (h.distance(Hex::new(0, 0)), *h)).unwrap();
            for _ in 0..12 {
                s.campaign.expedition()?;
                let (text, is_error) = act(&mut s, "search");
                if !is_error {
                    return Some(text);
                }
                if act(&mut s, &format!("go {} {}", near.q, near.r)).1 {
                    act(&mut s, "end_turn");
                }
            }
            None
        });
        let text = found.expect("a search");
        assert!(text.contains(" searches the supply cache at ") && text.contains(") searched"), "{text}");
        assert!(!text.contains("\nSUPPLY CACHES: "), "{text}");
    }

    // ----- Slice 23: a repeated `go`, blight pods -----

    #[test]
    fn a_batch_stops_before_a_repeated_go_after_a_turn_change() {
        // The nearest pod is more than 3 steps away: the first go ends the turn of Ada.
        let far = |s: &Session| {
            let ((_, here), _) = active_and_taken(s);
            s.game().pods().iter().map(|p| p.pos).find(|h| h.distance(here) > 3)
        };
        // On a seed where no enemy comes into sight on the way.
        let quiet = |s: &Session| {
            far(s).is_some_and(|h| runs_quietly(&mut session(s.game().seed()), &format!("go {} {}", h.q, h.r)))
        };
        let mut s = (1..=20).map(session).find(quiet).expect("a far pod");
        let seed = s.game().seed();
        let at = far(&s).unwrap();
        let go = format!("go {} {}", at.q, at.r);
        let (text, is_error) = act(&mut s, &format!("{go}; {go}"));
        assert!(!is_error, "{text}");
        assert_eq!(
            stop_line(&text),
            format!("BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: {go}")
        );
        assert_eq!((s.actions, s.game().active_ap()), (1, Some((3, 3))));
        // In its own call, and after an explicit end_turn, the same go runs.
        assert!(!act(&mut s, &go).1);
        let mut s = session(seed);
        let (text, is_error) = act(&mut s, &format!("end_turn; {go}"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
    }

    #[test]
    fn a_go_with_another_target_runs_after_a_turn_change() {
        let first = go_three_steps(1, &[]);
        let second = go_three_steps(1, std::slice::from_ref(&first));
        assert_ne!(first, second);
        let mut s = session(1);
        let (text, is_error) = act(&mut s, &format!("{first}; {second}"));
        assert!(!is_error && !text.contains("BATCH STOPPED"), "{text}");
        assert!(text.contains("\n2) RESULT: Cog goes toward "), "{text}");
    }

    #[test]
    fn a_repeated_go_runs_after_an_extract() {
        // A landing hex that Ada and then Cog reach, each with its go: the extract of Ada makes it free.
        let free = Game::landing_zone().into_iter().find_map(|h| {
            let go = format!("go {} {}", h.q, h.r);
            let mut s = session(1);
            let (text, is_error) = act(&mut s, &format!("{go}; extract; {go}; extract"));
            (!is_error).then_some((s, text))
        });
        let (s, text) = free.expect("a landing hex for both units");
        assert!(!text.contains("BATCH STOPPED") && text.contains("\n3) RESULT: Cog goes toward "), "{text}");
        assert_eq!(s.game().extracted(), ["Ada", "Cog"]);
    }

    /// The first session (from seed 1 on) in which the active unit stands on a full pod and no awake enemy is in
    /// sight, so no attack follows the absorb.
    fn on_a_pod() -> Session {
        (1..=20)
            .find_map(|seed| {
                let mut s = session(seed);
                let near = s.game().pods().iter().map(|p| p.pos).min_by_key(|h| (h.distance(Hex::new(0, 0)), *h)).unwrap();
                for _ in 0..12 {
                    s.campaign.expedition()?;
                    if s.game().legal_actions().iter().any(|a| a.action == "absorb") {
                        let snap = s.game().snapshot();
                        let awake = snap["units"].as_array().unwrap().iter().any(|u| u["statuses"][0] == "hunting");
                        return (!awake).then_some(s);
                    }
                    if act(&mut s, &format!("go {} {}", near.q, near.r)).1 {
                        act(&mut s, "end_turn");
                    }
                }
                None
            })
            .expect("a unit on a pod")
    }

    #[test]
    fn a_batch_stops_before_absorb_after_a_turn_change() {
        let mut s = session(1);
        let go = go_three_steps(1, &[]);
        let (text, _) = act(&mut s, &format!("{go}; absorb"));
        assert_eq!(stop_line(&text), "BATCH STOPPED after 1 of 2: the turn of Ada ended; Cog is now active. Not run: absorb");
        assert_eq!(s.actions, 1);
    }

    #[test]
    fn act_accepts_absorb_and_a_new_level_stops_the_batch() {
        let (text, is_error) = act(&mut session(1), "absorb");
        assert!(is_error && text.contains("is not on a blight pod (see the PODS line)"), "{text}");
        let mut s = on_a_pod();
        let label = s.game().active_label().unwrap();
        let (text, is_error) = act(&mut s, "absorb; end_turn");
        assert!(!is_error, "{text}");
        assert!(text.contains(" absorbs the blight pod at ") && text.contains(") empty"), "{text}");
        assert!(stop_line(&text).starts_with(&format!("BATCH STOPPED after 1 of 2: {label} reached mutation level 1")), "{text}");
        let (text, _) = s.call("observe", &json!({}));
        let state: Value = serde_json::from_str(text.split_once("\nJSON STATE\n").unwrap().1).unwrap();
        let pods = state["pods"].as_array().unwrap();
        assert_eq!((pods.len(), pods.iter().filter(|p| p["absorbed"] == true).count()), (3, 1));
        assert_eq!(state["bio"], 1);
        assert!(text.contains("\nPODS: ") && text.contains("\nBLIGHT PODS: "), "{text}");
    }

    #[test]
    fn the_game_over_entry_has_the_pods_of_each_unit() {
        let mut s = on_a_pod();
        let (seed, id) = (s.game().seed(), active_and_taken(&s).0.0);
        let path = std::env::temp_dir().join(format!("brassblight-slice23-{seed}-{}.jsonl", std::process::id()));
        s.log = Some(File::create(&path).unwrap());
        assert!(!act(&mut s, "absorb").1);
        // Everybody waits until the expedition is over.
        while !s.on_ship() {
            assert!(!act(&mut s, "end_turn").1);
        }
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let over: Value = log.lines().map(|l| serde_json::from_str(l).unwrap()).find(|v: &Value| v["type"] == "game_over").unwrap();
        let units = over["units"].as_array().unwrap();
        assert_eq!(units.len(), 3);
        for unit in units {
            assert_eq!(unit["pods"], u64::from(unit["id"] == id), "{unit}");
        }
    }

    /// The texts of slice 23 have the numbers of the rules.
    #[test]
    fn slice23_texts_explain_the_pods_the_surge_and_the_hidden_apex() {
        use brassblight_core::pod::{POD_BIO, POD_COUNT, POD_MAX_DISTANCE, POD_MIN_DISTANCE, POD_MUTATION};
        for part in [
            format!("{POD_COUNT} blight pods grow {POD_MIN_DISTANCE}-{POD_MAX_DISTANCE} hexes from (0, 0)"),
            format!("this unit gets +{POD_MUTATION} mutation for this expedition, and the squad gets +{POD_BIO} bio material"),
            format!("{POD_MUTATION} for each blight pod that it absorbed"),
            "absorb gives power and costs time".to_string(),
        ] {
            assert!(INSTRUCTIONS.contains(&part), "{part}");
        }
        let arg = tools()[2]["inputSchema"].to_string();
        for text in [INSTRUCTIONS.to_string(), tool_description("actions"), tool_description("act"), arg] {
            assert!(text.contains("'absorb'"), "{text}");
            assert!(text.contains(&brassblight_core::cards::surge_text()), "{text}");
        }
        let hidden = format!("the apex is at most {} hexes from this unit", brassblight_core::VISION_RANGE);
        for text in [INSTRUCTIONS.to_string(), tool_description("observe")] {
            for part in ["PODS line", "', hidden by rock or ridge'", &hidden] {
                assert!(text.contains(part), "{part}: {text}");
            }
        }
        assert!(tool_description("observe").contains("JSON 'blocked': true"));
    }

    #[test]
    fn slice7_texts_explain_the_mutation() {
        for part in ["mutate", "mutation"] {
            assert!(INSTRUCTIONS.contains(part) && tool_description("act").contains(part), "{part}");
        }
    }
}
