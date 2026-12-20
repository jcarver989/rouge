from math import sin

from design import dot, fill, line, mix, smooth

from .art import (
    BLACK,
    GOLD,
    ICE,
    RED,
    WHITE,
    fade,
    light,
    line_in,
    picture,
    shade,
    text,
    trace,
    travel,
)
from .timing import BOTH, DIMENSIONS, EASE, NATIVE, POWER

CENTER = 960, 470
TARGET = 1510, 283
ORIGIN = 2 * CENTER[0] - TARGET[0], TARGET[1]
LABEL_GAP = 100
MARK_RADIUS = 72
HEIGHT = 295
WIDTH = 820
RULE = "979DA9"
ENDPOINT = "D9DAE0"


def point(x, y, name, a=1):
    if not a:
        return
    if name == "React":
        light(x, y, 209, ICE, 0.08 * a)
        dot(x, y, MARK_RADIUS + 12, BLACK, min(1, 4 * a))
        picture("atom.png", x - MARK_RADIUS, y - MARK_RADIUS, MARK_RADIUS * 2, a=a)
    else:
        line(x, y - LABEL_GAP + 26, x, y - 22, RULE, 0.8 * a, 3)
        color = RED if name == "Rouge" else GOLD if name == "Native code" else ICE
        light(x, y, 123, color, 0.19 * a)
        dot(x, y, 23, color, 0.48 * a, 1.75)
        dot(x, y, 13, color, a)
        dot(x, y, 5, WHITE, a)
    text(
        name,
        x,
        y - LABEL_GAP,
        56,
        ICE if name == "React" else GOLD if name == "Native code" else WHITE,
        a,
    )


def axes(cy=CENTER[1], vertical=1):
    cx = CENTER[0]
    line(cx - WIDTH, cy, cx + WIDTH, cy, RULE, 0.85, 3.5)
    for sign, end, pole in [
        (-1, "Hard to use", "Powerful"),
        (1, "Easy to use", "Less powerful"),
    ]:
        x = cx + sign * WIDTH
        for side in (-1, 1):
            line(x - sign * 22, cy + side * 12, x, cy, RULE, 0.85, 3.5)
        text(end, x, cy + 131, 54, ENDPOINT, 1, "left" if sign < 0 else "right", 3)
        if vertical:
            gap = LABEL_GAP + 65 if sign < 0 else MARK_RADIUS + 12
            base = cy + sign * gap
            y = cy + sign * HEIGHT
            line(cx, base, cx, mix(base, y, vertical), RULE, 0.85, 3.5)
            a = smooth(vertical, 0.72, 1)
            for side in (-1, 1):
                line(cx + side * 12, y - sign * 22, cx, y, RULE, 0.85 * a, 3.5)
            text(pole, cx, y + sign * 66 + 18, 54, ENDPOINT, a, face=3)


def ease_axis(t):
    cy = 633
    axes(cy, vertical=0)
    history = smooth(t, 18, 18.37) * (1 - smooth(t, 23.53, 23.94))
    point(280, cy, "Raw DOM / JS", history)
    start = 1640
    rx = mix(start, CENTER[0], travel(t, 24, 26.05))
    trail = fade(t, 24.26, 26.49, 0.4)
    if trail:
        line(rx, cy, start, cy, ICE, 0.82 * trail, 4)
        dot(start, cy, 13, BLACK, trail)
        dot(start, cy, 11, ICE, 0.68 * trail, 3.5)
    from .choices import COLORS

    for i, color in enumerate(COLORS):
        k = i - 3.5
        q = travel(t, 24.05 + i * 0.12, 26.45 + i * 0.05)
        trace(
            [
                (rx + 39, cy),
                (rx + 172, cy + 103 * k),
                (1498, cy - 82 * k),
                (1960, cy + 82 * k),
            ],
            color,
            q,
            0.64 * fade(t, 24, 27),
            2.6,
        )
    point(rx, cy, "React", smooth(t, 18, 18.34))
    line_in(t, 17.96, 22.45, "Why? Because it’s “easy to use.”", 253, 97)
    line_in(
        t,
        22.45,
        27,
        "But building complex apps with React\nisn’t actually that easy.",
        188,
        87,
    )
    fill(BLACK, smooth(t, 26.77, 27))


def silicon(t):
    u = t - POWER
    if u < 5.25:
        if u < 1.5:
            name = "silicon-macro.png"
            q = u / 1.5
            w = 2290 - 190 * q
            offset = 155 - 215 * q
        elif u < 3.0:
            name = "silicon-close.png"
            q = (u - 1.5) / 1.5
            w = 2520 - 304 * q
            offset = -250 + 255 * q
        else:
            name = "silicon.png"
            q = (u - 3) / 2.25
            w = 2380 - 441 * (1 - (1 - q) ** 2)
            offset = 0
        picture(name, 960 - w / 2 + offset, 540 - w * 19 / 64, w)
        light(2470 * q - 315, 291 + 210 * q, 540, GOLD, 0.155 * sin(q * 3.14159))
        shade(510, 978, 1)
        text("Today’s computers are incredibly powerful.", 960, 982, 78)
        fill(BLACK, 1 - fade(u, 0, 5.25, 0.26))
    elif u < 9.75:
        picture("atom.png", 709, 83, 502)
        text("But React wasn’t designed to take", 960, 739, 94)
        text("full advantage of their capabilities.", 960, 850, 94)
        fill(BLACK, 1 - fade(u, 5.25, 9.75, 0.25))
    else:
        line_in(u, 9.75, 12, "Think of your favorite apps.", 572, 104)


def power_axis(t):
    u = t - DIMENSIONS
    axes(vertical=travel(u, 1.55, 2.68))
    point(*CENTER, "React")
    for i in [2, 1]:
        a = fade(u, 6.27 + i * 0.36, 8.94, 0.32)
        x = ORIGIN[0] - i * 65
        dot(x, ORIGIN[1], 12, GOLD, a * 0.82)
        dot(x, ORIGIN[1], 23, GOLD, a * 0.48, 2)
    point(*ORIGIN, "Native code", smooth(u, 3.05, 3.48))
    line_in(u, -0.26, 3.45, "Features like these often need native code.", 1001, 78)
    line_in(u, 3.45, 6.42, "Writing native code for one platform is hard.", 1001, 78)
    line_in(u, 6.42, 9, "Writing it for three is a nightmare.", 1001, 83)
    fill(BLACK, 1 - fade(u, 0, 9, 0.23))


def graph(t, landing=None):
    axes()
    point(*CENTER, "React")
    point(*ORIGIN, "Native code")
    if landing is not None:
        point(*TARGET, "Rouge", landing)
        return
    tx, ty = TARGET
    lx, _ = ORIGIN
    cy = CENTER[1]
    u = t - BOTH
    easy = travel(u, 3.48, 5.51)
    power = travel(u, 6.29, 8.13)
    hit = smooth(u, 8, 8.26)
    px, py = mix(lx + 24, tx, power), mix(cy, ty, easy)
    dot(tx, ty, 25, WHITE, 0.33 * (1 - hit), 2)
    line(tx, cy, tx, py, ICE, easy, 4)
    light(tx, py, 110, ICE, easy * 0.4)
    line(lx + 24, ty, px, ty, GOLD, power, 4)
    light(px, ty, 110, GOLD, power * 0.4)
    dot(tx, py, 9, WHITE, easy)
    dot(px, ty, 9, WHITE, power)
    glow = travel(u, 8.05, 8.94)
    light(tx, ty, 292, RED, hit * 0.5)
    dot(tx, ty, 21 + 130 * glow, RED, 0.8 * hit * (1 - glow), 2.4)
    dot(tx, ty, 19, RED, hit)
    dot(tx, ty, 7, WHITE, hit)


def chapter(t):
    vertical = t >= NATIVE
    u = t - (NATIVE if vertical else EASE)
    graph(t, 1)
    focus = smooth(u, 0.12, 0.67)
    fill(BLACK, 0.67 * focus)
    cx, cy = CENTER
    x, y = TARGET
    guide = 0.83 * smooth(u, 0.63, 1.12)
    if vertical:
        line(cx, cy - LABEL_GAP - 65, cx, cy - HEIGHT, GOLD, focus, 5)
        for sign in (-1, 1):
            line(cx + sign * 12, cy - HEIGHT + 22, cx, cy - HEIGHT, GOLD, focus, 5)
        text("Powerful", cx, cy - HEIGHT - 48, 54, WHITE, focus, face=3)
        line(cx + 8, y, x - 25, y, RULE, guide, 3)
        dot(cx, y, 8, RED, focus)
    else:
        line(cx + MARK_RADIUS + 12, cy, cx + WIDTH, cy, ICE, focus, 5)
        for sign in (-1, 1):
            line(cx + WIDTH - 22, cy + sign * 12, cx + WIDTH, cy, ICE, focus, 5)
        text("Easy to use", cx + WIDTH, cy + 131, 54, WHITE, focus, "right", 3)
        line(x, cy - 8, x, y + 24, RULE, guide, 3)
        dot(x, cy, 8, RED, focus)
    point(x, y, "Rouge", focus)
    dot(x, y, 14, RED, focus)
    dot(x, y, 6, WHITE, focus)
    title = "2. Native power" if vertical else "1. Ease of use"
    line_in(u, 0.23, 3, title, 986, 108, GOLD if vertical else ICE)
    fill(BLACK, 1 - fade(u, 0 if vertical else -1, 3, 0.25))
