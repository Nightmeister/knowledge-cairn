# Design Rationale

Why Knowledge Cairn is shaped the way it is — one document per question.
Read the file whose question you are asking.
The distilled human-facing tour — what the system should get right and the shaping principles — is [../DESIGN.md](../DESIGN.md); the documents here are the deep dives:
- **Why do durable files carry `type` and `source_of_truth` frontmatter — and why only those two fields?** → [knowledge-metadata-model.md](knowledge-metadata-model.md) — the two behavioral spines, the field-vs-prose test, and the naive-reader calibration method.
- **Why does `ai-context/general/` start nearly empty, and where does its file set come from?** → [general-catalog-model.md](general-catalog-model.md) — the de-bureaucratization goal, the convergence argument, the human-convergent vs. AI-elevated axes, and why three subjects ship while the rest wait.
- **Why does the always-loaded router name the project's knowledge instead of holding it — and why is one General file deliberately a cache of the tree?** → [router-model.md](router-model.md) — what an always-read file may hold, why a second copy is the thing to avoid, and why one knowledge file is a cache.
- **Where does a rule live in the payload, and when may it be stated twice?** → [documentation-writing-rules.md](documentation-writing-rules.md) — the writing rules methodology audits check the payload against, plus the surface conventions all framework text follows.
- **What might be added later, and what field evidence would justify it?** → [open-questions.md](open-questions.md) — candidate additions whose need is still a hypothesis, each with the revisit trigger that would confirm it.

Read the broader rationale in [../DESIGN.md](../DESIGN.md).

In addition, [audit/](audit/) holds the methodology's self-audit prompts, their [README](audit/README.md) index, and the [shared protocol](audit/protocol.md) every prompt binds to.
