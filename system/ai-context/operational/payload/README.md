# Payload

Whole files destined for the durable sections, held for the active knowledge-promotion package and mirroring their target path under the AI-context root (`../../`).
Every file here carries valid frontmatter per `../../frontmatter.md` from the moment it is authored — Finalization blocks on a malformed durable doc, so conformance is cheapest now.

- A file here whose mirror path does **not** exist in the live section is an **addition** (new file).
- A file here whose mirror path **already exists** is a **replacement** (apply overwrites; git preserves the prior version).

Small edits to existing files are described inline in `../task-knowledge-promotion.md` and applied directly, not placed here.

At Finalization (on `finalize`), each file is placed at its mirror path under `../../`, the inline edits and baseline updates are applied, and this directory is cleared back to empty.
While empty, only this README remains.

Example layout:

```text
payload/
  situational/new-thing.md      # new Situational file -> ../../situational/new-thing.md
  general/rules.md              # full revised file  -> replaces ../../general/rules.md
```
