#!/usr/bin/env python3
"""Emit JSONL reference results for M2 parser manifest records."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any


def _tree(node: Any) -> dict[str, Any]:
    from skillrack.htmlutil import Node

    children = [
        _tree(child) if isinstance(child, Node) else child
        for child in node.children
    ]
    return {"tag": node.tag, "attrs": node.attrs, "children": children}


def _result(operation: str, source: str, options: dict[str, Any]) -> Any:
    from skillrack import partial
    from skillrack.htmltext import (
        cells_of,
        description_of,
        header_text,
        html_to_text,
        raw_text,
        text_of,
    )
    from skillrack.htmlutil import (
        classes_of,
        first,
        parse_html,
        rows_of,
    )

    if operation == "html.to_text":
        return text_of(
            parse_html(source), skip_labels=bool(options.get("skip_labels", False))
        )
    if operation == "html.raw_text":
        return raw_text(parse_html(source))
    if operation == "html.html_to_text":
        return html_to_text(source)
    if operation == "html.tree":
        return _tree(parse_html(source))
    if operation == "html.helpers":
        root = parse_html(source)
        card = first(
            root,
            lambda node: "ui-card" in classes_of(node) or "card" in classes_of(node),
        )
        first_row = first(root, lambda node: node.tag == "tr")
        title, label = header_text(card) if card is not None else ("", None)
        return {
            "header_title": title,
            "header_label": label,
            "description": description_of(card) if card is not None else "",
            "row_count": len(rows_of(root)),
            "first_row_cells": cells_of(first_row) if first_row is not None else [],
        }
    if operation == "partial.updates":
        return partial.partial_updates(source)
    if operation == "partial.viewstate":
        return partial.viewstate_of_partial(source, str(options.get("fallback", "")))
    if operation == "partial.progress_text":
        return partial.progress_text(partial.partial_updates(source))
    if operation == "partial.result_text":
        return partial.result_text(partial.partial_updates(source))
    if operation == "partial.is_terminal":
        return partial.is_terminal(source)
    if operation == "partial.is_success":
        return partial.is_success(source)
    if operation == "partial.find_poll_id":
        return partial.find_poll_id(source)
    raise ValueError(f"unknown parser operation: {operation}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-root", type=Path, required=True)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(args.reference_root.resolve()))
    from skillrack.partial import PartialResponseError

    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    base = args.manifest.resolve().parent
    for fixture in manifest["fixtures"]:
        source = (base / fixture["input"]).read_text(encoding="utf-8")
        options = fixture.get("options", {})
        try:
            value = _result(fixture["operation"], source, options)
        except PartialResponseError:
            value = {"error": "partial_response"}
        print(json.dumps({"id": fixture["id"], "value": value}, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
