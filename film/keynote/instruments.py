from functools import lru_cache
from math import tau
from pathlib import Path
from subprocess import check_output

import numpy as np
import soundfile as sf
from scipy.signal import butter, oaconvolve, resample_poly, sosfilt

R = 48000
AUDIO = Path("/Library/Audio")


def seconds(duration):
    return np.arange(round(duration * R)) / R


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def filt(x, hz, kind="low", order=2):
    return sosfilt(butter(order, hz, kind, fs=R, output="sos"), x, axis=0)


def unit(x, duration=None):
    section = x if duration is None else x[: round(duration * R)]
    return x / np.sqrt(np.mean(section**2))


def ramp(t, start, end):
    u = np.clip((t - start) / (end - start), 0, 1)
    return u * u * (3 - 2 * u)


def gate(t, attack, hold, end):
    return ramp(t, 0, attack) * ramp(t, end, hold)


def put(track, start, sound, gain=1, pan=0):
    i = round(start * R)
    n = min(len(sound), len(track) - i)
    if sound.ndim == 1:
        sound = sound[:, None]
    track[i : i + n] += sound[:n] * (gain * np.sqrt([1 - pan, 1 + pan]))


def saw_table():
    spec = np.zeros(2049, dtype=complex)
    partial = np.arange(1, 25)
    spec[partial] = -2048j * np.cos(partial * tau / 138) ** 2 / partial**0.89
    return np.fft.irfft(spec)


SAW = saw_table()


def saw(phase):
    p = len(SAW) * phase
    i = np.floor(p).astype(int)
    a = SAW[i & (len(SAW) - 1)]
    b = SAW[(i + 1) & (len(SAW) - 1)]
    return a + (b - a) * (p - i)


def poly(rng, t, notes, spread):
    out = np.zeros((len(t), 2))
    for n, weight, pan in zip(
        notes, [0.81, 0.88, 1, 1, 0.84], [0, -0.21, 0.28, -0.31, 0.33], strict=True
    ):
        rate = hz(n)
        phase = t * rate + rng.random()
        drift = (
            np.sin(tau * (t * rng.uniform(0.18, 0.51) + rng.random())) * rate * 0.00036
        )
        core = saw(phase + drift)
        for ch, side in enumerate((-1, 1)):
            p = (
                phase * (1 + spread * side * rng.uniform(0.77, 1.17))
                - drift
                + rng.random()
            )
            osc = saw(p) - 0.45 * saw(p + 0.37 + 0.05 * np.sin(2.71 * t + n))
            if n >= 57:
                osc += 0.47 * saw(2 * p + 0.2 + drift)
            out[:, ch] += (core + osc * 0.79) * weight * (1 + pan * side)
    return np.tanh(out * 0.21)


def chords(rng, notes, duration, drive, accents):
    t = seconds(duration + 0.18)
    source = poly(rng, t, notes, 0.0027)
    body = unit(filt(source, 550 + 1300 * drive))
    edge = unit(filt(source, 1600 + 6400 * drive, order=3))
    level = np.zeros_like(t)
    bite = np.zeros_like(t)
    for i, weight in enumerate(accents):
        if not weight:
            continue
        start = i * 0.25 + (0.008 if i % 2 else 0)
        length = 0.19 + 0.048 * weight
        j = round(start * R)
        x = t[: round(0.41 * R)]
        pulse = gate(x, 0.038 - drive * 0.022, length * 0.59, length + 0.101) ** 1.4
        level[j : j + len(x)] += weight * pulse * (0.51 + 0.49 * np.exp(-x * 7))
        bite[j : j + len(x)] += weight * np.exp(-x * 7) * (0.48 + 0.68 * drive)
    signal = body + (edge - body) * bite[:, None]
    return filt(signal, 138, "high") * level[:, None]


def bed(rng, notes, duration, glow):
    t = seconds(duration + 0.58)
    raw = poly(rng, t, notes, 0.0047)
    slow = gate(t, min(duration * 0.44, 0.74), duration - 0.16, duration + 0.58)
    tone = filt(raw, [215, 840 + 4200 * glow], "band")
    return unit(tone) * slow[:, None]


def low(note, length, bite, slide=0):
    t = seconds(length + 0.052)
    f = hz(note)
    p = f * (t + 0.028 * (2 ** (slide / 12) - 1) * (1 - np.exp(-t / 0.028)))
    p += 0.025 * (1 - np.exp(-t * 95))
    main = np.sin(tau * p)
    reed = saw(2 * p + 0.021) + 0.7 * saw(2.008 * p + 0.09)
    grit = np.tanh(1.34 * saw(p) + 0.59 * reed + main * 0.36)
    growl = filt(grit, 207 + 350 * bite)
    growl += bite * np.exp(-t * 5.8) * (filt(grit, 1620) - growl)
    timbre = 0.55 * main + 0.76 * growl + 0.19 * np.sin(2 * tau * p + 0.18)
    shape = gate(t, 0.018, length - 0.022, length + 0.052) * (
        0.79 + 0.21 * np.exp(-t * 4)
    )
    return unit(timbre) * shape


def voice(note, length, shine, glide=0):
    t = seconds(length + 0.36)
    f = hz(note)
    pitch = (2 ** (glide / 12) - 1) * np.exp(-t * 43)
    pitch += 0.0031 * np.sin(4.81 * tau * t) * ramp(t, 0.16, 0.57)
    p = np.cumsum(1 + pitch) * f / R
    center = saw(p) - 0.38 * saw(p + 0.44) + 0.62 * np.sin(tau * p)
    octave = saw(p * 0.5) + 0.44 * np.sin(tau * 0.5 * p)
    pluck = np.sin(tau * (p + 0.127) + 1.1 * np.exp(-8 * t) * np.sin(tau * 2.003 * p))
    raw = np.column_stack([saw(p * 0.997 + 0.22), saw(p * 1.003 - 0.22)])
    raw += (center + 0.71 * octave + pluck * np.exp(-t * 3.2))[:, None]
    soft = filt(raw, 880 + 650 * shine)
    bright = filt(raw, 2240 + 2300 * shine)
    tone = (
        soft
        + (bright - soft)
        * ((0.6 + 0.21 * shine) * np.exp(-6 * t) + 0.21 * shine)[:, None]
    )
    for harmonic, strength in [(2, 0.6), (3, 0.42), (5, 0.32), (8, 0.16)]:
        bend = harmonic * np.array([0.9991, 1.0009]) * (1 + 0.00007 * harmonic**2)
        decay = np.exp(-(3.5 + harmonic * 1.7) * t)
        tine = np.sin(tau * p[:, None] * bend)
        tone += tine * (decay * strength)[:, None] * (1.8 if note < 62 else 1.15)
    level = gate(t, 0.016, length * 0.91, length + 0.36) ** 1.8
    level *= 0.55 + 0.45 * np.exp(-t * 3.2)
    return unit(tone, 0.29) * level[:, None]


@lru_cache(None)
def hit(name, when, length, speed, band):
    path = AUDIO / "Apple Loops/Apple" / (name + ".caf")
    data = check_output(
        [
            "ffmpeg",
            "-v",
            "error",
            "-i",
            path,
            "-ac",
            "2",
            "-ar",
            str(R),
            "-f",
            "f32le",
            "-",
        ]
    )
    src = np.frombuffer(data, dtype="<f4").reshape(-1, 2)
    i = round(when * R)
    t = seconds(length)
    signal = resample_poly(src[i : i + len(t)], 100, speed, axis=0)[: len(t)]
    signal = filt(signal, band, "band")
    return unit(signal, 0.085) * gate(t, 0.001, 0.66 * length, length)[:, None]


@lru_cache(None)
def kick():
    t = seconds(0.53)
    phase = 49 * t + 1.39 * (1 - np.exp(-34 * t)) + 0.47 * (1 - np.exp(-171 * t))
    body = np.sin(tau * phase) * gate(t, 0.001, 0.23, 0.52) * np.exp(-9.5 * t)
    head = hit("10 Vintage Breaks/Deep Snare Break", 0.047, 0.16, 95, (145, 5800))
    out = np.tanh(1.85 * body)
    out[: len(head)] += head.mean(axis=1) * 0.164 * np.exp(-16 * t[: len(head)])
    return filt(out, 6000)


def plate(track, impulse, send):
    path = AUDIO / "Impulse Responses/Apple" / (impulse + ".SDIR")
    ir, sr = sf.read(path)
    ir = resample_poly(ir, R, sr, axis=0)
    source = filt(track, [225, 6400], "band").mean(axis=1)
    for ch in (0, 1):
        echo = oaconvolve(source, ir[:, ch])[: len(track)]
        track[:, ch] += echo * send / np.sqrt(np.mean(echo**2) / np.mean(source**2))


def delay(track):
    source = filt(track, [300, 3100], "band")
    for count, gain in enumerate((0.24, 0.155, 0.081, 0.052), 1):
        put(track, count * 0.375, source[:, ::-1], gain, (-1) ** count * 0.72)
