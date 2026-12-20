import math

import skia as sk

import design as d
from design import (
    box,
    dot,
    ease,
    glow,
    line,
    mix,
    pop,
    push,
    sat,
    smooth,
    stroke,
    txt,
    zoom,
)
from look import (
    BG,
    CORAL,
    FG,
    GOLD,
    GREY,
    ICE,
    LILAC,
    MINT,
    backdrop,
    chip,
    dashes,
    fade,
    lockup,
    title,
    transition,
    words,
)

ORIGIN = (250, 880)
RIGHT = 1700
TOP = 190
REACT = (1380, 760)
NATIVE = (470, 330)
CORNER = (1380, 330)
CEILING = 640
BUILT = [
    ((650, 416), "a design canvas", ICE),
    ((712, 488), "a shared document", LILAC),
    ((650, 560), "an amp", GOLD),
]


def axes(u, alpha=1):
    ox, oy = ORIGIN
    for x in range(349, RIGHT, 99):
        for y in range(TOP + 60, oy - 20, 89):
            dot(x, y, 2.4, GREY, 0.3 * u * alpha)
    line(ox, oy, ox, oy - (oy - TOP) * u, GREY, u * alpha, 3)
    line(ox, oy, ox + (RIGHT - ox) * u, oy, GREY, u * alpha, 3)
    stroke(
        [(ox - 13, TOP + 19), (ox, TOP), (ox + 13, TOP + 19)],
        GREY,
        smooth(u, 0.8, 1) * alpha,
        3,
    )
    stroke(
        [(RIGHT - 19, oy - 13), (RIGHT, oy), (RIGHT - 19, oy + 13)],
        GREY,
        smooth(u, 0.8, 1) * alpha,
        3,
    )


def point(at, t, label, c, side="right", alpha=1, r=16, size=50):
    q = ease(t, 0, 0.56)
    if not q or alpha <= 0:
        return
    x, y = at
    dot(x, y, r * 2.5 * q, c, 0.12 * q * alpha)
    dot(x, y, r * q, c, q * alpha)
    if side == "right":
        words(label, t - 0.06, x + r * 2.9, y + size * 0.33, size, c, 0, "left", alpha)
    elif side == "left":
        words(label, t - 0.06, x - r * 2.9, y + size * 0.33, size, c, 0, "right", alpha)
    else:
        words(label, t - 0.06, x, y - r * 3.2, size, c, 0, "center", alpha)


def chart(t, alpha=1, ceiling=0.0, native=None, react=None, label=1):
    axes(ease(t, 0.3, 1.5), alpha)
    words(
        "Powerful",
        t - 0.5,
        ORIGIN[0] - 48,
        TOP - 44,
        46,
        GREY,
        3,
        "left",
        alpha * label,
    )
    words(
        "Easy to use",
        t - 0.7,
        RIGHT,
        ORIGIN[1] + 76,
        46,
        GREY,
        3,
        "right",
        alpha * label,
    )
    if react is not None:
        for i, (dx, dy) in enumerate(
            [(-150, 54), (112, 40), (-40, 92), (176, -34), (-214, -18)]
        ):
            q = ease(react, 0.25 + i * 0.09, 0.8 + i * 0.09)
            dot(REACT[0] + dx, REACT[1] + dy, 9 * q, ICE, 0.36 * q * alpha)
        point(REACT, react, "React", ICE, "top", alpha)
    if native is not None:
        for i, (dx, dy) in enumerate([(-96, 62), (-128, -56), (38, 96)]):
            q = ease(native, 0.25 + i * 0.09, 0.8 + i * 0.09)
            dot(NATIVE[0] + dx, NATIVE[1] + dy, 9 * q, CORAL, 0.36 * q * alpha)
        point(NATIVE, native, "Graphics APIs", CORAL, "top", alpha)
    if ceiling > 0:
        dashes(
            ORIGIN[0],
            CEILING,
            ORIGIN[0] + (RIGHT - ORIGIN[0]) * sat(ceiling),
            CEILING,
            FG,
            0.62 * alpha,
            3,
        )


def layers(cx, cy, t, c, a):
    push(cx, cy + 40)
    for j in reversed(range(5)):
        lift = 34 * j + 7 * math.sin(t * 1.3 + j)
        push(0, -lift)
        d.C.skew(-0.52, 0)
        d.C.scale(1, 0.5)
        box(-170, -110, 340, 220, 22, BG, a)
        box(-170, -110, 340, 220, 22, c, 0.1 * a)
        box(-170, -110, 340, 220, 22, c, a * (0.95 if j == 4 else 0.5), 3)
        if j == 4:
            box(-128, -70, 110, 72, 12, c, 0.55 * a)
            box(8, -70, 120, 30, 10, c, 0.3 * a)
            box(8, -24, 84, 26, 10, c, 0.3 * a)
            box(-128, 28, 256, 44, 12, c, 0.2 * a)
        pop()
    pop()


def document(cx, cy, t, c, a):
    box(cx - 150, cy - 150, 300, 300, 18, BG, a)
    box(cx - 150, cy - 150, 300, 300, 18, c, 0.08 * a)
    box(cx - 150, cy - 150, 300, 300, 18, c, 0.7 * a, 3)
    hues = [ICE, MINT, CORAL, GOLD, LILAC]
    for row in range(7):
        y = cy - 108 + row * 36
        full = [228, 196, 240, 150, 214, 232, 120][row]
        typist = row % 5 if row in (1, 3, 4, 6) else None
        w = full
        if typist is not None:
            w = full * (0.35 + 0.65 * ((t * (0.21 + 0.05 * row) + row * 0.37) % 1))
        box(cx - 120, y, w, 12, 6, c, 0.34 * a)
        if typist is not None:
            hue = hues[typist]
            box(cx - 120 + w + 5, y - 7, 4, 26, 2, hue, a)
            box(cx - 120 + w + 5, y - 21, 34, 14, 4, hue, a)


def amplifier(cx, cy, t, c, a):
    box(cx - 190, cy - 120, 380, 240, 24, BG, a)
    box(cx - 190, cy - 120, 380, 240, 24, c, 0.08 * a)
    box(cx - 190, cy - 120, 380, 240, 24, c, 0.7 * a, 3)
    drive = 0.5 + 0.5 * math.sin(t * 0.9)
    points = []
    for i in range(0, 321, 4):
        x = i / 320
        v = math.sin(x * 21 - t * 9) * (0.6 + 0.4 * math.sin(x * 5 + t * 2))
        v = math.tanh(v * (1 + 4 * drive)) * math.sin(math.pi * x) ** 0.5
        points.append((cx - 160 + i, cy - 50 + v * 42))
    stroke(points, c, a, 3.5)
    for k in range(5):
        x = cx - 136 + k * 68
        dot(x, cy + 64, 23, c, 0.16 * a)
        dot(x, cy + 64, 23, c, a * 0.8, 3)
        angle = -2.2 + 4.4 * (
            0.5 + 0.5 * math.sin(k * 1.9 + (t * 0.9 if k == 0 else 0.4 * k))
        )
        line(
            x,
            cy + 64,
            x + 17 * math.sin(angle),
            cy + 64 - 17 * math.cos(angle),
            c,
            a,
            4,
        )


EXHIBITS = [
    (16.6, layers, ICE, "10,000 layers"),
    (19.0, document, LILAC, "100 people typing"),
    (21.9, amplifier, GOLD, "a tube circuit, live"),
]


def exhibits(t):
    leave = smooth(t, 25.2, 26.5)
    for i, (start, draw, c, caption) in enumerate(EXHIBITS):
        a = ease(t, start, start + 0.7)
        if not a:
            continue
        cx, cy = 350 + i * 610, 500
        (tx, ty), _, _ = BUILT[i]
        x, y = mix(cx, tx, leave), mix(cy + 30 * (1 - a), ty, leave)
        k = mix(1.28 if i == 0 else 1.45, 0.04, leave)
        push(x, y, k)
        draw(0, 0, t, c, a * (1 - smooth(leave, 0.7, 1)))
        pop()
        words(
            caption,
            t - start - 0.25,
            cx,
            820,
            50,
            c,
            3,
            "center",
            1 - smooth(t, 24.9, 25.4),
        )


def ceiling(t):
    backdrop("11171B", 1, 0.5, 0.55)
    away = fade(t, 13.9, 15.0, 25.0, 26.2)
    zoom(1 + 0.03 * smooth(t, 0, 38) - 0.05 * away, 1100, 500)
    alpha = 1 - away
    chart(
        t,
        alpha,
        ceiling=ease(t, 28.9, 30.3),
        react=t - 4.5,
        native=t - 8.9,
    )
    chip(
        "a working screen by lunch",
        REACT[0] - 262,
        REACT[1] + 4,
        30,
        ICE,
        fade(t, 6.5, 7.0, 13.6, 14.2),
        3,
        "right",
    )
    chip(
        "every pixel is yours · it takes years",
        NATIVE[0] + 150,
        NATIVE[1] + 4,
        30,
        CORAL,
        fade(t, 11.3, 11.8, 13.6, 14.2),
        3,
    )
    built(t - 26.0, alpha, 1 - smooth(t, 30.9, 31.5))
    words("the ceiling", t - 29.6, RIGHT, CEILING + 52, 36, FG, 3, "right", 0.8)
    pop()
    if 14 < t < 26.6:
        title(
            "The software you admire",
            t - 14.3,
            172,
            76,
            FG,
            0,
            1 - smooth(t, 24.9, 25.4),
        )
        exhibits(t)
    idea(t - 31.6)


def built(t, alpha=1, note=0):
    if t < 0:
        return
    for (x, y), label, c in BUILT:
        dot(x, y, 13 * smooth(t, 0.2, 0.5), c, alpha)
        words(label, t - 0.5, x + 30, y + 13, 38, c, 3, "left", alpha)
    u = ease(t, 1.9, 2.6) * note
    if u:
        x = 1100
        stroke([(x, 398), (x + 18, 398), (x + 18, 578), (x, 578)], GREY, u * alpha, 2.5)
        words("each built its", t - 2.0, x + 44, 480, 38, FG, 3, "left", alpha * note)
        words(
            "own engine first", t - 2.12, x + 44, 530, 38, FG, 3, "left", alpha * note
        )


def idea(t, hold=True):
    if t < 0:
        return
    fall = smooth(t, 2.0, 5.2)
    x = mix(CORNER[0], REACT[0] - 96, fall)
    y = mix(CORNER[1], REACT[1] - 46, fall)
    r = mix(22, 8, fall)
    born = ease(t, 0, 0.6)
    glow(x, y, mix(210, 60, fall), FG, 0.16 * born * (1 - 0.6 * fall))
    dot(x, y, r * born, FG, born * (1 - 0.45 * fall))
    words(
        "your idea",
        t - 0.2,
        x - r * 2.2,
        y + 14,
        mix(44, 24, fall),
        FG,
        0,
        "right",
        1 - 0.4 * fall,
    )
    ghost = smooth(t, 2.2, 3.4)
    p = d.paint(GREY, 0.55 * ghost, 2.5)
    p.setPathEffect(sk.DashPathEffect.Make([7, 9], 0))
    d.C.drawCircle(*CORNER, 24, p)


def corner(t):
    backdrop("11171B", 1, 0.5, 0.55)
    brand = fade(t, 0.3, 1.0, 3.7, 4.3)
    rise = smooth(t, 3.6, 5.0)
    backdrop("0C3929", rise * 0.9)
    zoom(1.03 + 0.02 * smooth(t, 0, 6), 1100, 500)
    alpha = 1 - 0.94 * brand
    chart(99, alpha, ceiling=1, react=99, native=99)
    words("the ceiling", 9, RIGHT, CEILING + 52, 36, FG, 3, "right", 0.8 * alpha)
    built(99, alpha)
    fx, fy = REACT[0] - 96, REACT[1] - 46
    dot(fx, fy, 8, FG, 0.55 * alpha)
    txt("your idea", fx - 18, fy + 14, 24, FG, 0, 0.6 * alpha, "right")
    v = smooth(t, 4.1, 5.0)
    if v < 1:
        p = d.paint(GREY, 0.55 * alpha * (1 - v), 2.5)
        p.setPathEffect(sk.DashPathEffect.Make([7, 9], 0))
        d.C.drawCircle(*CORNER, 24, p)
    line(
        REACT[0],
        REACT[1] - 44,
        REACT[0],
        mix(REACT[1] - 44, CORNER[1], v),
        ICE,
        0.7 * v,
        3,
    )
    line(
        NATIVE[0] + 44,
        NATIVE[1],
        mix(NATIVE[0] + 44, CORNER[0], v),
        NATIVE[1],
        CORAL,
        0.7 * v,
        3,
    )
    hit = t - 5.0
    if hit > 0:
        glow(*CORNER, 460, MINT, 0.24 * ease(hit, 0, 0.5))
        dot(*CORNER, 26 * ease(hit, 0, 0.35), MINT)
        q = ease(hit, 0, 1.5)
        for j in range(3):
            dot(*CORNER, 26 + q * (130 - j * 34), MINT, (1 - q), 3)
        words("Rouge", hit - 0.1, CORNER[0], CORNER[1] - 62, 96, MINT, 0, "center")
    pop()
    lockup(960, 520, 104, FG, brand)
    wipe = smooth(t, 6.2, 6.9) ** 3
    if wipe:
        x, y = 1100 + (CORNER[0] - 1100) * 1.05, 500 + (CORNER[1] - 500) * 1.05
        dot(x, y, 26 + 2300 * wipe, "2E8F66")
        dot(x, y, 26 + 2300 * wipe, BG, smooth(t, 6.5, 7.15))
    reveal(t - 6.8)
    transition(t - 10)


def reveal(t):
    if t < 0:
        return
    glow(960, 520, 1060, "388A64", 0.34 * ease(t, 0, 1.3))
    zoom(0.94 + ease(t, 0, 2.6) * 0.06)
    title("Rouge", t, 548, 292, MINT)
    title("A UI framework for Rust.", t - 0.5, 700, 61, FG, 3)
    title("macOS    ·    Linux    ·    Web", t - 0.85, 800, 40, GREY, 3)
    pop()
