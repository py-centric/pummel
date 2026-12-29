# SPDX-License-Identifier: Apache-2.0
"""Phusion Passenger 6.3.0 WSGI entrypoint for Pummel Studio (pummel.pycentric.net)."""

from __future__ import annotations

import os
import sys
from pathlib import Path

APP_ROOT = Path(__file__).resolve().parent
CANDIDATE_ROOTS = (APP_ROOT, APP_ROOT.parent.parent)
for root in CANDIDATE_ROOTS:
    if (root / "pummel_wsgi.py").is_file() and str(root) not in sys.path:
        sys.path.insert(0, str(root))
        os.environ.setdefault("PUMMEL_DIST_DIR", str(root / "dist"))
        break

from pummel_wsgi import application  # noqa: E402, F401
