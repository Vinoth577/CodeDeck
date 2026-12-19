import unittest

from codedeck_skillrack.formatting import render


class RenderTest(unittest.TestCase):
    def test_scalars_and_none(self):
        self.assertEqual(render(None), "-")
        self.assertEqual(render(True), "yes")
        self.assertEqual(render(3), "3")

    def test_dict_tree(self):
        text = render({"total": 2, "info": {"name": "x"}})
        self.assertEqual(text, "total: 2\ninfo:\n  name: x")

    def test_list_of_dicts_becomes_table(self):
        text = render([{"title": "A", "id": 1}, {"title": "B", "solved": 2}])
        lines = text.splitlines()
        self.assertEqual(lines[0], "title | id | solved")
        self.assertIn("A | 1 | -", lines)
        self.assertIn("B | - | 2", lines)

    def test_long_cells_are_truncated(self):
        text = render([{"statement": "x" * 100}])
        body = text.splitlines()[1]
        self.assertEqual(len(body), 64)
        self.assertTrue(body.endswith("…"))

    def test_scalar_list_bullets(self):
        self.assertEqual(render(["a", "b"]), "- a\n- b")


if __name__ == "__main__":
    unittest.main()
