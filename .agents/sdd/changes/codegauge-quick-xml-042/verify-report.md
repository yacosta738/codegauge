# Verification Report

**Change**: `codegauge-quick-xml-042` | **Version**: `quick-xml 0.42.0`
**Verdict**: `PASS WITH WARNINGS`

## Completeness

| Metric | Value |
|---|---:|
| Numbered tasks | 12 total; 12 complete; 0 incomplete |
| Acceptance checklist | 4 total; 4 complete |

All numbered items in the three task slices and all acceptance checklist items are marked complete in `tasks.md`. The phase state remains `current_phase: apply`, `next: verify`; it was not modified.

## Build, Tests & Artifact Checks

**Toolchain**: Rust/Cargo `1.97.1`, as recorded in `tasks.md` and used by the verification commands.

| Check | Result |
|---|---|
| `cargo +1.97.1 test --locked -p codegauge-provider-jacoco --quiet` | PASS — 15 passed, 0 failed, 0 ignored |
| `cargo +1.97.1 test --locked -p codegauge-conformance --quiet` | PASS — 12 passed, 0 failed, 0 ignored |
| `cargo +1.97.1 test --workspace --locked` | PASS — 75 passed, 0 failed, 0 ignored across 23 test binaries |
| `cargo +1.97.1 check --workspace --locked --quiet` | PASS |
| `cargo +1.97.1 fmt --all -- --check` | PASS |
| `cargo +1.97.1 clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo +1.97.1 metadata --locked --format-version 1` | PASS |
| `cargo +1.97.1 tree --locked -p codegauge-provider-jacoco -i quick-xml` | PASS — resolves `quick-xml v0.42.0` |
| `python3 tests/bootstrap_checks.py` | PASS |
| `python3 tests/readme_checks.py` | PASS |
| `git diff --check` | PASS |

Provider and conformance tests were executed again during this verification and passed 15/15 and 12/12. The current workspace, format, Clippy, compiler, metadata, dependency-tree, Python, and diff checks also pass on Rust `1.97.1`, as recorded in the current task evidence.

**Baseline evidence**: `tasks.md` records provider tests 13/13 and conformance tests 12/12 on locked `quick-xml 0.41.0`, before source or dependency edits. Candidate provider/conformance tests were rerun above. Baseline tests were not rerun in this candidate worktree.

**Dependency metadata**: `tasks.md` records direct crates.io metadata for `quick-xml 0.42.0` as non-yanked with `rust_version = 1.86`, compatible with Rust `1.97.1`. The manifest and lockfile use `0.42.0`; locked Cargo metadata passed. No remote action was performed for this verification.

**Lockfile scope**: The reviewed diff changes only the `quick-xml` version and checksum; its `memchr` dependency edge is unchanged.

**Kover producer evidence**: `fixtures/kover/README.md` records Gradle `9.1.0`, Kotlin JVM `2.2.0`, Kover `0.9.11`, and `useJacoco("0.8.14")`; it states that only volatile `<sessioninfo>` was removed. The checked-in `fixtures/kover/usejacoco-report.xml` SHA-256 is `70645d90e96935031ee6265b489f9fdc06f63bcb4bf19f0eff0290bd372796ac`. The provider test `accepts_kover_use_jacoco_report_as_jvm_jacoco` passes and asserts `jvm-jacoco-v1` observations for `java:fixture/Sample#<init>()V` (complexity 1, instruction covered 3), `java:fixture/Sample#branch(Z)I` (complexity 2, instruction covered 6), and `java:fixture/Sample#simple()I` (complexity 1, instruction covered 2), with no diagnostics. Fresh baseline `0.41.0` and candidate `0.42.0` CLI outputs are both `COMPLETE`, use schema `codegauge-result/v1` and profile `jvm-jacoco-v1`, and differ only in timestamp; both report CRAP max `2` and mean `1.333333333333`.

**Runner evidence**: `.agents/sdd/quality-runner.json` is absent. Runner status is `fallback` (no configured standalone runner); the project-configured checks were executed directly. This is not deterministic runner enforcement.

**Coverage**: Not configured; `.agents/sdd/config.yaml` says coverage is unavailable and defines no threshold.

## Spec Compliance Matrix

| Requirement | Scenario | Evidence / validation | Result |
|---|---|---|---|
| DTD and reference handling | Exact JaCoCo DOCTYPE is accepted inertly | `accepts_official_jacoco_report_without_resolving_its_dtd` accepts the official fixture. `src/lib.rs` compares the exact identifier and ignores the event; no DTD resolver exists. | ✅ COMPLIANT |
| DTD and reference handling | Other DOCTYPEs and general references are rejected | `malformed_hostile_encoding_bom_and_limits_follow_the_boundary` rejects hostile DTD/entity fixtures and a named reference; `numeric_references_in_element_content_are_rejected` rejects decimal and hexadecimal references. | ✅ COMPLIANT |
| UTF-8 input validation | BOM and non-BOM input produce equivalent observations | `malformed_hostile_encoding_bom_and_limits_follow_the_boundary` compares complete `ProviderObservations` for the BOM and non-BOM fixture. | ✅ COMPLIANT |
| UTF-8 input validation | Invalid bytes or unsupported/malformed encoding declarations fail | `raw_invalid_utf8_in_comment_and_processing_instruction_is_rejected` rejects invalid bytes; `malformed_hostile_encoding_bom_and_limits_follow_the_boundary` rejects unsupported, unquoted, and unterminated declarations. | ✅ COMPLIANT |
| Text and CDATA | Empty/ASCII-whitespace content is accepted without changing observations | `whitespace_text_and_cdata_are_accepted_but_content_is_rejected` compares complete observations for whitespace text/CDATA and the equivalent report without them. | ✅ COMPLIANT |
| Text and CDATA | Non-whitespace text or CDATA is rejected | `whitespace_text_and_cdata_are_accepted_but_content_is_rejected` separately rejects non-whitespace `Text` and `CDATA`. | ✅ COMPLIANT |
| Attribute filtering and limits | Predefined entities preserve normalized identity | `predefined_attribute_entities_keep_canonical_method_identity` checks the normalized `<Order>` method identity. | ✅ COMPLIANT |
| Attribute filtering and limits | Unapproved/raw or normalized references, duplicates, and exceeded limits fail | `malformed_hostile_encoding_bom_and_limits_follow_the_boundary` rejects raw unapproved references, normalized ampersands, and duplicate attribute names; `attribute_count_and_byte_limits_are_inclusive` covers 64/65 attributes and 4,096/4,097-byte names and values. Existing duplicate-identity coverage also passes. | ✅ COMPLIANT |
| Parser bounds and hierarchy | In-limit report with permitted hierarchy is accepted | Provider valid-report tests and conformance golden tests accept the existing JaCoCo fixtures. | ✅ COMPLIANT |
| Parser bounds and hierarchy | Exceeded bounds or invalid hierarchy are rejected | `malformed_hostile_encoding_bom_and_limits_follow_the_boundary`, `attribute_count_and_byte_limits_are_inclusive`, and `unknown_wrappers_and_incompatible_jacoco_parents_are_rejected` exercise input, depth, item, counter, attribute, and hierarchy rejection. | ✅ COMPLIANT |
| JVM profile | Valid JaCoCo results preserve identity, metrics, diagnostics, and v1 golden | Provider identity/metric tests and conformance `golden_order_summary_digest_and_numbers_are_stable_except_timestamp` pass; the golden masks only `provenance.analysis_timestamp`. | ✅ COMPLIANT |
| JVM profile | Indeterminate methods preserve omission and diagnostics | `missing_invalid_zero_denominator_and_oversized_counts_are_indeterminate` checks omissions and `MissingRequiredCounter`, `InvalidRequiredCounter`, and `ZeroDenominator`. | ✅ COMPLIANT |
| Kover boundary | Native Kover without complexity remains incompatible | `native_kover_without_complexity_is_incompatible` passes and asserts `INCOMPATIBLE_MEASUREMENTS`. | ✅ COMPLIANT |
| Kover boundary | Kover JaCoCo-format output uses the JVM profile without a Kotlin alias | `accepts_kover_use_jacoco_report_as_jvm_jacoco` passes against the real checked-in Kover `0.9.11` / JaCoCo `0.8.14` fixture and asserts all three JVM IDs, complexity, and full instruction coverage. The baseline and candidate CLI runs both return `COMPLETE`, `jvm-jacoco-v1`, `codegauge-result/v1`, and matching measurements except timestamp. | ✅ COMPLIANT |

**Compliance summary**: 14/14 scenarios compliant; no failing or untested scenarios. Runtime evidence for the Kover scenario now comes from the actual producer-generated fixture, not a generic JaCoCo substitute.

## Correctness (Static — Structural Evidence)

| Requirement | Status | Notes |
|---|---|---|
| String-backed event API migration | ✅ Implemented | Start/end names, text, CDATA, DOCTYPE, attribute keys, and raw values use borrowed `.as_bytes()` views; byte comparisons and owned stack entries remain. |
| DTD and general-reference handling | ✅ Implemented | Only the exact JaCoCo DTD identifier is accepted, and the event is ignored. Every other DOCTYPE and all `GeneralRef` events fail closed. |
| Raw attribute filter ordering | ✅ Implemented | `attr` checks raw value bytes with `forbidden(raw)` before `normalized_value`; normalized length and ampersand checks remain. |
| UTF-8, BOM, and declaration validation | ✅ Implemented | Input bounds and BOM handling precede UTF-8 validation; declared encodings require quoted UTF-8. |
| Text and CDATA whitespace | ✅ Implemented | Both event types use the existing ASCII-whitespace-only predicate. |
| Limits and hierarchy | ✅ Implemented | Existing input, depth, class/method, counter, attribute count, and attribute byte limits remain; hierarchy and root checks remain fail-closed. |
| Metrics, diagnostics, schema/profile | ✅ Implemented | Identities, formulas, bounded diagnostics, `jvm-jacoco-v1`, `jacoco-cyclomatic`, `jacoco-instruction`, and `codegauge-result/v1` remain unchanged; conformance/golden tests pass. The Kover fixture produces the three expected JVM symbols and metrics on both dependency versions. |
| Kover `useJacoco()` fixture and provenance | ✅ Implemented | README records generator versions and that only `<sessioninfo>` was removed; verified fixture hash matches task evidence; the provider test passes. |
| Dependency scope | ✅ Implemented | `Cargo.toml` pins `quick-xml = "=0.42.0"` with `default-features = false`; the lockfile diff changes only its version/checksum. |

## Coherence (Design)

| Decision | Followed? | Notes |
|---|---|---|
| Preserve the byte-oriented parser using borrowed boundary views | ✅ Yes | No broad string rewrite, lossy conversion, or parser redesign. |
| Preserve inert exact DTD, reject general references, filter raw attributes first | ✅ Yes | Source order and focused tests match the design. |
| Pin only quick-xml and required lock resolution | ✅ Yes | The manifest pin and reviewed lockfile diff match the design. |
| Characterize against 0.41.0 before migration | ✅ Yes — recorded | `tasks.md` records passing baseline provider/conformance tests before dependency/source edits. |
| Keep canonical spec and public contracts unchanged | ✅ Yes | The canonical spec and golden are unchanged; implementation files match the planned manifest, lockfile, provider source/test, and Kover fixture/provenance scope. |

## TDD Compliance Audit

| Metric | Status |
|---|---|
| TDD applicability | Behavior-preserving dependency/API migration; no product behavior change intended |
| RED→GREEN→REFACTOR evidence for behavior changes | Not applicable; characterization tests passed on the 0.41.0 baseline before migration |
| Baseline and post-migration validation | ✅ Confirmed in `tasks.md` and fresh candidate runs |
| Required TDD evidence recorded before completion | ✅ Yes; task evidence records baseline commands, results, and ordering |

## Issues Found

**CRITICAL**: None.

**WARNING**:

- `.agents/sdd/quality-runner.json` is absent, so these checks ran as direct project commands and are not enforced by a standalone deterministic runner.

**SUGGESTION**: None.

## Verdict

**PASS WITH WARNINGS** — all tasks are complete, all 14 spec scenarios have passing runtime or artifact evidence, including direct Kover `useJacoco()` fixture coverage, and all current checks pass. The only warning is the absence of a configured standalone runner; no merge, publication, or remote action was performed. Independent acceptance remains the responsibility of `sdd-qa`.