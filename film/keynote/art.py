from functools import lru_cache

import numpy as np
import skia as sk

import design as d
from design import (
    box,
    col,
    paint,
    pop,
    push,
    sat,
    smooth,
)
from reel import Reel

from .timing import CAPTURES, WORK

BLACK = "060608"
WHITE = "FBFAF7"
RED = "FF503B"
ICE = "79DFFF"
PALE = "CDCBD0"
GOLD = "FBD4A2"
MUTED = "999AA3"
PHOTO = Reel(CAPTURES / "photo")
CANVAS = Reel(CAPTURES / "canvas")
RIDGE = Reel(CAPTURES / "keynote/daybreak")
BRAND = sk.SVGDOM.MakeFromStream(sk.FILEStream("keynote/contextbridge.svg"))
BRAND.setContainerSize(sk.Size(7650, 1080))


def fade(t, start, end, r=0.38):
    return smooth(t, start, start + r) * (1 - smooth(t, end - r, end))


def travel(t, a, b):
    u = sat((t - a) / (b - a))
    return u**3 * (10 + u * (6 * u - 15))


def rect(x, y, w, h):
    return sk.Rect.MakeXYWH(x, y, w, h)


def clip(x, y, w, h, r=0):
    push()
    if r:
        d.C.clipRRect(sk.RRect.MakeRectXY(rect(x, y, w, h), r, r), True)
    else:
        d.C.clipRect(rect(x, y, w, h))


def ramp(x, y, X, Y, colors, at=None):
    p = sk.Paint(AntiAlias=True)
    p.setShader(sk.GradientShader.MakeLinear([(x, y), (X, Y)], colors, at))
    return p


def shade(y, Y, a=0.9, color=BLACK):
    d.C.drawPaint(ramp(0, y, 0, Y, [col(color, 0), col(color, a)]))


def stripe(x, y, w, h, colors):
    d.C.drawRect(rect(x, y, w, h), ramp(x, y, x, y + h, colors))


@lru_cache(512)
def typeset(s, size, face, spacing):
    f = d.font(size, face)
    widths = d.widths(s, size, face)
    track = spacing * size
    pos = np.cumsum([0] + [w + track for w in widths])
    b = sk.TextBlobBuilder()
    b.allocRunPosH(f, f.textToGlyphs(s), pos[:-1].tolist(), 0)
    return b.make(), pos[-1] - track


def text(s, x, y, size, color=WHITE, a=1, align="center", face=0, spacing=None):
    if a <= 0 or not s:
        return
    if spacing is None:
        spacing = [-0.035, -0.026, -0.026, -0.027][face]
    blob, w = typeset(s, size, face, spacing)
    if align == "center":
        x -= w * 0.5
    if align == "right":
        x -= w
    d.C.drawTextBlob(blob, x, y, paint(color, a) if isinstance(color, str) else color)


def line_in(
    t, start, end, s, y=572, size=99, color=WHITE, x=960, align="center", face=0
):
    if start <= t < end:
        a = fade(t, start, end, 0.22)
        for i, row in enumerate(s.splitlines()):
            text(row, x, y + i * 1.17 * size, size, color, a, align, face)


def code(s, y, word, size=52, a=1, x=960, align="center", highlight=RED):
    lead, _, tail = s.partition(word)
    track = -0.028
    adv = d.widths("x", size, 2)[0] + track * size
    if align == "center":
        x -= len(s) * adv * 0.5
    for string, color in [(lead, PALE), (word, highlight), (tail, PALE)]:
        text(string, x, y, size, color, a, "left", 2, track)
        x += len(string) * adv


def brand(x, y, w, a=1):
    if a <= 0:
        return
    push(x - w / 2, y - w / 7650 * 540, w / 7650)
    d.C.saveLayerAlpha(rect(-1, -1, 7652, 1082), round(255 * sat(a)))
    BRAND.render(d.C)
    pop()
    pop()


TRILINEAR = sk.SamplingOptions(sk.FilterMode.kLinear, sk.MipmapMode.kLinear)


@lru_cache(10)
def plate(name):
    image = sk.Image.open(str(WORK / name)).makeRasterImage()
    if name in ("atom.png", "silicon.png", "enamel.png"):
        return image.withDefaultMipmaps()
    return image


def picture(im, x, y, w, h=None, a=1, src=None, r=0):
    if a <= 0 or w <= 0:
        return
    if isinstance(im, str):
        im = plate(im)
    area = rect(*src) if src else rect(0, 0, im.width(), im.height())
    if h is None:
        h = w * area.height() / area.width()
    if r:
        clip(x, y, w, h, r)
    sampling = TRILINEAR if im.hasMipmaps() else d.sample
    d.C.drawImageRect(im, area, rect(x, y, w, h), sampling, paint(WHITE, a))
    if r:
        pop()


def cursor(x, y, scale=1, a=1):
    if a <= 0:
        return
    push(x, y, scale)
    p = sk.Path().addPoly(
        [(0, 0), (4, 42), (15, 31), (26, 49), (34, 44), (23, 26), (39, 25)], True
    )
    d.C.drawPath(p, paint(BLACK, a, 5))
    d.C.drawPath(p, paint(WHITE, a))
    pop()


def screen(reel, rt, x, y, w, r=18, a=1, mouse=0, edge=True):
    if a <= 0:
        return
    h = w * 9 / 16
    picture(reel.still(rt), x, y, w, r=r, a=a)
    if edge:
        box(x, y, w, h, r, WHITE, 0.145 * a, 1.55)
    if mouse:
        _, u, v, down = reel.at(rt)
        if v > 720:
            return
        cx, cy = x + u * w / 1280, y + v * w / 1280
        cursor(cx, cy, min(1.28, w / 1500) * (0.84 if down else 1), mouse * a)


def mountain(t, a=1, zoom=1.08, center=530, word=0):
    scale = 0.8 * zoom
    x = 960 - 1200 * scale
    y = center - 820 * scale
    push(x, y, scale)

    def landscape():
        if a < 1:
            picture("night.jpg", 0, 0, 2400)
        if a > 0:
            picture("light.jpg", 0, 0, 2400, a=a)

    landscape()
    if word > 0:
        text("Rouge", 1200, 748 + 290 * (1 - word), 532, BLACK, word, spacing=-0.058)
        push()
        d.C.clipPath(ridge(), True)
        landscape()
        pop()
    pop()
    shade(614, 1060, 0.84)


@lru_cache(1)
def ridge():
    skyline = np.load(WORK / "skyline.npy")
    return sk.Path().addPoly(
        [(0, 1650)]
        + [(i, float(v) + 0.5) for i, v in enumerate(skyline)]
        + [(2400, 1650)],
        True,
    )


def light(x, y, r, color, a):
    if a <= 0:
        return
    p = sk.Paint()
    p.setShader(
        sk.GradientShader.MakeRadial(
            (x, y),
            r,
            [col(color, a), col(color, 0.29 * a), col(color, 0)],
            [0, 0.39, 1],
        )
    )
    d.C.drawRect(rect(x - r, y - r, 2 * r, 2 * r), p)


def trace(points, color, q, a=1, weight=2):
    if q <= 0 or a <= 0:
        return
    curve = sk.Path().moveTo(*points[0]).cubicTo(*points[1], *points[2], *points[3])
    measure = sk.PathMeasure(curve, False)
    end = measure.getLength() * sat(q)
    visible = sk.Path()
    measure.getSegment(0, end, visible, True)
    d.C.drawPath(visible, paint(color, a, weight))
    tip, _ = measure.getPosTan(end)
    light(*tip, 34, color, a * 0.56)
    d.dot(*tip, weight * 1.8, WHITE, a)
