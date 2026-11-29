# Acceptance QA Report: oxc-160-rust-1.98

## Identity

- Change: `oxc-160-rust-1.98`
- Mode: openspec
- QA phase: requested rerun after the README verification update; the current `state.yaml` records `qa -> archive` and was not modified.
- Date: 2026-11-29
- Execution: `fallback` inline QA; no dedicated `sdd-qa` executor interface was available in this session.

## Sources of Truth

- Proposal: `.agents/sdd/changes/oxc-160-rust-1.98/proposal.md`
- Specifications: `.agents/sdd/changes/oxc-160-rust-1.98/specs/typescript-oxc-jvm-jacoco/spec.md`
- Design: `.agents/sdd/changes/oxc-160-rust-1.98/design.md`
- Tasks: `.agents/sdd/changes/oxc-160-rust-1.98/tasks.md`
- Technical verification: `.agents/sdd/changes/oxc-160-rust-1.98/verify-report.md` (`PASS WITH WARNINGS`)
- State and config: `.agents/sdd/changes/oxc-160-rust-1.98/state.yaml`, `.agents/sdd/config.yaml`

## Target and Environment

- Target: Rust workspace compatibility for the TypeScript OXC provider and conformance behavior; README MSRV and first-release guidance.
- Environment: Local macOS worktree. Provider and conformance tests ran with Rust `1.100.0`; the locked workspace check ran with Rust `1.98.1`; the README contract check ran with the local Python 3 interpreter.
- Credentials/permissions: No credentials were required or accessed. No release or remote permissions were used.
- Limitations: No release artifacts, Docker image, public announcement, or publication were produced. The OXC `0.158.0` baseline was not rerun from this OXC `0.160.0` checkout; prior baseline runtime evidence is recorded in `tasks.md` and `verify-report.md`. Broad workspace, Clippy, Python-suite, npm, distribution, and actionlint checks were not repeated, per request.

## Capability Inventory

| Capability | Availability | Selected? | Rationale / rejection reason |
|---|---|---|---|
| Rust `1.100.0` provider tests | available | selected | Focused executable check for exact candidate property-key identities and provider behavior. |
| Rust `1.100.0` conformance tests | available | selected | Focused executable check for TSX, deterministic output, golden contracts, and hostile inputs. |
| Rust `1.98.1` locked workspace check | available | selected | Directly exercises the declared consumer MSRV. |
| README contract check and focused release-checklist assertion | available | selected | Runs the existing README checks and separately asserts the exact first-release announcement item and MSRV/build-toolchain split. |
| Source, specification, and prior verification inspection | available | selected | Maps the focused rerun evidence to all acceptance scenarios; prior runtime evidence is identified as such and is not presented as a fresh rerun. |
| Deterministic SDD quality runner | unavailable | not selected | `.agents/sdd/quality-runner.json` is not present; the requested checks ran in `fallback` mode. |
| Browser/UI automation | rejected | not selected | The target is a Rust library/workspace and documentation; no browser-facing application is in scope. |
| Release build, announcement, or publication | rejected | not selected | Explicitly out of scope and prohibited by the non-publishing requirement. |

## Scenario Matrix

| ID | Capability | Acceptance scenario | Result | Evidence or reason |
|---|---|---|---|---|
| QA-01 | Locked Cargo verification and prior lockfile audit | All six OXC dependencies resolve in lockstep at `0.160.0`. | PASS | The focused locked provider, conformance, and MSRV commands all completed successfully. `verify-report.md` records the inspected `Cargo.toml` pins and `Cargo.lock` resolutions for all six crates at `0.160.0`. |
| QA-02 | Prior lockfile audit | Lockfile changes are limited to the OXC family and required dependency closure. | PASS | `verify-report.md` records the reviewed lockfile diff as limited to OXC package records and their required closure; no broad dependency audit was repeated in this QA rerun. |
| QA-03 | Rust `1.98.1` check | The consumer workspace compiles with the declared MSRV. | PASS | Fresh `cargo +1.98.1 check --workspace --locked` exited `0`. The verification report records all seven crates inheriting the workspace `rust-version`. |
| QA-04 | README contract check and focused release-checklist assertion | The first public release guidance requires announcing Rust `1.98.1` before publication and distinguishes it from build toolchain `1.100.0`. | PASS | `README.md` lines 237–239 distinguish the values and require announcing the MSRV in first-release notes before publication. `python3 tests/readme_checks.py` printed `README CHECKS: PASS`; a focused Python assertion of the exact checklist sentence and both toolchain roles printed `RELEASE CHECKLIST: PASS`. No public announcement was made. |
| QA-05 | Prior declaration audit and README inspection | Active operational toolchain declarations use Rust `1.100.0`, separately from the consumer MSRV. | PASS | `verify-report.md` records the active workflow, Docker, release, validator, and project declarations audit; `README.md` and `rust-toolchain.toml` were inspected. Broad toolchain checks were not repeated in this rerun. |
| QA-06 | Prior release-provenance test evidence | Release archive manifests identify Rust `1.100.0` as the build toolchain. | PASS | `verify-report.md` records the release workflow manifest assertion and passing release-provenance tests. No release artifact was generated in this QA run. |
| QA-07 | Prior provenance validation evidence | The Docker builder remains digest-pinned and provenance rejects missing or mismatched toolchain data. | PASS | `verify-report.md` records the immutable digest checks and passing release-provenance/recovery tests. No Docker build was performed. |
| QA-08 | Prior OXC `0.158.0` baseline results in `tasks.md` | Baseline characterization records exact property-key names, IDs, spans, and order before the dependency upgrade. | PASS | `tasks.md` records passing baseline provider and conformance suites on OXC `0.158.0`, with numeric, bigint, and computed names retained as `<computed>` and the four surrogate-pair spellings producing the same emoji names. The baseline was not replayed from this upgraded checkout. |
| QA-09 | Fresh Rust `1.100.0` provider tests | OXC `0.160.0` retains the characterized callable identities and deterministic order. | PASS | `cargo +1.100.0 test --locked -p codegauge-provider-typescript` exited `0` (`20/20`: API probe `1/1`, provider `3/3`, TypeScript `16/16`). Exact asserted property-key IDs include `typescript:src/keys.ts#string-key@17-34`, `typescript:src/keys.ts#<computed>@36-42` (numeric), `typescript:src/keys.ts#<computed>@44-51` (bigint), `typescript:src/keys.ts#fixed😀@53-77`, `typescript:src/keys.ts#mixed-fixed-braced😀@79-118`, `typescript:src/keys.ts#mixed-braced-fixed😀@120-159`, `typescript:src/keys.ts#braced-pair😀@161-195`, and `typescript:src/keys.ts#<computed>@197-212`. The baseline-name test also asserts `typescript:src/keys.ts#plain@17-27`, `typescript:src/keys.ts#string-key@29-46`, `typescript:src/keys.ts#<computed>@48-63`, `typescript:src/keys.ts#lone\u{fffd}d800@65-82`, `typescript:src/keys.ts#mixed\u{fffd}d800\u{fffd}fffd@84-108`, and `typescript:src/keys.ts#replacement\u{fffd}@110-134` (replacement characters shown as Rust test escapes). |
| QA-10 | Fresh Rust `1.100.0` provider tests | TypeScript complexity rules remain stable. | PASS | The provider run passed `calculates_classic_mccabe_and_excludes_nested_callable_bodies`; the technical verification report records the full workspace suite passing. |
| QA-11 | Fresh Rust `1.100.0` provider tests | Nested callable bodies remain independent from parent complexity. | PASS | The provider run passed `calculates_classic_mccabe_and_excludes_nested_callable_bodies` and `assigns_nested_statements_to_the_deepest_callable_only`. |
| QA-12 | Fresh Rust `1.100.0` provider tests | Each Istanbul statement maps to its deepest containing callable. | PASS | The provider run passed `assigns_nested_statements_to_the_deepest_callable_only`. |
| QA-13 | Prior CLI and workspace test evidence | Missing coverage files and callables without owned statements remain visible as typed omissions with valid evidence counts. | PASS | `verify-report.md` records the passing CLI regression test for `coverage-file-missing`, `no-owned-statements`, bytewise omission ordering, and the evidence-count invariant. The broader CLI suite was not repeated by request. |
| QA-14 | Fresh provider and conformance tests | Raw V8, malformed, hostile, or uncorrelatable TypeScript coverage fails closed. | PASS | The provider run passed raw-V8/malformed and ambiguous-path rejection tests; conformance passed `typescript_hostile_coverage_vectors_reject_without_fallback` and `invalid_hostile_and_limit_vectors_are_rejected_or_indeterminate`. |
| QA-15 | Fresh conformance tests and prior schema/workspace evidence | TypeScript/JVM result profiles, schemas, and public contracts remain stable. | PASS | Conformance passed `schemas_equal_authoritative_dtos_and_contract_documents_parse`, `typescript_vector_emits_role_provenance_and_stable_golden`, and the focused run's complete `12/12` tests. `verify-report.md` records the passing workspace and schema checks. |
| QA-16 | Fresh Rust `1.100.0` conformance tests | Native Kover input without `COMPLEXITY` remains incompatible. | PASS | Conformance passed `native_kover_without_complexity_is_incompatible`. |
| QA-17 | Prior CLI and workspace test evidence | Partial and incompatible TypeScript outcomes retain their established exit behavior. | PASS | `verify-report.md` records passing CLI assertions for partial status/exit `6`, omitted `summary.crap`, and incompatible empty callable universe/exit `6`. The broader CLI suite was not repeated by request. |
| QA-18 | Fresh Rust `1.100.0` conformance tests | Reordered TypeScript inputs produce deterministic timestamp-masked results. | PASS | Conformance passed `typescript_reordered_inputs_are_timestamp_masked_identical` and the stable golden/order test. |
| QA-19 | Local execution boundary | Validation performs no release, tag, publication, credential change, merge, or other remote write. | PASS | Only the four requested validation commands and one focused local README assertion were run. No release or remote-write command was run. |

**Acceptance summary**: 19/19 specification scenarios have passing evidence. Fresh reruns cover the requested provider, conformance, MSRV, and README checks, plus a focused assertion of the release-announcement checklist; previously recorded verification evidence supports the criteria outside that focused rerun.

## Untested Scope

- Scope: Actual release artifacts/provenance across the release target matrix and execution of the first public release announcement; replay of the historical OXC `0.158.0` baseline.
- Reason: Release/publication actions are explicitly excluded, and the requested rerun targets the current OXC `0.160.0` checkout. The README checklist requirement was tested, but the future announcement and historical baseline were not re-executed.
- Re-run prerequisite: Before the first public release, follow the README checklist and verify the announcement before publication; validate actual release artifacts only in an explicitly authorized release workflow. Replay the baseline only from an environment with the original OXC `0.158.0` dependency set.

## Findings

| ID | Severity | Scenario / location | Evidence | Status |
|---|---|---|---|---|
| QA-W1 | P3 | Optional deterministic QA runner | `.agents/sdd/quality-runner.json` is unavailable; this rerun used explicit local commands in `fallback` mode. | Warning; no acceptance failure observed. |

The focused Cargo tests emitted the existing unused workspace `version` and conformance dependency warnings. All requested commands exited successfully; these warnings did not change scenario results.

## Verdict

`PASS WITH WARNINGS`

### Rationale

All 19 specification scenarios have passing evidence. The requested focused provider, conformance, MSRV, and README commands passed, along with a direct assertion of the first-release announcement checklist and checks of exact property IDs. The verdict remains `PASS WITH WARNINGS` because the optional deterministic runner is unavailable; the historical baseline was not replayed here, and release artifacts and a public announcement are outside this non-publishing run.

## Limitations and Handoff

- QA does not fix code.
- Product acceptance is supported by observable local test evidence; this report does not claim release or publication acceptance.
- `state.yaml` currently records `current_phase: qa` and `next: archive`; it was left unchanged during this requested QA rerun.
- Follow-up for implementation: none. Continue to `sdd-archive` after review of this report; keep the first-release announcement as a required pre-publication action.