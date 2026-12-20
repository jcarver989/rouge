import numpy as np
import soundfile as sf
from scipy.signal import fftconvolve

import synth
from synth import air, airlock, beat, clock, key, note, pad, put, rise, sr, sweep, tick
from timeline import DURATION, START

DM = (38, 53, 57, 60, 64)
BB = (34, 53, 57, 62, 65)
F = (41, 53, 57, 60, 67)
C = (36, 52, 55, 60, 62)
LOOP = [DM, BB, F, C]
AMP = START["amp"]
FINALE = START["higher"] + 6
RESOLVE = FINALE + 16


def chord(at):
    if at >= RESOLVE:
        return F
    if at >= FINALE + 8:
        return [DM, BB, C, C][int(at - FINALE - 8) // 2 % 4]
    return LOOP[int(at - AMP) // 2 % 4]


def groove(a, level, drums=True, arps=True, clap=False):
    root, *ch = chord(a)
    pad(a, ch, 0.043 * level, 3.3)
    for j in [0, 3, 6] if clap else [0]:
        key(a + j * 0.25, root, 0.98 if j == 0 else 0.59, 0.28 * level)
        key(a + j * 0.25, root + 12, 0.76, 0.095 * level)
    if drums:
        for b in range(4):
            if clap or b in (0, 3):
                beat(a + b * 0.5, 0.39 * level)
            if clap and b in (1, 3):
                t = clock(0.24)
                put(
                    a + b * 0.5,
                    0.16 * level * air(0.24, 670, 8300) * np.exp(-t * 23),
                    0.18,
                )
            t = clock(0.12)
            put(
                a + b * 0.5 + 0.25,
                0.069 * level * air(0.12, 6600, 14400) * np.exp(-t * 39),
                0.4 * (-1) ** b,
            )
    if arps:
        for j in range(8):
            if not clap and j % 2:
                continue
            idx = [0, 2, 1, 3, 2, 1, 3, 1][j] if a % 4 else [3, 2, 0, 2, 3, 1, 0, 1][j]
            octave = 12 if j in (0, 3, 6) else 0
            key(
                a + 0.25 * j,
                ch[idx] + octave,
                0.31 if clap else 0.68,
                0.121 * level,
                (-1) ** j * 0.36,
            )
            if clap and j in (2, 5, 6):
                note(a + 0.25 * j + 0.125, ch[idx] + 12, 0.043 * level, 0.32, -0.46)


def bells(at, notes, v=0.13, gap=0.5, d=1.2):
    for j, n in enumerate(notes):
        note(at + j * gap, n, v, d, (-1) ** j * 0.24)


def opening():
    for a in range(0, 14, 4):
        pad(a, [50, 57, 60, 64], 0.03, 6.5)
        key(a, 38, 2.2, 0.2)
    bells(4.5, [69, 72], 0.1, 0.6)
    bells(8.9, [62, 65], 0.1, 0.6)
    for a, ch in [(14, BB), (18, F), (22, C)]:
        pad(a, list(ch[1:]), 0.04, 6.0)
        key(a, ch[0], 2.0, 0.22)
        for j in range(8):
            key(
                a + 0.5 * j,
                ch[1 + [0, 2, 1, 3, 2, 1, 3, 2][j]] + 12,
                0.7,
                0.05,
                (-1) ** j * 0.3,
            )
    for at, n in [(16.6, 77), (19.0, 79), (21.9, 81)]:
        bells(at, [n - 12, n], 0.11, 0.14, 1.5)
    for a, root in [(26, 38), (29, 36), (32, 34), (35, 33)]:
        pad(a, [50, 53, 57, 60] if root != 33 else [49, 52, 57, 61], 0.034, 4.6)
        key(a, root, 2.4, 0.24)
    for j, n in enumerate([69, 67, 65, 64, 62, 60, 57]):
        note(33.3 + j * 0.46, n, 0.085 - j * 0.006, 0.9, -0.2)
    tick(28.9, 0.2)


def arrival():
    at = START["corner"]
    pad(at, [53, 58, 60, 65], 0.04, 6.2)
    key(at, 34, 3.0, 0.22)
    rise(at + 3.5, 1.5, 0.15)
    sweep(at + 4.0, 1.4, 0.05)
    hit = at + 5.0
    airlock(hit, 65)
    beat(hit, 0.5)
    pad(hit, [53, 57, 60, 65, 69], 0.06, 6.6)
    key(hit, 41, 3.4, 0.36)
    bells(hit + 0.1, [65, 69, 72, 77], 0.12, 0.18, 1.6)
    sweep(at + 6.0, 1.3, 0.05)
    airlock(at + 6.8, 62)
    for b in range(4):
        beat(at + 8 + b * 0.5, 0.2 + 0.05 * b)
    rise(at + 8.6, 1.4, 0.12)


def body():
    for a in range(START["photo"], START["canvas"], 2):
        groove(a, 0.72, True, True, a >= START["photo"] + 10)
    for a in range(START["canvas"], START["canvas"] + 18, 2):
        groove(a, 0.9, True, True, True)
    rise(START["canvas"] - 1.42, 1.42, 0.13)
    beat(START["canvas"], 0.4)
    bells(START["photo"], [72, 76, 79, 81], 0.12, 0.5)
    bells(START["canvas"], [72, 76, 79, 81], 0.12, 0.5)
    for a in range(AMP, START["team"], 2):
        root = chord(a)[0]
        key(a, root, 1.3, 0.2)
        if a >= AMP + 4:
            for b in range(4):
                beat(a + b * 0.5, 0.3 if b % 2 == 0 else 0.2)
    for a in range(START["team"], START["higher"], 2):
        groove(a, 0.62, True, True, a >= START["team"] + 12 and a < START["higher"] - 2)
    bells(START["team"] + 12.6, [69, 72, 76], 0.1, 0.25)
    bells(START["team"] + 16.0, [72, 76, 79, 84], 0.12, 0.2)


def ending():
    at = START["higher"]
    for a in range(at, FINALE, 2):
        pad(a, list(chord(a)[1:]), 0.036, 3.6)
        key(a, chord(a)[0], 1.8, 0.2)
    for a in range(FINALE, FINALE + 8, 2):
        groove(a, 0.6 + 0.05 * (a - FINALE), a >= FINALE + 4, True, False)
    rise(FINALE + 6.5, 1.5, 0.16)
    for a in range(FINALE + 8, RESOLVE, 2):
        groove(a, 1.0, True, True, True)
    for j, n in enumerate([74, 77, 79, 81, 84, 86, 88]):
        note(FINALE + 8 + j * 1.0, n, 0.1, 1.4, 0.2)
    rise(RESOLVE - 1.5, 1.5, 0.2)
    airlock(RESOLVE, 65)
    beat(RESOLVE, 0.6)
    pad(RESOLVE, [53, 57, 60, 65, 69, 72], 0.075, 7.5)
    key(RESOLVE, 41, 3.6, 0.42)
    key(RESOLVE, 29, 3.6, 0.2)
    bells(RESOLVE + 0.1, [77, 81, 84, 89], 0.13, 0.22, 2.2)
    bells(RESOLVE + 2.2, [89, 84, 81, 77], 0.07, 0.3, 2.0)


def presses():
    import act_canvas
    import act_photo
    import act_team

    for name, reel, at in [
        ("photo", act_photo.REEL, act_photo.clock),
        ("canvas", act_canvas.REEL, act_canvas.clock),
    ]:
        seen = False
        for f in range(22 * 60):
            down = reel.at(at(f / 60))[3]
            if down != seen:
                tick(START[name] + f / 60, 0.16 if down else 0.08, 0.2)
            seen = down
    for mark, speed in [("select", 1.6), ("focus", 1.6)]:
        tick(
            START["team"]
            + (act_team.BUG.marks[mark] - act_team.BUG.marks["select"] + 0.75) / speed,
            0.18,
            0.2,
        )
    for j in range(len(act_team.PROMPT)):
        tick(
            START["team"] + 5.0 + 1.5 * j / len(act_team.PROMPT),
            0.07 + 0.04 * (j % 3),
            0.1,
        )
    tick(START["team"] + 7.0, 0.3)


def guitar(path, at, gain, until=None):
    data, rate = sf.read(path, dtype="float32", always_2d=True)
    assert rate == sr
    mono = data.mean(axis=1) * gain
    if until is not None:
        cut = round((until - at) * sr)
        ramp = round(0.35 * sr)
        mono = mono[: cut + ramp]
        mono[cut:] *= np.linspace(1, 0, len(mono) - cut) ** 2
    i = round(at * sr)
    n = min(len(mono), len(synth.track) - i)
    lag = round(0.011 * sr)
    synth.track[i : i + n, 0] += mono[:n] * 0.92
    synth.track[i + lag : i + n, 1] += mono[: n - lag] * 0.92


def silence(a, b, tail=0.25, back=0.1):
    i, j = round(a * sr), round(b * sr)
    k = round(tail * sr)
    synth.track[i - k : i] *= np.linspace(1, 0, k)[:, None] ** 2
    synth.track[i:j] = 0
    k = round(back * sr)
    synth.track[j : j + k] *= np.linspace(0, 1, k)[:, None]


if __name__ == "__main__":
    opening()
    arrival()
    body()
    ending()
    presses()
    for p in range(2):
        t = clock(2.7)
        ir = synth.rng.normal(size=len(t)) * np.exp(-t * 2.7) * (1 - np.exp(-t * 32))
        ir /= np.linalg.norm(ir)
        synth.track[:, p] += (
            0.25 * fftconvolve(synth.track[:, p], ir.astype("f"))[: len(synth.track)]
        )
    silence(START["corner"] - 1.3, START["corner"] - 0.1, 0.6)
    silence(START["canvas"] + 19.6, AMP - 0.02, 1.2, 0.01)
    music = synth.track.copy()
    synth.track[:] = 0
    guitar("build/amp/amp.wav", AMP - 0.5, 0.7, START["team"] - 0.1)
    guitar("build/amp/finale.wav", FINALE, 0.5)
    wet = synth.track.copy()
    for p in range(2):
        t = clock(1.4)
        ir = synth.rng.normal(size=len(t)) * np.exp(-t * 4.5) * (1 - np.exp(-t * 60))
        ir /= np.linalg.norm(ir)
        wet[:, p] += 0.16 * fftconvolve(synth.track[:, p], ir.astype("f"))[: len(wet)]
    sf.write("build/music.wav", music[: sr * DURATION], sr, subtype="PCM_24")
    sf.write("build/guitar.wav", wet[: sr * DURATION], sr, subtype="PCM_24")
    print("music peak", float(abs(music).max()), "guitar peak", float(abs(wet).max()))
