"""Tests for the UI navigation to product-screen scope guard."""

from __future__ import annotations

import unittest
from pathlib import Path

from check_ui_navigation_scope import check_navigation_scope


def _navigation(*entries: str) -> str:
    body = "\n".join(entries)
    return f"const workspaceDestinations = [\n{body}\n];"


class NavigationScopeTests(unittest.TestCase):
    def test_current_workspace_destinations_match_product_screens(self) -> None:
        root = Path(__file__).resolve().parent.parent
        navigation = (root / "ui/lib/widgets/workspace_navigation.dart").read_text(
            encoding="utf-8"
        )
        brief = (root / "FUNCTIONAL-BRIEF.md").read_text(encoding="utf-8")

        self.assertEqual(check_navigation_scope(navigation, brief), [])

    def test_rejects_global_overlay_as_workspace_destination(self) -> None:
        navigation = _navigation(
            "WorkspaceDestination("
            "'Job centre', Icons.work_outline, screenSection: '6.13'),"
        )
        brief = "### 6.13 Global overlays / ambient UI (no new destination)"

        errors = check_navigation_scope(navigation, brief)

        self.assertIn("ambient UI, not a workspace screen destination", errors[0])

    def test_rejects_problem_detail_tab_as_workspace_destination(self) -> None:
        navigation = _navigation(
            "WorkspaceDestination("
            "'Solutions', Icons.menu_book_outlined, screenSection: '6.4'),"
        )
        brief = "### 6.4 Problem detail"

        errors = check_navigation_scope(navigation, brief)

        self.assertIn("does not appear in screen 6.4", errors[0])

    def test_rejects_unknown_screen_section(self) -> None:
        navigation = _navigation(
            "WorkspaceDestination('Today', Icons.today_outlined, "
            "screenSection: '6.99'),"
        )

        errors = check_navigation_scope(navigation, "### 6.2 Home / Today")

        self.assertIn("references missing brief section 6.99", errors[0])

    def test_rejects_destination_without_screen_section(self) -> None:
        navigation = _navigation(
            "WorkspaceDestination('Job centre', Icons.work_outline),"
        )

        errors = check_navigation_scope(navigation, "### 6.2 Home / Today")

        self.assertIn("has no screenSection", errors[0])

    def test_rejects_empty_navigation_declaration(self) -> None:
        errors = check_navigation_scope("const workspaceDestinations = [];", "")

        self.assertIn("no destinations found", errors[0])


if __name__ == "__main__":
    unittest.main()
