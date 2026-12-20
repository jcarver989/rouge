import re
from functools import lru_cache
from pathlib import Path

import numpy as np
import skia as sk

W, H = 1920, 1080


def palette(name):
    source = Path("../crates/rouge-theme/src/palette.rs").read_text()
    body = source.split("const " + name + ": UiPalette = UiPalette {")[1].split("};")[0]
    return dict(re.findall(r"(\w+): Rgba::rgb\(0x(\w+)\)", body))


dark = palette("NISENE_DARK")
WHITE = dark["text"]
MINT = dark["accent_ink"]
DARK = dark["canvas"]
fonts = Path("../crates/rouge-widgets/assets/fonts")
types = [
    sk.Typeface.MakeFromFile(str(fonts / f))
    for f in [
        "inter/InterDisplay-SemiBold.ttf",
        "inter/Inter-Regular.ttf",
        "lilex/Lilex-Regular.ttf",
        "inter/Inter-Medium.ttf",
    ]
]
sample = sk.SamplingOptions(sk.FilterMode.kLinear, sk.MipmapMode.kLinear)


def sat(x):
    return min(1.0, max(0.0, x))


def sm(x):
    x = sat(x)
    return x * x * (3.0 - 2.0 * x)


def smooth(t, a, b):
    return sm((t - a) / (b - a))


def ease(t, a, b):
    return 1.0 - (1.0 - sat((t - a) / (b - a))) ** 4


def mix(a, b, x):
    return a + (b - a) * x


def col(h, a=1.0):
    return int(h, 16) + (round(255 * sat(a)) << 24)


def paint(h, a=1.0, w=0.0):
    p = sk.Paint(AntiAlias=True, Color=col(h, a))
    if w:
        p.setStyle(sk.Paint.kStroke_Style)
        p.setStrokeWidth(w)
        p.setStrokeCap(sk.Paint.kRound_Cap)
        p.setStrokeJoin(sk.Paint.kRound_Join)
    return p


def box(x, y, w, h, r=0.0, c=WHITE, a=1.0, b=0.0):
    if a > 0:
        C.drawRoundRect(sk.Rect.MakeXYWH(x, y, w, h), r, r, paint(c, a, b))


def line(x, y, u, v, c=WHITE, a=1.0, b=2.0):
    if a > 0:
        C.drawLine(x, y, u, v, paint(c, a, b))


def dot(x, y, r, c=WHITE, a=1.0, w=0.0):
    if a > 0 and r > 0:
        C.drawCircle(x, y, r, paint(c, a, w))


def fill(c=DARK, a=1.0):
    if a > 0:
        C.drawColor(col(c, a))


def glow(x, y, size, c, a):
    if a <= 0 or size <= 0:
        return
    p = sk.Paint()
    p.setShader(
        sk.GradientShader.MakeRadial(
            (x, y), size, [col(c, a), col(c, a * 0.28), col(c, 0)], [0, 0.52, 1]
        )
    )
    C.drawPaint(p)


def push(x=0.0, y=0.0, z=1.0, angle=0.0):
    C.save()
    C.translate(x, y)
    C.scale(z, z)
    if angle:
        C.rotate(angle)


def pop():
    C.restore()


def zoom(z, x=960.0, y=540.0):
    push(x * (1.0 - z), y * (1.0 - z), z)


@lru_cache(1200)
def font(sz, f):
    ff = sk.Font(types[f], sz)
    ff.setSubpixel(True)
    ff.setLinearMetrics(True)
    ff.setHinting(sk.FontHinting.kNone)
    return ff


@lru_cache(2400)
def widths(s, sz, f):
    ff = font(sz, f)
    return ff.getWidths(ff.textToGlyphs(s))


def track(sz, f):
    return [-0.021, -0.018, 0.0, -0.018][f] * sz


def measure(s, sz, f=0, sp=None):
    if not s:
        return 0.0
    return sum(widths(s, sz, f)) + (len(s) - 1) * (track(sz, f) if sp is None else sp)


def txt(s, x, y, sz=64, c=WHITE, f=0, a=1.0, align="left", sp=None):
    if not s or a <= 0:
        return
    ff = font(sz, f)
    p = paint(c, a)
    sp = track(sz, f) if sp is None else sp
    if align != "left":
        x -= measure(s, sz, f, sp) * (0.5 if align == "center" else 1.0)
    if sp == 0:
        C.drawString(s, x, y, ff, p)
        return
    for ch, w in zip(s, widths(s, sz, f)):
        C.drawString(ch, x, y, ff, p)
        x += w + sp


def mid(s, y, sz=90, c=WHITE, f=0, a=1.0, x=960.0, sp=None):
    txt(s, x, y, sz, c, f, a, "center", sp)


def stroke(points, c=WHITE, a=1.0, w=2.0):
    if a <= 0 or len(points) < 2:
        return
    p = sk.Path()
    p.moveTo(*points[0])
    for v in points[1:]:
        p.lineTo(*v)
    C.drawPath(p, paint(c, a, w))


def poly(points, c=WHITE, a=1.0):
    if a <= 0:
        return
    p = sk.Path()
    p.moveTo(*points[0])
    for v in points[1:]:
        p.lineTo(*v)
    p.close()
    C.drawPath(p, paint(c, a))


def cb_mark(cx, cy, size, c1=WHITE, c2=None, a=1.0, split=0.0):
    if a <= 0:
        return
    c2 = c2 or c1
    s = size / 24.0
    dx = split * size * 0.34
    dy = split * size * 0.24
    upper = [(20, 6), (22, 0), (4, 0), (0, 18), (4, 18), (6, 6)]
    lower = [(20, 6), (18, 18), (4, 18), (2, 24), (20, 24), (24, 6)]
    push(cx - size * 0.5 - dx, cy - size * 0.5 - dy, s)
    poly(upper, c1, a)
    pop()
    push(cx - size * 0.5 + dx, cy - size * 0.5 + dy, s)
    poly(lower, c2, a)
    pop()


@lru_cache(48)
def image(name):
    return sk.Image.open("build/" + name + ".png")


def pointer(x, y, t, c=WHITE):
    if 0 <= t < 0.75:
        u = ease(t, 0, 0.8)
        dot(x, y, 6 + 54 * u, MINT, 1 - u, 4)
        dot(x, y, 4 + 45 * u, MINT, (1 - u) * 0.27)
    push(x, y, 1 - 0.22 * max(0, 1 - abs(t) * 8))
    p = sk.Path()
    p.moveTo(0, 0)
    for v in [(6, 45), (16, 32), (27, 51), (36, 46), (25, 27), (41, 26)]:
        p.lineTo(*v)
    p.close()
    C.drawPath(p, paint(DARK, 1, 5))
    C.drawPath(p, paint(c))
    pop()


def check(x, y, u, c=MINT):
    if u <= 0:
        return
    dot(x, y, 23, c, 0.14 * u)
    dot(x, y, 23, c, u, 2.2)
    stroke([(x - 10, y), (x - 3, y + 7), (x + 11, y - 8)], c, u, 4)


def begin(w):
    global pixels, width, height, surface, C
    width = w
    height = w * 9 // 16
    pixels = np.zeros((height, width, 4), np.uint8)
    surface = sk.Surface(pixels, colorType=sk.ColorType.kBGRA_8888_ColorType)
    C = surface.getCanvas()
    C.scale(width / W, width / W)
