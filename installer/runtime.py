"""Stage the isolated CPython x64 distribution and pinned Windows wheels."""

import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

HERE = Path(__file__).resolve().parent
TARGET = HERE.parents[1] / "runtime"
URL = "https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip"
DIGEST = "4acbed6dd1c744b0376e3b1cf57ce906f9dc9e95e68824584c8099a63025a3c3"


def stage():
    if TARGET.exists():
        raise SystemExit(
            f"Move the previous staging folder before rebuilding: {TARGET}"
        )
    with tempfile.TemporaryDirectory(dir=TARGET.parent) as tmp:
        folder = Path(tmp)
        emb = folder / "python.zip"
        urllib.request.urlretrieve(URL, emb)
        if hashlib.sha256(emb.read_bytes()).hexdigest() != DIGEST:
            raise SystemExit("Unexpected CPython archive digest")
        dest = folder / "runtime"
        with zipfile.ZipFile(emb) as bundle:
            bundle.extractall(dest)
        (dest / "python312._pth").write_bytes(b"python312.zip\n.\npackages\n")
        packages = dest / "packages"
        subprocess.run(
            [
                sys.executable,
                "-m",
                "pip",
                "install",
                "--no-deps",
                "--no-compile",
                "--only-binary=:all:",
                "--platform",
                "win_amd64",
                "--python-version",
                "312",
                "--abi",
                "cp312",
                "--implementation",
                "cp",
                "--target",
                str(packages),
                "--require-hashes",
                "-r",
                str(HERE / "requirements-win.lock"),
            ],
            check=True,
        )
        for directory in ("bin", "Scripts"):
            if (packages / directory).is_dir():
                shutil.rmtree(packages / directory)
        for file in packages.glob("*.dist-info/direct_url.json"):
            file.unlink()
        dest.rename(TARGET)
    print("Runtime staged in", TARGET)


if __name__ == "__main__":
    stage()
