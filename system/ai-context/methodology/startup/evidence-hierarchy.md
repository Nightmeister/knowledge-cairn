# Evidence Hierarchy

How to decide what is true when sources disagree, and how to mark what is not settled.

## The Order

When sources disagree about how the system behaves or what a rule is, resolve it by an order — not by which document looks newest or most official.
This default governs except where the project has its own order in `../../general/evidence.md` and that order supersedes or contradicts the default.
A project states the conflicts it actually has, rarely a whole order, so the default still settles everything its own does not reach.

1. **What actually runs in this repository.** Current code, tests, schemas, migrations, and observed runtime behavior.
   The strongest evidence for what the system *currently does*.
2. **Contracts and specifications the project must honor.** Public API contracts, formal specs, interface definitions.
   The strongest evidence for what the system *must do*.
3. **What the systems you depend on say and do.** Upstream source code, database routines, vendor documentation.
   Explains *why* an external system behaves as it does — but it is not this project's runtime.
4. **Captured outputs and samples.** Payloads, fixtures, stored results.
   Evidence for shape and past behavior; weigh their age and where they came from.
5. **Inference — conclusions you reasoned your way to.** Weaker than whatever they were reasoned from; keep the trail and mark them as inference until verified.

When the order cannot settle a conflict, surface it rather than silently picking a side.
A recorded project rule holds even when an observation tempts you to bend it — surface the tension; do not silently override the rule.

For current implementation facts, prefer the source tree, tests, schemas, and scripts over documentation.
A durable doc's `source_of_truth` says where its truth lives, and each value sets how it is weighed (defined in `../frontmatter.md`):
- `here` — truth lives in the doc, canonically: trusted as-is, with no re-verification;
- `code` — the code owns the content and the doc mirrors it: the tree wins on every disagreement, and you refresh it freely rather than treating the lag as knowledge drift;
- `external` — offsite truth that drifts unobservably: re-verify at the source before relying on it.

## Marking

Do not infer rules or behavior without evidence: the bottom rung is for conclusions reasoned from the rungs above it, and reasoning that rests on nothing is a guess, not weak evidence.
A fact observed in one place is not automatically true everywhere — generalizing it is itself an inference.

Always distinguish, in your writing and reasoning:
- external-system or source behavior (what some other system actually does);
- inferred logic (a conclusion you reasoned to, not observed);
- local implementation decisions (choices this project made).

Mark them plainly in prose: a reasoned-but-unverified conclusion is an **inference**; an unanswered question is **open**; an unsupported assumption is a **risk** and must name what breaks if it is wrong.
State the evidence you relied on when you record a conclusion.
