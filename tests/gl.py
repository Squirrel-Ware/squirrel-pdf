"""Small deterministic WebGL2 comparison test for Chromium with software GL."""

from playwright.sync_api import sync_playwright
from pathlib import Path
import os

with sync_playwright() as pw:
    browser = pw.chromium.launch(
        executable_path=os.environ.get("CHROMIUM"),
        args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    )
    page = browser.new_page()
    page.add_script_tag(
        content=Path("ui/filters.js").read_text().replace("export function", "function")
    )
    result = page.evaluate("""()=>{
    const a=new ImageData(new Uint8ClampedArray([255,255,255,255,0,0,0,255,100,100,100,255,5,45,95,255]),2,2);
    const b=new ImageData(new Uint8ClampedArray([5,5,5,255,255,255,255,255,108,100,99,255,5,45,95,255]),2,2);
    return [diffGl(a,b,10),Array.from(a.data)]}""")
    print(result)
    assert result[0] == 2 and result[1][:8] == [0, 139, 117, 255, 220, 35, 102, 255]
    browser.close()
