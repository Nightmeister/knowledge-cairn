# Extensions

Optional add-ons to core Cairn.
**Core ships with zero awareness of any extension** — no extension conditionals, no plugin registry, no hooks.
Each extension instead wires its own **seams** into the core files at install and removes them at uninstall.
Install one only if you want it; most projects start with none.

Bundled extensions live in their own subdirectories and install only on request; core remains unchanged until an extension's seam walk runs in a target project.

| Extension | Purpose |
|---|---|
| `<cairn>/extensions/initiatives/` | coordinate several independently finalized tasks toward one larger result, preserving task-local work while accumulating separate aggregate history |

Path references in this file resolve against the **target project root** — the repository an extension installs into — not this directory.
A path prefixed with `<cairn>/` instead resolves against the Cairn clone root.

## Installing and Uninstalling

Cairn has no installer program.
**You — or an agent you direct — are the installer**, and install/uninstall are *semantic* operations, not patch application.
Core is LLM-English and is expected to be hand-edited, so an installer must **never assume core is in a pristine state**.
It works from a starting pointer (the extension's seam list), reads the *actual* current state, and reconciles by meaning — proceeding when the fit is clear, and stopping to ask the user when it is not.

Each extension's `README.md` carries a **seam list**: every edit the extension makes to core, described richly enough to be found under drift and reversed cleanly.
Install reads the list forward; uninstall reads it backward.

### Install Procedure

1. Start from the extension's seam list.
2. For each seam, read the actual state at its **anchor** and classify it: **already present** (skip — idempotent), **absent with a clear anchor** (apply), or **anchor missing or diverged** (do not guess).
3. If every seam is present-or-cleanly-appliable, apply them — **additively**, preserving the user's surrounding edits; never overwrite a whole core file.
4. If any anchor is missing or ambiguous, or two seams conflict, **stop and ask the user focused questions**.
   Report what you found and what you need to know.
5. Install is idempotent and doubles as **repair**: a half-present install reconciles to complete rather than duplicating.
6. Report what was applied, what was assumed under drift, and anything deferred.

### Uninstall Procedure

1. Seed from the extension's identifiers — its files, skill names, and distinctive phrases (the seam list's **detect** signatures) — run in reverse.
2. Sweep core for the extension's footprint.
3. For each hit: remove it cleanly, or **heal** it — a sentence that mentions the extension *among other things* is rewritten, not deleted, and no dangling reference is left behind.
    (This is the always-current scrub, defined in `ai-context/methodology/authoring.md`, Maintaining Durable Docs, aimed at one extension.)
   When a reference is entangled with the user's own edits, ask rather than guess.
4. Report any residue you would not remove without confirmation.

### Principles

- **Extension owns its wiring; core stays unaware.** Fresh core reads as if no extension exists.
- **Never assume pristine** — read and compare before writing.
- **Detection over registry.** "Is X installed?" is answered by finding its seams in the actual files, not by trusting a stored manifest (which can itself drift).
  There is deliberately no active-extensions registry.
- **Bounded autonomy.** Proceed on cosmetic or recognizable drift; halt on structural divergence with *specific* questions.
  Human-gated, like the rest of Cairn — the installer executes mechanical wiring and proposes; the user decides on genuine ambiguity.
- **Reversible in meaning, not necessarily in bytes.** Uninstall's target is core that *reads as if the extension was never installed* — no hole, no dangling reference, natural prose.
  Exact textual restoration is a welcome bonus, not a gate; a minor rewording from a semantic heal is acceptable.
  Install is likewise idempotent and doubles as repair.

## Seam-List Schema

Each seam in an extension's `README.md` carries:

| Field | What it holds |
|---|---|
| **intent** | what capability the seam wires, in plain terms — so "equivalent under drift" is judgeable and uninstall knows what hole it is healing |
| **anchor** | the *semantic* location, not a line number (e.g. "the Skills table in `AGENTS.md`") |
| **canonical** | the exact text at an edit seam's pristine-core anchor, or the exact source artifact for a new-file seam — a reference target, not a match key |
| **detect** | the signature that answers "is this already here?" (a skill name, filename, or distinctive phrase); also what uninstall greps for |
| **reconcile** | acceptable drift and what to do about it |
| **stop-and-ask** | the conditions that must halt install/uninstall |
| **heal** | how to remove on uninstall without leaving a hole |
