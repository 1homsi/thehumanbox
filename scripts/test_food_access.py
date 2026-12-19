import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class FoodAccessReport(unittest.TestCase):
    def report(self, base, candidate):
        with tempfile.TemporaryDirectory() as directory:
            for name, days in (("base", base), ("candidate", candidate)):
                root = Path(directory)
                (root / f"{name}.csv").write_text(
                    "day,hunger_deaths\n" + "".join(f"{day},{day}\n" for day in days)
                )
                (root / f"{name}-markets.jsonl").write_text("".join(
                    json.dumps({"day": day, "food_access": {"oak": [0, 1, 0, 0]}}) + "\n"
                    for day in days
                ))
            return subprocess.run(
                [sys.executable, Path(__file__).resolve().with_name("food_access.py")],
                cwd=directory, text=True, capture_output=True, check=True,
            ).stdout

    def test_shorter_world_reports_actual_days_and_missing_periods(self):
        report = self.report(range(8), range(12))
        self.assertIn("| 6–7 (partial) | base | 2 | 0 | 2 |", report)
        self.assertIn("| 6–10 | candidate | 5 | 0 | 5 |", report)
        self.assertIn("| 11–15 | base | missing |", report)
        self.assertIn("| 11 (partial) | candidate | 1 |", report)

    def test_missing_day_is_not_reported_as_continuous(self):
        with self.assertRaises(subprocess.CalledProcessError):
            self.report(range(6), [0, 1, 3, 4, 5])
