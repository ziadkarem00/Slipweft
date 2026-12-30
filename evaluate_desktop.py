"""Score the desktop executable, including its real loopback and export paths."""
import csv
import io
import json
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlsplit
from urllib.request import Request, ProxyHandler, build_opener

folder = Path(__file__).resolve().parent / "examples" / "routing"


def read(name):
    with (folder / name).open(encoding="utf8", newline="") as f:
        return list(csv.DictReader(f))


train, held = read("train.csv"), read("pilot.csv" if "--pilot" in sys.argv else "heldout.csv")
challenge = "--challenge" in sys.argv
if challenge:
    held = read("challenge.csv")
    previous = read("heldout.csv")
    assert len({r["family"] for r in held}) == len(held)
    assert not {r["family"] for r in previous} & {r["family"] for r in held}
    assert not {r["subject"].casefold() for r in previous} & {r["subject"].casefold() for r in held}
pilot = read("pilot.csv")
if "--pilot" not in sys.argv:
    assert not {r["family"] for r in pilot} & {r["family"] for r in held}
    assert not {r["subject"].casefold() for r in pilot} & {r["subject"].casefold() for r in held}
assert not {r["family"] for r in train} & {r["family"] for r in held}
assert len({r["subject"].casefold() for r in held}) == len(held)
assert not {term.casefold() for r in train for term in r["phrases"].split("|")} & {
    r["subject"].casefold() for r in held}
buf = io.StringIO()
writer = csv.writer(buf)
writer.writerow(["id", "priority", "email", "subject"])
for i, row in enumerate(held):
    writer.writerow([i, row["priority"], "hidden@example.invalid", row["subject"]])
app = subprocess.Popen([sys.argv[1], "--serve"], stdout=subprocess.PIPE, text=True)
try:
    url = urlsplit(app.stdout.readline().strip())
    assert url.hostname == "127.0.0.1"
    origin = "http://" + url.netloc
    opener = build_opener(ProxyHandler({}))

    def post(route, **payload):
        req = Request(origin + "/" + route, json.dumps(payload).encode(), {
            "Origin": origin, "Content-Type": "application/json", "X-Slipweft": url.fragment})
        with opener.open(req, timeout=10) as resp:
            return resp.read()

    data = json.loads(post("process", mode="triage", files=[{"ext": "csv", "text": buf.getvalue()}]))
    assert "subjects" not in data
    rows = data["rows"]
    queues = [r["queue"] for r in rows]
    assert len(rows) == len(held)
    assert json.loads(post("export", id=data["id"], format="json", queues=queues)) == rows
    for i, (actual, expected) in enumerate(zip(rows, held)):
        assert actual["priority"] == expected["priority"] and actual["id"] == str(i)
        assert actual["email"] == "[redacted]"
        expected["actual"] = actual["queue"]
    if challenge:
        edited = queues.copy()
        edited[0] = "review"
        for fmt in ("json", "csv", "md"):
            output = post("export", id=data["id"], queues=edited, format=fmt).decode("utf8")
            assert "hidden@example.invalid" not in output
            assert all(t["subject"] not in output for t in held)
            if fmt == "json":
                assert json.loads(output)[0]["queue"] == "review"
    post("quit")
    assert app.wait(timeout=5) == 0
finally:
    if app.poll() is None:
        app.kill()
        app.wait()


def ratio(n, d):
    return f"{n}/{d} ({100*n/d:.2f}%)" if d else "n/a"


def report(group, tickets):
    routed = [t for t in tickets if t["actual"] != "review"]
    ambiguous = [t for t in tickets if t["expected"] == "review"]
    correct = sum(t["actual"] == t["expected"] for t in routed)
    caught = sum(t["actual"] == "review" for t in ambiguous)
    print(f"| {group} | {ratio(correct, len(routed))} | {ratio(len(routed), len(tickets))} | {ratio(caught, len(ambiguous))} |")


print("| Group | Auto-route precision | Coverage | Review cases caught |")
print("| --- | --- | --- | --- |")
report("All", held)
for key in ["language", "priority"]:
    for label in sorted({t[key] for t in held}):
        report(label, [t for t in held if t[key] == label])
for t in held:
    if t["actual"] not in ["review", t["expected"]]:
        print("\nIncorrect automatic route:", t["language"], t["family"], "=>", t["actual"])
if not challenge:
    assert sum(q != "review" for q in queues) >= len(held) * 0.35
    assert sum(t["actual"] == t["expected"] == "review" for t in held) >= sum(t["expected"] == "review" for t in held) * 0.75
