"""One loopback-only browser session. Only chosen files enter the helper."""

import os, sys, subprocess, secrets, threading, time
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

base = Path(__file__).resolve().parent
assets = (base / "web").resolve()


def build_asset_map():
    allowed = {}
    for entry in assets.rglob("*"):
        path = entry.resolve()
        if path.is_relative_to(assets) and path.is_file():
            allowed[entry.relative_to(assets).as_posix()] = path
    return allowed


asset_map = build_asset_map()
prefix = "/" + secrets.token_urlsafe(28) + "/"
last = time.monotonic()
gate = threading.BoundedSemaphore(2)
mime = {
    "html": "text/html; charset=utf-8",
    "js": "text/javascript",
    "mjs": "text/javascript",
    "svg": "image/svg+xml",
    "png": "image/png",
    "gif": "image/gif",
    "css": "text/css",
    "woff2": "font/woff2",
    "wasm": "application/wasm",
}


class Session(BaseHTTPRequestHandler):
    timeout = 45

    def log_message(self, *args):
        pass

    def reply(self, code, body=b"", kind="application/octet-stream"):
        self.send_response(code)
        for k, v in {
            "Cache-Control": "no-store",
            "Content-Type": kind,
            "Content-Length": str(len(body)),
            "Referrer-Policy": "no-referrer",
            "X-Frame-Options": "DENY",
            "X-Content-Type-Options": "nosniff",
            "Cross-Origin-Resource-Policy": "same-origin",
        }.items():
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def valid(self):
        return self.headers.get("Host") == host and self.path.startswith(prefix)

    def do_GET(self):
        if not self.valid():
            return self.reply(404)
        key = self.path[len(prefix) :].split("?")[0] or "index.html"
        path = asset_map.get(key)
        if path is None:
            return self.reply(404)
        data = path.read_bytes()
        if key == "index.html":
            data = data.replace(
                b'<body class="dark">', b'<body class="dark" data-browser="1">'
            )
        self.reply(200, data, mime.get(path.suffix[1:], "application/octet-stream"))

    def do_POST(self):
        global last
        if (
            not self.valid()
            or self.headers.get("Origin") != "http://" + host
            or self.headers.get("X-Squirrel") != "1"
        ):
            return self.reply(403)
        name = self.path[len(prefix) :]
        if name not in ("api/initial", "api/ping", "api/process", "api/studio"):
            return self.reply(404)
        last = time.monotonic()
        if name in ("api/initial", "api/ping"):
            return self.reply(200, b"\0")
        n = self.headers.get("Content-Length", "")
        if not n.isdecimal() or not 1 <= int(n) <= 257 * 1024 * 1024 + 4:
            return self.reply(413)
        if not gate.acquire(False):
            return self.reply(429)
        try:
            cmd = (
                [sys.executable, "-I", "-B", "-X", "utf8", str(base / "worker.py")]
                if name == "api/studio"
                else [str(base.parent / "SquirrelPDF.exe"), "--transform"]
            )
            p = subprocess.run(
                cmd,
                input=self.rfile.read(int(n)),
                capture_output=True,
                timeout=1800,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
            if p.returncode:
                return self.reply(
                    400,
                    p.stderr.splitlines()[-1][:250]
                    if p.stderr
                    else b"Operation failed.",
                )
            self.reply(200, p.stdout)
        except Exception:
            self.reply(500, b"Operation failed.")
        finally:
            gate.release()


if __name__ == "__main__":
    with ThreadingHTTPServer(("127.0.0.1", 0), Session) as server:
        server.timeout = 2
        host = "127.0.0.1:" + str(server.server_port)
        url = (
            "http://"
            + host
            + prefix
            + "#"
            + (os.getenv("SQUIRREL_LANG") if os.getenv("SQUIRREL_LANG") in ("fa","zh","ru","hi","de","fr","es","ar") else "en")
            + ("-light" if os.getenv("SQUIRREL_THEME") == "light" else "-dark")
        )
        if os.name == "nt":
            os.startfile(url)
        else:
            print(url, flush=True)
        while time.monotonic() - last < 180:
            server.handle_request()
