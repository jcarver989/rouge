import sys

from PIL import Image

import design as d


def sheet(frame, times, path, columns=4, width=640):
    d.begin(width)
    height = width * 9 // 16
    rows = -(-len(times) // columns)
    board = Image.new("RGB", (columns * width, rows * height))
    for i, t in enumerate(times):
        board.paste(
            Image.fromarray(frame(t)[:, :, 2::-1]),
            (i % columns * width, i // columns * height),
        )
    board.save(path, quality=92)


def one(frame, t, path, width=1920):
    d.begin(width)
    Image.fromarray(frame(t)[:, :, 2::-1]).save(path, quality=95)


if __name__ == "__main__":
    from higher import frame

    times = [float(v) for v in sys.argv[2:]]
    if len(times) == 1:
        one(frame, times[0], sys.argv[1])
    else:
        sheet(frame, times, sys.argv[1])
