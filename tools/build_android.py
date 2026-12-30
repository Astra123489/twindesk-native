#!/usr/bin/env python3
"""Build the real TwinDesk for Android APKs from the vendored upstream/android Gradle project.

Produces two signed APKs in dist/:
  TwinDesk-Android-<upstream-version>.apk       standard (sideload-safe, no notification/SMS/Accessibility)
  TwinDesk-Android-<upstream-version>-full.apk  full (notifications, Messages, mouse/keyboard without ADB)

Requires the Android SDK (ANDROID_HOME or %LOCALAPPDATA%\\Android\\Sdk) with platform 37 and
build-tools, plus a JDK 21 (JAVA_HOME or Android Studio's jbr). Gradle 9.8.1 is fetched by the wrapper.
Usage: python tools/build_android.py
"""
from __future__ import annotations

import glob
import hashlib
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANDROID = os.path.join(ROOT, "upstream", "android")
DIST = os.path.join(ROOT, "dist")
SDK = os.environ.get("ANDROID_HOME") or os.path.join(os.environ.get("LOCALAPPDATA", ""), "Android", "Sdk")
JDK = os.environ.get("JAVA_HOME") or r"C:\Program Files\Android\Android Studio\jbr"


def run(args, **kw):
    print(">", " ".join(args), flush=True)
    return subprocess.run(args, check=True, **kw)


def main() -> int:
    gradlew = os.path.join(ANDROID, "gradlew.bat" if os.name == "nt" else "gradlew")
    if not os.path.exists(gradlew):
        raise SystemExit(f"Missing Gradle wrapper: {gradlew}")

    # Point Gradle at the local SDK without touching tracked upstream files.
    props = os.path.join(ANDROID, "local.properties")
    sdk_line = "sdk.dir=" + SDK.replace("\\", "\\\\").replace(":", "\\:")
    with open(props, "w", encoding="utf-8") as f:
        f.write(sdk_line + "\n")

    gradle = os.environ.get("GRADLE_OPTS", "")
    proxy = os.environ.get("HTTPS_PROXY") or os.environ.get("HTTP_PROXY")
    if proxy and "proxyHost" not in gradle:
        m = re.match(r"https?://([^:/]+):(\d+)", proxy)
        if m:
            gradle = (gradle + " " if gradle else "") + (
                f"-Dhttp.proxyHost={m.group(1)} -Dhttp.proxyPort={m.group(2)} "
                f"-Dhttps.proxyHost={m.group(1)} -Dhttps.proxyPort={m.group(2)}"
            )

    env = os.environ.copy()
    env["JAVA_HOME"] = JDK
    env["GRADLE_OPTS"] = gradle
    run([gradlew, "--no-daemon", "assembleStandardRelease", "assembleFullRelease"], cwd=ANDROID, env=env)

    build = os.path.join(ANDROID, "app", "build.gradle.kts")
    m = re.search(r'versionName\s*=\s*"([^"]+)"', open(build, encoding="utf-8").read())
    if not m:
        raise SystemExit("Could not read versionName from upstream/android/app/build.gradle.kts")
    version = m.group(1)
    sources = [
        (os.path.join(ANDROID, "app", "build", "outputs", "apk", "standard", "release", "app-standard-release.apk"),
         f"TwinDesk-Android-{version}.apk"),
        (os.path.join(ANDROID, "app", "build", "outputs", "apk", "full", "release", "app-full-release.apk"),
         f"TwinDesk-Android-{version}-full.apk"),
    ]
    aapt2 = sorted(glob.glob(os.path.join(SDK, "build-tools", "*", "aapt2.exe")))
    os.makedirs(DIST, exist_ok=True)
    for src, name in sources:
        if not os.path.exists(src):
            raise SystemExit(f"APK not produced: {src}")
        if aapt2:
            info = subprocess.check_output([aapt2[-1], "dump", "badging", src], text=True)
            label = re.search(r"application-label:'([^']+)'", info)
            pkg = re.search(r"package: name='([^']+)' versionName='([^']+)'", info)
            print(f"  verified: label={label.group(1) if label else '?'} "
                  f"package={pkg.group(1) if pkg else '?'} version={pkg.group(2) if pkg else '?'}")
        dst = os.path.join(DIST, name)
        shutil.copy2(src, dst)
        sha = hashlib.sha256(open(dst, "rb").read()).hexdigest()
        print(f"  {name}: {os.path.getsize(dst)} bytes, sha256 {sha}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
