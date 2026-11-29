# Design: CodeGauge OXC 0.158.0 Migration

## Technical Approach

Upgrade the six exact workspace OXC pins together from `0.147.0` to `0.158.0`, resolve the corresponding `Cargo.lock` graph with the smallest necessary dependency changes, and retain the Rust toolchain and workspace MSRV at `1.97.1`. Within `parser.rs`, adapt `ParserReturn.panicked` to `ParserReturn.fatal_error`; keep rejection on either a fatal result or non-empty diagnostics, and retain the existing `ParseError` contract. Within `callable.rs`, convert WTF-8 code points to the provider's existing property-key identity encoding, including the legacy `U+FFFDfffd` encoding when the same key contains a lone surrogate.

Before changing production source or dependency pins, add focused characterization coverage and run it against the current locked `0.147.0` baseline. Cover exact callable identities for identifier, string, computed, and valid lone-surrogate property keys; strengthen the existing omission test to assert both complete IDs, reasons, order, and evidence counts; and cover parse rejection through the parser and CLI error boundary. A candidate compile error caused by the renamed OXC field is an expected API incompatibility, not behavioral RED. After the parser and property-key adapters, run the same characterization checks against the candidate dependencies. If the compatibility adapter introduces a new identity defect, add a focused regression and complete RED-GREEN before accepting it; then run the locked workspace verification described below.

The change stays inside the existing TypeScript provider and dependency boundary. `parse_source` continues to return `ParsedSource` or `ParseError`; the provider continues to return `ProviderObservations` or an invalid-input error; application, result schemas, CLI contracts, profiles, and canonical specifications remain unchanged.

## Architecture Decisions

### Decision: Upgrade the OXC family atomically

**Choice**: Set exactly `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to `=0.158.0` in the workspace dependency table and resolve the associated lockfile graph together.

**Alternatives considered**: Upgrade individual crates; accept the Renovate `0.160.0` candidate; or change Rust/MSRV to support a newer OXC family.

**Rationale**: The TypeScript provider composes AST, visitor, parser, allocator, span, and syntax types across these crates. A mixed family can create incompatible Rust types at provider boundaries. The proposal and exploration identify `0.158.0` as the newest candidate whose package metadata requires Rust `1.97.0`, compatible with the repository's pinned `1.97.1`; `0.159.0` and `0.160.0` require `1.98.0`. Metadata is not build or behavior evidence, so candidate validation remains mandatory.

### Decision: Keep OXC-specific adaptation inside the provider

**Choice**: Keep OXC-specific compatibility inside the TypeScript provider: adapt the `ParserReturn` fatal flag in `parser.rs` and preserve prior property-key IDs in `callable.rs`; preserve `parse_source`, `ParseError`, provider errors, and downstream result contracts.

**Alternatives considered**: Expose OXC parser types to other crates, change application error handling, or modify public profiles and result schemas.

**Rationale**: OXC is an implementation dependency of the TypeScript provider. `parser.rs` and `callable.rs` are the existing provider boundaries for parse status and AST-derived identity; `provider.rs` already converts parse failures to invalid input. Keeping the adaptations in these modules prevents upstream parser details from leaking into the application, CLI, or published CodeGauge contracts.

### Decision: Characterize contracts before production edits

**Choice**: Add tests first and establish passing behavior on the current lockfile before modifying production source. Re-run them after the candidate family and parser adapter are in place.

**Alternatives considered**: Rely on compilation, update production code and tests in one step, or use only the existing golden output.

**Rationale**: Compilation cannot detect changes in callable names/spans, omissions, ordering, or fatal parse classification. Existing tests cover much of the behavior but currently assert omission IDs only by substring and do not pin the requested property-key identity cases or fatal parse rejection. Baseline results distinguish regressions from behavior that was already present.

### Decision: Preserve unrelated lockfile resolutions

**Choice**: Resolve the six pins without a workspace-wide dependency refresh. Compare the structured baseline and candidate lockfile package records, allowing changes only within the OXC dependency closure rooted at the six direct crates.

**Alternatives considered**: Accept all lockfile changes from a broad update or require the lockfile to remain byte-identical.

**Rationale**: The delta permits OXC-required transitive changes but forbids unrelated package version, source, checksum, or dependency-edge drift. A byte-for-byte lockfile comparison would reject legitimate OXC graph changes, while an unrestricted refresh would make unrelated changes difficult to detect.

## Data Flow

The declared TypeScript source enters the TypeScript provider. `parse_source` uses OXC and rejects fatal parser results or diagnostics. On successful parsing, the provider discovers callables, correlates source spans with Istanbul coverage, and returns measured symbols plus omissions and evidence. The application and CLI retain their current result/error handling; the migration changes only the OXC resolution and the provider's parser-flag and callable-identity adapters.

## File Changes

| File | Action | Description |
|------|--------|-------------|
| `Cargo.toml` | Modify | Change only the six direct workspace OXC exact pins to `=0.158.0`; preserve `rust-version = "1.97.1"` and all other dependencies. |
| `Cargo.lock` | Modify | Record the candidate OXC dependency graph and only the transitive changes it requires. |
| `crates/codegauge-provider-typescript/src/parser.rs` | Modify | Read `ParserReturn.fatal_error` instead of `panicked`; preserve rejection on fatal results or diagnostics and preserve `ParseError`. |
| `crates/codegauge-provider-typescript/src/callable.rs` | Modify | Preserve the existing identity encoding for lone surrogate code points and U+FFFD scalars, including the legacy `U+FFFDfffd` representation in mixed keys. |
| `crates/codegauge-provider-typescript/tests/typescript.rs` | Modify | Add exact callable identity characterization for property-key forms, including a valid lone-surrogate case, and parser rejection/error-contract coverage. |
| `crates/codegauge-cli/tests/cli.rs` | Modify | Strengthen the existing omission test with exact IDs, reason ordering, and evidence arithmetic; add an invalid-input/exit-code check for a fatal TypeScript parse. |
| `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` | Reference only | Preserve the canonical contract; do not modify it. |

No conformance golden, fixture, workflow, application, or public schema change is required by this design. If baseline behavior contradicts a proposed exact vector, stop and resolve the contract before changing production behavior.

## Interfaces / Contracts

No public interface changes are planned. The internal parser adaptation is:

```rust
let ParserReturn {
    program,
    diagnostics,
    fatal_error,
    ..
} = Parser::new(allocator, source, source_type).parse();

if fatal_error || !diagnostics.is_empty() {
    // Preserve the existing ParseError construction and diagnostics.
}
```

The tests must preserve these existing observable contracts:

- Callable IDs retain `typescript:<normalized-path>#<name>@<start>-<end>` with UTF-8 byte spans and deterministic order. Capture exact expected IDs from the passing baseline for static identifier, string, computed, and valid lone-surrogate keys. A real U+FFFD scalar in a key with a lone surrogate retains the baseline `U+FFFDfffd` encoding; a standalone U+FFFD remains unchanged.
- The omission scenario reports `typescript:fixtures/typescript/vitest/src/covered.ts#empty@55-80` with `no-owned-statements`, then `typescript:fixtures/typescript/vitest/src/omitted.ts#omitted@7-49` with `coverage-file-missing`, ordered bytewise by complete ID. Counts remain `expected = 3`, `measured = 1`, `omitted = 2`, `excluded = 0`, and `expected = measured + omitted + excluded`.
- Fatal parsing remains a `ParseError` with the existing diagnostics accessor and display prefix. Provider/CLI handling remains invalid input, with error code `INVALID_INPUT` and exit code `5`; it must not return a partial analysis result.

## Testing Strategy

| Layer | What to Test | Approach |
|-------|--------------|----------|
| Provider unit/integration | Exact callable names and complete IDs for property-key forms, including mixed lone-surrogate/U+FFFD and standalone U+FFFD strings; deterministic identity ordering; invalid parse returns `ParseError` and preserves diagnostics/display behavior. | Add focused tests in `crates/codegauge-provider-typescript/tests/typescript.rs`. Use valid escaped property keys and a malformed source accepted as invalid on the baseline. |
| CLI integration | Both omission reasons, exact symbol IDs, bytewise ordering, complete evidence counts and arithmetic; fatal parse maps to `INVALID_INPUT` and exit `5`, not a partial result. | Strengthen `typescript_missing_evidence_is_partial_with_machine_readable_reasons` and add a focused invalid-source case in `crates/codegauge-cli/tests/cli.rs`. |
| Baseline gate | New characterization tests pass before changing pins or production source. | Run `cargo test -p codegauge-provider-typescript --locked` and `cargo test -p codegauge-cli --locked` with the existing `0.147.0` lockfile. Treat an expected candidate API compile error after pinning as API breakage, not a behavioral test failure. |
| Candidate dependency/lock gate | All six direct pins and lock entries are exactly `0.158.0`; the resolved OXC graph matches the candidate requirements; unrelated lock records remain unchanged; Rust remains `1.97.1`. | Verify non-yanked crates.io metadata and `rust-version = 1.97.0` for all six crates. Inspect `cargo metadata --locked --format-version 1` and the locked dependency tree. Compare baseline and candidate lockfile package records (name, version, source, checksum, dependency edges), allowing differences only in the union of the old and new transitive OXC closures. Confirm no unrelated package resolution drift. |
| Candidate behavior gate | New characterization and existing TypeScript/conformance behavior pass against the adapted candidate. | Run the focused provider and CLI tests, then `cargo test --workspace --locked`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets --locked -- -D warnings` with Rust `1.97.1`. Preserve existing schema, golden, profile, ordering, and exit-code checks. |

The baseline and candidate test runs are distinct acceptance evidence. A successful compile alone does not establish behavior preservation. No tests are run during this design-only phase.

## Migration / Rollout

1. Verify registry metadata for all six `0.158.0` releases: each must be non-yanked and declare Rust `1.97.0`. Stop before implementation if any package fails this gate.
2. Add characterization tests and run them on the current `0.147.0` pins and lockfile. Record the exact baseline identities and confirm all behavior assertions pass before production edits.
3. Change the six workspace pins atomically, regenerate the lockfile with the existing dependency resolutions retained wherever possible, and verify the OXC graph and unrelated-package invariants.
4. Make the minimal `panicked` to `fatal_error` parser change and the focused WTF-8 property-key conversion. Run the same focused tests on the candidate and then the locked workspace, format, and Clippy checks.
5. Do not change Rust/MSRV, unrelated dependencies, schemas, fixtures/goldens, workflows, releases, or remote state.

**Failure and rollback**: If metadata, lock resolution, compilation, or behavior checks fail, stop and report the blocker; do not select a different OXC version or expand scope implicitly. Roll back only the six OXC pins, the OXC-owned lockfile resolution, the parser adapter, and migration-only test changes to the prior `0.147.0` state. Do not alter unrelated dependency resolutions or Rust declarations. Retain the failing test output as evidence for the next version decision. No commit or remote write is part of this migration.

## Open Questions

- [ ] None blocking the design. The single lone-surrogate identity was captured on baseline; the mixed lone-surrogate/U+FFFD case was added as a candidate compatibility regression after review found a defect in the first adapter.