"""Offline tests for the M0 manifest and result checker."""

from __future__ import annotations

import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import parity


class ParityToolTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp_dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp_dir.cleanup)
        self.root = Path(self.temp_dir.name)
        self.area = self.root / "captcha"
        self.area.mkdir()
        (self.area / "sample.bin").write_bytes(b"offline sample")
        self.manifest = self.area / "manifest.json"
        self.write_manifest(
            [{"id": "sample-1", "input": "sample.bin", "expected": 7}]
        )

    def write_manifest(self, fixtures: list[dict[str, object]]) -> None:
        self.manifest.write_text(
            json.dumps({"schema_version": 1, "fixtures": fixtures}),
            encoding="utf-8",
        )

    def write_results(self, name: str, rows: list[dict[str, object]]) -> Path:
        path = self.root / name
        path.write_text(
            "".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8"
        )
        return path

    def load(self) -> list[dict[str, object]]:
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            fixtures, _ = parity.load_manifest(self.manifest)
        return fixtures

    def test_accepts_valid_manifest_and_exact_parity(self) -> None:
        fixtures = self.load()
        python_results = self.write_results(
            "python.jsonl", [{"id": "sample-1", "value": 7}]
        )
        rust_results = self.write_results(
            "rust.jsonl", [{"id": "sample-1", "value": 7}]
        )
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            self.assertEqual(len(fixtures), 1)
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(
                    parity.compare(self.manifest, python_results, rust_results), 0
                )

    def test_rejects_duplicate_manifest_ids(self) -> None:
        self.write_manifest(
            [
                {"id": "sample-1", "input": "sample.bin", "expected": 7},
                {"id": "sample-1", "input": "sample.bin", "expected": 7},
            ]
        )
        with self.assertRaisesRegex(parity.ParityError, "duplicate fixture id"):
            self.load()

    def test_rejects_invalid_manifest_and_missing_input(self) -> None:
        self.manifest.write_text("not JSON", encoding="utf-8")
        with self.assertRaisesRegex(parity.ParityError, "cannot read manifest"):
            self.load()

        self.write_manifest(
            [{"id": "sample-1", "input": "missing.bin", "expected": 7}]
        )
        with self.assertRaisesRegex(parity.ParityError, "does not exist"):
            self.load()

    def test_rejects_input_path_escape(self) -> None:
        self.write_manifest(
            [{"id": "sample-1", "input": "../outside.bin", "expected": 7}]
        )
        with self.assertRaisesRegex(parity.ParityError, "escapes"):
            self.load()

    def test_rejects_absolute_input_path(self) -> None:
        self.write_manifest(
            [{"id": "sample-1", "input": str(self.area / "sample.bin"), "expected": 7}]
        )
        with self.assertRaisesRegex(parity.ParityError, "must be relative"):
            self.load()

    def test_rejects_missing_and_duplicate_results(self) -> None:
        duplicate_results = self.write_results(
            "duplicate.jsonl",
            [
                {"id": "sample-1", "value": 7},
                {"id": "sample-1", "value": 7},
            ],
        )
        with self.assertRaisesRegex(parity.ParityError, "duplicate id"):
            parity.load_results(duplicate_results)

        missing_results = self.write_results("missing.jsonl", [])
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                io.StringIO()
            ):
                self.assertEqual(
                    parity.compare(self.manifest, missing_results, missing_results), 1
                )

    def test_rejects_malformed_and_unknown_results(self) -> None:
        malformed_results = self.write_results("malformed.jsonl", [])
        malformed_results.write_text("{bad JSON}\n", encoding="utf-8")
        with self.assertRaisesRegex(parity.ParityError, "invalid JSON"):
            parity.load_results(malformed_results)

        unknown_results = self.write_results(
            "unknown.jsonl", [{"id": "other", "value": 7}]
        )
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                io.StringIO()
            ):
                self.assertEqual(
                    parity.compare(self.manifest, unknown_results, unknown_results), 1
                )

    def test_reports_expected_value_mismatch(self) -> None:
        python_results = self.write_results(
            "python.jsonl", [{"id": "sample-1", "value": 7}]
        )
        rust_results = self.write_results(
            "rust.jsonl", [{"id": "sample-1", "value": 8}]
        )
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                io.StringIO()
            ):
                self.assertEqual(
                    parity.compare(self.manifest, python_results, rust_results), 1
                )

    def test_accepts_reviewed_rust_difference_and_requires_reason(self) -> None:
        self.write_manifest(
            [
                {
                    "id": "sample-1",
                    "input": "sample.bin",
                    "expected": 7,
                    "expected_rust": 8,
                    "review_reason": "Different frozen scorer contract.",
                }
            ]
        )
        python_results = self.write_results(
            "python.jsonl", [{"id": "sample-1", "value": 7}]
        )
        rust_results = self.write_results(
            "rust.jsonl", [{"id": "sample-1", "value": 8}]
        )
        with patch.object(parity, "GOLDEN_ROOT", self.root):
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(
                    parity.compare(self.manifest, python_results, rust_results), 0
                )

        self.write_manifest(
            [
                {
                    "id": "sample-1",
                    "input": "sample.bin",
                    "expected": 7,
                    "expected_rust": 8,
                }
            ]
        )
        with self.assertRaisesRegex(parity.ParityError, "review_reason"):
            self.load()


if __name__ == "__main__":
    unittest.main()
