## Exploration: OXC 0.160.0 and Rust MSRV for issue #111

### Current State

The requested baseline is `337366753c98729b9cb499d47ea4b32309ce151b`. The workspace pins `oxc_allocator`, `oxc_ast`, `oxc_ast_visit`, `oxc_parser`, `oxc_span`, and `oxc_syntax` to `0.158.0` in `Cargo.toml` and `Cargo.lock`; all workspace crates inherit `rust-version = 1.97.1`. `rust-toolchain.toml`, CI/release workflows, and the Docker builder also pin Rust `1.97.1`.

Crates.io metadata confirms that all six `0.158.0` releases are non-yanked and require Rust `1.97.0`; all six non-yanked `0.160.0` releases require Rust `1.98.0`. The local `1.100.0` toolchain is installed and reports `rustc 1.100.0` / `cargo 1.100.0`. Rust `1.98.0` was released on 2026-08-20, but Rust `1.98.1` fixes a documented trait-object-vtable miscompilation in `1.98.0`. CodeGauge uses `Box<dyn MetricProvider>` and `&dyn MetricProvider`, so the safe proposed MSRV is `1.98.1`. See the [Rust 1.98.0 announcement](https://blog.rust-lang.org/2026/08/20/Rust-1.98.0/) and [Rust 1.98.1 fix](https://blog.rust-lang.org/2026/09/03/Rust-1.98.1/).

Registry evidence: [oxc_allocator](https://crates.io/crates/oxc_allocator/0.160.0), [oxc_ast](https://crates.io/crates/oxc_ast/0.160.0), [oxc_ast_visit](https://crates.io/crates/oxc_ast_visit/0.160.0), [oxc_parser](https://crates.io/crates/oxc_parser/0.160.0), [oxc_span](https://crates.io/crates/oxc_span/0.160.0), and [oxc_syntax](https://crates.io/crates/oxc_syntax/0.160.0). Upstream API evidence: [OXC `0.160.0` release notes](https://github.com/oxc-project/oxc/releases/tag/crates_v0.160.0), [`PropertyKey` at `0.158.0`](https://docs.rs/oxc_ast/0.158.0/oxc_ast/ast/enum.PropertyKey.html), and [`PropertyKey` at `0.160.0`](https://docs.rs/oxc_ast/0.160.0/oxc_ast/ast/enum.PropertyKey.html).

The OXC `0.158.0` to `0.160.0` source/API comparison found:

- `ParserReturn` still exposes `program`, `diagnostics`, and `fatal_error`; the current adapter already uses `fatal_error`. The earlier `panicked` rename predates this candidate upgrade.
- `Visit::visit_function` still takes `(&Function, ScopeFlags)` and delegates to `walk_function`; the current visitor signature is unchanged.
- `StringLiteral.value` remains `JSStr`. In `0.160.0`, static string keys use `PropertyKey::StaticStringLiteral`, while computed string keys still use `PropertyKey::StringLiteral`. `property_key_name` must handle both variants and preserve the static string name.
- `PropertyKey` also adds `StaticNumericLiteral` and `StaticBigIntLiteral`. The new baseline provider test confirms CodeGauge currently names both as `"<computed>"`; preserve that observable policy unless a contract change is approved.
- OXC removes `NumberBase` and `BigintBase` and the `base` fields from `NumericLiteral` and `BigIntLiteral`. No CodeGauge source references those types or fields.
- The WTF-8-facing `JSStr` field/API remains. OXC `0.160.0` changes an internal lexer normalization rule for surrogate pairs written with any escape form. However, the baseline CodeGauge provider test on `0.158.0` shows fixed, mixed fixed/braced, and braced surrogate-pair escapes already produce identical emoji symbol names through the provider's WTF-8 iterator. The provider-level ID is the contract; do not infer an ID change from internal `JSStr` representation alone.
- The baseline provider characterization now asserts exact complete IDs and spans for static string/numeric/bigint/computed keys and the three surrogate-pair escape forms. It passed under the locked `0.158.0` family on Rust `1.97.1`.

Issue [#111](https://github.com/yacosta738/codegauge/issues/111) is open; issue [#95](https://github.com/yacosta738/codegauge/issues/95) is closed; PR [#103](https://github.com/yacosta738/codegauge/pull/103) is merged. An issue/PR search found no duplicate for this OXC/MSRV change. GitHub release/tag queries returned no public CodeGauge release or tags. The npm registry returned 404 for the wrapper and its six platform packages; GHCR status remains unverified.

### Affected Areas

- `Cargo.toml`, `Cargo.lock`, and the six OXC workspace dependency pins — move the family together and update the locked dependency graph.
- `crates/codegauge-provider-typescript/src/callable.rs` — route `StaticStringLiteral` through the current WTF-8-aware name conversion; preserve identity and span ordering. Review the new numeric/bigint key variants.
- `crates/codegauge-provider-typescript/src/parser.rs` — no `ParserReturn` field adaptation is indicated by the tag comparison; retain fatal-error and diagnostic rejection.
- `crates/codegauge-provider-typescript/tests/typescript.rs` — exact identity tests cover plain/string/computed/numeric/bigint and lone/mixed/standalone U+FFFD keys. The new baseline vector adds fixed, mixed, and braced surrogate-pair escape forms with exact IDs/spans.
- `crates/codegauge-provider-typescript/tests/api_probe.rs` and `crates/codegauge-conformance/tests/conformance.rs` — compile/API smoke coverage, result-v2 evidence accounting, deterministic results, and the TypeScript golden provide the broader behavior gates. The conformance golden does not cover the unusual property-key cases.
- `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` — canonical behavior contract for callable discovery, spans, complexity, coverage ownership, evidence accounting, and deterministic results.
- Toolchain declarations and mirrors: `Cargo.toml`, `rust-toolchain.toml`, `Dockerfile`, `.github/workflows/ci.yml`, `.github/workflows/release-build.yml`, and `.github/workflows/release-publish.yml`. All eight workflows were inspected; the other workflows do not pin a Rust toolchain. The release-build workflow also validates the recorded toolchain in its inline manifest check.
- Release checks and tests: `scripts/verify_release_provenance.py` validates the Docker Rust image and archive-manifest toolchain; `scripts/recover_release_github.py` validates the Docker image; `scripts/package_release.py` accepts a generic `--rust-toolchain` and records it. `tests/bootstrap_checks.py`, `tests/readme_checks.py`, `tests/distribution_checks_e3a.py`, and `tests/release_provenance_tests.py` assert current version strings and must be synchronized.
- Documentation: `README.md` documents the current toolchain in prerequisites and the release checklist; `.agents/sdd/config.yaml` records it in project context. `docs/` has no Rust-version declarations. Existing archived SDD records are historical and should not be rewritten.
- `.agents/sdd/specs/release-recovery/spec.md` protects provenance, publication ordering, and no-write failure gates.

### Approaches

1. **Keep OXC `0.158.0` and Rust `1.97.1`** — defer the newer OXC family and leave current tests, CI, release provenance, and Rust `1.97.1` consumer support unchanged.
   - Pros: no MSRV increase and no OXC API work now.
   - Cons: does not adopt the requested OXC `0.160.0` family; it postpones the dependency update and its required provider adaptation.
   - Effort: Low.

2. **Upgrade all six OXC crates to `0.160.0` and builds to Rust `1.100.0`** — synchronize pins, update provider handling and compatibility checks, and raise the declared MSRV to `1.98.1` to avoid the documented compiler defect in `1.98.0`.
   - Pros: adopts the coordinated OXC release; no public GitHub release, tag, or npm package was found, reducing known existing-consumer impact; current tests provide a strong behavior baseline.
   - Cons: breaks builds for consumers fixed at Rust `1.97.1`; requires updating CI, Docker, release provenance, test guards, and documentation; `PropertyKey` static-key behavior must be adapted and re-characterized.
   - Effort: Medium.

### Recommendation

Prefer approach 2. Upgrade all six OXC crates atomically, keep reproducible CI/release builds on Rust `1.100.0`, and declare Rust `1.98.1` as the minimum supported compiler. The absence of known public CodeGauge releases makes this a reasonable pre-release compatibility change, but it does not remove the need to announce the MSRV change before the first public release. Under strict TDD, the passing `0.158.0` identity vector is characterization evidence; rerun it on `0.160.0` and add a genuine failing regression before any compatibility fix if behavior changes.

### Risks

- Rust `1.98.0` has a documented vtable-generation miscompilation that can cause undefined behavior; CodeGauge uses trait objects. The exact affected execution path is not established by this read-only exploration. Rust `1.100.0` avoids using that compiler for release builds, but does not make `1.98.0` a safe advertised minimum.
- A `StaticStringLiteral` not handled by the provider can alter public TypeScript symbol names and coverage correlation without changing the product contract intentionally.
- OXC's surrogate-pair normalization change may affect internal decoded values; the provider-level baseline covers representative escape forms, but the same vector must pass under `0.160.0`.
- A higher MSRV excludes Rust `1.97.1` source consumers. No CodeGauge release/tag/npm package was found, but GHCR and Cargo publication status were not verified.
- This was read-only exploration; no dependency build or test run was performed. Pre-existing worktree changes were preserved.

### Ready for Proposal

Yes. The workspace MSRV is `1.98.1`; the build toolchain is `1.100.0`. The proposal should include static property-key and surrogate-pair characterization work. No implementation or additional remote write is authorized by this exploration artifact.