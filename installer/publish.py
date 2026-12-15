"""Optional release signing using a publisher's code-signing certificate on Windows."""

import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
folder = root / "installer"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--thumbprint",
        required=True,
        help="Current user signing certificate SHA-1 thumbprint",
    )
    parser.add_argument(
        "--timestamp", required=True, help="Publisher approved HTTPS RFC 3161 service"
    )
    args = parser.parse_args()
    thumb = args.thumbprint.replace(" ", "")
    if not re.fullmatch("[A-Fa-f0-9]{40}", thumb) or not re.fullmatch(
        r"https://[A-Za-z0-9./:_-]+", args.timestamp
    ):
        parser.error(
            "Provide a certificate identifier and an HTTPS timestamp service URL"
        )
    if os.name != "nt" or not all(shutil.which(x) for x in ("signtool", "makensis")):
        parser.error("Use a Windows SDK developer prompt with SignTool and NSIS")
    target = root / "target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe"
    output = root.parent / "Squirrel-PDF-0.8.1-Setup-x64-signed.exe"
    if not target.is_file() or not (root.parent / "runtime" / "python.exe").is_file():
        raise SystemExit("Build Squirrel PDF and stage the Studio runtime first.")
    if output.exists():
        raise SystemExit("Move the previous signed installer first.")

    def call(*cmd):
        subprocess.run(cmd, cwd=root, check=True)

    def verify(file):
        call("signtool", "verify", "/pa", "/tw", "/v", file)

    call(sys.executable, folder / "manifest.py")
    sign = [
        "signtool",
        "sign",
        "/sha1",
        thumb,
        "/fd",
        "SHA256",
        "/tr",
        args.timestamp,
        "/td",
        "SHA256",
    ]
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        signed = Path(temp) / "SquirrelPDF.exe"
        shutil.copyfile(target, signed)
        call(*sign, signed)
        verify(signed)
        script = (folder / "setup.nsi").read_text(encoding="utf-8")
        script = script.replace(
            "../target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe",
            signed.relative_to(folder).as_posix(),
        )
        candidate = Path(temp) / output.name
        script = script.replace(
            'OutFile "../../Squirrel-PDF-0.8.1-Setup-x64.exe"',
            'OutFile "' + candidate.relative_to(folder).as_posix() + '"',
        )
        if signed.relative_to(folder).as_posix() not in script or output.name not in script:
            raise SystemExit("Unexpected NSIS paths. Check the release version.")
        # NSIS calls the hook with the generated uninstaller before packaging.
        batch = Path(temp) / "sign-uninstaller.cmd"
        batch.write_text(
            "@echo off\n" + " ".join(sign) + ' "%~1"\n'
            + "if errorlevel 1 exit /b 1\n"
            + 'signtool verify /pa /tw /v "%~1"\nexit /b %errorlevel%\n',
            encoding="ascii",
        )
        hook = f"""!uninstfinalize 'cmd /d /c {batch.relative_to(folder)} "%1"' = 0\n"""
        with tempfile.NamedTemporaryFile(
            mode="w", dir=folder, suffix=".nsi", encoding="utf-8-sig", delete=False
        ) as f:
            f.write(hook + script)
        try:
            call("makensis", f.name)
            call(*sign, candidate)
            verify(candidate)
            candidate.rename(output)
        finally:
            Path(f.name).unlink(missing_ok=True)


if __name__ == "__main__":
    main()
