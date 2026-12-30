# -*- coding: utf-8 -*-
"""Build TwinDeskCompanion.apk with the Android SDK command line tools (no Gradle needed).
Needs: Android SDK build-tools (aapt2, zipalign, lib/d8.jar, lib/apksigner.jar), a platform android.jar
and a JDK (keytool + java). Uses %ANDROID_HOME% / %LOCALAPPDATA%\\Android\\Sdk and Android Studio's JBR.
Usage: python companion/android/build.py
"""
import os, subprocess, sys, zipfile, shutil, glob

HERE = os.path.dirname(os.path.abspath(__file__))
SDK = os.environ.get("ANDROID_HOME") or os.path.join(os.environ.get("LOCALAPPDATA", ""), "Android", "Sdk")
JDK = os.environ.get("JAVA_HOME") or r"C:\Program Files\Android\Android Studio\jbr"
JAVA = os.path.join(JDK, "bin", "java.exe")
JAVAC = os.path.join(JDK, "bin", "javac.exe")
KEYTOOL = os.path.join(JDK, "bin", "keytool.exe")

def newest(pattern):
    hits = sorted(glob.glob(pattern))
    if not hits:
        sys.exit("missing: " + pattern)
    return hits[-1]

BT = newest(os.path.join(SDK, "build-tools", "*"))
PLAT = newest(os.path.join(SDK, "platforms", "android-*"))
ANDROID_JAR = os.path.join(PLAT, "android.jar")
AAPT2 = os.path.join(BT, "aapt2.exe")
ZIPALIGN = os.path.join(BT, "zipalign.exe")
D8_JAR = os.path.join(BT, "lib", "d8.jar")
APKSIGNER = os.path.join(BT, "lib", "apksigner.jar")
BUILD = os.path.join(HERE, "build")
OUT = os.path.join(HERE, "TwinDeskCompanion.apk")

def run(args, **kw):
    print(">", " ".join(os.path.basename(a) if i == 0 else a for i, a in enumerate(args))[:160])
    r = subprocess.run(args, capture_output=True, text=True, **kw)
    if r.returncode != 0:
        sys.exit("FAILED: " + " ".join(args[:3]) + "\n" + (r.stdout or "") + (r.stderr or ""))
    return r

shutil.rmtree(BUILD, ignore_errors=True)
os.makedirs(os.path.join(BUILD, "classes"), exist_ok=True)
os.makedirs(os.path.join(BUILD, "dex"), exist_ok=True)

# 1. link the manifest into an APK skeleton
unsigned = os.path.join(BUILD, "unsigned.apk")
run([AAPT2, "link", "-o", unsigned, "-I", ANDROID_JAR, "--manifest", os.path.join(HERE, "AndroidManifest.xml")])

# 2. compile the Java sources against android.jar
sources = []
for root, _, files in os.walk(os.path.join(HERE, "src")):
    for f in files:
        if f.endswith(".java"):
            sources.append(os.path.join(root, f))
run([JAVAC, "-source", "8", "-target", "8", "-Xlint:-options", "-encoding", "UTF-8", "-classpath", ANDROID_JAR, "-d", os.path.join(BUILD, "classes")] + sources)

# 3. dex
classes = []
for root, _, files in os.walk(os.path.join(BUILD, "classes")):
    for f in files:
        if f.endswith(".class"):
            classes.append(os.path.join(root, f))
run([JAVA, "-cp", D8_JAR, "com.android.tools.r8.D8", "--release", "--min-api", "26", "--lib", ANDROID_JAR, "--output", os.path.join(BUILD, "dex")] + classes)

# 4. add classes.dex to the APK
with zipfile.ZipFile(unsigned, "a", zipfile.ZIP_DEFLATED) as z:
    z.write(os.path.join(BUILD, "dex", "classes.dex"), "classes.dex")

# 5. align
aligned = os.path.join(BUILD, "aligned.apk")
run([ZIPALIGN, "-f", "4", unsigned, aligned])

# 6. sign with a local debug keystore (created on first build)
ks = os.path.join(HERE, "debug.keystore")
if not os.path.exists(ks):
    run([KEYTOOL, "-genkeypair", "-keystore", ks, "-storepass", "android", "-keypass", "android", "-alias", "twindesk", "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000", "-dname", "CN=TwinDesk Companion"])
run([JAVA, "-jar", APKSIGNER, "sign", "--ks", ks, "--ks-pass", "pass:android", "--key-pass", "pass:android", "--out", OUT, aligned])
print("built", OUT, os.path.getsize(OUT), "bytes")
