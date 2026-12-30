"""Run the actual local server and exercise the embedded workflow without a browser."""
import json
import subprocess
import socket
import time
import sys
from pathlib import Path
from urllib.parse import urlsplit
from urllib.request import build_opener, ProxyHandler, Request
from urllib.error import HTTPError

opener = build_opener(ProxyHandler({}))
exe = Path(sys.argv[1]).resolve()
app = subprocess.Popen([exe, "--serve"], stdout=subprocess.PIPE, text=True)
try:
    session = urlsplit(app.stdout.readline().strip())
    assert session.hostname == "127.0.0.1" and session.fragment
    origin = "http://" + session.netloc
    # A browser can connect before it sends headers.
    with socket.create_connection((session.hostname, session.port), timeout=5) as sock:
        time.sleep(0.15)
        sock.sendall(f"GET / HTTP/1.1\r\nHost: {session.netloc}\r\nConnection: close\r\n\r\n".encode())
        with sock.makefile("rb") as response:
            assert b"Try sample tickets" in response.read()
    assert b"Try sample tickets" in opener.open(origin, timeout=10).read()

    def post(path, data=None, source=origin, expected=200):
        req = Request(origin + "/" + path, json.dumps(data or {}).encode(), {
            "Content-Type": "application/json", "Origin": source,
            "X-Slipweft": session.fragment})
        try:
            with opener.open(req, timeout=10) as response:
                assert response.status == expected
                return response.read()
        except HTTPError as err:
            assert err.code == expected, err.code
            return err.read()

    post("quit", source="https://example.invalid", expected=403)
    post("process", {"mode": "triage", "files": []}, expected=422)
    post("process", {"mode": "audit", "files": [{"ext":"txt", "text":"id: X"}]}, expected=422)
    sample = json.loads(post("process", {"mode": "triage", "sample": True}))
    rows = sample["rows"]
    assert len(rows) == 8 and sample["mixed"][4] and rows[3]["queue"] == "review"
    queues = [r["queue"] for r in rows]
    queues[4] = "billing"
    for fmt in ["csv", "json", "md"]:
        out = post("export", {"id": sample["id"], "queues": queues, "format": fmt})
        assert b"redacted" in out and b"@" not in out and b"Refund" not in out
        if fmt == "json":
            assert json.loads(out)[4]["queue"] == "billing"
    post("export", {"id": sample["id"], "queues": ["invented"]*8, "format":"json"}, expected=422)
    for rule in [{"name":"review","phrases":"exchange"}, {"name":"../x","phrases":"abc"},
                 {"name":"returns","phrases":"الفَاتُورَة"}, {"name":"ops","phrases":"x|"}]:
        post("process", {"mode":"triage", "sample": True, "custom":[rule]}, expected=422)
    post("clear")
    post("export", {"id": sample["id"]}, expected=422)
    post("quit")
    assert app.wait(timeout=5) == 0
    print("Desktop smoke test passed")
finally:
    if app.poll() is None:
        app.kill()
        app.wait()

