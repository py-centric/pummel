# SPDX-License-Identifier: Apache-2.0
"""CI pipeline status fetchers and mappers with SSRF/redirect protection."""

from __future__ import annotations

import ipaddress
import json
import os
import re
import socket
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from typing import Any

OUTBOUND_TIMEOUT_SEC = 8.0
DEFAULT_GITLAB_ORIGIN = "https://gitlab.com"
REPO_SLUG_RE = re.compile(r"^[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)+$")
STRIP_HOST_RE = re.compile(r"^https?://(?:github\.com|gitlab\.com)/", re.IGNORECASE)


class _NoRedirectHandler(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req: Any, fp: Any, code: int, msg: str, headers: Any, newurl: str) -> None:
        return None


_NO_REDIRECT_OPENER = urllib.request.build_opener(_NoRedirectHandler())


def utc_now_iso() -> str:
    return datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")


def sanitize_repository_slug(raw: str) -> str | None:
    cleaned = STRIP_HOST_RE.sub("", raw.strip())
    cleaned = re.sub(r"\.git$", "", cleaned, flags=re.IGNORECASE).strip("/")
    if not cleaned or ".." in cleaned or not REPO_SLUG_RE.match(cleaned):
        return None
    return cleaned


def _is_forbidden_ip(ip_obj: ipaddress.IPv4Address | ipaddress.IPv6Address) -> bool:
    return (
        ip_obj.is_private
        or ip_obj.is_loopback
        or ip_obj.is_link_local
        or ip_obj.is_multicast
        or ip_obj.is_reserved
        or ip_obj.is_unspecified
    )


def _is_public_hostname(hostname: str) -> bool:
    lower = hostname.strip().lower().rstrip(".")
    if not lower or lower in {"localhost", "metadata.google.internal"}:
        return False
    try:
        ip_obj = ipaddress.ip_address(lower)
    except ValueError:
        try:
            infos = socket.getaddrinfo(lower, None, type=socket.SOCK_STREAM)
        except OSError:
            return False
        if not infos:
            return False
        for info in infos:
            try:
                resolved = ipaddress.ip_address(info[4][0])
            except ValueError:
                return False
            if _is_forbidden_ip(resolved):
                return False
        return True
    return not _is_forbidden_ip(ip_obj)


def sanitize_gitlab_origin(raw: str | None) -> str:
    if not raw or not raw.strip():
        return DEFAULT_GITLAB_ORIGIN
    candidate = raw.strip()
    if not candidate.startswith(("http://", "https://")):
        candidate = f"https://{candidate}"
    parsed = urllib.parse.urlparse(candidate)
    if parsed.scheme != "https" or not parsed.hostname:
        return DEFAULT_GITLAB_ORIGIN
    if not _is_public_hostname(parsed.hostname):
        return DEFAULT_GITLAB_ORIGIN
    port = f":{parsed.port}" if parsed.port and parsed.port != 443 else ""
    return f"https://{parsed.hostname}{port}"


def is_loopback_url(url: str) -> bool:
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme not in {"http", "https"} or not parsed.hostname:
        return False
    host = parsed.hostname.strip().lower()
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


def http_fetch_json(
    url: str,
    *,
    method: str = "GET",
    headers: dict[str, str] | None = None,
    body_bytes: bytes | None = None,
    timeout: float = OUTBOUND_TIMEOUT_SEC,
) -> tuple[int, Any, str]:
    req = urllib.request.Request(url, data=body_bytes, headers=headers or {}, method=method)
    try:
        with _NO_REDIRECT_OPENER.open(req, timeout=timeout) as resp:
            raw = resp.read(2 * 1024 * 1024).decode("utf-8", errors="replace")
            try:
                return int(resp.status), json.loads(raw), raw
            except ValueError:
                return int(resp.status), None, raw
    except urllib.error.HTTPError as exc:
        raw = exc.read(64 * 1024).decode("utf-8", errors="replace")
        try:
            parsed = json.loads(raw)
        except ValueError:
            parsed = None
        return int(exc.code), parsed, raw


def _parse_iso_ms(value: Any) -> float | None:
    if not isinstance(value, str) or not value:
        return None
    try:
        return datetime.fromisoformat(value.replace("Z", "+00:00")).timestamp() * 1000.0
    except ValueError:
        return None


def _normalize_github_conclusion(status: str | None, conclusion: str | None) -> str:
    st = (status or "").lower()
    conc = (conclusion or "").lower()
    if st in {"in_progress", "queued", "waiting", "pending"}:
        return "running"
    if conc in {"success", "neutral"}:
        return "passing"
    if conc in {"failure", "timed_out", "action_required"}:
        return "failing"
    if conc in {"cancelled", "skipped"}:
        return "cancelled"
    return "unknown"


def _normalize_gitlab_status(status: str | None) -> str:
    st = (status or "").lower()
    if st == "success":
        return "passing"
    if st == "failed":
        return "failing"
    if st in {"running", "pending", "created", "preparing"}:
        return "running"
    if st in {"canceled", "cancelled", "skipped"}:
        return "cancelled"
    return "unknown"


def map_github_runs(
    repository: str,
    branch_filter: str,
    config_path: str,
    default_branch: str,
    raw_runs: list[Any],
    now_iso: str,
) -> dict[str, Any]:
    recent: list[dict[str, Any]] = []
    for item in raw_runs[:8]:
        if not isinstance(item, dict):
            continue
        head_commit = item.get("head_commit") if isinstance(item.get("head_commit"), dict) else None
        created_ms = _parse_iso_ms(item.get("created_at"))
        updated_ms = _parse_iso_ms(item.get("updated_at"))
        duration = round((updated_ms - created_ms) / 1000.0) if (created_ms and updated_ms and updated_ms >= created_ms) else None
        msg = (
            head_commit.get("message", "").split("\n")[0]
            if head_commit and isinstance(head_commit.get("message"), str)
            else (item.get("display_title") if isinstance(item.get("display_title"), str) else "Workflow execution")
        )
        run_num = item.get("run_number")
        recent.append({
            "id": str(item.get("id", len(recent))),
            "runNumber": run_num if isinstance(run_num, int) else str(item.get("id", "-")),
            "name": item.get("name") or item.get("display_title") or "CI Workflow",
            "branch": item.get("head_branch") or branch_filter or default_branch,
            "commitSha": str(item.get("head_sha") or "")[:7] or "unknown",
            "commitMessage": msg,
            "status": str(item.get("status") or "unknown"),
            "conclusion": _normalize_github_conclusion(item.get("status"), item.get("conclusion")),
            "durationSec": duration,
            "updatedAtIso": str(item.get("updated_at") or now_iso),
            "htmlUrl": str(item.get("html_url") or f"https://github.com/{repository}/actions"),
        })
    latest = recent[0] if recent else None
    return {
        "provider": "github",
        "repository": repository,
        "branchFilter": branch_filter,
        "configPath": config_path,
        "health": latest["conclusion"] if latest else "unknown",
        "defaultBranch": default_branch,
        "checkedAtIso": now_iso,
        "latestRun": latest,
        "recentRuns": recent,
        "configDetected": bool(recent),
        "note": (
            f"Live GitHub Actions telemetry ({len(recent)} recent workflow runs)."
            if recent
            else "Connected to GitHub repository; no workflow runs found for the selected branch."
        ),
    }


def map_gitlab_pipelines(
    repository: str,
    branch_filter: str,
    config_path: str,
    gitlab_origin: str,
    default_branch: str,
    raw_pipelines: list[Any],
    now_iso: str,
) -> dict[str, Any]:
    recent: list[dict[str, Any]] = []
    for item in raw_pipelines[:8]:
        if not isinstance(item, dict):
            continue
        raw_dur = item.get("duration")
        if isinstance(raw_dur, (int, float)):
            duration = round(raw_dur)
        else:
            c_ms, u_ms = _parse_iso_ms(item.get("created_at")), _parse_iso_ms(item.get("updated_at"))
            duration = round((u_ms - c_ms) / 1000.0) if (c_ms and u_ms and u_ms >= c_ms) else None
        status = str(item.get("status") or "unknown")
        iid = item.get("iid") if isinstance(item.get("iid"), int) else item.get("id", "-")
        recent.append({
            "id": str(item.get("id", len(recent))),
            "runNumber": iid,
            "name": f"Pipeline #{iid}",
            "branch": item.get("ref") or branch_filter or default_branch,
            "commitSha": str(item.get("sha") or "")[:7] or "unknown",
            "commitMessage": f"Triggered via {item['source']}" if isinstance(item.get("source"), str) else "GitLab CI pipeline",
            "status": status,
            "conclusion": _normalize_gitlab_status(status),
            "durationSec": duration,
            "updatedAtIso": str(item.get("updated_at") or now_iso),
            "htmlUrl": str(item.get("web_url") or f"{gitlab_origin}/{repository}/-/pipelines"),
        })
    latest = recent[0] if recent else None
    return {
        "provider": "gitlab",
        "repository": repository,
        "branchFilter": branch_filter,
        "configPath": config_path,
        "health": latest["conclusion"] if latest else "unknown",
        "defaultBranch": default_branch,
        "checkedAtIso": now_iso,
        "latestRun": latest,
        "recentRuns": recent,
        "configDetected": bool(recent),
        "note": (
            f"Live GitLab CI telemetry ({len(recent)} recent pipelines)."
            if recent
            else "Connected to GitLab project; no pipelines found for the selected ref."
        ),
    }


def fetch_pipeline_status(
    query_string: str,
    fetcher: Any = None,
) -> tuple[int, dict[str, Any]]:
    fetch_fn = fetcher or http_fetch_json
    params = urllib.parse.parse_qs(query_string, keep_blank_values=False)
    provider = "gitlab" if params.get("provider", [""])[0] == "gitlab" else "github"
    repo = sanitize_repository_slug(params.get("repo", [""])[0])
    if not repo:
        return 400, {"error": "Invalid repository format. Provide owner/repo (e.g., grafana/k6 or gitlab-org/gitlab-runner)."}
    branch_filter = params.get("branch", [""])[0].strip()
    config_path = params.get("configPath", ["pummel.yaml"])[0].strip() or "pummel.yaml"
    now_iso = utc_now_iso()
    try:
        if provider == "github":
            headers = {"Accept": "application/vnd.github+json", "User-Agent": "pummel-control-plane"}
            if token := os.environ.get("GITHUB_TOKEN", "").strip():
                headers["Authorization"] = f"Bearer {token}"
            branch_qs = f"&branch={urllib.parse.quote(branch_filter, safe='')}" if branch_filter else ""
            _, repo_data, _ = fetch_fn(f"https://api.github.com/repos/{repo}", headers=headers)
            runs_status, runs_data, _ = fetch_fn(f"https://api.github.com/repos/{repo}/actions/runs?per_page=8{branch_qs}", headers=headers)
            if runs_status >= 400:
                msg = (
                    f"GitHub API ({runs_status}): {runs_data['message']}"
                    if isinstance(runs_data, dict) and runs_data.get("message")
                    else f"GitHub API returned HTTP {runs_status} for {repo}."
                )
                return (404 if runs_status == 404 else 429 if runs_status == 403 else 502), {"error": msg}
            default_branch = repo_data.get("default_branch", "main") if isinstance(repo_data, dict) else "main"
            raw_runs = runs_data.get("workflow_runs", []) if isinstance(runs_data, dict) else []
            return 200, map_github_runs(repo, branch_filter, config_path, str(default_branch or "main"), raw_runs if isinstance(raw_runs, list) else [], now_iso)

        origin = sanitize_gitlab_origin(params.get("gitlabHost", [None])[0])
        enc_repo = urllib.parse.quote(repo, safe="")
        headers = {"Accept": "application/json", "User-Agent": "pummel-control-plane"}
        if token := os.environ.get("GITLAB_TOKEN", "").strip():
            headers["PRIVATE-TOKEN"] = token
        ref_qs = f"&ref={urllib.parse.quote(branch_filter, safe='')}" if branch_filter else ""
        _, proj_data, _ = fetch_fn(f"{origin}/api/v4/projects/{enc_repo}", headers=headers)
        pipe_status, pipe_data, _ = fetch_fn(f"{origin}/api/v4/projects/{enc_repo}/pipelines?per_page=8{ref_qs}", headers=headers)
        if pipe_status >= 400:
            detail = pipe_data.get("message") or pipe_data.get("error") if isinstance(pipe_data, dict) else None
            msg = f"GitLab API ({pipe_status}): {detail}" if detail else f"GitLab API returned HTTP {pipe_status} for {repo}."
            return (404 if pipe_status == 404 else 403 if pipe_status in {401, 403} else 502), {"error": msg}
        default_branch = proj_data.get("default_branch", "main") if isinstance(proj_data, dict) else "main"
        return 200, map_gitlab_pipelines(repo, branch_filter, config_path, origin, str(default_branch or "main"), pipe_data if isinstance(pipe_data, list) else [], now_iso)
    except (urllib.error.URLError, OSError, TimeoutError) as exc:
        return 502, {"error": f"Pipeline status request failed ({provider} / {repo}): {exc}"}
