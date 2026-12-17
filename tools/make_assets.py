#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL only, offline)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT='#f472b6'; ACCENT2='#fb7185'; BG='#170a12'; TITLE='ARA 1315 · Personal Archive Curator'; SUB='Memory box · select · contextualize · preserve'
STATS=[('8', 'items in the demo box'), ('5', 'selected for the story'), ('3', 'languages EN · PT · ES')]; ROWS=[('Cartas da avó Lina', 'selected · 79'), ('Foto do quintal, 1962', 'digitize now'), ('Diário de viagem', 'review before sharing')]; VARIANT='box'
def font(size,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try: return ImageFont.truetype(p,size)
    except Exception: return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def lerp(a,b,t): return tuple(int(a[i]+(b[i]-a[i])*t) for i in range(3))
def frame(progress=1.0, highlight=-1):
    W,H=1200,760; img=Image.new("RGB",(W,H),hx(BG)); d=ImageDraw.Draw(img,"RGBA")
    for i in range(28):
        t=i/27; d.ellipse([-260+i*18,-300+i*10,520+i*18,240+i*10],fill=lerp(hx(BG),hx(ACCENT),0.05+0.10*t)+(255,))
    d.rounded_rectangle([48,40,250,92],26,fill=(255,255,255,22),outline=(255,255,255,60),width=2)
    d.text((74,54),TITLE.split("·")[0].strip(),font=font(24,True),fill=(248,250,252))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,40,x+60,92],26,fill=hx(ACCENT)+(255,) if i==0 else (255,255,255,22))
        d.text((x+14,55),lab,font=font(20,True),fill=(10,15,10) if i==0 else (226,232,240))
    d.text((48,116),TITLE.split("·",1)[1].strip() if "·" in TITLE else TITLE,font=font(46,True),fill=(248,250,252))
    d.text((50,176),SUB,font=font(23),fill=(203,213,225))
    if VARIANT=="map":
        d.rounded_rectangle([48,226,700,520],30,fill=(255,255,255,16),outline=hx(ACCENT)+(180,),width=3)
        pts=[(150,330),(320,270),(500,350),(620,280),(250,450),(470,460)]
        for i in range(len(pts)-1): d.line([pts[i],pts[i+1]],fill=hx(ACCENT2)+(220,),width=5)
        d.line([pts[1],pts[5]],fill=hx(ACCENT)+(180,),width=4); d.line([pts[0],pts[4]],fill=hx(ACCENT)+(180,),width=4)
        for i,(x,y) in enumerate(pts):
            r=26 if i==highlight else 20; d.ellipse([x-r,y-r,x+r,y+r],fill=hx(ACCENT)+(255,),outline=(255,255,255,255),width=3)
            d.text((x-7,y-11),str(i+1),font=font(18,True),fill=(10,15,10))
    elif VARIANT=="bench":
        for i in range(4):
            x=48+i*168; d.rounded_rectangle([x,226,x+150,430],24,fill=(255,255,255,18),outline=hx(ACCENT if i==highlight else ACCENT2)+(200,),width=3)
            d.ellipse([x+38,258,x+112,332],fill=hx(ACCENT)+(255,)); d.text((x+58,280),str(i+1),font=font(34,True),fill=(20,10,5))
            d.rounded_rectangle([x+24,360,x+126,380],10,fill=(255,255,255,45)); d.rounded_rectangle([x+24,360,x+24+int(102*progress*(0.5+0.15*i)),380],10,fill=hx(ACCENT2)+(255,))
        d.rounded_rectangle([48,452,700,520],22,fill=hx(ACCENT)+(255,)); d.text((76,472),"WORKBENCH · steps · materials · time",font=font(23,True),fill=(25,12,5))
    elif VARIANT=="box":
        d.rounded_rectangle([90,250,660,520],18,fill=(60,30,40,255),outline=hx(ACCENT)+(255,),width=4)
        for i in range(5):
            x=130+i*102; y=300-(i%2)*26; d.rounded_rectangle([x,y,x+86,y+180],10,fill=(255,241,242,255) if i!=highlight else hx(ACCENT2)+(255,))
            d.line([x+14,y+34,x+72,y+34],fill=(120,80,90,255),width=4); d.line([x+14,y+58,x+62,y+58],fill=(160,120,130,255),width=4)
        d.rectangle([90,470,660,520],fill=hx(ACCENT)+(255,)); d.text((130,484),"MEMORY BOX · select · preserve",font=font(22,True),fill=(40,10,20))
    else:
        d.rounded_rectangle([48,226,700,520],26,fill=(255,255,255,16),outline=hx(ACCENT)+(190,),width=3)
        d.line([374,226,374,520],fill=(255,255,255,70),width=3)
        for i in range(4):
            x=82+(i%2)*330; y=252+(i//2)*132
            d.rounded_rectangle([x,y,x+270,y+108],16,fill=hx(ACCENT if i==highlight else ACCENT2)+(235,))
            d.text((x+20,y+18),f"Chapter {i+1}",font=font(25,True),fill=(8,20,35)); d.text((x+20,y+56),"story · route · highlight",font=font(19),fill=(8,20,35))
    for i,(big,lab) in enumerate(STATS):
        y=226+i*104; d.rounded_rectangle([730,y,1152,y+88],24,fill=(255,255,255,18),outline=(255,255,255,55),width=2)
        d.text((756,y+12),big,font=font(38,True),fill=hx(ACCENT)); d.text((756,y+56),lab,font=font(19),fill=(203,213,225))
    y=548
    for name,val in ROWS:
        d.rounded_rectangle([48,y,1152,y+52],18,fill=(255,255,255,14))
        d.text((72,y+13),name,font=font(21,True),fill=(241,245,249)); d.text((1128-d.textlength(val,font=font(21,True)),y+13),val,font=font(21,True),fill=hx(ACCENT)); y+=62
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0,1).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(p/5,p%4) for p in range(6)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=420,loop=0)
    print("wrote assets/print.png and assets/demo.gif")
if __name__=="__main__": main()
