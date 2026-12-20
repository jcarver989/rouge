import design as d
from act_amp import amp
from act_canvas import canvas
from act_chart import ceiling, corner
from act_higher import higher
from act_photo import photo
from act_team import team
from design import fill
from look import BG
from timeline import SCENES

ACTS = {
    "ceiling": ceiling,
    "corner": corner,
    "photo": photo,
    "amp": amp,
    "canvas": canvas,
    "team": team,
    "higher": higher,
}


def frame(t):
    fill(BG)
    for name, start, _ in reversed(SCENES):
        if t >= start:
            if name in ACTS:
                ACTS[name](t - start)
            break
    return d.pixels
