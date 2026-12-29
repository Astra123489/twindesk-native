#!/usr/bin/env python3
"""Refresh TwinDesk-Vault/Progress.md from tools/progress_data.json + inventory parity.

Run after any milestone:  python tools/update_progress.py
"""
from __future__ import annotations
import json
import os
from datetime import datetime

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VAULT = os.path.join(ROOT, "TwinDesk-Vault")
DATA = os.path.join(ROOT, "tools", "progress_data.json")

# Keep in sync with tools/build_vault.py STATUS.
WORKING = {"explore", "about", "activity", "overview", "pfiles"}
PARTIAL = {"ancs-home", "ios-papps", "ios-calls", "ios-overview", "android-overview", "tv-overview", "ios-mirror", "ios-messages", "audio", "calls", "camera", "fullkvm", "biounlock", "apps", "mount", "messages", "meshmgr", "remote", "media", "papps", "mirror", "home", "connection", "clipboard", "files", "drop", "notifications", "terminal", "general", "mac-pc", "pc-mac", "debug", "rezume", "web", "phone", "multi", "iossign", "deck", "cursor", "keyboard", "airplay"}


def bar(pct: float, width: int = 20) -> str:
    pct = max(0.0, min(100.0, pct))
    filled = int(round(pct / 100.0 * width))
    return "█" * filled + "░" * (width - filled)


def badge(status: str) -> str:
    s = status.lower()
    if s in ("done", "complete", "completed"):
        return "✅ Done"
    if s in ("in progress", "active"):
        return "🟡 In progress"
    if s in ("blocked",):
        return "🔴 Blocked"
    return "⬜ Planned"


def main() -> int:
    d = json.load(open(DATA, encoding="utf-8"))
    now = datetime.now().astimezone()
    stamp = now.strftime("%Y-%m-%d %H:%M %Z (UTC%z)").replace("UTC+", "UTC+").replace("UTC-", "UTC-")
    # nicer UTC offset formatting
    off = now.strftime("%z")
    stamp = now.strftime("%Y-%m-%d %H:%M") + f" (UTC{off[:3]}:{off[3:]})"
    phases = d["phases"]
    total_w = sum(p["weight"] for p in phases) or 1
    overall = sum(p["weight"] * p["percent"] / 100.0 for p in phases) / total_w * 100.0
    overall = round(overall)

    inv_path = os.path.join(ROOT, "vault_data", "inventory.json")
    pages_total = pages_working = pages_partial = pages_planned = labels = 0
    if os.path.exists(inv_path):
        inv = json.load(open(inv_path, encoding="utf-8"))
        pages_total = len(inv["pages"])
        labels = inv["counts"]["ui_label_strings"]
        for p in inv["pages"]:
            if p["id"] in WORKING:
                pages_working += 1
            elif p["id"] in PARTIAL:
                pages_partial += 1
            else:
                pages_planned += 1

    notes = []
    for p in sorted((p for p in phases if p["status"] in ("done", "in progress")), key=lambda x: x["id"]):
        notes.append(f"{p['name']}: {p['note']}")

    out = []
    out.append("---")
    out.append('type: dashboard')
    out.append(f'last_refreshed: "{now.isoformat(timespec="seconds")}"')
    out.append(f"overall_percent: {overall}")
    out.append(f'current_phase: "{d["current_phase"]}"')
    out.append('tags: ["twindesk", "migration", "progress", "dashboard"]')
    out.append("---")
    out.append("")
    out.append("# Migration Progress")
    out.append("")
    out.append("> [!abstract] Migration Progress Card")
    out.append(f"> **Overall progress: {overall}%**")
    out.append(">")
    out.append(f"> `{bar(overall, 24)}` **{overall}%**")
    out.append(">")
    out.append(f"> **Current stage:** {d['current_phase']} · **Status:** {d['status']}")
    out.append(">")
    out.append(f"> **Last refreshed:** {stamp}")
    out.append(">")
    out.append(f"> **Next milestone:** {d['next_milestone']}")
    out.append(">")
    out.append(f"> **Page parity:** {pages_working} working · {pages_partial} partial · {pages_planned} planned of {pages_total} catalogued pages")
    out.append("")
    out.append("<progress value=\"" + str(overall) + "\" max=\"100\">" + str(overall) + "%</progress>")
    out.append("")
    out.append("> [!tip] Refresh this card")
    out.append("> Run `python tools/update_progress.py` from the project root after any milestone. It recomputes the bars, timestamps and page counts and rewrites this note. Obsidian does not execute scripts for security, so this is a refresh-on-command card, not live telemetry.")
    out.append("")
    out.append("## Stage progress")
    out.append("")
    out.append("| Stage | Weight | Progress | Bar | Status | What is done / what remains |")
    out.append("|---|---:|---:|---|---|---|")
    for p in sorted(phases, key=lambda x: x["id"]):
        out.append(f"| Phase {p['id']} — {p['name']} | {p['weight']}% | **{round(p['percent'])}%** | `{bar(p['percent'])}` | {badge(p['status'])} | {p['note']} |")
    out.append("")
    out.append("## Page parity snapshot")
    out.append("")
    if pages_total:
        wp = pages_working / pages_total * 100
        pp = pages_partial / pages_total * 100
        lp = pages_planned / pages_total * 100
        out.append(f"- **Working native equivalents:** {pages_working} / {pages_total} ({wp:.0f}%) `{bar(wp)}`")
        out.append(f"- **Partial native equivalents:** {pages_partial} / {pages_total} ({pp:.0f}%) `{bar(pp)}`")
        out.append(f"- **Planned (catalogued, not yet ported):** {pages_planned} / {pages_total} ({lp:.0f}%) `{bar(lp)}`")
        out.append(f"- **UI strings catalogued:** {labels}")
    else:
        out.append("- Inventory not generated yet.")
    out.append("")
    out.append("## Recently completed")
    out.append("")
    for n in notes:
        out.append(f"- {n}")
    out.append("")
    out.append("## How progress is calculated")
    out.append("")
    out.append("Each phase has a weight (sum = 100) and a completion percentage. Overall progress = weighted average. Phase percentages are conservative self-assessments backed by [[04 Migration/Parity Matrix]] and [[05 Benchmarks/Native Benchmark]]; a page is only `working` when every control and behaviour in its vault note works against a real peer.")
    out.append("")
    out.append("## Related")
    out.append("")
    out.append("- [[00 Start Here]]")
    out.append("- [[04 Migration/Parity Matrix]]")
    out.append("- [[04 Migration/Migration Roadmap]]")
    out.append("- [[05 Benchmarks/Native Benchmark]]")
    out.append("")
    open(os.path.join(VAULT, "Progress.md"), "w", encoding="utf-8").write("\n".join(out))
    print(f"Progress.md refreshed: {overall}% at {stamp}; pages {pages_working}/{pages_partial}/{pages_planned} of {pages_total}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
