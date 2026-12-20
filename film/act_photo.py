import re
from pathlib import Path

from design import dot, ease, measure, mix, smooth, txt
from look import (
    FG,
    GREY,
    MINT,
    along,
    backdrop,
    chip,
    code,
    curve,
    fade,
    screen,
    transition,
)
from reel import Reel

REEL = Reel("photo")
LIB = Path("demo/photo/src/lib.rs").read_text()
SOURCE = LIB[LIB.index("#[component]\nfn develop") :].split("\n}\n")[0].splitlines() + [
    "}"
]
SHADER = Path("demo/photo/src/develop.wgsl").read_text().splitlines()
WORK = dict(re.findall(r"(\w+) (\d+)", REEL.notes["explain"].split("work:")[1]))
NAMES = ("div", "image", "text", "slider", "card", "view", "signal", "component")
SIZE = 25
LEAD = 1.52
X, Y = 76, 196
FULL = (80, 45, 1760)
SIDE = (1070, 300, 790)


def row(needle):
    return next(i for i, text in enumerate(SOURCE) if needle in text)


SIGNAL = row("signal(")
READERS = [
    (row("<slider"), "exposure", 13.1),
    (row("{exposure:"), "stops", 13.9),
    (row("Develop(exposure"), "photo", 14.8),
]


def clock(t):
    drop = REEL.marks["drop"] + 0.9
    again = REEL.marks["again"]
    return min(t + 0.35, drop) if t < 10.6 else again + t - 10.6


def target(name, place, rt):
    x, y, w = place
    k = w / 1280
    left, top, width, height = REEL.rect(name)
    if name == "exposure":
        _, px, _, pressed = REEL.at(rt)
        return x + (px if pressed else left + width * 0.6) * k, y + (
            top + height / 2
        ) * k - 14
    if name == "stops":
        return x + left * k - 16, y + (top + height / 2) * k
    return x + 330 * k, y + 250 * k


def photo(t):
    backdrop("101B2A", 1, 0.3, 0.5)
    rt = clock(t)
    u = smooth(t, 4.9, 5.8)
    place = tuple(mix(a, b, u) for a, b in zip(FULL, SIDE))
    gone = smooth(t, 17.2, 17.6)
    swap = smooth(t, 17.6, 18.1)
    hot = ()
    if t > 10.0:
        hot = (SIGNAL,) + tuple(r for r, _, at in READERS if t > at - 1.7)
        hot += tuple(r + 1 for r in hot if r in (row("<slider"),))
    if u:
        a = u * (1 - gone)
        txt("photo/src/lib.rs", X, Y - 52, 24, GREY, 2, a * ease(t, 5.3, 5.8))
        code(SOURCE, X, Y, SIZE, t - 5.3, LEAD, a, hot, 0.3, NAMES)
        w = measure(SOURCE[1], SIZE, 2)
        chip(
            "runs once",
            X + w + 28,
            Y + SIZE * LEAD - 9,
            24,
            MINT,
            fade(t, 8.2, 8.6, 17.4, 17.9),
            3,
        )
    if swap:
        txt("photo/src/develop.wgsl", X, 330, 24, GREY, 2, swap)
        code(
            SHADER,
            X,
            392,
            27,
            t - 17.6,
            1.7,
            swap,
            (),
            0.3,
            ("effect", "sample_content", "param", "exp2", "pow", "min", "max", "const"),
        )
    screen(REEL, rt, *place, None, mix(28, 20, u))
    if 10.0 < t < 17.9:
        out = 1 - smooth(t, 17.2, 17.8)
        x = X + measure(SOURCE[SIGNAL], SIZE, 2) + 16
        y = Y + SIGNAL * SIZE * LEAD - 8
        dot(x, y, 7, MINT, ease(t, 10.1, 10.5) * out)
        moving = REEL.at(rt)[3]
        for i, (r, name, at) in enumerate(READERS):
            draw = ease(t, at - 1.7 + i * 0.1, at - 1.0 + i * 0.1)
            if not draw:
                continue
            sx = X + measure(SOURCE[r], SIZE, 2) + 16
            sy = Y + r * SIZE * LEAD - 8
            ex, ey = target(name, place, rt)
            pts = [(sx, sy), (sx + 190, sy), (ex - 210, ey), (ex, ey)]
            glow = 0.45 + 0.55 * fade(t, at - 0.2, at + 0.15, at + 0.9, at + 1.6)
            curve(pts, MINT, glow * out, 2.5, draw)
            dot(sx, sy, 6, MINT, draw * out)
            dot(
                ex,
                ey,
                7 + 5 * fade(t, at - 0.2, at + 0.1, at + 0.5, at + 1.0),
                MINT,
                draw * out,
            )
            if moving and draw >= 1:
                for k in range(3):
                    q = (t * 1.3 + k / 3 + i * 0.17) % 1
                    dot(*along(pts, q), 4.5, FG, out * (1 - abs(q - 0.5) * 1.6))
        note = f"{WORK['patches']} patches   ·   {WORK['layouts']} layout   ·   {WORK['paints']} paint"
        chip(
            note,
            SIDE[0] + SIDE[2] / 2,
            836,
            28,
            MINT,
            fade(t, 15.9, 16.4, 17.1, 17.5),
            2,
            "center",
        )
    transition(t - 22)
