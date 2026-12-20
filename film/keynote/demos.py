from design import box, dot, fill, line, mix, smooth

from .art import (
    BLACK,
    CANVAS,
    GOLD,
    ICE,
    PHOTO,
    RIDGE,
    WHITE,
    code,
    cursor,
    fade,
    light,
    line_in,
    picture,
    screen,
    shade,
    text,
    trace,
    travel,
)
from .timing import (
    AGENT,
    BUILT_IN,
    CANVAS_START,
    CODEBASE,
    DAYBREAK,
    FINALE,
    PHOTO_START,
    SUNRISE,
    UI,
)


def panel(still, scale, width=740, a=1):
    x, y, w, h = RIDGE.rect("panel")
    left = 1031
    top = 575 - width * h / w / 2
    picture(
        still,
        left,
        top,
        width,
        src=(scale * x, scale * y, scale * w, scale * h),
        r=width * 24 / w,
        a=a,
    )
    box(left, top, width, width * h / w, width * 24 / w, WHITE, 0.27 * a, 2)
    return left - x * width / w, top - y * width / w, width / w


def declarative(t):
    u = t - UI
    line_in(u, -0.3, 3.26, "Like React, Rouge is declarative.", 194, 93)
    line_in(u, 3.26, 7.69, "One signal keeps the clock and slider in sync.", 194, 80)
    rt = RIDGE.marks["clock"] + min(3.10, max(0, u - 3.86))
    x, y, k = panel(RIDGE.still(rt), 3, a=smooth(u, 2.14, 2.58))
    for start, y0, source in [
        (0.41, 449, "let time = signal(0.0625);"),
        (1.36, 614, "<clock time/>"),
        (2.08, 727, "<slider value=time/>"),
    ]:
        code(source, y0, "time", 56, smooth(u, start, start + 0.29), 110, "left", ICE)
    for j, (sx, sy, ey) in enumerate([(551, 596, 553), (795, 709, 711)]):
        for start in [3.88, 5.94]:
            dt = u - start - 0.12 * j
            power = fade(dt, 0, 1.22, 0.24)
            if power:
                trace(
                    [(sx, sy), (sx + 109, sy), (904, ey), (1017, ey)],
                    ICE,
                    travel(dt, 0, 0.69),
                    0.65 * power,
                    2.4,
                )
                light(289, 431, 120, ICE, 0.1 * power)
                light(1170, ey, 155, ICE, 0.15 * fade(dt, 0.29, 1.28))
    _, mx, my, _ = RIDGE.at(rt)
    move = 1 - travel(u, 2.95, 3.8)
    cursor(
        x + mx * k - 129 * move,
        y + my * k + 139 * move,
        1.21,
        fade(u, 2.94, 7.08, 0.22),
    )
    fill(BLACK, 1 - fade(u, 0, BUILT_IN - UI, 0.24))


def agent(t):
    u = t - AGENT
    text("Rouge was designed to integrate directly", 960, 137, 78)
    text("with coding agents from day one.", 960, 230, 78)
    x, y, k = panel("morning.png" if u >= 2.29 else "predawn.png", 1)
    text("Test the time slider.", 125, 423, 60, WHITE, 1, "left")
    a = smooth(u, 0.84, 1.09)
    for y0, area, start, end in [
        (548, (1066, 665, 670, 93), 0.92, 2.56),
        (633, (1070, 492, 466, 137), 2.32, 3.62),
    ]:
        pulse = fade(u, start, end, 0.22)
        box(98, y0 - 57, 793, 82, 13, ICE, 0.084 * pulse)
        box(*area, 23, ICE, 0.9 * pulse, 3)
        dot(78, y0 - 18, 6, ICE, pulse)
    text("click time", 125, 548, 48, ICE, a, "left", 2)
    text('expect text clock "7:30 AM"', 125, 633, 48, ICE, a, "left", 2)
    cx, cy = x + 1080 * k, y + 660 * k
    pos = travel(u, 1.4, 2.22)
    cursor(
        cx - 247 * (1 - pos),
        cy - 124 * (1 - pos),
        1.21 - 0.23 * fade(u, 2.18, 2.4, 0.08),
        fade(u, 1.21, 2.91, 0.16),
    )
    passed = smooth(u, 2.98, 3.2)
    green = "99ECB8"
    line(132, 748, 147, 763, green, passed, 6)
    line(147, 763, 177, 727, green, passed, 6)
    text("Passed", 203, 763, 52, green, passed, "left")
    fill(BLACK, 1 - fade(u, 0, CODEBASE - AGENT, 0.23))


def canvas(t):
    u = t - CANVAS_START
    text("Build a canvas that fits an entire project.", 960, 162, 84)
    rt = 0.5 + min(2.77, max(0, u - 0.43) * 0.94)
    screen(CANVAS, rt, 250, 202, 1420)
    n = CANVAS.notes
    label = f"{int(n['layers']):,} layers    ·    {n['zoom_layouts']} layouts    ·    {n['zoom_paints']} paints"
    a = smooth(u, 0.65, 1.21)
    box(256, 947, 1408, 53, 9, "161619", a)
    text(label, 960, 987, 38, GOLD, a, face=2)
    fill(BLACK, 1 - fade(u, 0, PHOTO_START - CANVAS_START, 0.21))


def darkroom(t):
    u = t - PHOTO_START
    rt = PHOTO.marks["drag"] + min(3.09, max(0, u - 0.65))
    link = travel(u, 3.48, 4.5)
    screen(
        PHOTO,
        rt,
        0,
        0,
        1920,
        0,
        mouse=0,
        edge=False,
    )
    shade(406, 1110, 0.4)
    if link:
        depth = smooth(u, 3.45, 4.21)
        fill(BLACK, depth * 0.54)
        screen(RIDGE, RIDGE.marks["map"], 0, 0, 1920, 0, a=link, edge=False)
    _, px, py, _ = PHOTO.at(rt)
    cursor(
        1.5 * mix(px, 957.51, link),
        1.5 * mix(py, 660, link),
        1.08,
        smooth(u, 0.17, 0.45),
    )
    line_in(
        u,
        -0.21,
        4.65,
        "You can help photographers\nadjust the light after a shoot.",
        807,
        76,
        WHITE,
        107,
        "left",
    )
    fill(BLACK, 1 - smooth(u, 0, 0.22))


def daybreak(t):
    u = t - DAYBREAK
    if t < SUNRISE:
        rt = RIDGE.marks["map"] + 1.8 * u
        screen(RIDGE, rt, 0, 0, 1920, 0, mouse=0, edge=False)
        shade(559, 115, 0.87)
        line_in(u, -0.22, 3, "What if they could preview it before they go?", 159, 77)
        cursor(1436.26, 990, 1.08)
        return
    v = t - SUNRISE
    rt = RIDGE.marks["sunrise"] + v
    rise = travel(v, 5.29, 6.95)
    w = mix(1920, 3030, rise) + 690 * travel(v, 8.16, 11.93)
    screen(
        RIDGE,
        rt,
        960 - w / 2 + 360 * travel(v, 8, 11.93),
        -339 * travel(v, 8.16, 11.93),
        w,
        0,
        mouse=1 - smooth(v, 5.21, 5.51),
        edge=False,
    )
    if v < 5.5:
        shade(559, 115, 0.87 * (1 - smooth(v, 5.08, 5.5)))
        line_in(v, 0.1, 5.38, "Now that same slider moves the sun.", 157, 86)
    shade(544, 1043, 0.9 * smooth(v, 5.5, 6.49))
    line_in(v, 6.62, 9.47, "Rouge renders this landscape in real time.", 940, 78)
    line_in(v, 9.47, FINALE - SUNRISE, "What will you build with Rouge?", 940, 104)
