#!/usr/bin/env python3
"""Validate golden manifests and compare offline Python/Rust result files."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parent.parent
GOLDEN_ROOT = REPO_ROOT / "tests" / "golden"
MANIFESTS = (
    GOLDEN_ROOT / "captcha" / "manifest.json",
    GOLDEN_ROOT / "parsers" / "manifest.json",
    GOLDEN_ROOT / "search" / "manifest.json",
)


class ParityError(Exception):
    """Input data cannot be used for a deterministic parity comparison."""


def _canonical(value: Any) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def load_manifest(path: Path) -> tuple[list[dict[str, Any]], Path]:
    try:
        manifest_path = path.resolve(strict=True)
        golden_root = GOLDEN_ROOT.resolve(strict=True)
        manifest_path.relative_to(golden_root)
        document = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise ParityError(f"cannot read manifest {path}: {exc}") from exc

    if not isinstance(document, dict) or document.get("schema_version") != 1:
        raise ParityError(f"{path}: expected schema_version 1")
    fixtures = document.get("fixtures")
    if not isinstance(fixtures, list):
        raise ParityError(f"{path}: fixtures must be an array")

    area_root = manifest_path.parent.resolve()
    seen: set[str] = set()
    for index, fixture in enumerate(fixtures):
        where = f"{path}: fixtures[{index}]"
        if not isinstance(fixture, dict):
            raise ParityError(f"{where} must be an object")
        if manifest_path.parent.name == "parsers":
            operation = fixture.get("operation")
            if not isinstance(operation, str) or not operation.strip():
                raise ParityError(f"{where}.operation must be a non-empty string")
            options = fixture.get("options", {})
            if not isinstance(options, dict):
                raise ParityError(f"{where}.options must be an object")
        fixture_id = fixture.get("id")
        if not isinstance(fixture_id, str) or not fixture_id.strip():
            raise ParityError(f"{where}.id must be a non-empty string")
        if fixture_id in seen:
            raise ParityError(f"{where}: duplicate fixture id {fixture_id!r}")
        seen.add(fixture_id)
        input_path = fixture.get("input")
        if not isinstance(input_path, str) or not input_path:
            raise ParityError(f"{where}.input must be a non-empty relative path")
        relative_input = Path(input_path)
        if relative_input.is_absolute():
            raise ParityError(f"{where}.input must be relative")
        resolved_input = (area_root / relative_input).resolve()
        try:
            resolved_input.relative_to(area_root)
        except ValueError as exc:
            raise ParityError(f"{where}.input escapes its fixture area") from exc
        if not resolved_input.is_file():
            raise ParityError(f"{where}.input does not exist: {input_path}")
        if "expected" not in fixture:
            raise ParityError(f"{where}.expected is required")
        has_rust_override = "expected_rust" in fixture
        review_reason = fixture.get("review_reason")
        if has_rust_override and (
            not isinstance(review_reason, str) or not review_reason.strip()
        ):
            raise ParityError(
                f"{where}.expected_rust requires a non-empty review_reason"
            )
        if review_reason is not None and not has_rust_override:
            raise ParityError(f"{where}.review_reason requires expected_rust")
    return fixtures, area_root


def load_results(path: Path) -> dict[str, Any]:
    results: dict[str, Any] = {}
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as exc:
        raise ParityError(f"cannot read results {path}: {exc}") from exc
    for line_number, line in enumerate(lines, 1):
        if not line.strip():
            raise ParityError(f"{path}:{line_number}: blank lines are not allowed")
        try:
            record = json.loads(line)
        except json.JSONDecodeError as exc:
            raise ParityError(f"{path}:{line_number}: invalid JSON: {exc}") from exc
        if not isinstance(record, dict):
            raise ParityError(f"{path}:{line_number}: expected a JSON object")
        fixture_id = record.get("id")
        if not isinstance(fixture_id, str) or not fixture_id:
            raise ParityError(f"{path}:{line_number}: id must be a non-empty string")
        if "value" not in record:
            raise ParityError(f"{path}:{line_number}: value is required")
        if fixture_id in results:
            raise ParityError(f"{path}:{line_number}: duplicate id {fixture_id!r}")
        results[fixture_id] = record["value"]
    return results


def audit() -> int:
    count = 0
    for manifest_path in MANIFESTS:
        fixtures, _ = load_manifest(manifest_path)
        count += len(fixtures)
        print(f"OK {manifest_path.relative_to(REPO_ROOT)}: {len(fixtures)} fixtures")
    print(f"Registered fixtures: {count}; parity comparisons: 0")
    return 0


def compare(manifest_path: Path, python_path: Path, rust_path: Path) -> int:
    fixtures, _ = load_manifest(manifest_path)
    expected_ids = {fixture["id"] for fixture in fixtures}
    python_results = load_results(python_path)
    rust_results = load_results(rust_path)
    mismatches: list[str] = []
    for name, results in (("Python", python_results), ("Rust", rust_results)):
        missing = expected_ids - results.keys()
        extra = results.keys() - expected_ids
        if missing:
            mismatches.append(f"{name} missing IDs: {', '.join(sorted(missing))}")
        if extra:
            mismatches.append(f"{name} unknown IDs: {', '.join(sorted(extra))}")

    python_matched = 0
    rust_matched = 0
    reviewed_deviations = 0
    for fixture in fixtures:
        fixture_id = fixture["id"]
        if fixture_id not in python_results or fixture_id not in rust_results:
            continue
        expected = _canonical(fixture["expected"])
        python_value = _canonical(python_results[fixture_id])
        rust_value = _canonical(rust_results[fixture_id])
        if python_value != expected:
            mismatches.append(f"{fixture_id}: Python differs from expected")
        else:
            python_matched += 1
        rust_expected = _canonical(fixture.get("expected_rust", fixture["expected"]))
        if rust_value != rust_expected:
            mismatches.append(f"{fixture_id}: Rust differs from expected_rust")
        else:
            rust_matched += 1
        if rust_expected != expected:
            reviewed_deviations += 1

    print(
        f"Compared: {len(fixtures)}; Python baseline matches: {python_matched}; "
        f"Rust expected matches: {rust_matched}; reviewed deviations: "
        f"{reviewed_deviations}"
    )
    if mismatches:
        for mismatch in mismatches:
            print(f"FAIL {mismatch}", file=sys.stderr)
        return 1
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("audit", help="validate all offline golden manifests")
    compare_parser = commands.add_parser("compare", help="compare JSONL results")
    compare_parser.add_argument("--manifest", type=Path, required=True)
    compare_parser.add_argument("--python-results", type=Path, required=True)
    compare_parser.add_argument("--rust-results", type=Path, required=True)
    args = parser.parse_args()
    try:
        if args.command == "audit":
            return audit()
        return compare(args.manifest, args.python_results, args.rust_results)
    except ParityError as exc:
        print(f"ERROR {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
