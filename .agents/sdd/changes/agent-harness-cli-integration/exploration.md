## Exploration: Agent Harness CLI integration (#118)

**Status:** success
**Revisions checked:** CodeGauge `main` `337366753c98729b9cb499d47ea4b32309ce151b`; Agent Harness `main` `e65c8491e32071ec25dc69451710109c7cfeef4a`.

### Current State

Issue #118 requests a consumer contract, local-binary example, deterministic smoke test, and MCP evaluation. The work belongs in CodeGauge. The Agent Harness repository, source/profile semantics, release behavior, and remote changes are out of scope.

CodeGauge is a standalone Rust CLI. `version` prints `codegauge 0.3.0`; `profiles` prints `jvm-jacoco-v1` and `typescript-oxc-istanbul-v2`. `analyze` requires `--profile`, one or more explicit `--input ROLE=PATH` arguments as required by that profile, and `--format json`. Analysis emits one canonical JSON result or error document on stdout; diagnostics go to stderr. Discovery commands print plain text. The checked-in CLI tests assert exact discovery output, stream separation, and result/error behavior.

- `jvm-jacoco-v1` accepts one `coverage` input and emits `codegauge-result/v1`.
- `typescript-oxc-istanbul-v2` accepts one `coverage` input and one or more `source` inputs. It emits `codegauge-result/v2` with typed `expected`, `measured`, `omitted`, `excluded`, and `omissions` fields. Omission reasons include `coverage-file-missing` and `no-owned-statements`.
- Structured errors use `codegauge-error/v1`. Exit statuses are `0` complete, `2` CLI error, `3` missing input, `4` unsupported profile/provider, `5` invalid input, `6` partial result or incompatible-measurements error, and `10` internal error. Callers must inspect both status and JSON; `6` alone does not distinguish a partial result from an error.
- Provenance includes the primary input path and lowercase SHA-256 of exact input bytes, plus role-tagged input paths and hashes. `analysis_timestamp` varies between runs. Canonical result JSON is fixed-order, UTF-8, newline-terminated; deterministic same-input comparisons mask only `analysis_timestamp`.

The checked-in JaCoCo fixture `fixtures/jacoco/official-report.xml` is a real report from JaCoCo Maven plugin `0.8.14`. The Vitest fixture `fixtures/typescript/vitest/coverage-final.json` was generated with Vitest and `@vitest/coverage-istanbul` `3.2.4`; its paths are normalized for CodeGauge and its README documents regeneration. Existing CLI tests assert JaCoCo `COMPLETE`/v1 and TypeScript `PARTIAL`/v2 with `expected=3`, `measured=1`, `omitted=2`, `excluded=0`, and two stable omission reasons. The CLI and application tests also cover structured errors, exits, input hashes, provenance, and canonical JSON. These fixtures are contract smoke inputs, not a before/after pair.

At the pinned Agent Harness revision, `README.md` identifies `adapters/opencode/opencode.json` as the MCP/permission source; `adapters/opencode/cli.json` contains only theme settings. The OpenCode config sets `default_agent` to `kerrigan`, allows Bash `*` by default, asks for `git push` and `git push *`, and denies reads for specified secret paths while allowing other reads. There are 21 configured MCP entries and none named CodeGauge. The count includes configured entries, not only enabled servers.

Distribution remains an uncertainty for consumers: checked on 2026-11-29, GitHub release and tag API endpoints returned empty arrays and the npm registry returned 404 for `@yacosta738/codegauge`. Cargo registry availability was not verified. Examples must therefore use an explicitly built local binary and must not claim a public install path.

### Affected Areas

- `README.md` — explain the consumer contract, discovery, output streams, schemas, exit handling, provenance, and local-binary usage.
- `tests/agent_harness_smoke.py` (candidate) — accept an explicit `CODEGAUGE_BIN`, run checked-in fixtures, and assert result JSON, statuses, and digests without network credentials.
- `.github/workflows/ci.yml` — the existing quality job already uses Rust `1.97.1`, runs locked Cargo tests, and runs Python contract checks; it is the candidate location for invoking the future smoke test.
- Existing contract references: `crates/codegauge-cli/src/main.rs`, `crates/codegauge-cli/tests/cli.rs`, `crates/codegauge-application/src/lib.rs`, `schemas/codegauge-result-v1.schema.json`, `schemas/codegauge-result-v2.schema.json`, `schemas/codegauge-error-v1.schema.json`, and the JaCoCo/Vitest fixture directories.
- Read-only Harness references: Agent Harness `README.md`, `adapters/opencode/opencode.json`, and `adapters/opencode/cli.json`. No Harness repository changes are needed.

### Approaches

1. **Invoke the local CLI through the existing shell** — pass an explicit binary and artifact paths; capture stdout, stderr, and exit status separately.
   - Pros: Reuses the existing JSON contract and Harness Bash permission. Adds no service, protocol, network dependency, or CodeGauge policy.
   - Cons: The example must quote paths and handle exit `6`; a public binary is not verified.
   - Effort: Low to Medium.

2. **Add a CodeGauge MCP server** — expose profile discovery and analysis as MCP tools.
   - Pros: A typed native tool interface may help hosts that cannot invoke a local shell.
   - Cons: Duplicates the CLI contract and error mapping, adds server lifecycle and distribution work, and offers no demonstrated capability beyond the existing shell path in this Harness configuration.
   - Effort: High.

### Recommendation

Use direct local CLI invocation through the existing shell. Keep the example and smoke test in CodeGauge. Use `version` and `profiles` for discovery, provide every profile and input explicitly, and keep stdout, stderr, and status separate.

A local-binary smoke can use the checked-in fixtures from the repository root:

```sh
set -eu
# Build once if needed: cargo build --locked -p codegauge-cli
CODEGAUGE_BIN="${CODEGAUGE_BIN:-./target/debug/codegauge}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

"$CODEGAUGE_BIN" version
"$CODEGAUGE_BIN" profiles

if "$CODEGAUGE_BIN" analyze --profile jvm-jacoco-v1 \
  --input "coverage=$PWD/fixtures/jacoco/official-report.xml" --format json \
  >"$tmp/jacoco.json" 2>"$tmp/jacoco.stderr"; then
  jacoco_status=0
else
  jacoco_status=$?
fi

if "$CODEGAUGE_BIN" analyze --profile typescript-oxc-istanbul-v2 \
  --input "coverage=$PWD/fixtures/typescript/vitest/coverage-final.json" \
  --input "source=$PWD/fixtures/typescript/vitest/src/covered.ts" \
  --input "source=$PWD/fixtures/typescript/vitest/src/omitted.ts" --format json \
  >"$tmp/typescript.json" 2>"$tmp/typescript.stderr"; then
  typescript_status=0
else
  typescript_status=$?
fi

test "$jacoco_status" -eq 0
test "$typescript_status" -eq 6

python3 - "$tmp/jacoco.json" "$tmp/typescript.json" \
  "$PWD/fixtures/jacoco/official-report.xml" \
  "$PWD/fixtures/typescript/vitest/coverage-final.json" \
  "$PWD/fixtures/typescript/vitest/src/covered.ts" \
  "$PWD/fixtures/typescript/vitest/src/omitted.ts" <<'PY'
import hashlib
import json
import pathlib
import sys

jacoco_json, typescript_json, jacoco_input, coverage_input, *source_inputs = map(pathlib.Path, sys.argv[1:])

def load(path):
    return json.loads(path.read_text(encoding="utf-8"))

def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def assert_hashes(document, coverage, sources):
    provenance = document["provenance"]
    assert provenance["input"]["sha256"] == sha256(coverage)
    expected = {("coverage", sha256(coverage))}
    expected.update(("source", sha256(source)) for source in sources)
    actual = {(item["role"], item["sha256"]) for item in provenance["inputs"]}
    assert actual == expected

jacoco = load(jacoco_json)
assert jacoco["schema"] == "codegauge-result/v1"
assert jacoco["analysis"]["status"] == "COMPLETE"
assert_hashes(jacoco, jacoco_input, [])

typescript = load(typescript_json)
assert typescript["schema"] == "codegauge-result/v2"
assert typescript["profile"] == "typescript-oxc-istanbul-v2"
assert typescript["analysis"]["status"] == "PARTIAL"
evidence = typescript["analysis"]["evidence"]
assert (evidence["expected"], evidence["measured"], evidence["omitted"], evidence["excluded"]) == (3, 1, 2, 0)
assert {item["reason"] for item in evidence["omissions"]} == {
    "coverage-file-missing",
    "no-owned-statements",
}
assert_hashes(typescript, coverage_input, source_inputs)
PY
```

This smoke parses stdout as JSON and validates both schemas/statuses, TypeScript evidence counts and omission reasons, and exact primary plus role-tagged input hashes. It keeps diagnostics in separate stderr files. The test accepts an explicit local binary and needs no fixture regeneration or registry credentials.

For a real base/candidate comparison, Harness should invoke the same local binary and profile separately on corresponding artifacts generated with the same instrumentation settings:

```sh
if "$CODEGAUGE_BIN" analyze --profile jvm-jacoco-v1 \
  --input "coverage=$BASELINE_REPORT" --format json >before.json 2>before.stderr; then
  before_status=0
else
  before_status=$?
fi
if "$CODEGAUGE_BIN" analyze --profile jvm-jacoco-v1 \
  --input "coverage=$CANDIDATE_REPORT" --format json >after.json 2>after.stderr; then
  after_status=0
else
  after_status=$?
fi
```

Harness captures each JSON result, status, and stderr, then performs comparison and policy decisions. CodeGauge only measures each input and emits its result; it has no comparison or pass/fail command. The checked-in JaCoCo and Vitest fixtures are different-format contract tests, not a before/after pair. Keep provenance intact when comparing different artifacts: their paths and hashes are expected to differ. For deterministic repeated runs on identical inputs, mask only `analysis_timestamp`.

### Risks

- Exit `6` represents both `PARTIAL` and `INCOMPATIBLE_MEASUREMENTS`; inspect the JSON schema/status or error `code`, not only the process status. Never treat partial evidence or an error as an automatic pass.
- The checked-in fixtures establish complete and partial contract outcomes but do not form a comparable base/candidate pair.
- A before/after result includes changing provenance. Compare measurement fields deliberately and preserve input paths/hashes for audit; do not strip provenance as if it were an irrelevant volatile field.
- Harness Bash `*` is permissive. Keep commands and paths explicit; do not broaden permissions or add Harness policy.
- Do not assume a public package is available. Cargo registry status remains unverified.

### Ready for Proposal

Yes. The proposal can stay within CodeGauge: document the verified CLI contract, add a local-binary smoke test, and run it in the existing locked-toolchain CI quality job. Do not add an MCP adapter unless a concrete shell limitation or measurable benefit is identified.