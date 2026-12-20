from functools import lru_cache
from math import cos, sin
from random import Random

import numpy as np
import skia as sk

import design as d
from design import box, col, dot, fill, line, paint, pop

from .art import BLACK, WHITE, clip, picture, ramp, shade, text


@lru_cache(8)
def artwork(index):
    if not index:
        return "light.jpg"
    y, x = np.mgrid[-1:1:496j, -1:1:496j]
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    if index % 2:
        v = y + 0.39 * np.sin(x * 2.2 + y * 1.2 + index) + 0.45 * x
        light = 0.5 + 0.47 * np.cos(3.9 * v + 1.2 * np.sin(2 * x))
        light += 0.16 * np.cos(99 * v) * np.cos(11 * x + v)
        light *= 0.82 + 0.18 * np.cos(2 * x)
    else:
        v = r + 0.06 * np.sin(3 * angle + index + 6 * r)
        light = 0.5 + 0.42 * np.cos(4 * v + 1.2 * np.cos(angle * 2))
        light += 0.13 * np.sin(135 * v)
        light[r < 0.22] = 0.03
    colors = [
        ("090929", "1546AA", "6ED1F8", "E4FFEF"),
        ("220D39", "AC2944", "FF7339", "FFDB99"),
        ("001D22", "047563", "4CE5B0", "DBFF83"),
        ("13042C", "6229AE", "F075BD", "FFD2EC"),
        ("55201B", "F33722", "FFB127", "FFFCDD"),
        ("08112B", "4157CA", "9D90FB", "F0D9FF"),
    ][index - 1]
    palette = np.array([list(bytes.fromhex(c)) for c in colors])
    rng = np.random.default_rng(index)
    rgb = np.stack([np.interp(light, [0, 0.44, 0.88, 1.1], c) for c in palette.T], -1)
    rgb += rng.normal(0, 3, (*light.shape, 1))
    pixels = np.full((*light.shape, 4), 255, dtype=np.uint8)
    pixels[:, :, :3] = rgb.clip(0, 255)
    return sk.Image.fromarray(
        pixels, colorType=sk.ColorType.kRGBA_8888_ColorType
    ).withDefaultMipmaps()


def itinerary(edition):
    accent = ["FF9455", "71D9CA", "A6B4FC", "FFB472"][edition]
    fill("15181E")
    box(0, 42, 172, 414, 0, "202329")
    d.C.drawPath(
        sk.Path().addPoly([(21, 90), (34, 65), (42, 81), (48, 74), (57, 90)], True),
        paint(accent),
    )
    text("Waypoints", 64, 88, 19, align="left")
    for i, label in enumerate(["My trips", "Saved places", "Photos"]):
        y = 144 + i * 37
        if not i:
            box(12, y - 20, 146, 31, 7, WHITE, 0.11)
        dot(31, y - 5, 5, accent if not i else WHITE, 1 if not i else 0.58, 1.8)
        text(label, 48, y, 15, WHITE, 1 if not i else 0.68, "left", 3)
    line(20, 248, 152, 248, WHITE, 0.15, 1)
    text("UPCOMING", 24, 281, 11, WHITE, 0.6, "left", 3, 0.07)
    for i, name in enumerate(["New Zealand", "Dolomites", "Patagonia"]):
        text(name, 24, 315 + i * 34, 15, accent if not i else WHITE, 1, "left", 3)
    picture(
        "night.jpg" if edition % 2 else "light.jpg",
        192,
        62,
        508,
        205,
        src=(0, 270, 2400, 970),
        r=12,
    )
    clip(192, 62, 508, 205, 12)
    shade(136, 284, 0.91)
    pop()
    text("Aoraki", 213, 216, 47, WHITE, 1, "left")
    text("South Island, New Zealand", 216, 243, 16, WHITE, 1, "left", 3)
    text("Itinerary", 196, 308, 24, WHITE, 1, "left")
    box(606, 283, 93, 31, 16, accent)
    text("+ Add stop", 651, 303, 14, BLACK)
    for i, (name, at) in enumerate(
        [
            ("Hooker Valley", "5:30 AM"),
            ("Sunrise at the lake", "6:40 AM"),
            ("Kea Point", "9:15 AM"),
        ]
    ):
        y = 349 + i * 39
        dot(203, y - 6, 5, accent, 1, 2)
        if i < 2:
            line(203, y + 3, 203, y + 24, WHITE, 0.26, 1.4)
        text(name, 222, y, 16, WHITE, 1, "left", 3)
        text(at, 694, y, 15, WHITE, 0.71, "right", 3)


def studio(kind, edition, accent):
    if kind == 6:
        picture(artwork(1 + edition), 0, 42, 720, 414)
        shade(169, 494, 0.8)
        text(
            ["Resonance", "Form & Field", "Amplitude", "Studio 04"][edition],
            43,
            339,
            89,
            align="left",
        )
        box(48, 370, 108, 33, 17, WHITE)
        text("Explore", 102, 392, 16, BLACK)
    elif kind == 7:
        picture("night.jpg" if edition % 2 else "light.jpg", 0, 42, 720)
        shade(80, 460, 0.86)
        text("Aoraki", 360, 265, 84)
        text("NEW ZEALAND", 360, 304, 15, face=3, spacing=0.21)
    elif kind == 8:
        fill(["0F1321", "101E1D", "221634", "17181D"][edition])
        box(0, 42, 174, 414, 0, WHITE, 0.04)
        for i in range(12):
            box(22, 70 + i * 23, 92 + 31 * sin(i), 7, 2, WHITE, 0.26)
        for i in range(20):
            x = 204 + (i % 5) * 21
            for j, hue in enumerate([accent, "E6B772", "A8C5FF", "D797D1"]):
                w = 69 + 35 * sin(i + 2.1 * j + edition)
                box(x, 69 + 18 * i, w, 6, 2, hue, 0.74)
                x += w + 10
    elif kind == 9:
        fill(["F7F1E7", "F1F1F2", "E9F3ED", "FBF5FB"][edition])
        text("Editions", 35, 104, 34, BLACK, align="left")
        for i in range(3):
            x = 35 + i * 222
            picture(artwork(1 + (edition + 2 * i) % 6), x, 133, 204, 235, r=6)
            box(x, 388, 127, 11, 4, BLACK, 0.73)
            box(x, 412, 71, 7, 3, BLACK, 0.41)
    else:
        text("Portfolio", 47, 112, 30, align="left")
        text("$84,132.58", 47, 197, 57, align="left")
        p = sk.Path().moveTo(0, 372)
        rng = Random(edition)
        for i in range(181):
            p.lineTo(
                i * 4,
                360
                - 0.7 * i
                + 21 * sin(i * 0.15)
                + 14 * sin(i * 0.44 + edition)
                + rng.uniform(-8, 8),
            )
        d.C.drawPath(p, paint(accent, 1, 3.8))
        p.lineTo(720, 456).lineTo(0, 456).close()
        d.C.drawPath(p, ramp(0, 221, 0, 456, [col(accent, 0.63), col(accent, 0)]))


def chrome(address):
    box(0, 0, 720, 42, 0, "232631")
    for i, color in enumerate(["FF6C61", "FFC866", "79CA8F"]):
        dot(22 + i * 18, 21, 5.2, color)
    for x, sign in [(88, -1), (114, 1)]:
        for dy in [-5, 5]:
            line(
                x - 2.5 * sign,
                21 + dy,
                x + 2.5 * sign,
                21,
                WHITE,
                0.59 if sign < 0 else 0.29,
                1.6,
            )
    box(211, 9, 298, 24, 7, BLACK, 0.42)
    text(address, 360, 26, 13, WHITE, 0.84, face=3)
    for i in range(3):
        dot(680 + i * 6, 21, 1.55, WHITE, 0.81)


def workspace(kind, edition, accent):
    light = (kind in (2, 3, 5)) != (edition == 2)
    ink = "222337" if light else WHITE
    if light:
        box(0, 42, 720, 414, 0, "F6F6FB")
    box(0, 42, 155, 414, 0, accent, 0.088)
    box(22, 71, 24, 24, 8, accent)
    text(
        ["Waypoints", "Studio", "Mail", "Schedule", "Albums", "Data"][kind],
        55,
        91,
        21,
        ink,
        1,
        "left",
    )
    for i in range(8):
        y = 140 + 32 * i
        if i == kind:
            box(10, y - 15, 135, 30, 5, accent, 0.19)
        dot(27, y, 6, accent, 0.93 if i == kind else 0.32)
        box(44, y - 3, 54 + 30 * sin(i * 4 + kind), 6, 3, ink, 0.25)
    text(
        [
            "My trips",
            "This week",
            "All messages",
            "October",
            "All photos",
            "Overview",
        ][kind],
        182,
        103,
        31,
        ink,
        1,
        "left",
    )
    box(615, 74, 76, 30, 7, accent)
    line(647, 89, 659, 89, WHITE, 1, 2)
    line(653, 83, 653, 95, WHITE, 1, 2)
    if kind in (1, 3):
        count = 3 if kind == 1 else 5
        w = 519 / count
        for j in range(count):
            x = 182 + w * j
            if kind == 3:
                line(x, 130, x, 433, ink, 0.11, 1.3)
            title = (
                ["Planned", "In progress", "Done"][j]
                if kind == 1
                else ["Mon", "Tue", "Wed", "Thu", "Fri"][j]
            )
            text(title, x + 8, 153, 16, ink, 0.7, "left")
            for i in range(3):
                if kind == 3 and (i + j) % 3 == 0:
                    continue
                y = 171 + i * 90
                color = ["8865D9", "2C99BF", "E46B49"][(i + j) % 3]
                box(
                    x + 5,
                    y,
                    w - 12,
                    80,
                    8,
                    "272E3A" if kind == 1 and not light else color,
                    1 if kind == 1 and not light else 0.23,
                )
                box(x + 15, y + 14, w * 0.48, 7, 3, ink, 0.52)
                box(x + 15, y + 30, w * 0.61, 6, 3, ink, 0.21)
                dot(x + 21, y + 58, 9, color)
    elif kind == 2:
        for i in range(5):
            y = 155 + 64 * i
            line(181, y - 30, 685, y - 30, ink, 0.13, 1.2)
            dot(207, y, 18, ["7ABACF", "EFA27C", "B7C4AA", "A39ED3", "7890D8"][i])
            box(242, y - 12, 133 + 51 * sin(i), 8, 4, ink, 0.7)
            box(242, y + 5, 332 + 40 * cos(i), 7, 3, ink, 0.27)
            box(623, y - 12, 53, 7, 3, ink, 0.19)
    elif kind == 4:
        for i in range(3):
            for j in range(3):
                picture(
                    artwork(1 + (i * 3 + j + edition) % 6)
                    if edition
                    else "light.jpg"
                    if (i + j) % 3
                    else "night.jpg",
                    182 + j * 174,
                    132 + i * 103,
                    168,
                    97,
                    src=None if edition else (j * 790, 240 + i * 435, 804, 465),
                    r=4,
                )
    else:
        for i, label in enumerate(["28,550", "4,075", "98.7%"]):
            x = 182 + i * 174
            box(x, 134, 161, 85, 8, accent, 0.095)
            text(label, x + 14, 188, 33, ink, 1, "left")
        for i in range(30):
            h = 54 + 2.85 * i + 23 * sin(i * 0.59 + edition) + 15 * cos(i * 2.1)
            box(182 + i * 17.2, 413 - h, 12, h, 3, accent, 0.84)


@lru_cache(48)
def window(kind, edition=0):
    scale = 4 if kind == edition == 0 else 1
    surface = sk.Surface(720 * scale, 456 * scale)
    screen = d.C
    d.C = surface.getCanvas()
    try:
        d.C.clear(0)
        d.C.scale(scale, scale)
        clip(0, 0, 720, 456, 18)
        fill(["111824", "101C21", "202138", "16161D"][edition])
        accent = ["9C86FF", "38C1B4", "548CFF", "FF815F"][(kind + edition) % 4]
        if kind == 0:
            itinerary(edition)
        elif kind <= 5:
            workspace(kind, edition, accent)
        else:
            studio(kind, edition, accent)
        chrome(
            [
                "waypoints / trips",
                "projects / atlas",
                "inbox / team",
                "calendar / week",
                "files / photos",
                "reports / live",
                "studio / home",
                "explore / aoraki",
                "editor / project",
                "editions / prints",
                "funds / assets",
            ][kind]
        )
        pop()
        box(0.6, 0.6, 718.8, 454.8, 18, WHITE, 0.26, 1.2)
    finally:
        d.C = screen
    return surface.makeImageSnapshot().withDefaultMipmaps()
