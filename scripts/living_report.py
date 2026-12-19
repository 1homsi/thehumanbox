"""Write the two daily censuses as a standalone chart report and check regressions."""
import csv
import html
import statistics
import sys
from pathlib import Path


def read(path):
    with open(path, encoding="utf8") as f:
        rows = list(csv.DictReader(f))
    if not rows or any(int(row["day"]) != i for i, row in enumerate(rows)):
        raise ValueError(f"Incomplete census in {path}")
    return rows


def compare(base, candidate, days):
    failures = []
    if len(candidate) != days + 1 or int(candidate[-1]["alive"]) == 0:
        failures.append("World died out or census ended early")
    if len(base) == len(candidate) and days >= 10:
        for key, ratio in [("alive", .65), ("knowledge", .7)]:
            before, after = (statistics.mean(float(r[key]) for r in s[-5:]) for s in (base, candidate))
            if after < before * ratio:
                failures.append(f"{key} fell below {ratio:.0%} of baseline over the last five days")
    return failures


def indicators(rows):
    """Separate actual observations from changes in population size."""
    result = []
    for row in rows:
        enriched = row.copy()
        for key, denominator in [("seeking", "workers"), ("skilled", "alive"), ("unassigned", "adults"),
                                 ("empty_purses", "alive"), ("connected_towns", "towns"),
                                 ("hungry_dependents", "dependents"), ("thirsty_dependents", "dependents"),
                                 ("care_recipients", "alive")]:
            if key in row:
                total = float(row[denominator])
                enriched[key + "_percent"] = 100 * float(row[key]) / total if total else 0
        result.append(enriched)
    return result


def report(base, candidate, days, seed):
    base, candidate = indicators(base), indicators(candidate)
    yield """<!doctype html><meta charset=utf-8><title>World census</title>
<style>body{background:#231b14;color:#ffebbf;font:15px monospace;margin:4vw}
main{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:16px}
article{background:#34281c;padding:16px}svg{width:100%;margin-top:12px}
em{color:#77d9b0}b{color:#f8be60}p{line-height:1.6}</style>"""
    yield f"<h1>World census · seed {int(seed)}</h1><p><b>Base</b> / <em>Candidate</em> · days 0–{days} · final readings beside each measure</p>"
    yield "<p>Knowledge counts distinct discoveries held by survivors. Lost counts discoveries with no remaining holder. Connected towns have an intact intertown road. Deliveries count active routes only. Skilled means at least 65% proficiency in one skill.</p>"
    for name, rows in [("Base", base), ("Candidate", candidate)]:
        changes = [f'{r["day"]} · {html.escape(r["era"])}' for i, r in enumerate(rows)
                   if not i or r["era"] != rows[i-1]["era"]]
        yield f'<p>{name} world era by day &nbsp; {" → ".join(changes)}</p>'
    yield "<p>Career changes compare employed adults at consecutive daily samples. Unassigned excludes wanderers. Care and build gaps count lineages with sick people or projects but no matching adult specialist. Empty purses include children. Food units are carried stock. Woodland counts wooded biome tiles. Emissions are raw industrial output before tree absorption. Unrest counts affected lineages. Piety is the average among survivors.</p>"
    yield "<p>Seeking counts available adults looking for a job. Sales count coins spent in the last completed trading day. Active markets had a sale. Recoveries count previously struggling lineages that returned to normal that day.</p>"
    yield "<main>"
    for key in candidate[0]:
        if key in ("day", "era"):
            continue
        peak = max(1, max(float(r[key]) for r in base + candidate))
        yield f'<article>{html.escape(key.replace("_"," "))} · <b>{float(base[-1][key]):g}</b> / <em>{float(candidate[-1][key]):g}</em><svg viewBox="0 0 320 100">'
        for color, rows in [("#f8be60", base), ("#77d9b0", candidate)]:
            if len(rows) == 1:
                y = 97 - 94 * float(rows[0][key]) / peak
                radius = 3 if rows is base else 1.5
                yield f'<circle cx="3" cy="{y:.2f}" r="{radius}" fill="{color}"/>'
                continue
            points = " ".join(f'{i*320/max(days, 1):.2f},{97-94*float(r[key])/peak:.2f}' for i, r in enumerate(rows))
            yield f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2"/>'
        yield '</svg></article>'
    yield '</main>'


if __name__ == "__main__":
    seed, days = map(int, sys.argv[1:])
    base, candidate = read("base.csv"), read("candidate.csv")
    Path("report.html").write_text("\n".join(report(base, candidate, days, seed)), encoding="utf8")
    errors = compare(base, candidate, days)
    print(f'Seed {seed} finished at day {candidate[-1]["day"]} with {candidate[-1]["alive"]} people.')
    if errors:
        sys.exit("\n".join(errors))
