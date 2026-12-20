from design import box, dot, ease, line, mix, smooth, stroke, txt
from look import (
    BG,
    FG,
    GOLD,
    GREY,
    ICE,
    MINT,
    backdrop,
    chip,
    fade,
    screen,
    transition,
    words,
)
from reel import Reel

REEL = Reel("amp")
N = REEL.notes
FULL = (160, 34, 1600)
SIDE = (60, 206, 1180)
BLOCK = float(N["block_us_of_audio"]) / 1000
COST = float(N["dsp_us_per_block"]) / 1000
assert N["surface_frame_image_bytes_uploaded"] == "0"
assert N["surface_frame_layouts"] == "0" and N["surface_frame_paints"] == "0"


def clock(t):
    return min(t + REEL.marks["play"], REEL.duration - 0.05)


def lane(x, y, w, h, name, detail, c, a, hot):
    if a <= 0:
        return
    box(x, y, w, h, 22, BG, a * 0.9)
    box(x, y, w, h, 22, c, a * (0.07 + 0.12 * hot))
    box(x, y, w, h, 22, c, a * (0.45 + 0.55 * hot), 2)
    txt(name, x + 28, y + 52, 38, c, 0, a)
    txt(detail, x + 28, y + 98, 27, FG, 3, a * 0.86)


def link(x, y, h, label, c, a, t):
    if a <= 0:
        return
    line(x, y, x, y + h, c, a * 0.8, 2.5)
    stroke([(x - 9, y + h - 12), (x, y + h), (x + 9, y + h - 12)], c, a * 0.8, 2.5)
    q = (t * 1.4) % 1
    dot(x, y + h * q, 5, FG, a * (1 - abs(q - 0.5) * 1.6))
    txt(label, x + 26, y + h / 2 + 9, 27, c, 2, a)


def amp(t):
    backdrop("2A2114", 1, 0.5, 0.5)
    rt = clock(t)
    move = smooth(t, 8.3, 9.2)
    place = tuple(mix(a, b, move) for a, b in zip(FULL, SIDE))
    screen(REEL, rt, *place, None, 22)
    if t < 8.4:
        a = fade(t, 3.6, 4.1, 8.0, 8.4)
        chip(f"one audio block   {BLOCK:.1f} ms", 160, 1012, 30, GOLD, a, 2)
        chip(
            f"this amp needs   {COST:.2f} ms",
            760,
            1012,
            30,
            MINT,
            fade(t, 5.4, 5.9, 8.0, 8.4),
            2,
        )
    if move:
        x, w = 1296, 566
        1 - smooth(t, 21.5, 22)
        box(x - 28, 164, w + 56, 742, 34, FG, 0.035 * move)
        box(x - 28, 164, w + 56, 742, 34, GREY, 0.4 * move, 1.6)
        txt("tide-amp", x, 222, 30, GREY, 2, move)
        txt("one Rust binary", x + w, 222, 30, FG, 3, move * ease(t, 9.3, 9.8), "right")
        steps = [
            ("audio thread", f"{N['block']} samples every {BLOCK:.1f} ms", GOLD, 12.7),
            ("scope thread", "draws straight to a GPU surface", MINT, 14.4),
            ("interface", "five knobs, one compositor", ICE, 16.3),
        ]
        for i, (name, detail, c, at) in enumerate(steps):
            a = ease(t, 9.5 + i * 0.25, 10.0 + i * 0.25)
            hot = fade(t, at, at + 0.3, at + 1.7, at + 2.4)
            lane(x, 258 + i * 214, w, 134, name, detail, c, a, hot)
        link(x + 60, 396, 72, "lock-free ring", GOLD, ease(t, 13.6, 14.1), t)
        copied = N["surface_frame_image_bytes_uploaded"]
        link(x + 60, 610, 72, f"{copied} pixels copied", MINT, ease(t, 16.9, 17.4), t)
        words("No bridge.", t - 19.4, x, 876, 36, FG, 0)
        words("No second language.", t - 20.2, x + w, 876, 36, MINT, 0, "right")
    transition(t - 22)
