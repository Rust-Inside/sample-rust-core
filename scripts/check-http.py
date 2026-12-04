"""Check the published API contract against the real server and SQLite."""
import json
import os
from pathlib import Path
import secrets
import sqlite3
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request

with tempfile.TemporaryDirectory() as directory:
    database = Path(directory) / "reports.sqlite"
    token = secrets.token_urlsafe(32)
    env = dict(os.environ, SAMPLE_API_TOKEN=token, REPORT_DATABASE=str(database), RUST_INSIDE_BIND="127.0.0.1:0")
    server = subprocess.Popen([sys.argv[1]], env=env, stdout=subprocess.PIPE, text=True)
    try:
        address = server.stdout.readline().strip()
        assert address.startswith("Listening on "), address
        origin = "http://" + address.split()[-1]

        def request(method, path, body=None, credential=token):
            headers = {"Content-Type": "application/json", "Authorization": "Bearer " + credential}
            data = None if body is None else json.dumps(body).encode()
            req = urllib.request.Request(origin + path, data=data, headers=headers, method=method)
            try:
                with urllib.request.urlopen(req, timeout=5) as response:
                    return response.status, json.load(response)
            except urllib.error.HTTPError as error:
                return error.code, None

        for body in (None, {}):
            assert request("POST", "/rpc/getMe", body) == (200, {"id": "u42", "handle": "martin", "display_name": "Martin"})
        assert request("GET", "/v1/me") == (200, {"id": "u42", "handle": "martin", "displayName": "Martin"})
        assert request("POST", "/rpc/getMe", {"principal": "other"})[0] == 400
        report = {"target_id": "post-42", "reason": "SPAM"}
        assert request("POST", "/rpc/report", report, "invalid")[0] == 401
        assert request("POST", "/rpc/report", {**report, "reporter_id": "other"})[0] == 400
        assert request("GET", "/v1/report-feed", credential="invalid")[0] == 401
        assert request("GET", "/v1/report-feed") == (200, {
            "viewer_id": 42,
            "posts": [{"id": "post-42", "author_id": 7}, {"id": "post-own", "author_id": 42}],
        })
        assert request("POST", "/rpc/report", {**report, "target_id": "post-own"})[0] == 403
        assert request("POST", "/rpc/report", {**report, "target_id": "missing"})[0] == 404
        assert request("POST", "/rpc/report", {**report, "target_id": "post-own", "author_id": 7})[0] == 400
        status, receipt = request("POST", "/rpc/report", report)
        assert status == 200 and receipt["reporter_id"] == "martin"
        with sqlite3.connect(database) as db:
            assert db.execute("SELECT report_id, reporter_id, target_id, reason FROM reports").fetchall() == [
                (receipt["report_id"], "martin", "post-42", "SPAM")
            ]
        # The client still holds the previous feed snapshot.
        with sqlite3.connect(database) as db:
            db.execute("UPDATE posts SET author_id = 42 WHERE id = 'post-42'")
        assert request("POST", "/rpc/report", report)[0] == 403
        with sqlite3.connect(database) as db:
            assert db.execute("SELECT count(*) FROM reports").fetchone() == (1,)
        print("Verified profile, report, authentication and persistence")
    finally:
        server.terminate()
        server.wait(timeout=10)
