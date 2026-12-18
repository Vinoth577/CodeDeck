#!/usr/bin/env python3
"""Emit oracle results for a directory of privacy-reviewed captcha fixtures."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--reference-root",
        type=Path,
        required=True,
        help="checkout of skillrack-captcha-solver",
    )
    parser.add_argument("images", type=Path, help="directory of fixture inputs")
    args = parser.parse_args()
    sys.path.insert(0, str(args.reference_root.resolve()))
    try:
        from skillrack_captcha_solver import solve_captcha_png
    except ImportError as exc:
        print(f"cannot import reference captcha solver: {exc}", file=sys.stderr)
        return 2

    files = sorted(path for path in args.images.iterdir() if path.is_file())
    for path in files:
        try:
            value = solve_captcha_png(path.read_bytes())
        except OSError as exc:
            print(f"cannot read fixture {path}: {exc}", file=sys.stderr)
            return 2
        print(json.dumps({"id": path.stem, "value": value}, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
