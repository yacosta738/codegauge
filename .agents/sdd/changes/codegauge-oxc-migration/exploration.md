# OXC Family Migration Exploration

## Current State

All six direct OXC crates are pinned to `0.147.0`. Renovate opened six separate `0.160.0` upgrades, which combine visitor/AST types from `0.160.0` with direct types from `0.147.0`; this version skew explains the reported `E0053` and `E0308` errors. The current visitor guide still shows the `visit_function` signature used by CodeGauge.

Crates.io metadata confirms that all six crates have a non-yanked `0.158.0` release requiring Rust `1.97.0`, compatible with the project's pinned/MSRV `1.97.1`. Releases `0.159.0` and `0.160.0` require Rust `1.98.0`; the latest published family is `0.160.0`. Therefore `0.158.0` is the latest metadata-verified candidate that preserves the current Rust toolchain, but it is not yet a build- or behavior-verified target.

The provider-facing API break across the candidate range is `ParserReturn.panicked` renamed to `fatal_error`. The provider must preserve rejection of fatal parse diagnostics. OXC `0.155.0` also changed static-property behavior for lone surrogates; this warrants callable identity regression coverage because property keys contribute to symbol names.

## Affected Areas

- `Cargo.toml` and `Cargo.lock` — update the six OXC dependencies together to one exact family version.
- `crates/codegauge-provider-typescript/src/parser.rs` — adapt the fatal parser result field.
- `crates/codegauge-provider-typescript/src/callable.rs` and `complexity.rs` — preserve AST traversal, callable discovery, identity, McCabe rules, and nested-callable exclusion.
- `crates/codegauge-provider-typescript/src/correlation.rs`, `ownership.rs`, and `istanbul.rs` — preserve span mapping, Istanbul attribution, and unique-key input validation.
- `crates/codegauge-provider-typescript/tests/`, `crates/codegauge-conformance/`, and TypeScript fixtures/goldens — add focused migration regression coverage.
- `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` — current contract for callable inventory, complexity, coverage, evidence counts, omissions, determinism, and schemas.

## Test Coverage and Gaps

Existing tests cover callable kinds and unique identities, UTF-8 spans, McCabe complexity, nested-callable exclusion, Istanbul parsing, UTF-16-to-UTF-8 mapping, nested statement ownership, evidence accounting, canonical JSON, input ordering, and TSX parsing.

The current tests do not assert both omission reasons (`coverage-file-missing` and `no-owned-statements`) or their exact omitted symbol IDs. The checked-in TypeScript golden has all three expected callables measured. Add assertions for each omission reason, exact symbol IDs, `expected = measured + omitted + excluded`, and stable omission ordering. Add an exact callable identity vector that includes string/computed property names and lone-surrogate handling where valid under the parser contract.

## Recommendation

Propose one coordinated upgrade of all six direct OXC dependencies and the lockfile to `0.158.0`, retaining Rust `1.97.1`. Adapt `ParserReturn` to `fatal_error` without changing the existing fatal-diagnostic contract. Do not select `0.160.0` unless a separate toolchain/MSRV change is accepted and verified.

Run the TypeScript provider and conformance suites before and after the migration. Add the omission and callable-identity regression tests before source changes under RED-GREEN-REFACTOR. Verify public result schemas, evidence counts, exit codes, deterministic ordering, and representative TS/TSX fixtures; a successful compile alone is insufficient.

## Risks

- `0.158.0` is verified only by registry metadata; compilation and behavior remain unverified.
- The exact `fatal_error` adapter must preserve the existing invalid-source and fatal-diagnostic behavior.
- OXC release behavior around static property keys can change symbols or metric counts even when the visitor compiles.
- The dedicated `sdd-explore` agent was unavailable on retry; this read-only exploration was performed by the available `tech-lead` agent instead.