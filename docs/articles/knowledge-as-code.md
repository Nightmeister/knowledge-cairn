# Knowledge-as-Code

*The repository remembers the code. Nothing remembers what you learned writing it.*

Three weeks ago, production taught you something undocumented about your payment vendor: under load, the same payment could report `failed` and then, moments later, `completed`. The reports raced your workers; a saved `failed` webhook replayed after a `completed` one and overwrote the `paid` order status to `unpaid`. Once the logs gave up the sequence, the call was easy: retries would re-fetch the vendor's current status and never replay a saved body, so you deleted the replay path outright. The discovery and the fix cost you an afternoon.

Today you open a fresh session with your coding agent and describe the next feature, which uses the same payment event in a different service. Following the vendor's guide, the agent confidently gives it the by-the-book treatment: store each webhook body and replay it on failure.

This is not a model failure. The repository preserved the accommodation inside the first handler, but not the vendor behavior as project knowledge. The deleted path left no line of its own, the surviving re-fetch looked like ordinary inefficiency, and the commit said *"fix webhook handling"*, which is both accurate and not very useful. The reason lived in a conversation. The transcript still exists, somewhere in your assistant's history; it is just not part of the project, and no future session, yours or a colleague's, starts by reading it.

## Two Kinds of Amnesia

When you close the tab, some context goes cold: what exists, where it lives, how it connects. A fresh session pays a tax to reconstruct that *orientation*, but the repository still holds the evidence. Keeping it warm is largely a caching and retrieval problem: tractable, and tooling vendors are actively on it.

The other loss — and the one this article is about — is *project knowledge*: what the project learned and decided while the work was happening. How much of it you can get back is a gradient.

At the recoverable end are discoveries: how the batch job behaves under load, the invariant the payment flow silently depends on, whatever that two-hour debugging session established. If the finding was never recorded, getting it back may require repeating the investigation. That is not impossible; it is expensive, and the conditions that produced the answer may no longer exist.

At the other end are decisions and intent: why you chose this queue over that one, which alternative you rejected and what killed it, which tradeoff you accepted, what you meant to be binding. If none of that entered the record, there is no authoritative way to recover it. You can make a new decision; you cannot discover the old one.

This applies regardless of where the knowledge came from: inside or outside the project. A published vendor limit may be retrieved in seconds; an undocumented race may take another afternoon to reproduce; the reason the team chose its accommodation cannot be re-measured at all. What matters is whether an authoritative source remains, and what recovery costs.

That gradient matters because agents fill gaps by *inference*. Inference can reconstruct orientation from evidence that remains. It can guess at discovered behavior, but cannot know without repeating the investigation; and it cannot reconstruct unrecorded intent at all. When it tries, what I usually get is confident fabrication.

Most context tooling works on the **provide loop**: getting existing context into the model. The unsolved half is the **capture loop**: getting what the work learns back into the project. What capture files today is what provide serves tomorrow.

![Diagram contrasting two loops in AI-assisted development. A solid blue "provide loop" carries code, docs, and history from the repository into a work session - the half being solved. A dashed orange "capture loop" should return discoveries, decisions, and open questions - the neglected half. Code already returns separately. Caption: "The way in is being solved. The way back is not."](knowledge-as-code-two-loops.png)

This article is about what makes that second loop trustworthy; first, why the obvious version fails.

## The Diligent Secretary

None of this arrived with AI; tribal knowledge is among the oldest chronic conditions in software. Every long-lived project has a README, tickets, Slack threads, decision notes, maybe an architecture diagram — and, for everything else, whoever was in the room. The problem is not an absence of *documentation*; it is that the scattered records do not add up to *working memory* for a reader arriving cold: what is true, what was decided, what is still open, what must not be touched.

Human teams have survived because people persist across conversations: *someone* usually remembers. With a fresh agent session, the loss becomes immediate. You are still there, supervising; what is missing is *osmosis*. A colleague absorbs project memory by presence — the standup remark, the overheard objection, the comment on the PR. An agent absorbs only what is typed: what nobody types again is gone, and what gets written down instead will be trusted blind. Every session is a new hire's first day; every session, you give the same briefing. Worse, where you would smell that a document is stale, a model is far readier to bind it as current truth — and act on it.

The old prescription is a *diligent secretary*: someone who captures each material fact when it appears, files it where the next reader will find it, keeps it reconciled with the code, and flags contradictions instead of smoothing them over. Nobody wants that job: its cost lands on the person doing the work today; its value accrues to whoever arrives later. **AI is the first worker in the room that does not mind the paperwork**: capturing a fact in-flow costs an agent almost nothing, and it does not get bored on the four-hundredth entry.

## Unreviewed Authority

So the obvious move — and the one the ecosystem is currently making — is to give the secretarial job to the agent itself. Let vendor memory carry lessons across sessions, instruct the agent to append each one to `AGENTS.md`, or skip the filing altogether and point retrieval at the transcripts your tools already keep, and project knowledge should accumulate as a by-product of the work.

The temptation is genuine; the trap hides in the successes. Whatever the agent files today, the next session treats as ground truth. A wrong "fact" written down in July is an instruction obeyed in September, by your agent or a colleague's, with no idea the fact was never checked. Retrieval over raw transcripts is the same failure wholesale: the record holds every guess that was overturned alongside the conclusion that overturned it, with nothing to mark which is which. Memory silently becomes authority, and *nobody reviewed the promotion*.

**Once memory becomes authority, the hard problem is governance.** Capability still matters: a stronger, cheaper agent can check evidence, repeat an investigation, surface contradictions, and turn an assumption into a supported fact. But of the distinctions that guide future work — true versus assumed, decided versus still open, binding versus merely observed — only the first can be settled by investigating the world. The other two depend on *whose word counts*. A decision is not out in the world waiting to be re-measured, and neither is what you meant to make binding; for those, the record of your word is *all there is*. Better models can reduce the burden of preserving that record; they cannot make the need for it disappear.

## Eight Words, Four Actions

Even with capture guaranteed and every promotion reviewed, one more trap remains, and a single sentence is enough to demonstrate it. Suppose your reviewed, trusted knowledge base contains this: *"The cash field reflects the bank account balance."*

Do you understand that sentence? You probably said yes. Now: your agent is mid-task and finds code where the cash field does *not* match the bank balance. What happens next depends entirely on what the agent *decided* that sentence actually means:

- A **requirement**? Then this is unfinished work: perhaps go implement it.
- A **rule**? Then this is a live bug: stop and flag it.
- A **target**? Then nothing is wrong yet: this is where the system is headed, not where it stands; leave the code alone.
- A **definition**? Then the code contradicts a description of reality: the doc is stale or the reading is wrong; verify before touching anything.

![Diagram: a trusted knowledge base holds "The cash field reflects the bank account balance." The agent finds the cash field not matching the bank balance; what happens depends on what it decided the sentence means. A requirement? Unfinished work: perhaps go implement it. A rule? A live bug: stop and flag it. A target? Not where it stands, where it is headed: leave the code alone. A definition? The doc is stale or the reading is wrong: verify first. Same eight words, four different actions.](knowledge-as-code-four-actions.png)

Same eight words, four different actions. A human in the room disambiguates from a hundred contextual cues; an agent arriving cold picks one — confidently.

Now look at a typical `AGENTS.md` file: the modality soup of requirements, conventions, wishes, and warnings in one undifferentiated bullet list. Knowledge written for a machine reader has to carry its force explicitly — binding, descriptive, aspirational, historical — and this is an open frontier for the whole industry, not a solved problem anyone can import. RFC 2119 has marked requirement *strength* (MUST, SHOULD, MAY) since 1997, but strength is not *kind*: a MUST on the cash-field sentence still cannot tell an agent whether the mismatch it just found is a live bug or unfinished work.

Google's [Open Knowledge Format](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md) makes the boundary visible. Version 0.2 standardizes provenance, trust, freshness, lifecycle, and attestation, but arbitrary knowledge types remain producer-defined. The eight words above can arrive typed, sourced, fresh, and human-reviewed — and still leave the agent to decide what a collision means.

## The Capture Loop

What would a functional capture loop look like? The failures above dictate the requirements.

* Capture must ride a step that has to happen anyway: by construction, not as a remembered duty, because remembered duties lose to pressure.
* Knowledge changes must land as reviewable diffs, versioned next to the code they describe. Nothing becomes durable without a human gate, because ungated memory becomes unreviewed authority.
* Superseded knowledge must be deleted, not accreted: the past belongs in version history, not in live files a literal-minded reader will trust.
* Each piece must make clear how the reader should treat it, rather than merely what genre a human would shelve it under: *"decision notes, March"* is a shelf; *holds unless explicitly changed* is a treatment.

Concretely: the day the webhook lesson landed, filing it could be a short addition to a file the repository already owns —

```diff
 ## Payment webhooks
+- **Observed behavior** — Production logs, 2026-07-06: under load, the same payment can report `failed`, then later `completed`; webhook processing order is not authoritative.
+- **Standing rule** *(owner: payments)* — A webhook body is a notification, never retriable state. On first processing or retry, queue the payment ID, re-fetch the payment, and record the vendor's current answer. Never replay a saved status body.
```

— arriving in the same pull request as the replay deletion it explains, readable in ten seconds, refusable with one comment. Note the altitude: the rule names the provider race and its treatment, not the deleted replay path that first met it, so the lesson outlives the code that taught it.

Diffs, review, versioning, explicit semantics, history in the log: we have made this move before. *Infrastructure-as-code* put executable descriptions of desired state under versioned review; *docs-as-code* did the same for prose written for human readers. This move is closer to the second, but the roles are different: the machine now stands at *both* ends of the page, writing it and acting on it. The human holds the one seat that cannot be automated: the reviewer's. Automate it anyway, and you have merely rebuilt unreviewed authority one level up. That is the discipline the title has been promising: **knowledge-as-code**.

The move has a nearer relative than either precedent, and it deserves naming: Architecture Decision Records have been putting decisions in the repository (markdown, reviewed in pull requests) for over a decade. ADRs got the medium exactly right. Their purpose, however, is durable decision history, not a complete statement of current project knowledge. An ADR log is a shelf done well; a capture loop can build on ADRs rather than replace them, as the live record also carries discovered behavior and retires statements once they stop governing.

Whatever machinery you choose, two properties of the record are non-negotiable: **changes you can see and refuse, and changes that travel with the code**. A knowledge update must surface as a *readable delta* that a human can reject before it becomes authority; and knowledge must ride the same commits as the code it describes, so the two land — and revert — together. A wiki can provide visible history, but its changes do not naturally travel with the code; a vector database can retrieve the record, but it cannot replace the readable source it indexes.

One familiar channel already passes both tests: the code comment, versioned, diffed, riding the very commit it explains; it is this pattern at its smallest scale, and the opening story shows both its worth and its edge. A comment on the re-fetch could protect the existing handler; it could not explain the replay path after that path was deleted, and it would not reach a second consumer that never opened the handler. That is the medium's limit in general: a comment needs a line to sit on and a reader who visits it. A rejected alternative, a compliance constraint, a rule whose first code is gone: the knowledge file is the comment with the line requirement removed. Keep the record in the repo; retrieve over it however you like.

## The Discipline, Not the Tool

A tool can make the discipline *cheap to keep*; none can *keep it for you*: someone still has to read the diffs, retire what the project has outgrown, and decide whose word *counts*. And none of it is worth running everywhere: a weekend script can live and die in chat memory. The discipline pays where the project will outlive many sessions and many decisions, where the reconstruction tax compounds instead of expiring with the repo.

The obvious objection is that the reviewer's duty will decay too; rubber-stamping is the oldest failure of human gates. The willing secretary at least shrinks that duty: the machine writes, and you review a short draft in the same place you already review code.

The failure modes are not symmetric. When a documentation initiative decays, capture stops; the knowledge is simply gone. When this gate decays, capture continues; what degrades is scrutiny, not memory. A wrong fact can still slip through and be obeyed months later, and deleting it doesn't undo the work it shaped. But it lands with a paper trail: visible, dated, attributable. Its downstream effects can be traced from a record instead of reconstructed from somebody's chat history. Review deferred is review still possible; a conversation offers no review to defer. The discipline fails *with evidence*.

But here is why it is worth keeping. The model is rented — same rent, same model, for everyone — and it improves on someone else's schedule. What you feed it is the part you own, and it improves by curation: capture what matters, correct what changes, delete what no longer governs. A repository legible to a reader arriving cold, human or machine, starts each session from the best of what came before.

Now replay it with the record in place. Three weeks ago the lesson lands in the payments file, in the same pull request that deletes body replay. Today the provide loop has something to provide: the agent reads that rule before proposing the resilience change and keeps retries keyed by payment ID, with a fresh fetch instead of a saved status body. Nothing dramatic happens.

*And that is the whole point.*

---

*If you want to see one implementation of this pattern, [Knowledge Cairn](https://github.com/escogido/knowledge-cairn) is on GitHub. If you built your own loop, I would like to hear what it taught you.*
