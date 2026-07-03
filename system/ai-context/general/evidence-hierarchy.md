---
description: Who wins when sources of truth disagree — the resolution order for conflicting evidence in this project.
type: rule
source_of_truth: repo
---

# Evidence Hierarchy

> A section still shown in `[brackets]` is not yet filled.
> The default order below is right for most projects — keeping it untouched is a valid steady state, not unfinished setup.
> Edit it when this project has its own answer to "who wins" — for example: an old system whose output yours must match, a system being migrated away from, several systems that report the same facts differently, or a spec that is more right than the current code.
> The general habits — mark guesses as guesses, separate what you saw from what you concluded — are methodology and live in `../../AGENTS.md` (Evidence Rules); this file owns only the order itself.

When two sources disagree about how the system behaves or what a rule is, resolve the conflict by this order — not by which document looks newest or most official.
When the order itself cannot settle a conflict, surface it rather than silently picking a side.
State the evidence you relied on when you record a conclusion.

## The order

1. **What actually runs in this repository.** Current code, tests, schemas, migrations, and observed runtime behavior.
   The strongest evidence for what the system *currently does*.
2. **Contracts and specifications the project must honor.** Public API contracts, formal specs, interface definitions.
   The strongest evidence for what the system *must do*.
3. **What the systems you depend on say and do.** Upstream source code, database routines, vendor documentation.
   Explains *why* an external system behaves as it does — but it is not this project's runtime.
4. **Captured outputs and samples.** Payloads, fixtures, stored results.
   Evidence for shape and past behavior; weigh their age and where they came from.
5. **Inference — conclusions you reasoned your way to.** Weaker than whatever they were reasoned from; keep the trail and mark them as inference until verified.

A recorded project rule holds even when an observation tempts you to bend it — surface the tension; do not silently override the rule.

## This project's own order

[Some projects have truth in a chain: your system reads from B, and B reads from C — so "what should the value be" is answered by C, "what does B actually send" by B, and neither by your own code.
If that is this project, record the chain, where the conversions happen, and which link wins for which question.
If a reference system or spec is more right than your current code, name it.
Keep or delete this section; leaving the bracketed prompt untouched when the default order holds is a valid steady state, not unfinished setup.]
