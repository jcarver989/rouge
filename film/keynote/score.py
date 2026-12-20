from functools import lru_cache
from math import tau
from pathlib import Path
from struct import unpack_from
from subprocess import run

import numpy as np
import soundfile as sf
from scipy.ndimage import maximum_filter1d, uniform_filter1d
from scipy.signal import resample_poly

from .instruments import R, filt, gate, hz, plate, put, ramp, seconds, unit
from .timing import (
    AGENT,
    BOTH,
    BRIEF,
    BUILT_IN,
    CHOICES,
    DROP,
    DURATION,
    FINALE,
    MISSION,
    POWER,
    SOUNDTRACK,
    SUNRISE,
    TRACK,
    UI,
    WORK,
)

LIBRARY = Path("/Library/Application Support")
GRAND = (
    LIBRARY
    / "Logic/EXS Factory Samples/01 Acoustic Pianos/Steinway Piano_consolidated.caf"
)
ZONES = (
    LIBRARY / "Logic/Sampler Instruments/01 Acoustic Pianos/Steinway Grand Piano 2.exs"
)
STRINGS = (
    LIBRARY / "GarageBand/Instrument Library/Sampler/Sampler Files/String Ensemble"
)
BEAT = 0.75
VOICES = {
    "D": (38, 50, 57, 64, 66, 69),
    "F": (42, 49, 57, 62, 66, 69),
    "G": (31, 50, 55, 59, 62, 69),
    "B": (35, 47, 54, 59, 62, 66),
    "E": (40, 47, 55, 59, 62, 67),
    "A": (33, 52, 57, 61, 64, 69),
    "S": (33, 52, 57, 62, 64, 69),
    "C": (37, 49, 57, 61, 64, 69),
}
FORM = [
    (0, "D  G  ", 0.38, 0.49),
    (18, "BGS", 0.43, 0.56),
    (CHOICES, "BFGEGS", 0.56, 0.84),
    (45, "DA", 0.68, 0.57),
    (POWER, "B FG", 0.75, 0.43),
    (63, "DBGA", 0.68, 0.84),
    (75, "BES", 0.61, 0.41),
    (BRIEF, "G DB", 0.42, 0.63),
    (MISSION, "D  G  ", 0.22, 0.38),
    (BOTH, "GBAS", 0.51, 0.97),
    (DROP, "DCBG", 1, 0.72),
    (138, "DEGSA", 0.54, 0.61),
    (153, "DAG", 0.64, 0.77),
    (162, "BFGA", 0.8, 0.53),
    (SUNRISE, "GADB", 0.85, 1),
    (FINALE, "D ", 0.67, 0.08),
]


@lru_cache(None)
def sample(note, section):
    if section == "bow":
        roots = [43, 45, 48, 51, 54, 57, 60, 63, 66]
        root = min(roots, key=lambda k: abs(k - note))
        path = next(STRINGS.glob(f"{root - 35:02d}n7a*.wav"))
        wave, sr = sf.read(path, always_2d=True)
        detune = 0
    else:
        data = ZONES.read_bytes()
        first = data.index(b"TBOSZone #1") - 16
        bank = 0 if section == "felt" else 30
        zones = [first + 212 * i for i in range(bank, bank + 30)]
        at = min(zones, key=lambda i: abs(data[i + 85] - note))
        root = data[at + 85]
        start, stop = unpack_from("<II", data, at + 96)
        wave, sr = sf.read(GRAND, start=start, stop=stop, always_2d=True)
        detune = 0.062
    ratio = R / sr * 2 ** ((root - note + detune) / 12)
    transposed = resample_poly(wave, round(500 * ratio), 500, axis=0)
    tone = filt(transposed, [34, 3650 if section == "felt" else 7300], "band")
    mid = tone.mean(axis=1, keepdims=True)
    side = tone - mid
    width = min(0.88, np.linalg.norm(mid) / max(np.linalg.norm(side), 1e-8))
    return unit(mid + width * side, 1.65 if section == "bow" else 0.42)


def orchestra(keys, strings, pulse, rng):
    def key(at, note, gain, sustain=2.2, bright=False):
        sound = sample(note, "open" if bright else "felt")
        n = min(len(sound), round(R * sustain))
        t = np.arange(n) / R
        env = gate(t, 0.003, n / R * 0.57, n / R)
        put(
            keys,
            at,
            sound[:n] * env[:, None],
            gain * rng.uniform(0.94, 1.05),
            np.clip((note - 60) / 68, -0.38, 0.4),
        )

    def bow(at, note, gain, length, pan):
        wave = sample(note, "bow")
        n = min(len(wave), round(length * R))
        t = np.arange(n) / R
        env = gate(t, 0.38 * length, 0.61 * length, n / R)
        put(strings, at, wave[:n] * env[:, None], gain, pan)

    def theme(at, notes, strength, bright=False):
        for beat, note, hold in notes:
            key(
                at + beat * BEAT,
                note,
                strength * (1 if beat % 2 == 0 else 0.82),
                hold * BEAT,
                bright,
            )

    question = [
        (0, 69, 3.7),
        (1.5, 76, 2.5),
        (3, 74, 4),
        (6.5, 66, 2.6),
        (8, 69, 4.7),
        (11, 71, 3.4),
    ]
    answer = [
        (0, 50, 3.4),
        (1.5, 57, 2.8),
        (3, 59, 3),
        (4, 62, 4),
        (6.5, 61, 2),
        (8, 57, 4),
    ]
    climb = [
        (0, 74, 3),
        (2, 76, 2.2),
        (3, 78, 5),
        (6, 81, 3.5),
        (8, 78, 3.5),
        (10, 76, 2.7),
        (11.5, 74, 4),
    ]
    for j, (start, sequence, lo, hi) in enumerate(FORM):
        assert start + 3 * len(sequence) == (
            FORM[j + 1][0] if j + 1 < len(FORM) else DURATION
        )
        for i, (symbol, energy) in enumerate(
            zip(sequence, np.linspace(lo, hi, len(sequence)))
        ):
            if symbol == " ":
                continue
            at = start + 3 * i
            bass, *chord = VOICES[symbol]
            length = 5.55 if sequence[i + 1 : i + 2] == " " else 3.93
            key(at + 0.02, bass, 0.068 * energy, 3.5)
            key(at + 0.061, chord[0], 0.048 * energy, 3)
            if at < 18 or MISSION <= at < BOTH or at == FINALE:
                for k, n in enumerate(chord[1:4]):
                    key(at + 0.116 + 0.058 * k, n, 0.043 * energy, 3.5)
            else:
                pattern = (
                    [1, 3, 4, 3, 2, 3, 1, 3] if i % 2 == 0 else [1, 2, 4, 2, 3, 1, 3, 2]
                )
                for k, index in enumerate(pattern):
                    if (k % 2 and energy < 0.6) or (at == 123 and k > 1):
                        continue
                    level = [1, 0.44, 0.67, 0.85, 0.63, 0.43, 0.84, 0.53][k]
                    key(
                        at + k * BEAT / 2 + rng.uniform(0.008, 0.029),
                        chord[index],
                        0.053 * energy * level,
                        1.68,
                        energy > 0.92,
                    )
            for k, n in enumerate(chord[:4]):
                if at < 9 and k > 0:
                    continue
                bow(
                    at + rng.uniform(0, 0.12),
                    n,
                    energy**1.34 * [0.049, 0.035, 0.028, 0.033][k],
                    length,
                    [-0.11, 0.36, -0.44, 0.19][k],
                )
            if energy >= 0.62 or at in (51, 126, 174, 186):
                t = seconds(3.48)
                f = hz(bass - 12 if bass >= 37 else bass)
                body = (
                    np.sin(tau * f * t)
                    + 0.42 * np.sin(tau * 2 * f * t + 0.13)
                    + 0.16 * np.sin(tau * 3 * f * t)
                )
                put(pulse, at, body * gate(t, 0.095, 1.83, 3.48), 0.097 * energy)
            if (
                30 <= at < 57
                or 63 <= at < 81
                or 117 <= at < 123
                or 126 <= at < 144
                or 153 <= at < 168
            ):
                for k in [0, 1.5, 3] if energy > 0.71 else [0, 2.5]:
                    t = seconds(0.82)
                    thump = np.sin(
                        tau * (55 * t + 1.4 * (1 - np.exp(-34 * t)))
                    ) * np.exp(-7 * t)
                    tap = filt(rng.normal(size=len(t)), [120, 950], "band") * np.exp(
                        -38 * t
                    )
                    put(
                        pulse,
                        at + k * BEAT,
                        (thump + tap * 0.47) * gate(t, 0.006, 0.36, 0.82),
                        0.26 * energy * (1 if not k else 0.51),
                    )
    theme(0.27, question, 0.077)
    theme(12, [(0, 74, 3), (1.5, 76, 2.5), (3, 73, 3), (6, 71, 3)], 0.063)
    theme(18, question[:3], 0.069)
    theme(27, question, 0.081)
    theme(39, [(0, 71, 3), (1.5, 74, 3), (3, 76, 3), (5, 73, 3)], 0.07)
    theme(POWER, answer, 0.092, True)
    theme(63, climb, 0.091)
    theme(75, answer, 0.067)
    theme(BRIEF, question, 0.078)
    theme(MISSION + 0.32, question[:3], 0.058)
    theme(
        105.9, [(0, 66, 3), (1.5, 69, 4), (3.5, 71, 3), (6, 74, 4), (8, 76, 3)], 0.058
    )
    theme(BOTH, question, 0.068)
    theme(BOTH + 4.5, answer[:5], 0.06)
    theme(DROP, climb, 0.102, True)
    theme(DROP, answer[:3], 0.072)
    theme(UI + 3, question, 0.062)
    theme(153, climb[:4], 0.082)
    theme(162, answer, 0.082)
    theme(
        SUNRISE,
        [
            (0, 71, 3.5),
            (1.5, 74, 3.0),
            (3, 78, 3.8),
            (5, 76, 2.5),
            (7, 81, 3),
            (8, 86, 4),
            (11, 81, 3),
            (12, 78, 4),
            (14, 76, 3),
        ],
        0.088,
        True,
    )
    for offset, n in [(0, 69), (0.06, 74), (0.148, 78), (0.25, 81)]:
        key(FINALE + offset, n, 0.058, 3.35)


def foley(bus, rng):
    def glass(at, n, vol, pan=0):
        t = seconds(1.3)
        phase = tau * hz(n) * t
        tone = sum(
            np.sin(phase * r) * np.exp(-k * t) * a
            for r, k, a in [(1, 4, 1), (2.006, 7, 0.35), (3.99, 10, 0.13)]
        )
        put(bus, at, tone * gate(t, 0.005, 0.94, 1.3), vol, pan)

    def breath(at, duration, band, amp):
        t = seconds(duration)
        air = unit(filt(rng.normal(size=(len(t), 2)), band, "band"))
        put(
            bus,
            at,
            air * gate(t, duration * 0.47, duration * 0.58, duration)[:, None],
            amp,
        )

    glass(3.2, 81, 0.059, -0.29)
    breath(11.7, 5.82, [420, 3100], 0.009)
    for i, n in enumerate((71, 74, 78, 81, 83, 78, 74, 76)):
        glass(CHOICES + 1.5 * (i + 1), n, 0.057, -0.41 + 0.12 * i)
        glass(BUILT_IN + 0.41 + 0.38 * i, n, 0.041, 0.42 - 0.11 * i)
    breath(50.55, 4.48, [58, 335], 0.035)
    breath(BRIEF + 3.8, 4.55, [140, 1460], 0.016)
    glass(117.59, 81, 0.075, 0.32)
    glass(119.96, 69, 0.082, -0.32)
    glass(122.12, 86, 0.11)
    for at in (DROP, SUNRISE):
        t = seconds(2.94)
        put(
            bus,
            at,
            np.sin(tau * (36.71 * t + 1.7 * (1 - np.exp(-22 * t))))
            * gate(t, 0.013, 0.62, 2.94)
            * np.exp(-1.45 * t),
            0.28,
        )
        breath(at, 2.21, [180, 4200], 0.017)
    for at in (UI + 3.86, AGENT + 2.29, 167.15, SUNRISE):
        t = seconds(0.06)
        put(
            bus,
            at,
            filt(rng.normal(size=len(t)), [400, 4500], "band")
            * gate(t, 0.001, 0.01, 0.06)
            * np.exp(-65 * t),
            0.12,
        )
    glass(AGENT + 3.04, 86, 0.055)
    breath(173.6, 12.7, [205, 2280], 0.013)


def mixdown():
    rng = np.random.default_rng(2512)
    keys, strings, pulse, air = [
        np.zeros((round(R * DURATION), 2), np.float32) for _ in range(4)
    ]
    orchestra(keys, strings, pulse, rng)
    foley(air, rng)
    plate(keys, "01 Large Spaces/01 Rooms/2.7s_Big Chamber", 0.40)
    plate(strings, "01 Large Spaces/03 Plate Reverbs/4.4s_Big Plate", 0.32)
    plate(air, "01 Large Spaces/03 Plate Reverbs/2.6s_Vocal Plate", 0.28)
    mix = filt(keys + strings + pulse + air, 29, "high")
    t = seconds(DURATION)
    mix *= (1 - 0.997 * gate(t - 123.73, 1.48, 2.23, 2.27))[:, None]
    mix *= (ramp(t, 0, 0.04) * ramp(t, DURATION - 0.05, DURATION - 4.61))[:, None]
    return mix


def master(mix):
    mix *= 0.129 / np.sqrt(np.mean(mix**2))
    peaks = maximum_filter1d(abs(mix).max(axis=1), size=round(R * 0.065))
    reduction = np.maximum(1, peaks / 0.83)
    mix /= uniform_filter1d(reduction, round(R * 0.021))[:, None]
    sf.write(WORK / "mix.wav", mix, R, "PCM_24")
    run(
        [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-i",
            WORK / "mix.wav",
            "-c:a",
            "aac",
            "-b:a",
            "288k",
            "-metadata",
            "title=" + TRACK,
            "-metadata",
            "artist=ContextBridge",
            "-movflags",
            "+faststart",
            SOUNDTRACK,
        ],
        check=True,
    )


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    master(mixdown())
