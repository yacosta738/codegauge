# Proposal: CodeGauge OXC Migration

## Intent

Stabilize the TypeScript provider's direct OXC dependency family at metadata-verified `0.158.0`, the latest candidate in the exploration that supports Rust `1.97.0` and is compatible with the project's pinned Rust `1.97.1`. The coordinated upgrade resolves the current cross-version OXC type mismatch while keeping fatal parse rejection and all published CodeGauge contracts unchanged.

## Scope

### In Scope

- Upgrade all six direct OXC crates together from exact `0.147.0` pins to exact `0.158.0` pins and update `Cargo.lock`: `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax`.
- Adapt the TypeScript provider to the candidate API change from `ParserReturn.panicked` to `ParserReturn.fatal_error`, preserving rejection of fatal parse diagnostics.
- Preserve callable property-key identity across OXC's WTF-8 representation change: encode lone surrogate code points as replacement character plus their four-digit code unit; when the key contains a lone surrogate, encode genuine U+FFFD scalars as replacement character plus `fffd`, matching the baseline. Preserve standalone U+FFFD scalars when no lone surrogate is present.
- Add focused provider/conformance regression coverage for callable identity (including property keys and valid lone-surrogate handling), both omission reasons with exact symbol IDs, evidence accounting, deterministic omission ordering, and invalid-source rejection.
- Preserve existing public profiles; complexity, callable discovery, and Istanbul correlation semantics; evidence completeness and omission reasons; deterministic ordering; schemas; exit codes; and fatal parse rejection.
- Add characterization tests for preserved contracts before changing production source and verify them against the current baseline. If a new test exposes a behavioral defect, demonstrate RED before the fix and complete RED-GREEN-REFACTOR. A dependency/API compile error alone is not behavioral RED; make the minimal API adaptation, then run the characterization tests against the candidate dependencies.

### Out of Scope

- Any `quick-xml` dependency change or Renovate policy edit.
- Rust toolchain or MSRV changes.
- Changes to CodeGauge profiles, metric/correlation semantics, evidence rules, schemas, exit codes, or fatal parse handling.
- Releases, publication, tags, merges, and release workflow or artifact changes.
- Agent Harness integration or unrelated provider, CLI, documentation, or fixture changes.

## Approach

1. Add focused characterization tests before modifying production source and confirm the preserved contracts pass against the current baseline. If a test exposes an actual behavioral defect, capture RED before implementing its fix; do not treat an expected API compile error as behavioral RED.
2. Update all six OXC workspace pins atomically to exact `0.158.0` versions and refresh the lockfile. Confirm registry metadata for each crate shows a non-yanked release with Rust requirement `1.97.0`; retain the existing Rust `1.97.1` toolchain.
3. Make the required `ParserReturn` field adaptation and the narrow property-key identity adapter in the TypeScript provider. Preserve parse rejection and existing diagnostics behavior, then run the characterization tests against the candidate dependency family.
4. Run the focused provider and conformance tests, then the locked workspace test suite and relevant format/lint checks. Compare outputs and assertions against the current TypeScript/OxC contract, including schemas, counts, ordering, and exit behavior; a successful compile alone is not acceptance evidence.

## Affected Areas

| Area | Impact | Description |
|------|--------|-------------|
| `Cargo.toml` | Modified | Pin the six direct OXC crates together to exact `0.158.0`. |
| `Cargo.lock` | Modified | Resolve the coordinated OXC family upgrade. |
| `crates/codegauge-provider-typescript/src/parser.rs` | Modified | Adapt `ParserReturn` fatal-error access without changing fatal parse rejection. |
| `crates/codegauge-provider-typescript/src/callable.rs` | Modified | Preserve the previous string-property identity encoding for lone surrogates and ordinary U+FFFD scalars. |
| `crates/codegauge-provider-typescript/tests/` | Modified | Add focused callable identity, omission-accounting/order, and fatal-parse contract regressions. |
| `crates/codegauge-conformance/` and TypeScript fixtures/goldens | Modified only if needed for focused contract assertions | Verify existing externally visible behavior without changing public schemas or outputs. |
| `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` | Reference only | Source of truth for profiles, complexity/correlation, evidence, determinism, schemas, and CLI exit behavior; do not modify it in this change. |

## Risks

| Risk | Likelihood | Mitigation |
|------|------------|------------|
| `0.158.0` is registry-metadata-verified but not yet build- or behavior-verified. | Medium | Verify metadata for all six crates; test the locked workspace with the existing Rust `1.97.1` toolchain before accepting the migration. |
| The renamed fatal-error field could change how parser failures are classified or reported. | Medium | Add a focused fatal-parse rejection regression and verify diagnostics and exit behavior remain unchanged. |
| OXC AST behavior for static property keys, including lone surrogates, could alter callable identities. | Medium | Add exact identity vectors for supported property-key cases and compare deterministic results. |
| A partial crate upgrade could reintroduce incompatible OXC types. | Low | Pin all six direct crates to the same exact version and verify the lockfile contains the intended family version. |

## Rollback Plan

If the candidate fails compatibility or contract checks, revert only the six OXC pins and corresponding lockfile resolution to the previous exact `0.147.0` family, and remove the provider adapter and migration-specific regression changes. Do not alter the Rust toolchain, unrelated dependencies, release assets, tags, or remote state. Preserve the failing test evidence and report the blocker before selecting another version or expanding scope.

## Dependencies

- Crates.io metadata for all six `0.158.0` packages must confirm each release is non-yanked and declares Rust requirement `1.97.0`.
- The repository's pinned Rust `1.97.1` toolchain and locked Cargo test runner must remain available.
- The existing TypeScript/OxC contract in `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` governs behavior and acceptance.

## Success Criteria

- [ ] `Cargo.toml` and `Cargo.lock` resolve all six direct OXC crates to exact `0.158.0`; no direct OXC crate remains on `0.147.0` or is upgraded to `0.159.0`/`0.160.0`.
- [ ] Recorded registry metadata confirms all six `0.158.0` releases are non-yanked and require Rust `1.97.0`; project Rust remains `1.97.1`.
- [ ] Characterization tests are added before production-source edits and pass against the baseline. Any actual behavior defect follows RED-GREEN-REFACTOR; after the API adaptation, the tests pass against the candidate family. A compile error alone is not recorded as behavioral RED.
- [ ] Omission tests assert `coverage-file-missing` and `no-owned-statements`, exact omitted `symbol_id` values, bytewise stable ordering, and `expected = measured + omitted + excluded`.
- [ ] Existing and added checks confirm unchanged public profiles, complexity and correlation semantics, property-key identity (including baseline mixed lone-surrogate/U+FFFD encoding and standalone U+FFFD), evidence completeness/omission behavior, deterministic output ordering, schemas, CLI exit codes, and parse rejection.
- [ ] Focused provider and conformance tests and `cargo test --workspace --locked` pass on Rust `1.97.1`; applicable formatting and Clippy checks pass. No release, publication, tag, merge, or remote write is performed.