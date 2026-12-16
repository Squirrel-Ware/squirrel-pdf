"""One local operation per process. Accept binary data on stdin, never a path."""

import sys, json, struct, re, ctypes, math, zipfile, logging
from pathlib import Path
from io import BytesIO

HOME = Path(__file__).resolve().parent
LIMIT = 256 * 1024 * 1024
fonts = {"Sans": "DejaVuSans", "Serif": "DejaVuSerif", "Mono": "DejaVuSansMono"}


def require(condition, msg):
    if not condition:
        raise ValueError(msg)


def response(data):
    return json.dumps(data, ensure_ascii=False).encode()


def packet(raw):
    size = struct.unpack("<I", raw[:4])[0]
    require(
        size <= 1048576 and len(raw) <= LIMIT + size + 4,
        "Input exceeds the size limit.",
    )
    opts = json.loads(raw[4 : size + 4])
    pos = 4 + size
    parts = []
    require(1 <= len(opts["sizes"]) <= 500, "Select 1–500 files.")
    for n in opts.pop("sizes"):
        require(
            type(n) == int and n > 0 and pos + n <= len(raw), "Incomplete document."
        )
        parts.append(raw[pos : pos + n])
        pos += n
    require(pos == len(raw), "Unexpected input.")
    return opts, parts


def shape(value):
    if re.search("[\u0600-\u06ff]", value):
        import arabic_reshaper
        from bidi.algorithm import get_display

        return get_display(arabic_reshaper.reshape(value))
    return value


def opened(src, recover=False):
    import pikepdf as q

    d = q.Pdf.open(BytesIO(src), attempt_recovery=recover)
    require(not d.is_encrypted, "Encrypted input is unsupported here.")
    require(len(d.pages), "No pages found.")
    return d


def packed(d, **options):
    out = BytesIO()
    d.save(out, **options)
    return out.getvalue()


def doc(src):
    import pypdfium2 as p

    d = p.PdfDocument(src)
    require(
        p.raw.FPDF_GetSecurityHandlerRevision(d) == -1,
        "Encrypted input is unsupported here.",
    )
    d.init_forms()
    return d


def raster(page, scale=2):
    w, h = page.get_size()
    require(w > 0 and h > 0 and math.isfinite(w + h), "Invalid page size.")
    bmp = page.render(
        scale=min(scale, 4800 / max(w, h), math.sqrt(14000000 / (w * h))),
        draw_annots=True,
    )
    try:
        return bmp.to_pil().convert("RGB")
    finally:
        bmp.close()


def picture(data):
    from PIL import Image

    image = Image.open(BytesIO(data), formats=["JPEG", "PNG"])
    require(image.width * image.height <= 24000000, "Image exceeds 24 MP.")
    return image.convert("RGB")


def objects(src, o, extra):
    import pypdfium2 as p, pypdfium2.raw as r

    d = doc(src)
    pg = d[int(o["page"]) - 1]
    tp = pg.get_textpage()
    items = list(
        pg.get_objects(
            filter=[r.FPDF_PAGEOBJ_TEXT, r.FPDF_PAGEOBJ_IMAGE], max_depth=1, textpage=tp
        )
    )
    if o["op"] == "objects":
        result = []
        for i, v in enumerate(items):
            if v.level:
                continue
            a, b, c, e = v.get_bounds()
            row = dict(index=i, box=[round(z, 1) for z in [a, b, c, e]])
            if v.type == r.FPDF_PAGEOBJ_TEXT:
                try:
                    row.update(
                        text=v.extract(), size=round(v.get_font_size(), 2), kind="text"
                    )
                except Exception:
                    continue
            else:
                row.update(kind="image")
            result.append(row)
        return response(result)
    old = items[int(o["index"])]
    require(not old.level, "Nested object.")
    mat = old.get_matrix()
    tp.close()
    if o["op"] == "replaceText":
        require(old.type == r.FPDF_PAGEOBJ_TEXT, "Select a text object.")
        value = shape(o["text"])
        require(0 < len(value) <= 4096, "Enter a short text run.")
        size = float(o["size"])
        require(0.1 <= size <= 1000, "Invalid font size.")
        chosen = o["font"]
        if chosen == "Original":
            font = r.FPDFTextObj_GetFont(old)
            require(bool(font), "Font unavailable.")
        else:
            buf = (HOME / (fonts[chosen] + ".ttf")).read_bytes()
            data = (ctypes.c_ubyte * len(buf)).from_buffer_copy(buf)
            font = r.FPDFText_LoadFont(d, data, len(buf), r.FPDF_FONT_TRUETYPE, 1)
        require(bool(font), "Could not load font.")
        handle = r.FPDFPageObj_CreateTextObj(d, font, size)
        require(bool(handle), "Cannot create text.")
        obj = p.PdfObject(handle, pdf=d)
        encoded = value.encode("utf-16-le") + b"\0\0"
        require(
            r.FPDFText_SetText(
                obj, (r.FPDF_WCHAR * (len(encoded) // 2)).from_buffer_copy(encoded)
            ),
            "Could not set text.",
        )
        rgba = [ctypes.c_uint() for _ in range(4)]
        if r.FPDFPageObj_GetFillColor(old, *map(ctypes.byref, rgba)):
            r.FPDFPageObj_SetFillColor(obj, *(x.value for x in rgba))
    else:
        require(old.type == r.FPDF_PAGEOBJ_IMAGE, "Select an image object.")
        obj = p.PdfImage.new(d)
        bmp = p.PdfBitmap.from_pil(picture(extra[0]))
        obj.set_bitmap(bmp)
    obj.set_matrix(mat)
    pg.remove_obj(old)
    pg.insert_obj(obj)
    pg.gen_content()
    out = BytesIO()
    d.save(out)
    result = out.getvalue()
    if o["op"] == "replaceText" and value.isascii():
        check = doc(result)
        t = check[int(o["page"]) - 1].get_textpage().get_text_range()
        require(
            re.sub(r"\s", "", value) in re.sub(r"\s", "", t),
            "Missing glyphs. Try Sans instead.",
        )
    return result


def widget(src, o):
    import pikepdf as q
    from pikepdf import Dictionary as D, Name as N, Array as A, String as S

    d = opened(src)
    page = d.pages[int(o["page"]) - 1]
    cat = d.Root
    require(int(page.get("/Rotate", 0)) % 360 == 0, "Use an unrotated page.")
    x, y, x2, y2 = map(float, page.cropbox)
    left, top, right, bottom = map(float, o["rect"])
    require(
        0 <= left < right <= 1 and 0 <= top < bottom <= 1,
        "Draw a field inside the page.",
    )
    w, h = x2 - x, y2 - y
    rect = [x + w * left, y2 - h * bottom, x + w * right, y2 - h * top]
    name = o["name"].strip()
    require(
        name and "." not in name and len(name) < 128,
        "Use a short field name without dots.",
    )
    if "/AcroForm" not in cat:
        cat.AcroForm = d.make_indirect(D(Fields=A()))
    form = cat.AcroForm
    require("/XFA" not in form, "XFA is unsupported.")
    require(
        not any(str(f.get("/T", "")) == name for f in form.Fields),
        "Use a unique field name.",
    )
    check = o["kind"] == "check"
    if "/DR" not in form:
        form.DR = D()
    if "/Font" not in form.DR:
        form.DR.Font = D()
    form.DR.Font.SquirrelHelv = d.make_indirect(
        D(
            Type=N.Font,
            Subtype=N.Type1,
            BaseFont=N.Helvetica,
            Encoding=N.WinAnsiEncoding,
        )
    )
    field = D(
        Type=N.Annot,
        Subtype=N.Widget,
        FT=N.Btn if check else N.Tx,
        Rect=A(rect),
        P=page.obj,
        T=S(name),
        F=4,
        BS=D(W=1),
        MK=D(BC=A([0, 0.42, 0.38]), BG=A([1, 1, 1])),
    )

    def appearance(mark):
        st = d.make_stream(
            b"1 g 0 0 20 20 re f 0 .42 .38 RG 1 1 18 18 re S "
            + (b"2 w 4 10 m 8 5 l 16 15 l S" if mark else b"")
        )
        st.Type = N.XObject
        st.Subtype = N.Form
        st.BBox = A([0, 0, 20, 20])
        st.Resources = D()
        return st

    if check:
        field.V = N.Off
        field.AS = N.Off
        field.AP = D(N=D(Off=appearance(False), Yes=appearance(True)))
    else:
        field.DA = S("/SquirrelHelv 0 Tf 0 g")
        field.V = S("")
        field.Ff = 4096 if o["kind"] == "multi" else 0
    ref = d.make_indirect(field)
    form.Fields.append(ref)
    if "/Annots" not in page.obj:
        page.obj.Annots = A()
    page.obj.Annots.append(ref)
    return packed(d)


def portfolio(parts, o):
    import pikepdf as q
    from pikepdf import Dictionary as D, Name as N

    d = opened(parts[0])
    d.Root.Collection = D(Type=N.Collection, View=N.D)
    for i, src in enumerate(parts[1:]):
        opened(src)
        name = re.sub(r"[/\\:\x00-\x1f]", "_", o["names"][i])[:180]
        name = f"{i + 1:03d}-" + name
        if not name.lower().endswith(".pdf"):
            name += ".pdf"
        require(name not in d.attachments, "Duplicate attachment.")
        d.attachments[name] = q.AttachedFileSpec(
            d, src, filename=name, mime_type="application/pdf"
        )
    return packed(d, min_version="1.7")


def signatures(src, o, extra):
    from pyhanko.pdf_utils.reader import PdfFileReader
    from pyhanko.sign import signers

    if o["op"] == "signPfx":
        from pyhanko.pdf_utils.incremental_writer import IncrementalPdfFileWriter

        signer = signers.SimpleSigner.load_pkcs12_data(
            extra[0], [], o["pass"].encode() or None
        )
        require(signer is not None, "Cannot unlock the signing certificate.")
        writer = IncrementalPdfFileWriter(BytesIO(src))
        import secrets

        info = signers.PdfSignatureMetadata(
            field_name="Squirrel_" + secrets.token_hex(5),
            reason=o.get("reason") or None,
            md_algorithm="sha256",
        )
        return signers.sign_pdf(writer, info, signer=signer).getvalue()
    from pyhanko.sign.validation import validate_pdf_signature
    from pyhanko_certvalidator import ValidationContext
    from asn1crypto.x509 import Certificate
    import ssl

    roots = [
        Certificate.load(x)
        for x in ssl.create_default_context().get_ca_certs(binary_form=True)
    ]
    vc = ValidationContext(
        trust_roots=roots, allow_fetching=False, revocation_mode="soft-fail"
    )
    rows = []
    for sig in PdfFileReader(BytesIO(src), strict=False).embedded_signatures:
        try:
            status = validate_pdf_signature(sig, signer_validation_context=vc)
            rows.append(
                dict(
                    name=sig.field_name,
                    subject=sig.signer_cert.subject.human_friendly,
                    integrity=status.intact and status.valid,
                    trusted=status.trusted,
                    coverage=status.coverage.name,
                    changes=str(status.modification_level),
                )
            )
        except Exception as e:
            rows.append(dict(name=sig.field_name, error=type(e).__name__))
    return response(rows)


def office(src, op):
    d = doc(src)
    out = BytesIO()
    if op == "xlsx":
        import xlsxwriter
        import pypdfium2.raw as r

        book = xlsxwriter.Workbook(
            out, dict(in_memory=True, strings_to_formulas=False, strings_to_urls=False)
        )
        head = book.add_format(
            {"bold": True, "bg_color": "#126657", "font_color": "#FFFFFF"}
        )
        for n in range(len(d)):
            page = d[n]
            tp = page.get_textpage()
            lines = []
            for obj in page.get_objects(filter=[r.FPDF_PAGEOBJ_TEXT], textpage=tp):
                s = obj.extract().strip()
                if not s:
                    continue
                l, b, x, t = obj.get_bounds()
                lines.append((-(t + b) / 2, l, s))
            sheet = book.add_worksheet(f"Page {n + 1}")
            sheet.freeze_panes(1, 0)
            sheet.set_column(0, 0, 9)
            sheet.set_column(1, 32, 28)
            sheet.write_row(0, 0, ["Row", "Extracted text"], head)
            y0 = None
            row = 0
            for y, x, s in sorted(lines):
                if y0 is None or y - y0 > 4:
                    row += 1
                    col = 1
                    y0 = y
                    sheet.write_number(row, 0, row)
                for cell in re.split(r"\t| {3,}", s):
                    require(
                        col < 16384 and row < 1048576 and len(cell) <= 32767,
                        "Excel cell or sheet limit exceeded.",
                    )
                    sheet.write_string(row, col, cell)
                    col += 1
            if row == 0:
                sheet.write_string(1, 1, "No text layer. Try OCR.")
            tp.close()
            page.close()
        book.close()
    else:
        if op == "pptx":
            from pptx import Presentation
            from pptx.util import Inches

            book = Presentation()
            book.slide_width = Inches(13.333)
            book.slide_height = Inches(7.5)
            if d[0].get_height() > d[0].get_width():
                book.slide_width, book.slide_height = (
                    book.slide_height,
                    book.slide_width,
                )
        else:
            from docx import Document
            from docx.enum.section import WD_SECTION
            from docx.shared import Pt

            book = Document()
        size = 0
        for i in range(len(d)):
            pg = d[i]
            w, h = pg.get_size()
            img = raster(pg)
            buf = BytesIO()
            img.save(buf, "JPEG", quality=94)
            size += buf.tell()
            buf.seek(0)
            require(size <= LIMIT, "Output exceeds 256 MiB. Extract a smaller range.")
            if op == "pptx":
                slide = book.slides.add_slide(book.slide_layouts[6])
                x, y = book.slide_width, book.slide_height
                k = min(x / w, y / h)
                a, b = int(w * k), int(h * k)
                slide.shapes.add_picture(buf, (x - a) // 2, (y - b) // 2, a, b)
                slide.notes_slide.notes_text_frame.text = (
                    pg.get_textpage().get_text_range()
                )
            else:
                section = (
                    book.add_section(WD_SECTION.NEW_PAGE) if i else book.sections[0]
                )
                k = min(1.0, 1550 / max(w, h))
                w, h = w * k, h * k
                section.page_width = Pt(w)
                section.page_height = Pt(h)
                section.left_margin = section.right_margin = section.top_margin = (
                    section.bottom_margin
                ) = Pt(0)
                section.header_distance = section.footer_distance = Pt(0)
                para = book.add_paragraph()
                para.paragraph_format.space_before = (
                    para.paragraph_format.space_after
                ) = Pt(0)
                para.paragraph_format.line_spacing = Pt(max(1, h - 2))
                para.add_run().add_picture(buf, width=Pt(w), height=Pt(max(1, h - 3)))
            pg.close()
        book.save(out)
    return out.getvalue()


def import_pdf(raw, op):
    from html.parser import HTMLParser
    from reportlab.pdfgen import canvas
    from reportlab.pdfbase.ttfonts import TTFont
    from reportlab.pdfbase import pdfmetrics
    from reportlab.lib.utils import simpleSplit, ImageReader

    items = []
    if op == "html":

        class Reader(HTMLParser):
            skip = 0
            line = ""
            size = 11

            def flush(self):
                if self.line.strip():
                    items.append((self.size, self.line.strip()))
                self.line = ""

            def handle_starttag(self, k, attrs):
                if k in ("script", "head", "style", "iframe", "object", "svg"):
                    self.skip += 1
                if self.skip:
                    return
                if k in (
                    "br",
                    "div",
                    "p",
                    "li",
                    "tr",
                    "h1",
                    "h2",
                    "h3",
                    "section",
                    "article",
                    "hr",
                ):
                    self.flush()
                    self.size = {"h1": 22, "h2": 17, "h3": 14}.get(k, 11)
                    if k == "li":
                        self.line = "• "
                if k in ("td", "th"):
                    self.line += "   "

            def handle_endtag(self, k):
                if k in ("script", "head", "style", "iframe", "object", "svg"):
                    self.skip = max(0, self.skip - 1)
                if not self.skip and k in (
                    "div",
                    "p",
                    "li",
                    "tr",
                    "h1",
                    "h2",
                    "h3",
                    "section",
                    "article",
                ):
                    self.flush()
                    self.size = 11

            def handle_data(self, s):
                if not self.skip:
                    self.line += re.sub(r"\s+", " ", s)

        r = Reader()
        r.feed(raw.decode("utf-8-sig"))
        r.close()
        r.flush()
    else:
        from lxml import etree as ET

        with zipfile.ZipFile(BytesIO(raw)) as z:
            require(
                sum(k.file_size for k in z.infolist()) <= LIMIT, "DOCX is too large."
            )

            def tree(path):
                return ET.fromstring(
                    z.read(path),
                    ET.XMLParser(
                        resolve_entities=False, no_network=True, load_dtd=False
                    ),
                )

            root = tree("word/document.xml")
            rels = (
                {
                    r.get("Id"): "word/" + r.get("Target")
                    for r in tree("word/_rels/document.xml.rels")
                    if r.get("TargetMode") != "External"
                    and r.get("Target", "").startswith("media/")
                }
                if "word/_rels/document.xml.rels" in z.namelist()
                else {}
            )
            for par in root.iter("{*}p"):
                style = par.find("./{*}pPr/{*}pStyle")
                sz = (
                    17
                    if style is not None and "heading" in str(style.attrib).lower()
                    else 11
                )
                s = "".join(
                    (v.text or "")
                    if v.tag.endswith("}t")
                    else "    "
                    if v.tag.endswith("}tab")
                    else "\n"
                    if v.tag.endswith("}br")
                    else ""
                    for v in par.iter()
                    if isinstance(v.tag, str)
                )
                if s.strip():
                    items.append((sz, s))
                for blip in par.iter("{*}blip"):
                    ref = next(
                        (v for k, v in blip.attrib.items() if k.endswith("}embed")),
                        None,
                    )
                    if ref in rels and rels[ref].lower().endswith(
                        (".jpg", ".jpeg", ".png")
                    ):
                        items.append((0, z.read(rels[ref])))
    require(items, "No readable paragraphs. Use a UTF-8 HTML or .docx file.")
    out = BytesIO()
    c = canvas.Canvas(out, pagesize=(595, 842))
    pdfmetrics.registerFont(TTFont("Squirrel PDF", str(HOME / "DejaVuSans.ttf")))
    y = 790
    for size, text in items:
        if size == 0:
            img = picture(text)
            k = min(490 / img.width, 410 / img.height, 1.0)
            h = k * img.height
            if y - h < 45:
                c.showPage()
                y = 790
            c.drawImage(ImageReader(img), 50, y - h, width=k * img.width, height=h)
            y -= h + 10
        else:
            for line in simpleSplit(text, "Squirrel PDF", size, 490):
                if y - size < 45:
                    c.showPage()
                    y = 790
                c.setFont("Squirrel PDF", size)
                if re.search("[\u0600-\u06ff]", line):
                    c.drawRightString(545, y, shape(line))
                else:
                    c.drawString(50, y, line)
                y -= size * 1.52
            y -= 6
    c.save()
    return out.getvalue()


def profile_pdf(src, op, extra):
    import pikepdf as q
    from pikepdf import Dictionary as D, Name as N, Array as A
    from PIL import ImageCms
    from datetime import datetime, timezone

    archive = op == "pdfa"
    inp = doc(src)
    out = q.Pdf.new()
    srgb = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB"))
    profile = srgb.tobytes() if archive else extra[0]
    require(len(profile) <= 16000000, "ICC file too large.")
    if not archive:
        dest = ImageCms.ImageCmsProfile(BytesIO(profile))
        require(
            dest.profile.xcolor_space == "CMYK" and dest.profile.device_class == "prtr",
            "Select a CMYK printer ICC profile.",
        )
        transform = ImageCms.buildTransformFromOpenProfiles(srgb, dest, "RGB", "CMYK")
    icc = out.make_stream(profile)
    icc.N = 3 if archive else 4
    intent = D(
        Type=N.OutputIntent,
        S=N.GTS_PDFA1 if archive else N.GTS_PDFX,
        OutputConditionIdentifier="sRGB" if archive else "Custom",
        Info="sRGB" if archive else ImageCms.getProfileName(dest).strip(),
        DestOutputProfile=icc,
    )
    out.Root.OutputIntents = A([out.make_indirect(intent)])
    count = 0
    for i in range(len(inp)):
        page = inp[i]
        w, h = page.get_size()
        image = raster(page, 2.5 if archive else 4)
        if not archive:
            image = ImageCms.applyTransform(image, transform)
        import zlib

        pixels = zlib.compress(image.tobytes(), 4)
        count += len(pixels)
        require(count <= LIMIT, "Images exceed 256 MiB. Extract a shorter range.")
        pg = out.add_blank_page(page_size=(w, h))
        photo = out.make_stream(pixels)
        photo.Filter = N.FlateDecode
        photo.Type = N.XObject
        photo.Subtype = N.Image
        photo.Width = image.width
        photo.Height = image.height
        photo.BitsPerComponent = 8
        photo.ColorSpace = N.DeviceRGB if archive else N.DeviceCMYK
        pg.Resources = D(XObject=D(FullPage=photo))
        pg.Contents = out.make_stream(
            f"q {w:.5f} 0 0 {h:.5f} 0 0 cm /FullPage Do Q".encode()
        )
        if not archive:
            pg.TrimBox = pg.MediaBox
        page.close()
    if archive:
        with out.open_metadata(set_pikepdf_as_editor=False) as meta:
            meta["pdfaid:part"] = "2"
            meta["pdfaid:conformance"] = "B"
    else:
        out.docinfo["/GTS_PDFXVersion"] = "PDF/X-1:2001"
        out.docinfo["/GTS_PDFXConformance"] = "PDF/X-1a:2001"
        out.docinfo["/Title"] = "Squirrel PDF print copy"
        out.docinfo["/Trapped"] = N("/False")
        now = datetime.now(timezone.utc).strftime("D:%Y%m%d%H%M%SZ")
        out.docinfo["/CreationDate"] = out.docinfo["/ModDate"] = now
    return packed(
        out, force_version="1.7" if archive else "1.3", fix_metadata_version=False
    )


def compare_all(a, b, threshold):
    from PIL import Image, ImageChops

    left, right = doc(a), doc(b)
    result = []
    require(0 <= threshold <= 255, "Bad tolerance.")
    for i in range(max(len(left), len(right))):
        if i >= len(left) or i >= len(right):
            result.append([i + 1, "added" if i >= len(left) else "removed", None])
            continue
        x, y = left[i], right[i]
        scale = min(1.5, 1600 / max(*x.get_size(), *y.get_size()))
        images = [raster(z, scale) for z in [x, y]]
        size = tuple(max(a, b) for a, b in zip(images[0].size, images[1].size))

        def pad(im):
            bg = Image.new("RGB", size, "white")
            bg.paste(im)
            return bg

        rgb = ImageChops.difference(*map(pad, images)).split()
        mask = ImageChops.lighter(rgb[0], ImageChops.lighter(rgb[1], rgb[2]))
        changed = sum(mask.histogram()[threshold + 1 :])
        t1 = x.get_textpage().get_text_range().split()
        t2 = y.get_textpage().get_text_range().split()
        status = (
            "text"
            if t1 != t2
            else "size"
            if x.get_size() != y.get_size()
            else "visual"
            if changed
            else "same"
        )
        result.append([i + 1, status, round(100 * changed / (size[0] * size[1]), 4)])
        x.close()
        y.close()
    return response(result)


def convert(parts, o):
    op = o["op"]
    src = parts[0]
    if op in ("objects", "replaceText", "replaceImage"):
        return objects(src, o, parts[1:])
    if op == "extractImages":
        import pikepdf
        out = BytesIO()
        seen = set()
        with opened(src) as pdf, zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
            for number, page in enumerate(pdf.pages, 1):
                for index, obj in enumerate(page.images.values(), 1):
                    if obj.objgen in seen:
                        continue
                    seen.add(obj.objgen)
                    require(0 < int(obj.Width)*int(obj.Height) <= 32000000, "Image too large")
                    stream = BytesIO()
                    ext = pikepdf.PdfImage(obj).extract_to(stream=stream)
                    require(re.fullmatch(r"\.[A-Za-z0-9]+", ext), "Unsupported image format")
                    archive.writestr(f"page-{number:04}-image-{index:03}{ext}", stream.getvalue())
                    require(out.tell() <= LIMIT, "Output exceeds size limit")
        require(seen, "No embedded page images found")
        return out.getvalue()
    if op == "translate":
        import requests

        require(
            o.get("consent") is True
            and o["to"] in ["fa", "en", "de", "fr", "ar", "es", "tr"]
            and len(src) <= 40000,
            "Check the translation request.",
        )
        headers = {"Ocp-Apim-Subscription-Key": o["key"]}
        if o.get("region"):
            headers["Ocp-Apim-Subscription-Region"] = o["region"]
        res = requests.post(
            "https://api.cognitive.microsofttranslator.com/translate",
            headers=headers,
            params={"api-version": "3.0", "to": o["to"]},
            json=[{"Text": src.decode()}],
            allow_redirects=False,
            timeout=25,
        )
        require(
            res.status_code == 200,
            "Azure Translator request failed. Check your key, region and quota.",
        )
        return response(res.json()[0]["translations"][0]["text"])
    if op == "field":
        return widget(src, o)
    if op == "portfolio":
        return portfolio(parts, o)
    if op == "listFiles":
        d = opened(src)
        return response(list(d.attachments))
    if op == "getFile":
        d = opened(src)
        blob = d.attachments[o["name"]].get_file().read_bytes()
        opened(blob)
        return blob
    if op in ("signPfx", "verify"):
        if op == "signPfx":
            try:
                return signatures(src, o, parts[1:])
            except Exception:
                raise ValueError(
                    "Check your PKCS#12 certificate and credentials."
                ) from None
        return signatures(src, o, parts[1:])
    if op in ("pptx", "xlsx", "wordLayout"):
        return office(src, op)
    if op in ("importDocx", "html"):
        return import_pdf(src, op)
    if op in ("pdfa", "pdfx"):
        return profile_pdf(src, op, parts[1:])
    if op == "repair":
        d = opened(src, True)
        return packed(d, recompress_flate=True)
    if op == "compareAll":
        return compare_all(src, parts[1], int(o["threshold"]))
    if op == "batch":
        require(
            o["method"] in ("repair", "pptx", "xlsx", "wordLayout", "pdfa"),
            "Invalid batch method.",
        )
        ext = {"wordLayout": "docx", "repair": "pdf", "pdfa": "pdf"}.get(
            o["method"], o["method"]
        )
        out = BytesIO()
        with zipfile.ZipFile(out, "w") as archive:
            for i, b in enumerate(parts):
                result = convert([b], dict(op=o["method"]))
                require(out.tell() + len(result) <= LIMIT, "Batch exceeds 256 MiB.")
                archive.writestr(f"{i + 1:03d}.{ext}", result)
        return out.getvalue()
    raise ValueError("Unknown tool.")


def run(raw):
    o, parts = packet(raw)
    result = convert(parts, o)
    require(0 < len(result) <= LIMIT, "Output empty or larger than 256 MiB.")
    return result


if __name__ == "__main__":
    logging.disable(logging.CRITICAL)
    try:
        sys.stdout.buffer.write(run(sys.stdin.buffer.read(LIMIT + 1048581)))
    except Exception as e:
        msg = (
            str(e)[:250]
            if isinstance(e, ValueError) and "pass" not in str(e).lower()
            else type(e).__name__
        )
        print("Squirrel PDF: " + msg, file=sys.stderr)
        sys.exit(1)
