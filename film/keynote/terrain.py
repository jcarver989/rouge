import gzip
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from urllib.request import urlopen

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates

from .timing import WORK

TILE = "S44E170.hgt.gz"
SOURCE = "https://s3.amazonaws.com/elevation-tiles-prod/skadi/S44/" + TILE
HASH = "951a9b91c96f59cab8e0556ea15b817a0cb24027576f7be1b6e18365e6f85742"
DEST = Path("demo/daybreak/assets/aoraki.png")


def relief():
    tile = WORK / TILE
    if not tile.exists():
        with urlopen(SOURCE, timeout=90) as response:
            tile.write_bytes(response.read())
    data = tile.read_bytes()
    if sha256(data).hexdigest() != HASH:
        raise ValueError(TILE)
    with gzip.GzipFile(fileobj=BytesIO(data)) as f:
        grid = np.frombuffer(f.read(), ">i2").reshape(3601, 3601)
    axis = np.linspace(-10000, 10000, 1296, dtype=np.float32)
    x, y = np.meshgrid(axis / 22.43 + 511, axis / 30.86 + 2143)
    h = map_coordinates(grid, [y, x], order=3, output=np.float32)
    sharp = h - gaussian_filter(h, 3)
    h += sharp * 0.29
    cavity = np.clip(0.58 + sharp * 0.009 + (h - gaussian_filter(h, 18)) * 0.002, 0, 1)
    packed = np.rint(h * 4).astype(np.uint16)
    rgb = np.stack([packed // 64, (packed % 64) * 4, cavity * 255], axis=2)
    DEST.parent.mkdir(exist_ok=True, parents=True)
    Image.fromarray(rgb.astype(np.uint8)).save(DEST)


if __name__ == "__main__":
    relief()
