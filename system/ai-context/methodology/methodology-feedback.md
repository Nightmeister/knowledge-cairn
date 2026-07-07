# Methodology Feedback

`../methodology-feedback.log.md` (at the `ai-context/` root) is a local, git-ignored, append-only log for self-improvement observations.
These observations may be documentation failures, confusing workflow language, missing enforcement points, or ordinary process-hygiene misses such as wrong frontmatter, a durable-looking discovery left un-breadcrumbed, a digest that under-performed, or a skipped phase step.
Capturing one is intentional feedback, not a settled determination that the framework is broken — its classification below is the observer's provisional read, confirmed or overturned in the human triage pass.
The log is not project knowledge, task state, or history, and it is never loaded as task context.

It is fed by the read-only advisory skills — `task-selection-advisor`, `adversarial-reviewer`, `documentation-auditor`, and `knowledge-digester` — which **report** such observations; the skills never write it themselves.
For every reported observation, the **invoker** (the main agent that dispatched the skill) must:
- surface it to the user, so it is not lost in the noise;
- classify it by the compliant-agent test (below);
- **append** it to the log with that classification — immediately and without asking, since the log is git-ignored and never loaded as context (above), so writing it approves no change and needs no go-ahead, even when the exchange that surfaced the observation was otherwise read-only.

The main agent may also append on its own behalf, on a hard trigger only: two methodology docs that disagree, or a framework instruction that cannot be satisfied as written — both framework suspects by nature, classified and appended like any other observation.
The self-append trigger stays deliberately narrow so that noticing methodology issues does not become a mid-task hunt: the main agent adds on its own only on those hard triggers, while softer signals such as confusing workflow language reach the log through the skills' reports, where a dedicated pass has the attention to catch them.
The one soft signal that cannot reach the log through its skill is a digest that under-performs against what the task taught — durable knowledge the delta supports and the why-only filter admits (`../../.agents/skills/knowledge-digester/SKILL.md`, Capture) is missing from the draft, materially misstated, or routed to the wrong owner, or the captures need heavy rewriting: the cold digester cannot judge its own output, so the invoker, which holds the task's conversation, must note it and append it like any other observation.

## The Compliant-Agent Test

Classify each observation by one question: could a **perfectly compliant** agent — one that followed every governing instruction exactly — still have reached the bad outcome?
Read the governing methodology the observation names, and the relevant task contract, before deciding; then classify:
- **False positive** — the existing text already permits or requires what happened, so the observation is a misread, not feedback.
  Say so in the answer, and still log it classified as such — a fallible reading is exactly what these observations are made of, so the log keeps it rather than the observer suppressing it, and the human pass discards it at a glance.
- **Compliance miss** — an explicit instruction would have prevented the behavior and was not followed: model or process evidence, not a framework defect, so the fix is the agent, not the doc.
- **Framework suspect** — a perfectly compliant agent could still reach the bad outcome: a rule with two readings, two docs that disagree, a threshold nothing pins, or a state a later agent cannot verify was reached.
  This is where a framework change might be owed.

The classification is the observer's provisional read under task pressure, not a verdict: the human triage pass confirms or overturns it.
The call is genuinely hard even for a careful reader with full context, so when the test does not clearly settle, classify **framework suspect** — the reading that keeps the observation in front of the user.
Classify only this: whether an issue is recurring, systemic, or a docs fix, and how it ranks against others, stays for the separate human-initiated pass where the user points the assistant at the log and the patterns become visible in aggregate — the material for deciding a real system improvement.
Nothing in this loop changes the methodology automatically; the log is inert until acted on deliberately.

Entry format (append, newest last).
Each entry must stand on its own — git and the task Archive will not reliably preserve the surrounding context, so capture enough to reconstruct it later without them:

```
## <YYYY-MM-DD> — <short title>
- Observation: <the specific process-hygiene issue, documentation failure, or ambiguity>
- Classification: <false positive | compliance miss | framework suspect> (provisional)
- Governing text: <the owner file and section that should have prevented it, or that already permits it>
- Compliant-agent test: <why exact compliance would, or would not, have prevented the outcome — a state a later agent cannot verify counts as would-not>
- Where: <file(s)/artifact + the phase or step where it happened>
- Caught by: <which review / recheck / audit / advisor analysis — or the main agent, for a self-appended entry>
- Task context: <what was being worked on — enough to picture it later>
- Expected: <what the correct state should have been>
- Resolved in place: <what was done, if anything>
```
