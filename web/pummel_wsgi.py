# SPDX-License-Identifier: Apache-2.0
"""Pure-stdlib Python 3.14 WSGI control-plane backend for Pummel Studio Web.

Replaces web/server.ts with zero third-party pip dependencies for Afrihost
CloudLinux Setup Python App / Phusion Passenger 6.3.0 hosting.
"""

from __future__ import annotations

import json
import mimetypes
import os
import urllib.error
from pathlib import Path
from typing import Any, Callable, Iterable

from pummel_pipelines import (
    fetch_pipeline_status,
    http_fetch_json as _http_fetch_json,
    is_loopback_url,
    sanitize_gitlab_origin,
    sanitize_repository_slug,
    utc_now_iso,
)

__all__ = [
    "application",
    "create_app",
    "sanitize_gitlab_origin",
    "sanitize_repository_slug",
    "_http_fetch_json",
]

WEB_ROOT = Path(__file__).resolve().parent
MAX_JSON_BYTES = 15 * 1024 * 1024
OLLAMA_TIMEOUT_SEC = 30.0
DEFAULT_OLLAMA_MODEL = "gemma3:4b"

SECURITY_HEADERS: tuple[tuple[str, str], ...] = (
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    ("Permissions-Policy", "geolocation=(), microphone=(), camera=()"),
    ("Strict-Transport-Security", "max-age=31536000; includeSubDomains"),
    (
        "Content-Security-Policy",
        "; ".join(
            [
                "default-src 'self'",
                "script-src 'self'",
                "style-src 'self' 'unsafe-inline'",
                "img-src 'self' data: blob: https:",
                "font-src 'self' data:",
                "connect-src 'self' https:",
                "frame-ancestors 'none'",
                "base-uri 'self'",
                "form-action 'self'",
            ]
        ),
    ),
)

_HTTP_REASONS: dict[int, str] = {
    200: "OK",
    204: "No Content",
    400: "Bad Request",
    403: "Forbidden",
    404: "Not Found",
    405: "Method Not Allowed",
    413: "Payload Too Large",
    429: "Too Many Requests",
    500: "Internal Server Error",
    502: "Bad Gateway",
}


def _validate_match_candidates(
    raw: Any,
    found_ids: set[str],
    missing_ids: set[str],
    now_iso: str,
) -> list[dict[str, Any]]:
    if not isinstance(raw, list):
        return []
    seen: set[tuple[str, str]] = set()
    out: list[dict[str, Any]] = []
    for item in raw:
        if not isinstance(item, dict):
            continue
        fid = str(item.get("foundItemId") or "").strip()
        mid = str(item.get("missingReportId") or "").strip()
        if fid not in found_ids or mid not in missing_ids or (fid, mid) in seen:
            continue
        seen.add((fid, mid))
        try:
            conf = max(0, min(100, round(float(item.get("confidencePct", 50)))))
        except (TypeError, ValueError):
            conf = 50
        reason = str(item.get("reason") or "").strip() or "Matching item characteristics and location context."
        evidence = str(item.get("visualEvidence") or "").strip() or "Matched from item descriptions and metadata."
        out.append({
            "id": f"match-{fid}-{mid}",
            "foundItemId": fid,
            "missingReportId": mid,
            "confidencePct": conf,
            "reason": reason,
            "visualEvidence": evidence,
            "createdAtIso": now_iso,
        })
    out.sort(key=lambda row: row["confidencePct"], reverse=True)
    return out


def _run_ollama_match(
    found_items: list[dict[str, Any]],
    missing_reports: list[dict[str, Any]],
) -> dict[str, Any]:
    now_iso = utc_now_iso()
    base_url = os.environ.get("OLLAMA_BASE_URL", "").strip().rstrip("/")
    if not base_url:
        return {"matches": [], "model": "offline", "analyzedAtIso": now_iso, "offline": True}
    if not is_loopback_url(base_url) and os.environ.get("ALLOW_REMOTE_OLLAMA") != "true":
        return {"matches": [], "model": "offline", "analyzedAtIso": now_iso, "offline": True}
    model = os.environ.get("OLLAMA_MODEL", DEFAULT_OLLAMA_MODEL).strip() or DEFAULT_OLLAMA_MODEL
    found_lines = "\n".join(
        f'- [FOUND id="{f.get("id")}"] Title: "{f.get("title")}" | Category: {f.get("category")} '
        f'| Location: {f.get("locationFound")} | Description: {f.get("description")}'
        for f in found_items
    )
    missing_lines = "\n".join(
        f'- [MISSING id="{m.get("id")}"] Item: "{m.get("itemName")}" | Category: {m.get("category")} '
        f'| Last Seen: {m.get("lastSeenLocation")} | Description: {m.get("description")}'
        for m in missing_reports
    )
    prompt = (
        "Analyze campus Facilities Found Items and Missing Reports. Return JSON array of match candidates "
        "with foundItemId, missingReportId, confidencePct (0-100), reason, visualEvidence.\n\n"
        f"OPEN FOUND ITEMS:\n{found_lines}\n\nACTIVE MISSING REPORTS:\n{missing_lines}"
    )
    payload = json.dumps({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "stream": False,
        "format": "json",
    }).encode("utf-8")
    try:
        status, parsed, _ = _http_fetch_json(
            f"{base_url}/api/chat",
            method="POST",
            headers={"Content-Type": "application/json"},
            body_bytes=payload,
            timeout=OLLAMA_TIMEOUT_SEC,
        )
        if status >= 400 or not isinstance(parsed, dict):
            return {"matches": [], "model": model, "analyzedAtIso": now_iso, "offline": True}
        content = str((parsed.get("message") or {}).get("content") or "").strip()
        try:
            raw_candidates = json.loads(content)
        except ValueError:
            raw_candidates = []
        matches = _validate_match_candidates(
            raw_candidates,
            {str(f.get("id")) for f in found_items if f.get("id")},
            {str(m.get("id")) for m in missing_reports if m.get("id")},
            now_iso,
        )
        return {"matches": matches, "model": model, "analyzedAtIso": now_iso, "offline": False}
    except (urllib.error.URLError, OSError, TimeoutError):
        return {"matches": [], "model": model, "analyzedAtIso": now_iso, "offline": True}


def _send(start_response: Callable[..., Any], status: int, content_type: str, body: bytes) -> list[bytes]:
    headers = [("Content-Type", content_type), ("Content-Length", str(len(body))), *SECURITY_HEADERS]
    start_response(f"{status} {_HTTP_REASONS.get(status, 'OK')}", headers)
    return [body]


def _send_json(start_response: Callable[..., Any], status: int, payload: dict[str, Any]) -> list[bytes]:
    return _send(start_response, status, "application/json; charset=utf-8", json.dumps(payload).encode("utf-8"))


def _handle_facilities_match(environ: dict[str, Any], start_response: Callable[..., Any]) -> list[bytes]:
    try:
        length = int(environ.get("CONTENT_LENGTH") or 0)
    except ValueError:
        length = 0
    if length < 0 or length > MAX_JSON_BYTES:
        return _send_json(start_response, 413, {"error": "Request body exceeds 15 MiB limit."})
    raw_body = environ["wsgi.input"].read(length) if length > 0 else b"{}"
    try:
        body = json.loads(raw_body.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return _send_json(start_response, 400, {"error": "Invalid JSON body."})
    if not isinstance(body, dict):
        return _send_json(start_response, 400, {"error": "JSON object required."})
    found_items = [item for item in (body.get("foundItems") or []) if isinstance(item, dict) and item.get("status") != "claimed"]
    missing_reports = [rep for rep in (body.get("missingReports") or []) if isinstance(rep, dict) and rep.get("status") != "resolved"]
    if not found_items or not missing_reports:
        return _send_json(
            start_response,
            400,
            {"error": "At least one open Found Item and one active Missing Item Report are required for match analysis."},
        )
    return _send_json(start_response, 200, _run_ollama_match(found_items, missing_reports))


def _resolve_dist_dir() -> Path:
    env_dist = os.environ.get("PUMMEL_DIST_DIR", "").strip()
    if env_dist:
        return Path(env_dist).resolve()
    return (WEB_ROOT / "dist").resolve()


def _serve_static(dist_dir: Path, path: str, start_response: Callable[..., Any]) -> list[bytes]:
    if not dist_dir.is_dir():
        return _send_json(start_response, 404, {"error": "Frontend bundle not built."})
    rel = path.lstrip("/")
    if rel and ".." not in rel.split("/"):
        candidate = (dist_dir / rel).resolve()
        if candidate.is_file() and candidate.is_relative_to(dist_dir):
            ctype = mimetypes.guess_type(candidate.name)[0] or "application/octet-stream"
            return _send(start_response, 200, ctype, candidate.read_bytes())
    index_file = dist_dir / "index.html"
    if index_file.is_file():
        return _send(start_response, 200, "text/html; charset=utf-8", index_file.read_bytes())
    return _send_json(start_response, 404, {"error": "Not found."})


def create_app(dist_dir: Path | None = None) -> Callable[[dict[str, Any], Callable[..., Any]], Iterable[bytes]]:
    resolved_dist = (dist_dir or _resolve_dist_dir()).resolve()

    def wsgi_app(environ: dict[str, Any], start_response: Callable[..., Any]) -> Iterable[bytes]:
        method = str(environ.get("REQUEST_METHOD") or "GET").upper()
        path = str(environ.get("PATH_INFO") or "/")
        if path == "/api/health":
            return (
                _send_json(start_response, 200, {"ok": True, "service": "pummel-control-plane"})
                if method in {"GET", "HEAD"}
                else _send_json(start_response, 405, {"error": "Method not allowed."})
            )
        if path == "/api/v1/health":
            return (
                _send_json(start_response, 200, {"ok": True, "status": "ok", "service": "pummel-control-plane", "mode": "afrihost-wsgi"})
                if method in {"GET", "HEAD"}
                else _send_json(start_response, 405, {"error": "Method not allowed."})
            )
        if path == "/api/projects":
            return (
                _send_json(start_response, 200, {"projects": [], "active": None, "mode": "afrihost-wsgi"})
                if method in {"GET", "HEAD"}
                else _send_json(start_response, 405, {"error": "Method not allowed."})
            )
        if path == "/api/pipelines/status":
            if method != "GET":
                return _send_json(start_response, 405, {"error": "Method not allowed."})
            code, payload = fetch_pipeline_status(str(environ.get("QUERY_STRING") or ""), fetcher=_http_fetch_json)
            return _send_json(start_response, code, payload)
        if path == "/api/facilities/match":
            return (
                _handle_facilities_match(environ, start_response)
                if method == "POST"
                else _send_json(start_response, 405, {"error": "Method not allowed."})
            )
        if path.startswith("/api/"):
            return _send_json(start_response, 404, {"error": "NOT_FOUND"})
        if method not in {"GET", "HEAD"}:
            return _send_json(start_response, 405, {"error": "Method not allowed."})
        return _serve_static(resolved_dist, path, start_response)

    return wsgi_app


application = create_app()


if __name__ == "__main__":
    from wsgiref.simple_server import make_server

    port = int(os.environ.get("PORT", "3000"))
    print(f"Pummel Control Plane WSGI listening on http://127.0.0.1:{port}")
    with make_server("127.0.0.1", port, application) as httpd:
        httpd.serve_forever()
