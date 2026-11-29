# CodeGauge quick-xml 0.42.0 Migration

## Route

Explicit SDD within the existing OpenSpec and RPI workflow. This task tracks the focused JaCoCo dependency migration as a four-layer GitHub Stack; it does not include unrelated Renovate, release, or product integration work.

## Objective

Upgrade `quick-xml` from `0.41.0` to `0.42.0` and preserve JaCoCo parsing behavior, security boundaries, validation limits, error mapping, and public result contracts.

## Authorization Boundaries

- Provider code, regression tests, dependency manifests, lockfile, SDD artifacts, and the explicitly selected stacked PR delivery are authorized.
- Do not merge without separate explicit authorization.
- Do not publish, create tags, or change release workflows.
- Preserve pre-existing untracked files and do not stage unrelated changes.

## Tasks

- [x] 1. Characterize the current contract. Keep the official JaCoCo DOCTYPE inert; reject all other DOCTYPEs and every `GeneralRef`; preserve UTF-8/encoding checks, whitespace-only text/CDATA, attribute filtering, duplicate rejection, resource limits, JaCoCo metrics, and deterministic errors.
- [x] 2. Migrate the parser API. Pin the dependency to exact `0.42.0`, update only the required lockfile graph, and adapt string-backed event/name/attribute values at the current byte-oriented grammar boundaries.
- [x] 3. Verify behavior and dependency metadata. Run JaCoCo provider and conformance tests, full workspace checks, and compare the lockfile to ensure no unrelated drift.
- [x] 4. Deliver a four-layer GitHub Stack. Push and open draft PRs only after clean preflight; supersede PR #76 after the implementation layer's hosted checks pass. Leave all merges unauthorized.

## Acceptance Criteria

- The workspace and lockfile resolve `quick-xml` `0.42.0` with Rust `1.97.1`.
- The provider accepts the exact official JaCoCo DOCTYPE without resolving it and rejects all other DTD declarations and general entity references.
- UTF-8 BOM/declaration handling, non-UTF-8 rejection, malformed XML behavior, whitespace-only content, attribute normalization/filtering, tag hierarchy, limits, descriptors, diagnostics, metrics, and schemas remain unchanged.
- Provider, conformance, full Cargo, formatting, and Clippy checks pass.
- Lockfile changes are limited to `quick-xml` and its required dependency closure.
- No release, merge, tag, or registry publication is performed.

## Evidence and Risks

- Baseline branch: `fix/quickxml-0.42`, based on `origin/main` at `99fa1d05d39e9899c89ae2f3c1dcad0e170eb60f`.
- Baseline on `quick-xml 0.41.0`: JaCoCo provider 13/13 and conformance 12/12 passed on Rust/Cargo `1.97.1`.
- PR #76 only updated the dependency pin/lockfile and failed with nine compile errors because `quick-xml 0.42.0` returns string-backed values where the provider expects bytes. Its recorded head was `81d01221cb941a41df098d1940243f188714355e`; it was closed after the replacement implementation PR passed hosted CI.
- The byte-oriented grammar is an existing security boundary. Do not remove UTF-8 validation, resolve DTD/external entities, broaden the DOCTYPE allowlist, or silently normalize unsupported entities.
- The repository has an overall recovery tracker in `.agents/rpi/plan/tasks/codegauge-recovery.md`; `RPI-005` here is its detailed, non-competing work unit.
- Candidate on `quick-xml 0.42.0`: provider 15/15, conformance 12/12, workspace 75/75; `fmt`, Clippy, workspace `check`, metadata, Python bootstrap/README, and diff checks passed.
- The real Kover `useJacoco()` fixture uses Kover `0.9.11`/JaCoCo `0.8.14`, omits only `<sessioninfo>`, and returns `COMPLETE` with three JVM symbols on both baseline and candidate.
- GitHub Stack #109 contains draft PRs #105 (discovery/proposal), #106 (spec/design/tasks), #107 (implementation), and #108 (verification/QA), each below 400 changed lines and based on its parent. Hosted runs `46263636693`, `46263698764`, `46263908991`, and `46264220320` all passed on Linux/macOS jobs.
- PR #76 was superseded by PR #107 after hosted checks passed. The four replacement PRs remain draft; no merge or publication was performed.

## Status

Working

## Next Action

Continue recovery with RPI-006: inspect the current Renovate dashboard and remaining grouped dependency updates. Keep the Stack drafts open and do not merge without explicit authorization.