---
description: Hard safety boundaries an agent must never cross, and the sanctioned operations pre-authorized in this project — rules the reading agent obeys, not mechanical controls.
type: invariant
source_of_truth: here
---

# Safety

## Hard Boundaries

- [Which systems, data stores, services, or environments are **read-only references** and must never be mutated.]
- [Data that must never be **exposed** — appear in logs, tests, fixtures, commits, or prompts to external services — even where reading it is necessary work.]
- [Destructive or outward-facing operations that are off limits without explicit re-scoping — deletions, schema changes, anything that publishes externally.]
- [Anything that touches production, shared, or team-owned state.]

## Sanctioned Operations

- [Example: deploying to production from the dev machine — sanctioned on explicit request, after `verify` passes.
  Each grant with its conditions: allowed when, on whose request, after which gate.]

## Boundary Rationale

[Briefly, why these boundaries exist — what could go wrong if they were crossed; a recorded why keeps a future agent from "helpfully" relaxing a boundary it does not understand.]
