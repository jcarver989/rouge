from math import cos, sin, tau

from design import dot, fill, line, mix, pop, push, smooth

from .art import (
    BLACK,
    GOLD,
    ICE,
    RED,
    RIDGE,
    WHITE,
    brand,
    fade,
    light,
    line_in,
    mountain,
    picture,
    screen,
    shade,
    text,
    travel,
    typeset,
)
from .chart import LABEL_GAP, TARGET, graph
from .timing import BOTH, DROP, FINALE, MISSION


def constellation(u):
    gather = travel(u, 17.3, 18)
    a = smooth(u, 12.49, 12.93)
    x = mix(960, TARGET[0], gather)
    y = mix(202, TARGET[1], gather)
    for j in range(1, 26):
        ring = 1 if j <= 6 else 2
        spread = travel(u, 14.93 + (ring - 1) * 1.28, 15.53 + (ring - 1) * 1.28) * (
            1 - gather
        )
        angle = tau * j / (6 if ring == 1 else 19) + ring + 0.11 * u
        if not spread:
            continue
        px = x + cos(angle) * ring * 134 * spread
        py = y + sin(angle) * ring * 52 * spread
        line(x, y, px, py, GOLD, 0.135 * spread, 1.8)
        dot(px, py, 6 if ring == 1 else 4, GOLD, spread)
    light(x, y, 92, GOLD, 0.32 * a)
    dot(x, y, 10, GOLD, a)
    dot(x, y, 4, WHITE, a)


def pivot(u):
    first = "Our goal isn’t just to help you build\nthe same software faster."
    second = "We want you to build"
    third = "better software."

    def anchor(row, word, size):
        return (
            960
            - typeset(row, size, 0, -0.035)[1] / 2
            + typeset(row.split(word)[0], size, 0, -0.035)[1]
            - 0.035 * size
        )

    upper, lower = first.splitlines()
    change = travel(u, 9.52, 9.96)
    gone = smooth(u, 9.19, 9.54)
    opacity = fade(u, 6, 12.42, 0.24)
    for old, new, word, size, y0, y1, at in [
        (upper, second, "build", 98, 515, 500, 9.66),
        (lower, third, "software", 115, 621.47, 630, 10.29),
    ]:
        bx = anchor(old, word, 91)
        ex = anchor(new, word, size)
        amt = mix(91, size, change)
        x = mix(bx, ex, change)
        y = mix(y0, y1, change)
        intro = smooth(u, at, at + 0.33)
        color = GOLD if new == third else WHITE
        text(word, x, y, amt, WHITE, opacity, "left")
        if color == GOLD:
            text(word, x, y, amt, GOLD, opacity * intro, "left")
        for row, level, c, z in [(old, 1 - gone, WHITE, 91), (new, intro, color, size)]:
            left, right = row.split(word)
            text(
                left,
                x - typeset(left, z, 0, -0.035)[1] + 0.035 * z,
                y,
                z,
                c,
                opacity * level,
                "left",
            )
            text(
                right,
                x + typeset(word, amt, 0, -0.035)[1] - 0.035 * amt,
                y,
                z,
                c,
                opacity * level,
                "left",
            )


def mission(u):
    if u < 6:
        intro = smooth(u, 0.05, 0.45)
        lift = travel(u, 0, 4.18)
        push(0, 24 * (1 - lift))
        light(960, 274, 535, ICE, 0.046 * intro)
        text("At", 701, 297, 61, WHITE, intro, "right", 3)
        brand(995, 275, 536, intro)
        text(",", 1266, 299, 65, WHITE, intro, "left", 3)
        text(
            "we believe your imagination should set",
            960,
            507,
            85,
            WHITE,
            smooth(u, 0.44, 0.77),
        )
        text(
            "the ceiling on what you can build,",
            960,
            614,
            85,
            WHITE,
            smooth(u, 1.61, 1.94),
        )
        text("not your tools.", 960, 721, 85, GOLD, smooth(u, 3.52, 3.88))
        pop()
        fill(BLACK, smooth(u, 5.7, 6))
    elif u < 12.42:
        pivot(u)
    else:
        constellation(u)
        end = BOTH - MISSION
        line_in(u, 12.42, end, "Picture an app", 405, 93)
        for start, stop, who in [
            (12.42, 15.05, "you"),
            (15.05, 16.4, "your team"),
            (16.4, end, "your company"),
        ]:
            line_in(u, start, stop, who, 566, 118, GOLD)
        line_in(u, 12.42, end, "once thought was impossible to build.", 708, 91)


def ambition(t):
    if t < BOTH:
        mission(t - MISSION)
        return
    u = t - BOTH
    if u < 9.21:
        graph(t)
        line_in(
            u,
            0,
            3.59,
            "You shouldn’t have to choose between ease of use and power.",
            1001,
            64,
        )
        line_in(u, 3.59, 5.96, "The simplicity of declarative UI.", 1001, 81, ICE)
        line_in(u, 5.96, 8.83, "The power of native code.", 1001, 82, GOLD)
        fill(BLACK, 1 - fade(u, 0, 9.21, 0.31))
        dot(*TARGET, 10, GOLD, 1 - smooth(u, 0, 0.49))
    else:
        line_in(u, 9.21, 11.72, "We’re calling it", 572, 113)


def reveal(t):
    u = t - DROP
    s = travel(u, 0.884, 1.44)
    land = travel(u, 4.32, 5.44)
    settle = smooth(u, 5.32, 5.62)
    w = mix(1515 + 418 * (1 - s), 174, land)
    x = mix(960, TARGET[0], land)
    y = mix(443 + 97 * (1 - s), TARGET[1] - LABEL_GAP - 16, land)
    if u > 4.64:
        graph(t, settle)
        fill(BLACK, 1 - smooth(u, 4.64, 5.39))
    light(x, y, w * 0.48, RED, 0.067 * (1 - land) * s)
    i = round(u * 60)
    if i <= 68:
        picture(f"pull-{i:02}.png", x - w / 2, y - w * 9 / 32, w, a=smooth(u, 0, 0.12))
    else:
        passes = ["enamel.png", "ruby-3.png", "ruby-2.png", "ruby-1.png", "ruby-0.png"]
        k = 4 * travel(u, 1.17, 4.24)
        j = min(3, int(k))
        picture(passes[j], x - w / 2, y - w * 9 / 32, w, a=1 - settle)
        picture(passes[j + 1], x - w / 2, y - w * 9 / 32, w, a=(k - j) * (1 - settle))
    line_in(u, 1.13, 4.32, "An open-source UI framework for Rust.", 880, 76)


def summit(t, cover=False):
    t -= FINALE
    u = 1 if cover else travel(t, 0, 2.2)
    mountain(t, 0.47 + 0.53 * u, 1.1 + 0.036 * (1 - u), 533 + 174 * (1 - u), u)
    if not cover and t < 0.94:
        q = 1 - travel(t, 0, 0.94)
        screen(RIDGE, RIDGE.marks["sunrise"] + 12, -540, -339, 3720, 0, q, edge=False)
        shade(544, 1043, 0.9 * q)
    if not cover:
        a = smooth(t, 2.17, 2.52)
        text("Aim higher.", 960, 737, 98, WHITE, a)
        text("github.com/jcarver989/rouge", 960, 877, 49, WHITE, a, face=2)
    else:
        text("A UI framework for Rust", 960, 741, 60, WHITE, face=3)
        brand(960, 1012, 276)
