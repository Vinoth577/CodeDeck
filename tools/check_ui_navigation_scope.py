"""Check that Flutter sidebar destinations map to actual brief screens."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAVIGATION_PATH = ROOT / "ui/lib/widgets/workspace_navigation.dart"
BRIEF_PATH = ROOT / "FUNCTIONAL-BRIEF.md"

DESTINATION_LIST_PATTERN = re.compile(
    r"const\s+workspaceDestinations\s*=\s*\[(?P<body>.*?)\];", re.DOTALL
)
DESTINATION_CALL_PATTERN = re.compile(
    r"WorkspaceDestination\((?P<arguments>.*?)\)", re.DOTALL
)
LABEL_PATTERN = re.compile(r"^\s*'(?P<label>[^']+)'\s*,")
SECTION_REFERENCE_PATTERN = re.compile(
    r"screenSection:\s*'(?P<section>6\.\d+)'"
)
HEADING_PATTERN = re.compile(
    r"^###\s+(?P<section>6\.\d+)\s+(?P<title>.+)$", re.MULTILINE
)


def _normalize(value: str) -> str:
    return re.sub(r"[^a-z0-9]", "", value.lower())


def check_navigation_scope(navigation: str, brief: str) -> list[str]:
    destination_list = DESTINATION_LIST_PATTERN.search(navigation)
    if destination_list is None:
        return [
            (
                f"{NAVIGATION_PATH.relative_to(ROOT)}: cannot find the "
                "workspaceDestinations list."
            )
        ]

    sections = {
        match.group("section"): match.group("title").strip()
        for match in HEADING_PATTERN.finditer(brief)
    }
    errors = []
    seen_labels = set()
    destination_body = destination_list.group("body")
    destinations = list(DESTINATION_CALL_PATTERN.finditer(destination_body))

    if not destinations:
        return [
            (
                f"{NAVIGATION_PATH.relative_to(ROOT)}: no destinations found; "
                "add each planned screen with its screenSection from "
                "FUNCTIONAL-BRIEF.md."
            )
        ]

    for destination in destinations:
        arguments = destination.group("arguments")
        label_match = LABEL_PATTERN.search(arguments)
        section_match = SECTION_REFERENCE_PATTERN.search(arguments)
        line_number = navigation.count(
            "\n", 0, destination_list.start("body") + destination.start()
        ) + 1
        location = f"{NAVIGATION_PATH.relative_to(ROOT)}:{line_number}"

        if label_match is None:
            errors.append(
                f"{location}: destination label must be a quoted string."
            )
            continue

        label = label_match.group("label")
        if section_match is None:
            errors.append(
                f"{location}: '{label}' has no screenSection. Map it to a screen "
                f"from {BRIEF_PATH.name}; tabs and ambient UI are not destinations."
            )
            continue

        section = section_match.group("section")
        title = sections.get(section)

        if label in seen_labels:
            errors.append(f"{location}: duplicate workspace destination '{label}'.")
            continue
        seen_labels.add(label)

        if title is None:
            errors.append(
                f"{location}: destination '{label}' references missing brief "
                f"section {section}; use a screen section from {BRIEF_PATH.name}."
            )
            continue

        normalized_title = _normalize(title)
        if "globaloverlays" in normalized_title or "overlay" in normalized_title:
            errors.append(
                f"{location}: '{label}' maps to {section} '{title}', which is "
                "ambient UI, not a workspace screen destination."
            )
            continue

        if _normalize(label) not in normalized_title:
            errors.append(
                f"{location}: '{label}' does not appear in screen {section} "
                f"'{title}'. Map the destination to its matching brief screen; "
                "tabs and ambient UI are not sidebar destinations."
            )

    return errors


def main() -> int:
    navigation = NAVIGATION_PATH.read_text(encoding="utf-8")
    brief = BRIEF_PATH.read_text(encoding="utf-8")
    errors = check_navigation_scope(navigation, brief)
    if errors:
        print("UI navigation scope check failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1

    print("UI navigation scope check passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
