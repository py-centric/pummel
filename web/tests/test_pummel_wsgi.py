# SPDX-License-Identifier: Apache-2.0
"""In-process WSGI unit tests for Pummel Studio Python 3.14 backend."""

from __future__ import annotations

import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

WEB_DIR = Path(__file__).resolve().parents[1]
if str(WEB_DIR) not in sys.path:
    sys.path.insert(0, str(WEB_DIR))

import pummel_wsgi  # noqa: E402


def _call_wsgi(app, method: str, path: str, query: str = "", body: bytes = b"") -> tuple[str, dict[str, str], bytes]:
    captured: dict[str, object] = {}

    def start_response(status: str, headers: list[tuple[str, str]]) -> None:
        captured["status"] = status
        captured["headers"] = {k.lower(): v for k, v in headers}

    environ = {
        "REQUEST_METHOD": method,
        "PATH_INFO": path,
        "QUERY_STRING": query,
        "CONTENT_LENGTH": str(len(body)),
        "wsgi.input": io.BytesIO(body),
    }
    chunks = list(app(environ, start_response))
    return str(captured["status"]), dict(captured["headers"]), b"".join(chunks)


class TestPummelWsgi(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        dist = Path(self.tmp.name)
        (dist / "assets").mkdir()
        (dist / "index.html").write_text("<html><body>Pummel SPA</body></html>", encoding="utf-8")
        (dist / "assets" / "app.js").write_text("console.log('ok');", encoding="utf-8")
        self.app = pummel_wsgi.create_app(dist_dir=dist)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_health_and_security_headers(self) -> None:
        status, headers, raw = _call_wsgi(self.app, "GET", "/api/health")
        self.assertEqual(status, "200 OK")
        self.assertEqual(json.loads(raw), {"ok": True, "service": "pummel-control-plane"})
        self.assertIn("content-security-policy", headers)
        self.assertEqual(headers["x-content-type-options"], "nosniff")
        self.assertEqual(headers["x-frame-options"], "DENY")
        self.assertEqual(headers["referrer-policy"], "strict-origin-when-cross-origin")
        self.assertIn("max-age=", headers["strict-transport-security"])

    def test_pipelines_rejects_invalid_repo(self) -> None:
        status, _, raw = _call_wsgi(self.app, "GET", "/api/pipelines/status", "provider=github&repo=../etc/passwd")
        self.assertEqual(status, "400 Bad Request")
        self.assertIn("Invalid repository format", json.loads(raw)["error"])

    def test_pipelines_ssrf_gitlab_origin_falls_back(self) -> None:
        self.assertEqual(pummel_wsgi.sanitize_gitlab_origin("http://169.254.169.254"), "https://gitlab.com")
        self.assertEqual(pummel_wsgi.sanitize_gitlab_origin("https://127.0.0.1:8080"), "https://gitlab.com")
        self.assertEqual(pummel_wsgi.sanitize_gitlab_origin("https://localhost"), "https://gitlab.com")

    def test_pipelines_github_mapping(self) -> None:
        def fake_fetch(url: str, **kwargs):
            if url.endswith("/repos/grafana/k6"):
                return 200, {"default_branch": "master"}, "{}"
            return 200, {"workflow_runs": [{"id": 1, "run_number": 42, "name": "CI", "status": "completed", "conclusion": "success", "head_branch": "master", "head_sha": "abcdef1234", "created_at": "2026-12-01T10:00:00Z", "updated_at": "2026-12-01T10:01:30Z"}]}, "{}"

        with mock.patch.object(pummel_wsgi, "_http_fetch_json", side_effect=fake_fetch):
            status, _, raw = _call_wsgi(self.app, "GET", "/api/pipelines/status", "provider=github&repo=grafana/k6")
        self.assertEqual(status, "200 OK")
        data = json.loads(raw)
        self.assertEqual(data["health"], "passing")
        self.assertEqual(data["recentRuns"][0]["durationSec"], 90)

    def test_facilities_match_offline_and_validation(self) -> None:
        status, _, _ = _call_wsgi(self.app, "POST", "/api/facilities/match", body=b"{}")
        self.assertEqual(status, "400 Bad Request")
        payload = json.dumps({
            "foundItems": [{"id": "f1", "title": "Bottle", "category": "Other", "locationFound": "Gym", "description": "Navy", "status": "open"}],
            "missingReports": [{"id": "m1", "itemName": "Bottle", "category": "Other", "lastSeenLocation": "Gym", "description": "Navy", "status": "searching"}],
        }).encode("utf-8")
        with mock.patch.dict("os.environ", {"OLLAMA_BASE_URL": ""}, clear=False):
            status, _, raw = _call_wsgi(self.app, "POST", "/api/facilities/match", body=payload)
        self.assertEqual(status, "200 OK")
        data = json.loads(raw)
        self.assertTrue(data["offline"])
        self.assertEqual(data["model"], "offline")

    def test_spa_static_and_traversal_blocked(self) -> None:
        status, headers, raw = _call_wsgi(self.app, "GET", "/dashboard")
        self.assertEqual(status, "200 OK")
        self.assertIn(b"Pummel SPA", raw)
        self.assertIn("text/html", headers["content-type"])

        status, _, raw = _call_wsgi(self.app, "GET", "/assets/app.js")
        self.assertEqual(status, "200 OK")
        self.assertIn(b"console.log", raw)

        status, _, raw_trav = _call_wsgi(self.app, "GET", "/../../etc/passwd")
        self.assertEqual(status, "200 OK")  # SPA fallback, never leaks file
        self.assertIn(b"Pummel SPA", raw_trav)


if __name__ == "__main__":
    unittest.main()
