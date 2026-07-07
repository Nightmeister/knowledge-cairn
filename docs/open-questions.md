---
description: Candidate Knowledge Cairn additions awaiting field validation of their need, each with a revisit trigger.
tags: [knowledge-cairn, methodology, open-questions]
load_when: Weighing a candidate methodology addition, or acting on learnings after running Cairn on a real project.
---

# Knowledge Cairn — Open Questions

Candidate additions to the methodology: designs that look worth building, held back because "looks worth building" is not evidence.
Each entry records the sketched design and the field signal that would prove the need real — or show it never was.
An entry graduates when its trigger fires on a real project; an entry whose trigger never fires simply never gets built.
Read nothing here as commitment, and no absence of implementation as rejection.

This file is methodology meta, not project task context — it is never loaded for ordinary tasks.

## Candidate Additions

Sketched but unbuilt; the open question in each is whether real usage will demonstrate the need at all.

### Knowledge-Integrity Layer (Checker + Optional Gate)

A mechanical integrity layer: a canonical invariants list (orphan files, index↔frontmatter↔files coverage, Archive-ledger coverage, unknown `type` values, invalid `source_of_truth` values), exposed as (a) zero-config `documentation-auditor` checks and (b) an optional `knowledge-check` validation-gate role a project binds to a real script/CI.
A reference checker/generator ships as an opt-in extension (runtime TBD — Python or Node); its `generate` mode would make `../system/ai-context/situational/index.md` and the `../system/ai-context/archive/index.md` ledger *generated* rather than hand-kept.

The `index↔frontmatter↔files` invariant carries two carve-outs a mechanical checker must respect, or it will report the design as damage:
- a `../system/ai-context/methodology/startup/general-catalog.md` row with no file is the intended state, never an orphan — General holds only what the project has actually stated;
- a row's Purpose need only agree with its file's `description` by meaning, not by string match — the two surfaces are read differently, and forcing one string to serve both is what drifts them (`../system/ai-context/methodology/situational-knowledge.md`).

The remaining scope is the rest of the invariants list above plus the generator tooling.

- **Revisit when:** the hand-maintained indexes/ledger start drifting, or a project wants CI-enforced integrity.
- **Why deferred:** thresholds and the runtime choice want real usage; the hand-maintained form is fine at small scale.

### Freshness Signal for External Knowledge

Drift detection for `source_of_truth: external` knowledge (which drifts unobservably).
The free starting signal is **git last-commit date** (NOT filesystem mtime — clobbered by clone), surfaced by the integrity checker as "not reviewed in N months."
A manual `as_of` attestation is the only signal for "re-verified against the source without editing" — but it is a re-verify *prompt*, not a guarantee, and risks becoming rubber-stamp theater.

- **Revisit when:** a real project shows external facts going stale without the git-date signal catching it.
- **Why deferred:** the threshold N is per-domain and uncalibratable a priori; a manual `as_of` earns its cost only once that gap is demonstrated.

### Situational Subdirectories (Scaling the Flat Tier)

When `../system/ai-context/situational/` outgrows a comfortable flat index scan, partition it by **domain** (not by kind — kind is the `type` field).
Open sub-problem: a file carries several `tags`, so *which* tag graduates into a directory is unresolved — do **not** auto-promote.

- **Revisit when:** the flat `../system/ai-context/situational/index.md` becomes hard to scan (tens of files).
- **Why deferred:** the graduation rule needs a real corpus; premature nesting is worse than a flat list.

### Path-Locality Routing (Glob-Conditional Loading)

An optional frontmatter field — sketch `applies_to: [<glob>, …]` — that auto-includes a durable file when the task's declared scope touches a matching path, running alongside the aboutness routing (`description`/`load_when`), not replacing it.
It adds a second, orthogonal retrieval key: aboutness answers *what is this about*, locality answers *which part of the tree does this attach to*.
The one class it serves that aboutness cannot is the region-scoped invariant — "everything under `handlers/` must be idempotent" — where relevance follows location, not topic, so a description match never fires.

The cost is coupling durable knowledge back to the code's directory structure, which the metadata model already rejects for `owner`-style fields (`knowledge-metadata-model.md`, "precise code references rot under AI churn").
The coupling has two independent failure modes, and only one is checkable: sync — directories move and the glob silently matches nothing, which the knowledge-integrity checker could flag as a zero-match — and coherence — the directories were never domain-aligned, so a synced glob still routes noise and no check can make an incoherent tree carry meaning.
So the mechanism pays off only where structure is both stable and coherent, and that population skews toward well-tended, disproportionately Cairn-shaped repositories — the easy-test case field validation should not over-fit to.
The governing rule: Cairn may observe structure, must not depend on it staying stable-and-coherent, and must not be drawn into enforcing it; a general `applies_to` fails the middle clause.

- **Revisit when:** a real project shows aboutness-only recall failing to surface relevant durable knowledge on a *coherent* tree — a genuine gap, not an artifact of a messy repo or a lazily written `load_when` — and the knowledge-integrity checker already exists to make sync-drift loud.
- **Why deferred:** most of the benefit is recoverable now by naming the domain in `load_when` without touching directories; the residue that is not — region-scoped invariants — is real but narrow and itself wants the integrity checker first, so the field earns its coupling only in a scoped, tooling-backed form, never as a general addition.

### Archive Directory Partitioning

When the flat `../system/ai-context/archive/` directory becomes unwieldy, time-partition it (`archive/<year>/` or `archive/<year>-Q<n>/`).
The Archive ledger already makes entries findable in the meantime.

- **Revisit when:** the flat Archive directory is unwieldy to browse.

### `type` Vocabulary: Open vs Controlled

`type` is an open/extensible vocabulary today (`rule`, `invariant`, `decision`, `evidence`, `explanation`, `map`, …; the auditor warns on unknown values, never rejects).
A controlled enum plus per-type invariants (e.g. "a `schema-map` must name its owner") is possible later.

- **Revisit when:** real files reveal a stable set of genres and a felt need for type-specific checks.
- **Why deferred:** a vocabulary designed before the corpus exists mis-fits it.

### Internal-Drift Detection (No Automatic Signal)

With no `owner` field, internal knowledge that drifts when code changes is caught only by human-prompted reconciliation (the rich-prompt `documentation-auditor`) — there is no automatic worklist.
Open whether a lightweight, checkable "reconciled-as-of" marker (the commit/date a doc was last checked against the code it explains) is worth adding later.

- **Revisit when:** guided reconciliation proves to miss real internal drift in practice.
- **Why deferred:** precise code references rot under AI churn; a coarse marker may not pull its weight.

### Fresh-Session Task-Pickup: SessionStart Hook Backstop

The always-loaded router now carries a turn-one recognition gate (read `../system/ai-context/operational/task-brief.md`; if a task is active, weigh the message against it and act in that frame).
That is a payload-level, harness-agnostic fix; its open question is whether it reliably clears an assistant's "just be helpful" default on a fresh session, since an `@import`ed router instruction is ambient context a model may under-weight — the failure observed once with Claude Code on a greenfield pickup.
The backstop, if it does not: a Claude Code SessionStart hook (shipped as an adapter, in `.claude/settings.json`) that injects the same recognition every session — mechanical, fires regardless of disposition, but new active install machinery against the current thin, passive adapter grain.

- **Revisit when:** a fresh session still fails to pick up an active task after the router gate ships — greenfield or ordinary — in a field run.
- **Why deferred:** the router gate is the correct layer and may suffice; a hook is heavier and assistant-specific, and "may under-weight the router" is a hypothesis the next field run tests cheaply.

### Finalization-Interruption Marker

A session dying inside `../system/ai-context/methodology/finalization.md` steps 3–8 leaves state a resumed session can misread: durable docs are updated (step 3) while the brief is still active, with nothing *explicitly* recording that Finalization was in flight or which step it reached.
Since the digest now resets at step 7 rather than step 3, a death in steps 3–6 leaves the digest still standing (applied to durable docs but not yet reset), which — together with the orphan Archive file created at step 4 — is an incidental trace distinguishing this from ordinary mid-Execution.
But the trace is a side effect, not a documented recovery signal: no resume instruction tells an agent to read "durable docs updated while the digest stands" as mid-Finalization.
Recovery today is convergent rather than documented: a re-issued `finalize` re-runs against the already-updated base with little left to capture, and git hygiene flags the uncommitted durable-doc changes as anomalous.
The obvious explicit marker — a progress-log line written early and removed at step 7 — still has no clean home: step 4 folds the progress file into the Archive, so a marker in it lands there as permanent procedural noise.

- **Revisit when:** a session actually dies mid-Finalization on a real project and the resumed session misreads the state or recovery diverges.
- **Why deferred:** the failure is unobserved, the incidental traces plus convergent recovery may suffice, and an explicit marker still has no clean home — this wants a field case before it wants a mechanism.

### Behavioral Modality Eval (Cross-Model)

Whether marking a stative obligation with `must` actually changes an executing model's compliance — measured by driving the rule under execution, not by asking the model how it reads it.
The current portability-max policy (`../system/ai-context/methodology/authoring.md`, mark consequential stative obligations) rests on models' *stated* deontics, which are self-report, not observed behavior; a real eval would drive the marked and unmarked rule in an execution scenario and measure the difference, upgrading the policy from insurance to evidence.

- **Revisit when:** register bloat from blanket marking becomes a felt cost, or a model demonstrably under-executes a *marked* rule (the current hedge failing).
- **Why deferred:** a real behavioral eval is its own project; the word-cost hedge holds meanwhile.

### Skipping the Initial Cold Digest on a Mechanically Empty Signal

The cold digest pass costs one to two minutes of wall-clock even for a trivial delta, and a mechanical task pays it to learn "No durable knowledge to promote."
The sketched gate: at the digest-ready transition — after the claim checkpoint's capture pass has run — when the progress log's Discoveries and Decisions and Risks sections are empty, the delta touches no durable doc and no annex, and no `../system/ai-context/situational/index.md` row's area overlaps the changed paths (the indexes are already loaded, so the check is cheap), the agent may *propose* skipping the pass; the user's go records the explicit empty digest.
Held because the warm agent judging durable-emptiness is the produce-something bias inverted, and a wrong skip is silent knowledge loss — the system's core failure mode; the empty-signal conjunction is designed, not tested.

- **Revisit when:** the cold pass's latency on plainly mechanical tasks is a felt drag in field use; ship it only while no skipped digest has been shown to have missed a capture or a supersede — one such miss retires the gate.
- **Why deferred:** the falsifier is cheap to observe (a stale doc surviving a skipped digest), and until the signal is field-tested the two minutes are the safer spend.

### Session-End Warm-Knowledge Capture

The capture pass (`../system/ai-context/methodology/knowledge-capture.md`) reaches the conversation as well as the log, but only at moments something else already fires: a task-scoped commit, a review or digest dispatch, a digest-readiness or finalization-readiness claim, and a handoff to another agent or role.
The dispatch and claim checkpoints sit at a task's end, mid-task commits are optional — the intent is a single commit per task — and many sessions never hand work to another agent or role at all, so none is a reliable mid-session occasion.
A session that does uncommitted work and then ends therefore loses whatever the conversation held and the log did not, and the next session's startup pass reaches only the log by construction: the context holding the rest ended with the session that produced it.

The covering mechanism is the user's, and it is a good one — `cairn:digest` before stopping runs a pass, and the user knows both when a stretch of work produced durable knowledge and when they are about to change sessions.
What would replace it is a mechanical session-end trigger, and none exists inside a session: session end is not observable from within, so any real mechanism is an assistant-specific harness hook rather than payload.

- **Revisit when:** a finalized project turns out to be missing a rationale the user remembers stating, and that statement traces to a session that ended before any pass ran.
  That is the observable form; "warm knowledge may have been lost" is not reportable.
- **Why deferred:** the residue is narrow, the one reliable fix lives outside the payload in harness-specific machinery against the current thin adapter grain, and the user's gesture already covers the case the user notices.

## Shipped, Under Field Watch

Built and in the payload; the open question is whether it holds up under real use.

### Always-Current Lifecycle, Validated Under Churn

The always-current discipline (scrub-to-current on change; no supersession tags) is designed but unproven under real external-requirement churn.
Watch whether the change-task scrub plus the `documentation-auditor` actually keep the base coherent when requirements come and go frequently.

- **Revisit when:** running a discovery-heavy / agile project where external requirements churn; if scrub-completeness slips, reconsider tooling support (the integrity checker's stale-reference check).

### The Unseen-Apply Finalize Path — Consent by Command

`finalize` is never automatic: the user initiates it, and the stance is that typing it over a placeholder digest is informed consent — the user knows no digest was reviewed and accepts the cold pass applying it (`../system/ai-context/methodology/finalization.md`, step 3).
The covering mechanisms: `cairn:digest` is the ask-first alternative named at every completion point, and the close-out reports what landed, that it landed unseen, and the finalize commit's diff as the review surface, one revert from undone.
Even the ask-first path leaves prose unseen: a capture landing as a new file the executor did not warm-hold reaches `cairn:digest` as a bullet, its body authored at `finalize` (`../system/ai-context/methodology/task-lifecycle.md`, Durable Changes) — pre-reviewable only if warm-held in the annex, otherwise in the finalize commit diff.

- **Revisit when:** a field run falsifies the assumption — a user surprised that `finalize`, or even the ask-first `cairn:digest`, applied durable wording they never reviewed, or burned by an apply the named diff-and-revert surface did not let them practically catch.
- **Why watched, not rebuilt:** a mandatory pre-apply pause taxes every finalize to guard a consent the command already carries; the falsifier above is cheap to observe and would justify the pause on evidence.

### Contested-Norm Window After a Parked Reversal

A rule or decision contradiction rides to a do-candidate at Finalization while the norm stays live (`../system/.agents/skills/knowledge-digester/SKILL.md`, Contradict) — so between the park and the pickup, the repository holds a norm its implementation already contradicts.
The window is covered three ways: the finalize close-out names the parked reversal, the candidate body names the norm, and any future collision falls to `../system/ai-context/methodology/startup/evidence-hierarchy.md`'s rule — the recorded norm holds, surface the tension — which routes it to the user, who finds the standing candidate.
An in-place "reversal proposed" marker on the norm was rejected: it rots when the candidate is deleted, and nothing owns the cleanup.

- **Revisit when:** a field run shows an agent obeying a contested norm to real harm inside the window — the close-out naming and the collision rule both failing to surface it in time.

### Diff-Invisible Knowledge on the Majority Path

Diff-invisible learnings — approaches tried and abandoned, external behavior discovered, decisions taken against the code — reach the digest only through `../system/ai-context/operational/task-progress.md`, and the turn that produces them is the turn least likely to record them: on a delivery-heavy task the spotlight is on the work rather than on capture, which is the majority shape of coding work and the one observed to lose material.
The capture pass (`../system/ai-context/methodology/knowledge-capture.md`) is the answer now shipped: an unconditional pass at mechanical checkpoints, keyed to actions the agent is already taking rather than to recognizing durable material under pressure, and reaching the live conversation as well as the log.
It carries no coverage state — a pass already run yields nothing the second time, so nothing has to be tracked for repeating one to be safe — and it replaces an executor-side reflection that fired only on explicit invocation.
The stronger backstops still do not cover the common case: adversarial Review runs only on the user's request, including one made from the post-digest high-risk recommendation, and the user read-back is scoped to user-guided tasks.

- **Revisit when:** a real project loses diff-invisible knowledge on an ordinary task despite the checkpoints firing — the pass ran and did not recover what the session knew.
- **Why watched, not built further:** the pass is untested against the failure it was designed from, and the next heavier step — a mandatory read-back on every task — taxes every finalize to buy what the pass may already deliver.

### The Always-Loaded General Budget — What Number, and How to Test It

The whole General tier loads in every frame, and some files grow without a natural ceiling: `conventions.md` accretes rules, and `stack.md` is refreshed by the same reflex that inflates it.
The tier is bounded: a hard **40,000-character** total over the files `../system/ai-context/general/index.md` lists, exact-counted (`wc -c`), where over budget forces **demotion, not compression** — the narrowest-condition statements seed a demotion candidate and move to Situational (`../system/ai-context/methodology/general-knowledge.md`, The Size Budget; counted at Finalization, `../system/ai-context/methodology/finalization.md`).
Shipped is the mechanism; open is the number and how to derive it.

The failure it guards is not truncation but **compliance decay** — the General files are not in either harness's chain, an agent reads them because the router says to, so a bloated read-set is one an agent quietly reads three of seven files from.
The router's *own* size has a real external bound instead — Codex hard-caps the `AGENTS.md` chain at 32 KiB and truncates silently, Claude Code advises under 200 lines — but that is harness-enforced, not this.
40,000 is invented: `../system/ai-context/methodology/authoring.md` distrusts an invented constant over a procedure, but a shipped provisional bound beats an unbounded tier while the deriving procedure is still unknown.
Not built: the per-file soft targets that would say *which* file to split when the total is over.

- **Revisit when:** a field project's always-loaded set grows enough to test the line — an agent misses a rule sitting in a loaded General file (the cap sat too high), or demotion fires on a tier that was reading fine (too low, or churn) — evidence for where the budget belongs and what test derives it.
- **Why watched, not settled:** no project has stress-tested 40,000, an invented number is what `authoring.md` distrusts, and the calibrating test — how to measure salience decay rather than guess at it — is itself the open part; both want a real corpus before the line is trusted.

### Delta Anchors as the Staleness Substrate

Draft staleness, Review currency, classification currency, and recheck scope all read one mechanism: a **delta anchor** — a tree hash of the work-product delta state, written through a temporary index with Operational excluded (`../system/ai-context/methodology/task-lifecycle.md`, Work-Product Change) — replacing the hand-maintained per-change movement records the executor previously kept in both the Digest Record and the Review section.
Skip is hash equality and needs no object; the since-diff is tree-to-tree between recorded and current anchors; a recorded anchor whose object git has pruned (unreachable objects expire after a grace period, ~2 weeks by default) fails loudly and degrades to one cold pass over the whole delta.
The recipe (`GIT_INDEX_FILE` + `git add -A` with an exclude pathspec + `write-tree`) is verified on the authoring machine's git, not across versions.

- **Revisit when:** a field run hits a wrong staleness verdict, an anchor that fails to resolve at a surprising cost, unignored local-only churn defeating the equality skip on every finalize, or an unignored private file objected into `.git` (it is local and eventually pruned, but the design accepts rather than prevents it) — or the recipe fails on a git version in the field.
- **Why watched, not guarded further:** every failure mode is loud and degrades to the pre-anchor behavior (a cold pass), so added machinery would buy insurance against a self-healing failure.
