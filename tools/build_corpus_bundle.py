#!/usr/bin/env python3
"""Create a deterministic JSON bundle from a local skillrack-solutions checkout."""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path
from typing import Any


def _frontmatter(text: str) -> dict[str, Any]:
    match = re.match(r"^---\n(.*?)\n---\n?", text, re.S)
    if match is None:
        raise ValueError("statement has no YAML frontmatter")
    fields: dict[str, Any] = {}
    for line in match.group(1).splitlines():
        if ":" not in line:
            raise ValueError(f"malformed frontmatter line: {line!r}")
        key, value = (part.strip() for part in line.split(":", 1))
        if value == "null":
            parsed: Any = None
        elif value.startswith('"'):
            parsed = json.loads(value)
        elif value.startswith("["):
            parsed = json.loads(value)
        elif value.isdigit():
            parsed = int(value)
        else:
            parsed = value
        fields[key] = parsed
    return fields


def build_bundle(reference_root: Path, source_commit: str) -> dict[str, Any]:
    if not re.fullmatch(r"[0-9a-fA-F]{40}", source_commit):
        raise ValueError("source commit must be a 40-character Git SHA")
    statement_paths = sorted((reference_root / "statements").glob("*.md"))
    solution_paths = sorted(path for path in (reference_root / "solutions").iterdir() if path.is_file())
    if len(statement_paths) != 938 or len(solution_paths) != 1238:
        raise ValueError(
            f"unexpected corpus size: {len(statement_paths)} statements, "
            f"{len(solution_paths)} solutions"
        )
    has_id = 0
    learn_units = 0
    statements = []
    allowed_statuses = {
        "verified-recorded",
        "solved-inspected",
        "site-viewed",
        "unsolved-authored",
    }
    for path in statement_paths:
        contents = path.read_text(encoding="utf-8")
        metadata = _frontmatter(contents)
        if metadata.get("status", "").strip('"') not in allowed_statuses:
            raise ValueError(f"{path.name}: unsupported solution trust status")
        if metadata.get("program_id") is None:
            if metadata.get("level") != 1 or not metadata.get("chapter_title"):
                raise ValueError(f"{path.name}: missing program_id is not a Learn unit")
            learn_units += 1
        else:
            has_id += 1
        statements.append(
            {"path": path.relative_to(reference_root).as_posix(), "contents": contents}
        )
    if (has_id, learn_units) != (582, 356):
        raise ValueError(f"unexpected ID split: {has_id} IDs, {learn_units} Learn units")
    solutions = [
        {"path": path.relative_to(reference_root).as_posix(), "contents": path.read_text(encoding="utf-8")}
        for path in solution_paths
    ]
    return {
        "schema_version": 1,
        "source_commit": source_commit.lower(),
        "statements": statements,
        "solutions": solutions,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-root", type=Path, required=True)
    parser.add_argument("--source-commit", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        bundle = build_bundle(args.reference_root.resolve(), args.source_commit)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(
            json.dumps(bundle, ensure_ascii=False, separators=(",", ":")) + "\n",
            encoding="utf-8",
        )
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    print(f"Bundled {len(bundle['statements'])} statements and {len(bundle['solutions'])} solutions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
