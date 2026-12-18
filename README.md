# CodeGauge

CodeGauge `0.4.1` <!-- x-release-please-version --> is a standalone Rust CLI for deterministic JaCoCo and
TypeScript Oxc/Istanbul evidence with the `crap-original-v1` metric. It measures evidence, not policy: a score is never
a quality verdict.

## Purpose and boundary

- CodeGauge is independent from `agent-harness`; the harness is a future consumer, not a dependency.
- The `jvm-jacoco-v1` provider reads an existing JaCoCo XML artifact. It does not run Maven, Gradle, tests,
  or JaCoCo, install dependencies, access the network, call an LLM, or mutate source.
- The `typescript-oxc-istanbul-v2` provider reads an Istanbul-compatible JSON artifact plus explicit TypeScript or
  TSX source artifacts. Oxc parses source locally; raw V8 coverage is rejected and Vitest must use its Istanbul
  coverage provider.
- It does not auto-detect projects, read project configuration, generate reports, apply thresholds, or
  emit `PASS`/`FAIL`. Consumers own policy and workflow decisions.

## Prerequisites and checks

The workspace MSRV is Rust `1.98.1`. Use the pinned Rust/Cargo toolchain `1.100.0` from
`rust-toolchain.toml` for reproducible checks and keep `Cargo.lock` committed.
From the repository root:

```bash
cargo metadata --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo check --workspace --locked
```

The repository checks also include `python3 tests/bootstrap_checks.py` and
`python3 tests/readme_checks.py`.

For the npm wrapper's local no-emit type check, put Bun 1.4.4 on your PATH and
run `npm run typecheck --prefix npm/codegauge` after installing the wrapper's
dependencies. npm still manages dependencies, and TypeScript still emits the
published JavaScript during `npm run build`.

## CLI `0.4.1` <!-- x-release-please-version -->

The public interface is JSON-only for analysis and requires the exact profile, input, and format:

```text
codegauge --help
codegauge analyze --profile jvm-jacoco-v1 --input coverage=PATH --format json
codegauge analyze --profile typescript-oxc-istanbul-v2 --input coverage=PATH --input source=PATH --format json
codegauge profiles
codegauge version
```

`codegauge --help` (or `-h`) lists the available commands; add `--help` after a subcommand, such as
`codegauge analyze --help`, to see its options. Help is written to stdout and exits `0` when printing succeeds.
If printing help fails, the command exits `1` and may produce no JSON on stdout.

`profiles` prints exactly `jvm-jacoco-v1` followed by `typescript-oxc-istanbul-v2`. `version` prints exactly
`codegauge 0.4.1` <!-- x-release-please-version -->.
`analyze` writes exactly one result or structured error JSON document to stdout; human diagnostics go
to stderr. The only accepted format is `json`. Repeat `--input ROLE=PATH` for source files; roles and cardinality are
declared by each profile, so missing, duplicate, unknown, or uncorrelatable inputs fail rather than being guessed.

### Status and exits

`COMPLETE` means the analysis found no diagnostics or known omissions. `PARTIAL` means some evidence
was omitted, including when TypeScript v2 has expected callables but no measured callables.
`INCOMPATIBLE_MEASUREMENTS` is a structured error when the expected callable universe is empty or
when no compatible JaCoCo measurements remain. CodeGauge has no PASS/FAIL or threshold.

| Exit | Meaning |
|---:|---|
| `0` | Complete result or successful help output |
| `1` | Failure while printing help |
| `2` | `CLI_ERROR` (arguments or format) |
| `3` | `INPUT_NOT_FOUND` (missing/unreadable input) |
| `4` | `UNSUPPORTED_PROFILE` or `UNSUPPORTED_PROVIDER` |
| `5` | `INVALID_INPUT` (malformed, duplicate, invalid, or hostile artifact) |
| `6` | `PARTIAL` result or `INCOMPATIBLE_MEASUREMENTS` error |
| `10` | `INTERNAL_ERROR` |

Every nonzero outcome emits one JSON document on stdout, except when printing help fails; `PARTIAL`
emits one result JSON document with exit `6`. Diagnostics are stderr-only. If printing help fails,
the CLI reports the I/O error to stderr and exits `1`; stdout may contain no JSON. For all other
outcomes, the public exit mapping remains exactly `0/2/3/4/5/6/10`.

## Result and error contract

The checked-in JSON schemas are `schemas/codegauge-result-v1.schema.json`,
`schemas/codegauge-result-v2.schema.json`, and `schemas/codegauge-error-v1.schema.json`, with IDs
`codegauge-result/v1`, `codegauge-result/v2`, and `codegauge-error/v1`. JaCoCo keeps result v1;
TypeScript v2 uses result v2.
Results contain `schema`, `tool`, `profile`, `analysis`, `summary`, `symbols`, and `provenance`.
TypeScript v2 adds typed `analysis.evidence` fields `expected`, `measured`, `omitted`, `excluded`,
and `omissions`; each omission contains a `symbol_id` and a machine-readable `reason`.
Errors contain `schema`, `tool`, `code`, `message`, and `details`; parseable-input errors include the
display path and exact artifact digest in `details`.

The tool/profile/schema versions are independent. Both profiles declare `crap-original-v1`; the
TypeScript v1 profile is unsupported, and JaCoCo continues to use result v1.

### JaCoCo method semantics

- For each method, `COMPLEXITY` total is `missed + covered`; `INSTRUCTION` coverage is
  `covered / (missed + covered)`. `BRANCH`, `LINE`, `METHOD`, `CLASS`, and aggregate counters are ignored.
- The join key is exactly `java:<class_vm>#<name><descriptor>`. JVM descriptors preserve overloads.
  Reported constructors, `<clinit>`, synthetic, bridge, anonymous, and lambda/generated methods are
  included; no repository path is fabricated.
- Missing, invalid, unresolved, or zero-denominator required evidence is indeterminate: the method is
  omitted with a bounded diagnostic; missing evidence never becomes zero. Malformed structure, duplicate identities,
  missing identity fields, and invalid descriptors reject the artifact.

### Native Kover boundary

A native Kover XML report is not a CodeGauge CRAP profile because it lacks the `COMPLEXITY` counter. CodeGauge never proxies
complexity from instructions, lines, or branches. Configure Kover with `useJacoco()` when JaCoCo-compatible
`COMPLEXITY` evidence is required, then analyze that XML as `jvm-jacoco-v1`; there is no `kotlin-jacoco-v1` alias.

### TypeScript Oxc/Istanbul semantics

- `typescript-oxc-istanbul-v2` requires exactly one `coverage` input and one or more `source` inputs. Paths are
  explicit, normalized to `/`, and joined one-to-one; no project manifest, realpath, prefix inference, or language
  autodetection is used.
- Oxc discovers functions, arrows, class/object methods, constructors, getters, and setters. Callable identities are
  span-based (`typescript:<path>#<name>@<start>-<end>`), so overloads and anonymous callables do not collide.
- `typescript-oxc-mccabe-v1` starts at one and counts `if`, ternary, `for`/`for-in`/`for-of`, `while`, `do`,
  non-default `case`, `catch`, `&&`, and `||`. Nested callable bodies are excluded from parent complexity.
- Istanbul statement locations and `s` counts are authoritative. Function and branch hit maps are ignored; raw V8,
  malformed locations, duplicate spans, unmatched paths, and ambiguous ownership are invalid input. Coverage is
  covered owned statements divided by owned statements. Every callable in declared source files is expected:
  a missing coverage file omits each callable with `coverage-file-missing`, and a callable with no owned statements
  is omitted with `no-owned-statements`. Coverage files without matching sources remain invalid. `excluded` is zero
  because this profile has no explicit exclusion policy. Omission entries and symbols are sorted by symbol ID.
- `istanbul-unknown-end-start-ownership-v1` marks the fallback for `statementMap[*].end.column: null`: CodeGauge
  preserves the unknown endpoint and assigns the statement by its UTF-16 start position to the deepest callable body
  that contains that point. CodeGauge does not synthesize an end column or offset; ambiguous ownership remains invalid
  input, and a point outside all callable bodies follows the existing no-owned-statements omission rule. Start columns
  must remain numeric, and known numeric spans keep full interval containment.
- TypeScript v2 returns `PARTIAL` with exit `6` when omissions leave zero measured callables, and omits
  `summary.crap` when no CRAP values exist. An empty callable universe remains `INCOMPATIBLE_MEASUREMENTS`.
- The checked-in authentic Vitest Istanbul sample is documented in `fixtures/typescript/vitest/README.md`.
- `.tsx` source is supported by the pinned Oxc parser. The source and Istanbul path must still match exactly after
  slash normalization.

### Rust API migration and compatibility

The public Rust types changed, so Rust consumers must update struct initializers and field access that assumed a
numeric end column or offset. This is a source-API break; it does not change the structural result JSON or CLI contract.

Before, `IstanbulLocation.end` used `IstanbulPosition`, whose column was always numeric:

```rust
IstanbulLocation {
    start: IstanbulPosition { line: 12, column: 8 },
    end: IstanbulPosition { line: 12, column: 21 },
}
```

Now it uses `IstanbulEndPosition`; wrap a known column in `Some`, and preserve an unknown column as `None`:

```rust
IstanbulLocation {
    start: IstanbulPosition { line: 12, column: 8 },
    end: IstanbulEndPosition { line: 12, column: Some(21) },
}

IstanbulLocation {
    start: IstanbulPosition { line: 12, column: 8 },
    end: IstanbulEndPosition { line: 12, column: None },
}
```

Before, `StatementCoverage.end` was a numeric source offset:

```rust
StatementCoverage { id: "42".into(), start: 120, end: 136, count: 1 }
```

Now `Some(end)` retains a known offset, while `None` records an unknown endpoint:

```rust
StatementCoverage { id: "42".into(), start: 120, end: Some(136), count: 1 }
StatementCoverage { id: "42".into(), start: 120, end: None, count: 1 }
```

For `Some(end)`, ownership uses full-span containment. For `None`, the endpoint stays unknown: ownership uses the
known start point and assigns the statement to the deepest callable body that contains it. Never synthesize an end
column or offset. Ambiguous ownership must not produce a complete metric. The semantics label
`istanbul-unknown-end-start-ownership-v1` identifies this rule.

| Compatibility boundary | Contract |
|---|---|
| Rust source API | Breaking change to public types; update callers and rebuild. |
| JSON and CLI structure | `codegauge-result/v2` and the `typescript-oxc-istanbul-v2` profile ID remain unchanged. The new ownership label records changed semantics in provenance. |
| Agent Harness comparison | The comparator requires matching `tool.version` and `provenance.semantics`; old and new results with different values return `INSUFFICIENT_EVIDENCE`, not an equivalent comparison. |

Pilot results and Agent Harness comparisons remain informational only; they do not establish or change a quality,
review, or release gate.

## Provenance and determinism

The input digest is SHA-256 of the exact bytes read, rendered as lowercase 64-hex. Provenance records
the primary coverage `input`, additive role-tagged `provenance.inputs`, provider semantics, and UTC RFC3339
`analysis_timestamp` ending in `Z`; unknown metadata is absent, not fabricated. Goldens mask only
`analysis_timestamp`.

Symbols sort bytewise by `symbol.id`; paths use `/` without `realpath` or inferred prefixes. Compatible
summary values are unrounded until canonical serialization. All numbers are finite binary64, rendered
round-half-even to 12 decimals with trailing zeroes and `-0` removed. JSON is fixed-order UTF-8 and
newline-terminated.

## Security limits

Inputs are read-only UTF-8 XML or JSON/source bytes. The parser limits are 64 MiB, depth 128,
100,000 classes and methods, 16 counters per method, and 1,000,000,000 per required count. JaCoCo
accepts only `<!DOCTYPE report PUBLIC "-//JACOCO//DTD Report 1.1//EN" "report.dtd">` as inert data;
the DTD is never loaded or resolved. Other DOCTYPE declarations and non-predefined entity references
are rejected; predefined XML escapes in attributes remain supported. External entity resolution,
unsupported encodings, raw V8, network access, commands, installation, source mutation, and plugins
are rejected or absent.

## References and future integration

`crap4java`, `crap4go`, and `crap4clj` are non-normative inspiration only: CodeGauge copies no code,
dependencies, or runners from them. A future `agent-harness` integration consumes a released
executable and its result/error contract, not CodeGauge crates, the formula, or build/test runners.

## Distribution channels

The approved release version is synchronized across the `codegauge-cli` binary, the publishable
Cargo runtime graph, npm packages, archives, and OCI metadata. The registry/source channels are:

- Cargo: the runtime crates publish in dependency order — `codegauge-model`, `codegauge-core`,
  `codegauge-application`, `codegauge-provider-jacoco`, `codegauge-provider-typescript`, then `codegauge-cli` — with source/Git at an
  immutable revision retained as a fallback. The virtual workspace root is not a package.
- npm: install `@yacosta738/codegauge`; it selects exactly one of the six GNU platform packages:
  `@yacosta738/codegauge-linux-x64-gnu`, `@yacosta738/codegauge-linux-arm64-gnu`,
  `@yacosta738/codegauge-darwin-x64`, `@yacosta738/codegauge-darwin-arm64`,
  `@yacosta738/codegauge-win32-x64-msvc`, or `@yacosta738/codegauge-win32-arm64-msvc`.
  Linux musl is intentionally rejected by npm even though musl release archives exist.
- Archives: the complete viable matrix is `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
  `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`,
  `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, and `aarch64-pc-windows-msvc`. Unix archives
  are `tar.gz`; Windows archives are `zip`; every archive has a lowercase SHA-256 sidecar and a
  manifest containing `source_revision`.
- OCI: `ghcr.io/yacosta738/codegauge` publishes only verified `linux/amd64` and `linux/arm64`
  images, runs as the non-root `codegauge` user, and carries immutable version/source labels.

Release automation is intentionally ordered and fail-stop: quality, package, target, checksum, and
metadata gates run before upload; Cargo dependencies precede dependents; npm platform packages
precede the wrapper; and OCI publication follows the archive/npm gates. Dry runs are safe only when
the workflow's `dry_run` input is honored. No registry credential belongs in this repository.

### Temporary hosted carrier rehearsal

The two-stage Release Please flow has a temporary, plan-only rehearsal mode. The automatic
`release-tag-carrier.yml` push path reads the repository Actions variable
`RELEASE_CARRIER_DRY_RUN`: set it to the exact value `true` before merging the synchronized Release
Please version PR to validate the merged-main tree, diff, version, provenance, lockfile, metadata,
and canonical tag plan without creating a tag, changing PR labels, dispatching `release-on-tag.yml`,
uploading, or publishing. When the variable is absent or `false`, the normal push carrier is live.

For a manual check, dispatch `release-tag-carrier.yml` on `main` with `dry_run=true`. Inspect the
workflow summary and the machine-readable `carrier-plan.json` record for the merged PR, canonical
`vX.Y.Z` plan, and explicit skipped mutations. This manual dry run does not create refs, change
labels, dispatch the tag workflow, upload, or publish. Remove the temporary variable immediately
after the rehearsal so the production push default remains live:

For the explicitly authorized no-publication recovery rehearsal, add the historical merge SHA while
keeping the current `main` source checkout:

```bash
gh workflow run release-tag-carrier.yml --repo yacosta738/codegauge --ref main \
  -f dry_run=true \
  -f replay_sha=fcc91b4850480945ae484c3ebdba18f8a4e38270
```

`replay_sha` is rejected on pushes, live dispatches, malformed SHAs, and non-main refs. Replay uses
the historical SHA only for read-only commit/PR correlation, validation, and tag-plan identity; it
cannot create a tag, update a label, dispatch a release workflow, upload, publish, or attest. A
successful local or hosted replay plan is rehearsal evidence only, not production replay or hosted
release acceptance.

```bash
gh variable set RELEASE_CARRIER_DRY_RUN --repo yacosta738/codegauge --body true
# Merge the synchronized Release Please PR through the protected main workflow while this is true.
gh run list --workflow release-tag-carrier.yml --repo yacosta738/codegauge --branch main --limit 1 --json databaseId
gh workflow run release-tag-carrier.yml --repo yacosta738/codegauge --ref main -f dry_run=true
run_id="$(gh run list --workflow release-tag-carrier.yml --repo yacosta738/codegauge --branch main --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run watch "$run_id" --repo yacosta738/codegauge --exit-status
gh run view "$run_id" --repo yacosta738/codegauge --log
gh variable delete RELEASE_CARRIER_DRY_RUN --repo yacosta738/codegauge
```

The synchronized version PR must be merged only while the variable is `true`; inspect its carrier
run before removing the variable. These commands are operator instructions for an explicitly
authorized hosted rehearsal, not local publication commands.

### Provenance and rollback

Each release records its immutable Git `source_revision`, Rust toolchain, target, archive name, and
lowercase SHA-256. Publication across Cargo, GitHub Releases, npm, and GHCR is not atomic. If a later
publisher fails, later jobs stop, logs and successful artifacts remain auditable, and recovery uses
a corrected patch: Cargo versions cannot be deleted, while escaped npm or OCI artifacts must be
deprecated, superseded, or retagged according to registry policy. Disable release triggers while
recovering when necessary.

## Release checklist

- [ ] Release from an immutable Git revision; retain the exact `codegauge 0.4.1` <!-- x-release-please-version --> version and profile/schema IDs.
- [ ] Keep `rust-toolchain.toml` pinned to Rust/Cargo `1.100.0`, the workspace MSRV at Rust `1.98.1`,
  and `Cargo.lock` committed.
- [ ] Announce the new minimum supported Rust version (`1.98.1`) in the first public release notes before publication.
- [ ] Run `cargo metadata --locked`, `cargo test --workspace --locked`, fmt, and clippy with locked inputs.
- [ ] Publish an artifact SHA-256 for every binary/archive actually released and record its pinned target triple.
- [ ] Verify `codegauge version`, `codegauge profiles`, JSON stdout/error contracts, and timestamp-masked goldens.
- [ ] Do not claim cross-platform binaries were produced unless each claimed target has a corresponding artifact and checksum.
