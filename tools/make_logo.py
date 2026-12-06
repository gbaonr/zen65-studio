"""Render the Zen65 Studio logo: midnight squircle, top-down keycap, gold->orange geometric Z, star sparkle.
Usage: python make_logo.py <out_dir>"""
import sys, math
from PIL import Image, ImageDraw, ImageFilter, ImageChops

S = 1024
out = sys.argv[1]


def vgradient(w, h, top, bottom):
    g = Image.new("RGBA", (w, h))
    px = g.load()
    for y in range(h):
        t = y / (h - 1)
        c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(4))
        for x in range(w):
            px[x, y] = c
    return g


def dgradient(w, h, a, b):
    """Diagonal gradient from top-left (a) to bottom-right (b)."""
    g = Image.new("RGBA", (w, h))
    px = g.load()
    for y in range(h):
        for x in range(w):
            t = (x + y) / (w + h - 2)
            px[x, y] = tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(4))
    return g


def rrect_mask(box, r):
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).rounded_rectangle(box, r, fill=255)
    return m


img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

# 1. Squircle tile with midnight gradient
tile = rrect_mask((24, 24, S - 24, S - 24), 230)
img.paste(vgradient(S, S, (24, 22, 40, 255), (10, 11, 18, 255)), (0, 0), tile)

# 2. Nebula glows (orange bottom-left, violet top-right), clipped to the tile
glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
gd = ImageDraw.Draw(glow)
gd.ellipse((-120, 520, 520, 1160), fill=(255, 112, 40, 120))
gd.ellipse((560, -160, 1180, 460), fill=(150, 110, 255, 110))
glow = glow.filter(ImageFilter.GaussianBlur(120))
glow.putalpha(ImageChops.multiply(glow.getchannel("A"), tile))
img = Image.alpha_composite(img, glow)

# 3. Tiny background stars
sd = ImageDraw.Draw(img)
for (x, y, r, a) in [(160, 190, 4, 170), (850, 760, 3, 140), (205, 820, 3, 120), (880, 230, 3, 110), (120, 520, 2, 120), (900, 520, 2, 100)]:
    sd.ellipse((x - r, y - r, x + r, y + r), fill=(255, 255, 255, a))

# 4. Keycap: drop shadow, skirt, sculpted top face, rim highlight
shadow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(shadow).rounded_rectangle((222, 262, 802, 842), 120, fill=(0, 0, 0, 170))
img = Image.alpha_composite(img, shadow.filter(ImageFilter.GaussianBlur(28)))

skirt = rrect_mask((212, 222, 812, 822), 118)
img.paste(vgradient(S, S, (36, 38, 52, 255), (14, 15, 21, 255)), (0, 0), skirt)

face = rrect_mask((262, 242, 762, 722), 92)
img.paste(vgradient(S, S, (50, 53, 70, 255), (26, 28, 38, 255)), (0, 0), face)

rim = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(rim).rounded_rectangle((262, 242, 762, 722), 92, outline=(255, 255, 255, 46), width=3)
ImageDraw.Draw(rim).rounded_rectangle((212, 222, 812, 822), 118, outline=(255, 200, 150, 40), width=3)
ImageDraw.Draw(rim).rounded_rectangle((26, 26, S - 26, S - 26), 228, outline=(255, 205, 150, 60), width=4)
img = Image.alpha_composite(img, rim)

# 5. Geometric Z (three strokes, round caps) filled with a gold -> orange gradient
zm = Image.new("L", (S, S), 0)
zd = ImageDraw.Draw(zm)
W = 54
pts = [(372, 362), (652, 362), (372, 602), (652, 602)]
for a, b in [(pts[0], pts[1]), (pts[1], pts[2]), (pts[2], pts[3])]:
    zd.line([a, b], fill=255, width=W)
for (x, y) in pts:
    zd.ellipse((x - W / 2, y - W / 2, x + W / 2, y + W / 2), fill=255)

# soft glow under the Z
zglow = Image.new("RGBA", (S, S), (255, 120, 40, 0))
zglow.putalpha(zm.filter(ImageFilter.GaussianBlur(30)).point(lambda v: int(v * 0.55)))
img = Image.alpha_composite(img, zglow)

zfill = dgradient(S, S, (255, 230, 175, 255), (240, 80, 18, 255))
zlayer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
zlayer.paste(zfill, (0, 0), zm)
img = Image.alpha_composite(img, zlayer)

# glossy highlight on the upper part of the Z
hl = Image.new("RGBA", (S, S), (255, 255, 255, 0))
hm = ImageChops.multiply(zm, vgradient(S, S, (0, 0, 0, 255), (0, 0, 0, 0)).getchannel("A").point(lambda v: int(v * 0.16)))
hl.putalpha(hm)
img = Image.alpha_composite(img, hl)

# 6. Four-point star sparkle near the top-right of the cap
def sparkle(cx, cy, r, w):
    layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.polygon([(cx, cy - r), (cx + w, cy - w), (cx + r, cy), (cx + w, cy + w), (cx, cy + r), (cx - w, cy + w), (cx - r, cy), (cx - w, cy - w)], fill=(255, 250, 240, 255))
    g = layer.filter(ImageFilter.GaussianBlur(14))
    return Image.alpha_composite(g, layer)

img = Image.alpha_composite(img, sparkle(724, 292, 58, 12))

# Clip everything to the tile
img.putalpha(ImageChops.multiply(img.getchannel("A"), tile))

img.save(f"{out}/logo-1024.png")
for s in (512, 256, 128, 64):
    img.resize((s, s), Image.LANCZOS).save(f"{out}/logo-{s}.png")
img.resize((256, 256), Image.LANCZOS).save(f"{out}/zen65.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print("ok")
