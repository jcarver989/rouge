from functools import lru_cache
from math import cos, hypot, sin
from random import Random

import design as d
from design import box, dot, fill, line, mix, pop, push, smooth

from .art import (
    BLACK,
    GOLD,
    ICE,
    PALE,
    WHITE,
    clip,
    fade,
    light,
    line_in,
    picture,
    rect,
    text,
    travel,
)
from .browser import window
from .chart import axes
from .timing import CODEBASE, PLATFORMS


@lru_cache(1)
def mosaic():
    rng = Random(84)
    tiles = {
        (0, 0): (0, 0),
        (1, 0): (10, 0),
        (-1, 0): (2, 0),
        (-1, -1): (4, 0),
        (0, -1): (6, 2),
        (-1, 1): (8, 3),
        (0, 1): (3, 0),
    }
    grid = [(x, y) for x in range(-7, 8) for y in range(-6, 7)]
    for x, y in sorted(grid, key=lambda q: hypot(*q)):
        if (x, y) in tiles:
            continue
        nearby = {
            kind
            for (i, j), (kind, _) in tiles.items()
            if (x - i) ** 2 + (y - j) ** 2 <= 4
        }
        kind = rng.choice(sorted(set(range(11)) - nearby))
        tiles[x, y] = kind, rng.randrange(4)
    return [
        (758 * x + 379 * (y % 2), 490 * y, kind, edition)
        for (x, y), (kind, edition) in tiles.items()
    ]


def pullback(u):
    motion = travel(u, 0.14, 3.44)
    scale = 1.98 * 0.094**motion
    entry = smooth(u, 0.28, 1.29)
    collapse = travel(u, 4.65, 5.99)
    fill(BLACK)
    for i, (dx, dy, kind, edition) in enumerate(mosaic()):
        depth = sin(i * 17.2 + edition) * 0.156 if dx or dy else 0
        perspective = scale / (1 + depth * scale * 0.35)
        x, y = dx * perspective, dy * perspective
        if abs(x) > 960 + 415 * perspective or abs(y) > 540 + 262 * perspective:
            continue
        a = entry if dx or dy else 1
        q = travel(collapse, 0.09 * (i % 4), 0.78 + 0.1 * (i % 3))
        if a and q < 1:
            k = perspective * (1 - q)
            push(960 + x, 540 + y, k)
            picture(window(kind, edition), -360, -228, 720, a=a * (1 - 0.49 * q))
            if kind == 5:
                idx = int(14 + 14 * sin(2 * u + i))
                box(-178 + idx * 17.2, 12, 16, 166, 6, WHITE, 0.24 * a)
            if kind == 0 and edition == 0:
                dot(300, 65, 3.6, WHITE, a * (0.42 + 0.38 * sin(5 * u)))
            pop()
        if collapse:
            z = travel(collapse, 0.34 + 0.035 * (i % 6), 1)
            px = mix(x + 960, 1640, z)
            py = mix(y + 540, 633, z) + sin(z * 3.14159) * cos(0.3 * i) * 123
            dot(px, py, 2 + 3 * (1 - z), ICE, q * (1 - z))
    if collapse:
        light(1640, 633, 167, ICE, collapse * 0.31)
        dot(1640, 633, 10, ICE, collapse)


def fleet(t):
    u = t - 12
    if 0.52 < u < 2.86 or 5.06 < u < 5.88:
        for i in range(3):
            if i:
                d.C.saveLayerAlpha(rect(0, 0, 1920, 1080), round(255 / (i + 1)))
            pullback(u + (i - 1) / 235)
            if i:
                pop()
    else:
        pullback(u)
    focus = fade(t, 8.78, 17.22, 0.56)
    fill(BLACK, 0.55 * focus)
    light(960, 541, 1244, BLACK, 0.98 * focus)
    line_in(t, 9, 12, "It changed how we build\nbrowser-based UIs.", 507, 111)
    line_in(t, 12, 16.83, "Today, millions of developers\nuse React.", 507, 108)
    if t > 17.35:
        d.C.saveLayerAlpha(rect(0, 0, 1920, 1080), round(255 * smooth(t, 17.35, 18)))
        axes(633, 0)
        pop()


def device(i, rouge, index):
    if i == 0:
        h = 472 if rouge else 401
        push(0, (472 - h) / 2)
        clip(-312, -220, 624, h, 19)
        fill("252832")
        for j, c in enumerate(["FF7164", "F6C454", "65D583"]):
            dot(-284 + j * 22, -199, 6, c)
        box(-141, -211, 282, 24, 8, BLACK, 0.49)
        text(
            "daybreak / aoraki" if rouge else "waypoints / trips",
            0,
            -194,
            15,
            PALE,
            face=3,
        )
        if rouge:
            picture(f"web-{index}.png", -312, -178, 624)
        else:
            picture(window(0), -312, -178, 624, src=(0, 168, 2880, 1656))
        pop()
        box(-312, -220, 624, h, 19, WHITE, 0.29, 2)
        pop()
    elif i == 1:
        picture("notebook.png", -420, -230, 840)
        if rouge:
            picture(f"desktop-{index}.png", -330, -175, 660, 375, r=16)
        else:
            picture(window(0), -330, -175, 660, 375, src=(0, 168, 2880, 1656), r=16)
    else:
        picture("phone.png", -160, -306, 320)
        clip(-133, -269, 266, 566, 41)
        if rouge:
            picture(f"mobile-{index}.png", -133, -269, 266, 566)
        else:
            fill("15181E")
            text("My trips", -113, -176, 20, WHITE, 1, "left")
            picture("light.jpg", -116, -149, 232, 160, src=(0, 150, 1940, 1338), r=10)
            text("Aoraki", -115, 56, 30, WHITE, 1, "left")
            text("South Island, New Zealand", -114, 83, 15, PALE, 1, "left", 3)
            for j, name in enumerate(
                ["Hooker Valley", "Sunrise at the lake", "Kea Point"]
            ):
                y = 135 + 42 * j
                dot(-106, y - 6, 5, "FF9455", 1, 2)
                text(name, -86, y, 17, WHITE, 1, "left", 3)
                if j < 2:
                    line(-106, y + 4, -106, y + 28, WHITE, 0.27, 1.5)
        text("9:41", -80, -247, 13, WHITE)
        box(-37, -261, 74, 17, 9, BLACK)
        box(76, -255, 19, 8, 2, WHITE)
        box(-38, 284, 76, 3, 2, WHITE)
        pop()


def devices(t):
    rouge = t >= CODEBASE
    u = t - (CODEBASE if rouge else PLATFORMS)
    accent = GOLD if rouge else ICE
    if rouge:
        text("Write your UI once in Rust.", 960, 156, 98)
    else:
        line_in(u, -0.3, 4.25, "Want to ship a cross-platform app?", 156, 91)
        line_in(u, 4.25, 6.3, "More frameworks. More quirks.", 156, 94)
    for i, (platform, react, target) in enumerate(
        [
            ("Web", "React", "WebGPU  /  WebGL 2"),
            ("Desktop", "Electron", "macOS  /  Linux"),
            ("Mobile", "React Native", "iOS  /  Android"),
        ]
    ):
        start = 0.55 + 0.93 * i if rouge else 0.82 + i
        a = smooth(u, start, start + 0.28)
        if not a:
            continue
        x = [385, 1126, 1682][i]
        d.C.saveLayerAlpha(rect(x - 380, 203, 760, 765), round(255 * a))
        settle = travel(u, start, start + 0.82)
        push(
            x + mix(94, 0, settle),
            503 + 47 * (1 - settle),
            0.95 * (0.88 + 0.12 * settle),
        )
        device(i, rouge, round(60 * travel(u, 3.28, 5.28)))
        pop()
        text(platform, x, 875, 62, a=settle)
        text(
            target if rouge else react,
            x,
            944,
            39 if rouge else 47,
            accent,
            settle,
            face=3,
        )
        pop()
        if rouge and i == 2:
            text("Mobile support is experimental.", 960, 1024, 34, PALE, a, face=3)
    fill(BLACK, 1 - fade(u, 0, 6, 0.24))
