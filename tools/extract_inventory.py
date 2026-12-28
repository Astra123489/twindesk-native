#!/usr/bin/env python3
"""Extract TwinDesk's Windows feature/UI inventory from the upstream source.

Outputs vault_data/inventory.json. This is a static analysis: every UI.tab registration,
its page labels, IPC methods and source anchors. It is intentionally dependency-free.
"""
from __future__ import annotations
import glob
import json
import os
import re
import sys
from collections import OrderedDict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UP = os.path.join(ROOT, "upstream")
OUT = os.path.join(ROOT, "vault_data", "inventory.json")


def strip_comments(s: str) -> str:
    out, i, n, ins, esc = [], 0, len(s), None, False
    while i < n:
        c = s[i]
        if ins:
            out.append(c)
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == ins:
                ins = None
            i += 1
            continue
        if c in "'\"`":
            ins = c
            out.append(c)
            i += 1
            continue
        if c == "/" and i + 1 < n and s[i + 1] == "/":
            j = s.find("\n", i)
            if j < 0:
                break
            out.append("\n")
            i = j + 1
            continue
        if c == "/" and i + 1 < n and s[i + 1] == "*":
            j = s.find("*/", i + 2)
            i = j + 2 if j >= 0 else n
            continue
        out.append(c)
        i += 1
    return "".join(out)


def extract_obj(s: str, start: int):
    i = s.index("{", start)
    depth, ins, esc = 0, None, False
    for j in range(i, len(s)):
        c = s[j]
        if ins:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == ins:
                ins = None
        else:
            if c in "'\"`":
                ins = c
            elif c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return s[i + 1 : j], j
    return None, None


def field(obj: str, key: str):
    depth, ins, esc, i = 0, None, False, 0
    while i < len(obj):
        c = obj[i]
        if ins:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == ins:
                ins = None
            i += 1
            continue
        if c in "'\"`":
            ins = c
            i += 1
            continue
        if c in "{([":
            depth += 1
        elif c in "})]":
            depth -= 1
        if depth == 0:
            m = re.match(r"([A-Za-z_$][\w$]*)\s*:", obj[i:])
            if m and m.group(1) == key:
                rest = obj[i + m.end() :].lstrip()
                d2, ins2, esc2, out = 0, None, False, ""
                for ch in rest:
                    if ins2:
                        out += ch
                        if esc2:
                            esc2 = False
                        elif ch == "\\":
                            esc2 = True
                        elif ch == ins2:
                            ins2 = None
                        continue
                    if ch in "'\"`":
                        ins2 = ch
                        out += ch
                    elif ch in "{([":
                        d2 += 1
                        out += ch
                    elif ch in "})]":
                        if d2 == 0:
                            break
                        d2 -= 1
                        out += ch
                    elif ch == "," and d2 == 0:
                        break
                    else:
                        out += ch
                return out.strip()
        i += 1
    return None


def lit(v: str | None) -> str:
    if not v:
        return ""
    m = re.search(r"(?:I18n\.t|tr|t|T)\(\s*(['\"])((?:(?!\1).)*)\1", v, re.S)
    if m:
        return unescape_js(m.group(2))
    m = re.match(r"(['\"])((?:(?!\1).)*)\1", v, re.S)
    if m:
        return unescape_js(m.group(2))
    return v.strip()


def unescape_js(s: str) -> str:
    return (s.replace("\\'", "'").replace('\\"', '"').replace("\\n", "\n")
             .replace("\\’", "’").replace("\\“", "“").replace("\\”", "”"))


def header_comment(raw: str) -> str:
    lines = raw.splitlines()
    out = []
    for ln in lines[:40]:
        if ln.startswith("//"):
            t = ln[2:].strip()
            if t.startswith("TwinDesk — Copyright"):
                continue
            out.append(t)
        elif out:
            break
    return "\n".join(out).strip()


def page_labels(raw: str) -> list[str]:
    """Human-facing strings passed to t()/tr()/I18n.t() and UI row/card/button helpers."""
    clean = strip_comments(raw)
    labels: list[str] = []
    seen = set()

    def add(x: str):
        x = unescape_js(x).strip()
        if len(x) < 2 or len(x) > 180 or x in seen:
            return
        if re.match(r"^[a-z0-9_.\-]+$", x) and " " not in x and "_" in x:
            return
        if x.startswith(("http://", "https://", "#", ".", "/")):
            return
        seen.add(x)
        labels.append(x)

    for m in re.finditer(r"(?:I18n\.t|tr|\bt|T)\(\s*(['\"])((?:(?!\1).){2,180})\1", clean):
        add(m.group(2))
    for m in re.finditer(r"UI\.(?:row|card|note|button|switch|pictures|select|input)\(\s*(?:I18n\.t\()?\s*(['\"])((?:(?!\1).){2,180})\1", clean):
        add(m.group(2))
    for m in re.finditer(r"(?:label|title|placeholder|heading|desc)\s*:\s*(['\"])((?:(?!\1).){2,180})\1", clean):
        add(m.group(2))
    return labels


def api_calls(raw: str) -> list[str]:
    clean = strip_comments(raw)
    return sorted(set(re.findall(r"\bapi\.([A-Za-z_$][\w$]*)", clean)))


GROUP_MAP = {
    "home": "Start", "explore": "Start", "connection": "Start",
    "overview": "Devices", "android-overview": "Devices", "ios-overview": "Devices", "tv-overview": "Devices",
    "ancs-home": "Devices", "drop": "Devices", "messages": "Devices", "ios-messages": "Devices",
    "calls": "Devices", "ios-calls": "Devices", "media": "Devices", "papps": "Devices", "ios-papps": "Devices",
    "mirror": "Devices", "ios-mirror": "Devices", "pfiles": "Devices", "mount": "Devices", "remote": "Devices",
    "deck": "Devices", "rezume": "Devices", "phone": "Devices", "apps": "Screen & Input",
    "mac-pc": "Screen & Input", "pc-mac": "Screen & Input", "cursor": "Screen & Input",
    "keyboard": "Screen & Input", "camera": "Screen & Input",
    "activity": "Share", "clipboard": "Share", "notifications": "Share", "files": "Share",
    "audio": "Share", "terminal": "Share",
    "multi": "Multi-device", "meshmgr": "Multi-device", "web": "Multi-device", "airplay": "Multi-device",
    "general": "System", "about": "System", "iossign": "System", "fullkvm": "System",
    "biounlock": "System", "debug": "System",
}

TITLE_FIX = {"fullkvm": "Login & UAC"}


def main() -> int:
    files = []
    for pat in ("windows/ui-*.js", "windows/mesh/ui-*.js", "shared/ui-*.js"):
        files += glob.glob(os.path.join(UP, pat))
    tabs = []
    for f in sorted(files):
        raw = open(f, encoding="utf-8").read()
        clean = strip_comments(raw)
        rel = os.path.relpath(f, UP).replace("\\", "/")
        for m in re.finditer(r"UI\.tab\(\{", clean):
            obj, _ = extract_obj(clean, m.start())
            if not obj:
                continue
            raw_id = lit(field(obj, "id"))
            if not raw_id or raw_id in ("r.id", "p.title"):
                continue
            if re.search(r"\bweb:\s*true", obj[:400]):
                continue
            tid = raw_id
            title = lit(field(obj, "title")) or lit(field(obj, "heading"))
            if tid in TITLE_FIX:
                title = TITLE_FIX[tid]
            if title in ("r.title", "p.title", "TITLE", ""):
                title = tid.replace("-", " ").title()
            # original line number: search raw for the same id registration near the clean index
            line = 1
            if title:
                mm = re.search(r"UI\.tab\(\{[\s\S]{0,400}?id:\s*['\"]" + re.escape(tid) + r"['\"]", raw)
                if mm:
                    line = raw[: mm.start()].count("\n") + 1
            tabs.append({
                "id": tid,
                "title": title,
                "heading": lit(field(obj, "heading")) or title,
                "desc": lit(field(obj, "desc")),
                "icon": lit(field(obj, "icon")),
                "variant_of": lit(field(obj, "variantOf")),
                "for": field(obj, "for") or "",
                "file": rel,
                "line": line,
                "header": header_comment(raw),
                "labels": page_labels(raw),
                "api": api_calls(raw),
                "has_master": bool(re.search(r"\bmaster:\s*\{", obj[:1200])),
            })

    # Prefer the main windows/ implementation when the same id is registered in windows/ and mesh/.
    def rank(t):
        f = t["file"]
        if f.startswith("windows/ui-"):
            return 0
        if f.startswith("windows/mesh/"):
            return 1
        return 2

    canonical: "OrderedDict[str, dict]" = OrderedDict()
    for t in sorted(tabs, key=lambda x: (rank(x), x["file"], x["line"])):
        if t["id"] in canonical:
            continue
        canonical[t["id"]] = t
    for t in canonical.values():
        t["group"] = GROUP_MAP.get(t["id"], "System")

    en = open(os.path.join(UP, "shared/lang/en.js"), encoding="utf-8").read()
    en_keys = re.findall(r'^\s*"((?:[^"\\]|\\.)*)"\s*:', en, re.M)
    lang_files = sorted(f for f in os.listdir(os.path.join(UP, "shared/lang")) if f.endswith(".js") and f != "pick.js")
    modules = []
    for f in sorted(glob.glob(os.path.join(UP, "shared/ui-*.js")) + glob.glob(os.path.join(UP, "windows/ui-*.js"))):
        rel = os.path.relpath(f, UP).replace("\\", "/")
        raw = open(f, encoding="utf-8").read()
        modules.append({"file": rel, "header": header_comment(raw), "lines": raw.count("\n") + 1,
                        "labels": len(page_labels(raw))})

    inv = {
        "upstream": {"repo": "https://github.com/InukaAsith/TwinDesk", "branch": "main", "license": "GPL-3.0",
                     "version_windows_package": "3.6.3", "installed_version": "3.5.1"},
        "counts": {
            "tabs_total": len(tabs), "pages_canonical": len(canonical),
            "i18n_keys_en": len(en_keys), "languages": len(lang_files),
            "windows_js_lines": sum(open(os.path.join(UP, "windows", f), encoding="utf-8").read().count("\n") + 1
                                    for f in os.listdir(os.path.join(UP, "windows")) if f.endswith(".js") and os.path.isfile(os.path.join(UP, "windows", f))),
            "shared_js_lines": sum(open(os.path.join(UP, "shared", f), encoding="utf-8").read().count("\n") + 1
                                   for f in os.listdir(os.path.join(UP, "shared")) if f.endswith(".js") and os.path.isfile(os.path.join(UP, "shared", f))),
            "web_js_lines": sum(open(os.path.join(UP, "web", f), encoding="utf-8").read().count("\n") + 1
                                for f in os.listdir(os.path.join(UP, "web")) if f.endswith(".js") and os.path.isfile(os.path.join(UP, "web", f))),
            "ui_label_strings": sum(len(t["labels"]) for t in canonical.values()),
        },
        "languages": lang_files,
        "pages": list(canonical.values()),
        "all_tab_registrations": tabs,
        "modules": modules,
    }
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    json.dump(inv, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=2)
    print(json.dumps(inv["counts"], indent=2))
    print("pages:")
    for t in canonical.values():
        print(f"  {t['group']:15} {t['id']:16} {t['title']:24} labels={len(t['labels']):3} api={len(t['api']):2} {t['file']}:{t['line']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
