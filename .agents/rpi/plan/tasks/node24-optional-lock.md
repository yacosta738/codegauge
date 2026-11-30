# Node 24 Optional Platform Lockfile

## Route

Direct dependency-maintenance correction under RPI-006. This work repairs the existing Renovate PR #125; it does not change application behavior.

## Objective

Keep the Node 24.22.3 / `@types/node` 24.19.4 update reproducible on all supported platforms by retaining the optional CodeGauge platform-package records in `package-lock.json`.

## Tasks

- [x] Reproduce `npm ci` failure on PR #125 head: `EUSAGE`, with six optional platform packages missing from the lockfile.
- [x] Regenerate only `npm/codegauge/package-lock.json` with optional dependencies included; restore all six optional package nodes.
- [x] Run `npm ci --ignore-scripts --no-audit --no-fund`, `npm test` (6/6), and `npm run pack:dry-run`.
- [x] Push the lockfile correction to existing PR #125; do not create a duplicate PR.

## Acceptance Criteria

- `package.json` and `package-lock.json` remain synchronized for `npm ci`.
- The six optional platform package entries remain in the lockfile.
- Wrapper tests and dry-run packaging pass on local Node 24.22.3.
- Hosted PR checks pass on Ubuntu 24.04 and macOS 15.
- No optional dependency is added, removed, or made mandatory; no build/publish workflow behavior changes.
- No merge or publication is performed.

## Evidence and Risks

- PR #125 changes Node pins to `24.22.3` and `@types/node` to `24.19.4`; `undici-types` resolves to `7.24.6`.
- Baseline `npm ci` failed with `EUSAGE` and listed six missing optional platform packages.
- The fix adds only 18 lockfile lines for those optional package nodes.
- Commit `fb0efa2` updates the existing Renovate branch `renovate/node-24.x`.
- Hosted CI run `46375941584` passed `npm wrapper (ubuntu-24.04)`, `npm wrapper (macos-15)`, and `Rust and contract quality`.
- Engram is unavailable in this session; no memory mirror is claimed.

## Status

Ready

## Next Action

Wait for maintainer review of PR #125; do not merge without explicit authorization.