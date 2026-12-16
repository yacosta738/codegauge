#!/usr/bin/env bash
# Scope mutations to the pure CRAP calculation and run only its contract tests.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

flags=(
  --package codegauge-core --file crates/codegauge-core/src/lib.rs
  --cargo-arg=--locked --cargo-test-arg=--test --cargo-test-arg=crap
  --jobs 2 --timeout 90 --cap-lints=false
)

# Cargo's manifest warning for the explicit release version is not a Rust lint.
# Deny rustc warnings independently, so the manifest warning cannot hide mutants.
run_strict_rust() {
  local extra=$1 separator=$'\x1f'
  shift
  if [[ ${CARGO_ENCODED_RUSTFLAGS+x} ]]; then
    CARGO_BUILD_WARNINGS=warn CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+${CARGO_ENCODED_RUSTFLAGS}${separator}}-Dwarnings${extra:+${separator}${extra}}" "$@"
  else
    CARGO_BUILD_WARNINGS=warn RUSTFLAGS="${RUSTFLAGS:+${RUSTFLAGS} }-Dwarnings${extra:+ ${extra}}" "$@"
  fi
}

start=$SECONDS
run_strict_rust '' cargo test --locked --package codegauge-core --test crap

# Constant-return mutants can make parameters unused. Keep the clean baseline
# strict and allow only this Rust lint while compiling mutations.
result=0
# Each worker needs its own Cargo target directory; otherwise parallel mutants
# can reuse another worker's build artifacts and report a misleading result.
(
  unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR
  run_strict_rust -Aunused_variables cargo mutants "${flags[@]}"
) || result=$?

# Report only complete outcomes; an empty or interrupted run is not evidence.
report=mutants.out/outcomes.json
counts=$(jq -er '
  select(.end_time != null and .outcomes[0].scenario == "Baseline" and .outcomes[0].summary == "Success")
  | select(.total_mutants > 0 and (.caught + .missed + .timeout + .unviable) == .total_mutants)
  | [.total_mutants, .caught, .missed, .unviable, .timeout] | @tsv
' "$report")
IFS=$'\t' read -r total caught missed unviable timed_out <<< "$counts"
{
  printf '### CRAP formula mutation pilot (advisory)\n\n'
  printf '| Outcome | Count |\n| --- | ---: |\n'
  printf '| Total | %s |\n| Caught | %s |\n| Survived | %s |\n| Unviable | %s |\n| Timed out | %s |\n' \
    "$total" "$caught" "$missed" "$unviable" "$timed_out"
  printf '\nWall time including strict baseline: %s seconds.\n' "$((SECONDS - start))"
} | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"

if (( timed_out > 0 || caught + missed == 0 )); then
  echo '::error::Mutation timeouts or no viable behavioral evidence.' >&2
  exit 1
fi
case "$result" in
  0) ;;
  2) echo '::warning::Surviving mutations require investigation; see the evidence artifact.' ;;
  *) exit "$result" ;;
esac
