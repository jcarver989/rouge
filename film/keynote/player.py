from base64 import b64encode
from pathlib import Path
from subprocess import run

from .timing import CREDITS, DURATION, OUTPUT, SCENES, TITLE, WORK


def encode(path):
    return b64encode(Path(path).read_bytes()).decode("ascii")


def clock(t):
    return f"{int(t // 60)}:{int(t % 60):02}"


def screening(output=OUTPUT, work=WORK):
    preview = work / "preview.mp4"
    run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-i",
            output,
            "-vf",
            "fps=30,scale=1280:720:flags=lanczos",
            "-c:v",
            "libx264",
            "-crf",
            "21",
            "-preset",
            "medium",
            "-maxrate",
            "2750k",
            "-bufsize",
            "5500k",
            "-g",
            "60",
            "-c:a",
            "copy",
            "-movflags",
            "+faststart",
            str(preview),
        ],
        check=True,
    )
    return preview


def page(
    preview,
    output=OUTPUT,
    *,
    title=TITLE,
    scenes=SCENES,
    credits=CREDITS,
    duration=DURATION,
):
    cues = "".join(
        f'<button id="scene-{i}" data-at="{sec}"><time>{clock(sec)}</time>{label}</button>'
        for i, (sec, label) in enumerate(scenes)
    )
    html = """<!doctype html><html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="credits" content="__CREDITS__"><title>__TITLE__</title><style>
*{box-sizing:border-box}body{margin:0;background:#060608;color:#fcfbf9;color-scheme:dark;font:14px -apple-system,BlinkMacSystemFont,Arial,sans-serif;display:grid;min-height:100svh;place-content:center}main{width:min(100vw,177.7778svh);position:relative;overflow:hidden;container-type:inline-size}video{width:100%;height:auto;display:block;aspect-ratio:16/9;background:#060608}button,a{font:inherit;color:inherit;border:0;background:none;cursor:pointer;padding:0;text-decoration:none}button:focus-visible,a:focus-visible{outline:2px solid #fff;outline-offset:-3px}button[hidden],nav[hidden]{display:none!important}
#watch{position:absolute;inset:0;display:grid;place-items:center}#watch span{position:absolute;top:74%;height:6.6cqw;min-height:22px;padding:0 2.1cqw 0 1.95cqw;color:#1a1716;background:#fffaf5;border-radius:8cqw;display:flex;align-items:center;gap:1cqw;font-size:clamp(11px,1.98cqw,33px);letter-spacing:-.035em;font-weight:600;transition:transform .3s ease}#watch:hover span{transform:scale(1.045)}#watch svg{width:1.55cqw;min-width:10px;fill:currentColor}#watch time{font-size:.86em;color:#645c5a;letter-spacing:0;font-weight:400}
#options{position:absolute;top:0;right:0;left:0;display:flex;justify-content:flex-end;gap:10px;padding:1.5cqw 1.8cqw;background:linear-gradient(#0005,transparent);transition:opacity .3s}#options.away{opacity:0}#options.away:hover,#options.away:focus-within{opacity:1}#options button,#save{width:clamp(32px,3.6cqw,52px);aspect-ratio:1;display:grid;place-items:center;border-radius:50%;background:#100e1373;backdrop-filter:blur(8px);border:1px solid #fff4}#options svg{width:50%;fill:none;stroke:currentColor;stroke-linecap:round;stroke-linejoin:round;stroke-width:1.8}#options button:hover,#save:hover{background:#100e13d9}nav{position:absolute;right:1.8cqw;top:max(42px,6cqw);width:clamp(215px,27cqw,330px);background:#101015f2;border:1px solid #ffffff29;backdrop-filter:blur(17px);border-radius:14px;padding:7px;max-height:64%;overflow:auto;overscroll-behavior:contain}nav button{width:100%;text-align:left;padding:.8em;border-radius:8px;font-size:clamp(12px,1.32cqw,18px)}nav button:hover,nav button[aria-current=true]{background:#ffffff15}nav time{display:inline-block;width:4em;font-variant-numeric:tabular-nums;opacity:.66}
@media(hover:hover){#stage:has(#options.away) video:not(:fullscreen):not(:focus-visible):not(:active)::-webkit-media-controls{opacity:0;transition:opacity .2s}}
</style></head><body><main id="stage"><video id="film" playsinline controls preload="metadata" aria-label="__TITLE__, instrumental launch film" poster="data:image/jpeg;base64,__COVER__" src="data:video/mp4;base64,__MOVIE__"></video>
<button hidden id="watch"><span><svg viewBox="0 0 24 24"><path d="M4 4Q4 1 7 2.5L21 10.4Q23.5 12 21 13.6L7 21.5Q4 23 4 20Z"/></svg>Play film <time>__LENGTH__</time></span></button>
<div id="options"><button hidden id="replay" title="Replay film" aria-label="Replay film"><svg viewBox="0 0 24 24"><path d="M3 4v6h6M3 10a9 9 0 1 1 1 7"/></svg></button><button id="list" title="Chapters" aria-label="Chapters" aria-controls="chapters" aria-expanded="false"><svg viewBox="0 0 24 24"><path d="M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1"/></svg></button><a id="save" download="__DOWNLOAD__.mp4" title="Download film · 720p" aria-label="Download film, 720p"><svg viewBox="0 0 24 24"><path d="M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4"/></svg></a></div>
<nav aria-label="Chapters" id="chapters" hidden>__CUES__</nav></main>
<script>
const $=id=>document.getElementById(id),stage=$('stage'),movie=$('film'),cover=$('watch'),replay=$('replay'),menu=$('chapters'),list=$('list'),buttons=[...menu.querySelectorAll('button')];
$('save').href=movie.src;movie.controls=false;cover.hidden=false;
let timer,resume=false;
function tools(){clearTimeout(timer);$('options').classList.remove('away');if(!movie.paused&&menu.hidden)timer=setTimeout(()=>$('options').classList.add('away'),1500)}
function play(){cover.hidden=true;replay.hidden=true;movie.controls=true;movie.play().catch(()=>tools())}
function endCard(){replay.hidden=!movie.ended;movie.controls=movie.ended?document.fullscreenElement===movie:cover.hidden;tools()}
function closeMenu(){menu.hidden=true;list.setAttribute('aria-expanded','false');tools()}
list.onclick=()=>{if(!menu.hidden){closeMenu();if(resume)play();return}resume=!movie.paused;movie.pause();menu.hidden=false;list.setAttribute('aria-expanded','true');buttons.forEach((b,i)=>b.setAttribute('aria-current',String(movie.currentTime>=+b.dataset.at&&movie.currentTime<+(buttons[i+1]?.dataset.at||Infinity))));menu.querySelector('[aria-current=true]')?.scrollIntoView({block:'nearest'})};
buttons.forEach(b=>b.onclick=()=>{movie.currentTime=+b.dataset.at;closeMenu();play()});cover.onclick=replay.onclick=play;stage.onpointerdown=stage.onpointermove=stage.onfocusin=tools;movie.onpause=tools;movie.onplay=closeMenu;movie.onended=movie.onseeked=document.onfullscreenchange=endCard;
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!menu.hidden){list.click();return}if(e.target===movie||!menu.hidden)return;if(e.code==='Space'){e.preventDefault();movie.paused?play():movie.pause()}else if(e.key==='ArrowRight'||e.key==='ArrowLeft'){e.preventDefault();movie.currentTime=Math.max(0,Math.min(movie.duration,movie.currentTime+(e.key==='ArrowLeft'?-5:5)))}else if(e.key==='m')movie.muted=!movie.muted;else if(e.key==='f')movie.requestFullscreen?.()});
</script></body></html>"""
    output.with_suffix(".html").write_text(
        html.replace("__TITLE__", title)
        .replace("__DOWNLOAD__", title.replace(" — ", " - "))
        .replace("__CUES__", cues)
        .replace("__CREDITS__", credits)
        .replace("__LENGTH__", clock(round(duration)))
        .replace("__COVER__", encode(preview.parent / "cover.jpg"))
        .replace("__MOVIE__", encode(preview))
    )


if __name__ == "__main__":
    page(screening())
