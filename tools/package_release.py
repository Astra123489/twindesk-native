#!/usr/bin/env python3
"""Package a TwinDesk Native release into dist/ and write the update manifest.

Usage:  python tools/package_release.py [--edition lite|full] [--notes "Release notes text"]

Editions:
  lite   single executable + VERSION.txt (smallest download)
  full   executable + LICENSE, THIRD_PARTY_NOTICES, README.md, VERSION.txt and the installer folder

Produces:
  dist/twindesk-native-<version>-<edition>/                 portable folder
  dist/twindesk-native-<version>-<edition>-windows-x64.zip
  dist/latest.json                                          update manifest (version, edition, url, notes, published, sha256)
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from datetime import date

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, "native", "target", "release", "twindesk-native.exe")
DIST = os.path.join(ROOT, "dist")
REPO = "Astra123489/twindesk-native"


def read_version() -> str:
    cargo = open(os.path.join(ROOT, "native", "Cargo.toml"), encoding="utf-8").read()
    m = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M)
    if not m:
        raise SystemExit("Could not read version from native/Cargo.toml")
    return m.group(1)


def main() -> int:
    notes = "TwinDesk Native release"
    edition = "full"
    args = sys.argv[1:]
    if "--notes" in args:
        i = args.index("--notes")
        if i + 1 < len(args):
            notes = args[i + 1]
    if "--edition" in args:
        i = args.index("--edition")
        if i + 1 >= len(args):
            raise SystemExit("--edition expects lite or full")
        edition = args[i + 1].strip().lower()
    if edition not in ("lite", "full"):
        raise SystemExit("--edition must be lite or full")
    version = read_version()
    if not os.path.exists(EXE):
        print(f"Release binary not found: {EXE}\nBuild it first:  cd native && cargo build --release --offline")
        return 1
    os.makedirs(DIST, exist_ok=True)
    folder_name = f"twindesk-native-{version}-{edition}"
    folder = os.path.join(DIST, folder_name)
    if os.path.isdir(folder):
        shutil.rmtree(folder)
    os.makedirs(folder)
    shutil.copy2(EXE, os.path.join(folder, "twindesk-native.exe"))
    with open(os.path.join(folder, "VERSION.txt"), "w", encoding="utf-8") as f:
        f.write(f"TwinDesk Native {version}\nEdition: {edition}\nWindows x64\nBuilt {date.today().isoformat()}\n")
    if edition == "full":
        for name in ["LICENSE", "THIRD_PARTY_NOTICES", "README.md"]:
            src = os.path.join(ROOT, name)
            if os.path.exists(src):
                shutil.copy2(src, os.path.join(folder, name))
        inst_src = os.path.join(ROOT, "installer")
        if os.path.isdir(inst_src):
            # Skip installer/target (hundreds of MB of build output) — the full zip is also the
            # payload that automatic updates download, so keep it lean.
            shutil.copytree(inst_src, os.path.join(folder, "installer"), ignore=shutil.ignore_patterns("target"))
    zip_path = os.path.join(DIST, f"{folder_name}-windows-x64.zip")
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
        for dirpath, _dirs, files in os.walk(folder):
            for name in sorted(files):
                full = os.path.join(dirpath, name)
                z.write(full, arcname=os.path.relpath(full, DIST))
    sha = hashlib.sha256(open(zip_path, "rb").read()).hexdigest()
    exe_size = os.path.getsize(EXE)
    manifest = {
        "version": version,
        "edition": edition,
        "url": f"https://github.com/{REPO}/releases/download/v{version}/{folder_name}-windows-x64.zip",
        "notes": notes,
        "published": date.today().isoformat(),
        "sha256": sha,
    }
    manifest_path = os.path.join(DIST, "latest.json")
    with open(manifest_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)
    seed = os.environ.get("TDN_UPDATE_SEED", "").strip()
    if seed:
        r = subprocess.run([EXE, "--sign-update", manifest_path, seed], capture_output=True, text=True)
        print("signing manifest:", r.stdout.strip().splitlines()[0] if r.stdout.strip() else r.stderr.strip())
    print(f"Packaged TwinDesk Native {version} ({edition} edition)")
    print(f"  folder : {folder}")
    print(f"  zip    : {zip_path} ({os.path.getsize(zip_path)} bytes)")
    print(f"  exe    : {exe_size} bytes")
    print(f"  sha256 : {sha}")
    print(f"  manifest: {manifest_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
