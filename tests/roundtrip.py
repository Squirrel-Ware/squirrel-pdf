"""Integration checks with PyMuPDF as an independent reader. Run after cargo build on Linux."""

from pathlib import Path
import fitz, json, subprocess, struct


def run(op, *parts, **opts):
    header = json.dumps(dict(op=op, sizes=list(map(len, parts)), **opts)).encode()
    return subprocess.run(
        ["target/debug/squirrel-pdf"],
        input=struct.pack("<I", len(header)) + header + b"".join(parts),
        capture_output=True,
        check=True,
    ).stdout


def read(data):
    return fitz.open(stream=data, filetype="pdf")


def sample(n):
    d = fitz.open()
    for i in range(n):
        p = d.new_page(width=520, height=640)
        p.insert_text((55, 110), f"Squirrel Reader {i + 1}", fontsize=32)
        p.insert_text((55, 180), "Test file for search and annotations.", fontsize=20)
        p.draw_rect((55, 220, 455, 350), color=(0, 0.4, 0.4), fill=(0.8, 0.95, 0.93))
    d.set_toc([[1, "Welcome", 1]])
    return d.tobytes()


if __name__ == "__main__":
    data = sample(3)
    p = read(run("assemble", data, order="3,1", rotation=90))
    assert (
        len(p) == 2
        and p[0].rotation == 90
        and "Reader 3" in p[0].get_text()
        and "Reader 1" in p[1].get_text()
    )
    m = read(run("assemble", data, sample(2)))
    assert len(m) == 5 and "Reader 2" in m[-1].get_text()
    md = read(run("metadata", data, title="Squirrel PDF"))
    assert md.metadata["title"] == "Squirrel PDF"
    im = read(data)[0].get_pixmap().tobytes("jpeg")
    photo = read(run("images", im, im, dimensions=[(520, 640)] * 2))
    assert len(photo) == 2 and len(photo[0].get_images()) == 1
    assert len(photo[0].get_pixmap().samples) > 10000
    z = read(run("protect", data, password="Hello2026"))
    assert (
        z.needs_pass
        and not z.authenticate("wrong")
        and z.authenticate("Hello2026")
        and "Reader 2" in z[1].get_text()
    )
    print("Reorder, rotation, merge, metadata, JPEG, protection OK")
    import zipfile, io, xml.etree.ElementTree as ET

    files = zipfile.ZipFile(io.BytesIO(run("split", data)))
    assert len(files.namelist()) == 3
    for i, name in enumerate(files.namelist()):
        part = read(files.read(name))
        assert len(part) == 1 and f"Reader {i + 1}" in part[0].get_text()
    word = zipfile.ZipFile(io.BytesIO(run("docx", "تست <Squirrel PDF> & سند\fHello".encode())))
    xml = ET.fromstring(word.read("word/document.xml"))
    assert "".join(xml.itertext()) == "تست <Squirrel PDF> & سندHello"
    raw = read(data)
    raw[0].insert_text((10, 430), "Text " * 1200, fontsize=9)
    large = raw.tobytes(deflate=False, expand=True)
    opt = run("compress", large)
    assert len(opt) < len(large) and len(read(opt)) == 3
    print("Split, Word XML, compression OK")
    cropped = read(run("crop", data, margin=10))
    assert round(cropped[0].rect.width) == 416
    numbered = read(run("numbers", data))
    assert (
        numbered[2].get_text().strip().endswith("3")
        and "Squirrel Reader" in numbered[2].get_text()
    )
    stamped = read(run("watermark", data, bytes([45]) * 240000))
    assert len(stamped[0].get_images()) == 1 and "Squirrel Reader" in stamped[0].get_text()
    assert stamped[0].get_pixmap().samples != read(data)[0].get_pixmap().samples
    print("Crop, page numbers and watermark passed")
    edited = read(run("assemble", data, order="3,1", turns=[270, 0, 90]))
    assert [page.rotation for page in edited] == [90, 270]
    assert "Reader 3" in edited[0].get_text()
    photo = read(run("images", im, dimensions=[(520, 640)], points=[(260, 320)]))
    assert photo[0].rect.width == 260 and not photo[0].get_text()
    png = read(data)[0].get_pixmap().tobytes()
    pngs = zipfile.ZipFile(io.BytesIO(run("pngzip", png, png, indices=[3, 1])))
    assert pngs.namelist() == ["001-page-003.png", "002-page-001.png"]
    assert pngs.read(pngs.namelist()[0]) == png
    for op, src, kw in [
        ("assemble", data, dict(turns=[90, 45, 0])),
        ("assemble", data, dict(turns=[0])),
        ("images", im, dict(dimensions=[(520, 640)], points=[(-1, 500)])),
        ("pngzip", data, dict(indices=[1])),
    ]:
        try:
            run(op, src, **kw)
        except subprocess.CalledProcessError:
            pass
        else:
            raise AssertionError(op)
    print("Individual rotation, image geometry, PNG ZIP and invalid requests OK")
