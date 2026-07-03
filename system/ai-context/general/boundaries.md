---
description: Hard safety boundaries an agent must never cross, and the sanctioned operations pre-authorized in this project.
type: invariant
source_of_truth: repo
---

# Boundaries

> Fill each section with your project's real rails and grants; a section still shown in `[brackets]` is not yet filled.
> This file and `../../AGENTS.md` ("Hard Boundaries" and "Sanctioned Operations") should agree; keep `../../AGENTS.md` as the short safety rail and grant list, and this file as the durable detail.
> Onboarding fills this file from the interview's boundaries and grants — the same decisions it writes to those rails — so it is the durable owner from the start and never thinner than the rail: every rail entry has its home here, and when the rail says more, fold it down.
> What kind of work belongs to the project is `scope.md`; this file is about what may and may not be *touched*.

## Hard boundaries

These are safety rails, not preferences.
An agent obeys what is written here.

- [Which systems, data stores, services, or environments are **read-only references** and must never be mutated.]
- [Data that must never be **exposed** — appear in logs, tests, fixtures, commits, or prompts to external services — even where reading it is necessary work.]
- [Destructive or outward-facing operations that are off limits without explicit re-scoping — deletions, schema changes, anything that publishes externally.]
- [Anything that touches production, shared, or team-owned state.]

If an operation is not obviously safe under these boundaries, do not perform it — surface the question instead.

## Sanctioned operations

The counterpart to hard boundaries: operations an agent's default caution would hesitate on, but that are normal, pre-authorized work in this project.
A written sanction is as binding as a boundary — it exists so an agent neither refuses nor re-asks for what the project has already decided.
State each grant with its conditions: allowed when, on whose request, after which gate.

- [Example: deploying to production from the dev machine — sanctioned on explicit request, after `verify` passes.]

## Boundary rationale

[Briefly, why these boundaries exist — what could go wrong if they were crossed.
Rationale keeps a future agent from "helpfully" relaxing a boundary it does not understand.]
