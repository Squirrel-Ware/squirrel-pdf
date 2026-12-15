"""Inspect a cross-built release binary with Python 3 and GNU objdump."""

from pathlib import Path
import gzip
import hashlib
import re
import struct
import subprocess
import sys
import tomllib

path = (
    Path(sys.argv[1])
    if len(sys.argv) > 1
    else Path("target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe")
)
payload = path.read_bytes()
assert payload[:2] == b"MZ"
offset = struct.unpack_from("<I", payload, 60)[0]
assert payload[offset : offset + 6] == b"PE\x00\x00\x64\x86"
assert struct.unpack_from("<H", payload, offset + 24 + 68)[0] == 2
version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
for text in [version, "Squirrel PDF Reader", "SquirrelPDF.exe", "Squirrel-Ware"]:
    assert text.encode("utf-16le") in payload, text
files = [p for p in Path("ui").rglob("*") if p.is_file()]
assert all(p.read_bytes() in payload for p in files)
assert (
    gzip.decompress(Path("ui/notices.txt.gz").read_bytes())
    == Path("THIRD-PARTY-NOTICES.txt").read_bytes()
)
headers = subprocess.check_output(["objdump", "-p", path], text=True, errors="ignore")
dlls = re.findall(r"DLL Name: (\S+)", headers)
assert dlls and not any(
    re.match(
        "(?i)(vcruntime|msvcp|webview2loader|pdfium|libgcc|libstdc|libwinpthread)", name
    )
    for name in dlls
)
print("Windows x64 GUI", version, len(payload), "bytes")
print(len(files), "embedded assets and notice archive verified")
print("Imports", ", ".join(dlls))
print("SHA256", hashlib.sha256(payload).hexdigest())
