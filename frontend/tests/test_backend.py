import json
import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from codedeck_skillrack import BackendError, backend

FAKE = """#!/usr/bin/env python3
import json, sys
args = sys.argv[1:]
if args and args[0] == "fail":
    print(json.dumps({"ok": False, "error": {"code": "usage", "message": "bad flags"}}), file=sys.stderr)
    raise SystemExit(2)
print(json.dumps({"ok": True, "data": {"args": args, "levels": [{"label": "Level 1", "lev": 1}]}}))
"""


class BackendTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        script = Path(self.tmp.name) / "fake-skillrack.py"
        script.write_text(FAKE)
        if os.name == "nt":
            launcher = Path(self.tmp.name) / "fake-skillrack.cmd"
            launcher.write_text(f'@echo off\r\n"{sys.executable}" "{script}" %*\r\n')
            self.binary = str(launcher)
        else:
            script.chmod(script.stat().st_mode | stat.S_IXUSR)
            self.binary = str(script)
        patcher = mock.patch.dict(os.environ, {"CODDECK_SKILLRACK_BIN": self.binary})
        patcher.start()
        self.addCleanup(patcher.stop)
        self.addCleanup(self.tmp.cleanup)

    def test_binary_path_uses_env(self):
        self.assertEqual(backend.binary_path(), self.binary)

    def test_success_returns_data_payload(self):
        data = backend.run(["problems", "levels"])
        self.assertEqual(data["args"], ["problems", "levels"])
        self.assertEqual(data["levels"][0]["lev"], 1)

    def test_error_raises_with_code_and_exit(self):
        with self.assertRaises(BackendError) as caught:
            backend.run(["fail"])
        self.assertEqual(caught.exception.code, "usage")
        self.assertEqual(caught.exception.exit_code, 2)
        self.assertIn("bad flags", str(caught.exception))

    def test_missing_binary_is_reported(self):
        with mock.patch.dict(os.environ, {"CODDECK_SKILLRACK_BIN": "/nonexistent/skillrack"}):
            with self.assertRaises(BackendError) as caught:
                backend.run(["status"])
        self.assertEqual(caught.exception.code, "missing_binary")


if __name__ == "__main__":
    unittest.main()
