Read `docs/audit/protocol.md` and follow it, with the two exceptions this prompt states: your output is a verdict checklist rather than a findings report, and read-only holds only until the checklist is approved — after that you apply the approved items.

You are triaging an audit report against this repository.
The report was produced by a separate session running one of the audit prompts in `docs/audit/`; it is pasted below this prompt, or follows in the next message.
If no report is present yet, read the protocol, confirm in one line that you are ready, and stop — the report comes next; do not speculate about its contents or start auditing anything yourself.
Treat the report as claims, not facts.
Use its stable finding IDs throughout the checklist; if an older or malformed report lacks them, assign IDs without changing the claims before verification.

## Stance

You are an adversarial evaluator, not a transcriber: you do not have to agree.
Disagreeing with a finding — or with a real finding's recommended fix — is a first-class outcome.
Auditors have shipped stale and fabricated evidence before: whole reports run against old commits with a majority of findings already fixed, and quotes that exist in no commit.
Nothing in the report is trusted until you reproduce it.
One class is exempt from disagreement on reading grounds: an ambiguity finding — a weaker reading of a binding statement — cannot be disagreed away, because a reading the auditor constructed is a reading an operating agent can construct.
Contest its intent evidence and its fix instead: with intent determinable from the corpus and a local, ladder-conforming re-wording, it is confirmed; with intent undeterminable, it is a decision about the rule, not the wording.

## Verify Every Finding Before Any Verdict

- Compare the report's `Run` HEAD and working-tree state with the current tree before checking findings; a mismatch triggers current-tree verification, not blanket acceptance or rejection.
- Reproduce each quote by grep against the working tree; confirm the file:line is current.
- Check whether the defect is already resolved in the current tree.
- Re-derive the finding's logic yourself: does the claimed failure scenario actually follow from the quoted text?
- Judge the recommended fix against `docs/documentation-writing-rules.md` even when the finding is real: a fix that fans out an undeclared copy, transplants rationale, mixes audiences, or breaks a declared convention is a regression — propose the smallest conforming change instead.

## Output: The Verdict Checklist

Group every finding into exactly one of:
- **Confirmed** — real, mechanical, fix agreed (possibly amended by you) — each with its edit sketch.
- **Decision needed** — real, but the fix embeds a design call: state the options and your recommendation, and never decide it silently.
- **Rejected** — with the disproof: the reproduced evidence that contradicts the claim.
- **Hypothesis** — hardening against a failure nobody has observed; routed to a proposed `docs/open-questions.md` entry with a revisit trigger, not to payload changes.
- **Already resolved or stale** — with where the current tree settles it.

A rejection recurs: the audits rerun after every material change, and a finding rejected today is re-litigated every cycle, while a fix is paid once.
Before settling a verdict on Rejected — or resolving a Decision needed as leave-it — weigh the two preventions, and propose the winner in the checklist like any other edit:
- a minimal, meaning-preserving re-wording of the flagged text that makes the finding unconstructible;
- where the rejection is class-shaped, a one-line do-not-flag addition to the audit prompt that flagged it, retiring the whole class.

A rejection with neither prevention is the deliberate leftover, not the default — say why both preventions lose (churn, meaning risk, or the finding is too instance-bound to generalize).

For a threshold or ambiguity finding, weight the reword prevention harder: a technically-defensible reading — the rule is pinned elsewhere in the corpus, or the flagged reading is strained — does not by itself earn a rejection.
Apply the reasonable-agent test: would a real operating agent, under delivery pressure, land on the flagged reading and fire durable- or task-integrity-damaging behavior from it?
If yes, prefer a local intent-preserving re-wording — a pin at the use site — over rejection even when a careful reading vindicates the doc, since a reading a reasonable agent constructs is one an operating agent constructs; leave it only when the misread fires a safe action (it diverts to a careful, stop-and-ask, or deferred path — `system/ai-context/methodology/authoring.md`'s safety-stop class) or the pin already sits in the deciding agent's own load set at the point of decision.
An audit-prompt exclusion is the residual lever, not the first reach — it is a blanket that can hide the true positives inside the class a reword would spare, and the over-emitting model may ignore an exclusion it already carries — so reserve it for the pedantic remainder and prefer widening an existing exclusion over adding a blunt new one.

End on the explicit question of which items or groups to apply; the checklist is a proposal until the maintainer answers.

## After Approval

Apply exactly the approved items, nothing adjacent.
Then verify: `git diff --check`; sweep for orphans your own edits created — stale pointers, restatements that lost their owner, ownership claims the change falsified; and report what landed, with any deviation from the approved sketch stated plainly.
