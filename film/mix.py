from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, resample_poly, sosfilt

from narration import schedule
from timeline import DURATION
from voice import clip

sr = 48000
rng = np.random.default_rng(11)


def stamp(t):
    return f"{int(t // 3600):02}:{int(t // 60 % 60):02}:{t % 60:06.3f}"


def envelope(x, attack=0.02, release=0.4):
    level = np.abs(x).max(axis=1)
    hop = 480
    frames = level[: len(level) // hop * hop].reshape(-1, hop).max(axis=1)
    out = np.zeros_like(frames)
    a = np.exp(-hop / (sr * attack))
    r = np.exp(-hop / (sr * release))
    y = 0.0
    for i, v in enumerate(frames):
        k = a if v > y else r
        y = k * y + (1 - k) * v
        out[i] = y
    return np.interp(np.arange(len(level)), np.arange(len(frames)) * hop, out)


if __name__ == "__main__":
    rows = schedule()
    voice = np.zeros((sr * DURATION, 2), dtype="f")
    cues = ["WEBVTT", ""]
    for at, length, _, line in rows:
        a, rate = sf.read(clip(line), dtype="float32")
        a = resample_poly(a, sr, rate).astype("f")
        a = sosfilt(butter(2, 85, fs=sr, btype="high", output="sos"), a)
        a += 0.22 * sosfilt(
            butter(2, [2600, 6500], fs=sr, btype="band", output="sos"), a
        )
        a *= 0.1 / np.sqrt(np.mean(a**2))
        i = round(at * sr)
        voice[i : i + len(a)] += a[: len(voice) - i, None]
        parts = [line]
        if len(line) > 62:
            words = line.split()
            half = len(line) / 2
            count = 0
            for j, word in enumerate(words):
                count += len(word) + 1
                if count >= half:
                    parts = [" ".join(words[: j + 1]), " ".join(words[j + 1 :])]
                    break
        cues += [f"{stamp(at)} --> {stamp(at + length)}", *parts, ""]
    t = np.arange(round(sr * 0.5)) / sr
    ir = rng.normal(size=len(t)) * np.exp(-t * 14) * (1 - np.exp(-t * 200))
    ir /= np.linalg.norm(ir)
    for p in range(2):
        voice[:, p] += 0.07 * fftconvolve(voice[:, p], ir.astype("f"))[: len(voice)]
    duck = np.clip(envelope(voice) / 0.06, 0, 1)[:, None]
    music, _ = sf.read("build/music.wav", dtype="float32")
    guitar, _ = sf.read("build/guitar.wav", dtype="float32")
    bed = 0.5 * np.tanh(music * 1.11) * (1 - 0.52 * duck) + guitar * 0.95 * (
        1 - 0.72 * duck
    )
    out = voice * 1.5 + bed
    out[-round(sr * 1.2) :] *= np.linspace(1, 0, round(sr * 1.2))[:, None] ** 2
    out = np.tanh(out * 1.25) / 1.25
    sf.write("build/mix.wav", out, sr, subtype="PCM_24")
    sf.write("build/voice.wav", voice, sr, subtype="PCM_24")
    Path("build/subtitles.vtt").write_text("\n".join(cues))
    print("peak", float(abs(out).max()))
