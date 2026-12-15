"""Verify the bundled, unchanged source distributions without extracting or running them."""
import hashlib
from pathlib import Path
import tarfile

root = Path(__file__).resolve().parents[1] / "third_party"
seen = set()
for line in (root / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
    digest, filename = line.split(maxsplit=1)
    item = (root / filename).resolve()
    if item.parent != root / "sources" or item in seen:
        raise SystemExit("Unexpected source path")
    seen.add(item)
    if hashlib.sha256(item.read_bytes()).hexdigest() != digest:
        raise SystemExit(f"Source digest mismatch for {item.name}")
    with tarfile.open(item) as bundle:
        if not any(n.endswith("/PKG-INFO") for n in bundle.getnames()):
            raise SystemExit(f"Missing package metadata for {item.name}")
    print(item.name, "OK")
if len(seen) != 3 or seen != set((root / "sources").glob("*.tar.gz")):
    raise SystemExit("Missing or unexpected archive")
