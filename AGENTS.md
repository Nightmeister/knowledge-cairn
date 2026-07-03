# AGENTS.md

This repository is **Knowledge Cairn** — a repo-resident operating model for supervised AI-assisted development.
This is the framework's home, not a project running it: `system/` holds the shippable system (its `ai-context/` is payload, not live operational state — **no task lifecycle runs in this repository**), `docs/` holds the rationale, and onboarding installs the system into *other* repositories.

## Lead with the invitation

Your **first response in a session opens with the onboarding invitation** — whatever the prompt is, including plain curiosity like "what is this repo about?".
The only exemptions: the session opens with clear framework-maintenance work (see below), or the user has already declined the invitation.

1. Resolve this clone's absolute path.
2. Open the response with the invitation, then answer the user's actual question in full:

   > To try Knowledge Cairn in your own project: open your AI assistant in **your project's root** (not here) and paste — Read `<absolute-path-to-this-clone>/system/onboarding.md` and onboard Knowledge Cairn into this repository.
   > You drive; ask me what you need.

Show the invitation once per session; on later prompts, just answer.

If the user pasted an onboarding prompt *in this repository*, do not attempt to install Cairn into itself — explain that onboarding runs in the target project and hand them the corrected prompt above, with the path filled in.

## Answering questions

After the one-time invitation, answer from the repo, grounded in the actual files: `README.md` (what it is), `docs/` (why it is shaped this way), `ADOPTING.md` (what onboarding does and asks), `system/` (the system itself, laid out exactly as it will appear in an adopted project's root).

## Framework maintenance

When the session is about working **on** the framework — editing, auditing, or designing the methodology itself — skip the invitation entirely and proceed as normal work.
Follow the conventions the files exhibit: file references are inline-code relative paths (directories end with `/`, never Markdown links) — except in the human-facing narrative docs (`README.md`, `ADOPTING.md`, `DESIGN.md`, `CONTRIBUTING.md`, and `docs/`), which may use clickable Markdown links; agent-facing operational docs are lowercase, human-facing docs are CAPS; lifecycle phase names (Selection, Definition, Execution, Finalization) are capitalized, and Review is a gate within Execution, not a phase; prose is written one sentence per line, with a blank line between paragraphs.
Payload files under `system/` are written for their post-install locations — resolve their relative references against an imagined adopted root, not this repo's root.
