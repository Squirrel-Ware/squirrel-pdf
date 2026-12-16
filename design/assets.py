"""Rebuild packaged assets with CairoSVG and Pillow from the source SVGs."""
from pathlib import Path
import io, cairosvg
from PIL import Image

def paint(svg, width, height):
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg.encode(),output_width=width,output_height=height))).convert("RGBA")

extra={
"star":"M12 2l3.2 6.4 7 1-5.1 5 1.2 7-6.3-3.3-6.3 3.3 1.2-7-5.1-5 7-1Z",
"home":"M3 9.5l9-7 9 7V20q0 1-1 1h-5v-8H9v8H4q-1 0-1-1Z",
"history":"M3 11a9 9 0 1 1 2.4 7M3 5v6h6m3-4v5l3 2",
"tabs":"M3 8h13v13H3zm5-5h13v13",
"language":"M2 5h12M8 3v2m3 0q-1 8-8 12M5 8q2 5 6 7m0 6 6-14 5 14m-9-5h7",
"monitor-lock":"M3 3h18v13H3zM12 16v5m-4 0h8M10 9h4v4h-4zm0 0V7a2 2 0 0 1 4 0v2",
"globe":"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM2 12h20M12 2q-9 10 0 20 9-10 0-20Z",
"arrow":"M5 12h14m-7-7 7 7-7 7",
"left":"M15 5l-7 7 7 7",
"right":"M9 5l7 7-7 7",
"plus":"M5 12h14M12 5v14",
"minus":"M5 12h14",
"split":"M3 4h18v16H3zM12 4v16",
"spark":"M10 4q0 8 8 9-8 1-8 9-1-8-8-9 7-1 8-9Zm8-2v6m-3-3h6",
"chevrons":"M9 7l5 5-5 5",
"keyboard":"M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 16h8"
}
for key,d in extra.items():
    Path(f"ui/icons/{key}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>')
icons=sorted(Path("ui/icons").glob("*.svg"))
with open('design/icons.txt','w') as f:
    for icon in icons:print(icon.stem,file=f)
atlas=Image.new("L",(48,48*len(icons)))
for i,p in enumerate(icons):
    mask=paint(p.read_text(),96,96).getchannel('A').resize((48,48),Image.Resampling.LANCZOS)
    atlas.paste(mask,(0,i*48))
atlas.save("design/icons.png",optimize=True)
logo=paint(Path("ui/logo.svg").read_text(),256,256)
logo.save("squirrel.ico",sizes=[(x,x) for x in [16,20,24,32,40,48,64,96,128,256]])
logo.resize((96,96),Image.Resampling.LANCZOS).save('design/logo.png')
sky=paint(Path("ui/harbor.svg").read_text(),1920,472)
sky.convert('RGB').save("design/harbor.png",optimize=True)
side='''<svg xmlns="http://www.w3.org/2000/svg" width="328" height="628" viewBox="0 0 164 314">
<defs><linearGradient id="dusk" x2="0" y2="1"><stop stop-color="#101732"/><stop offset="1" stop-color="#172451"/></linearGradient></defs>
<rect width="164" height="314" fill="url(#dusk)"/>
<g transform="translate(55 47) scale(.211)">'''+Path("ui/logo.svg").read_text()+'''</g>
<text fill="#ffffff" x="82" y="131" font-family="DejaVu Sans" font-size="17" text-anchor="middle" font-weight="bold">Squirrel PDF</text>
<text fill="#b3c9ff" x="82" y="151" font-family="DejaVu Sans" font-size="8" text-anchor="middle">0.9.0    /    x64</text>
<g transform="translate(-225 182) scale(.245)">'''+Path("ui/harbor.svg").read_text()+'''</g>
<defs><linearGradient id="fade" x2="0" y2="1"><stop stop-color="#172451"/><stop offset="1" stop-color="#172451" stop-opacity="0"/></linearGradient></defs><rect y="181" width="164" height="54" fill="url(#fade)"/></svg>'''
Path("installer/side.svg").write_text(side)
paint(side,328,628).convert("RGB").resize((164,314),Image.Resampling.LANCZOS).save("installer/side.bmp")
