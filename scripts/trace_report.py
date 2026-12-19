import collections
import csv
import json

print("### At the moment of starvation\n")
for label in ("base", "candidate"):
    with open(label + ".csv") as census, open(label + "-starvation.jsonl") as trace:
        expected = int(list(csv.DictReader(census))[-1]["hunger_deaths"])
        rows = [json.loads(line) for line in trace]
        assert len(rows) == expected, (label, len(rows), expected)
    print(f"**{label}: {expected} deaths**\n")
    print("Age stages:", dict(collections.Counter(r["age"] for r in rows)), "\n")
    for key, test in [
        ("Carrying provisions", lambda r: r["food"] or r["winter"]),
        ("No stocked store", lambda r: r["store"] is None),
        ("Stocked store within six tiles", lambda r: r["store"] is not None and r["store"] <= 6),
        ("Stocked store over twelve tiles away", lambda r: r["store"] is not None and r["store"] > 12),
        ("Potential helper within reach", lambda r: r["helper"] is not None and r["helper"] <= 2.5),
        ("In water", lambda r: r["wet"]),
        ("On a journey", lambda r: r["journey"]),
        ("Accelerated step", lambda r: r["step"] > 1),
    ]:
        print(f"- {key}: {sum(bool(test(r)) for r in rows)}")
    print()
