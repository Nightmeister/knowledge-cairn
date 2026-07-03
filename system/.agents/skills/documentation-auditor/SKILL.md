---
name: documentation-auditor
description: Use when the user explicitly asks to audit documentation integrity, check docs against code, find documentation discrepancies, or verify whether AI-context documentation still matches repository evidence. This skill is manually invoked and is distinct from task Finalization. It must investigate code/tests/scripts/schemas as source-of-truth evidence when docs may be stale.
---

# Documentation Auditor

## Purpose

Perform an out-of-cycle documentation integrity audit.

This skill checks whether AI-context documentation is internally consistent and whether it matches current repository evidence, excluding `../../../ai-context/archive/`.

It is heavier than finalization cleanup.
It may inspect code, tests, scripts, schemas, generated artifacts, and relevant evidence to determine which documentation is stale.

## Distinction From Finalization

Finalization answers:

> What changed during the completed task, and which durable docs must be updated because of that task?

Documentation Audit answers:

> Do the docs currently contradict each other or the code/repository evidence, regardless of the current task?

Do not use this skill as a substitute for ordinary task Finalization.
Do not automatically run this skill during Finalization.

## Invocation Mode

This skill is read-only.

The skill may propose exact documentation patches, but must not apply changes.
If the user asks to apply fixes, the auditor still reports only; applying targeted documentation fixes is a separate invoker action after the audit, with explicit user authorization.

## Preferred Git Context

Generally run from a clean main branch.

- Check the current branch.
- If running on a non-main branch, restrict conclusions to that branch unless the user explicitly wants a branch-specific documentation audit.

## Required Context To Read

Read:

- `../../../AGENTS.md`;
- `../../../ai-context/README.md`;
- `../../../ai-context/operational/README.md`;
- `../../../ai-context/operational/baseline.md`;
- `../../../ai-context/operational/baseline-charter.md` when a baseline delta is in scope — the size-budget numbers and exact-count rule behind the baseline over-ownership check;
- `../../../ai-context/frontmatter.md` when durable General/Situational docs are in scope — the frontmatter convention behind the frontmatter checks below;
- `../../../ai-context/general/README.md`;
- `../../../ai-context/situational/README.md` and `../../../ai-context/situational/index.md`;
- relevant General files;
- relevant Situational indexes/files when referenced by docs under audit;
- code/tests/scripts/schemas relevant to disputed documentation claims.

Do not bulk-load all Situational.

Never audit or inspect `../../../ai-context/archive/` files.
Archive preserves completed task records as written at the time.
Treat old paths, obsolete names, and older terminology inside archive entries as intentionally historical unless the user explicitly asks for a separate history-normalization task.

## Evidence Priority

When docs conflict, do not assume the newest or most authoritative-looking doc is correct.
Use this priority:

1. Current code, tests, scripts, schemas, migrations, and executable behavior in this repository.
2. Current source-of-truth General, especially the evidence hierarchy and scope boundaries.
3. Relevant evidence available in the repo or explicitly authorized by the user.
4. Operational baseline as compact last-finalized orientation and context router, not as source evidence for implementation details.
5. Situational evidence, considering age and scope.
6. Archive is out of audit scope and is not used as current truth.

If code and docs disagree, report the disagreement and identify the evidence.
Do not silently rewrite the docs unless edit mode is explicitly authorized.

## Documentation Role Rule

Current implementation detail is code-owned.
During an audit, prefer the source tree, tests, scripts, schemas, generated artifacts, and observed runtime behavior for precise facts about what exists and how it currently works.

Treat documentation as the owner of durable reasons, decisions, boundaries, evidence trails, source-authority interpretations, and routing guidance.
Some implementation summary is appropriate when it helps future agents find or understand the owner, but docs should not duplicate detailed code facts that can be verified more directly from repository evidence.

## Audit Breadth

Default to the narrowest audit that can answer the user's request.

If the user names specific files, docs, areas, claims, or discrepancies, audit that bounded area plus directly linked docs and evidence.

If the user asks generally (`audit documentation`, `check documentation integrity`) with no qualifier, run a broad top-level AI-context audit from `../../../AGENTS.md`, Operational, the General index, and obvious skill/lifecycle docs.
Expand into Situational, source evidence, code, tests, scripts, or schemas only where an apparent discrepancy requires verification.

Do not traverse all Situational, source code, tests, scripts, or schemas by default.
Do not traverse `../../../ai-context/archive/` at all.

## Documentation File Reference Rule

Committed documentation should reference files as inline-code path text, not as Markdown links.
The path text should be relative to the directory of the document that contains the reference.
Do not use absolute local filesystem paths or repo-root-relative paths unless a document explicitly defines that convention.

Directory references should end with `/`.
File references should not.
Use forward slashes.

A bare filename is a same-directory reference and must resolve there, like any other relative path.

Examples:

- same directory: `task-brief.md`
- same directory, directory: `archive/`
- child directory, file: `payload/README.md`
- different directory: `../situational/README.md`
- different directory, directory: `../archive/`

## Audit Checks

Focus on material discrepancies.
Do not nitpick wording.
These are discrepancy categories to check within the chosen audit breadth, not a mandate to inspect every repository surface on every invocation.

Check for:

- contradictions between Operational, General, Situational, `../../../AGENTS.md`, and skills;
- stale lifecycle rules;
- stale task/finalization/review instructions;
- outdated source-of-truth claims;
- docs that contradict code, tests, scripts, schemas, or generated artifacts;
- docs that present detailed code-owned inventory, exact current behavior, or implementation mechanics as durable truth when the repository evidence should be consulted directly;
- missing or stale README/index entries after file creation, deletion, rename, or repurposing;
- duplicated General split across files with divergent meaning;
- resolved issues still described as open;
- stale references to changed or retired knowledge left in live docs — the knowledge base is always-current, so a change should leave no "this used to be" narrative or pointer to a superseded rule, invariant, or decision;
- obsolete references to removed skills, agents, files, templates, or workflow phases;
- durable docs (General or Situational) missing required `type` or `source_of_truth` frontmatter, an unknown `type` value, an invalid `source_of_truth` (not `repo` or `external`), a Situational or conditionally-loaded General doc missing `description`, a Situational doc missing `load_when`, or `load_when` that enumerates task types instead of a loading condition, per `../../../ai-context/frontmatter.md`;
- committed documentation file references that use Markdown file links instead of inline-code path references, absolute local filesystem paths, repo-root-relative paths where no such convention is defined, or incorrect relative paths from the referencing document's directory (a bare filename resolves against the referencing document's own directory);
- committed documentation directory references that omit trailing `/`;
- safety-boundary drift;
- baseline over-ownership violations: `../../../ai-context/operational/baseline.md` owning detailed durable knowledge instead of routing to General/Situational, implementation-significant baseline statements without owner General/Situational pointers, field-level/source-evidence/command-output/task-history detail in the Current Capability Map, baseline deltas that bypass General/Situational promotion, or baseline size-budget violations (the budgets are always-binding invariants, not only finalization gates).

Do not treat intentionally omitted directories as discrepancies.
Do not treat an unfilled General starting point as a discrepancy: a section still showing its bracketed starter prompt is a valid steady state, not staleness — `../../../ai-context/operational/knowledge-seeding.md` makes filling optional and nag-free.
Note an all-unfilled General file at most once as informational (fill via `fill-general` when ready), never as a material or minor integrity finding, and never as drift against code; filled content that contradicts the code is still fair game.

## Non-Goals

Do not:

- implement business functionality;
- refactor code;
- audit or edit `../../../ai-context/archive/`;
- create or finalize task briefs;
- run production or out-of-boundary writes;
- rewrite docs for style or elegance only;
- expand docs with code inventory or implementation mechanics that are more accurately obtained from current repository evidence;
- broaden project scope;
- promote task-local evidence into General unless it has clearly become stable cross-task knowledge.

## Output In Read-Only Audit Mode

Use this report shape:

```markdown
# Documentation Audit

## Executive Assessment

Briefly state whether the documentation is materially consistent, partially stale, or materially inconsistent.

## Material Discrepancies

For each discrepancy:

### <Discrepancy Title>

- Severity: blocker / material / minor
- Files involved:
- Claim in docs:
- Repository/code evidence:
- Source of truth:
- Why it matters:
- Recommended fix:
- Patchability: mechanical / requires user decision

## Code-Backed Findings

List findings where code/tests/scripts/schemas clarified stale or ambiguous docs.

## User Decisions Needed

List only decisions where the fix depends on workflow, architecture, source-of-truth policy, or product scope.

## Mechanical Fixes Available

List fixes that can be safely applied if the user authorizes documentation patching.

## Non-Issues

List important apparent discrepancies that are intentionally not issues.

## Suggested Next Prompt

End with the shortest useful next prompt, for example:

- `apply the mechanical documentation fixes from the audit`
- `decide between the two General options for <topic>`
- `run a narrower audit of <area>`
```

## Patch-Proposal Handoff

If the user explicitly asks for fixes that can be applied:

- propose only targeted documentation patches supported by audit evidence;
- when proposing documentation file-reference fixes, use inline-code path text, make each path relative to the directory of the file being edited, and use forward slashes;
- do not patch code or documentation as part of the skill;
- do not make architecture/product decisions without user approval;
- list unresolved user-decision items separately;
- state which discrepancies are mechanically fixable and which remain decision-bound.

## Methodology Feedback

When the audit surfaces a discrepancy or ambiguity worth later methodology attention — for example a framework documentation failure, a rule with no enforcement point, or drift the system silently permits — note it as a methodology-feedback observation.
The auditor is read-only and does not write the feedback log; the **invoker** surfaces these to the user and appends each to `../../../ai-context/methodology-feedback.log.md`, using the entry format in `../../../ai-context/task-lifecycle.md` (Methodology Feedback).
Do not judge whether the observation is recurring, systemic, a documentation fix, or an automation feature — that is decided later, by the user reviewing the log.

## Skill Boundaries

This skill is manually invoked only.
It must not be triggered by ordinary Finalization unless the user explicitly asks for a full documentation integrity audit.
Finalization may include brief documentation promotion and cleanup caused by the completed task; this skill handles broader, heavier documentation/source-of-truth audits.
