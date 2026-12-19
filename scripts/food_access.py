"""Summarize low-energy residents by proximity to stocked stores."""
import csv
import json


def summarize(label):
    with open(f"{label}.csv") as census, open(f"{label}-markets.jsonl") as trace:
        previous = 0
        periods = {}
        for expected, (row, line) in enumerate(zip(csv.DictReader(census), trace, strict=True)):
            day = int(row["day"])
            data = json.loads(line)
            if data["day"] != day or day != expected:
                raise ValueError(f"Misaligned {label} census on day {day}")
            deaths = int(row["hunger_deaths"])
            if day:
                start = (day - 1) // 5 * 5 + 1
                _, block = periods.setdefault(start, (day, [0] * 5))
                periods[start] = (day, block)
                block[0] += deaths - previous
                for counts in data["food_access"].values():
                    for i, n in enumerate(counts, 1):
                        block[i] += n
            previous = deaths
    return periods


if __name__ == "__main__":
    print("\n### Food access during shortages\n")
    print("Daily observations below 25% energy. Nearby means within 12 tiles of a stocked "
          "store owned by the same community. Distance does not establish access or cause of death.\n")
    print("| Days | World | Hunger deaths | Carrying food | Nearby | Distant | No stocked store |")
    print("|---|---|---:|---:|---:|---:|---:|")
    worlds = {name: summarize(name) for name in ("base", "candidate")}
    for start in sorted(worlds["base"].keys() | worlds["candidate"].keys()):
        for name, periods in worlds.items():
            end, values = periods.get(start, (start + 4, ["missing"] * 5))
            days = f"{start}–{end}" if end != start else str(start)
            if end < start + 4:
                days += " (partial)"
            print(f"| {days} | {name} | " + " | ".join(map(str, values)) + " |")
