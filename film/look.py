import math
import re
from functools import lru_cache
from pathlib import Path

import numpy as np
import skia as sk

import design as d
from design import (
    box,
    dot,
    ease,
    fill,
    measure,
    pop,
    push,
    smooth,
    txt,
)

BG = "060908"
FG = "F5F8F6"
ICE = "9CCCFB"
MINT = "93F2BC"
GREY = "A7B3AE"
DIM = "5D6964"
CORAL = "FFA893"
LILAC = "C8B5FF"
GOLD = "FFD399"
BRAND = Path("../../app/crates/desktop/src/brand.rs").read_text()
MARK = re.search(r'const MARK: &str = "([^"]+)"', BRAND).group(1)
WORDMARK = re.search(r'const WORDMARK: &str = "([^"]+)"', BRAND).group(1)
WORDMARK_SIZE = (6485.0, 1080.0)
REPOSITORY = "github.com/jcarver989/rouge"


@lru_cache(8)
def atmosphere(color, cx=0.716, cy=0.49):
    rng = np.random.default_rng(55)
    y, x = np.mgrid[0:540, 0:960].astype("f")
    x /= 960
    y /= 540
    v = (
        np.exp(-((x - cx) ** 2 * 7 + (y - cy) ** 2 * 4)) * 0.88
        + np.exp(-((x - 0.9) ** 2 * 13 + (y - 1) ** 2 * 9)) * 0.36
    )
    rgb = np.array([int(color[i : i + 2], 16) for i in (0, 2, 4)])
    pixels = np.zeros((540, 960, 4), np.uint8)
    pixels[:, :, :3] = np.clip(
        np.array([6, 9, 8]) + v[:, :, None] * rgb + rng.normal(0, 0.85, (540, 960, 1)),
        0,
        255,
    )
    pixels[:, :, 3] = 255
    return sk.Image.fromarray(pixels, colorType=sk.ColorType.kRGBA_8888_ColorType)


def backdrop(color="092B21", alpha=1, cx=0.716, cy=0.49):
    d.C.drawImageRect(
        atmosphere(color, cx, cy),
        sk.Rect.MakeWH(1920, 1080),
        d.sample,
        d.paint(FG, alpha),
    )


def words(s, t, x, y, size=90, c=FG, face=0, align="left", alpha=1):
    u = ease(t, 0, 0.64)
    if not u or alpha <= 0:
        return
    push()
    d.C.clipRect(sk.Rect.MakeXYWH(0, y - size * 1.13, 1920, 1.42 * size))
    txt(s, x, y + size * (1 - u) * 1.22, size, c, face, alpha * min(1, u * 1.6), align)
    pop()


def title(s, t, y, size=90, c=FG, face=0, alpha=1):
    words(s, t, 960, y, size, c, face, "center", alpha)


def fade(t, a, b, c=None, e=None, span=0.5):
    out = 1 if c is None else 1 - smooth(t, c, e if e is not None else c + span)
    return smooth(t, a, b) * out


def transition(t, tail=0.36):
    fill(BG, smooth(t, -tail, 0))


@lru_cache(8)
def outline(source):
    path = sk.Path()
    tokens = re.findall(r"[MLHVCZ]|-?\d+\.?\d*", source)
    i = 0
    x = y = 0.0
    command = "M"
    while i < len(tokens):
        if tokens[i].isalpha():
            command = tokens[i]
            i += 1
            if command == "Z":
                path.close()
            continue
        if command in "ML":
            x, y = float(tokens[i]), float(tokens[i + 1])
            i += 2
            path.moveTo(x, y) if command == "M" else path.lineTo(x, y)
            command = "L"
        elif command == "H":
            x = float(tokens[i])
            i += 1
            path.lineTo(x, y)
        elif command == "V":
            y = float(tokens[i])
            i += 1
            path.lineTo(x, y)
        else:
            v = [float(k) for k in tokens[i : i + 6]]
            i += 6
            path.cubicTo(*v)
            x, y = v[4], v[5]
    return path


def mark(x, y, size, c=FG, a=1):
    if a <= 0:
        return
    push(x, y, size / 24)
    path = sk.Path(outline(MARK))
    path.setFillType(sk.PathFillType.kEvenOdd)
    d.C.drawPath(path, d.paint(c, a))
    pop()


def wordmark(x, y, height, c=FG, a=1):
    if a <= 0:
        return
    push(x, y, height / WORDMARK_SIZE[1])
    d.C.drawPath(outline(WORDMARK), d.paint(c, a))
    pop()


def lockup(cx, cy, height, c=FG, a=1):
    width = height * WORDMARK_SIZE[0] / WORDMARK_SIZE[1]
    icon = height * 0.74
    gap = height * 0.34
    x = cx - (icon + gap + width) / 2
    mark(x, cy - icon / 2, icon, c, a)
    wordmark(x + icon + gap, cy - height * 0.54, height, c, a)


def dashes(x, y, u, v, c=GREY, a=1, w=3, on=14, off=12, phase=0):
    if a <= 0:
        return
    p = d.paint(c, a, w)
    p.setPathEffect(sk.DashPathEffect.Make([on, off], phase))
    d.C.drawLine(x, y, u, v, p)


def picture(im, x, y, w, crop=None, r=24, edge=True, alpha=1, shade=0.12):
    if alpha <= 0:
        return 0
    src = sk.Rect.MakeXYWH(*(crop or (0, 0, im.width(), im.height())))
    h = w * src.height() / src.width()
    dest = sk.Rect.MakeXYWH(x, y, w, h)
    if edge:
        for i in (30, 16, 6):
            box(x - i, y - i + 10, w + i * 2, h + i * 2, r + i, "000000", shade * alpha)
    push()
    if r:
        d.C.clipRRect(sk.RRect.MakeRectXY(dest, r, r), True)
    d.C.drawImageRect(
        im,
        src,
        dest,
        sk.SamplingOptions(sk.CubicResampler.Mitchell()),
        d.paint(FG, alpha),
    )
    pop()
    if edge:
        box(x, y, w, h, r, "DCF9ED", 0.22 * alpha, 1.6)
    return h


def arrow(x, y, t, c=FG, pressed=False, alpha=1):
    if alpha <= 0:
        return
    if 0 <= t < 0.75:
        u = ease(t, 0, 0.8)
        dot(x, y, 6 + 54 * u, MINT, (1 - u) * alpha, 4)
        dot(x, y, 4 + 45 * u, MINT, (1 - u) * 0.27 * alpha)
    push(x, y, 0.84 if pressed else 1)
    p = sk.Path()
    p.moveTo(0, 0)
    for v in [(6, 45), (16, 32), (27, 51), (36, 46), (25, 27), (41, 26)]:
        p.lineTo(*v)
    p.close()
    d.C.drawPath(p, d.paint(BG, alpha, 5))
    d.C.drawPath(p, d.paint(c, alpha))
    pop()


def screen(reel, t, x, y, w, crop=None, r=24, edge=True, alpha=1, cursor=True):
    h = picture(reel.still(t), x, y, w, crop, r, edge, alpha)
    if not cursor or alpha <= 0:
        return h
    _, px, py, pressed = reel.at(t)
    cx, cy, cw, _ = crop or (0, 0, 1920, 1080)
    k = w / cw
    sx, sy = x + (px * 1.5 - cx) * k, y + (py * 1.5 - cy) * k
    if x - 60 < sx < x + w + 20 and y - 60 < sy < y + h + 20:
        last = max(
            (m for m in reel.presses if m <= t),
            default=-9,
        )
        push(sx, sy, max(0.75, k * 1.5))
        arrow(0, 0, t - last, FG, pressed, alpha)
        pop()
    return h


RUST = {
    "fn": LILAC,
    "let": LILAC,
    "move": LILAC,
    "impl": LILAC,
    "return": LILAC,
    "var": LILAC,
    "for": LILAC,
    "const": LILAC,
}


def code(source, x, y, size=30, t=9, lead=1.5, alpha=1, hot=(), cold=0.3, names=()):
    for row, text in enumerate(source):
        u = ease(t - row * 0.045, 0, 0.5)
        if not u:
            continue
        glow = 1 if not hot else (1 if row in hot else cold)
        cx = x
        for part in re.findall(r'"[^"]*"|[A-Za-z_][\w]*|\d+\.?\d*|[^\w"]+', text):
            c = (
                MINT
                if part.startswith('"')
                else RUST[part]
                if part in RUST
                else ICE
                if part in names
                else GOLD
                if part[0].isdigit()
                else GREY
                if part.strip()
                in ("<", ">", "/>", "</", "=", "{", "}", "(", ")", ";", ",")
                else FG
            )
            txt(
                part,
                cx,
                y + row * size * lead + (1 - u) * 14,
                size,
                c,
                2,
                u * alpha * glow,
            )
            cx += measure(part, size, 2)


def chip(s, x, y, size=30, c=MINT, a=1, face=2, align="left", ink=None):
    if a <= 0:
        return 0
    w = measure(s, size, face) + size * 1.3
    if align == "center":
        x -= w / 2
    elif align == "right":
        x -= w
    h = size * 1.9
    box(x, y - h / 2, w, h, h / 2, BG, a * 0.82)
    box(x, y - h / 2, w, h, h / 2, c, a * 0.13)
    box(x, y - h / 2, w, h, h / 2, c, a * 0.6, 1.6)
    txt(s, x + size * 0.65, y + size * 0.35, size, ink or c, face, a)
    return w


def curve(points, c=FG, a=1, w=2, upto=1.0):
    if a <= 0 or upto <= 0:
        return
    p = sk.Path()
    p.moveTo(*points[0])
    p.cubicTo(*points[1], *points[2], *points[3])
    if upto < 1:
        m = sk.PathMeasure(p, False)
        q = sk.Path()
        m.getSegment(0, m.getLength() * upto, q, True)
        p = q
    d.C.drawPath(p, d.paint(c, a, w))


def along(points, u):
    (a, b, c, e) = points
    k = 1 - u
    return tuple(
        k**3 * a[i] + 3 * k * k * u * b[i] + 3 * k * u * u * c[i] + u**3 * e[i]
        for i in (0, 1)
    )


def wave(t, k=1.0):
    return math.sin(t * k * math.tau)
