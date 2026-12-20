import re
from functools import lru_cache
from pathlib import Path

import numpy as np
import skia as sk
from PIL import Image

import design as d
from design import (
    begin,
    box,
    cb_mark,
    check,
    dot,
    ease,
    fill,
    glow,
    image,
    line,
    measure,
    mix,
    pointer,
    pop,
    push,
    sat,
    smooth,
    stroke,
    txt,
    zoom,
)

BG = "060908"
FG = "F5F8F6"
ICE = "9CCCFB"
MINT = "93F2BC"
GREY = "A7B3AE"
CORAL = "FFA893"
LILAC = "C8B5FF"
GOLD = "FFD399"
ROOT = Path("build")

trace = (
    (ROOT / "after.log")
    .read_text()
    .split("outline --within archive")[1]
    .split("press Escape")[0]
)
mounted = len(re.findall(r"^\s+text#item-", trace, re.MULTILINE))
assert 0 < mounted < 50 and "ir_9000000.wav" in trace
steps = (ROOT / "selection.steps").read_text().splitlines()
assert (
    "No preset" in (ROOT / "history.log").read_text()
    and "Preset 14" in (ROOT / "agent.log").read_text()
)
assert "10_000_000" in Path("demo/src/lib.rs").read_text()


@lru_cache(8)
def atmosphere(color):
    rng = np.random.default_rng(55)
    y, x = np.mgrid[0:540, 0:960].astype("f")
    x /= 960
    y /= 540
    v = (
        np.exp(-((x - 0.716) ** 2 * 7 + (y - 0.49) ** 2 * 4)) * 0.88
        + np.exp(-((x - 0.9) ** 2 * 13 + (y - 1) ** 2 * 9)) * 0.36
    )
    rgb = np.array([int(color[i : i + 2], 16) for i in (0, 2, 4)])
    pixels = np.zeros((540, 960, 4), np.uint8)
    pixels[:, :, :3] = np.clip(
        np.array([6, 9, 8]) + v[:, :, None] * rgb + rng.normal(0, 0.85, (540, 960, 1)),
        0,
        255,
    )
    pixels[:, :, 3] = 255
    return sk.Image.fromarray(pixels, colorType=sk.ColorType.kRGBA_8888_ColorType)


def backdrop(color="092B21"):
    d.C.drawImageRect(atmosphere(color), sk.Rect.MakeWH(1920, 1080), d.sample)


def words(s, t, x, y, size=90, c=FG, face=0, align="left", alpha=1.0):
    u = ease(t, 0, 0.62)
    if not u or alpha <= 0:
        return
    push()
    d.C.clipRect(sk.Rect.MakeXYWH(0, y - size * 1.15, 1920, 1.48 * size))
    txt(
        s,
        x,
        y + size * (1.0 - u) * 1.18,
        size,
        c,
        face,
        alpha * min(1.0, u * 1.6),
        align,
    )
    pop()


def title(s, t, y, size=90, c=FG, face=0, alpha=1.0):
    words(s, t, 960, y, size, c, face, "center", alpha)


def plate(name, x, y, w, crop=None, r=24, edge=True, alpha=1.0):
    if alpha <= 0:
        return
    im = image(name)
    src = sk.Rect.MakeXYWH(*(crop or (0, 0, im.width(), im.height())))
    h = w * src.height() / src.width()
    dest = sk.Rect.MakeXYWH(x, y, w, h)
    if edge:
        for i in (18, 9, 3):
            box(x - i, y - i + 5, w + i * 2, h + i * 2, r + i, "000000", 0.13 * alpha)
    push()
    if r:
        d.C.clipRRect(sk.RRect.MakeRectXY(dest, r, r), True)
    d.C.drawImageRect(im, src, dest, d.sample, d.paint(FG, alpha))
    pop()
    if edge:
        box(x, y, w, h, r, "DCF9ED", 0.29 * alpha, 1.8)


def stack(f, cx, cy, w, alpha=1.0):
    plate(
        f"stack/{round(max(0, min(180, f))):03d}",
        cx - w / 2,
        cy - w * 0.4,
        w,
        None,
        0,
        False,
        alpha,
    )


def clip(prefix, t, n, fps=60):
    return f"{prefix}_{round(max(0, min(n, t * fps)))}"


def typing(s, t, x, y, sz=44, c=MINT, duration=0.85, alpha=1.0):
    if t < 0 or alpha <= 0:
        return
    a = s[: round(len(s) * sat(t / duration))]
    txt(a, x, y, sz, c, 2, alpha)
    if t < duration + 0.28:
        box(x + measure(a, sz, 2) + 5, y - sz * 0.83, 4, sz, 1, c, alpha)


def syntax(s, t, x, y, size, alpha=1.0):
    u = ease(t, 0, 0.5) * alpha
    if u <= 0:
        return
    for part in re.findall(r'"[^"]*"|\w+|[^\w"]+', s):
        c = (
            MINT
            if part.startswith('"')
            else ICE
            if part
            in (
                "signal",
                "slider",
                "text",
                "amp_scope",
                "surface",
                "backdrop",
                "Glass",
                "effect",
                "TubeGlow",
                "TubeWave",
                "ShaderEffect",
                "at_most",
            )
            else LILAC
            if part in ("let", "move", "fn", "impl", "const", "view")
            else GOLD
            if part in ("Inputs", "BOTH", "WGSL")
            else FG
        )
        txt(part, x, y + (1.0 - ease(t, 0, 0.5)) * 16, size, c, 2, u)
        x += measure(part, size, 2)


def transition(t, tail=0.36):
    fill(BG, smooth(t, -tail, 0))


def spark(x, y, t, sz=1.0, alpha=1.0):
    if alpha <= 0:
        return
    push(x, y, sz, 18 * t)
    for i in range(12):
        d.C.rotate(30)
        line(0, 18, 0, 46 + 8 * np.sin(i * 3 + t * 4), MINT, 0.94 * alpha, 7)
    pop()


def beyond_react(t):
    if t < 11.5:
        backdrop("0E261F")
        fade = 1.0 - smooth(t, 10.9, 11.45)
        title("Think about the software people love most.", t, 124, 68, FG, alpha=fade)

        cards = [
            ("lumina", "Creative canvases", "Photoshop  ·  Figma", ICE, 76),
            ("collab", "Multiplayer editors", "Google Docs", LILAC, 684),
            ("boosted", "Real-time audio DSP", "Neural Amp Modeler", GOLD, 1292),
        ]
        for idx, (img, cat, ex, col_hex, x) in enumerate(cards):
            st = t - 0.38 - idx * 0.72
            u = ease(st, 0, 0.85)
            if not u:
                continue
            cx = x + 276
            words(cat, st, cx, 212, 36, col_hex, 0, "center", fade)
            words(ex, st - 0.12, cx, 252, 26, GREY, 3, "center", fade)
            yy = 290 + (1.0 - u) * 74
            plate(img, x, yy, 552, None, 20, True, u * fade)

        title(
            "120 Hz GPU shaders.   Live multiplayer replicas.   Real-time audio threads.",
            t - 3.3,
            738,
            40,
            MINT,
            3,
            fade,
        )
        title(
            "Software that feels like an instrument — not a form.",
            t - 5.2,
            852,
            64,
            FG,
            0,
            fade,
        )
        transition(t - 11.5, 0.32)
    else:
        a = t - 11.5
        backdrop("1D1216")
        title("Would you ever build these in React?", a, 368, 82, FG)
        if a >= 2.6:
            glow(960, 545, 620, CORAL, 0.16 * ease(a, 2.6, 3.4))
            title("Never.", a - 2.6, 568, 168, CORAL)
            title(
                "The DOM was built for documents and forms — not 120 Hz GPU & audio engines.",
                a - 3.25,
                748,
                42,
                GREY,
                3,
            )
        transition(t - 18.0)


def axes_and_mission(t):
    backdrop("0E191E")
    if t < 22.5:
        u = ease(t, 0, 0.85)
        dim = 1.0 - 0.88 * smooth(t, 8.8, 9.5) + 0.88 * smooth(t, 18.4, 19.1)
        dim = sat(dim)

        for x in range(320, 1700, 100):
            for y in range(280, 820, 90):
                dot(x, y, 2.5, GREY, 0.34 * u * dim)

        line(240, 840, 240, 840 - 615 * u, GREY, u * dim, 3)
        line(240, 840, 240 + 1450 * u, 840, GREY, u * dim, 3)
        stroke([(227, 243), (240, 223), (253, 243)], GREY, u * dim, 3)
        stroke([(1670, 827), (1691, 840), (1670, 853)], GREY, u * dim, 3)
        words("Powerful", t, 195, 152, 54, FG, 3, alpha=dim)
        words("GPU, threads & pixel control", t - 0.2, 195, 194, 28, GREY, 3, alpha=dim)
        words("Easy to use", t, 1692, 926, 54, FG, 3, "right", alpha=dim)
        words(
            "Declarative DX & fast iteration",
            t - 0.2,
            1692,
            968,
            28,
            GREY,
            3,
            "right",
            alpha=dim,
        )

        p1 = ease(t - 2.0, 0, 0.6)
        if p1:
            dot(1480, 712, 38 * p1, ICE, 0.13 * p1 * dim)
            dot(1480, 712, 15 * p1, ICE, p1 * dim)
            words(
                "Web UI  ·  React & DOM",
                t - 2.0,
                1430,
                648,
                44,
                ICE,
                0,
                "center",
                dim,
            )
            words(
                "Fast to write — hits a glass ceiling on heavy apps",
                t - 2.3,
                1430,
                772,
                27,
                GREY,
                3,
                "center",
                dim,
            )

        p2 = ease(t - 4.7, 0, 0.6)
        if p2:
            dot(390, 300, 38 * p2, CORAL, 0.13 * p2 * dim)
            dot(390, 300, 15 * p2, CORAL, p2 * dim)
            words(
                "Native Graphics",
                t - 4.7,
                436,
                308,
                46,
                CORAL,
                0,
                "left",
                dim,
            )
            words(
                "C++, Metal & Vulkan — months of plumbing",
                t - 5.0,
                436,
                352,
                27,
                GREY,
                3,
                "left",
                dim,
            )

        if 8.8 <= t < 19.2:
            b = t - 9.0
            mfade = (1.0 - smooth(t, 18.3, 19.0)) * smooth(t, 8.8, 9.4)
            box(130, 165, 1660, 680, 34, "07120F", 0.95 * mfade)
            box(130, 165, 1660, 680, 34, MINT, 0.28 * mfade, 2)
            cb_mark(
                228,
                258,
                64,
                FG,
                MINT,
                mfade * ease(b, 0, 0.7),
                1.0 - ease(b, 0, 0.95),
            )
            words("ContextBridge", b - 0.1, 282, 278, 56, FG, 0, "left", mfade)

            words(
                "Everyone says: ship the same CRUD apps faster.",
                b - 0.75,
                192,
                410,
                48,
                GREY,
                3,
                "left",
                mfade,
            )
            words(
                "We want developers to aim higher.",
                b - 2.3,
                192,
                532,
                84,
                FG,
                0,
                "left",
                mfade,
            )
            words(
                "Be more ambitious.  Build better software.",
                b - 4.0,
                192,
                646,
                66,
                MINT,
                0,
                "left",
                mfade,
            )
            words(
                "There shouldn’t be a trade-off between ease of use and raw power.",
                b - 5.6,
                192,
                748,
                42,
                FG,
                3,
                "left",
                mfade,
            )

        if t >= 18.9:
            v = smooth(t, 19.0, 20.1)
            line(1480, 712, 1480, mix(712, 300, v), ICE, 0.72 * v, 3.5)
            line(790, 300, mix(790, 1480, v), 300, CORAL, 0.72 * v, 3.5)
            lock = ease(t, 19.3, 20.3)
            glow(1480, 300, 440, MINT, 0.25 * lock)
            cb_mark(
                1480,
                300,
                70,
                MINT if lock > 0.82 else CORAL,
                MINT if lock > 0.82 else ICE,
                v,
                (1.0 - lock) * 1.4,
            )
            q = ease(t, 19.9, 21.6)
            for j in range(3):
                dot(
                    1480,
                    300,
                    34 + q * (138 - j * 36),
                    MINT,
                    v * (1.0 - q),
                    3,
                )
            words("Both.", t - 19.95, 1396, 324, 84, MINT, 0, "right")
            dot(1480, 300, 2200 * smooth(t, 21.8, 22.5) ** 3, BG)
    else:
        r = t - 22.5
        glow(960, 535, 1080, "388A64", 0.36 * ease(r, 0, 1.1))
        cb_mark(805, 250, 44, FG, MINT, ease(r, 0.1, 0.8))
        words("ContextBridge", r - 0.12, 846, 266, 42, GREY, 3)
        zoom(0.93 + ease(r, 0, 1.6) * 0.07)
        title("Rouge", r, 555, 286, MINT)
        title("Declarative UI.   GPU power.   Built in Rust.", r - 0.55, 712, 60, FG, 3)
        pop()
        transition(t - 28.0)


def signals_dx(t):
    backdrop("09281F")
    if t < 16.2:
        u = ease(t, 0, 1.0)
        rx = 880 + 260 * (1.0 - u)
        ry = 152
        rw = 964
        sweep_t = t - 7.2
        img = (
            "select"
            if sweep_t < 0
            else clip("drive", sweep_t, 45, 60)
            if sweep_t < 0.85
            else "boosted"
        )
        plate(img, rx, ry, rw, None, 24)

        scale = rw / 1440.0
        if 6.2 < t < 8.4:
            q = smooth(t, 6.2, 7.2)
            px = rx + mix(960, 1205, q) * scale
            py = ry + mix(240, 38, q) * scale
            pointer(px, py, sweep_t)

        phase2 = smooth(t, 6.8, 7.4)
        early = 1.0 - phase2

        if early > 0:
            words(
                "START WITH DEVELOPER EXPERIENCE",
                t,
                96,
                182,
                30,
                MINT,
                3,
                alpha=early,
            )
            words("Reads like React.", t - 0.18, 96, 274, 72, FG, alpha=early)
            words("Runs like metal.", t - 0.42, 96, 360, 72, MINT, alpha=early)

        if phase2 > 0:
            words(
                "WORK BACKWARDS TO THE ENGINE",
                t - 6.8,
                96,
                182,
                30,
                GOLD,
                3,
                alpha=phase2,
            )
            words(
                "Components run once.",
                t - 6.95,
                96,
                274,
                68,
                FG,
                alpha=phase2,
            )
            words(
                "Zero Virtual DOM.",
                t - 7.15,
                96,
                360,
                68,
                MINT,
                alpha=phase2,
            )

        box(92, 416, 736, 356, 24, "081310", 0.92 * u)
        box(92, 416, 736, 356, 24, MINT, 0.24 * u, 2)
        val_str = "0.88" if sweep_t >= 0.1 else "0.36"
        code_lines = [
            f"let drive = signal({val_str});",
            "view! {",
            "    <slider value=drive/>",
            '    <text>"{drive_db} dB"</text>',
            "    <amp_scope drive/>",
            "}",
        ]
        for idx, ln in enumerate(code_lines):
            syntax(ln, t - 0.5 - idx * 0.14, 130, 482 + idx * 48, 35, u)

        if sweep_t > 0:
            tr = ease(sweep_t, 0.05, 0.7) * (1.0 - smooth(t, 14.8, 15.8))
            if tr > 0:
                p1 = sk.Path()
                p1.moveTo(695, 626)
                p1.cubicTo(940, 626, 1120, ry + 382 * scale, rx + 895 * scale, ry + 382 * scale)
                d.C.drawPath(p1, d.paint(MINT, 0.82 * tr, 3.5))
                dot(rx + 895 * scale, ry + 382 * scale, 8, MINT, tr)

                p2 = sk.Path()
                p2.moveTo(545, 674)
                p2.cubicTo(820, 674, 980, ry + 250 * scale, rx + 510 * scale, ry + 250 * scale)
                d.C.drawPath(p2, d.paint(GOLD, 0.82 * tr, 3.5))
                dot(rx + 510 * scale, ry + 250 * scale, 8, GOLD, tr)

        words(
            "No re-renders. No tree diffing. Only properties reading the signal patch.",
            t - 7.8,
            96,
            856,
            40,
            GREY,
            3,
            alpha=phase2,
        )
        transition(t - 16.2, 0.3)
    else:
        b = t - 16.2
        title("And the instant you let go?", b, 372, 66, GREY, 3)
        title("0 frames.   0% CPU.", b - 0.32, 586, 154, MINT)
        title(
            "Idle windows draw nothing until a signal or input arrives.",
            b - 0.72,
            738,
            44,
            FG,
            3,
        )
        transition(t - 20.0)


def gpu_compositor(t):
    backdrop("08261D")
    if t < 9.5:
        u = ease(t, 0, 0.9)
        stack(175 - 18 * t, 1345, 535, 1165, u)
        words("SURFACES, GLASS & COMPOSITOR", t, 96, 186, 30, MINT, 3)
        words("Stream DSP & 3D", t - 0.2, 96, 286, 76, FG)
        words("straight to GPU.", t - 0.42, 96, 376, 76, MINT)

        box(92, 434, 690, 232, 22, "081310", 0.9 * u)
        box(92, 434, 690, 232, 22, MINT, 0.22 * u, 2)
        for idx, ln in enumerate(
            [
                "surface(dsp_scope)",
                "    .backdrop(Glass::new())",
                "    .effect(TubeGlow(drive))",
            ]
        ):
            syntax(ln, t - 0.7 - idx * 0.2, 126, 504 + idx * 52, 36, u)

        words(
            "Split-replica wgpu compositor",
            t - 1.6,
            96,
            754,
            44,
            FG,
            3,
        )
        words(
            "0 UI-thread locks   ·   0 CPU pixel copies",
            t - 2.0,
            96,
            822,
            44,
            MINT,
            0,
        )
        transition(t - 9.5)
    elif t < 18.0:
        a = t - 9.5
        plate(clip("slide", a - 0.65, 96, 36), 0, 0, 1920, None, 0, False)
        box(0, 0, 1920, 1080, 0, "020905", 0.18)
        title("Animations & refractive glass run in the compositor.", a, 185, 68)
        title("0 layouts.     0 paints.", a - 1.1, 922, 96, MINT)
        transition(t - 18.0)
    else:
        a = t - 18.0
        plate(clip("current", a, 270, 42), 0, 0, 1920, None, 0, False)
        box(0, 0, 1920, 1080, 0, "03110E", 0.28)
        title("Want pixel-level art direction? Write WGSL shaders inline.", a, 168, 60)

        u = ease(a - 0.4, 0, 0.7)
        box(130, 286, 860, 384, 26, "07120F", 0.88 * u)
        box(130, 286, 860, 384, 26, MINT, 0.3 * u, 2)
        for idx, ln in enumerate(
            [
                "impl ShaderEffect for TubeWave {",
                "    const WGSL: &'static str =",
                '        include_str!("tube.wgsl");',
                "    const INPUTS: Inputs = Inputs::BOTH;",
                "}",
            ]
        ):
            syntax(ln, a - 0.55 - idx * 0.14, 168, 364 + idx * 54, 30, u)

        title(
            "One WebGL2-compatible wgpu pipeline across desktop, web & mobile.",
            a - 0.9,
            936,
            46,
            MINT,
            3,
        )
        transition(t - 26.0)


def scale_and_collab(t):
    backdrop("09281F")
    if t < 7.5:
        u = ease(t, 0, 0.9)
        x = 1048 + 320 * (1.0 - u)
        y = 112
        click = t - 1.4
        jump = t - 4.4
        name = (
            "fixed"
            if click < 0
            else clip("menu", click, 31, 30)
            if click < 1.05
            else "opened"
            if jump < 0
            else "far"
        )
        plate(name, x, y, 760, (1080, 0, 360, 460), 28)

        if 0.7 < t < 2.2 or 3.7 < t < 5.3:
            is_j = t >= 3.0
            px = x + (223 if not is_j else 296) * (760 / 360)
            py = y + (38 if not is_j else 90) * (760 / 360)
            pointer(px, py, jump if is_j else click)

        words("PRO-TOOL PRIMITIVES BUILT IN", t, 108, 224, 32, MINT, 3)
        n = round(10_000_000 * ease(t, 0.3, 1.7))
        words(f"{n:,}", t - 0.2, 102, 430, 152, FG)
        words("impulse response files.", t - 0.35, 108, 542, 74, FG)
        words(f"{mounted} mounted.", t - 4.55, 104, 768, 128, MINT)
        if jump >= 0:
            box(
                x + 58,
                y + 250,
                638,
                68,
                8,
                MINT,
                0.88 * (1.0 - smooth(jump, 1.8, 2.9)),
                3,
            )
        transition(t - 7.5)
    elif t < 13.5:
        a = t - 7.5
        title("Multiplayer CRDT documents & editors — built into the core.", a, 124, 58)
        u = ease(a, 0, 0.85)
        plate("collab", 310, 178 + (1.0 - u) * 54, 1300, None, 24, True, u)
        title(
            "Independent offline-first replicas   ·   Incremental Tree-sitter   ·   Subpixel text",
            a - 0.45,
            1014,
            40,
            MINT,
            3,
        )
        transition(t - 13.5)
    else:
        a = t - 13.5
        if a < 3.4:
            p = smooth(a, 0.3, 1.85)
            k = round(36 * p)
            cx = 1320 - 300 * (1.0 - p)
            w = 1320 - 930 * p
            h = 777 - 20 * p
            name = (
                f"resize_{k}"
                if a < 1.85
                else "phone"
                if a < 2.25
                else clip("hand", a - 2.25, 39, 38)
            )
            xx = cx - w / 2
            yy = 540 - h / 2
            plate(name, xx, yy, w, None, 24 + 26 * p)
            words("Desktop popover", a, 108, 390, 78, FG)
            words("→ Touch bottom sheet.", a - 0.7, 108, 495, 78, MINT)
            words("Same control. Same Rust code.", a - 1.15, 108, 635, 48, GREY, 3)
        else:
            b = a - 3.4
            title("One Rust codebase. Every screen.", b, 152, 88)
            plate(
                "far",
                260 - 140 * (1.0 - ease(b, 0, 0.8)),
                222,
                950,
                alpha=ease(b, 0, 0.75),
            )
            plate(
                "sheet",
                1270 + 120 * (1.0 - ease(b, 0.1, 0.85)),
                205,
                326,
                None,
                34,
                alpha=ease(b, 0.1, 0.85),
            )
            title(
                "macOS   ·   Linux   ·   WebGPU / WebGL2   ·   iOS   ·   Android",
                b - 0.35,
                954,
                56,
                MINT,
            )
        transition(t - 20.0)


def agent_leverage(t):
    if t < 5.8:
        backdrop("221719")
        a = t - 0.95
        b = t - 2.25
        q = smooth(t, 2.7, 3.6)
        m = mix(1.0, 3.1, q)
        push(-3618.0 * q, -2622.0 * q, m)
        plate("ampere" if a < 0 else "select" if b < 0 else "lost", 260, 206, 1400)
        scale = 1400.0 / 1440.0
        px = 260 + mix(460, 1394, smooth(t, 1.3, 2.25)) * scale
        py = 206 + mix(647, 38, smooth(t, 1.3, 2.25)) * scale
        if b < 0.45:
            pointer(px, py, a if a < 0.55 else b)
        box(1532, 980, 122, 50, 10, CORAL, q * 0.14)
        box(1532, 980, 122, 50, 10, CORAL, q, 2.0)
        pop()

        box(0, 0, 1920, 196, 0, BG, q * 0.95)
        title(
            "Select Preset 14."
            if a < 0.55
            else "Click Solo."
            if b < 0.35
            else "Solo cleared Preset 14 → No preset",
            t if a < 0.55 else a - 0.55 if b < 0.35 else b - 0.35,
            132,
            72,
            FG if b < 0.35 else CORAL,
        )

        if t >= 3.35:
            p = ease(t, 3.35, 4.0)
            box(250, 774, 1420, 132, 66, "12241E", 0.96 * p)
            box(250, 774, 1420, 132, 66, MINT, 0.48 * p, 2.2)
            spark(326, 840, t, 0.58, p)
            typing(
                "Fix the bug I just showed you — within 1 paint.",
                t - 3.5,
                384,
                853,
                38,
                FG,
                1.45,
                p,
            )
        transition(t - 5.8)
    elif t < 13.2:
        a = t - 5.8
        backdrop("0C231D")
        title("40-person graphics rigor for a 3-person team.", a, 138, 70)

        box(100, 224, 830, 560, 26, "081310", 0.94)
        box(100, 224, 830, 560, 26, MINT, 0.24, 2)
        spark(162, 304, t, 0.52)
        typing("rouge ui history", a + 0.1, 218, 320, 44, MINT, 0.7)
        for i, s in enumerate(steps[:2]):
            k = a - 0.85 - 0.55 * i
            u = ease(k, 0, 0.45)
            if u:
                dot(164, 434 + 86 * i, 9, ICE, u)
                words("you", k, 212, 448 + 86 * i, 36, ICE, 2)
                words(s, k, 354, 448 + 86 * i, 38, FG, 2)
        words("selection:", a - 2.0, 156, 672, 33, GREY, 2)
        words("Preset 14 → No preset", a - 2.15, 368, 672, 34, CORAL, 2)

        e = ease(a - 2.4, 0, 0.65)
        if e:
            box(990, 224, 830, 560, 26, "081310", 0.94 * e)
            box(990, 224, 830, 560, 26, MINT, 0.24 * e, 2)
            spark(1052, 304, t, 0.52, e)
            typing("rouge ui export", a - 2.5, 1108, 320, 44, MINT, 0.7, e)
            for j, s in enumerate(steps):
                words(
                    s,
                    a - 3.2 - j * 0.28,
                    1052,
                    438 + 68 * j,
                    34,
                    ICE if j == 2 else FG,
                    2,
                    alpha=e,
                )
            words("FAIL", a - 4.4, 1052, 704, 42, CORAL, 2, alpha=e)
            words(
                'Expected "Preset 14", got "No preset"',
                a - 4.5,
                1180,
                704,
                32,
                FG,
                3,
                alpha=e,
            )

        title(
            "Agents replay deterministic turns and state diffs — never flaky screenshots.",
            a - 1.2,
            916,
            42,
            GREY,
            3,
        )
        transition(t - 13.2)
    else:
        a = t - 13.2
        backdrop("0C231D")
        title("Verify on the live app. Enforce GPU budgets in CI.", a, 132, 66)

        spark(152, 232, t, 0.52)
        typing(
            "rouge ui do 'click line-14; click solo'",
            a,
            208,
            248,
            40,
            MINT,
            0.85,
        )
        idx = 0 if a < 0.9 else 1 if a < 1.45 else 2
        name = ["ampere", "select", clip("press", a - 1.45, 31)][idx]
        plate(name, 120, 294, 860, None, 22)

        box(1036, 294, 764, 514, 26, "081310", 0.94)
        box(1036, 294, 764, 514, 26, MINT, 0.26, 2)
        words("selection.set(0);", a - 0.3, 1094, 386, 44, CORAL, 2)
        line(
            1086,
            372,
            1086 + 465 * ease(a, 0.55, 1.2),
            372,
            CORAL,
            1.0,
            5,
        )

        for idx_c, ln in enumerate(
            [
                "work.at_most(&[",
                '    ("layouts", 1),',
                '    ("paints", 1),',
                "])?;",
            ]
        ):
            syntax(ln, a - 1.1 - idx_c * 0.15, 1094, 480 + idx_c * 50, 36)

        u = ease(a, 2.2, 2.8)
        if u:
            box(1086, 700, 668, 74, 20, "133928", u)
            box(1086, 700, 668, 74, 20, MINT, u * 0.8, 2)
            check(1132, 737, u)
            words(
                "PASS · Preset 14 · 1-paint budget",
                a - 2.3,
                1174,
                749,
                31,
                MINT,
                2,
            )

        transition(t - 20.0)


def meta_and_finale(t):
    if t < 6.0:
        backdrop("0B241C")
        pull = smooth(t, 0.85, 2.55)
        z = mix(1.58, 1.0, pull)
        ox = mix(-305.0, 0.0, pull)
        oy = mix(115.0, 0.0, pull)
        push()
        d.C.clipRect(sk.Rect.MakeXYWH(0, 214, 1920, 866))
        push(ox, oy)
        zoom(z, 960, 610)
        plate("axes_workbench", 310, 236, 1300, None, 24)
        pop()
        pop()
        pop()

        title(
            "Remember the chart that introduced Rouge?",
            t,
            104,
            48,
            GREY,
            3,
        )
        title("We built that in Rouge, too.", t - 1.45, 182, 74, MINT)
        transition(t - 6.0)
    elif t < 14.0:
        a = t - 6.0
        backdrop("0D3125")
        stack(80 + a * 12, 960, 540, 1420, 0.16 * smooth(a, 0, 1.4))

        if a < 3.7:
            fade = 1.0 - smooth(a, 3.2, 3.65)
            title(
                "Every team has ambitious ideas they quietly took off the roadmap.",
                a,
                404,
                56,
                GREY,
                3,
                fade,
            )
            title("That ceiling is gone.", a - 1.25, 575, 124, MINT, 0, fade)
        else:
            b = a - 3.7
            title("You, your team, and your organization", b, 355, 76, FG)
            title("are capable of so much more than you think.", b - 0.3, 462, 76, FG)
            title(
                "Don’t just build faster.   Build something extraordinary.",
                b - 1.55,
                665,
                64,
                MINT,
            )
        transition(t - 14.0)
    else:
        cover(t - 14.0, True)


def cover(t, end=False):
    fill(BG)
    if not end:
        backdrop("0C3929")
        stack(14, 1356, 535, 1190)
        cb_mark(132, 242, 44, FG, MINT, ease(t, 0, 0.7))
        words("ContextBridge", t, 172, 258, 42, FG, 0, "left")
        words("Rouge", t - 0.1, 108, 502, 224, FG, 0, "left")
        words("Aim higher.", t - 0.3, 114, 662, 108, MINT, 0, "left")
        words(
            "Declarative UI.  GPU power.  Built in Rust.",
            t - 0.35,
            118,
            795,
            44,
            GREY,
            3,
            "left",
        )
    else:
        glow(960, 510, 1020, "215940", 0.42 * ease(t, 0, 0.95))
        cb_mark(804, 232, 46, FG, MINT, ease(t, 0, 0.8))
        words("ContextBridge", t - 0.08, 846, 248, 44, FG, 0, "left")
        words("Rouge", t, 960, 512, 256, FG, 0, "center")
        words("Aim higher.", t - 0.32, 960, 668, 110, MINT, 0, "center")
        title("github.com/contextbridge/rouge", t - 0.95, 896, 46, FG, 2)


scenes = [
    (0, beyond_react),
    (18, axes_and_mission),
    (46, signals_dx),
    (66, gpu_compositor),
    (92, scale_and_collab),
    (112, agent_leverage),
    (132, meta_and_finale),
]


def frame(t):
    fill(BG)
    for start, scene in reversed(scenes):
        if t >= start:
            scene(t - start)
            break
    return d.pixels


if __name__ == "__main__":
    begin(480)
    times = [
        2.4,
        8.2,
        13.0,
        15.6,
        24.2,
        32.5,
        38.4,
        43.0,
        49.5,
        54.8,
        59.0,
        64.2,
        69.5,
        78.5,
        87.5,
        94.0,
        97.8,
        102.0,
        107.2,
        110.2,
        114.8,
        116.8,
        121.5,
        128.8,
        133.2,
        136.2,
        140.2,
        144.2,
        148.2,
    ]
    for part in range(2):
        chunk = times[part * 15 : part * 15 + 15]
        rows = (len(chunk) + 2) // 3
        board = Image.new("RGB", (1440, rows * 270))
        for i, t in enumerate(chunk):
            board.paste(
                Image.fromarray(frame(t)[:, :, 2::-1]), (i % 3 * 480, i // 3 * 270)
            )
        board.save(f"build/story-{part}.jpg", quality=95)
