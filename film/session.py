import os
import subprocess as sp
import time
from contextlib import contextmanager
from pathlib import Path

folder = Path("../target/debug")
app = folder / "ampere-studio"
cli = folder / "rouge"
build = Path("build")


@contextmanager
def window(*args):
    with sp.Popen([app, *args], env={**os.environ, "ROUGE_DEVTOOLS": "1"}) as proc:
        name = f"ampere-studio-{proc.pid}"

        def ui(*steps):
            return sp.check_output(
                [cli, "ui", "--app", name, *steps], text=True, timeout=10
            )

        try:
            for _ in range(80):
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
        ui("do", "--as-user", "click line-14; click solo")
        time.sleep(0.6)
        history = ui("history")
        log = [
            s
            for s in ui("export").splitlines()
            if s in ("click line-14", "click solo")
        ]
        result = ui("do", "text selection")
        assert log[-2:] == ["click line-14", "click solo"]
        assert '"Preset 14" -> "No preset"' in history and "No preset" in result
        (build / "history.log").write_text(history + result)
        script = "\n".join(log[-2:] + ['expect text selection "Preset 14"']) + "\n"
        (build / "selection.steps").write_text(script)
    with window() as ui:
        replay = ui("do", "; ".join(log[-2:]))
        result = ui("do", "text selection")
        assert "Preset 14" in result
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
                and 'FAILED: expected selection to read "Preset 14", but it reads "No preset"'
                in run.stdout
            )
        else:
            run.check_returncode()
            assert "passed;" in run.stdout
        print(tag, run.stdout.splitlines()[-1])


if __name__ == "__main__":
    record()
