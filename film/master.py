import subprocess as sp
import time
from pathlib import Path

from design import begin
from higher import frame
from timeline import DURATION

begin(1920)
vo_path = Path("voiceover.wav")
audio_inputs = (
    ["-i", "build/score_vo_bed.wav", "-i", str(vo_path)]
    if vo_path.exists()
    else ["-i", "build/pulse.wav"]
)
audio_filter = (
    ["-filter_complex", "[1:a][2:a]amix=inputs=2:duration=first:normalize=0[aout]", "-map", "0:v", "-map", "[aout]"]
    if vo_path.exists()
    else []
)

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
    *audio_inputs,
    *audio_filter,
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
    "title=Rouge — Aim Higher (ContextBridge)",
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
