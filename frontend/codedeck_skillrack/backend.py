"""Subprocess bridge to the ``codedeck-skillrack`` JSON CLI.

The binary prints ``{"ok": true, "data": ...}`` on stdout and
``{"ok": false, "error": {"code", "message"}}`` on stderr (exit 2 for usage
errors, 1 otherwise). This module turns that into Python values and exceptions.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from typing import Any


class BackendError(RuntimeError):
    """A failed CLI call with its non-secret error code and exit status."""

    def __init__(self, code: str, message: str, exit_code: int) -> None:
        super().__init__(message)
        self.code = code
        self.exit_code = exit_code


def binary_path() -> str:
    """Path to the CLI: ``CODDECK_SKILLRACK_BIN``, then PATH, then the bare name."""
    return (
        os.environ.get("CODDECK_SKILLRACK_BIN")
        or shutil.which("codedeck-skillrack")
        or "codedeck-skillrack"
    )


def run(
    args: list[str],
    *,
    input_text: str | None = None,
    timeout: float | None = None,
) -> Any:
    """Runs the CLI and returns the JSON ``data`` payload.

    Raises :class:`BackendError` for a non-zero exit or a missing binary.
    """
    command = [binary_path(), *[str(arg) for arg in args]]
    try:
        completed = subprocess.run(
            command,
            input=input_text,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
    except FileNotFoundError as error:
        raise BackendError(
            "missing_binary", f"codedeck-skillrack not found: {error}", 127
        ) from error
    except subprocess.TimeoutExpired as error:
        raise BackendError("timeout", f"codedeck-skillrack timed out: {error}", 124) from error
    if completed.returncode == 0:
        envelope = _decode(completed.stdout) or {}
        return envelope.get("data", envelope)
    error = (_decode(completed.stderr) or {}).get("error") or {}
    raise BackendError(
        error.get("code", "unknown"),
        error.get("message", completed.stderr.strip() or "unknown backend error"),
        completed.returncode,
    )


def _decode(text: str) -> Any:
    text = text.strip()
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return None
