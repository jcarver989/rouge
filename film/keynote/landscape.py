from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, gaussian_filter1d

from .timing import WORK

p = Path("demo/photo/assets/aoraki.jpg")
im = Image.open(p)
x = np.asarray(im, dtype=np.float32) / 255
h, w = x.shape[:2]
y = np.arange(h)[:, None]
xx = np.arange(w)[None, :]
curve = (
    np.interp(
        xx[0] / 2,
        [
            0,
            33,
            63,
            120,
            163,
            202,
            224,
            253,
            313,
            358,
            391,
            466,
            525,
            582,
            598,
            620,
            675,
            706,
            725,
            798,
            818,
            852,
            911,
            964,
            1019,
            1060,
            1104,
            1125,
            1200,
        ],
        [
            393,
            398,
            376,
            369,
            339,
            335,
            350,
            375,
            398,
            422,
            420,
            429,
            439,
            414,
            421,
            433,
            421,
            443,
            436,
            424,
            426,
            431,
            432,
            440,
            422,
            408,
            405,
            395,
            407,
        ],
    )
    * 2
)
l = gaussian_filter(x.mean(2), 0.85)
grad = gaussian_filter1d(l, 1.1, order=1, axis=0)
energy = (
    1.3 * grad
    - 0.65 * abs(grad)
    + ((y - curve[None, :]) / 95) ** 2
    + np.maximum(0, 0.93 - np.roll(l, 5, axis=0)) * 0.15
)
cost = energy[570:960].T.copy()
back = np.zeros(cost.shape, dtype=np.int32)
for col in range(1, w):
    prev = cost[col - 1]
    cs = np.array([np.roll(prev, d) + 0.0065 * abs(d) ** 1.4 for d in range(-5, 6)])
    back[col] = cs.argmin(axis=0) - 5
    cost[col] += cs.min(axis=0)
idx = cost[-1].argmin()
mask = []
for col in reversed(range(w)):
    mask.append(idx + 570)
    idx -= back[col, idx]
mask = np.array(mask[::-1])
np.save(WORK / "skyline.npy", mask)
foreground = np.clip((y - mask[None]) + 0.5, 0, 1)[:, :, None]
alt = (y / h)[:, :, None]
rnd = np.random.default_rng(61)
for title, ev in [("night", -3.5), ("light", 0.46)]:
    a = (x**2.2) * 2**ev
    over = (a - 0.4).clip(min=0)
    rgb = (np.minimum(a, 0.4) + 0.6 * over / (over + 0.6)) ** (1 / 2.2)
    val = rgb.mean(2, keepdims=True)
    if title == "night":
        rgb = rgb * [0.7, 0.87, 1.17] + (rgb - val) * 0.18 + [0.009, 0.014, 0.02]
        rgb += np.clip((val - 0.27) * 1.28, 0, 1) * [0.5, 0.25, 0.13]
    else:
        rgb = rgb * (1.13 if title == "light" else 1.18) + (rgb - val) * 0.21 - 0.12
        rgb = rgb * [1.18, 0.965, 0.845] + [0.018, 0.012, 0.032]
        rgb += np.clip(val - 0.5, 0, 1) ** 2 * [0.09, 0.245, 0.22]
        rgb += np.exp(-((xx - 1810) ** 2 + (y - 838) ** 2) / 3e5)[:, :, None] * [
            0.22,
            0.044,
            -0.028,
        ]
        rgb += np.exp(-((xx - 150) ** 2 + (y - 1050) ** 2) / 2.5e5)[:, :, None] * [
            -0.022,
            0.026,
            0.075,
        ]
        rgb *= 1 - foreground * 0.16
    rgb = (
        rgb
        * (1 - 0.16 * ((xx / w - 0.5) ** 2 * 3 + (y / h - 0.52) ** 2 * 2))[:, :, None]
    )
    rgb = rgb * (1 - 0.74 * np.clip(alt - 0.62, 0, 1))
    rgb += rnd.normal(0, 0.006, (h, w, 1))
    a = Image.fromarray(np.uint8(rgb.clip(0, 1) * 255))
    a.save(WORK / (title + ".jpg"), quality=96, subsampling=0)
    if title == "light":
        a.putalpha(Image.fromarray(np.uint8(foreground[:, :, 0] * 255)))
        a.save(WORK / "ridge.png")
