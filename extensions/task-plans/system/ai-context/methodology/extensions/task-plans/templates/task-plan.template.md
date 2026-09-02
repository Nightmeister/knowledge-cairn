# Task Plan: <task slug>

- Brief Hash: `<blob hash>`
- Revision: `<positive integer>`
- State: `<ready | blocked>`
- Blocker: `<the unavailable user decision or external input preventing a ready plan>`

## Coverage

- `<brief section> / item <one-based item number>` → `<step ids>`

## Steps

### P1 — <imperative step title>

- Depends On: `<none | earlier step ids>`
- Read: <repository-relative paths, symbols, commands, or evidence verified to exist before this step>
- Act: <one reviewable state transition, including exact target paths or an evidence-producing discovery action>
- Verify: <the exact command or manual observation that checks this step>
- Complete when: <the observable postcondition that permits the next step>
- If blocked: <the specific failed assumption or result to record before replanning or asking the user>
