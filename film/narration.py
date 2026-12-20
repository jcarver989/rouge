from timeline import DURATION, SCENES, START

CUES = [
    ("ceiling", 0.8, "Every interface you've built started with a choice of tool."),
    (
        "ceiling",
        4.4,
        "Down here, the tools are easy. You have a working screen by lunch.",
    ),
    (
        "ceiling",
        8.8,
        "Up here, they're powerful. Every pixel is yours, and you pay for it in years.",
    ),
    ("ceiling", 14.2, "Now think about the software you admire."),
    ("ceiling", 16.8, "A canvas with ten thousand layers."),
    ("ceiling", 19.2, "A document a hundred people are typing in."),
    ("ceiling", 22.1, "An amp that models a tube circuit while you play."),
    (
        "ceiling",
        25.4,
        "None of those teams got there with an easy tool. Each of them built its own engine first.",
    ),
    (
        "ceiling",
        31.2,
        "So most of us never try. We pick the easy tool and, without saying so, we make the idea smaller.",
    ),
    ("corner", 0.6, "At ContextBridge, we don't think you should have to choose."),
    ("corner", 5.1, "This is Rouge."),
    ("photo", 0.5, "Start with how it should feel. You drag, and the picture answers."),
    (
        "photo",
        5.2,
        "Here's the whole component. It reads like React, and it runs once.",
    ),
    (
        "photo",
        10.0,
        "When exposure changes, Rouge updates only what reads it: the slider, this number, and the image. Nothing else.",
    ),
    ("photo", 18.2, "And the adjustment is a shader you wrote."),
    ("canvas", 0.5, "Ten thousand layers should move like one."),
    (
        "canvas",
        6.0,
        "When you pan, the compositor moves layers that are already painted. No layout. No repaint.",
    ),
    (
        "canvas",
        13.0,
        "Ten thousand rows in the layers panel? Rouge builds the few on screen.",
    ),
    ("canvas", 18.4, "And when you stop, it stops."),
    (
        "amp",
        3.0,
        "An audio thread can't wait. Not for a garbage collector. Not for your interface.",
    ),
    ("amp", 9.0, "Here, the amp and the interface are one Rust program."),
    (
        "amp",
        12.7,
        "The audio has its own thread. So does the scope, and Rouge puts its frames on screen without a copy.",
    ),
    ("amp", 19.3, "No bridge. No second language."),
    ("team", 2.8, "That's a bug. Here's my whole report."),
    (
        "team",
        7.4,
        "Rouge records what I did and what changed, and my coding agent can read it.",
    ),
    ("team", 12.6, "It replays my clicks, writes the failing test, and fixes it."),
    ("team", 16.9, "That's how a small team takes on a big idea."),
    (
        "higher",
        1.0,
        "For years, the question was: what can we build with the tools we have?",
    ),
    (
        "higher",
        6.0,
        "Ask a better one. What would you build if nothing were out of reach?",
    ),
    (
        "higher",
        10.6,
        "You, your team, your company: you're capable of more than your tools have let you believe.",
    ),
    (
        "higher",
        16.8,
        "Don't ship the same software sooner. Build the software you thought you couldn't.",
    ),
    ("higher", 22.4, "Aim higher."),
]
LINES = [(scene, line) for scene, _, line in CUES]


def schedule():
    from voice import speak

    spoken = speak([line for _, _, line in CUES])
    rows = [(START[scene] + at, spoken[line], scene, line) for scene, at, line in CUES]
    ends = {
        name: at
        for (name, _, _), at in zip(SCENES, [s[1] for s in SCENES[1:]] + [DURATION])
    }
    for (at, length, scene, line), (after, *_) in zip(rows, rows[1:] + [(DURATION,)]):
        gap = min(after, ends[scene]) - at - length
        if gap < 0.3:
            raise ValueError(f"{gap:.2f}s after “{line}” at {at}")
    return rows


if __name__ == "__main__":
    for at, length, scene, line in schedule():
        print(f"{at:7.2f} {at + length:7.2f}  {scene:8} {line}")
