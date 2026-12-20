import sys
from functools import lru_cache
from pathlib import Path

import skia as sk
from PIL import Image

ROOT = Path("build")


class Reel:
    def __init__(self, name):
        self.name = name
        self.marks = {}
        self.notes = {}
        self.frames = []
        for row in (ROOT / name / "index.tsv").read_text().splitlines():
            kind, *rest = row.split("\t")
            if kind == "mark":
                self.marks[rest[0]] = int(rest[1]) / 60
            elif kind == "note":
                self.notes[rest[0]] = rest[1].replace("\\n", "\n")
            else:
                self.frames.append(
                    (int(rest[0]), float(rest[1]), float(rest[2]), rest[3] == "1")
                )
        self.duration = len(self.frames) / 60
        self.presses = [
            i / 60
            for i, (a, b) in enumerate(zip(self.frames, self.frames[1:]))
            if b[3] and not a[3]
        ]

    def at(self, t):
        return self.frames[max(0, min(len(self.frames) - 1, round(t * 60)))]

    def rect(self, name):
        return [float(v) for v in self.notes[name].split()]

    def still(self, t):
        return still(self.name, self.at(t)[0])


@lru_cache(24)
def still(name, index):
    for kind in ("jpg", "png"):
        path = ROOT / name / f"{index:05}.{kind}"
        if path.exists():
            return sk.Image.open(str(path))
    raise FileNotFoundError(f"{name}/{index:05}")


def pack(name):
    for path in sorted((ROOT / name).glob("*.png")):
        Image.open(path).convert("RGB").save(
            path.with_suffix(".jpg"), quality=95, subsampling=0
        )
        path.unlink()


if __name__ == "__main__":
    for name in sys.argv[1:]:
        pack(name)
