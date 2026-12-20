import subprocess as sp
import time
from pathlib import Path

from design import begin
from higher import frame
from timeline import DURATION

begin(1920)
args = [
    "ffmpeg",
    "-loglevel",
    "error",
    "-y",
    "-f",
    "rawvideo",
    "-pix_fmt",
    "bgra",
    "-video_size",
    "1920x1080",
    "-framerate",
    "60",
    "-i",
    "-",
    "-i",
    "build/mix.wav",
    "-i",
    "build/subtitles.vtt",
    "-map",
    "0:v",
    "-map",
    "1:a",
    "-map",
    "2:s",
    "-c:s",
    "mov_text",
    "-metadata:s:s:0",
    "language=eng",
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
    "15",
    "-preset",
    "veryfast",
    "-g",
    "120",
    "-c:a",
    "aac",
    "-b:a",
    "256k",
    "-ar",
    "48000",
    "-metadata",
    "title=Rouge — Aim Higher",
    "-movflags",
    "+faststart",
    "build/final.mp4",
]
start = time.time()
with sp.Popen(args, stdin=sp.PIPE) as proc:
    for i in range(DURATION * 60):
        if i % 300 == 0:
            print(i / 60, round(time.time() - start, 2), flush=True)
        proc.stdin.write(frame(i / 60))
    proc.stdin.close()
    if proc.wait():
        raise RuntimeError("encode failed")
Path("build/final.mp4").replace("Aim Higher.mp4")
