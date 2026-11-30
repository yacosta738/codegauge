# Agent Harness with the local CodeGauge CLI

CodeGauge measures coverage evidence for each declared artifact. Agent Harness owns orchestration, comparison, and policy. This example uses a local binary; it does not assume a public registry package, network access, or credentials.

## Build and discover capabilities

From the CodeGauge repository root, build with the locked Rust toolchain and select the binary:

```sh
cargo +1.97.1 build --locked -p codegauge-cli --bin codegauge
export CODEGAUGE_BIN="$PWD/target/debug/codegauge"
```

On Windows, use `target/debug/codegauge.exe`. The smoke script also accepts `--binary PATH`; without either override it uses `target/debug/codegauge` (or `.exe` on Windows).

Discover the binary version and its supported profiles before analysis:

```sh
"$CODEGAUGE_BIN" version
"$CODEGAUGE_BIN" profiles
```

The supported profiles are exactly `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`. Always pass the profile, JSON format, and each input role explicitly:

```sh
"$CODEGAUGE_BIN" analyze --profile jvm-jacoco-v1 \
  --input coverage=fixtures/jacoco/official-report.xml --format json

"$CODEGAUGE_BIN" analyze --profile typescript-oxc-istanbul-v2 \
  --input coverage=fixtures/typescript/vitest/coverage-final.json \
  --input source=fixtures/typescript/vitest/src/covered.ts \
  --input source=fixtures/typescript/vitest/src/omitted.ts \
  --format json
```

`jvm-jacoco-v1` takes one `coverage` input. `typescript-oxc-istanbul-v2` takes one `coverage` input and one or more `source` inputs. These roles are part of the call contract; do not rely on path or file-content detection.

## Interpret results, errors, and provenance

Each analysis writes one JSON result or error document to stdout. Diagnostics go to stderr. Read the JSON schema and status together with the process exit code:

| Outcome | JSON | Exit | Meaning |
| --- | --- | ---: | --- |
| Complete analysis | `codegauge-result/v1` or `codegauge-result/v2`, `analysis.status=COMPLETE` | `0` | Complete measurement for the declared inputs. |
| Partial analysis | Result schema, `analysis.status=PARTIAL` | `6` | Incomplete evidence. **PARTIAL is not a pass.** Inspect the TypeScript `analysis.evidence` counts and each omission ID/reason. |
| CLI error | `codegauge-error/v1` | `2` | Invalid command-line arguments. |
| Missing input | `codegauge-error/v1` | `3` | A declared input path does not exist. |
| Unsupported profile/provider | `codegauge-error/v1` | `4` | The requested profile or provider is not supported. |
| Invalid input | `codegauge-error/v1` | `5` | The input cannot be parsed or analyzed. |
| Incompatible measurements | `codegauge-error/v1` | `6` | Inputs cannot be compared as one analysis. Exit `6` alone does not distinguish this error from a partial result. |
| Internal error | `codegauge-error/v1` | `10` | An unexpected internal failure occurred. |

For exit `6`, inspect stdout: a result with `analysis.status=PARTIAL` is incomplete evidence; an error with `code=INCOMPATIBLE_MEASUREMENTS` is not a partial result. Neither outcome is an automatic pass. Keep stdout and stderr separate so diagnostics cannot corrupt the JSON document.

The result's `provenance.input` records the primary input path and SHA-256. `provenance.inputs` records each explicit role, path, and SHA-256. CodeGauge hashes the exact input bytes; preserve these values when forwarding results to Agent Harness.

## Compare base and candidate in Agent Harness

Generate both artifacts with the same instrumenter version and settings. Analyze them independently with the same local binary and profile, then give both returned results and their exit codes to Agent Harness:

```sh
set +e
"$CODEGAUGE_BIN" analyze --profile typescript-oxc-istanbul-v2 \
  --input "coverage=$BASE_COVERAGE" --input "source=$BASE_SOURCE" --format json > base-result.json
base_exit=$?
"$CODEGAUGE_BIN" analyze --profile typescript-oxc-istanbul-v2 \
  --input "coverage=$CANDIDATE_COVERAGE" --input "source=$CANDIDATE_SOURCE" --format json > candidate-result.json
candidate_exit=$?
set -e
```

Keep each result's distinct provenance. Agent Harness compares the returned evidence and applies its own policy; CodeGauge measures each artifact independently and adds no threshold, pass/fail decision, or LLM behavior.

## Offline smoke test and MCP decision

After building, run `python3 tests/agent_harness_smoke.py`. It uses the local binary and tracked fixtures only; set `CODEGAUGE_BIN` or pass `--binary PATH` to select another executable.

Direct shell invocation is sufficient for the current Agent Harness contract. This example does not add an MCP server: an adapter would duplicate the existing CLI boundary without a demonstrated limitation. Reconsider MCP only if a concrete shell limitation and measurable benefit emerge.