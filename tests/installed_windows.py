"""Non-destructive checks using the installed isolated Windows Studio runtime."""

from pathlib import Path
import json
import os
import struct
import subprocess
import sys
import winreg
import zipfile
import io


def registered(key, name=""):
    with winreg.OpenKey(
        winreg.HKEY_CURRENT_USER, key, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY
    ) as k:
        return winreg.QueryValueEx(k, name)[0]


def run():
    base = Path(os.environ["LOCALAPPDATA"]) / "Programs" / "Squirrel PDF"
    app = base / "SquirrelPDF.exe"
    studio = base / "Studio"
    assert Path(sys.executable).resolve() == (studio / "python.exe").resolve()
    assert app.is_file() and (base / "Uninstall.exe").is_file()
    cap = registered(r"Software\RegisteredApplications", "Squirrel PDF")
    prog = registered(cap + r"\FileAssociations", ".pdf")
    assert prog == "SquirrelPDF.Document"
    assert (
        registered("Software\\Classes\\" + prog + r"\shell\open\command")
        == f'"{app}" "%1"'
    )
    assert (
        registered(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\SquirrelPDF",
            "DisplayVersion",
        )
        == "0.8.1"
    )
    print("Application and registration OK")
    guide = (base / "Guide-FA.pdf").read_bytes()

    def probe(op, payload, expected, **opts):
        config = json.dumps(dict(op=op, sizes=[len(payload)], **opts)).encode()
        cmd = (
            [sys.executable, "-I", "-B", "-X", "utf8", studio / "worker.py"]
            if op != "assemble"
            else [app, "--transform"]
        )
        r = subprocess.run(
            cmd,
            input=struct.pack("<I", len(config)) + config + payload,
            capture_output=True,
            timeout=150,
        )
        assert r.returncode == 0 and r.stdout.startswith(expected), (
            op,
            r.stderr[-200:],
        )
        if expected == b"PK":
            assert zipfile.ZipFile(io.BytesIO(r.stdout)).testzip() is None
        print(op, len(r.stdout), "bytes")
        return r.stdout

    first = probe("assemble", guide, b"%PDF-", order="1")
    probe("objects", first, b"[", page=1)
    probe("verify", first, b"[")
    for action in ("repair", "pdfa"):
        probe(action, first, b"%PDF-")
    for action in ("xlsx", "wordLayout", "pptx"):
        probe(action, first, b"PK")
    probe("html", b"<p>Hello</p>", b"%PDF-")
    print("Installed runtime tests passed")


if __name__ == "__main__":
    run()
