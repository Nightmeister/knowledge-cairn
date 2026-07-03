---
description: Orientation map — the system's major pieces, why they are shaped this way, and where to look first.
type: map
source_of_truth: repo
---

# System Map

> Fill each section with your system's reality; a section still shown in `[brackets]` is not yet filled.
> This is a `map`: routing and reasons only, never authoritative detail — the code owns what exists and what it does; the Stack & Structure section of `../../AGENTS.md` holds the compact stack facts; `../operational/baseline.md` owns current operational state.
> Record what a fresh agent cannot quickly get from the tree: the intended shape, the reasons behind it, and where to start reading.

## The shape

[The major pieces and one line of responsibility each — name them by role, not by directory.
A piece earns a line here when work regularly needs to know it exists; this is not a module inventory.]

## Why this shape

[The constraints and decisions that produced this architecture — the reasons the code cannot show.
Include the choices that look odd but are deliberate, each with its why; an unexplained oddity eventually gets "fixed" by someone helpful.]

## Where to look

[Routing pointers for the questions tasks actually ask: "for domain X, start at …", "the behavior of Y is documented by its tests at …", "the contract with Z is owned by …".
Point at owners; do not restate their content.]

When an entry outgrows a pointer, move the detail to a Situational file with an index row and link it from here.
Never inventory files or paraphrase behavior — both drift the moment code moves; point at the owner instead.
