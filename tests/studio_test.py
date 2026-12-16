"""Integration with a second PDF reader. Does not use real identity credentials."""

import os, sys, struct, json, subprocess, io, zipfile, datetime as dt
from pathlib import Path
from roundtrip import sample, read
from PIL import Image
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.serialization import pkcs12
from cryptography.hazmat.primitives.asymmetric import rsa
from cryptography.x509.oid import NameOID


def call(op, *parts, fail=False, **params):
    h = json.dumps(dict(op=op, sizes=[len(b) for b in parts], **params)).encode()
    p = subprocess.run(
        [sys.executable, "-B", "studio/worker.py"],
        input=struct.pack("<I", len(h)) + h + b"".join(parts),
        capture_output=True,
        timeout=60,
    )
    if fail:
        assert p.returncode != 0 and not p.stdout
        return
    assert p.returncode == 0, (op, p.stderr[-500:])
    return p.stdout


if __name__ == "__main__":
    data = sample(3)
    objs = json.loads(call("objects", data, page=1))
    assert objs[0]["text"] == "Squirrel Reader 1"
    edit = read(
        call(
            "replaceText", data, page=1, index=0, font="Serif", size=22, text="Revised"
        )
    )
    assert "Revised" in edit[0].get_text() and "Reader" not in edit[0].get_text()
    assert any("Serif" in x[3] for x in edit[0].get_fonts())
    doc = read(data)

    def img(c):
        out = io.BytesIO()
        Image.new("RGB", (90, 90), c).save(out, "PNG")
        return out.getvalue()

    doc[0].insert_image((200, 200, 290, 290), stream=img("red"))
    src = doc.tobytes()
    i = next(
        x["index"]
        for x in json.loads(call("objects", src, page=1))
        if x["kind"] == "image"
    )
    res = read(call("replaceImage", src, img("blue"), page=1, index=i))
    assert res[0].get_pixmap().pixel(240, 240) == (0, 0, 255)
    for which in ["text", "multi", "check"]:
        page = read(
            call(
                "field",
                data,
                name="Name",
                page=1,
                rect=[0.1, 0.4, 0.6, 0.5],
                kind=which,
            )
        )
        field = next(page[0].widgets())
        assert field.field_name == "Name" and field.field_type_string == (
            "CheckBox" if which == "check" else "Text"
        )
    print("Text, font, image and fields OK")
    book = call("portfolio", data, data, names=["نمونه.pdf"])
    names = json.loads(call("listFiles", book))
    assert len(names) == 1 and call("getFile", book, name=names[0]) == data
    assert read(call("repair", data[:-5]))[0].get_text()
    assert (
        json.loads(call("compareAll", data, sample(2), threshold=20))[-1][1]
        == "removed"
    )
    assert json.loads(call("compareAll", data, src, threshold=20))[0][1] == "visual"
    for k, file in [
        ("xlsx", "xl/worksheets/sheet3.xml"),
        ("pptx", "ppt/slides/slide3.xml"),
        ("wordLayout", "word/document.xml"),
    ]:
        office = call(k, data)
        z = zipfile.ZipFile(io.BytesIO(office))
        assert file in z.namelist() and z.testzip() is None
        if k == "xlsx":
            assert b"Squirrel Reader" in z.read("xl/sharedStrings.xml")
    assert len(read(call("importDocx", office))) > 0
    from docx import Document

    d = Document()
    d.add_paragraph("Hello world")
    out = io.BytesIO()
    d.save(out)
    assert "Hello world" in read(call("importDocx", out.getvalue()))[0].get_text()
    text = read(call("html", b"<h1>Page one</h1><script>hidden</script>"))[0].get_text()
    assert "Page one" in text and "hidden" not in text
    assert (
        len(
            zipfile.ZipFile(
                io.BytesIO(call("batch", data, data, method="xlsx"))
            ).namelist()
        )
        == 2
    )
    a = read(call("pdfa", data))
    assert "pdfaid:" in a.get_xml_metadata() and len(a) == 3
    if os.environ.get("TEST_CMYK"):
        x = call("pdfx", data, Path(os.environ["TEST_CMYK"]).read_bytes())
        assert b"GTS_PDFXVersion" in x and len(read(x)) == 3
    print(
        "Repair, page comparison, portfolio, Office, HTML, batch and profile outputs OK"
    )
    key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    name = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "Ephemeral test")])
    now = dt.datetime.now(dt.timezone.utc)
    cert = (
        x509.CertificateBuilder()
        .subject_name(name)
        .issuer_name(name)
        .public_key(key.public_key())
        .serial_number(10001)
        .not_valid_before(now - dt.timedelta(days=1))
        .not_valid_after(now + dt.timedelta(days=1))
        .add_extension(
            x509.KeyUsage(True, True, False, False, False, False, False, False, False),
            True,
        )
        .sign(key, hashes.SHA256())
    )
    keydata = pkcs12.serialize_key_and_certificates(
        b"test", key, cert, None, serialization.BestAvailableEncryption(b"sample")
    )
    call("signPfx", data, keydata, fail=True, **{"pass": "wrong"})
    signed = call("signPfx", data, keydata, **{"pass": "sample"})
    check = json.loads(call("verify", signed))[0]
    print(check)
    assert (
        check["integrity"]
        and not check["trusted"]
        and check["coverage"] == "ENTIRE_FILE"
    )
    tamper = signed.replace(b"Welcome", b"Changed", 1)
    if tamper == signed:
        tamper = signed[:7] + b"6" + signed[8:]
    assert tamper != signed and not json.loads(call("verify", tamper))[0]["integrity"]
    call("translate", b"Do not transmit", fail=True, to="en", consent=False)
    print(
        "Signature integrity, untrusted certificate, tampering and translation consent OK"
    )
