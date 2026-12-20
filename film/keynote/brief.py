from bisect import bisect_right
from functools import lru_cache
from math import cos, sin
from random import Random

import skia as sk

from design import box, dot, fill, line, mix, paint, pop, push, smooth

from .art import (
    BLACK,
    GOLD,
    RIDGE,
    WHITE,
    fade,
    line_in,
    picture,
    shade,
    text,
    travel,
    typeset,
)
from .choices import COLORS, PACKAGES
from .timing import BRIEF, MISSION


@lru_cache(1)
def connections():
    surface = sk.Surface(1920, 1080)
    canvas = surface.getCanvas()
    canvas.clear(0)
    rng = Random(29)
    for i, names in enumerate(PACKAGES):
        left = i % 2 == 0
        sign = 1 if left else -1
        port = 320 if left else 1600
        edge = 562 if left else 1358
        color = COLORS[i]
        for j, name in enumerate(names[:7]):
            y = 268 + (i // 2) * 197 + 25 * j
            blob, length = typeset(name, 20, 2, -0.03)
            x = port - 14 - min(276, length) if left else port + 14
            canvas.save()
            canvas.translate(x, y + 6)
            canvas.scale(min(276 / length, 1), 1)
            canvas.drawTextBlob(blob, 0, 0, paint(color, 0.97))
            canvas.restore()
            canvas.drawCircle(port, y, 3.3, paint(color))
            for k in range(7):
                node = 600 + sin(2.3 * i + j * 0.34) * 167
                waist = (
                    (y + node) * 0.5 + cos(j * 0.7 + i * 2.37) * 160 + 16 * sin(k * 0.9)
                )
                bend = rng.uniform(0.35, 0.72)
                path = sk.Path().moveTo(port, y)
                path.cubicTo(
                    port + sign * 110, y, port + sign * 195 * bend, waist, edge, node
                )
                canvas.drawPath(path, paint(color, rng.uniform(0.12, 0.46), 1.45))
    return surface.makeImageSnapshot()


def prompt(u, a):
    if a <= 0:
        return
    s = "Build a 3D map so I can plan a sunrise shoot."
    rhythm = Random(61)
    beats = []
    total = 0
    for ch in s:
        total += rhythm.uniform(0.55, 1.28) + (1.25 if ch == " " else 0)
        beats.append(total)
    count = bisect_right(beats, total * (u - 3.02) / 1.72)
    label = s[:count]
    box(173, 809, 1574, 166, 39, "13161B", a * 0.98)
    box(173, 809, 1574, 166, 39, WHITE, a * 0.39, 2)
    text(label, 233, 913, 62, WHITE, a, "left", 3)
    if count < len(s) or (u - 4.74) % 0.9 < 0.41:
        x = 238 + typeset(label, 62, 3, -0.027)[1] if count else 238
        line(x, 859, x, 922, GOLD, a, 4)
    dot(1655, 892, 48, WHITE, a)
    line(1655, 911, 1655, 873, BLACK, a, 6)
    for sign in [-1, 1]:
        line(1655 + sign * 19, 891, 1655, 872, BLACK, a, 6)


def brief(t):
    u = t - BRIEF
    fold = travel(u, 6.71, 8.51)
    rt = RIDGE.marks["map"] + min(4.5, max(0, (u - 2.33) * 1.02))
    if fold:
        s = mix(1.64, 1, fold)
        push(960, 0, s)
        picture(connections(), -960, 0, 1920, a=smooth(fold, 0.06, 0.91))
        pop()
    w = mix(1920, 800, fold)
    h = w * 9 / 16
    x = 960 - w / 2
    y = mix(540, 635, fold) - h / 2
    zoom = mix(1.09, 1.0, smooth(u, 0, 3))
    crop = 2624 / zoom
    top = mix(148, 0, smooth(u, 0, 3))
    picture(
        RIDGE.still(rt),
        x,
        y,
        w,
        h,
        src=(1920 - crop / 2, top, crop, crop * 9 / 16),
        r=26 * fold,
    )
    box(x, y, w, h, 26 * fold, WHITE, 0.38 * fold, 2)
    if u < 3.38:
        shade(581, 77, 0.95 * (1 - smooth(u, 2.71, 3.38)))
        line_in(
            u,
            -0.25,
            3.08,
            "Coding agents allow us to do more than ever before.",
            184,
            76,
        )
        a = fade(u, 0.25, 2.78, 0.3)
        cy = (994 - top) * 1920 / crop
        dot(960, cy, 22, "FF6438", a)
        dot(960, cy, 22, WHITE, a, 5)
        line(960, cy - 24, 960, cy - 85, WHITE, a, 3)
        box(840, cy - 146, 240, 63, 13, BLACK, 0.96 * a)
        text("Aoraki", 960, cy - 100, 43, WHITE, a)
    prompt(u, fade(u, 3, 6.94, 0.21))
    line_in(
        u,
        7.91,
        12.1,
        "But the tools we’re forcing them\nto use hold them back.",
        111,
        77,
    )
    fill(BLACK, 1 - fade(u, 0, MISSION - BRIEF, 0.28))
