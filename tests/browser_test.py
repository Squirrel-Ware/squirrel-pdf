"""Loopback session with Chromium and the Linux equivalents of the installed tools."""

import os, sys, subprocess, tempfile, shutil, time
from pathlib import Path
from urllib.request import urlopen, Request
from urllib.error import HTTPError
from playwright.sync_api import sync_playwright
from roundtrip import sample, read

with tempfile.TemporaryDirectory() as td:
    root = Path(td)
    (root / "SquirrelPDF.exe").symlink_to(Path("target/debug/squirrel-pdf").resolve())
    shutil.copytree("studio", root / "Studio")
    shutil.copytree("ui", root / "Studio/web")
    # Preserve the Linux test dependency search path. The Windows build uses isolated mode.
    script = root / "Studio/browser.py"
    script.write_text(
        script.read_text().replace('sys.executable, "-I",', "sys.executable,")
    )
    proc = subprocess.Popen(
        [sys.executable, "-B", script], stdout=subprocess.PIPE, text=True
    )
    try:
        url = proc.stdout.readline().strip()
        print(url.split("/")[2])
        for path in [
            url.split("#")[0] + "api/process",
            url.rsplit("/", 2)[0] + "/wrong/",
        ]:
            try:
                urlopen(Request(path, data=b"test"))
                raise AssertionError
            except HTTPError as e:
                assert e.code == 403
        with sync_playwright() as pw:
            browser = pw.chromium.launch(
                executable_path=os.getenv("CHROMIUM"), args=["--disable-gpu"]
            )
            page = browser.new_page(viewport={"width": 1220, "height": 820})
            page.on(
                "console",
                lambda m: (
                    print(m.type, m.text[:130])
                    if m.type in ("warning", "error")
                    else None
                ),
            )
            errors = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.set_default_timeout(12000)
            page.goto(url)
            page.wait_for_selector("body.initialized")
            pdf = root / "b.pdf"
            pdf.write_bytes(sample(2))
            with page.expect_file_chooser() as pick:
                page.click("#open")
            pick.value.set_files(pdf)
            page.wait_for_selector("#viewer canvas")
            page.evaluate("window.showSaveFilePicker=undefined")

            def launch(which):
                page.click("#more")
                page.click("#group-studio")
                page.click("#tool-" + which)

            def capture():
                with page.expect_download() as grab:
                    page.click("#apply")
                file = grab.value.path().read_bytes()
                page.wait_for_selector("#busy", state="hidden")
                return file

            launch("replaceText")
            page.wait_for_selector("#replacement")
            page.fill("#replacement", "Browser test")
            page.select_option("#fontFace", "Serif")
            out = read(capture())
            assert "Browser test" in out[0].get_text()
            launch("xlsx")
            assert capture().startswith(b"PK")
            page.click("#more")
            page.click("#tool-numbers")
            assert len(read(capture())) == 2
            assert not errors, errors
            browser.close()
            print("Local browser mode, session gate, Studio and Rust pipe passed")
    finally:
        proc.terminate()
        proc.wait()
