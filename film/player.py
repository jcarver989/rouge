from base64 import b64encode
from pathlib import Path
from subprocess import run

from PIL import Image

import design as d
from act_higher import cover
from timeline import CHAPTERS, DURATION


def embed(path):
    return b64encode(Path(path).read_bytes()).decode()


d.begin(1920)
cover(0)
Image.fromarray(d.pixels[:, :, 2::-1]).save("build/cover.jpg", quality=96)
run(
    [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-i",
        "Aim Higher.mp4",
        "-vf",
        "fps=30,scale=1280:720:flags=lanczos",
        "-c:v",
        "libx264",
        "-crf",
        "21",
        "-preset",
        "fast",
        "-c:a",
        "aac",
        "-b:a",
        "160k",
        "-movflags",
        "+faststart",
        "build/screening.mp4",
    ],
    check=True,
)
links = "".join(
    f'<button id="cue-{t}" data-at="{t}"><span>{t // 60}:{t % 60:02d}</span>{name}</button>'
    for t, name in CHAPTERS
)
page = """<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rouge — Aim Higher</title>
<style>
@font-face{font-family:Inter;src:url(data:font/ttf;base64,FONT)}
*{box-sizing:border-box}
body{margin:0;color-scheme:dark;background:#060908;color:#ededed;font:14px Inter,system-ui,sans-serif}
main{max-width:1920px;margin:auto}
#screen{position:relative;margin:auto;max-width:calc((100svh - 82px) * 16 / 9);container-type:inline-size}
video{display:block;width:100%;aspect-ratio:16/9;background:#060908}
button,a{font:inherit;cursor:pointer;border:none;background:none;color:inherit}
#play{position:absolute;inset:0;text-align:left;padding:0}
#play span{position:absolute;left:6.15%;top:81.6%;color:#06110b;background:#99f1be;border-radius:6cqw;display:flex;align-items:center;gap:1.1cqw;padding:1.03cqw 1.75cqw;font-size:1.74cqw;font-weight:600;transition:background .2s}
#play:hover span{background:#c5ffdb}
#play span:before{content:'';border-left:1.12cqw solid currentColor;border-top:.68cqw solid transparent;border-bottom:.68cqw solid transparent}
#play b{font-size:1.4cqw;opacity:.66;font-weight:500}
nav{display:flex;align-items:stretch;gap:1.48%;overflow-x:auto;scrollbar-width:thin;padding:0 2.4%;border-top:1px solid #24332b}
nav button,a{font-size:clamp(11px,1vw,15px);color:#bac2be;border-top:3px solid transparent;padding:14px 1px 16px;white-space:nowrap;text-decoration:none;text-align:left}
nav span{font-size:11px;display:block;opacity:.74;margin-bottom:5px;font-variant-numeric:tabular-nums}
nav button:hover,nav button[aria-current=true],a:hover{color:#99f1be;border-color:#99f1be}
a{margin-left:auto;align-self:center;color:#99f1be}
@media(max-width:740px){nav{gap:18px}#play span{font-size:2.7cqw;padding:1.17cqw 2.1cqw}#play b{font-size:2.2cqw}}
</style></head>
<body><main><section id="screen">
<video id="movie" controls playsinline preload="metadata" aria-label="Rouge — Aim Higher. Narrated product film, RUNTIME seconds." poster="data:image/jpeg;base64,COVER" src="data:video/mp4;base64,SCREENING"><track kind="captions" srclang="en" label="English" src="data:text/vtt;base64,CAPTIONS"></video>
<button hidden id="play" aria-label="Play film"><span>Play film <b>PLAYTIME</b></span></button>
</section>
<nav id="chapters" aria-label="Chapters">CHAPTERS<a id="save" download="Rouge - Aim Higher - 720p.mp4">Save preview ↓</a></nav></main>
<script>
const video=document.querySelector('video'), play=document.querySelector('#play'), buttons=[...document.querySelectorAll('nav button')];
document.querySelector('#save').href=video.src;
video.controls=false;
play.hidden=false;
function start(){play.hidden=true;video.controls=true;video.play().catch(()=>{video.controls=true})}
play.onclick=start;
buttons.forEach(b=>b.onclick=()=>{video.currentTime=Number(b.dataset.at);start()});
function update(){buttons.forEach((b,i)=>b.setAttribute('aria-current',String(video.currentTime>=+b.dataset.at && video.currentTime<+(buttons[i+1]?.dataset.at||Infinity))))}
video.ontimeupdate=update;update();
</script></body></html>"""
Path("Aim Higher.html").write_text(
    page.replace("CHAPTERS", links)
    .replace("FONT", embed(d.fonts / "inter/Inter-Regular.ttf"))
    .replace("RUNTIME", str(DURATION))
    .replace("PLAYTIME", f"{DURATION // 60}:{DURATION % 60:02d}")
    .replace("COVER", embed("build/cover.jpg"))
    .replace("SCREENING", embed("build/screening.mp4"))
    .replace("CAPTIONS", embed("build/subtitles.vtt"))
)
