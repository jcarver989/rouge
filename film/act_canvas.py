import math

import design as d
from design import box, ease, line, measure, pop, push, smooth, txt
from look import (
    BG,
    FG,
    GREY,
    ICE,
    MINT,
    backdrop,
    fade,
    picture,
    screen,
    transition,
    words,
)
from reel import Reel

REEL = Reel("canvas")
N = REEL.notes
MARK = REEL.marks
PLATE = (160, 34, 1600)
VIEW = [v * 1.5 for v in REEL.rect("viewport")]


def clock(t):
    if t < 6.0:
        return min(t + 0.6, MARK["pan"] - 0.05)
    if t < 12.7:
        return min(MARK["pan"] - 0.1 + (t - 6.0), MARK["rows"] - 0.05)
    if t < 17.3:
        return min(MARK["rows"] - 0.1 + (t - 12.7), MARK["rest"] + 0.3)
    return min(MARK["rest"] + 0.3 + (t - 17.3) * 0.5, REEL.duration - 0.05)


def meter(label, value, x, y, a=1, c=MINT, hot=0.0):
    if a <= 0:
        return 0
    w = measure(label, 30, 3) + measure(value, 34, 2) + 74
    box(x, y - 32, w, 64, 32, BG, a * 0.85)
    box(x, y - 32, w, 64, 32, c, a * (0.1 + 0.16 * hot))
    box(x, y - 32, w, 64, 32, c, a * 0.55, 1.6)
    txt(label, x + 26, y + 10, 30, GREY, 3, a)
    txt(value, x + 46 + measure(label, 30, 3), y + 12, 34, c, 2, a)
    return w + 18


def iso(cx, cy):
    push(cx, cy)
    d.C.skew(-0.5, 0)
    d.C.scale(1, 0.52)


def layers(t, alpha):
    if alpha <= 0:
        return
    open_ = ease(t, 0.15, 1.3)
    base = REEL.still(MARK["rows"] - 0.15)
    whole = REEL.still(MARK["whole"] + 0.3)
    cx, cy, w = 800, 610, 1040
    k = w / 1920
    vx, vy, vw, vh = (v * k for v in VIEW)
    drift = 130 * math.sin((t - 0.6) * 1.5) * smooth(t, 0.9, 1.6)
    iso(cx, cy + 190 * open_)
    picture(base, -w / 2, -w * 9 / 32, w, None, 14, True, alpha * 0.8)
    box(-w / 2 + vx, -w * 9 / 32 + vy, vw, vh, 0, BG, 0.85 * alpha)
    pop()
    iso(cx + drift, cy)
    big = vw * 1.5
    h = picture(
        whole,
        -big / 2 + 40,
        -big * VIEW[3] / VIEW[2] / 2,
        big,
        tuple(VIEW),
        10,
        False,
        alpha,
    )
    box(-big / 2 + 40, -h / 2, big, h, 10, ICE, 0.8 * alpha * open_, 3)
    pop()
    iso(cx, cy - 170 * open_)
    box(-w / 2 + vx, -w * 9 / 32 + vy, vw, vh, 6, MINT, 0.06 * alpha * open_)
    box(-w / 2 + vx, -w * 9 / 32 + vy, vw, vh, 6, MINT, alpha * open_, 4)
    pop()
    words("what you see", t - 0.9, 150, 250, 44, MINT, 3, "left", alpha)
    line(150, 270, 150 + 300 * ease(t, 0.9, 1.4), 270, MINT, 0.7 * alpha, 2)
    line(
        450,
        270,
        450 + 60 * ease(t, 1.2, 1.5),
        270 + 62 * ease(t, 1.2, 1.5),
        MINT,
        0.7 * alpha * ease(t, 1.2, 1.3),
        2,
    )
    words("one layer, painted once", t - 1.1, 1290, 250, 44, ICE, 3, "left", alpha)
    words("the compositor moves it", t - 1.25, 1290, 310, 44, FG, 3, "left", alpha)
    line(1290, 332, 1290 + 480 * ease(t, 1.1, 1.6), 332, ICE, 0.7 * alpha, 2)
    line(
        1560,
        332,
        1560,
        332 + 104 * ease(t, 1.4, 1.8),
        ICE,
        0.7 * alpha * ease(t, 1.4, 1.5),
        2,
    )


def canvas(t):
    backdrop("0D2330", 1, 0.5, 0.5)
    rt = clock(t)
    apart = fade(t, 9.5, 10.0, 12.2, 12.7)
    x, y, w = PLATE
    screen(REEL, rt, x, y, w, None, 22, True, 1 - apart)
    layers(t - 9.5, apart)
    frames = f"{REEL.at(rt)[0] + 1:,}"
    moving = REEL.at(rt)[0] != REEL.at(rt - 0.1)[0]
    cx, cy = 160, 1010
    if t < 12.7:
        a = ease(t, 0.6, 1.1) * (1 - smooth(t, 12.3, 12.7))
        cx += meter("layers", f"{int(N['layers']):,}", cx, cy, a, ICE)
        hit = fade(t, 10.3, 10.6, 11.2, 11.9)
        cx += meter(
            "layouts", N["pan_layouts"], cx, cy, a * ease(t, 3.2, 3.7), MINT, hit
        )
        hit = fade(t, 11.1, 11.4, 12.0, 12.5)
        cx += meter("paints", N["pan_paints"], cx, cy, a * ease(t, 3.5, 4.0), MINT, hit)
    elif t < 17.6:
        a = ease(t, 12.9, 13.4) * (1 - smooth(t, 17.2, 17.6))
        cx += meter("rows", f"{int(N['rows']):,}", cx, cy, a, ICE)
        cx += meter(
            "built",
            N["mounted"],
            cx,
            cy,
            a * ease(t, 15.2, 15.7),
            MINT,
            fade(t, 15.2, 15.5, 16.4, 17.0),
        )
    else:
        a = ease(t, 17.7, 18.2)
        cx += meter(
            "at rest",
            f"{N['idle_frames']} frames",
            cx,
            cy,
            a * ease(t, 18.9, 19.3),
            MINT,
            fade(t, 18.9, 19.2, 20.2, 21),
        )
    a = ease(t, 0.9, 1.4) * (1 - apart)
    w = measure(frames, 34, 2) + measure("frames drawn", 30, 3) + 74
    meter(
        "frames drawn",
        frames,
        1760 - w,
        cy,
        a,
        FG if moving else GREY,
        1.0 if moving else 0.0,
    )
    transition(t - 22)
