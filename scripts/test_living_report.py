import unittest
from living_report import compare, report, indicators


class CensusTests(unittest.TestCase):
    def setUp(self):
        self.rows = [dict(day=str(i), alive="100", knowledge="50", era="stone") for i in range(11)]

    def test_rates_use_the_right_population_without_mutating_inputs(self):
        row = dict(alive="100", adults="40", unassigned="4", skilled="20", towns="0", connected_towns="0")
        rates = indicators([row])[0]
        self.assertEqual(rates["skilled_percent"], 20)
        self.assertEqual(rates["unassigned_percent"], 10)
        self.assertEqual(rates["connected_towns_percent"], 0)
        self.assertNotIn("skilled_percent", row)

    def test_household_rates_distinguish_recipients_from_dependents(self):
        row = dict(alive="100", dependents="25", hungry_dependents="2",
                   thirsty_dependents="1", care_recipients="5")
        rates = indicators([row])[0]
        self.assertEqual(rates["hungry_dependents_percent"], 8)
        self.assertEqual(rates["thirsty_dependents_percent"], 4)
        self.assertEqual(rates["care_recipients_percent"], 5)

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
