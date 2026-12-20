from os import environ
from subprocess import run

from .timing import WORK


def layouts():
    commands = []
    for name, width, height in [
        ("web", 1000, 700),
        ("desktop", 1280, 720),
        ("mobile", 430, 900),
    ]:
        commands.append(f"size {width} {height}")
        if name == "mobile":
            commands.extend(["input touch", "safe-area 47 0 34 0"])
        for i in range(61):
            offset = round(280 * (0.0625 + 0.4375 * i / 60))
            hour, minute = divmod(330 + round(240 * offset / 280), 60)
            commands.extend(
                [
                    f"click time@{8 + offset},8",
                    f'expect text clock "{hour}:{minute:02} AM"',
                    f"shot {name}-{i}",
                ]
            )
    run(
        ["../target/debug/daybreak"],
        env={**environ, "ROUGE_SCRIPT": "-", "ROUGE_SHOTS": str(WORK)},
        input="\n".join(commands) + "\n",
        text=True,
        check=True,
    )


if __name__ == "__main__":
    layouts()
