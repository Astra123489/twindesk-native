#!/usr/bin/env python3
"""Refresh TwinDesk-Vault/Progress.md from tools/remaining.json + inventory parity.

Run after any milestone:  python tools/update_progress.py

Honest metric
-------------
tools/remaining.json is the punch list of everything still missing for full
parity.  Each open item carries an effort weight (1 tiny .. 5 very large) and
``shipped_points`` is the effort already delivered.  Overall progress is

    (shipped_points + closed points) / (shipped_points + all points)

so the bar can only reach 100 % when every punch-list item is closed.  Phase
percentages use the same idea per phase.  The script writes the computed
numbers back into tools/progress_data.json so the vault card, the Roadmap page
in the app (which mirrors progress_data.json) and the README stay in step.
"""
from __future__ import annotations
import json
import os
from datetime import datetime

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VAULT = os.path.join(ROOT, "TwinDesk-Vault")
DATA = os.path.join(ROOT, "tools", "progress_data.json")
REMAINING = os.path.join(ROOT, "tools", "remaining.json")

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


def compute(d: dict, r: dict) -> dict:
    """Return the honest numbers for the punch list and every phase."""
    items = r["items"]
    shipped = int(r["shipped_points"])
    total_points = sum(int(i["effort"]) for i in items)
    closed_points = sum(int(i["effort"]) for i in items if i.get("state") == "closed")
    open_points = total_points - closed_points
    overall = round((shipped + closed_points) / (shipped + total_points) * 100) if (shipped + total_points) else 100

    per_phase: dict[str, dict] = {}
    for p in d["phases"]:
        pid = str(p["id"])
        s = int(r["phases"].get(pid, {}).get("shipped", 0))
        mine = [i for i in items if str(i["phase"]) == pid]
        o = sum(int(i["effort"]) for i in mine if i.get("state") != "closed")
        c = sum(int(i["effort"]) for i in mine if i.get("state") == "closed")
        denom = s + o + c
        pct = round((s + c) / denom * 100.0, 1) if denom else 100.0
        status = "done" if o == 0 else ("planned" if s == 0 else "in progress")
        per_phase[pid] = {"percent": pct, "status": status, "shipped": s, "open_points": o, "closed_points": c, "open_items": sum(1 for i in mine if i.get("state") != "closed")}

    return {
        "overall": overall,
        "items_total": len(items),
        "items_closed": sum(1 for i in items if i.get("state") == "closed"),
        "points_total": total_points,
        "points_closed": closed_points,
        "points_open": open_points,
        "shipped_points": shipped,
        "per_phase": per_phase,
    }


def main() -> int:
    d = json.load(open(DATA, encoding="utf-8"))
    r = json.load(open(REMAINING, encoding="utf-8"))
    now = datetime.now().astimezone()
    off = now.strftime("%z")
    stamp = now.strftime("%Y-%m-%d %H:%M") + f" (UTC{off[:3]}:{off[3:]})"

    c = compute(d, r)
    overall = c["overall"]
    phases = d["phases"]

    # Write the honest numbers back so progress_data.json, the vault card and
    # the in-app Roadmap (which mirrors this file) can never disagree.
    for p in phases:
        info = c["per_phase"][str(p["id"])]
        p["percent"] = info["percent"]
        p["status"] = info["status"]
    d["overall_percent"] = overall
    d["punch_list"] = {
        "source": "tools/remaining.json",
        "updated": r.get("updated", ""),
        "items_total": c["items_total"],
        "items_closed": c["items_closed"],
        "points_total": c["points_total"],
        "points_closed": c["points_closed"],
        "points_open": c["points_open"],
        "shipped_points": c["shipped_points"],
    }
    with open(DATA, "w", encoding="utf-8") as f:
        json.dump(d, f, ensure_ascii=False, indent=2)
        f.write("\n")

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

    items = r["items"]
    open_items = [i for i in items if i.get("state") != "closed"]
    closed_items = [i for i in items if i.get("state") == "closed"]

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
    out.append(f"> **Punch list:** {c['items_closed']} of {c['items_total']} items closed · {c['points_open']} of {c['points_total']} effort points still open")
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
    out.append(f"## Punch list — what is still missing ({len(open_items)} open)")
    out.append("")
    if open_items:
        out.append("Effort: 1 tiny · 2 small · 3 medium · 4 large · 5 very large. A blocker means hardware, a driver, a system service or another app is needed before the item can be finished. Source of truth: `tools/remaining.json`.")
        out.append("")
        out.append("| Area | Item | Effort | Blocker |")
        out.append("|---|---|---:|---|")
        last_area = None
        for i in sorted(open_items, key=lambda x: (x["area"], -int(x["effort"]), x["id"])):
            area = i["area"] if i["area"] != last_area else ""
            last_area = i["area"]
            blocker = f"`{i['blocker']}`" if i.get("blocker") else "—"
            out.append(f"| {area} | {i['title']} | {i['effort']} | {blocker} |")
    else:
        out.append("Nothing open — the punch list is empty.")
    out.append("")
    if closed_items:
        out.append(f"## Closed from the punch list ({len(closed_items)})")
        out.append("")
        for i in closed_items:
            out.append(f"- {i['title']} ({i['area']}, effort {i['effort']})")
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
    out.append("## How progress is calculated")
    out.append("")
    out.append(f"**Overall = (shipped points + closed points) ÷ (shipped points + all points).** Shipped points ({c['shipped_points']}) are the effort already delivered; every item on the punch list carries an effort weight 1–5 and only counts once its state is `closed` in `tools/remaining.json`. Right now: ({c['shipped_points']} + {c['points_closed']}) ÷ ({c['shipped_points']} + {c['points_total']}) = **{overall}%**. Phase percentages use the same formula per phase, so a phase only reads 100 % when it has no open items left. The bar cannot reach 100 % while anything is still on the punch list.")
    out.append("")
    out.append("## Related")
    out.append("")
    out.append("- [[00 Start Here]]")
    out.append("- [[04 Migration/Parity Matrix]]")
    out.append("- [[04 Migration/Migration Roadmap]]")
    out.append("- [[05 Benchmarks/Native Benchmark]]")
    out.append("")
    open(os.path.join(VAULT, "Progress.md"), "w", encoding="utf-8").write("\n".join(out))

    # Keep the one-line summary in 00 Start Here in step with the card.
    start = os.path.join(VAULT, "00 Start Here.md")
    if os.path.exists(start):
        txt = open(start, encoding="utf-8").read()
        import re
        new = re.sub(r"\| Migration progress \| \*\*\d+%\*\* — see \[\[Progress\]\] \(last refreshed in the card\) \|",
                     f"| Migration progress | **{overall}%** — {c['items_closed']} of {c['items_total']} punch-list items closed · see [[Progress]] (last refreshed in the card) |",
                     txt)
        if new != txt:
            open(start, "w", encoding="utf-8").write(new)

    print(f"Progress.md refreshed: {overall}% at {stamp}; punch list {c['items_closed']}/{c['items_total']} items closed, {c['points_open']}/{c['points_total']} effort points open; pages {pages_working}/{pages_partial}/{pages_planned} of {pages_total}")
    for p in sorted(phases, key=lambda x: x["id"]):
        info = c["per_phase"][str(p["id"])]
        print(f"  phase {p['id']}: {info['percent']}% ({info['status']}) open_items={info['open_items']} open_points={info['open_points']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
