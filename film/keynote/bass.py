from pathlib import Path

import numpy as np

RATE = 48_000
ROOTS = (35, 31, 28, 33)


def take():
    out = np.zeros(RATE * 12)
    for bar, root in enumerate(ROOTS):
        notes = [
            (0, 0, 1.37, 1.0),
            (1.49, 12, 0.36, 0.71),
            (2.0, 0, 0.41, 0.75),
            (2.50, 0, 0.64, 0.95),
            (3.24, 7, 0.39, 0.72),
            (3.73, [3, 11, 10, 2][bar], 0.24, 0.55),
        ]
        for beat, shift, length, velocity in notes:
            start = round((bar * 3 + beat * 0.75) * RATE)
            t = np.arange(round(length * 0.75 * RATE)) / RATE
            freq = 440 * 2 ** ((root + shift - 69) / 12)
            phi = 2 * np.pi * freq * (t + 0.0008 * (1 - np.exp(-55 * t)))
            attack = np.minimum(t / 0.006, 1)
            release = np.minimum((t[-1] - t) / 0.043, 1)
            note = np.sin(phi) + 0.35 * np.sin(2 * phi + 0.1)
            note += 0.27 * np.sin(3.004 * phi) * np.exp(-3 * t)
            note += 0.17 * np.sin(4.01 * phi + 0.2) * np.exp(-11 * t)
            out[start : start + len(t)] = (
                0.21
                * velocity
                * attack
                * release
                * note
                * (0.49 + 0.51 * np.exp(-2 * t))
            )
    return out


if __name__ == "__main__":
    Path("build/keynote").mkdir(parents=True, exist_ok=True)
    take().astype("<f4").tofile("build/keynote/bass.f32")
