import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, sosfilt

from timeline import DURATION

sr = 44100
rng = np.random.default_rng(83)
track = np.zeros((sr * (DURATION + 14), 2), dtype="f")


def clock(d):
    return np.arange(round(sr * d)) / sr


def put(at, w, p=0.0):
    if at < 0:
        return
    i = round(sr * at)
    if i >= len(track):
        return
    end = min(len(track), i + len(w))
    seg = w[: end - i]
    track[i:end] += seg[:, None] * np.sqrt([1.0 - p, 1.0 + p])


def sine(x):
    return np.sin(2.0 * np.pi * x)


def hz(n):
    return 440.0 * 2.0 ** ((n - 69.0) / 12.0)


def note(at, n, v, d=1.0, p=0.0):
    t = clock(d * 3.0)
    x = hz(n) * t
    y = sum(
        a * sine(x * h * (1.0 + 0.00012 * h * h)) * np.exp(-t * h**0.67 / d)
        for h, a in enumerate([0, 1, 0.36, 0.19, 0.07, 0.055, 0.018])
        if h
    )
    put(
        at,
        v
        * (y + 0.18 * sine(x * 1.003) * np.exp(-t / d))
        * (1.0 - np.exp(-t * 225.0))
        * np.minimum(1.0, (d * 3.0 - t) * 6.0),
        p,
    )


def air(d, lo, hi):
    return sosfilt(
        butter(2, [lo, hi], fs=sr, btype="band", output="sos"),
        rng.normal(size=round(sr * d)),
    )


def sweep(at, d, v):
    t = clock(d)
    for p in [-0.8, 0.8]:
        put(at, air(d, 330, 4400) * v * np.sin(np.pi * t / d) ** 4, p)


def beat(at, v):
    t = clock(0.55)
    put(at, v * sine(49.0 * t - 1.36 * np.exp(-t * 60.0)) * np.exp(-t * 11.0))


def key(at, n, d, v, p=0.0):
    t = clock(3.0 * d)
    x = hz(n) * t
    y = (
        sine(x + 0.1 * sine(x * 3.003) * np.exp(-t * 6.0))
        + 0.32 * sine(x * 1.997 + 0.2)
        + 0.13 * sine(3.0 * x + 0.4)
        + 0.07 * sine(5.004 * x)
    )
    env = (
        (1.0 - np.exp(-t * 390.0))
        * np.exp(-t * 2.0 / d)
        * np.minimum(1.0, 10.0 * (3.0 * d - t))
    )
    put(at, v * y * env, p)


def tick(at, v=0.2, p=0.0):
    t = clock(0.09)
    put(
        at,
        v
        * (air(0.09, 1100, 9500) + 0.6 * sine(910.0 * t + 19.0 * t**0.65))
        * np.exp(-t * 86.0),
        p,
    )
    put(at + 0.034, v * 0.38 * air(0.09, 400, 4600) * np.exp(-t * 112.0), p)


def pad(at, notes, gain, span):
    t = clock(span)
    env = np.minimum(1.0, t / 0.84) * np.minimum(1.0, (span - t) / 1.4) ** 2
    for j, n in enumerate(notes):
        x = hz(n) * t
        for side in (-1, 1):
            phase = x * (1.0 + side * (0.001 + (0.001 * j) % 0.0025)) + 0.06 * sine(
                0.32 * t + j
            )
            wave = sum(
                sine(phase * h + 0.06 * h * j) / h**1.84 for h in range(1, 6)
            )
            put(at, wave * env * gain, side * 0.73)


def rise(at, d, v):
    t = clock(d)
    env = (t / d) ** 3 * np.minimum(1.0, (d - t) * 100.0)
    put(
        at,
        env * (sine(43.0 * t + 19.0 * t * t / d) + air(d, 640, 5600) * 0.7) * v,
    )


def airlock(at, n):
    beat(at, 0.56)
    tick(at, 0.30)
    for i, k in enumerate([n, n + 7, n + 14]):
        note(at + i * 0.082, k, 0.12, 0.72, -0.48 + i * 0.42)


def guitar_string(midi, dur, vibrato=0.0016, pluck_pos=0.22):
    t = clock(dur)
    f0 = hz(midi)
    vib = 1.0 + vibrato * np.minimum(1.0, t / 0.45) * sine(5.2 * t)
    phase_base = np.cumsum(f0 * vib) / sr
    sig = np.zeros_like(t)
    for h in range(1, 13):
        if f0 * h > 5200.0:
            break
        stiff = np.sqrt(1.0 + 0.00009 * h * h)
        comb = abs(np.sin(np.pi * h * pluck_pos))
        decay = np.exp(-t * (0.48 + 0.24 * h**1.22))
        sig += (comb / h**0.92) * sine(phase_base * h * stiff) * decay
    pick = air(dur, 700, 3600) * np.exp(-t * 95.0) * 0.22
    attack = 1.0 - np.exp(-t * 320.0)
    tail = np.minimum(1.0, (dur - t) * 3.5)
    return (sig + pick) * attack * np.maximum(0.0, tail)


def tube_amp_cab(raw, drive_curve):
    pre = sosfilt(butter(2, [95, 3900], fs=sr, btype="band", output="sos"), raw)
    gain = 1.1 + 4.4 * drive_curve
    asym = np.tanh(pre * gain + 0.24 * drive_curve * pre * pre) - 0.07 * drive_curve
    stage2 = np.tanh(asym * (1.0 + 1.3 * drive_curve))
    cab_lp = sosfilt(butter(4, 4100, fs=sr, btype="low", output="sos"), stage2)
    cab_hp = sosfilt(butter(2, 90, fs=sr, btype="high", output="sos"), cab_lp)
    body = sosfilt(butter(2, [130, 260], fs=sr, btype="band", output="sos"), cab_hp)
    presence = sosfilt(
        butter(2, [1900, 3300], fs=sr, btype="band", output="sos"), cab_hp
    )
    return (cab_hp + 0.28 * body + 0.34 * presence) / (1.0 + 0.45 * drive_curve)


def play_amp_demo(at):
    dur = 7.2
    t = clock(dur)
    strum = np.zeros_like(t)
    for idx, m in enumerate([50, 57, 62, 65, 69, 76]):
        delay = round(idx * 0.036 * sr)
        s = guitar_string(m, dur - idx * 0.036, vibrato=0.0014, pluck_pos=0.21)
        strum[delay : delay + len(s)] += s * 0.34
    drive_env = 0.20 + 0.68 * (1.0 / (1.0 + np.exp(-(t - 1.35) * 3.4)))
    fade = np.minimum(1.0, (dur - t) / 1.3) ** 2
    amped = tube_amp_cab(strum, drive_env) * fade * 0.24
    for side in (-1, 1):
        d_samp = round((0.009 if side > 0 else 0.0) * sr)
        w = np.zeros_like(amped)
        w[d_samp:] = amped[: len(amped) - d_samp]
        put(at, w, side * 0.52)


def play_anthem_guitar(at):
    melody = [
        (0.0, 69, 2.2, 0.72),
        (1.6, 72, 2.0, 0.76),
        (3.1, 77, 2.6, 0.84),
        (5.1, 76, 2.2, 0.78),
        (6.8, 79, 2.4, 0.85),
        (8.4, 81, 4.4, 0.88),
    ]
    for offset, midi, dur, drv in melody:
        raw = guitar_string(midi, dur, vibrato=0.0024, pluck_pos=0.25)
        oct_low = guitar_string(midi - 12, dur, vibrato=0.0014, pluck_pos=0.20) * 0.42
        t = clock(dur)
        env = np.minimum(1.0, t / 0.04) * np.minimum(1.0, (dur - t) / 0.9) ** 1.5
        amped = tube_amp_cab((raw + oct_low) * 0.6, drv) * env * 0.175
        for side in (-1, 1):
            shift = round((0.012 if side > 0 else 0.0) * sr)
            w = np.zeros_like(amped)
            w[shift:] = amped[: len(amped) - shift]
            put(at + offset, w, side * 0.58)


chords = [
    (38, 53, 57, 60, 64),
    (34, 53, 57, 60, 65),
    (41, 53, 57, 60, 67),
    (36, 52, 55, 60, 62),
    (38, 53, 57, 60, 64),
    (34, 53, 57, 62, 65),
    (33, 52, 57, 60, 67),
    (36, 55, 60, 62, 64),
]

silent_bars = {12, 14, 16, 36, 62, 64, 114, 116, 146, 148}

for a in range(0, 146, 2):
    if a in silent_bars:
        continue
    root, *ch = chords[(a // 2) % 8]
    if a < 12:
        root, ch = 38, [53, 57, 60, 64]
    if a in [38, 40, 66, 132, 138, 142]:
        root, ch = 41, [53, 57, 60, 67]
    strong = (
        38 <= a < 46
        or 66 <= a < 112
        or 126 <= a < 132
        or 138 <= a < 146
    )
    quiet = a < 4 or 18 <= a < 28 or 112 <= a < 120
    g = 0.45 if quiet else (0.70 if not strong else 1.0)
    pad(a, ch, 0.042 * g, 3.3)
    for j in [0, 3, 6] if strong else [0]:
        key(a + j * 0.25, root, 0.98 if j == 0 else 0.59, 0.27 * g)
        key(a + j * 0.25, root + 12, 0.76, 0.092 * g)
    if not quiet:
        for b in range(4):
            if strong or b in (0, 3):
                beat(a + b * 0.5, 0.38 * g)
            if strong and b in (1, 3):
                t = clock(0.24)
                put(
                    a + b * 0.5,
                    0.15 * air(0.24, 670, 8300) * np.exp(-t * 23.0),
                    0.18,
                )
                key(a + b * 0.5, 54, 0.11, 0.11)
            t = clock(0.12)
            put(
                a + b * 0.5 + 0.25,
                0.066 * g * air(0.12, 6600, 14400) * np.exp(-t * 39.0),
                0.4 * (-1) ** b,
            )
    for j in range(8):
        if quiet and j not in [0, 6]:
            continue
        if not strong and j % 2:
            continue
        idx = [0, 2, 1, 3, 2, 1, 3, 1][j] if a % 4 else [3, 2, 0, 2, 3, 1, 0, 1][j]
        octave = 12 if j in (0, 3, 6) else 0
        key(
            a + 0.25 * j,
            ch[idx] + octave,
            0.31 if strong else 0.68,
            0.118 * g,
            (-1) ** j * 0.36,
        )
        if strong and j in (2, 5, 6):
            note(a + 0.25 * j + 0.125, ch[idx] + 12, 0.042, 0.32, -0.46)

for a in [0, 18, 27, 40, 46, 66, 76, 92, 100, 118, 132, 138, 146]:
    chord = (
        [72, 76, 79, 81]
        if a in (18, 40, 66, 92, 132, 138, 146)
        else [69, 72, 76, 74]
    )
    for j, n in enumerate(chord):
        note(
            a + [0, 0.75, 1.25, 2.0][j],
            n,
            0.125 if j < 3 else 0.138,
            1.1 if j < 3 else 1.55,
            (-1) ** j * 0.24,
        )

key(14.2, 38, 1.8, 0.38)
key(14.3, 37, 0.6, 0.20)
beat(14.2, 0.42)

play_amp_demo(53.0)
play_anthem_guitar(138.0)

for a in [
    5.5,
    11.5,
    18.0,
    27.0,
    37.2,
    40.4,
    46.0,
    53.2,
    66.0,
    75.0,
    84.0,
    92.0,
    100.0,
    106.0,
    112.0,
    118.0,
    126.0,
    132.0,
    138.0,
    146.0,
]:
    sweep(max(0.0, a - 0.94), 1.4, 0.046)
    beat(a, 0.33)

for a in [18, 37.2, 40.4, 66, 92, 118, 132, 138, 146]:
    rise(a - 1.42, 1.42, 0.14)

for a in [
    20.2,
    23.0,
    53.2,
    76.0,
    94.8,
    97.5,
    108.8,
    113.2,
    114.9,
    120.5,
    127.8,
]:
    tick(a, 0.46)

for start, duration, count in [
    (47.2, 1.1, 15),
    (115.6, 1.4, 18),
    (118.6, 0.8, 11),
    (122.4, 0.75, 11),
    (126.6, 0.9, 13),
]:
    for j in range(count):
        tick(
            start + duration * j / count + rng.uniform(0, 0.024),
            rng.uniform(0.062, 0.168),
            rng.uniform(-0.36, 0.36),
        )

for a, n in [
    (37.2, 62),
    (40.5, 65),
    (97.6, 62),
    (108.9, 65),
    (129.0, 65),
    (133.5, 60),
    (146.0, 65),
]:
    airlock(a, n)

pad(145.8, [41, 53, 57, 60, 67], 0.056, 5.2)
key(146.0, 41, 3.5, 0.40)

for p in range(2):
    t = clock(2.7)
    ir = rng.normal(size=len(t)) * np.exp(-t * 2.7) * (1.0 - np.exp(-t * 32.0))
    ir /= np.linalg.norm(ir)
    track[:, p] += 0.25 * fftconvolve(track[:, p], ir.astype("f"))[: len(track)]

track = track[: sr * DURATION]

for a, b in [(11.55, 14.05), (36.35, 37.05), (62.3, 65.75)]:
    i, j = round(a * sr), round(b * sr)
    track[i - sr // 4 : i] *= np.linspace(1.0, 0.0, sr // 4)[:, None] ** 2
    track[i:j] = 0.0
    track[j : j + sr // 10] *= np.linspace(0.0, 1.0, sr // 10)[:, None]

track[-2 * sr :] *= np.linspace(1.0, 0.0, sr * 2)[:, None] ** 2
mastered = 0.88 * np.tanh(track * 1.12)
sf.write("build/pulse.wav", mastered, sr, subtype="PCM_24")
sf.write("build/score_vo_bed.wav", mastered * 0.36, sr, subtype="PCM_24")
