Read `docs/audit/protocol.md` and follow it throughout.

You are running the coverage audit of the Knowledge Cairn payload.
One question, applied exhaustively: for every normative rule the shipped system carries — in the payload, or original to an installed adapter — is a statement of that rule loaded in every context where the rule fires?

## Scope

The audited set is exactly:
- `system/AGENTS.md`;
- `system/CLAUDE.md`;
- every Markdown file recursively beneath `system/ai-context/`;
- every `SKILL.md` directly beneath a skill directory in `system/.agents/skills/`;
- every command and subagent adapter body beneath `adapters/`, as a post-install entry frame — see the projection below.

The adapters enter for coverage's own classes only — delivery, ownership, duplication, copy fidelity, and static collision.
Their occurrence-level prose — pointer behavior, action-gate determinacy, instruction force, clause packing, dead weight — belongs to the onboarding-prose audit and is not re-flagged here.

## Derive the Rule-Facing Frame Projection First

Derive the frames and the load sets a rule can fire within from `system/AGENTS.md` (Required Startup Context — the dispatch), each first-hop document's conditioned second hops, and each skill's Required Context.
The installed runtime adds two adapter frame families beyond the router's dispatch, resolved against an imagined adopted root: the `cairn:*` command adapters and the `cairn-*` subagent adapters beneath `adapters/`.
A command adapter is a frame root that runs in the primed main session — the slash command is a prompt injected there, so Required Startup Context is already loaded for it: its load set is that startup context plus its own body plus what that body loads — the methodology file it points to, or the skill it dispatches with that skill's Required Context.
A fresh-context subagent loads its adapter body, then that body's named `SKILL.md` and the skill's Required Context, and nothing from Required Startup Context — unlike the command frame above: the adapter body is the frame root, so a constraint it states over a tool it grants is owned there, not in the `SKILL.md`.
`do <slug>` pickup resolves the candidate in `system/ai-context/operational/candidates.md`, whose entry names its own procedure to load (e.g. the seeding interview) — an entry-named procedure is delivered on pickup, not an undelivered or three-deep hop.
Measure a rule's depth from the document loaded and operative when it fires; that document re-anchors the count for every conditioned load it names, never summing depth across the earlier load chain.

## The Failure Classes

- **A. Coverage hole:** a rule fires in a frame whose load set contains no statement of it.
  A rule delivered by a conditioned second hop — the first-hop document names the file and section at the rule's trigger site — is covered, not a hole.
- **B. Same-context rule redundancy:** a binding rule stated more than once within one frame's load set without the distinct occurrences being required by separate firing moments.
  For a declared preview or copy, first determine from the current load projection whether the distinct occurrence is required at its firing moment.
  If it is required, exclude it from redundancy and judge its fidelity; if it is not required, report the redundant statement and marker together.
- **C. Orphaned owner:** a rule binding actor X whose only statement sits in a document X's frame never mandates.
- **D. Drifted declared copy:** a marked copy whose text no longer matches its owner — diff each one verbatim.
- **E. Unmarked cross-skill rule ownership:** two skills carry a shared binding rule as if one sibling owned it, rather than each taking any needed copy from the upstream methodology owner.
  Prove the mismatch from the upstream methodology owner and both skill occurrences.
- **F. Static rule collision:** two rules that fire for the same actor, frame, moment, and input prescribe incompatible actions when both are read as binding.
  Quote the incompatible actions and their shared input within that single actor/frame/moment/input tuple.
- **G. Undecidable action gate:** a vague word gates routing, mode or verb choice, escalation, validation selection, promotion, or another agent-controlled action without a deciding test on the required path.

## Method

Build the rule inventory systematically, file by file across the payload, and across each adapter body for the rules original to it.
Count as a rule any statement that binds under the modality ladder: bare-present conduct statements, lowercase `must`, caps `MUST`, `never`, `always`, and an imperative with consequence.
Exclude only orientation whose subject is the world rather than conduct.
For each rule, record the actor it binds, frame and moment it fires, trigger or input, and covering statement or statements in that load set.
Classify coverage, ownership, duplication, copy fidelity, and collisions while that tuple is in hand.
For any vague word controlling the rule's action, extend the same tuple into a pin trace: grep the threshold and action, follow every named owner on the required decision path, and state what — if anything — supplies a mechanical test, enumeration, one-line decision procedure, explicit default, fallback, or safe stop.
Every threshold finding includes `Pin trace: <sites checked> — <why none decides the action>` and `Fail-direction: <wrong action the variable reading causes>`.
An unpinned word whose misread diverts to a careful, stop-and-ask, deferred, or otherwise recoverable path fails safe and is omitted.

## Output Additions

In the template's `Inspection Ledger`, summarize the rule-facing frame projection and give per-file counts of rules inventoried.
Use the applicable failure class A–G as the finding's `Defect class`.
Put the actor/frame/moment/trigger tuple and covering statements in `Audit proof`; a class-G finding also carries its `Pin trace` and `Fail-direction` there.
If a rule's frame assignment is undecidable because the route itself is ambiguous, omit it as a finding and identify the blocking edge under `Inspection Ledger` as an `Unresolved frame assignment`.
