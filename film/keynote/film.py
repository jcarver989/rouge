from bisect import bisect_right
from concurrent.futures import ProcessPoolExecutor
from os import cpu_count
from subprocess import PIPE, Popen, run
from time import monotonic

from PIL import Image

import design as d

from .art import BLACK
from .brief import brief
from .chart import chapter, ease_axis, power_axis, silicon
from .choices import built_in, stack
from .cloud import devices, fleet
from .demos import agent, canvas, darkroom, daybreak, declarative
from .origin import web
from .overture import gallery
from .reveal import ambition, reveal, summit
from .timing import (
    AGENT,
    BRIEF,
    BUILT_IN,
    CANVAS_START,
    CHOICES,
    CODEBASE,
    CREDITS,
    DAYBREAK,
    DIMENSIONS,
    DROP,
    DURATION,
    EASE,
    FINALE,
    GALLERY,
    MISSION,
    NATIVE,
    OUTPUT,
    PHOTO_START,
    PLATFORMS,
    POWER,
    SOUNDTRACK,
    TITLE,
    UI,
    WEB_CUE,
    WORK,
)

SHOTS = {
    0: web,
    WEB_CUE: fleet,
    18: ease_axis,
    CHOICES: stack,
    PLATFORMS: devices,
    POWER: silicon,
    GALLERY: gallery,
    DIMENSIONS: power_axis,
    BRIEF: brief,
    MISSION: ambition,
    DROP: reveal,
    EASE: chapter,
    UI: declarative,
    BUILT_IN: built_in,
    AGENT: agent,
    CODEBASE: devices,
    NATIVE: chapter,
    CANVAS_START: canvas,
    PHOTO_START: darkroom,
    DAYBREAK: daybreak,
    FINALE: summit,
}
STARTS = list(SHOTS)
REELS = list(SHOTS.values())
FPS = 60


def frame(t):
    d.fill(BLACK)
    REELS[bisect_right(STARTS, t) - 1](t)
    return d.pixels


def render(i):
    d.begin(3840)
    start = round(FPS * STARTS[i])
    end = round(FPS * (STARTS + [DURATION])[i + 1])
    name = WORK / f"shot-{i:02}.mp4"
    args = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "bgra",
        "-video_size",
        "3840x2160",
        "-framerate",
        str(FPS),
        "-i",
        "-",
        "-vf",
        "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
        "-colorspace",
        "bt709",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-c:v",
        "libx264",
        "-crf",
        "14",
        "-threads",
        "3",
        "-preset",
        "veryfast",
        "-g",
        str(FPS * 2),
        str(name),
    ]
    begin = monotonic()
    with Popen(args, stdin=PIPE) as proc:
        for j in range(start, end):
            proc.stdin.write(frame(j / FPS))
        proc.stdin.close()
        if proc.wait():
            raise RuntimeError(f"Failed to encode {name}")
    print(f"{name}: {end - start} frames in {monotonic() - begin:.1f}s", flush=True)


def master():
    files = "".join(f"file 'shot-{i:02}.mp4'\n" for i in range(len(STARTS)))
    (WORK / "reels.txt").write_text(files)
    mux = WORK / "master.mp4"
    run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            str(WORK / "reels.txt"),
            "-i",
            str(SOUNDTRACK),
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-c",
            "copy",
            "-metadata",
            "title=" + TITLE,
            "-metadata",
            "comment=" + CREDITS,
            "-movflags",
            "+faststart",
            str(mux),
        ],
        check=True,
    )
    mux.replace(OUTPUT)
    d.begin(3840)
    d.fill(BLACK)
    summit(DURATION - 1, True)
    Image.fromarray(d.pixels[:, :, 2::-1]).save(WORK / "cover.jpg", quality=94)


if __name__ == "__main__":
    import sys

    from .lock import verify

    verify()

    jobs = [int(arg) for arg in sys.argv[1:]] or list(range(len(STARTS)))
    with ProcessPoolExecutor(
        max_workers=min(4, max(1, (cpu_count() or 1) // 3))
    ) as pool:
        list(pool.map(render, jobs))
    if SOUNDTRACK.exists() and all(
        (WORK / f"shot-{i:02}.mp4").exists() for i in range(len(STARTS))
    ):
        master()
