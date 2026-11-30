#!/usr/bin/env python3
"""Small red/green contract checks for the CodeGauge README."""

from __future__ import annotations

import sys
from pathlib import Path


README = Path(__file__).resolve().parents[1] / "README.md"

REQUIRED_FRAGMENTS = (
    "measures evidence, not policy",
    "independent from agent-harness",
    "does not run Maven, Gradle, tests, or JaCoCo",
    "workspace MSRV is Rust 1.98.1",
    "pinned Rust/Cargo toolchain 1.100.0",
    "cargo metadata --locked",
    "cargo test --workspace --locked",
    "cargo fmt --all -- --check",
    "cargo clippy --workspace --all-targets --locked -- -D warnings",
    "codegauge --help",
    "codegauge analyze --help",
    "codegauge analyze --profile jvm-jacoco-v1 --input coverage=PATH --format json",
    "codegauge analyze --profile typescript-oxc-istanbul-v2 --input coverage=PATH --input source=PATH --format json",
    "codegauge profiles",
    "codegauge version",
    "Help is written to stdout and exits 0",
    "If printing help fails",
    "exits 1",
    "stdout may contain no JSON",
    "jvm-jacoco-v1",
    "typescript-oxc-istanbul-v2",
    "coverage=PATH",
    "source=PATH",
    "crap-original-v1",
    "codegauge-result/v1",
    "codegauge-result/v2",
    "codegauge-error/v1",
    "PARTIAL",
    "INCOMPATIBLE_MEASUREMENTS",
    "provenance.inputs",
    "native Kover",
    "useJacoco()",
    "Istanbul",
    "raw V8",
    "TSX",
    "0/2/3/4/5/6/10",
    "COMPLEXITY",
    "INSTRUCTION",
    "missing evidence never becomes zero",
    "schemas/",
    "SHA-256",
    "analysis_timestamp",
    "64 MiB",
    "depth 128",
    "100,000 classes and methods",
    "16 counters per method",
    "1,000,000,000",
    "crap4java",
    "crap4go",
    "crap4clj",
    "Release checklist",
    "immutable Git revision",
    "artifact SHA-256",
    "cross-platform binaries were produced",
)


def main() -> int:
    text = " ".join(README.read_text(encoding="utf-8").replace("`", "").split())
    missing = [fragment for fragment in REQUIRED_FRAGMENTS if fragment not in text]
    if missing:
        print("README CHECKS: FAIL")
        for fragment in missing:
            print(f"- missing: {fragment}")
        return 1

    print("README CHECKS: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
