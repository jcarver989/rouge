from PIL import Image

Image.MAX_IMAGE_PIXELS = 180000000
for prefix, names in [
    ("drive", ["drive"]),
    ("slide", ["slide", "slide2"]),
    ("current", ["current", "current2", "current3"]),
    ("menu", ["menu"]),
    ("hand", ["hand"]),
    ("press", ["press"]),
]:
    index = 0
    for name in names:
        with Image.open("build/" + name + ".png") as strip:
            width = {848: 1440, 812: 412, 864: 1536}[strip.height]
            assert (strip.width + 2) % (width + 2) == 0
            for x in range(
                0 if name == names[0] else width + 2, strip.width, width + 2
            ):
                frame = strip.crop((x, 0, x + width, strip.height))
                frame.save(f"build/{prefix}_{index}.png", compress_level=1)
                index += 1
    print(prefix, index)
