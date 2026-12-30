"""Evaluate the compiled CLI in fresh temporary workspaces. Python 3.10+."""
import csv
import json
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

exe = Path(sys.argv[1]).resolve(strict=True)
fixtures = Path(__file__).resolve().parent / "examples"
with (fixtures / "expected.csv").open(newline="", encoding="utf-8") as f:
    truth = list(csv.DictReader(f))
print(platform.platform(), platform.processor(), sys.version.split()[0])
times = []
for i in range(12):
    with tempfile.TemporaryDirectory() as tmp:
        start = time.perf_counter_ns()
        subprocess.run([exe, fixtures / "triage.flow", fixtures / "inbox",
                        "--provider", "bayes"], cwd=tmp, check=True, capture_output=True)
        elapsed = (time.perf_counter_ns() - start) / 1e6
        run, = (Path(tmp) / "runs").iterdir()
        rows = json.loads((run / "records.json").read_text())
        with (run / "records.csv").open(newline="", encoding="utf-8") as f:
            if list(csv.DictReader(f)) != rows:
                raise ValueError("JSON and CSV differ")
        if len(rows) != len(truth) or any(r.keys() != t.keys() for r, t in zip(rows, truth)):
            raise ValueError("unexpected schema or count")
        if i and rows != first:
            raise ValueError("non-deterministic result")
        first = rows
        if i:
            times.append(elapsed)
for key in truth[0]:
    print(key, sum(r[key] == t[key] for r, t in zip(rows, truth)), "/", len(rows))
for r, t in zip(rows, truth):
    if r["queue"] != t["queue"]:
        print(t["id"], "expected", t["queue"], "got", r["queue"])
print("ms", times)
print(f"median {statistics.median(times):.3f} ms, sample variance {statistics.variance(times):.3f} ms^2")
if any(r[k] != t[k] for r, t in zip(rows, truth) for k in ("id", "priority", "email")):
    raise ValueError("extraction regression")
if sum(r["queue"] == t["queue"] for r, t in zip(rows, truth)) < 7:
    raise ValueError("classification regression")

