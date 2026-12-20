import ast
import json
from pathlib import Path

from .timing import DURATION, SCENES


def verify():
    root = Path(__file__).parent
    locked = json.loads((root / "copy.json").read_text())
    if locked.pop("duration") != DURATION or locked.pop("chapters") != [
        list(scene) for scene in SCENES
    ]:
        raise ValueError("The chapter timings or titles differ from v13")
    for module, phrases in locked.items():
        code = ast.parse((root / f"{module}.py").read_text())
        strings = {
            n.value
            for n in ast.walk(code)
            if isinstance(n, ast.Constant) and isinstance(n.value, str)
        }
        missing = set(phrases) - strings
        if missing:
            raise ValueError(f"{module}: original copy missing: {sorted(missing)}")


if __name__ == "__main__":
    verify()
