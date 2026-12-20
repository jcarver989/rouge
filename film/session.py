import os
import subprocess as sp
import time
from contextlib import contextmanager
from pathlib import Path

folder = Path("../target/debug")
app = folder / "tide-canvas"
cli = folder / "rouge"
build = Path("build")
LAYER = "layer-5027"
NAME = "Layer 5,027"
CLICKS = [f"click {LAYER}", "click focus"]


@contextmanager
def window(*args):
    with sp.Popen([app, *args], env={**os.environ, "ROUGE_DEVTOOLS": "1"}) as proc:
        name = f"tide-canvas-{proc.pid}"

        def ui(*steps):
            return sp.check_output(
                [cli, "ui", "--app", name, *steps], text=True, timeout=8
            )

        try:
            for _ in range(60):
                if name in ui("ls").splitlines():
                    break
                time.sleep(0.15)
            else:
                raise TimeoutError(name)
            yield ui
        finally:
            proc.terminate()


def record():
    with window("--original") as ui:
        ui("do", "--as-user", "; ".join(CLICKS))
        time.sleep(0.6)
        history = ui("history")
        log = [s for s in ui("export").splitlines() if s in CLICKS]
        result = ui("do", "text selection")
        assert log[-2:] == CLICKS
        assert f'"{NAME}" -> "No selection"' in history and "No selection" in result
        (build / "history.log").write_text(history + result)
        script = "\n".join(log[-2:] + [f'expect text selection "{NAME}"']) + "\n"
        (build / "selection.steps").write_text(script)
    with window() as ui:
        replay = ui("do", "; ".join(log[-2:]))
        result = ui("do", "text selection")
        assert NAME in result
        (build / "agent.log").write_text(replay + result)
    for flag, tag in [(["--original"], "before"), ([], "after")]:
        run = sp.run(
            [app, *flag],
            env={**os.environ, "ROUGE_SCRIPT": "-"},
            input=script,
            text=True,
            check=False,
            stdout=sp.PIPE,
            stderr=sp.STDOUT,
        )
        (build / f"{tag}-replay.log").write_text(run.stdout)
        if flag:
            assert (
                run.returncode
                and f'FAILED: expected selection to read "{NAME}", but it reads "No selection"'
                in run.stdout
            )
        else:
            run.check_returncode()
            assert "passed;" in run.stdout
        print(tag, run.stdout.splitlines()[-1])


if __name__ == "__main__":
    record()
