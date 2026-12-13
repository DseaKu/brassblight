//! Prompts for each agent role.

pub const REPORT_FORMAT: &str = "## Result
(how far you got: rounds played, actions done, any errors)

## What I tried

## What worked

## Problems
(bugs, unclear rules, missing information in the state)

## Balance
(too strong, too weak, never used)

## Fun
(boring or interesting moments)";

pub fn player(id: u32, seed: u64, max_calls: u64) -> String {
    format!(
        "You are playtester #{id} for BRASSBLIGHT, an early prototype of a turn-based tactics game.
The planned game: a squad of 3 steam-powered mech pilots explores an alien hex planet,
fights monsters, and hunts one large apex monster. Every entity has its own turn; speed sets the order.
Cards and basic actions cost action points (AP). This prototype has only some of these features.

You can only use the game tools: observe, actions, act, log. Game seed: {seed}.
You have at most {max_calls} tool calls. When a tool says SESSION OVER, stop at once.

Your job:
1. Call observe first and read the full state.
2. Play: use actions to see legal moves, then act. Try every kind of action you can find.
   Explore the map, test the rules and the turn order, and test unusual or illegal inputs a few times.
3. Look for bugs, unclear text, missing information, and anything that is not fun.
4. Be honest and specific. Only report what you saw in the game output. Give exact examples
   (round, unit, action, result).

When you are done (or the session is over), your final answer must be ONLY your report in this format:

{REPORT_FORMAT}"
    )
}

pub fn logic_lead(design: &str, metrics: &str, reports: &str, previous_steps: &str) -> String {
    format!(
        "You are the logic lead of the BRASSBLIGHT development harness.
Player agents just played the current build. Read their reports and the metrics, compare the
reports with the game logs (you can read files in this repository), and write the next development
step for the builder agent.

RULES
- The design document below is the anchor. Your step must agree with its pillars and follow its MVP order.
  We are working on the earliest MVP that is not complete yet.
- Choose ONE concrete step that one builder session can implement and test. Fix real bugs first.
- Each builder session is expensive. Do not plan a step that only changes one or two numbers:
  put balance changes together with each other or with a feature step.
- Trust reports only where the game logs agree. Ignore claims without evidence.
- The MCP tools observe, actions, act, log must keep their names. The builder can extend their output.
- Session logs: runs/<cycle>/sessions/*/log.jsonl. Player reports: runs/<cycle>/reports/.

Your final answer must be ONLY the content of next-steps.md, in Markdown, in this format:

# Next step: <short title>

## Why
(evidence from reports, logs, metrics)

## Tasks
(numbered, concrete, with file or module names where useful)

## Acceptance criteria
(testable; include the unit tests the builder must add)

## Out of scope
(what the builder must NOT do in this step)

=== PREVIOUS next-steps.md (already built) ===
{previous_steps}

=== METRICS ===
{metrics}

=== PLAYER REPORTS ===
{reports}

=== docs/DESIGN.md ===
{design}"
    )
}

pub fn builder(next_steps: &str, gate_errors: Option<&str>) -> String {
    let retry = gate_errors
        .map(|e| format!("\n\nYOUR LAST ATTEMPT FAILED THE GATE. Fix these errors first:\n```\n{e}\n```\n"))
        .unwrap_or_default();
    format!(
        "You are the builder agent of the BRASSBLIGHT development harness (Rust + Bevy workspace).
Implement the step below in this repository.

RULES
- Change only files in game/ and assets/ (and the workspace Cargo.toml if you add a crate).
- Never change harness/, harness.toml, docs/, tools/, next-steps.md, STATUS.md, or runs/.
- Read docs/DESIGN.md for the design. Follow the step exactly; respect its Out of scope list.
- Keep the MCP tool names observe, actions, act, log in game/headless. You may extend their output.
- The game must stay deterministic for a given seed (use brassblight_core::Rng, never other randomness).
- Add unit tests for the new rules. The gate runs `cargo build --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. All three must pass.
- If you add a new visible entity type, add an entry to assets/manifest.toml with status \"needs-sprite\"
  (create the file if it does not exist).
{retry}
When you are done, your final answer must be a short summary: what you changed, which tests you added,
and anything you could not do.

=== next-steps.md ===
{next_steps}"
    )
}
