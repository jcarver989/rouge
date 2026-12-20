import numpy as np
from scipy.signal import butter, sosfilt

from timeline import DURATION

sr = 48000
rng = np.random.default_rng(83)
track = np.zeros((sr * (DURATION + 12), 2), dtype="f")


def clock(d):
    return np.arange(round(sr * d)) / sr


def put(at, w, p=0):
    i = round(sr * at)
    track[i : i + len(w)] += w[:, None] * np.sqrt([1 - p, 1 + p])


def sine(x):
    return np.sin(2 * np.pi * x)


def hz(n):
    return 440 * 2 ** ((n - 69) / 12)


def note(at, n, v, d=1, p=0):
    t = clock(d * 3)
    x = hz(n) * t
    y = sum(
        a * sine(x * h * (1 + 0.00012 * h * h)) * np.exp(-t * h**0.67 / d)
        for h, a in enumerate([0, 1, 0.36, 0.19, 0.07, 0.055, 0.018])
        if h
    )
    put(
        at,
        v
        * (y + 0.18 * sine(x * 1.003) * np.exp(-t / d))
        * (1 - np.exp(-t * 225))
        * np.minimum(1, (d * 3 - t) * 6),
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
    put(at, v * sine(49 * t - 1.36 * np.exp(-t * 60)) * np.exp(-t * 11))


def key(at, n, d, v, p=0):
    t = clock(3 * d)
    x = hz(n) * t
    y = (
        sine(x + 0.1 * sine(x * 3.003) * np.exp(-t * 6))
        + 0.32 * sine(x * 1.997 + 0.2)
        + 0.13 * sine(3 * x + 0.4)
        + 0.07 * sine(5.004 * x)
    )
    env = (1 - np.exp(-t * 390)) * np.exp(-t * 2 / d) * np.minimum(1, 10 * (3 * d - t))
    put(at, v * y * env, p)


def tick(at, v=0.2, p=0):
    t = clock(0.09)
    put(
        at,
        v
        * (air(0.09, 1100, 9500) + 0.6 * sine(910 * t + 19 * t**0.65))
        * np.exp(-t * 86),
        p,
    )
    put(at + 0.034, v * 0.38 * air(0.09, 400, 4600) * np.exp(-t * 112), p)


def pad(at, notes, gain, span):
    t = clock(span)
    env = np.minimum(1, t / 0.84) * np.minimum(1, (span - t) / 1.4) ** 2
    for j, n in enumerate(notes):
        x = hz(n) * t
        for side in (-1, 1):
            phase = x * (1 + side * (0.001 + (0.001 * j) % 0.0025)) + 0.06 * sine(
                0.32 * t + j
            )
            wave = sum(sine(phase * h + 0.06 * h * j) / h**1.84 for h in range(1, 6))
            put(at, wave * env * gain, side * 0.73)


def rise(at, d, v):
    t = clock(d)
    env = (t / d) ** 3 * np.minimum(1, (d - t) * 100)
    put(at, env * (sine(43 * t + 19 * t * t / d) + air(d, 640, 5600) * 0.7) * v)


def airlock(at, n):
    beat(at, 0.58)
    tick(at, 0.32)
    for i, k in enumerate([n, n + 7, n + 14]):
        note(at + i * 0.082, k, 0.12, 0.72, -0.48 + i * 0.42)
