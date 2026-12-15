from pathlib import Path

src = Path(__file__).resolve().parents[1]
paths = [(src.parent / "runtime", ""), (src / "ui", "web"), (src / "studio", "")]
dest = set()
for folder, prefix in paths:
    for f in folder.rglob("*"):
        if (
            f.is_file()
            and "__pycache__" not in f.parts
            and (folder.name != "studio" or f.suffix in (".py", ".ttf", ".txt"))
        ):
            dest.add(Path("Studio") / prefix / f.relative_to(folder))
dirs = set(p for f in dest for p in f.parents if p != Path("."))


def nsi(p):
    return str(p).replace("/", "\\").replace("$", "$$")


with (src / "installer/remove-generated.nsh").open("w", encoding="utf-8-sig") as file:
    for p in sorted(dest):
        print('Delete "$INSTDIR\\' + nsi(p) + '"', file=file)
    for p in sorted(dirs, reverse=True):
        print('RMDir "$INSTDIR\\' + nsi(p) + '"', file=file)
