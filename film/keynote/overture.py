from math import cos, sin

import skia as sk

import design as d
from design import box, dot, fill, line, mix, paint, pop, push, smooth

from .art import (
    BLACK,
    CANVAS,
    WHITE,
    picture,
    rect,
    screen,
    shade,
    text,
    travel,
)
from .glass import transport
from .timing import GALLERY


def brush(u):
    push(960, 540, 1.065)
    picture("night.jpg", -960, -634, 1920)
    path = sk.Path().moveTo(-1250, 167)
    path.cubicTo(-580, -236, -195, 217, 442, -85)
    path.cubicTo(641, -180, 846, -241, 1260, -250)
    stroke = sk.PathMeasure(path, False)
    length = stroke.getLength() * smooth(u, 0, 2.08)
    if length > 0:
        part = sk.Path()
        stroke.getSegment(0, length, part, True)
        tip, _ = stroke.getPosTan(length)
        mask = sk.Surface(480, 320)
        canvas = mask.getCanvas()
        canvas.clear(0)
        canvas.scale(0.25, 0.25)
        canvas.translate(960, 640)
        ink = paint(WHITE)
        ink.setMaskFilter(sk.MaskFilter.MakeBlur(sk.BlurStyle.kNormal_BlurStyle, 11))
        for k in range(0, int(length) + 1, 13):
            location, _ = stroke.getPosTan(k)
            radius = 169 + 58 * sin(k * 0.004) + 13 * cos(k * 0.021)
            canvas.drawCircle(*location, radius, ink)
        for k in range(14):
            canvas.save()
            canvas.translate(0, 118 * sin(k * 7.16))
            canvas.drawPath(part, paint(WHITE, 0.28, 2.5 + k % 5))
            canvas.restore()
        bounds = rect(-960, -640, 1920, 1280)
        d.C.saveLayer(bounds, None)
        picture("light.jpg", -960, -634, 1920)
        d.C.drawImageRect(
            mask.makeImageSnapshot(),
            bounds,
            d.sample,
            sk.Paint(BlendMode=sk.BlendMode.kDstIn),
        )
        pop()
        dot(tip.x(), tip.y(), radius, BLACK, 0.62, 4)
        dot(tip.x(), tip.y(), radius, WHITE, 0.91, 2)
        dot(tip.x(), tip.y(), 4, WHITE)
    picture("light.jpg", -960, -634, 1920, a=smooth(u, 1.63, 2.39))
    pop()
    shade(452, 1032, 0.91)


def collaborator(x, y, h, name, color):
    line(x, y - h, x, y + 6, color, 1, 4)
    top = y - h - 45 if h > 50 else y + 5
    box(x - 2, top, 113, 46, 5, color)
    text(name, x + 54, top + 33, 30, WHITE)


def typesetting(u):
    pull = travel(u, 2.37, 3)
    scale = mix(1.03, 5.62, pull)
    push(mix(955, 960 - 388 * 5.62, pull), mix(524, 540 - 113.5 * 5.62, pull), scale)
    box(-724, -427, 1448, 1190, 3, "FBF9F3")
    ink = "27282D"
    text("01   /   FIELD NOTES", -584, -328, 20, ink, 1, "left", 2)
    text("AORAKI   43°35′ S", 574, -328, 20, ink, 1, "right", 2)
    line(-584, -302, 574, -302, ink, 0.45, 1.8)
    title = "First light"[: 5 + round(6 * smooth(u, 0.56, 1.38))]
    text(title, -590, -153, 139, ink, align="left", spacing=-0.059)
    collaborator(
        -580 + d.measure(title, 139, 0, sp=-0.059 * 139), -153, 105, "Maya", "BD3677"
    )
    picture("light.jpg", 201, -66, 374, 359, src=(258, 150, 1250, 1200))
    passage = "We reached the lake before dawn. The first light hit the summit just after six."
    passage += " The ridge turned gold."[: round(23 * smooth(u, 1.44, 2.35))]
    x = -583
    y = -27
    for word in passage.split():
        advance = d.measure(word + " ", 43, 1, sp=-1.118)
        if x + advance > 164:
            x = -583
            y += 61
        if word in ("first", "light"):
            box(x - 3, y - 42, advance, 54, 3, "8CB6FD", 0.44 * smooth(u, 0.73, 1.09))
        text(word, x, y, 43, ink, 1, "left", 1)
        x += advance
    collaborator(x - 6, y, 37, "Eli", "057F60")
    pop()
    shade(691, 967, 1)


def gallery(t):
    u = t - GALLERY
    if u < 3:
        brush(u * 0.86)
        blend = travel(u, 2.38, 3)
        if blend:
            scale = mix(3.14, 1.41, blend)
            screen(
                CANVAS,
                0,
                960 - 1004 * scale,
                540 - 542 * scale,
                1920 * scale,
                0,
                a=blend,
                edge=False,
            )
            shade(454, 1080, 0.92 * blend)
        title = "Photoshop’s brushes."
    elif u < 6:
        scale = mix(1.41, 1, travel(u, 3, 3.91))
        screen(
            CANVAS,
            0.68 + (u - 3),
            mix(960 - 1004 * 1.41, 0, travel(u, 3, 3.91)),
            540 - 540 * scale,
            1920 * scale,
            0,
            edge=False,
        )
        zoom = travel(u, 5.44, 6)
        if zoom:
            d.C.saveLayerAlpha(rect(0, 0, 1920, 1080), round(255 * zoom))
            push(960 * (1 - zoom), 540 * (1 - zoom), zoom)
            typesetting(0)
            pop()
            pop()
        shade(454, 1080, 0.99)
        title = "Figma’s infinite canvas."
    elif u < 9:
        typesetting(u - 6)
        title = "Google Docs’ live collaboration."
    else:
        transport(u - 9)
        title = "Apple’s Liquid Glass."
    text(title, 960, 940, 87)
    fill(BLACK, smooth(u, 11.78, 12))
