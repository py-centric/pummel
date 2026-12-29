# Pummel Studio Web: Afrihost Python 3.14 Deployment

Target domain: `pummel.pycentric.net`
Runtime: CPython 3.14.11 via CloudLinux Setup Python App / Phusion Passenger 6.3.0 (pure stdlib WSGI, 0 pip dependencies; SQLite 3.55.0 compatible). Fallback to Python 3.12/3.13 only if the host removes 3.14.

## Upload Bundle Contents (`pummel-afrihost-python.zip`)

- `passenger_wsgi.py` (Passenger entrypoint at ZIP root)
- `pummel_wsgi.py` (WSGI application with `/api/health`, `/api/pipelines/status`, `/api/facilities/match`, static SPA serving)
- `dist/` (built Vite React 19 SPA)
- `requirements-afrihost.txt` (0 pip packages)
- `.htaccess` (Apache security headers and dotfile protection)

## Setup in cPanel

1. Open **Setup Python App** -> **Create Application**.
2. Python version: `3.14.11` (fallback `3.13` or `3.12` if unavailable).
3. Application root: `pummel.pycentric.net`.
4. Application startup file: `passenger_wsgi.py`.
5. Application Entry point: `application`.
6. Optional environment variables:
   - `GITHUB_TOKEN`: optional read-only GitHub token to raise API rate limits for `/api/pipelines/status`.
   - `GITLAB_TOKEN`: optional read-only GitLab token.
   - `OLLAMA_BASE_URL`: optional loopback Ollama URL (`http://127.0.0.1:11434`); when unset, `/api/facilities/match` runs in offline mode.
7. Extract `pummel-afrihost-python.zip` into the application root and restart the app.
