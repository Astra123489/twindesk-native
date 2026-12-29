#!/usr/bin/env python3
"""Generate CHANGELOG.md from git history (newest first).

Version commits (subjects starting with vX.Y.Z) become sections; other commits made
after a release are listed as follow-ups under that release.

Usage:  python tools/changelog.py
"""
from __future__ import annotations

import os
import re
import subprocess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "CHANGELOG.md")


def main() -> int:
    r = subprocess.run(
        ["git", "log", "--pretty=format:%h%x09%ad%x09%s", "--date=short"],
        cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    if r.returncode != 0:
        raise SystemExit(f"git log failed: {r.stderr.strip()}")
    sections = []
    pending = []
    current = None
    for line in r.stdout.splitlines():
        parts = line.split("\t", 2)
        if len(parts) < 3:
            continue
        sha, date, subject = parts
        m = re.match(r"^v(\d+\.\d+\.\d+)\b:?\s*(.*)$", subject)
        if m:
            current = {
                "version": m.group(1),
                "date": date,
                "title": m.group(2).strip(),
                "followups": pending,
            }
            pending = []
            sections.append(current)
        else:
            pending.append(f"- `{sha}` {subject}")
    if pending and sections:
        sections[-1]["followups"].extend(pending)
    out = [
        "# Changelog",
        "",
        "All notable releases of TwinDesk Native, newest first. Generated from git history by `tools/changelog.py`.",
        "",
    ]
    for s in sections:
        out.append(f"## v{s['version']} — {s['date']}")
        if s["title"]:
            out.append("")
            out.append(s["title"])
        if s["followups"]:
            out.append("")
            out.extend(s["followups"])
        out.append("")
    open(OUT, "w", encoding="utf-8").write("\n".join(out).rstrip() + "\n")
    print(f"Wrote {OUT} with {len(sections)} releases")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
