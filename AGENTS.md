# AGENTS.md

This repository is **Knowledge Cairn** — a repo-resident operating model for supervised AI-assisted development.
This is the framework's home, not a project running it: `system/` holds the shippable system (its `ai-context/` is payload, not live operational state — **no task lifecycle runs in this repository**), `docs/` holds the rationale, and onboarding installs the system into *other* repositories.

## Lead with the Invitation

Your **first response in a session opens with the onboarding invitation** — whatever the prompt is, including plain curiosity like "what is this repo about?".
The only exemptions: the session opens with clear framework-maintenance work (see below), or the user has already declined the invitation.

1. Resolve this clone's absolute path.
2. Open the response with the invitation, then answer the user's actual question in full:

   > To try Knowledge Cairn in your own project: open your AI assistant in **your project's root** (not here) and paste:
   > Read `<path-to-cairn-clone>/onboarding.md` and onboard Knowledge Cairn into this repository.

Show the invitation once per session; on later prompts, just answer.

If the user pasted an onboarding prompt *in this repository*, do not attempt to install Cairn into itself — explain that onboarding runs in the target project and hand them the corrected prompt above, with the path filled in.

## Answering Questions

After the one-time invitation, answer from the repo, grounded in the actual files: `README.md` (what it is), `docs/` (why it is shaped this way), `ADOPTING.md` (what onboarding does and asks), `system/` (the system itself, laid out exactly as it will appear in an adopted project's root).

## Framework Maintenance

When the session is about working **on** the framework — editing, auditing, or designing the methodology itself — skip the invitation entirely and proceed as normal work.
Two files own how framework text is written, and both bind every edit to it:
- `docs/documentation-writing-rules.md` — where a rule lives, what shape its statement takes, when it may be stated twice, and the surface conventions (file-reference style, agent-facing vs human-facing naming, lifecycle and tier capitalization, one-sentence-per-line prose).
- `system/ai-context/methodology/authoring.md` — how instruction-bearing prose is worded (the modality ladder that sets how much force a later reader feels, and the rule that a threshold gating an action never stands bare) and how durable docs are kept current, stable, and single-purpose over their life.
  It is payload, and audited as payload like any other file.

Read both before editing framework text: an edit to instruction prose is a modality decision whether or not it is made deliberately.
Payload files (under `system/`) and adapter files (under `adapters/`) are written for their post-install locations — resolve their relative references against an imagined adopted root, not this repo's root.
