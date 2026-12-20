import re
from pathlib import Path

import design as d
from design import box, dot, ease, line, measure, mix, pop, push, smooth, stroke, txt
from look import (
    BG,
    CORAL,
    FG,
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

BUG = Reel("bug")
FIXED = Reel("fixed")
ROOT = Path("build")
HISTORY = (ROOT / "history.log").read_text()
TURNS = re.findall(r"^#\d+ \[user\] (.+)$", HISTORY, re.M)[:2]
CHANGE = re.search(r'text#selection .*label "([^"]+)" -> "(No selection)"', HISTORY)
STEPS = (ROOT / "selection.steps").read_text().splitlines()
FAILED = re.search(r"FAILED: (.+)", (ROOT / "before-replay.log").read_text()).group(1)
assert "passed;" in (ROOT / "after-replay.log").read_text()
assert CHANGE and CHANGE.group(2) == BUG.notes["after_focus"] == "No selection"
assert FIXED.notes["after_focus"] == CHANGE.group(1)
SOURCE = Path("demo/canvas/src/lib.rs").read_text()
CULPRIT = "selection.set(0);"
assert CULPRIT in SOURCE.split("if original {")[1].split("let header")[0]
PROMPT = "Fix the bug I just showed you."
FULL = (160, 34, 1600)
SIDE = (1010, 250, 850)


def typing(s, t, x, y, sz=44, c=MINT, duration=0.85, face=2):
    if t < 0:
        return
    a = s[: round(len(s) * min(1, t / duration))]
    txt(a, x, y, sz, c, face)
    if t < duration + 0.3:
        box(x + measure(a, sz, face) + 5, y - sz * 0.83, 4, sz, 1, c)


def spark(x, y, t, sz=1, a=1):
    import math

    push(x, y, sz, 18 * t)
    for i in range(12):
        d.C.rotate(30)
        line(0, 18, 0, 46 + 8 * math.sin(i * 3 + t * 4), MINT, 0.94 * a, 7)
    pop()


def check(x, y, u, c=MINT):
    dot(x, y, 23, c, 0.12 * u)
    dot(x, y, 23, c, u, 2)
    stroke([(x - 10, y), (x - 3, y + 7), (x + 11, y - 8)], c, u, 4)


def cross(x, y, u, c=CORAL):
    dot(x, y, 23, c, 0.12 * u)
    dot(x, y, 23, c, u, 2)
    line(x - 9, y - 9, x + 9, y + 9, c, u, 4)
    line(x + 9, y - 9, x - 9, y + 9, c, u, 4)


def team(t):
    backdrop("241A1C" if t < 12.6 else "0D251F", 1, 0.5, 0.5)
    move = smooth(t, 7.0, 7.8) * (1 - smooth(t, 16.7, 17.5))
    place = tuple(mix(a, b, move) for a, b in zip(FULL, SIDE))
    x, y, w = place
    k = w / 1920
    fixed = t >= 14.6
    if fixed:
        rt = min(FIXED.marks["select"] - 0.5 + (t - 14.6) * 1.5, FIXED.duration - 0.05)
        screen(FIXED, rt, x, y, w, None, 20)
    else:
        rt = min(BUG.marks["select"] - 0.75 + t * 1.6, BUG.duration - 0.05)
        screen(BUG, rt, x, y, w, None, 20)
    sx, sy = x + 1660 * k, y + 1050 * k
    lost = fade(t, 2.3, 2.7, 6.6, 7.0) if not fixed else 0
    box(sx - 16 * k, sy - 34 * k, 270 * k, 60 * k, 12 * k, CORAL, lost * 0.12)
    box(sx - 16 * k, sy - 34 * k, 270 * k, 60 * k, 12 * k, CORAL, lost, 2.5)
    kept = ease(t, 16.4, 16.9) if fixed else 0
    box(sx - 16 * k, sy - 34 * k, 270 * k, 60 * k, 12 * k, MINT, kept, 2.5)
    ask = fade(t, 4.3, 4.9, 7.0, 7.5)
    if ask:
        box(0, 0, 1920, 1080, 0, BG, 0.5 * ask)
        box(373, 465, 1174, 150, 75, "1B302A", ask)
        box(373, 465, 1174, 150, 75, MINT, 0.34 * ask, 2)
        if ask > 0.5:
            typing(PROMPT, t - 5.0, 443, 556, 49, FG, 1.5)
        dot(1464, 540, 48, MINT, ask)
        line(1464, 562, 1464, 520, BG, ask, 5)
        stroke([(1445, 537), (1464, 518), (1483, 537)], BG, ask, 5)
    if move:
        left = 78
        if t < 12.5:
            a = move * (1 - smooth(t, 12.1, 12.5))
            spark(left + 30, 286, t, 0.6, a)
            if t > 7.5:
                typing("rouge ui history", t - 7.6, left + 84, 304, 46, MINT, 0.7)
            for i, step in enumerate(TURNS):
                q = t - 8.5 - 0.55 * i
                u = ease(q, 0, 0.46)
                if not u:
                    continue
                dot(left + 30, 414 + 92 * i, 10, ICE, u * a)
                words("you", q, left + 72, 430 + 92 * i, 40, ICE, 2, "left", a)
                words(step, q, left + 220, 430 + 92 * i, 44, FG, 2, "left", a)
            line(left + 30, 426, left + 30, 494, ICE, ease(t, 9.0, 9.5) * a, 2)
            words("selection", t - 9.9, left + 72, 650, 38, GREY, 2, "left", a)
            words(CHANGE.group(1), t - 10.1, left + 72, 718, 50, FG, 2, "left", a)
            u = ease(t, 10.4, 10.9) * a
            ax = left + 92 + measure(CHANGE.group(1), 50, 2)
            line(ax, 702, ax + 74, 702, CORAL, u, 4)
            stroke([(ax + 60, 688), (ax + 76, 702), (ax + 60, 716)], CORAL, u, 4)
            words(CHANGE.group(2), t - 10.55, ax + 104, 718, 50, CORAL, 2, "left", a)
        else:
            a = ease(t, 12.5, 12.9) * move
            box(left, 232, 860, 276, 24, "0B1412", a)
            box(left, 232, 860, 276, 24, MINT, 0.19 * a, 2)
            for i, step in enumerate(STEPS):
                words(
                    step,
                    t - 12.8 - 0.22 * i,
                    left + 42,
                    312 + 72 * i,
                    36,
                    ICE if i == 2 else FG,
                    2,
                    "left",
                    a,
                )
            fail = fade(t, 13.7, 14.0, 15.6, 15.9)
            cross(left + 34, 592, fail * a)
            txt("FAIL", left + 78, 606, 44, CORAL, 2, fail * a)
            txt(
                "expected Layer 5,027",
                left + 220,
                604,
                36,
                FG,
                3,
                fail * (CHANGE.group(1) == "Layer 5,027"),
            )
            fix = ease(t, 14.5, 14.9) * a
            txt(CULPRIT, left + 42, 716, 48, CORAL if t < 15.6 else GREY, 2, fix)
            line(
                left + 34,
                702,
                left + 34 + (measure(CULPRIT, 48, 2) + 16) * ease(t, 15.0, 15.5),
                702,
                CORAL,
                fix,
                5,
            )
            ok = ease(t, 15.9, 16.3)
            check(left + 34, 592, ok * a)
            txt("PASS", left + 78, 606, 44, MINT, 2, ok * a)
            txt("selection stays", left + 220, 604, 36, FG, 3, ok * a)
    done = ease(t, 17.4, 17.9)
    chip("PASS   selection stays", 960, 1022, 30, MINT, done, 2, "center")
    transition(t - 20)
