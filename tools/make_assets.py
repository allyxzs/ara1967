#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (250, 204, 21)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'French Mother Sauces Notebook'
SUB = 'The five mother sauces and their derivatives, scaled to your pan.'
STATS = [('Simmer (min)', 20), ('Milk (ml)', 1000), ('Butter (g)', 60), ('Derivatives', 3)]
N = 1967

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    # Sauce ladle family tree: one mother ladle branching to five.
    cols = [(248,250,252), (253,230,138), (180,83,9), (251,191,36), (239,68,68)]
    top_y = cy - 78*s
    d.line([cx, top_y+26*s, cx, cy-16*s], fill=ACC, width=max(2, int(4*s)))
    d.line([cx-112*s, cy-16*s, cx+112*s, cy-16*s], fill=ACC, width=max(2, int(4*s)))
    def ladle(x, y, r, col):
        d.line([x, y-r, x+r*0.9, y-r*2.5], fill=MUT, width=max(2, int(6*s)))
        d.ellipse([x-r, y-r, x+r, y+r], fill=PANEL, outline=col, width=3)
        d.ellipse([x-r+7*s, y-r+7*s, x+r-7*s, y+r-7*s], fill=col)
        d.ellipse([x-r*0.4, y-r*0.55, x+r*0.1, y-r*0.2], fill=(255,255,255))
    ladle(cx, top_y, 30*s, ACC)
    for i, col in enumerate(cols):
        x = cx + (-112 + i*56)*s
        bob = 3*math.sin(phase + i*1.3)*s
        d.line([x, cy-16*s, x, cy+8*s+bob], fill=ACC, width=max(2, int(4*s)))
        ladle(x, cy+42*s+bob, 26*s, col)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
