# Design Rationale

Why Knowledge Cairn is shaped the way it is — one document per question.
Short answers, but real ones; read the file whose question you are asking.
The distilled human-facing tour — the target experience and the shaping principles — is [../DESIGN.md](../DESIGN.md); the documents here are the deep dives.

- **Why do durable files carry `type` and `source_of_truth` frontmatter — and why only those two fields?** → [knowledge-metadata-model.md](knowledge-metadata-model.md) — the two behavioral spines, the field-vs-prose test, and the naive-reader calibration method.
- **What might be added later, and what field evidence would justify it?** → [open-questions.md](open-questions.md) — candidate additions whose need is still a hypothesis, each with the revisit trigger that would confirm it.
  Maintainer-facing; its paths are repo-relative.

Two conventions of this directory:

- `knowledge-metadata-model.md` is the **installable rationale doc**: an adopted project can install it under its `docs/knowledge-cairn/` (see the optional component in `../system/onboarding.md`) — a metadata reference to consult while editing durable knowledge in place.
  Its inline path references and frontmatter are written for that installed location, like extension docs.
  The broader rationale is not installed — read [../DESIGN.md](../DESIGN.md) from the framework clone.
- `open-questions.md` is never installed — it is the framework's own roadmap.
