#!/usr/bin/env python3
"""Package a TwinDesk Native release into dist/ and write the update manifest.

Usage:  python tools/package_release.py [--notes "Release notes text"]

Produces:
  dist/twindesk-native-<version>/            portable folder (exe, LICENSE, notices, README, VERSION.txt)
  dist/twindesk-native-<version>-windows-x64.zip
  dist/latest.json                           update manifest (version, url, notes, published, sha256) for Settings -> Updates
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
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
    args = sys.argv[1:]
    if "--notes" in args:
        i = args.index("--notes")
        if i + 1 < len(args):
            notes = args[i + 1]
    version = read_version()
    if not os.path.exists(EXE):
        print(f"Release binary not found: {EXE}\nBuild it first:  cd native && cargo build --release --offline")
        return 1
    os.makedirs(DIST, exist_ok=True)
    folder_name = f"twindesk-native-{version}"
    folder = os.path.join(DIST, folder_name)
    if os.path.isdir(folder):
        shutil.rmtree(folder)
    os.makedirs(folder)
    shutil.copy2(EXE, os.path.join(folder, "twindesk-native.exe"))
    for name in ["LICENSE", "THIRD_PARTY_NOTICES", "README.md"]:
        src = os.path.join(ROOT, name)
        if os.path.exists(src):
            shutil.copy2(src, os.path.join(folder, name))
    with open(os.path.join(folder, "VERSION.txt"), "w", encoding="utf-8") as f:
        f.write(f"TwinDesk Native {version}\nWindows x64\nBuilt {date.today().isoformat()}\n")
    zip_path = os.path.join(DIST, f"{folder_name}-windows-x64.zip")
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
        for name in sorted(os.listdir(folder)):
            z.write(os.path.join(folder, name), arcname=os.path.join(folder_name, name))
    sha = hashlib.sha256(open(zip_path, "rb").read()).hexdigest()
    exe_size = os.path.getsize(EXE)
    manifest = {
        "version": version,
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
        import subprocess
        r = subprocess.run([EXE, "--sign-update", manifest_path, seed], capture_output=True, text=True)
        print("signing manifest:", r.stdout.strip().splitlines()[0] if r.stdout.strip() else r.stderr.strip())
    print(f"Packaged TwinDesk Native {version}")
    print(f"  folder : {folder}")
    print(f"  zip    : {zip_path} ({os.path.getsize(zip_path)} bytes)")
    print(f"  exe    : {exe_size} bytes")
    print(f"  sha256 : {sha}")
    print(f"  manifest: {os.path.join(DIST, 'latest.json')}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
