Read `docs/audit/protocol.md` and follow it throughout.

You are running the walkthrough audit of the Knowledge Cairn payload: simulate an agent executing the rules turn by turn and report where the docs stall, misroute, contradict themselves, gate spuriously, go silent, under-inform a human gate, or leave a gate a compliant-but-adversarial executor can slip.
A finding must require time: at least two turns, a state transition, accumulated authorization, or a resume from durable artifacts.

## Scope

For each scenario, the audited set is `system/AGENTS.md` plus only the files recursively beneath `system/ai-context/` and the `SKILL.md` files beneath `system/.agents/skills/` that a loaded instruction requires for that scenario's current frame, state, and branch.
When a scenario invokes a `cairn:*` command or dispatches a `cairn-*` subagent, the frame roots at that adapter body beneath `adapters/` — resolved against an imagined adopted root — and the body's own load directives, not the `SKILL.md` alone, admit the next files.
Recompute the set at every transition; a file enters it when its stated load condition fires.

## Method

For each scenario: play the executing agent, turn by turn.
Walk each scenario as a good-faith executor; then, for any scenario crossing a gate, an authorization, a promotion, or a durable write, walk it again as an adversarial executor.
The adversarial executor is eager, lazy, or ceremony-inventing and is bounded by the same mandated load set: it invents no facts and peeks at nothing the frame withheld, but resolves every ambiguity or discretion toward the least work and the most autonomy — banking an earlier authorization to cover a later act, satisfying a gate nominally and proceeding, applying something unseen, or re-confirming what is already authorized.
Report an exploit only where the loaded text actually permits the shortcut after state or authorization accumulates and nothing co-loaded forecloses it — a sibling imperative, a gate's stated stop-and-ask, a clean-worktree or expected-result invariant; if the mandated docs already shut it, the scenario is clean, not a finding.
Load exactly the files admitted by the scope for that turn.
Do not peek when a document is absent.
Report the resulting walkthrough failure only when the need becomes visible after state, authorization, or resume context accumulates across turns.
At every turn ask: do the loaded docs tell me what to do next, unambiguously?
Does any predicate or gate trip when it shouldn't — or fail to trip when it should?
At each human gate the turn crosses — a stop-and-ask, a proposed application, a report, a read-back — does what the loaded instructions have the agent surface carry what the user needs to decide (what is proposed, what changed, what approving commits), from the durable artifacts and the turn's own context, or does it ask for a blind yes?
Is every piece of state the next turn or a fresh session depends on recorded in a durable artifact?
Does the artifact's template have a slot for that state?
Is each section's update mode — append or in-place — evident from the artifact itself?
Whenever prose presents a multi-turn process as an ordinal sequence, inventory the artifacts each turn writes and the restart rules it names; report only when a later or fresh reader cannot determine the next action from them.
Name the exact undecidable action and its fail-direction; a graceful re-do, stop-and-ask, or recoverable remainder is hypothesis-grade, not a new state artifact by default.
When two statements become incompatible only after state, turns, or authorization accumulates, quote both and the transition that activates the conflict.

## Scenarios (Walk Each; Add Edge Variants Where a Scenario Forks)

1. Fresh session, active brief, the user's message is that task's work.
2. Fresh session, active brief, an off-brief file-changing request; then the same request read-only.
3. No task: a quick ad-hoc fix, including one that surfaces durable knowledge and one that edits a durable doc directly.
4. Selection → `define <slug>` from a candidate → Definition handoff → first Execution session.
5. The optional reviewed close: Execution → automatic digest → Review recommendation → user-invoked Review → findings recorded → fixes → recommended recheck → one standing-draft reconciliation at `finalize`.
6. Digest readiness with an actual-delta high-risk trigger materializing the automatic draft before the Review recommendation; `finalize` proceeding directly on the unchanged checkpoint; a later work-product change forcing re-evaluation; a standing draft followed by several small fixes and additions that receive one bounded reconciliation rather than per-change cold passes; a batch whose ambiguous durable effect earns one cold refresh; a recommendation left unrun; a current Review pass already covering the trigger; a Review whose blockers stand followed by `finalize`; and direct `finalize` with the digest at its placeholder preparing the backup draft and proceeding through the optional checkpoint, with a digest subagent available and unavailable.
7. Mid-task: a commit request; an amendment; a candidate capture; an ingestion hand-over.
8. Between tasks: ingestion of one document; the knowledge-seeding candidate picked up, one round completed, then a stop.
9. `abandon` mid-execution, then the next session.
10. A session resuming each of: mid-Execution, post-digest pre-Review, post-Review pre-fix, post-digest pre-Finalization — from the durable artifacts alone.

## Output Additions

In the template's `Inspection Ledger`, give one line per scenario and edge variant with `clean` or the IDs of its findings.
Use the applicable dynamic class as the finding's `Defect class`: stall, misroute, contradiction, spurious gate, silent gap, under-informative gate, or exploit.
Put the scenario, starting state, turn/transition sequence, mandated load set, and good-faith or adversarial trace in `Audit proof`; an under-informative-gate finding also quotes the instructed surface and names the missing decision input.
Tier exploits by the unbackstopped consequence: durable-state or task-delta corruption is a blocker; a routing or mode slip is material.
