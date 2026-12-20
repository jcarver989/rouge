from PIL import Image

base = Image.open("build/boosted.png").convert("RGBA")
sel = Image.open("build/select.png").convert("RGBA")

for i, (src, rects) in enumerate(
    [
        (base, [(20, 96, 1084, 420)]),
        (sel, [(20, 428, 1084, 788), (1104, 76, 1440, 796)]),
        (sel, [(0, 0, 1440, 76), (0, 796, 1440, 848)]),
        (base, [(34, 110, 480, 164), (740, 356, 1072, 408), (20, 616, 1084, 672)]),
    ],
    1,
):
    plate = Image.new("RGBA", src.size)
    for rect in rects:
        crop = src.crop(rect)
        if i == 2:
            crop.putalpha(crop.convert("L").point(lambda x: 0 if x < 24 else 255))
        if i == 4:
            crop = crop.point(
                [
                    *range(256),
                    *(min(255, int(x * 1.45)) for x in range(256)),
                    *(min(255, int(x * 1.25)) for x in range(256)),
                    *range(256),
                ]
            )
        plate.paste(crop, rect[:2])
    plate.save(f"build/plane{i}.png")
