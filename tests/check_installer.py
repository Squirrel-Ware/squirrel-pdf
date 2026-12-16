"""Static check for the solid NSIS 3 setup, payload and uninstall manifest."""

import hashlib
import lzma
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import zlib

setup = Path("../Squirrel-PDF-0.9.0-Setup-x64.exe")
exe = setup.read_bytes()
assert exe[:2] == b"MZ" and b"asInvoker" in exe
assert zlib.crc32(exe[512:-4]) == int.from_bytes(exe[-4:], "little")
signature = b"\xef\xbe\xad\xdeNullsoftInst"
start = exe.index(signature) - 4
length, total = struct.unpack_from("<II", exe, start + 20)
assert start + total == len(exe)


def unpack(stream):
    assert stream[0] == 0x5D
    return lzma.LZMADecompressor(
        format=lzma.FORMAT_RAW,
        filters=[
            {
                "id": lzma.FILTER_LZMA1,
                "dict_size": int.from_bytes(stream[1:5], "little"),
            }
        ],
    ).decompress(stream[5:])


raw = unpack(exe[start + 28 : -4])
assert int.from_bytes(raw[:4], "little") == length
header = raw[4 : 4 + length]
for key in [
    "Software\\RegisteredApplications",
    "SquirrelPDF.Document",
    ".pdf",
    "Uninstall.exe",
    "ms-settings:defaultapps?registeredAppUser=Squirrel%20PDF",
    "Squirrel PDF.lnk",
    "Squirrel PDF Browser Editor.lnk",
    "Choose Squirrel PDF",
    "پیش‌فرض",
    "启动 Squirrel PDF",
    "Запустить Squirrel PDF",
    "Squirrel PDF शुरू करें",
    "Squirrel PDF starten",
    "Lancer Squirrel PDF",
    "Iniciar Squirrel PDF",
    "تشغيل Squirrel PDF",

    "0.9.0",
]:
    assert key.encode("utf-16le") in header, key
assert "UserChoice".encode("utf-16le") not in header
u = raw.index(signature) - 4
unheader = unpack(raw[u + 28 :])
n = int.from_bytes(unheader[:4], "little")
unheader = unheader[4 : 4 + n]
assert "Software\\RegisteredApplications".encode("utf-16le") in unheader
assert "UserChoice".encode("utf-16le") not in unheader
print(
    "Installer CRC, nine installer languages, registration, default-apps links and uninstaller header OK"
)
expected = {
    Path(name): Path(name)
    for name in ["LICENSE", "README-FA.txt", "Guide-FA.pdf", "THIRD-PARTY-NOTICES.txt"]
}
expected[Path("SquirrelPDF.exe")] = Path("target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe")
for path, prefix in [
    (Path("../runtime"), "Studio"),
    (Path("ui"), "Studio/web"),
    (Path("studio"), "Studio"),
]:
    for file in path.rglob("*"):
        if not file.is_file() or "__pycache__" in file.parts:
            continue
        if path.name == "studio" and file.suffix not in (".py", ".ttf", ".txt"):
            continue
        expected[Path(prefix) / file.relative_to(path)] = file
manifest = Path("installer/remove-generated.nsh").read_text(encoding="utf-8-sig")
records = {
    Path(s.split("\\", 1)[1][:-1].replace("\\", "/"))
    for s in manifest.splitlines()
    if s.startswith("Delete ")
}
assert {f for f in expected if f.parts[0] == "Studio"} == records
assert all(str(f).replace("/", "\\").encode("utf-16le") in unheader for f in records)
assert "RMDir /r" not in Path("installer/setup.nsi").read_text(encoding="utf-8")
with tempfile.TemporaryDirectory() as temp:
    folder = Path(temp)
    seven = os.environ.get("SEVENZIP", "7z")
    for args in [["t"], ["x", "-y", "-o" + str(folder)]]:
        subprocess.run([seven, *args, setup], stdout=subprocess.DEVNULL, check=True)
    actual = {
        f.relative_to(folder)
        for f in folder.rglob("*")
        if f.is_file() and "$PLUGINSDIR" not in f.parts and f.name != "Uninstall.exe"
    }
    assert actual == expected.keys(), (
        actual - expected.keys(),
        expected.keys() - actual,
    )
    for name, file in expected.items():
        assert file.read_bytes() == (folder / name).read_bytes(), name
print(
    len(expected),
    "installed files matched byte-for-byte, including",
    len(records),
    "Studio files in the removal manifest.",
)
print("Setup size", len(exe), "SHA256", hashlib.sha256(exe).hexdigest())
