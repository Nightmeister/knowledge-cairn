# General Knowledge

General holds broad, always-or-often-loaded durable knowledge: long-lived rules, boundaries, terminology, invariants, and broadly-binding requirements — anything a typical task needs regardless of which slice it is.
It is the highest-priority tier (the name understates that): when in doubt, a task loads General.
Breadth, not kind, is what places knowledge here.

Use General when planning or implementing work that depends on project-wide knowledge.
Do not put slice-specific items — a one-off requirement, a field mapping, an endpoint trace, a temporary note — here; those are Situational, Operational, or archive.

## Files

The files below are **generic starting points** shipped with the system.
Edit them to fit your project, or replace them.
Add new General files as stable cross-task rules emerge.

An unfilled General starting point is signaled by its remaining `[bracketed]` section prompts, not by any whole-file generic flag.
Filling is per-section and may be partial, so judge a file's filled-ness by scanning for the bracket prompts that remain, not by a single generic-versus-filled flag.

- `project-charter.md` — what the project is, who it is for, what good looks like, and what it is not.
- `system-map.md` — orientation: the major pieces, why they are shaped this way, and where to look.
- `conventions.md` — the project's own rules no tool enforces: patterns to follow, patterns to avoid.
- `evidence-hierarchy.md` — who wins when sources of truth disagree: the resolution order for competing evidence.
- `scope.md` — what belongs to this project now, and what is out of scope for now.
- `boundaries.md` — hard safety rails an agent must never cross, and the sanctioned operations pre-authorized here.
- `glossary.md` — shared terminology.

## Inclusion Guidance

Load General files selectively unless a task asks for broad General review.

Weigh each against the task:

- `project-charter.md` — most tasks: what the project is and is for.
- `system-map.md` — when choosing where code, tests, or docs go.
- `conventions.md` — any code-writing work.
- `evidence-hierarchy.md` — when sources conflict or evidence must be weighed.
- `scope.md` — when a request might sit outside the project's bounds.
- `boundaries.md` — any file-changing or outward-facing work.
- `glossary.md` — when domain terms are unfamiliar or ambiguous.

Load other files only when the task touches their domain.

## Promotion Rules

Promote information into General only when it is stable across tasks **and broadly applicable** — the working test is frequent-load benefit: would many tasks gain from having this loaded? Purpose, broadly-binding rules, boundaries, and terminology clear it; anything only one slice needs is Situational, not General.

When promoting information into General, include brief rationale if the reason for the rule affects future planning, implementation, validation, or scope control.
General rationale should explain why the rule exists, not repeat detailed evidence.
Keep it concise: normally 1–3 sentences or a short `Rationale:` paragraph.

General should route by responsibility, evidence hierarchy, safety boundary, and decision boundary.
Do not use General as a live code inventory: current files, runtime values, module contents, and implementation status are owned by the source tree, generated schemas, tests, and `../operational/baseline.md`.
When implementation detail is directly recoverable from code or executable artifacts, General should point to the owner and record the durable reason or constraint instead of restating the detail.

Put detailed evidence, source traces, alternatives considered, mappings, and verbose reasoning in Situational instead.
Link or refer to the relevant Situational file when the rationale depends on detailed discovery.

Keep these out of General:

- task brief plans;
- one-off task progress or archive evidence;
- endpoint-level or schema-level discoveries;
- field-level payload mappings;
- sampled artifact findings;
- temporary implementation notes.

Those belong in Operational, Situational, or archive.

General is also not the home for **user-facing orientation or repo furniture** — license, contribution and community process, homepage links, how an end-user installs or backs up. These are about the project but no coding task gains from loading them: mine such a doc for any developer-facing rule it carries, and skip the rest.
