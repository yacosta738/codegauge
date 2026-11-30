# Design: quick-xml 0.42.0 Compatibility for the JaCoCo Provider

## Technical Approach

Upgrade the workspace's exact `quick-xml` pin from `=0.41.0` to `=0.42.0` and adapt the JaCoCo provider only where the new string-backed event and attribute APIs meet its existing byte-oriented parser. The parser already validates UTF-8 before parsing, so it can take borrowed byte views from `&str` and `Cow<str>` without lossy conversion, changing its grammar, or copying event data unnecessarily. Preserve `default-features = false` and Rust `1.97.1`.

Implementation order is part of the compatibility design: first add and run baseline characterization tests with the existing locked `0.41.0` dependency; only after that baseline passes may the dependency pin, lockfile, or parser source change. Then update the lockfile only for `quick-xml` and its required resolution closure, migrate the API boundaries, compare observable outputs, and run the focused and workspace verification gates.

This follows the proposal and delta spec: the change is an implementation-only dependency/API migration. It does not change the JaCoCo profile, parser grammar, result schema, diagnostics, CLI behavior, canonical spec, or any public CodeGauge API. Add one real Kover `useJacoco()` report fixture (with only volatile session metadata omitted) and a provider test to prove it is consumed through `jvm-jacoco-v1` when it contains complexity counters.

## Architecture Decisions

### Decision: Keep the byte-oriented parser grammar

**Choice**: Convert borrowed string views to borrowed byte slices only at the `quick-xml` boundaries. Keep byte-based tag comparisons, hierarchy checks, stack entries, text whitespace checks, and attribute validation.

**Alternatives considered**: Convert the parser's stack, tag constants, and helper functions to `str`/`String`; copy event values into owned strings before validation; use lossy UTF-8 conversion.

**Rationale**: `collect` already rejects invalid UTF-8 before constructing `Reader`. Borrowed byte views therefore preserve the current byte grammar and avoid needless allocations. An internal string rewrite expands the change without adding behavior and creates avoidable risk to whitespace, hierarchy, limits, and entity handling. Lossy conversion would weaken input validation and is not acceptable.

### Decision: Preserve fail-closed reference and DTD behavior

**Choice**: Keep rejecting every `Event::GeneralRef`. Accept a `DocType` only when its content exactly matches `report PUBLIC "-//JACOCO//DTD Report 1.1//EN" "report.dtd"`; treat that event as inert and do not resolve or fetch anything. For attributes, inspect the raw value bytes and apply the existing predefined-entity allowlist before calling `normalized_value`.

**Alternatives considered**: Resolve references through the reader, accept numeric references, normalize attributes before filtering, or broaden the accepted DTD forms.

**Rationale**: The delta spec requires every general reference and every non-exact DTD to fail. Filtering raw attributes first rejects named and numeric references not in the existing five-entity allowlist before normalization can interpret them. The exact DTD remains a compatibility exception, not permission to parse a DTD or access an external resource.

### Decision: Pin and resolve only the requested dependency

**Choice**: Set the workspace dependency to exact `=0.42.0`, keep its feature configuration unchanged, and limit `Cargo.lock` changes to the new `quick-xml` package resolution and any dependency closure required by that version.

**Alternatives considered**: Use a range, update unrelated dependencies, or regenerate the lockfile with broad updates.

**Rationale**: An exact pin and a reviewable lock diff make the compatibility change reproducible and isolate it from unrelated dependency churn. Rust `1.97.1` remains both the declared and verification toolchain.

### Decision: Characterize before migrating

**Choice**: Add the missing event-path tests and establish their passing `0.41.0` baseline before changing the dependency or parser source.

**Alternatives considered**: Add tests after the API migration or rely only on compilation and existing fixtures.

**Rationale**: The tests document behavior that must survive a representation change. A passing pre-migration baseline distinguishes the existing parser contract from compatibility fixes and catches accidental behavior changes during the port.

## Data Flow

```text
Input bytes
  -> size limit, optional BOM removal, UTF-8 and XML-encoding validation
  -> quick-xml reader
  -> event string views
       Start/Empty: tag name -> borrowed bytes -> existing hierarchy and byte stack
       End: end name -> borrowed bytes -> existing stack comparison
       DocType: borrowed bytes -> exact inert JaCoCo identifier or reject
       Text/CDATA: borrowed bytes -> existing ASCII-whitespace-only check
       GeneralRef: reject
       Attributes: borrowed key/raw-value bytes -> limits, duplicates, raw entity filter
                   -> existing XML 1.0 normalization -> normalized-value checks
  -> unchanged JaCoCo observations and diagnostics
```

For `Start` and `Empty` events, the tag's borrowed bytes are used for current validation; the existing owned stack entry remains necessary because it outlives the event buffer. `End` names are compared as borrowed bytes before the stack is updated. `DocType` comparison remains byte-for-byte exact. Text and CDATA continue to accept only ASCII whitespace; no text decoding or entity resolution is introduced. Attribute key and raw value limits remain byte-based. The raw attribute value is filtered before normalization, and the normalized value retains the existing length and ampersand checks.

## File Changes

Only this design artifact is written during the design phase. The following table describes the later implementation scope; it does not authorize edits during this phase.

| File | Action | Description |
|------|--------|-------------|
| `.agents/sdd/changes/codegauge-quick-xml-042/design.md` | Create now | Record this technical design; this is the only file changed by this phase. |
| `Cargo.toml` | Modify later | Change the exact workspace pin to `=0.42.0`; preserve `default-features = false` and all other declarations. |
| `Cargo.lock` | Modify later | Record `quick-xml 0.42.0` and only the dependency-resolution closure it requires. |
| `crates/codegauge-provider-jacoco/src/lib.rs` | Modify later | Adapt tag, end-name, DTD, text/CDATA, and attribute key/value boundaries to borrowed bytes from the new string APIs. Keep parser logic and public signatures unchanged. |
| `crates/codegauge-provider-jacoco/tests/jacoco.rs` | Modify later | Add baseline characterization coverage before dependency/source edits; retain existing parser contract tests. |
| `fixtures/jacoco/` | Create only if needed later | Add a focused fixture only if an inline test input cannot clearly exercise a required case. |
| `fixtures/kover/usejacoco-report.xml` and `fixtures/kover/README.md` | Add later | Preserve a deterministic report actually generated by Kover `useJacoco()` and its producer/version provenance; omit only volatile `<sessioninfo>` metadata. |
| `crates/codegauge-conformance/tests/conformance.rs` | No change planned | Run its existing JaCoCo observation and timestamp-masked golden checks as output compatibility gates. |
| `.agents/sdd/specs/typescript-oxc-jvm-jacoco/spec.md` | No change | The canonical JaCoCo and result contracts remain unchanged. |
| `rust-toolchain.toml` | No change | Keep Rust `1.97.1`. |

## Interfaces / Contracts

No public CodeGauge interface changes. `JacocoProvider::collect`, `parse_report`, and `collect` continue to accept `&[u8]` and return the existing `ProviderObservations` or `ProviderError` types. The workspace dependency remains a direct exact pin with default features disabled.

| Boundary | 0.42.0 adaptation | Invariant |
|----------|------------------|-----------|
| `BytesStart` name | Borrow the new string view and use its `.as_bytes()` view for current tag checks; retain an owned stack copy as today. | Existing byte grammar and hierarchy remain unchanged. |
| `BytesEnd` name | Borrow the string view and compare its bytes to the open stack name. | Unmatched and mismatched ends remain invalid. |
| `DocType` | Compare the borrowed string's bytes against the exact allowlisted identifier. | No other DTD is accepted or resolved. |
| `Text` and `CDATA` | Check the borrowed string's bytes with the current ASCII-whitespace predicate. | Empty/whitespace content is accepted; non-whitespace content is rejected. |
| Attribute key and raw value | Borrow each string view as bytes for key comparisons, limits, duplicate detection, and raw entity filtering. | Only the five predefined XML entity spellings are permitted before normalization; named and numeric references outside that set fail. |
| Normalized attribute value | Keep the existing XML 1.0 normalization, then perform existing normalized length and ampersand checks. | Entity filtering precedes interpretation; normalized identity remains stable. |

Do not introduce a `decode()` call, lossy conversion, owned intermediate value before raw filtering, new dependency, or `GeneralRef` resolution. Preserve BOM and encoding validation, parser limits and hierarchy, method identity, metrics, bounded diagnostics, and serialized `codegauge-result/v1` output.

## Testing Strategy

The provider crate tests are the behavior boundary. The conformance crate is the output boundary: its JaCoCo vector compares observations and serialized output against `tests/golden/valid-methods.json`, masking only `provenance.analysis_timestamp`.

| Order / Layer | What to Test | Approach |
|---------------|--------------|----------|
| Baseline characterization, before dependency/source edits | Non-whitespace `Text` is rejected; non-whitespace `CDATA` is rejected. | Add focused cases in `crates/codegauge-provider-jacoco/tests/jacoco.rs` and confirm each returns invalid input on the locked `0.41.0` baseline. |
| Baseline characterization, before dependency/source edits | Empty and ASCII-whitespace-only `Text`/`CDATA` are accepted without changing observations. | Add focused cases for both event kinds and verify successful parsing. |
| Baseline characterization, before dependency/source edits | Named, decimal numeric, and hexadecimal numeric general references in element content are rejected. | Exercise each reference form and verify the provider fails closed. |
| Baseline characterization, before dependency/source edits | Raw attribute filtering rejects unapproved named and numeric references before normalization; predefined XML entities still produce the existing normalized identity. | Add invalid attribute cases and retain `predefined_attribute_entities_keep_canonical_method_identity`. |
| Baseline characterization, before dependency/source edits | The exact JaCoCo DTD is accepted as inert; non-allowlisted DTDs remain rejected. | Add an explicit minimal exact-identifier acceptance case and retain the hostile DOCTYPE coverage. |
| Producer interoperability | A real Kover `useJacoco()` report with `COMPLEXITY` counters is consumed through `jvm-jacoco-v1`, with JVM symbol IDs, JaCoCo metrics, and complete evidence. | Generate with Kover `0.9.11` and `useJacoco("0.8.14")`; remove only volatile `<sessioninfo>` from the stored fixture and assert exact identities and metrics in the JaCoCo provider test. |
| Dependency resolution | Exact pin and lock closure are reproducible. | With Rust `1.97.1`, resolve `quick-xml` precisely to `0.42.0`; inspect the full lock diff and accept only the package and required closure. Confirm unrelated versions, sources, checksums, and dependency edges are unchanged. |
| Focused integration | JaCoCo provider behavior and `quick-xml` API migration. | Run `cargo +1.97.1 test --locked -p codegauge-provider-jacoco`. |
| Conformance | Existing profile compatibility, observations, and timestamp-masked JSON golden. | Run `cargo +1.97.1 test --locked -p codegauge-conformance`; compare candidate outputs through the existing assertions against `tests/golden/valid-methods.json` and the existing fixtures. Do not update the golden. |
| Workspace | Cross-crate compatibility. | Run `cargo +1.97.1 test --workspace --locked`. |
| Formatting and lint | Rust formatting and warnings. | Run `cargo +1.97.1 fmt --all -- --check` and `cargo +1.97.1 clippy --workspace --all-targets --locked -- -D warnings`. |

The baseline provider command is `cargo +1.97.1 test --locked -p codegauge-provider-jacoco --quiet`. It must pass after characterization cases are added and before changing `Cargo.toml`, `Cargo.lock`, or provider source. After migration, use the provider and conformance assertions to compare observations, identities, metrics, diagnostics, and timestamp-masked serialized output with the established contract.

## Migration / Rollout

No data migration, runtime flag, schema migration, or rollout change is required. This is a compile-time dependency and parser-boundary migration. Keep the exact dependency pin and lockfile committed together, and do not merge or publish until all listed checks pass. No remote writes are part of this design or its implementation plan.

### Lockfile diff strategy

Start from the current lockfile with `quick-xml 0.41.0`. After the baseline tests pass and the manifest pin is updated, use Cargo `1.97.1` to resolve `quick-xml` precisely to `0.42.0` (for example, `cargo +1.97.1 update -p quick-xml --precise 0.42.0`). Review the complete `Cargo.lock` diff, including dependency edges, sources, and checksums. Retain only changes required by the new `quick-xml` resolution; do not accept unrelated package updates or feature changes. Verify the resulting dependency graph with locked test commands.

### Rollback

If compilation, behavior comparison, or any quality gate fails, do not merge or publish. Revert only the provider API-boundary edits, the exact workspace pin, and the associated lockfile closure to the known `0.41.0` baseline. Keep the characterization tests if they pass against `0.41.0`, because they continue to protect the parser contract. Leave unrelated workspace state and all remote state untouched.

## Risks

| Risk | Mitigation |
|------|------------|
| A string-backed event view changes whitespace or tag handling. | Use borrowed byte views and retain current byte comparisons, stack ownership, and ASCII whitespace predicate. Establish baseline tests before migration. |
| Attribute normalization occurs before the raw entity filter. | Keep raw value byte filtering before `normalized_value`; test unapproved named and numeric attribute references, plus predefined entity normalization. |
| A general reference or non-exact DTD becomes accepted or resolved. | Preserve explicit rejection of every `GeneralRef`, exact DTD comparison, and focused acceptance/rejection tests. Do not add resolver behavior. |
| The lockfile acquires unrelated drift. | Compare all lockfile package stanzas and graph changes against the `0.41.0` baseline; reject changes outside the required dependency closure. |
| An output regression is hidden by a changing timestamp. | Compare the conformance JSON after masking only `provenance.analysis_timestamp`; retain the existing digest, symbol-order, metric, and diagnostic assertions. |

## Open Questions

None. The exact transitive lockfile closure is determined by Cargo during implementation and must be justified by the resulting lock diff.