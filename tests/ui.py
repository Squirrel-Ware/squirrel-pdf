"""Integration with a simulated WebView transport and the real Rust document engine."""

from pathlib import Path
import tempfile, os, mimetypes, subprocess, zipfile, io
from urllib.parse import urlparse
import fitz
from playwright.sync_api import sync_playwright
from roundtrip import sample, read, run

root = Path("ui").resolve()
outputs = {}
errors = []
unified = os.getenv("TEST_UNIFIED")
incoming = {}


def respond(route):
    req = route.request
    path = urlparse(req.url).path
    if path.startswith("/api/"):
        assert req.headers["x-squirrel"] == "1"
        result = b"\0"
        if path.startswith("/api/save/"):
            outputs[path.split("/")[-1]] = req.post_data_buffer
            result = b"\1"
        if unified and path in ("/api/initial","/api/pick") and incoming:
            route.fulfill(body=incoming["name"] + b"\0" + incoming["pdf"],
                          content_type="application/octet-stream",headers={"X-Document":"1"})
            return
        if unified and path == "/api/save/pdf":
            result = b'\1[2,"copy.pdf"]'
        if unified and path == "/api/studio":
            import json, struct
            b=req.post_data_buffer
            n=struct.unpack("<I",b[:4])[0]
            job=json.loads(b[4:4+n])
            if job["op"]=="signPfx":
                outputs["sent"]=b[4+n:4+n+job["sizes"][0]]
                route.fulfill(body=outputs["sent"],content_type="application/octet-stream")
                return
        if path == "/api/studio":
            import sys

            proc = subprocess.run(
                [sys.executable, "-B", "studio/worker.py"],
                input=req.post_data_buffer,
                capture_output=True,
            )
            assert proc.returncode == 0, proc.stderr
            result = proc.stdout
        if path == "/api/process":
            result = subprocess.run(
                ["target/debug/squirrel-pdf"],
                input=req.post_data_buffer,
                check=True,
                capture_output=True,
            ).stdout
        route.fulfill(body=result, content_type="application/octet-stream")
        return
    f = (root / (path[1:] or "index.html")).resolve()
    assert root in f.parents
    route.fulfill(
        body=f.read_bytes(),
        content_type=mimetypes.guess_type(str(f))[0] or "application/octet-stream",
    )


with sync_playwright() as pw, tempfile.TemporaryDirectory() as tmp:
    browser = pw.chromium.launch(
        executable_path=os.environ.get("CHROMIUM"), args=["--disable-gpu"]
    )
    p = browser.new_page(viewport={"width": 1200, "height": 815})
    p.on("pageerror", lambda e: errors.append(str(e)))
    p.on(
        "console",
        lambda m: (
            print(m.type, m.text[:150], m.location.get("url", "")[-25:])
            if m.type in ("error", "warning")
            else None
        ),
    )
    p.route("http://squirrel.localhost/**", respond)
    p.set_default_timeout(10000)
    p.goto("http://squirrel.localhost/")

    def wait(ms=400):
        p.wait_for_timeout(ms)

    def click(id):
        p.locator("#" + id).click()
        if id=="language":
            code="fa" if p.locator("html").get_attribute("lang")=="en" else "en"
            p.locator("#locale-"+code).click()

    def choose(id, file):
        with p.expect_file_chooser() as fc:
            click(id)
        fc.value.set_files(file)

    def tool(name):
        click("more")
        click("tool-" + name)

    def done():
        wait(350)
        p.wait_for_selector("#busy", state="hidden")

    def drag(x, y, x2, y2):
        p.mouse.move(x, y)
        p.mouse.down()
        p.mouse.move(x2, y2, steps=24)
        p.mouse.up()
        wait()

    def save():
        outputs.pop("pdf", None)
        click("save")
        done()
        return read(outputs["pdf"])

    def test_file(name, data):
        path = Path(tmp) / name
        path.write_bytes(data)
        return path

    def layout(lang, dark):
        p.wait_for_selector("body.initialized")
        assert p.locator("html").get_attribute("lang") == lang
        assert p.locator("html").get_attribute("dir") == (
            "ltr" if lang == "en" else "rtl"
        )
        assert p.evaluate("document.body.classList.contains('dark')") == dark
        assert p.inner_text("#open").strip() == ("Open" if lang == "en" else "باز کردن")

    def capture(name):
        wait(150)
        if os.environ.get("REVIEW_SCREENS"):
            p.screenshot(path="/tmp/squirrel-" + name + ".png")

    layout("en", True)
    if unified:
        base = read(sample(2))
        w = fitz.Widget()
        w.field_name = "full_name"
        w.field_type = fitz.PDF_WIDGET_TYPE_TEXT
        w.rect = fitz.Rect(65,380,270,415)
        base[0].add_widget(w)
        incoming.update(name=b"test.pdf",pdf=base.tobytes())
        p.add_init_script("""window.squirrel={embedded:true,read:true,lang:'en',page:2,marks:[2],studio:true};
             window.sent=[]; window.ipc={postMessage:s=>window.sent.push(s)}""")
        p.reload()
        p.wait_for_selector("#backReader")
        done()
        assert p.input_value("#page")=="2" and p.is_visible("#switchMode")
        if os.getenv("REVIEW_SCREENS"): p.screenshot(path="../read.png")
        assert "on" in p.get_attribute("#mark","class")
        assert not p.is_visible("#modes")
        click("switchMode")
        assert p.is_visible("#modes")
        click("prev")
        wait()
        click("prefs")
        click("pref-sepia")
        if os.getenv("REVIEW_SCREENS"): p.screenshot(path="../settings.png")
        click("pref-restore")
        assert p.evaluate("window.sent.includes('preferences:[false,true,false,false]')")
        click("cancel")
        p.locator("#viewer input").first.fill("Form 123")
        wait()
        form=save()
        assert next(form[0].widgets()).field_value=="Form 123"
        assert p.inner_text("#filename")=="copy.pdf"
        click("more")
        click("group-studio")
        choose("tool-signPfx",test_file("dummy.pfx",b"placeholder"))
        p.wait_for_selector("#signPage canvas")
        click("apply")
        done()
        assert next(read(outputs["sent"])[0].widgets()).field_value=="Form 123"
        click("backReader")
        state=p.evaluate("JSON.parse(window.sent.findLast(s=>s.startsWith('return:')).slice(7))")
        assert (state["id"],state["page"],state["marks"])==(2,1,[2]),state
        print("Mode, bookmarks, preferences, Save As, signing input and tab return OK")
        a,b=fitz.open(),fitz.open()
        b.new_page().insert_text((60,180),"SCAN PAGE DATA",fontsize=35)
        img=b[0].get_pixmap().tobytes()
        a.new_page().insert_text((60,180),"DIGITAL PAGE DATA",fontsize=35)
        a.new_page().insert_image(b[0].rect,stream=img)
        incoming.update(name=b"mixed.pdf",pdf=a.tobytes())
        click("open")
        done()
        tool("text")
        p.select_option("#mixedLang","eng")
        click("apply")
        p.wait_for_selector("#mixedReview",timeout=45000)
        click("apply")
        done()
        txt=outputs["txt"].decode("utf-8-sig")
        assert "DIGITAL PAGE DATA" in txt and "SCAN PAGE DATA" in txt and txt.index("DIGITAL") < txt.index("SCAN"),txt
        print("Mixed OCR order and content OK")
        click("prefs")
        click("embeddedImages")
        done()
        with zipfile.ZipFile(io.BytesIO(outputs["zip"])) as z:
            assert len(z.namelist())==1 and z.testzip() is None
        click("prefs")
        click("inspectPages")
        p.wait_for_selector("#summaryRows")
        click("cancel")
        click("prefs")
        click("multiFind")
        p.fill("#multiQuery","Squirrel")
        choose("apply",[test_file("sample.pdf",sample(1)),test_file("mixed.pdf",a.tobytes())])
        p.wait_for_selector("#summaryRows")
        assert "sample.pdf" in p.inner_text("#summaryRows")
        assert not errors,errors
        print("Extract images, page analysis and multi-file search OK")
        browser.close()
        raise SystemExit(0)
    if os.getenv("TEST_LANGUAGES"):
        p.emulate_media(reduced_motion="reduce")
        pdf=test_file("locales.pdf",sample(2))
        languages={"zh":"打开","ru":"Открыть","hi":"खोलें","ar":"فتح","es":"Abrir","fr":"Ouvrir","de":"Öffnen","fa":"باز کردن","en":"Open"}
        for code,word in languages.items():
            p.locator("#language").click()
            assert p.locator("#localeList button").count()==9
            click("locale-"+code)
            p.reload()
            p.wait_for_selector("body.initialized")
            assert p.get_attribute("html","lang")==code
            assert p.get_attribute("html","dir")==("rtl" if code in ("ar","fa") else "ltr")
            assert p.inner_text("#open").strip()==word,(code,p.inner_text("#open"))
            click("searchHome")
            assert p.locator("#tools .launchTool").count()==39
            assert all(p.locator("#tools small").all_text_contents())
            title=p.inner_text("#tool-compress strong")
            p.fill("#toolFilter",title)
            assert p.is_visible("#tool-compress"),(code,title)
            click("resetTools")
            p.set_viewport_size(dict(width=1200,height=815))
            capture("testlocale-"+code)
            click("cancel")
            click("learn")
            assert p.locator("#guide summary").count()==4
            click("cancel")
            choose("open",pdf)
            done()
            for w,h in [(820,570),(1200,815)]:
                p.set_viewport_size(dict(width=w,height=h))
                widths=p.evaluate("""() => [...document.querySelectorAll('header,#bar,footer')].map(e=>[e.tagName,e.scrollWidth,e.clientWidth])""")
                assert all(x[1]<=w+1 for x in widths),(code,widths)
            tool("ocr")
            p.wait_for_selector("#ocrFormat")
            assert p.locator("#lang option").count()==3
            assert p.locator("#ocrFormat option").count()==2
            click("cancel")
            click("close")
            done()
            print(code,"OK",title)
        assert not errors,errors
        browser.close()
        raise SystemExit(0)

    if os.getenv("TEST_GUIDE"):
        p.emulate_media(reduced_motion="reduce")
        pdf=test_file("guide.pdf",sample(2))
        for lang in ["en","fa"]:
            if lang=="fa":
                click("language")
                click("theme")
            layout(lang,lang=="en")
            click("searchHome")
            click("group-starred")
            assert p.is_visible("#emptyTools")
            click("resetTools")
            click("star-board")
            click("star-ocr")
            assert p.get_attribute("#star-ocr","aria-pressed")=="true"
            click("group-starred")
            assert p.locator("#tools .launchTool").count()==2
            click("cancel")
            p.reload()
            layout(lang,lang=="en")
            assert p.locator("#savedTools button").count()==2
            capture("starred-"+lang)
            p.keyboard.press("F1")
            p.wait_for_selector("#guide")
            assert p.locator("#guide summary").count()==4
            p.locator("#guide summary").first.click()
            capture("help-"+lang)
            click("largerText")
            click("cancel")
            p.reload()
            layout(lang,lang=="en")
            assert p.locator("body.readable").count()==1
            click("searchHome")
            assert p.get_attribute("#star-board","aria-pressed")=="true"
            for w,h in [(1200,815),(1024,720),(820,570),(620,590)]:
                p.set_viewport_size(dict(width=w,height=h))
                if w==820:
                    p.select_option("#taskFilter","convert")
                    assert p.is_visible("#tool-xlsx") and not p.is_visible("#tool-board")
                    click("resetTools")
                if w==1024: capture("large-"+lang)
                metrics=p.evaluate("""() => [...document.querySelectorAll('#tools,.launchTool,#modal,.toolSearch,#toolTabs,.categoryRail button,#discover,#savedTools')].filter(e=>e.scrollWidth>e.clientWidth+1).map(e=>[e.id,e.innerText,e.scrollWidth,e.clientWidth])""")
                assert not metrics,(lang,w,metrics)
            p.set_viewport_size(dict(width=1200,height=815))
            click("group-starred")
            click("star-board")
            assert p.evaluate("document.activeElement.id")=="star-ocr"
            click("star-ocr")
            assert p.is_visible("#emptyTools")
            click("cancel")
            assert p.is_hidden("#savedTools")
            click("learn")
            click("largerText")
            p.locator("#guide summary").nth(1).click()
            choose("guide-board",pdf)
            p.wait_for_selector("#board canvas")
            click("cancel")
            click("close")
            done()
        assert not errors,errors
        print("Guides, favorites, F1, quick launch, larger text, resizing and persistence OK")
        browser.close()
        raise SystemExit(0)

    if os.getenv("TEST_BARS"):
        choose("open", test_file("مدیریت اسناد with an intentionally long title — 1234567890.pdf",sample(3)))
        done()
        for lang in ["en","fa"]:
            if lang=="fa":
                click("language")
            for dark in [True,False]:
                layout(lang,dark)
                for w,h in [(820,570),(905,620),(977,720),(1051,750),(1220,815),(1600,900)]:
                    p.set_viewport_size(dict(width=w,height=h))
                    measure=p.evaluate("""() => [...document.querySelectorAll('header,#bar,footer')].map(e=>[e.tagName,e.scrollWidth,e.clientWidth])""")
                    assert all(x[1]<=w+1 for x in measure),(lang,dark,w,measure)
                p.hover("#rotate")
                p.wait_for_selector("#barHint")
                assert ("90°" if lang=="en" else "۹۰") in p.inner_text("#barHint")
                p.mouse.move(1,1)
                assert p.is_hidden("#barHint")
                assert p.locator("#bar button[aria-label]").count()==18
                click("theme")
        assert not errors,errors
        print("Both languages and both themes, 24 reader toolbar layouts checked")
        browser.close()
        raise SystemExit(0)

    if os.getenv("TEST_DESK"):
        p.emulate_media(reduced_motion="reduce")
        p.evaluate("document.fonts.ready")
        pdf = test_file("sample.pdf", sample(2))
        image = test_file("example.png",read(sample(1))[0].get_pixmap().tobytes("png"))
        for lang in ["en","fa"]:
            if lang=="fa": click("language")
            for dark in [True,False]:
                layout(lang, dark)
                for w,h in [(820,570),(970,690),(1200,815),(1550,930)]:
                    p.set_viewport_size(dict(width=w,height=h))
                    metrics=p.evaluate("""() => [...document.querySelectorAll('header,#home,.welcome,#quick,#quick button,#studioShelf,#studioShelf button')].filter(el=>el.scrollWidth>el.clientWidth+1).map(el=>el.id||el.innerText)""")
                    assert not metrics, (lang,dark,w,metrics)
                    if w==1200: capture("desk-"+lang+str(int(dark)))
                click("studioActions")
                assert p.locator("#toolTabs [aria-pressed=true]").get_attribute("id") == "group-studio"
                assert p.locator("#tools button.launchTool:visible").count()==19
                click("cancel")
                click("allActions")
                assert p.locator("#tools button.launchTool:visible").count()==39
                assert p.locator("#studioShelf button small").count()==9
                assert p.locator("#quick button small").count()==4
                hints = p.locator("#tools button.launchTool small").all_text_contents()
                assert len(set(hints))==39 and all(len(h)>12 and any("آ"<=ch<="ی" for ch in h)==(lang=="fa") for h in hints), hints
                for width,height in [(820,570),(1200,815)]:
                    p.set_viewport_size(dict(width=width,height=height))
                    assert not p.evaluate("""() => [...document.querySelectorAll('#tools button,#modal,.toolSearch,#toolTabs')].some(el=>el.scrollWidth>el.clientWidth+1)""")
                    if dark: capture("catalog-"+lang+str(width))
                p.fill("#toolFilter","unknown-command-abc")
                p.press("#toolFilter","Escape")
                assert p.is_visible("#tools") and p.input_value("#toolFilter")==""
                p.fill("#toolFilter","كاهش حجم")
                assert p.is_visible("#tool-compress")
                p.fill("#toolFilter","xlsx")
                assert p.is_visible("#tool-xlsx")
                p.press("#toolFilter","ArrowDown")
                assert p.evaluate("document.activeElement.id")=="tool-xlsx"
                p.locator('.categoryRail [data-task="secure"]').click()
                assert p.is_visible("#emptyTools")
                click("resetTools")
                assert p.locator("#tools button.launchTool:visible").count()==39
                p.locator('.categoryRail [data-task="convert"]').click()
                assert p.is_visible("#tool-xlsx") and not p.is_visible("#tool-compress")
                click("cancel")
                click("theme")
        click("language")
        print("Home width and command palette checks passed in both languages and both themes")
        for quick, files, sel in [
            ("merge",[pdf,pdf],"#queue"),
            ("images",[image],"#queue"),
            ("board",[pdf],"#board canvas"),
            ("ocr",[pdf],"#allOCR"),
        ]:
            p.add_init_script('window.squirrelQuick="'+quick+'";')
            p.reload()
            p.wait_for_selector("#apply")
            choose("apply",files)
            p.wait_for_selector(sel)
            print("Quick action OK",quick)
        assert not errors, errors
        browser.close()
        raise SystemExit(0)

    if os.getenv("TEST_LONG_OCR"):
        multi = fitz.open()
        for i in range(101):
            page = multi.new_page(width=225, height=95)
            page.insert_text((15, 54), "Reader " + str(i + 1), fontsize=26)
        choose("open", test_file("entire.pdf", multi.tobytes()))
        done()
        tool("ocr")
        p.select_option("#lang", "eng")
        p.check("#allOCR")
        p.select_option("#ocrFormat", "pdf")
        click("apply")
        for _ in range(2400):
            wait(100)
            if "pdf" in outputs:
                break
        assert "pdf" in outputs, (p.inner_text("#toast"), p.inner_text("#progress"))
        combined = read(outputs.pop("pdf"))
        assert len(combined) == 101
        for index in (0, 99, 100):
            words = combined[index].get_text().strip()
            print(index, words)
            assert "Reader" in words and str(index + 1) in words
        assert not errors, errors
        print("101-page searchable PDF passed")
        browser.close()
        raise SystemExit(0)
    capture("home")
    click("language")
    click("theme")
    layout("fa", False)
    p.reload()
    layout("fa", False)
    click("language")
    click("theme")
    layout("en", True)
    p.evaluate(
        "localStorage.setItem('dark','0');localStorage.removeItem('squirrel.theme.v2')"
    )
    p.reload()
    layout("en", True)
    click("help")
    assert "Squirrel PDF 0.9.0 Help" in p.inner_text("#heading")
    click("licenses")
    p.wait_for_selector("pre")
    assert "Apache" in p.inner_text("pre")
    click("cancel")
    raw = sample(3)
    path = test_file("sample.pdf", raw)
    locked = test_file("test.pdf", run("protect", raw, password="Hello2026"))
    choose("open", locked)
    p.fill("#pass", "Hello2026")
    click("apply")
    done()
    assert p.locator("#total").inner_text() == "3"
    click("close")
    doc = read(raw)
    pg = doc[0]
    w = fitz.Widget()
    w.field_name = "full_name"
    w.field_type = fitz.PDF_WIDGET_TYPE_TEXT
    w.rect = fitz.Rect(65, 380, 270, 415)
    pg.add_widget(w)
    choose("open", test_file("form.pdf", doc.tobytes()))
    done()
    p.locator("#viewer input").first.fill("Squirrel PDF 1")
    click("language")
    layout("fa", True)
    assert "صفحه" in p.inner_text("#status")
    click("language")
    layout("en", True)
    assert p.inner_text("#status") == "Page 1 of 3"
    assert p.locator("#viewer input").first.input_value() == "Squirrel PDF 1"
    capture("view")
    wait(3800)
    p.reload()
    p.locator(".draft .primary").first.click()
    done()
    assert p.locator("#viewer input").first.input_value() == "Squirrel PDF 1"
    form = save()
    assert next(form[0].widgets()).field_value == "Squirrel PDF 1"
    click("close")
    choose("open", path)
    done()
    click("more")
    click("group-studio")
    capture("studio")
    assert p.locator("#tools button.launchTool:visible").count() == 19
    click("tool-replaceText")
    p.wait_for_selector("#replacement")
    assert p.input_value("#replacement") == "Squirrel Reader 1"
    p.fill("#replacement", "Updated")
    click("apply")
    done()
    assert "Updated" in read(outputs.pop("pdf"))[0].get_text()
    tool("field")
    p.wait_for_selector("#fieldCanvas")
    r = p.locator("#fieldCanvas").bounding_box()
    drag(r["x"] + 34, r["y"] + 100, r["x"] + 150, r["y"] + 130)
    click("apply")
    done()
    assert next(read(outputs.pop("pdf"))[0].widgets()).field_name == "Field1"
    tool("verify")
    p.wait_for_selector("#report")
    assert "No embedded" in p.input_value("#report")
    click("cancel")
    tool("translate")
    p.wait_for_selector("#sourceText")
    assert "Reader" in p.input_value("#sourceText")
    click("cancel")
    for toolname, ext in [
        ("xlsx", "xlsx"),
        ("pptx", "pptx"),
        ("wordLayout", "docx"),
        ("pdfa", "pdf"),
    ]:
        tool(toolname)
        click("apply")
        done()
        assert len(outputs.pop(ext)) > 500
    click("more")
    choose("tool-compareAll", path)
    click("apply")
    p.wait_for_selector("#report")
    assert "0 / 3" in p.input_value("#report")
    click("cancel")
    click("more")
    choose("tool-batch", [path, path])
    click("apply")
    done()
    assert len(zipfile.ZipFile(io.BytesIO(outputs.pop("zip"))).namelist()) == 2
    click("language")
    click("more")
    click("group-studio")
    assert "پردازش چند فایل" in p.inner_text("#tools")
    capture("studio-fa")
    click("cancel")
    click("language")
    print("Studio dialogs and generated files OK")
    click("find")
    p.fill("#query", "Reader")
    wait(800)
    assert "3" in p.inner_text("#count")
    click("stop")
    click("more")
    capture("menu")
    assert "Organize pages" in p.inner_text("#tools")
    click("cancel")
    import re

    for name in ["info", "split", "ocr", "docx", "assemble", "metadata", "protect"]:
        tool(name)
        p.wait_for_selector("#modal[open]")
        assert not re.search("[آ-ی]", p.inner_text("#modal")), p.inner_text("#modal")
        click("cancel")
        wait(100)
    click("language")
    click("more")
    assert "مدیریت صفحات" in p.inner_text("#tools")
    click("cancel")
    click("language")
    p.set_viewport_size({"width": 820, "height": 590})
    capture("small")
    assert p.evaluate(
        "document.querySelector('header').scrollWidth<=innerWidth && document.getElementById('bar').scrollWidth<=innerWidth"
    )
    p.set_viewport_size({"width": 1200, "height": 815})
    print("Testing page tools")
    p.keyboard.press("Control+k")
    p.fill("#toolFilter", "organizer")
    assert p.locator("#tools button.launchTool:visible").count() == 1
    p.keyboard.press("Enter")
    p.wait_for_selector("#board canvas")
    capture("board")
    layout("en", True)
    click("turn")
    click("later")
    assert p.locator("#board button b").all_inner_texts() == ["2", "1", "3"]
    click("omit")
    assert p.locator("#board button").count() == 2
    click("revert")
    assert p.locator("#board button").count() == 3
    p.locator('#board button[data-n="3"]').click()
    click("only")
    click("apply")
    done()
    arranged = read(outputs.pop("pdf"))
    assert [page.rotation for page in arranged] == [90, 0]
    assert "Reader 1" in arranged[0].get_text() and "Reader 3" in arranged[1].get_text()
    tool("board")
    p.locator('#board button[data-n="3"]').drag_to(
        p.locator('#board button[data-n="1"]')
    )
    assert p.locator("#board button b").all_inner_texts() == ["3", "1", "2"]
    click("cancel")
    tool("pngzip")
    p.fill("#range", "0-80")
    click("apply")
    assert p.inner_text("#rangeError").strip()
    p.fill("#range", "۳،۱")
    click("apply")
    done()
    archive = zipfile.ZipFile(io.BytesIO(outputs.pop("zip")))
    assert archive.namelist() == ["001-page-003.png", "002-page-001.png"]
    assert archive.read(archive.namelist()[0]).startswith(b"\x89PNG")
    tool("flat")
    assert p.is_disabled("#apply")
    p.check("#confirmImage")
    click("apply")
    done()
    flat = read(outputs.pop("pdf"))
    assert len(flat) == 3 and not flat[0].get_text() and flat[1].rect.height == 640
    tool("mask")
    p.wait_for_selector('#maskPad[width]:not([width="0"])')

    def cover():
        rect = p.locator("#maskPad").bounding_box()

        def pt(x, y):
            return (
                rect["x"] + x / 520 * rect["width"],
                rect["y"] + y / 640 * rect["height"],
            )

        drag(*pt(20, 50), *pt(400, 135))

    cover()
    click("undoMask")
    assert p.is_disabled("#undoMask")
    cover()
    capture("mask")
    click("nextMask")
    p.wait_for_selector("#backMask:enabled")
    click("backMask")
    p.wait_for_selector("#undoMask:enabled")
    p.check("#confirmImage")
    click("apply")
    done()
    raw_mask = outputs.pop("pdf")
    masked = read(raw_mask)
    assert b"Squirrel Reader" not in raw_mask and len(masked) == 3
    assert all(not x.get_text() and len(x.get_images()) == 1 for x in masked)
    assert max(masked[0].get_pixmap().pixel(90, 85)) <= 5
    assert min(masked[1].get_pixmap().pixel(40, 85)) > 245
    changed = read(raw)
    changed[1].draw_rect((70, 210, 310, 380), color=(0, 0, 0), fill=(0, 0, 0))
    click("more")
    choose("tool-compare", test_file("change.pdf", changed.tobytes()))
    p.wait_for_selector('#score[data-changed="0"]')
    p.fill("#leftPage", "2")
    p.fill("#rightPage", "2")
    click("refreshDiff")
    p.wait_for_selector('#score[data-changed]:not([data-changed="0"])')
    assert int(p.get_attribute("#score", "data-changed")) > 5000
    capture("compare")
    click("apply")
    done()
    assert outputs.pop("png").startswith(b"\x89PNG")
    click("language")
    tool("board")
    p.wait_for_selector("#board canvas")
    assert "چیدمان تصویری" in p.inner_text("#heading")
    capture("board-fa")
    click("cancel")
    click("language")
    tool("ocr")
    p.select_option("#lang", "eng")
    p.check("#allOCR")
    click("apply")
    p.wait_for_selector("#result", timeout=45000)
    assert p.input_value("#result").count("Squirrel Reader") == 3
    click("wordOCR")
    done()
    xml = zipfile.ZipFile(io.BytesIO(outputs.pop("docx"))).read("word/document.xml")
    assert b'w:type="page"' in xml and xml.count(b"Squirrel Reader") == 3
    tool("ocr")
    p.select_option("#lang", "eng")
    p.fill("#range", "1-3")
    click("apply")
    click("abortJob")
    done()
    assert not p.is_visible("#modal")
    click("close")
    choose("open", test_file("scan.pdf", flat.tobytes()))
    done()
    for export in ["text","docx"]:
        tool(export)
        if export=="docx":
            click("apply")
        p.wait_for_selector("#allOCR",state="detached")
        p.wait_for_selector("#apply:text-is('Open Batch OCR')")
        click("apply")
        p.wait_for_selector("#allOCR")
        assert p.is_checked("#allOCR")
        click("cancel")
    tool("ocr")
    p.select_option("#lang", "eng")
    p.fill("#range", "۳،۱")
    p.select_option("#ocrFormat", "pdf")
    click("apply")
    for _ in range(600):
        wait(100)
        if "pdf" in outputs:
            break
    assert "pdf" in outputs, (p.inner_text("#toast"), p.inner_text("#progress"))
    done()
    searchable = read(outputs.pop("pdf"))
    assert (
        len(searchable) == 2
        and searchable[0].rect.width == 520
        and searchable[1].rect.height == 640
    )
    assert (
        "Reader 3" in searchable[0].get_text()
        and "Reader 1" in searchable[1].get_text()
    ), [page.get_text() for page in searchable]
    assert (
        len(searchable[0].get_images()) == 1
        and searchable[0].get_pixmap().pixel(147, 300)[1] > 200
    )
    print("OCR searchable PDF roundtrip OK")
    click("close")
    choose("open", path)
    done()
    print("Page tools OK")
    tool("assemble")
    p.fill("#order", "۳،۱")
    click("apply")
    done()
    assert len(read(outputs["pdf"])) == 2
    tool("crop")
    click("apply")
    done()
    assert round(read(outputs["pdf"])[0].rect.width) == 468
    tool("watermark")
    p.fill("#wm", "نمونه")
    click("apply")
    done()
    assert len(read(outputs["pdf"])[0].get_images()) == 1
    tool("numbers")
    click("apply")
    done()
    assert read(outputs["pdf"])[0].get_text().strip().endswith("1")
    tool("split")
    click("apply")
    done()
    assert len(zipfile.ZipFile(io.BytesIO(outputs["zip"])).namelist()) == 3
    tool("docx")
    click("apply")
    done()
    assert b"Squirrel Reader" in zipfile.ZipFile(io.BytesIO(outputs["docx"])).read(
        "word/document.xml"
    )
    p.locator('[data-mode="15"]').click()
    wait(500)
    drag(355, 340, 630, 420)
    click("done")
    wait()
    p.locator('[data-mode="3"]').click()
    wait(500)
    p.mouse.click(375, 558)
    p.keyboard.insert_text("آزمون فارسی")
    wait()
    click("done")
    wait()
    click("sign")
    box = p.locator("#pad").bounding_box()
    drag(box["x"] + 50, box["y"] + 100, box["x"] + 260, box["y"] + 50)
    click("apply")
    wait(1000)
    click("done")
    wait()
    saved = save()
    annots = [a.type[1] for a in saved[0].annots()]
    assert {"FreeText", "Ink", "Stamp"} <= set(annots), annots
    click("mark")
    click("next")
    wait()
    click("close")
    choose("open", path)
    done()
    assert p.input_value("#page") == "2"
    tool("ocr")
    p.select_option("#lang", "eng")
    click("apply")
    p.wait_for_selector("#result", timeout=30000)
    assert "Squirrel Reader" in p.input_value("#result")
    click("cancel")
    p.evaluate("window.print=()=>{}")
    click("print")
    click("apply")
    done()
    assert len(read(p.pdf())) == 3
    click("close")
    choose("open", Path("tests/fixtures/persian-search.pdf").resolve())
    done()
    tool("ocr")
    p.select_option("#lang", "fas")
    click("apply")
    p.wait_for_selector("#result", timeout=30000)
    recognized = p.input_value("#result")
    print("Persian OCR", recognized[:100])
    assert "صفحه" in recognized
    click("cancel")
    tool("flat")
    p.check("#confirmImage")
    click("apply")
    done()
    scanned_fa = test_file("scan-fa.pdf", outputs.pop("pdf"))
    click("close")
    choose("open", scanned_fa)
    done()
    tool("ocr")
    p.select_option("#lang", "fas")
    p.fill("#range", "۱")
    p.select_option("#ocrFormat", "pdf")
    click("apply")
    for _ in range(600):
        wait(100)
        if "pdf" in outputs:
            break
    assert "pdf" in outputs
    done()
    click("close")
    choose("open", test_file("ocr-fa.pdf", outputs.pop("pdf")))
    done()
    click("find")
    p.fill("#query", "صفحه")
    wait(1100)
    assert " of " in p.inner_text("#count"), p.inner_text("#count")
    print("Persian scan search", p.inner_text("#count"))
    click("stop")
    click("close")
    p.locator("[data-go=merge]").evaluate("e=>e.id='merge'")
    choose("merge", [path, path])
    click("apply")
    done()
    assert len(read(outputs["pdf"])) == 6
    assert not errors, errors
    browser.close()
    print("UI integration passed.")
