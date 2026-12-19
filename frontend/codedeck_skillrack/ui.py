"""Interactive prompts: InquirerPy when installed, plain input otherwise."""

from __future__ import annotations

import sys
from typing import Any, TypeVar

T = TypeVar("T")


class UIError(RuntimeError):
    """Raised when an interactive prompt is needed but no terminal is available."""


def is_interactive() -> bool:
    return sys.stdin.isatty() and sys.stdout.isatty()


def choose(message: str, options: list[tuple[str, T]], *, fuzzy: bool = False) -> T:
    """Lets the user pick one option; ``fuzzy`` enables type-to-filter."""
    if not options:
        raise UIError(f"nothing to choose for {message!r}")
    if not is_interactive():
        raise UIError("interactive terminal required for prompts")
    labels = [label for label, _ in options]
    try:
        from InquirerPy import inquirer
    except ImportError:
        return _fallback(message, options)
    prompt = inquirer.fuzzy if fuzzy else inquirer.select
    selected = prompt(message=message, choices=labels).execute()
    return options[labels.index(selected)][1]


def text(message: str, *, default: str = "") -> str:
    if not is_interactive():
        raise UIError("interactive terminal required for prompts")
    try:
        from InquirerPy import inquirer
    except ImportError:
        answer = input(f"{message}{f' [{default}]' if default else ''}: ").strip()
        return answer or default
    return inquirer.text(message=message, default=default).execute()


def _fallback(message: str, options: list[tuple[str, T]]) -> T:
    print(message)
    for index, (label, _) in enumerate(options, start=1):
        print(f"  {index}. {label}")
    while True:
        raw = input(f"Choose 1-{len(options)}: ").strip()
        if raw.isdigit() and 1 <= int(raw) <= len(options):
            return options[int(raw) - 1][1]
        print("Invalid choice.")
