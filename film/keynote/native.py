import json
from pathlib import Path

from .player import page, screening
from .timing import CREDITS, FINALE, SCENES

ENDING = json.loads(Path(__file__).with_name("ending.json").read_text())
DURATION = FINALE + 27
SLOGAN = ENDING["slogan"].replace("\n", " ")
TITLE = f"Rouge — {SLOGAN}"
COMMENT = (
    f"{ENDING['credit']}. {ENDING['tools']}. {CREDITS} "
    "Piano and strings from the Logic Pro and GarageBand sound libraries."
)
OUTPUT = Path("Rouge - Native.mp4")

if __name__ == "__main__":
    page(
        screening(OUTPUT, Path("build/native")),
        OUTPUT,
        title=TITLE,
        duration=DURATION,
        scenes=[*SCENES[:-1], (FINALE, SLOGAN), (194, ENDING["reveal"])],
        credits=COMMENT,
    )
