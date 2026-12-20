import json
from functools import lru_cache
from math import cos, sin, tau
from pathlib import Path
from random import Random

import skia as sk

import design as d
from design import col, dot, fill, line, mix, paint, pop, push, smooth

from .art import (
    BLACK,
    RED,
    WHITE,
    fade,
    light,
    line_in,
    picture,
    ramp,
    text,
    travel,
    typeset,
)
from .timing import AGENT, BUILT_IN, CHOICES, PLATFORMS

FEATURES = [
    "A component library",
    "Routing",
    "An icon set",
    "An animation library",
    "Data tables",
    "Drag and drop",
    "Virtualized lists",
    "A UI test harness",
]
PACKAGES = json.loads(Path(__file__).with_name("packages.json").read_text())
COLORS = [
    "65ECDD",
    "58D5FF",
    "729FFF",
    "A18AFF",
    "C888FF",
    "F796CC",
    "FF9C88",
    "FFD282",
]
ORIGIN = 577
PORT = 1012
FORKS = (0, -30, 30)
COLUMNS = [(5, 215), (8, 122), (14, 77), (26, 44), (44, 26)]
ROW_BEAT = 1.5
QUESTION = ROW_BEAT * (len(FEATURES) + 2)


def baseline(i):
    return 244 + 103 * i


def category(i, a):
    y = baseline(i)
    name, color = FEATURES[i], COLORS[i]
    text(name, 81, y + 18, 51, a=a, align="left")
    right = 81 + typeset(name, 51, 0, -0.035)[1]
    line(right + 21, y, ORIGIN, y, color, 0.32 * a, 1.5)
    dot(ORIGIN, y, 6, color, a)
    dot(ORIGIN, y, 2.6, WHITE, a)


def built_in(t):
    u = t - BUILT_IN
    text("Rouge includes everything you need to build complex apps.", 960, 137, 67)
    for i in range(len(FEATURES)):
        q = travel(u, 0.44 + i * 0.24, 2.21 + i * 0.24)
        if not q:
            picture(braid(i), 550, 150, 540)
        options(i, 1 - q)
        category(i, 1)
        if q:
            ribbon(i, 1, q)
    settle = travel(u, 2.78, 3.95)
    light(1081, 604, 197, RED, settle * 0.26)
    dot(1081, 604, 11, RED, settle)
    picture("enamel.png", 1118 + 68 * (1 - settle), 604 - 730 * 9 / 32, 730, a=settle)
    fill(BLACK, 1 - fade(u, 0, AGENT - BUILT_IN, 0.23))


@lru_cache(8)
def fibers(i):
    rng = Random(310 + i)
    y = baseline(i)
    strands = []
    for j in range(len(PACKAGES[i])):
        f = j / (len(PACKAGES[i]) - 1) - 0.5
        phase = i * 1.77 + (j % 3) * 2.25
        mid = 796 + cos(phase) * 60 + f * 43
        waist = (
            604
            + (y - 604) * 0.45
            + sin(phase) * 110
            + f * 65
            + 29 * sin(f * tau + i * 1.71)
        )
        slope = f * 71 + cos(phase) * 61
        strands.append((mid, waist, slope, y + FORKS[j % 3], rng.uniform(0.1, 0.28)))
    return strands


def ribbon(i, progress, fold):
    y = baseline(i)
    group = fibers(i)
    for j, (mid, waist, slope, end, alpha) in enumerate(group):
        if fold == 1:
            break
        q = 1 - (1 - fold) ** (0.85 + 0.48 * j / len(group))
        mx = mix(mid, 831, q)
        my = mix(waist, (604 + y) / 2, q)
        rise = mix(slope, (604 - y) * 0.5, q)
        path = sk.Path().moveTo(ORIGIN, y)
        path.cubicTo(672 + q * 33, y, mx - 81, my - rise, mx, my)
        path.cubicTo(
            mx + 81,
            my + rise,
            895 + q * 54,
            mix(end, 604, q),
            mix(PORT, 1081, q),
            mix(end, 604, q),
        )
        pen = paint(COLORS[i], alpha * (1 - fold), 1.55)
        if progress < 1:
            measure = sk.PathMeasure(path, False)
            length = measure.getLength() * smooth(
                progress, j * 0.0028, 0.72 + j * 0.0028
            )
            if length <= 0:
                continue
            part = sk.Path()
            measure.getSegment(0, length, part, True)
            path = part
            if j % 6 == 0:
                pos, _ = measure.getPosTan(length)
                dot(*pos, 2.4, COLORS[i], 0.95)
        d.C.drawPath(path, pen)
    if fold:
        path = sk.Path().moveTo(ORIGIN, y).cubicTo(831, y, 811, 604, 1081, 604)
        pen = ramp(ORIGIN, 0, 1081, 0, [col(COLORS[i], fold), col(RED, fold)])
        pen.setStyle(sk.Paint.kStroke_Style)
        pen.setStrokeWidth(3.6)
        d.C.drawPath(path, pen)
        if fold < 1:
            curve = sk.PathMeasure(path, False)
            tip, _ = curve.getPosTan(fold * curve.getLength())
            light(*tip, 34, COLORS[i], 0.58)
            dot(*tip, 5, WHITE)


@lru_cache(8)
def braid(i):
    surface = sk.Surface(1080, 1800)
    original = d.C
    d.C = surface.getCanvas()
    try:
        d.C.clear(0)
        d.C.scale(2, 2)
        d.C.translate(-550, -150)
        ribbon(i, 1, 0)
    finally:
        d.C = original
    return surface.makeImageSnapshot()


@lru_cache(8)
def catalog(i):
    recorder = sk.PictureRecorder()
    canvas = recorder.beginRecording(520, 1080)
    first = len(FORKS)
    color = COLORS[i]
    for k, (count, width) in enumerate(COLUMNS):
        size = 87 / count
        for j, name in enumerate(PACKAGES[i][first : first + count]):
            blob, length = typeset(name, size, 3, -0.027)
            y = baseline(i) + (j - (count - 1) / 2) * 91 / count
            canvas.drawCircle(12 / count, y, 8 / count, paint(color, 0.83))
            canvas.save()
            canvas.translate(44 / count, y + size * 0.34)
            canvas.scale(min(1, (width - 103 / count) / length), 1)
            canvas.drawTextBlob(blob, 0, 0, paint(color, 0.92 - k * 0.11))
            canvas.restore()
        first += count
        canvas.translate(width, 0)
    return recorder.finishRecordingAsPicture()


def options(i, a, details=1):
    if not a:
        return
    for name, offset in zip(PACKAGES[i], FORKS):
        y = baseline(i) + offset
        dot(PORT, y, 4.5, COLORS[i], a)
        text(name, PORT + 17, y + 8.5, 26, COLORS[i], a, "left", 2)
    if not details:
        return
    push(PORT + 382, 0)
    d.C.drawPicture(catalog(i), None, paint(WHITE, a * details))
    pop()


def stack(t):
    u = t - CHOICES
    scale = 1 + 0.29 * (1 - travel(u, 2.24, 10.73))
    push(90 * (1 - scale), 221 * (1 - scale), scale)
    for i in range(len(FEATURES)):
        start = ROW_BEAT * (i + 1) - 0.15
        a = smooth(u, start, start + 0.3)
        if not a:
            break
        q = smooth(u, start + 0.09, start + 1.37)
        if q == 1:
            picture(braid(i), 550, 150, 540)
        elif q:
            ribbon(i, q, 0)
        options(i, smooth(q, 0.52, 1), smooth(u, 10.46, 11.14))
        category(i, a)
        light(ORIGIN, baseline(i), 64, COLORS[i], 0.29 * fade(u, start, start + 1.78))
    pop()
    duration = PLATFORMS - CHOICES
    line_in(u, -0.28, QUESTION, "React doesn’t ship with:", 137, 94)
    line_in(
        u, QUESTION, duration + 0.2, "Hundreds of packages. How do you choose?", 137, 78
    )
    fill(BLACK, 1 - fade(u, 0, duration, 0.24))
