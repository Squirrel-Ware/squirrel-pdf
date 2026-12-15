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
URL = "https://www.python.org/ftp/python/3.13.17/python-3.13.17-embed-amd64.zip"
DIGEST = "9e35319bffedab8b36ad44d8f377cb4f1733bcec257a0b6d04d94f01486ddb38"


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
        (dest / "python313._pth").write_bytes(b"python313.zip\n.\npackages\n")
        packages = dest / "packages"
        wheel = HERE.parent / "third_party" / "wheels" / "pikepdf-10.18.4-cp313-cp313-win_amd64.whl"
        if hashlib.sha256(wheel.read_bytes()).hexdigest() != "e32cbe1d92798a2ec08aa4c1b5a2e5d68cf340200652ca845f529e681b03ed22":
            raise SystemExit("Unexpected patched pikepdf digest")
        requirements = folder / "requirements-win.lock"
        locked = (HERE / "requirements-win.lock").read_text(encoding="utf-8")
        original = "pikepdf==10.18.4 --hash=sha256:e32cbe1d92798a2ec08aa4c1b5a2e5d68cf340200652ca845f529e681b03ed22"
        assert locked.count(original) == 1
        replacement = f"pikepdf @ {wheel.as_uri()} --hash=sha256:e32cbe1d92798a2ec08aa4c1b5a2e5d68cf340200652ca845f529e681b03ed22"
        requirements.write_text(locked.replace(original, replacement), encoding="utf-8")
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
                "313",
                "--abi",
                "cp313",
                "--implementation",
                "cp",
                "--target",
                str(packages),
                "--require-hashes",
                "-r",
                str(requirements),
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
