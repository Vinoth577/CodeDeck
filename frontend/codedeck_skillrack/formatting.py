"""Readable terminal rendering of the CLI's JSON payloads."""

from __future__ import annotations

import json
from typing import Any

MAX_CELL = 64


def render(value: Any, indent: int = 0) -> str:
    """Renders a JSON value as an indented tree or a compact record table."""
    pad = "  " * indent
    if isinstance(value, dict):
        lines: list[str] = []
        for key, item in value.items():
            if isinstance(item, (dict, list)):
                lines.append(f"{pad}{key}:")
                lines.append(render(item, indent + 1))
            else:
                lines.append(f"{pad}{key}: {_scalar(item)}")
        return "\n".join(lines)
    if isinstance(value, list):
        if value and all(isinstance(item, dict) for item in value):
            return _table(value, pad)
        return "\n".join(f"{pad}- {_inline(item)}" for item in value)
    return f"{pad}{_scalar(value)}"


def _table(rows: list[dict[str, Any]], pad: str) -> str:
    keys: list[str] = []
    for row in rows:
        for key in row:
            if key not in keys:
                keys.append(key)
    lines = [pad + " | ".join(keys)]
    for row in rows:
        lines.append(pad + " | ".join(_cell(row.get(key)) for key in keys))
    return "\n".join(lines)


def _cell(value: Any) -> str:
    text = _inline(value)
    if len(text) > MAX_CELL:
        return text[: MAX_CELL - 1] + "…"
    return text


def _inline(value: Any) -> str:
    if isinstance(value, (dict, list)):
        return json.dumps(value, ensure_ascii=False)
    return _scalar(value)


def _scalar(value: Any) -> str:
    if value is None:
        return "-"
    if isinstance(value, bool):
        return "yes" if value else "no"
    return str(value)
