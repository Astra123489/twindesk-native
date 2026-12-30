"""Tiny Chrome DevTools Protocol helper for inspecting the Electron TwinDesk UI.

Usage:
  python tools/re/cdp.py eval "<js expression>"
  python tools/re/cdp.py shot <out.png>
  python tools/re/cdp.py click "<css selector>"
  python tools/re/cdp.py wait <seconds>
"""
import base64
import json
import sys
import time
import urllib.request

import websocket

PORT = 9411


def page():
    tabs = json.load(urllib.request.urlopen(f"http://127.0.0.1:{PORT}/json/list"))
    return [t for t in tabs if t.get("title") == "TwinDesk"][0]


class CDP:
    def __init__(self):
        self.ws = websocket.create_connection(page()["webSocketDebuggerUrl"], timeout=30, suppress_origin=True)
        self.i = 0

    def call(self, method, params=None):
        self.i += 1
        self.ws.send(json.dumps({"id": self.i, "method": method, "params": params or {}}))
        while True:
            m = json.loads(self.ws.recv())
            if m.get("id") == self.i:
                return m

    def ev(self, expr):
        r = self.call(
            "Runtime.evaluate",
            {"expression": expr, "returnByValue": True, "awaitPromise": True},
        )
        if "exceptionDetails" in r.get("result", {}):
            return {"error": r["result"]["exceptionDetails"]}
        return r["result"]["result"].get("value")

    def shot(self, path):
        r = self.call("Page.captureScreenshot", {"format": "png", "captureBeyondViewport": False})
        open(path, "wb").write(base64.b64decode(r["result"]["data"]))


if __name__ == "__main__":
    c = CDP()
    mode = sys.argv[1] if len(sys.argv) > 1 else "eval"
    if mode == "eval":
        print(json.dumps(c.ev(sys.argv[2]), indent=2, ensure_ascii=False))
    elif mode == "shot":
        c.shot(sys.argv[2])
        print("saved", sys.argv[2])
    elif mode == "click":
        sel = json.dumps(sys.argv[2])
        print(c.ev(f"(()=>{{const e=document.querySelector({sel}); if(!e) return 'missing'; e.click(); return 'clicked '+e.tagName;}})()"))
    elif mode == "wait":
        time.sleep(float(sys.argv[2]))
    elif mode == "size":
        w, h = int(sys.argv[2]), int(sys.argv[3])
        print(c.call("Emulation.setDeviceMetricsOverride", {"width": w, "height": h, "deviceScaleFactor": 1, "mobile": False}))
    elif mode == "text":
        print(c.ev("document.querySelector('.page:not([hidden])').innerText"))
