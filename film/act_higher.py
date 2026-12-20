from functools import lru_cache
from pathlib import Path

import numpy as np
import skia as sk
from PIL import Image

import design as d
from act_chart import CEILING, CORNER, ORIGIN, REACT, RIGHT, built, chart
from design import box, dot, ease, fill, glow, line, mix, pop, push, smooth, txt, zoom
from look import (
    BG,
    FG,
    GREY,
    MINT,
    REPOSITORY,
    backdrop,
    fade,
    lockup,
    screen,
    words,
)
from reel import Reel

PHOTO = Image.open("demo/photo/assets/aoraki.jpg").convert("RGB")
SUMMIT = (0.171, 0.455)
RNG = np.random.default_rng(7)
DRIFT = RNG.uniform(-1, 1, (60, 3))


@lru_cache(4)
def reel(name):
    return Reel(name if Path("build", name, "index.tsv").exists() else "photo")


@lru_cache(1)
def negative():
    w = 2304
    h = round(w * PHOTO.height / PHOTO.width)
    rgb = np.asarray(PHOTO.resize((w, h), Image.LANCZOS))
    pixels = np.full((h, w, 4), 255, np.uint8)
    return rgb, pixels


def develop(stops):
    rgb, pixels = negative()
    v = (np.arange(256) / 255) ** 2.2 * 2**stops
    over = np.maximum(v - 0.4, 0)
    film = np.minimum(v, 0.4) + 0.6 * over / (over + 0.6)
    lut = np.round(film ** (1 / 2.2) * 255).astype(np.uint8)
    pixels[:, :, :3] = lut[rgb]
    return sk.Image.fromarray(pixels, colorType=sk.ColorType.kRGBA_8888_ColorType)


def mountain(t, stops, alpha):
    if alpha <= 0:
        return
    im = develop(round(stops * 40) / 40)
    k = 1920 / im.width() * (1.0 + 0.07 * smooth(t, 0, 12))
    w, h = im.width() * k, im.height() * k
    sx, sy = SUMMIT[0] * w, SUMMIT[1] * h
    x = min(0, max(1920 - w, 540 - sx))
    y = min(0, max(1080 - h, 610 - sy))
    d.C.drawImageRect(
        im,
        sk.Rect.MakeXYWH(x, y, w, h),
        sk.SamplingOptions(sk.CubicResampler.Mitchell()),
        d.paint(FG, alpha),
    )
    p = sk.Paint()
    p.setShader(
        sk.GradientShader.MakeLinear(
            [(0, 0), (0, 1080)],
            [d.col(BG, 0.72 * alpha), d.col(BG, 0.2 * alpha), d.col(BG, 0.86 * alpha)],
            [0, 0.5, 1],
        )
    )
    d.C.drawPaint(p)
    glow(1420, 620, 900, "04070A", 0.62 * alpha * smooth(t, 4.5, 7))
    return x + sx, y + sy


def spark(x, y, size, alpha=1, c=MINT):
    if alpha <= 0:
        return
    glow(x, y, size * 14, c, 0.2 * alpha)
    glow(x, y, size * 5, FG, 0.24 * alpha)
    dot(x, y, size, FG, alpha)
    for angle in (0, 90):
        push(x, y, 1, angle)
        box(-size * 3.4, -1.2, size * 6.8, 2.4, 1.2, FG, 0.5 * alpha)
        pop()


def higher(t):
    backdrop("11171B", 1, 0.5, 0.55)
    backdrop("0C3929", 0.55)
    climb = smooth(t, 9.3, 11.9)
    dawn = smooth(t, 15.6, 18.2)
    lift = 1500 * climb
    free = smooth(t, 6.1, 7.7)
    rise = smooth(t, 6.9, 9.3)
    if climb < 1:
        push(0, lift)
        zoom(1.03 + 0.03 * smooth(t, 0, 9), 1100, 500)
        chart(99, 1, ceiling=0, react=99, native=99)
        built(99, 1)
        for i in range(60):
            x = ORIGIN[0] + i * 26
            if x > RIGHT:
                break
            dx, dy, turn = DRIFT[i]
            push(
                x + 7 + dx * 30 * free,
                CEILING - (60 + 90 * abs(dy)) * free**1.6,
                1,
                turn * 70 * free,
            )
            box(
                -7,
                -1.5,
                14,
                3,
                1.5,
                FG,
                0.62 * (1 - free) + 0.9 * fade(t, 2.2, 2.8, 4.6, 5.4) * (1 - free),
            )
            pop()
        txt("the ceiling", RIGHT, CEILING + 52, 36, FG, 3, 0.8 * (1 - free), "right")
        glow(*CORNER, 460, MINT, 0.2)
        dot(*CORNER, 26, MINT)
        txt("Rouge", CORNER[0], CORNER[1] - 62, 96, MINT, 0, 1, "center")
        fx, fy = REACT[0] - 96, REACT[1] - 46
        ix, iy = mix(fx, CORNER[0], rise), mix(fy, CORNER[1], rise)
        wake = smooth(t, 6.3, 7.0)
        line(fx, fy, ix, iy, FG, 0.3 * rise * (1 - climb), 2)
        spark(ix, iy, mix(8, 13, wake), mix(0.55, 1, wake), FG)
        txt(
            "your idea",
            ix - 26,
            iy + 14,
            mix(24, 44, rise),
            FG,
            0,
            mix(0.6, 1, wake) * (1 - smooth(t, 8.6, 9.3)),
            "right",
        )
        pop()
        pop()
    if climb > 0 and dawn < 1:
        for i, (name, at, width, x, y, speed) in enumerate(
            [
                ("photo", 11.0, 600, 130, 520, 0.75),
                ("canvas", 12.0, 760, 610, 330, 1.0),
                ("amp", 13.1, 940, 900, 420, 1.3),
            ]
        ):
            a = ease(t, at, at + 0.9) * (1 - smooth(t, 15.4, 16.5))
            if not a:
                continue
            r = reel(name)
            start = (
                r.marks.get("zoom", r.marks.get("turn", r.marks.get("drag", 0))) - 0.5
            )
            rt = start + (t - at) % max(1.0, r.duration - start - 0.5)
            yy = y + 260 * (1 - ease(t, at, at + 1.6)) - (t - at) * 26 * speed
            screen(r, rt, x, yy, width, None, 18, True, a, False)
    sx, sy = 1380 * 1.06 - 66, mix(330, 250, climb)
    summit = mountain(t - 15.6, mix(-2.6, -0.55, smooth(t, 15.6, 23.5)), dawn)
    if climb >= 1 or dawn > 0:
        tx, ty = summit if summit else (sx, sy)
        ty -= 150
        land = smooth(t, 15.6, 19.5)
        spark(
            mix(sx, tx, land), mix(sy, ty, land), mix(13, 7, land), 1 - 0.2 * land, MINT
        )
    elif climb > 0:
        spark(
            sx,
            mix(CORNER[1] * 1.06 - 30 + lift, sy, smooth(climb, 0, 0.5)),
            13,
            1,
            MINT,
        )
    end(t - 22.0)
    fill(BG, smooth(t, 27.2, 28))


def end(t):
    if t < 0:
        return
    words("Rouge", t, 1040, 470, 236, FG, 0, "left")
    words("Aim higher.", t - 0.45, 1048, 610, 100, MINT, 0, "left")
    a = ease(t, 1.5, 2.3)
    lockup(1048 + 205, 790, 52, FG, a)
    txt(REPOSITORY, 1052, 884, 36, GREY, 2, ease(t, 1.8, 2.6))


def cover(t):
    fill(BG)
    summit = mountain(8, -0.7, 1)
    spark(summit[0], summit[1] - 150, 7, 0.8, MINT)
    end(9)
