from design import fill, pop, push, smooth

from .art import ICE, light, picture, text, travel
from .timing import WEB_CUE


def web(t):
    fill("000000")
    if t < 3:
        a = smooth(t, 0, 0.34) * (1 - smooth(t, 2.52, 2.86))
        k = 1.055 - 0.055 * travel(t, 0, 2.85)
        push(960 * (1 - k), 540 * (1 - k), k)
        text("In 2013", 960, 607, 184, "FFFFFF", a, spacing=-0.047)
        pop()
        return
    w = 526 + 40 * travel(t, 3, 7.97)
    light(960, 354, 469, ICE, 0.063 * smooth(t, 3, 3.83))
    for j, name in enumerate(["orbit-0.png", "orbit-1.png", "orbit-2.png", "atom.png"]):
        start = 3 + j * 0.69
        picture(name, 960 - w / 2, 354 - w / 2, w, a=smooth(t, start, start + 0.83))
    a = smooth(t, 3.46, 3.76)
    text("React took declarative,", 960, 757, 98, a=a)
    text("component-based UIs mainstream.", 960, 872, 98, a=a)
    fill("000000", smooth(t, WEB_CUE - 0.46, WEB_CUE - 0.11))
