import hashlib
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

SPEED = 0.93
SPOKEN = {"ContextBridge": "Context Bridge"}


def clip(s):
    key = f"{SPEED}|{s}".encode()
    return Path("build/say-" + hashlib.sha1(key).hexdigest()[:12] + ".wav")


def speak(lines):
    missing = [s for s in lines if not clip(s).exists()]
    if missing:
        from kokoro_onnx import Kokoro

        k = Kokoro("build/kokoro-v1.0.onnx", "build/voices-v1.0.bin")
        v = k.get_voice_style("af_heart") * 0.68 + k.get_voice_style("af_bella") * 0.32
        for s in missing:
            said = s
            for a, b in SPOKEN.items():
                said = said.replace(a, b)
            a, sr = k.create(said, voice=v, speed=SPEED)
            i = np.flatnonzero(abs(a) > 0.004)
            a = a[max(i[0] - 1200, 0) : i[-1] + 2400]
            sf.write(clip(s), a, sr)
    return {s: sf.info(clip(s)).duration for s in lines}


if __name__ == "__main__":
    from narration import LINES

    total = 0
    for s, d in speak([s for _, s in LINES]).items():
        total += d
        print(f"{d:5.2f}  {s}")
    print(f"{total:5.1f} spoken", file=sys.stderr)
