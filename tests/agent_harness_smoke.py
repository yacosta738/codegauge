#!/usr/bin/env python3
"""Exercise the local CodeGauge CLI contract used by Agent Harness."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[1]
PROFILES = "jvm-jacoco-v1\ntypescript-oxc-istanbul-v2\n"
TIMESTAMP_PATTERN = re.compile(r'("analysis_timestamp"\s*:\s*)"(?:\\.|[^"\\])*"')


class SmokeFailure(Exception):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SmokeFailure(message)


def resolve_binary(argument: str | None) -> Path:
    configured = argument or os.environ.get("CODEGAUGE_BIN")
    if configured:
        path = Path(configured).expanduser()
        if not path.is_absolute():
            path = ROOT / path
    else:
        name = "codegauge.exe" if os.name == "nt" else "codegauge"
        path = ROOT / "target" / "debug" / name

    path = path.resolve()
    require(path.is_file(), f"CodeGauge binary not found: {path}; build it or pass --binary/CODEGAUGE_BIN")
    if os.name != "nt":
        require(os.access(path, os.X_OK), f"CodeGauge binary is not executable: {path}")
    return path


def run_cli(binary: Path, arguments: list[str], expected_exit: int, label: str) -> subprocess.CompletedProcess[str]:
    try:
        process = subprocess.run(
            [str(binary), *arguments],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as error:
        raise SmokeFailure(f"{label}: could not run {binary}: {error}") from error

    require(
        process.returncode == expected_exit,
        f"{label}: expected exit {expected_exit}, got {process.returncode}; stderr={process.stderr!r}",
    )
    return process


def parse_document(stdout: str, label: str) -> dict[str, Any]:
    try:
        document = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise SmokeFailure(f"{label}: stdout is not one JSON document: {error}") from error
    require(isinstance(document, dict), f"{label}: JSON stdout is not an object")
    return document


def require_fields(value: Any, fields: tuple[str, ...], label: str) -> None:
    require(isinstance(value, dict), f"{label}: expected a JSON object")
    missing = [field for field in fields if field not in value]
    require(not missing, f"{label}: missing fields {missing}")


def file_digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def normalized_path(value: str) -> Path:
    path = Path(value)
    return (path if path.is_absolute() else ROOT / path).resolve()


def check_provenance(
    document: dict[str, Any], inputs: list[tuple[str, Path]], label: str
) -> None:
    provenance = document.get("provenance")
    require_fields(provenance, ("input", "inputs", "analysis_timestamp"), f"{label} provenance")
    coverage_path = next(path for role, path in inputs if role == "coverage")
    primary = provenance["input"]
    require_fields(primary, ("path", "sha256"), f"{label} primary input")
    require(normalized_path(primary["path"]) == coverage_path.resolve(), f"{label}: primary input path mismatch")
    require(primary["sha256"] == file_digest(coverage_path), f"{label}: primary input SHA-256 mismatch")

    role_inputs = provenance["inputs"]
    require(isinstance(role_inputs, list), f"{label}: provenance.inputs is not an array")
    expected = {(role, path.resolve()): file_digest(path) for role, path in inputs}
    actual: dict[tuple[str, Path], str] = {}
    for role_input in role_inputs:
        require_fields(role_input, ("role", "path", "sha256"), f"{label} role input")
        key = (role_input["role"], normalized_path(role_input["path"]))
        require(key not in actual, f"{label}: duplicate role input {key}")
        actual[key] = role_input["sha256"]
    require(actual == expected, f"{label}: role input paths or SHA-256 digests do not match declared inputs")
    require(
        all(re.fullmatch(r"[0-9a-f]{64}", digest) for digest in actual.values()),
        f"{label}: role input digest is not lowercase SHA-256",
    )
    timestamp = provenance["analysis_timestamp"]
    require(isinstance(timestamp, str) and timestamp, f"{label}: analysis_timestamp is missing")


def check_tool_version(document: dict[str, Any], version: str, label: str) -> None:
    tool = document.get("tool")
    require_fields(tool, ("name", "version"), f"{label} tool")
    require(tool["name"] == "codegauge", f"{label}: unexpected tool name {tool['name']!r}")
    require(tool["version"] == version, f"{label}: tool version does not match `version` output")


def check_jacoco(binary: Path, version: str) -> None:
    coverage = ROOT / "fixtures" / "jacoco" / "official-report.xml"
    require(coverage.is_file(), f"JaCoCo fixture not found: {coverage}")
    result = run_cli(
        binary,
        ["analyze", "--profile", "jvm-jacoco-v1", "--input", "coverage=fixtures/jacoco/official-report.xml", "--format", "json"],
        0,
        "JaCoCo complete analysis",
    )
    document = parse_document(result.stdout, "JaCoCo complete analysis")
    require_fields(document, ("schema", "tool", "profile", "analysis", "summary", "symbols", "provenance"), "JaCoCo result")
    require(document["schema"] == "codegauge-result/v1", "JaCoCo result schema is not codegauge-result/v1")
    require(document["profile"] == "jvm-jacoco-v1", "JaCoCo result profile mismatch")
    require(document["analysis"].get("status") == "COMPLETE", "JaCoCo result is not COMPLETE")
    symbols = document["symbols"]
    require(isinstance(symbols, list), "JaCoCo symbols is not an array")
    require(
        any(symbol.get("symbol", {}).get("id") == "java:com/acme/Fixture#covered()I" for symbol in symbols),
        "JaCoCo result is missing java:com/acme/Fixture#covered()I",
    )
    check_tool_version(document, version, "JaCoCo result")
    check_provenance(document, [("coverage", coverage)], "JaCoCo result")


def check_typescript(binary: Path) -> None:
    coverage = ROOT / "fixtures" / "typescript" / "vitest" / "coverage-final.json"
    covered = ROOT / "fixtures" / "typescript" / "vitest" / "src" / "covered.ts"
    omitted = ROOT / "fixtures" / "typescript" / "vitest" / "src" / "omitted.ts"
    inputs = [("coverage", coverage), ("source", covered), ("source", omitted)]
    for _, path in inputs:
        require(path.is_file(), f"TypeScript fixture not found: {path}")

    arguments = [
        "analyze",
        "--profile",
        "typescript-oxc-istanbul-v2",
        "--input",
        "coverage=fixtures/typescript/vitest/coverage-final.json",
        "--input",
        "source=fixtures/typescript/vitest/src/covered.ts",
        "--input",
        "source=fixtures/typescript/vitest/src/omitted.ts",
        "--format",
        "json",
    ]
    first = run_cli(binary, arguments, 6, "TypeScript partial analysis")
    document = parse_document(first.stdout, "TypeScript partial analysis")
    require_fields(document, ("schema", "tool", "profile", "analysis", "symbols", "provenance"), "TypeScript result")
    require(document["schema"] == "codegauge-result/v2", "TypeScript result schema is not codegauge-result/v2")
    require(document["profile"] == "typescript-oxc-istanbul-v2", "TypeScript result profile mismatch")
    analysis = document["analysis"]
    require(analysis.get("status") == "PARTIAL", "TypeScript result is not PARTIAL")
    evidence = analysis.get("evidence")
    require_fields(evidence, ("expected", "measured", "omitted", "excluded", "omissions"), "TypeScript evidence")
    require(
        tuple(evidence[key] for key in ("expected", "measured", "omitted", "excluded")) == (3, 1, 2, 0),
        "TypeScript evidence counts are not expected=3/measured=1/omitted=2/excluded=0",
    )
    omissions = evidence["omissions"]
    expected_omissions = [
        {
            "symbol_id": "typescript:fixtures/typescript/vitest/src/covered.ts#empty@55-80",
            "reason": "no-owned-statements",
        },
        {
            "symbol_id": "typescript:fixtures/typescript/vitest/src/omitted.ts#omitted@7-49",
            "reason": "coverage-file-missing",
        },
    ]
    require(omissions == expected_omissions, "TypeScript omission IDs or reasons do not match the fixture contract")
    check_provenance(document, inputs, "TypeScript result")

    second = run_cli(binary, arguments, 6, "Repeated TypeScript partial analysis")
    second_document = parse_document(second.stdout, "Repeated TypeScript partial analysis")
    require(mask_timestamp(first.stdout, document) == mask_timestamp(second.stdout, second_document),
            "TypeScript stdout changed between identical runs outside analysis_timestamp")


def mask_timestamp(stdout: str, document: dict[str, Any]) -> str:
    provenance = document.get("provenance")
    require_fields(provenance, ("analysis_timestamp",), "result provenance")
    require(isinstance(provenance["analysis_timestamp"], str), "analysis_timestamp is not a string")
    masked, count = TIMESTAMP_PATTERN.subn(lambda match: match.group(1) + '"<masked>"', stdout)
    require(count == 1, f"expected one analysis_timestamp in stdout, found {count}")
    return masked


def check_malformed_jacoco(binary: Path) -> None:
    malformed = ROOT / "fixtures" / "jacoco" / "malformed.xml"
    require(malformed.is_file(), f"Malformed JaCoCo fixture not found: {malformed}")
    result = run_cli(
        binary,
        ["analyze", "--profile", "jvm-jacoco-v1", "--input", "coverage=fixtures/jacoco/malformed.xml", "--format", "json"],
        5,
        "Malformed JaCoCo analysis",
    )
    document = parse_document(result.stdout, "Malformed JaCoCo analysis")
    require_fields(document, ("schema", "tool", "code", "message", "details"), "Malformed JaCoCo error")
    require(document["schema"] == "codegauge-error/v1", "Malformed JaCoCo error schema mismatch")
    require(document["code"] == "INVALID_INPUT", "Malformed JaCoCo error code mismatch")
    require(bool(result.stderr.strip()), "Malformed JaCoCo diagnostics were not written to stderr")


def check_missing_input(binary: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="codegauge-agent-harness-") as temporary_directory:
        missing_path = Path(temporary_directory) / "missing-report.xml"
        require(not missing_path.exists(), "missing-input fixture unexpectedly exists")
        result = run_cli(
            binary,
            [
                "analyze",
                "--profile",
                "jvm-jacoco-v1",
                "--input",
                f"coverage={missing_path}",
                "--format",
                "json",
            ],
            3,
            "Missing input analysis",
        )
        document = parse_document(result.stdout, "Missing input analysis")
        require_fields(document, ("schema", "tool", "code", "message", "details"), "Missing input error")
        require(document["schema"] == "codegauge-error/v1", "Missing input error schema mismatch")
        require(document["code"] == "INPUT_NOT_FOUND", "Missing input error code mismatch")
        require(bool(result.stderr.strip()), "Missing input diagnostics were not written to stderr")


def run_smoke(binary_argument: str | None) -> None:
    binary = resolve_binary(binary_argument)
    version_result = run_cli(binary, ["version"], 0, "version")
    require(not version_result.stderr, "version wrote unexpected diagnostics to stderr")
    match = re.fullmatch(r"codegauge ([^\s]+)\n", version_result.stdout)
    require(match is not None, "version stdout must be exactly `codegauge <version>` followed by a newline")
    version = match.group(1)

    profiles = run_cli(binary, ["profiles"], 0, "profiles")
    require(not profiles.stderr, "profiles wrote unexpected diagnostics to stderr")
    require(profiles.stdout == PROFILES, "profiles stdout does not exactly match the supported profile list")

    check_jacoco(binary, version)
    check_typescript(binary)
    check_missing_input(binary)
    check_malformed_jacoco(binary)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", help="local CodeGauge executable; defaults to CODEGAUGE_BIN or target/debug/codegauge")
    arguments = parser.parse_args()
    try:
        run_smoke(arguments.binary)
    except (SmokeFailure, OSError) as error:
        print(f"AGENT HARNESS SMOKE: FAIL: {error}", file=sys.stderr)
        return 1
    print("AGENT HARNESS SMOKE: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())