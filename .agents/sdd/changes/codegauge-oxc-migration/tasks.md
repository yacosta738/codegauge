# Tasks: CodeGauge OXC 0.158.0 Migration

## Review Workload Forecast

| Field | Value |
|-------|-------|
| Review budget | 400 changed lines |
| Estimated workload | Medium: coordinated dependency migration with focused provider, CLI, and conformance verification |
| PR strategy | One cohesive feature branch from synchronized `main`; no merge without explicit authorization. |
| Work-unit balance | Slice 1 establishes baseline contracts; Slice 2 is the atomic OXC migration; Slice 3 proves candidate behavior and workspace integrity. |

Decision needed before apply: No

400-line budget risk: Low to medium; check actual changed-line count before creating a PR.

## Slice 1: TypeScript Contract Characterization on OXC 0.147.0

- [x] 1.1 Add provider characterization in `crates/codegauge-provider-typescript/tests/typescript.rs` for functions, arrow functions, class/object methods, constructors, getters, and setters; assert exact IDs for identifier, string, computed, and valid lone-surrogate property keys captured from the passing baseline.
- [x] 1.2 Add parser characterization for syntax-error rejection, `ParseError` diagnostics access, and the `TypeScript source parsing failed` display prefix; confirm the selected source is rejected on the baseline.
- [x] 1.3 Strengthen `crates/codegauge-cli/tests/cli.rs` omission assertions for both exact IDs/reasons, bytewise order, counts `3/1/2/0`, and `expected = measured + omitted + excluded`; characterize malformed parse as `INVALID_INPUT`, exit `5`.
- [x] 1.4 Before any production or dependency edit, run `cargo test -p codegauge-provider-typescript --locked` and `cargo test -p codegauge-cli --locked`; record passing output, exact IDs, Rust `1.97.1`, and baseline lock package records for later drift comparison.
- [x] 1.5 Treat these as passing characterization, not fabricated RED. If a behavior assertion exposes a defect, stop for a true failing regression test and complete RED → GREEN → REFACTOR; a compile failure alone is not behavioral RED.

### Slice 1 Evidence

- `cargo test --locked -p codegauge-provider-typescript` passed: 1 API probe, 3 provider tests, and 14 TypeScript tests.
- `cargo test --locked -p codegauge-cli` passed: 10 CLI tests, including exact omission IDs and malformed-source error mapping.
- Baseline property IDs on OXC `0.147.0`: `plain@17-27`, `string-key@29-46`, `<computed>@48-63`, and `lone\u{fffd}d800@65-82` under `typescript:src/keys.ts#`.
- The first exploratory identity assertion used an incorrect surrogate expectation and failed; after replacing it with the observed baseline value, the targeted characterization passed. This was not a product regression or RED result.
- `rustc +1.97.1 --version`, `cargo +1.97.1 --version`, and `cargo +1.97.1 metadata --locked --format-version 1` passed; versions report Rust/Cargo `1.97.1`.
- crates.io metadata verified all six `0.158.0` releases as `yanked=false`, `rust_version=1.97.0`.
- The baseline lockfile remains available as `HEAD:Cargo.lock` for comparison after the candidate resolution.

## Slice 2: Atomic OXC 0.158.0 Provider Migration

- [x] 2.1 Before edits, verify and record crates.io metadata for all six candidate crates: `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` are non-yanked and declare Rust `1.97.0`; stop if any check fails.
- [x] 2.2 Change only those six exact workspace pins in `Cargo.toml` to `=0.158.0`; update `Cargo.lock` only for the required OXC resolution, using Slice 1 records to preserve unrelated package versions, sources, checksums, and dependency edges.
- [x] 2.3 In `crates/codegauge-provider-typescript/src/parser.rs`, minimally replace `ParserReturn.panicked` with `fatal_error`; preserve rejection for fatal results or diagnostics and the existing `ParseError` contract. Keep Rust toolchain/MSRV at `1.97.1`.
- [x] 2.4 In `callable.rs`, preserve the baseline property-key encoding across WTF-8 values: a key containing a lone surrogate encodes U+FFFD as `\u{fffd}fffd`; a key without a lone surrogate preserves U+FFFD unchanged.

### Slice 2 Evidence

- All six crates.io version records: `0.158.0`, `yanked=false`, `rust_version=1.97.0`.
- `Cargo.toml` pins all six direct crates exactly to `=0.158.0`; `cargo tree --locked -p codegauge-provider-typescript --depth 1` confirms all six resolve to `0.158.0`.
- `cargo metadata --locked --format-version 1` passed with Rust/Cargo `1.97.1`.
- `parser.rs` reads `ParserReturn.fatal_error`; malformed TypeScript still returns `INVALID_INPUT`, exit `5`.
- The isolated OXC `0.147.0` baseline produced `mixed\u{fffd}d800\u{fffd}fffd@84-108`; the first `0.158.0` adapter produced `mixed\u{fffd}d800\u{fffd}` and failed the exact regression test (RED). Restoring the baseline's conditional U+FFFD encoding passed GREEN.
- After PR #101 merged as `99fa1d0`, the exact property identity test was applied to current `main` and failed with the same missing `fffd` suffix (RED). The corrected follow-up branch passes that test (GREEN).
- The same provider test asserts standalone `replacement\u{fffd}@110-134` remains unchanged when no lone surrogate is present.
- The lockfile delta is limited to OXC-family packages and their required edges: OXC `0.147.0` entries moved to `0.158.0`; `dragonbox_ecma` and `owo-colors` were removed; `zmij_ecma` was added; OXC-owned dependency edges were adjusted. No unrelated package version/source/checksum/dependency-edge changes were present.
- Fresh verification after the baseline compatibility correction passed the focused suites, workspace tests, format, Clippy, compiler, metadata, lockfile comparison, Python bootstrap/README checks, and whitespace check. Independent follow-up verification and acceptance QA both returned `PASS WITH WARNINGS` after this fix.
- On the clean follow-up branch from current `main`, the focused provider/CLI/conformance suites and full workspace tests passed; `fmt`, Clippy, `check`, metadata, bootstrap, README, and `git diff --check` also passed on Rust `1.97.1`.

## Slice 3: Candidate Contract and Workspace Verification

- [x] 3.1 Run candidate focused suites: `cargo test -p codegauge-provider-typescript --locked`, `cargo test -p codegauge-cli --locked`, and `cargo test -p codegauge-conformance --locked`; compare characterization results with Slice 1.
- [x] 3.2 Validate all six exact `0.158.0` lock entries, `cargo metadata --locked --format-version 1`, the OXC dependency closure, and structured baseline/candidate lock records; reject unrelated lockfile drift and confirm `rust-toolchain.toml` and workspace MSRV remain `1.97.1`.
- [x] 3.3 Run `cargo test --workspace --locked`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets --locked -- -D warnings`; record command output and pass/fail evidence.
- [x] 3.4 Verify every spec scenario: (1) exact six OXC versions and required graph; (2) unrelated lock resolutions unchanged; (3) Rust `1.97.1`; (4) parser rejection and diagnostics; (5) CLI malformed parse `INVALID_INPUT`/exit `5`; (6) functions, arrows, class/object methods, constructors, getters/setters, names, IDs, spans, and order; (7) lone-surrogate, mixed U+FFFD (`\u{fffd}fffd` suffix), and standalone U+FFFD identities; (8) McCabe rules and nested boundaries; (9) Istanbul correlation, UTF-16-to-UTF-8 mapping, deepest ownership, and statement counts; (10) both omission reasons, exact IDs, bytewise order, and evidence arithmetic; (11) result/error schemas and deterministic reordered-input output; (12) all documented CLI outcome codes and stdout/stderr behavior.
- [x] 3.5 Re-run all implementation and verification gates for the clean follow-up branch, record fresh evidence, and advance SDD state to `verify`. No release, merge, tag, publication, or Agent Harness change is authorized by this change.
