Read `docs/audit/protocol.md` and follow it throughout.

You are running the routing audit of the Knowledge Cairn payload: every edge by which an agent loads context, hands off control, or carries provenance.
Judge how the reader reaches material and what each pointer makes the reader do.

## Scope

The audited set is exactly `system/AGENTS.md`, `system/CLAUDE.md`, every Markdown file recursively beneath `system/ai-context/`, and every `SKILL.md` directly beneath a skill directory in `system/.agents/skills/`.
When an in-scope edge names a target outside that set, open the named target only to test resolution and target truth; it does not become an edge source.

## Build the Edge Graph First

Derive the frames and their routing edges from `system/AGENTS.md` (Required Startup Context and Skills), each first-hop document's conditioned second hops, and each skill's Required Context.
For every edge, record its origin frame and moment, source file and section, target file and section, condition, and kind: context (`read`, `load`), handoff (`follow`), or provenance (`defined in`).
Exclude from the graph any path that the governing verb directly creates, updates, copies, compares, or deletes; it is an action operand, not an edge.
A list or index that a key is resolved or matched against is an operand of that lookup, not a missing context edge — the lookup reads it inherently.
So is an index enumerated to read every file it lists: the enumeration reads the index by definition.
Count edges per source file.

## Walk Each Edge in Graph Order

Start at each frame entry, then follow its edges in the order their conditions can fire.
The graph built above supplies every later check; do not construct a second pointer inventory or a separate frame model.

1. **Declared behavior.**
   A context edge uses `read` or `load` and states the condition or action it precedes at the site or in the enclosing procedure step.
   A handoff edge uses `follow` and states its trigger at the site or in the enclosing procedure step.
   A provenance edge uses `defined in`; provenance never implies loading the target.
   A same-file locator is navigation, not an edge.
   Bare `see`, `per`, unexplained path parentheticals, and related-material references declare no edge behavior: transcribe them to the behavior they actually perform or trim them.
   An inflected pointer — `following <target>`, naming the procedure or section it directs the reader to act under — is not a bare reference: resolve it to the `read` or `follow` edge its clause performs, the same as the imperative form.
2. **Need and locality.**
   State what changes for the reader because the edge exists.
   A context target already available before the edge fires is redundant unless this occurrence performs a distinct handoff or provenance job.
   An edge whose only useful reader sits at another origin is relocated there only with that origin, moment, and condition named; relatedness is not a relocation proof.
3. **Target truth.**
   Confirm the target and named section supply the procedure, ownership, or detail the edge claims.
   Run this check only where the reference resolves mechanically.
4. **Condition and reachability.**
   Every second hop states the condition that loads it.
   A rule reachable only through three or more hops, or through a chain with a missing condition, is unreachable in practice — hops count from the document loaded and operative when the rule fires, and a loaded operative document re-anchors the count.
5. **Arrival.**
   A load, read, or act-at-frame directive is self-gating when the reader reaches it only after its own precondition is already settled.
   Recast an inert trigger as scope only after confirming an external edge delivers the target at the right moment; if none does, repair the graph rather than polishing the inert line.
   A restrictive mode guard (`use this skill only when…`) is not self-gating: wrongful dispatch reaches it while its precondition is unmet, and its job is to stop.
6. **Provenance fitness.**
   Judge the marker with the local statement it qualifies.
   A necessary copy or preview keeps its statement and marker; an unnecessary one loses both, never the marker alone.
   A preview retires when every firing frame already loads its owner before the rule is needed.
   A preview cannot substitute for an owner the frame's procedure requires loading; the absent context edge is the finding.
7. **Frame weight.**
   Record each frame's approximate always-loaded line weight and the line weight of every conditioned load while the graph is in hand.
   Report a file preloaded into a frame with no condition under which that frame's reader acts on it, and the same target preloaded twice through independent edges.

## Output Additions

In the template's `Inspection Ledger`, summarize the derived edge graph with per-source edge counts and always-loaded and conditioned line weights; do not dump the raw edge inventory.
Use the applicable transform as the finding's `Defect class`: transcribe reserved pointer language; trim a no-effect edge; relocate an edge; correct a false semantic target or ownership claim; repair condition, reachability, arrival, or a missing edge; retire or correct provenance; remove irrelevant or duplicate preloading.
For every finding, put the origin reader and moment, the edge kind and condition, and any destination frame/moment proof in `Audit proof`; `Execution effect` states the wrong load or follow action produced.
