import unittest
from living_report import compare, report


class CensusTests(unittest.TestCase):
    def setUp(self):
        self.rows = [dict(day=str(i), alive="100", knowledge="50", era="stone") for i in range(11)]

    def test_day_zero(self):
        page = "".join(report(self.rows[:1], self.rows[:1], 0, 42))
        self.assertEqual(page.count("<circle"), 4)

    def test_matching_worlds(self):
        self.assertFalse(compare(self.rows, self.rows, 10))
        page = "".join(report(self.rows, self.rows, 10, 42))
        self.assertEqual(page.count("<polyline"), 4)
        self.assertIn("0 · stone", page)

    def test_terminal_and_sustained_losses(self):
        self.assertTrue(compare(self.rows, self.rows[:-1], 10))
        for key in ("alive", "knowledge"):
            changed = [dict(row, **{key: "10"}) for row in self.rows]
            self.assertTrue(compare(self.rows, changed, 10))
        changed = self.rows[:-1] + [dict(self.rows[-1], alive="0")]
        self.assertTrue(compare(self.rows, changed, 10))


if __name__ == "__main__":
    unittest.main()
