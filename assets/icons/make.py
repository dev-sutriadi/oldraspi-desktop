#!/usr/bin/env python3
"""Ruztpi icons. Original artwork on a 32x32 grid.

    python3 make.py        # writes <name>.svg, <name>-{16,32,48}.png and <name>-{16,32}.argb

Needs cairosvg and Pillow.
The .argb files are little-endian 0xAARRGGBB words, the layout of _NET_WM_ICON.
"""
import os
INK='#3a1020';R='#b8143c';RL='#ec5a80';RD='#7b0a2c';G='#3f8f3a';GL='#8ccb52';GD='#1f5a2a';C='#fff3dc';CD='#e0c8a8';W='#ffffff';P='#5a2038'
def r(x,y,w,h,f,rx=0,s=None,sw=2): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{f}"'+(f' stroke="{s}" stroke-width="{sw}"' if s else '')+'/>'
def p(d,f,s=None,sw=2,x=''): return f'<path d="{d}" fill="{f}"'+(f' stroke="{s}" stroke-width="{sw}" stroke-linejoin="round" stroke-linecap="round"' if s else '')+f' {x}/>'
def c(x,y,q,f): return f'<circle cx="{x}" cy="{y}" r="{q}" fill="{f}"/>'
def box(x,y,w,h,f,rx=2): return r(x,y,w,h,INK,rx+1)+r(x+2,y+2,w-4,h-4,f,max(rx-1,0))
ROWS=[(0,[-5.4,0,5.4]),(4.4,[-8,-2.7,2.7,8]),(9,[-6.4,0,6.4]),(13.2,[-3.4,3.4]),(16,[0])]
def berry(cx,cy,s=1,rot=0,hi=True):
    cc=[(x,y) for y,xs in ROWS for x in xs]
    o=''.join(c(x,y,3.6+2/s,INK) for x,y in cc)
    o+=''.join(c(x,y,3.7,RD) for x,y in cc)+p('M-6 1L6 1L8 5L0 17L-8 5Z',RD)
    o+=''.join(c(x-.3,y-.4,2.75,R) for x,y in cc)
    if hi:o+=''.join(c(x-.9,y-1.1,1.1,RL) for x,y in cc)
    return f'<g transform="translate({cx} {cy}) rotate({rot}) scale({s})">{o}</g>'
def leaf(cx,cy,s=1,rot=0):
    # satu daun, pangkal di 0,0, mengarah ke kanan atas
    return f'<g transform="translate({cx} {cy}) rotate({rot}) scale({s})">'+p('M0 0C1 -7 7 -9 14 -8C13 -1 8 3 0 0Z',G,INK,2/s)+p('M2 -1.4C5 -5 8 -6 12 -7C8 -7.6 3 -6 2 -1.4Z',GL)+'</g>'
def mini(cx,cy,q=4.2):  # beri kecil dari butiran, terbaca pada 16 px
    k=q/4.2;pts=[(-2.6,-1.6),(0,-2.2),(2.6,-1.6),(-2.6,1.6),(0,1),(2.6,1.6),(-1.3,4.2),(1.3,4.2)]
    o=''.join(c(cx+x*k,cy+y*k,2.5*k,RD) for x,y in pts)+''.join(c(cx+x*k,cy+y*k,1.45*k,R) for x,y in pts)+''.join(c(cx+x*k-.4*k,cy+y*k-.4*k,.65*k,RL) for x,y in pts)
    return o+p(f'M{cx} {cy-3.6*k}C{cx+.5*k} {cy-6.6*k} {cx+3*k} {cy-7*k} {cx+5*k} {cy-6.8*k}C{cx+4.6*k} {cy-4.4*k} {cx+2.4*k} {cy-3.2*k} {cx} {cy-3.6*k}Z',G)
I={}
I['desktop']=p('M15 9C14 6 12 4 9 3',"none",INK,4)+p('M15 9C14 6 12 4 9 3',"none",G,1.6)+berry(15,12,.92,8)+leaf(16,9.5,.95,0)
I['fileman']=p('M2 26V6Q2 4 4 4H12L15 8H28Q30 8 30 10V26Q30 28 28 28H4Q2 28 2 26Z',INK)+p('M4 26V6H11L14 10H28V26Z',RD)+r(6,8,6,2,RL)+r(4,13,24,13,R)+r(4,13,24,2,RL)+leaf(12,24,.8,8)
I['calc']=box(4,2,24,28,R)+r(6,4,20,2,RL)+r(8,7,16,6,INK)+r(8,8,16,5,C)+r(18,9,2,3,INK)+r(21,9,2,3,INK)+''.join(c(x,y,2.3,GL if x==22 else C) for y in(17.5,24.5) for x in(10,16,22))
I['terminal']=box(0,4,32,26,CD)+r(2,6,28,4,R)+r(4,10,24,16,INK)+p('M8 14L12 18L8 22',"none",GL,2.6)+r(16,20,8,2,RL)
I['cpanel']=box(2,2,28,28,C)+''.join(r(x,6,2,20,P) for x in(7,15,23))+''.join(r(x-2,y-2,6,8,INK,1)+r(x-1,y-1,4,6,f) for x,y,f in((7,18,RL),(15,10,GL),(23,14,RL)))
I['picview']=box(0,2,32,28,CD)+r(4,6,24,20,'#bfe3f2')+c(11,12,2.6,'#ffd24a')+p('M4 26V21L11 16L17 21L22 17L28 21V26Z',G)+p('M4 26V23L10 19L17 26Z',GD)+mini(21,18,4.8)+p('M4 6H28V26H4Z',"none",INK,1)
I['editor']=p('M5 2H20L27 9V30H5Z',INK)+p('M7 4H19V10H25V28H7Z',W)+p('M20 5L24 9H20Z',CD)+r(9,12,12,2,CD)+r(9,17,10,2,CD)+r(9,22,7,2,CD)+p('M16 26L17 21L27 11L31 15L21 25Z',INK)+p('M18.7 21.8L27 13.6L28.6 15.2L20.3 23.4Z',R)+p('M25.4 15.2L27 13.6L28.6 15.2L27 16.8Z',GL)
I['solitaire']=f'<g transform="rotate(-12 12 18)">{box(3,5,17,23,RD)}{r(6,8,11,17,RL)}</g>'+box(10,2,20,28,W)+mini(20,16.5,5.6)+r(13,5,2,4,R)+r(25,23,2,4,R)
def blk(x,y,f,l): return r(x,y,8,8,INK)+r(x+1,y+1,6,6,f)+r(x+1,y+1,6,1.6,l)
I['blocks']=r(2,2,28,28,INK,2)+''.join(blk(4+8*a,4+8*b,f,l) for a,b,f,l in((1,0,GL,'#c8ee96'),(0,1,R,RL),(1,1,GL,'#c8ee96'),(2,1,GL,'#c8ee96'),(0,2,R,RL),(1,2,R,RL),(2,2,C,W)))
I['marberry']=r(7,27,8,4,INK,2)+r(17,27,8,4,INK,2)+berry(16,11.5,1.02,0)+leaf(15,9.5,.8,-4)+r(11,13,4,6,W,2)+r(18,13,4,6,W,2)+r(13,14.5,2,4,INK)+r(20,14.5,2,4,INK)+p('M13 22Q16.5 25 20 21.6',"none",INK,1.8)
I['browser']=c(16,17,14,INK)+c(16,17,12,'#8fd0ea')+p('M6 11C9 7 13 5 16 5C18 8 14 10 15 13C12 17 8 15 6 18C4 17 4 14 6 11Z',G)+p('M18 17C22 14 27 15 28 17C28 22 24 27 20 28C19 25 16 22 18 17Z',G)+p('M20 8C23 8 25 10 26 12C23 13 20 11 20 8Z',G)+mini(12,21,4.6)

def render():
    import io, cairosvg
    from PIL import Image
    here = os.path.dirname(os.path.abspath(__file__))
    for name, body in I.items():
        svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="32" height="32">{body}</svg>\n'
        open(f"{here}/{name}.svg", "w").write(svg)
        for n in (16, 32, 48):
            png = cairosvg.svg2png(bytestring=svg.encode(), output_width=n, output_height=n)
            open(f"{here}/{name}-{n}.png", "wb").write(png)
            if n < 48:
                rgba = Image.open(io.BytesIO(png)).convert("RGBA").tobytes()
                argb = bytearray(rgba)
                argb[0::4], argb[2::4] = rgba[2::4], rgba[0::4]
                open(f"{here}/{name}-{n}.argb", "wb").write(argb)


if __name__ == "__main__":
    render()
