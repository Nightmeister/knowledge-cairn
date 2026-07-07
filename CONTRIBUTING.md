# Contributing

Knowledge Cairn is young and shaped by field use.
The most valuable contribution isn't a pull request — it's a report of what happened when you actually ran the system on a real project.

## Field Reports (the Main Ask)

If you adopted Cairn, or ran onboarding and stopped partway, open an issue using the **Field report** template.
Useful even if nothing went wrong — "this matched cleanly" is signal too.
Reports that speak to an entry in [docs/open-questions.md](docs/open-questions.md) are especially valuable: several candidate designs are explicitly waiting on real-project evidence to show whether they're needed at all.

## Bugs and Friction

Something in `system/` gave an agent contradictory instructions, a seam list didn't match reality, or a doc referenced a file that doesn't exist — open an issue with what you were doing and what broke.
Include the project type/stack if it's relevant to reproducing it.

## Pull Requests

Small, well-scoped fixes (typos, broken references, a clearer sentence) are welcome directly.
For anything that touches the methodology itself — the lifecycle, a skill's behavior, the knowledge-tier model — open an issue first.
Cairn is a single coherent design; a change that reads as a local improvement can still conflict with a constraint elsewhere in it, so it's worth aligning before you write the diff.
Prose here is one sentence per line — match it, so diffs stay sentence-sized.

## Questions

Open an issue, or start a thread in Discussions if it's not issue-shaped — a quick impression, a "did I understand this right," a half-formed idea.
