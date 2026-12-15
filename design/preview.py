"""Portable rendering of native layout fixtures, with Open Sans and Noto Sans Arabic."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,re,sys

def rgb(code):
    return f'#{code:06x}'

def preview(file,dest,scale=1):
    w,h,cmds=json.loads(Path(file).read_text())
    factor=2
    canvas=Image.new("RGB",(w*factor,h*factor))
    draw=ImageDraw.Draw(canvas)
    keys=Path('design/icons.txt').read_text().splitlines()
    atlas=Image.open('design/icons.png')
    for kind,b,*args in cmds:
        x,y,bw,bh=(z*factor for z in b)
        box=x,y,x+bw-1,y+bh-1
        if kind=='panel':
            col,r=args
            draw.rounded_rectangle(box,radius=r*factor,fill=rgb(col))
        elif kind=='harbor':
            im=Image.open('design/harbor.png').resize((bw,bh),Image.Resampling.LANCZOS)
            if args[0]: im=im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            mask=Image.new('L',(bw,bh))
            ImageDraw.Draw(mask).rounded_rectangle((0,0,bw-1,bh-1),17*factor,fill=255)
            canvas.paste(im,(x,y),mask)
        elif kind=='icon':
            key,fg,bg=args
            if key=='logo':
                im=Image.open("design/logo.png").resize((bw,bh),Image.Resampling.LANCZOS)
                canvas.paste(im,(x,y),im)
            else:
                start=keys.index(key)*48
                mask=atlas.crop((0,start,48,start+48)).resize((bw,bh),Image.Resampling.LANCZOS)
                canvas.paste(Image.new('RGB',(bw,bh),rgb(fg)),(x,y),mask)
        elif kind=='text':
            txt,size,col,align,bold=args
            arabic=bool(re.search('[\u0600-\u06ff]',txt))
            face="dejavu/DejaVuSans-" if arabic else "open-sans/OpenSans-"
            face+=("Bold" if arabic or size>23 else "Semibold") if bold else "Regular"
            face=face.replace('DejaVuSans-Regular','DejaVuSans')
            f=ImageFont.truetype('/usr/share/fonts/truetype/'+face+'.ttf',factor*size)
            if f.getlength(txt)>bw+2:print(file, txt, 'overflow', int((f.getlength(txt)-bw)/factor))
            cx={'left':x,'right':x+bw,'center':x+bw//2}[align]
            draw.text((cx,y+bh//2),txt,fill=rgb(col),anchor=align[0].replace('c','m')+'m',font=f,direction='rtl' if arabic else 'ltr')
    canvas.resize((round(w*scale),round(h*scale)),Image.Resampling.LANCZOS).save(dest)
if __name__=='__main__':
    preview(sys.argv[1],sys.argv[2],float(sys.argv[3]) if len(sys.argv)>3 else 1)
