"""Generate Squirrel PDF's original landscape ornament as a scalable app resource."""
import random
from pathlib import Path
random.seed(123)
ri=random.randint
colors=["#fdf8e8","#ffe1d8","#cdcfff"]
s=['''<svg viewBox="0 0 1100 270" xmlns="http://www.w3.org/2000/svg" width="2200" height="540" preserveAspectRatio="none">
<defs>
<linearGradient id="sky" x2="0" y2="1">
 <stop stop-color="#293a83"/><stop offset=".34" stop-color="#786cc2"/><stop offset=".58" stop-color="#f59298"/><stop offset=".75" stop-color="#ffc191"/></linearGradient>
<radialGradient id="a"><stop stop-color="#ffebae"/><stop offset=".4" stop-color="#ffb57e" stop-opacity=".85"/><stop offset="1" stop-color="#ff9168" stop-opacity="0"/></radialGradient>
<linearGradient id="lake" x2="0" y2="1"><stop stop-color="#f59c99"/><stop offset=".25" stop-color="#b788b9"/><stop offset=".62" stop-color="#5960ac"/><stop offset="1" stop-color="#263b78"/></linearGradient>
<linearGradient id="veil"><stop stop-color="#172451"/><stop offset=".26" stop-color="#1b2956" stop-opacity=".97"/><stop offset=".52" stop-color="#232f68" stop-opacity=".56"/><stop offset=".71" stop-color="#2c3668" stop-opacity="0"/></linearGradient>
<linearGradient id="beam"><stop stop-color="#ffeac8" stop-opacity="0"/><stop offset="1" stop-color="#ffecb3" stop-opacity=".5"/></linearGradient>
<linearGradient id="tower"><stop stop-color="#ffe3c3"/><stop offset=".32" stop-color="#ffe0bf"/><stop offset=".37" stop-color="#d39691"/><stop offset=".78" stop-color="#ba758a"/><stop offset=".8" stop-color="#734776"/></linearGradient>
<linearGradient id="band"><stop stop-color="#ff7153"/><stop offset=".5" stop-color="#de3c43"/><stop offset="1" stop-color="#763458"/></linearGradient>
</defs>
<path fill="url(#sky)" d="M0 0H1100V270H0Z"/>
<ellipse fill="url(#a)" cx="755" cy="170" rx="226" ry="155"/>
<circle cx="755" cy="151" r="44" fill="#ffe8b5"/>
<path fill="#fff0ca" opacity=".8" d="M715 141q32-7 82-2l2 5h-86z"/>
''']
for i in range(89):
    x,y=ri(20,1090),ri(1,108)
    s.append(f'<circle cx="{x}" cy="{y}" r="{ri(3,13)/10}" fill="#f3f6ff" opacity=".{ri(3,9)}"/>')
for x,y in [(498,53),(580,76),(678,31),(1044,55),(798,54),(403,98)]:
    s.append(f'<path fill="#ffead5" d="M{x} {y}l1 4 4 1-4 1-1 4-1-4-4-1 4-1Z"/>')
for x,y,l in [(475,116,145),(617,122,87),(841,103,112),(992,82,121),(677,149,106),(756,165,118),(920,124,170)]:
    s.append(f'<path opacity=".60" fill="#ffb896" d="M{x} {y}q{l//3} -4 {l//2} -4 l20 1 {l//2-20} 3z m20 4h{l//2}l-20 1z"/>')
s.append('''<path fill="#b46b94" d="M457 175l83-37 75 13 52-9 24 11 22 3 35 18 43-9 24-10 19-4 30-16 31 9 23 14 95-8 87-32v84H450z"/>
<path fill="#805a94" d="M404 173l127-56 49 19 14-1 32 19 43 2 47 20 61 5 41-15 32-6 28-14 40-3 85-24 110 34v49H413z"/>
<path fill="#514982" d="M250 166l236-61 56 34 31 6 22 12 33 4 19 12 40 7 42 13 70-12 15-6 25 1 36-9 44-12 34 10 101-26 56-3v70H278z"/>
<path fill="#343f81" d="M309 168l127-70 32 23 45 16 26 19 13 2 7 6 55 15 34 2 43 12 55 5 69-11 38 1 18-17 42-8 50-37 113-23 45 3v97H300z"/>
<path fill="url(#lake)" d="M0 193H1100V270H0Z"/>''')
for i in range(187):
    x,y=ri(502,997),ri(194,269)
    if i<75:
        x=755+ri(-27,27)
        col="#ffebb2" if y<243 else "#ffb995"
    else:
        col=random.choice(["#756ac0","#ffd8c6","#57519d"])
    s.append(f'<rect x="{x}" y="{y}" width="{ri(4,44)}" height="{ri(5,16)/10}" rx="0.5" opacity=".{ri(2,8)}" fill="{col}"/>')
s.append('''<path fill="#303566" d="M250 185l211-43 98 18 16 18 47 6 39 15-95 2-36 6H237z"/>
<path fill="#242e66" d="M100 121L429 95l67 42 22 31 22 3 17 20 40 16 8 9 40 6-237 12-308-3z"/>
<path fill="#1e2753" d="M150 154l318 2 31 27 37 10 18 24 50 16 20 18 60 19H0z"/>
<path fill="#e1aeaa" d="M604 216l41 5h-46zm-32-14l42 3-59 2z"/>
<g fill="#28305d"><path d="M689 220h32l-7 5h-20zM704 220v-30h1v30z"/><path fill="#fff1d2" d="M702 194l-11 23h11z"/><path fill="#ffb283" d="M707 201v16h11Z"/></g>
<path stroke="#36325c" fill="none" stroke-width="1.8" stroke-linecap="round" d="M631 89q6-1 10 3 2-5 9-6m19 13q4 0 7 3 3-4 7-4m-21-26q4-1 8 1 2-4 6-4m144 59q4 0 8 3 2-6 8-7"/>
<path fill="#544574" d="M1100 109l-48 18-38 34-51-7-47 21-40 7-17 18-43 11 284 2Z"/>
<path fill="url(#beam)" d="M936 66L552 7l-6 110 391-42Z"/>
<path fill="url(#tower)" d="M925 84h22l10 90-43 6Z"/>
<path fill="url(#band)" d="M922 105h28l2 20h-33zm-5 42h37l2 18h-41Z"/>
<path fill="#322950" d="M918 78h36l-7 10h-23zm6-18 12-10 13 10zm-1 0h26v18h-26zM935 43h2v10h-2z"/>
<circle cx="936" cy="70" r="40" fill="url(#a)"/>
<path fill="#fff1bf" d="M926 63h5v12h-5zm7 0h7v12h-7zm9 0h4v12h-4z"/>
<path stroke="#402743" stroke-width="1.4" fill="none" d="M916 80v-6h40v6zM921 74v6m8-6v6m8-6v6m9-6v6m6-6v6"/>
<path fill="#28274c" d="M930 95h4v7h-4zm0 38h4v8h-4zm0 25h5v15h-5z"/>
<path fill="#ffba92" d="M950 161l17-14 14 15v20h-31z"/>
<path fill="#25224a" d="M947 161l20-18h31l17 19h-35l-13-13-16 14zm33 0h30v20h-30zm-20 2h7v14h-7z"/>
<path fill="#ffb558" d="M986 165h5v6h-5zm11 0h5v6h-5z"/>
<path fill="#383561" d="M792 233l56-20 18-23 28-7 10-13 57-1 21 9 32-9 86-42v143H888l-12-19-78-7Z"/>
<path fill="#bf6578" d="M804 229l43-16 20-23 29-8 9-12 43 1-38 4-7 11-27 4-18 25-32 8-4 6Zm62-14 27-9 5-9 18-3-18 9-3 7Z"/>
<path fill="#171e49" d="M806 270l9-10 53-10 49-39 33-14 14-17 25 1 54-22 57-7v118z"/>
<path fill="#101a39" d="M885 270l42-14 27-26 63-4 17-28 66-31v103Z"/>''')
def pine(x,y,h,c):
    s.append(f'<g fill="{c}" transform="translate({x} {y}) scale({h/100})"><path d="M-2 0v-17l-19 4 11-18-8 2 10-20-6 3 9-20-5 4 10-38 11 38-5-4 8 20-5-3 10 20-8-3 11 20-20-5V0z"/></g>')
for i in range(39):
    x=ri(1006,1100)
    pine(x,201-(x-1006)//4,ri(27,75)+int(.43*(x-1006)),"#242153")
for i in range(19):
    x=ri(1000,1110)
    pine(x,245-(x-1000)//2,ri(40,128),"#101a39")
for i in range(56):
    x=ri(318,552)
    pine(x,117+int((x-315)*.43),ri(21,83),"#182655")
for i in range(21):
    x=ri(459,571)
    pine(x,252,ri(27,95),"#17234c")
s.append('''<path fill="#131e44" d="M0 193l427-34 96 48 39 16 9 15 39 17 22 15H0Z"/>
<rect width="1100" height="270" fill="url(#veil)"/>
</svg>''')
Path('ui/harbor.svg').write_text('\n'.join(s))
