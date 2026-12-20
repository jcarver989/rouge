from pathlib import Path

CAPTURES = Path("altitude/build")
WORK = Path("build") / CAPTURES / "keynote"
OUTPUT = Path("Rouge - Altitude.mp4")
TITLE = "Rouge — Aim Higher"
TRACK = "Contour"
SOUNDTRACK = Path(__file__).with_name("contour.m4a")
CREDITS = (
    f"{TRACK} by ContextBridge. Aoraki Sunrise by Aleks Dahlberg (CC0). "
    "New Zealand terrain data Copyright 2011 Crown copyright (c) Land Information New Zealand "
    "and the New Zealand Government (All rights reserved). SRTM data courtesy of the "
    "U.S. Geological Survey. Terrain via Mapzen."
)
WEB_CUE = 8.25
CHOICES = 27
PLATFORMS = 45
POWER = 51
GALLERY = 63
DIMENSIONS = 75
BRIEF = 84
MISSION = 96
BOTH = MISSION + 18
DROP = BOTH + 12
EASE = DROP + 6
UI = EASE + 3
BUILT_IN = UI + 7.5
AGENT = BUILT_IN + 5.5
CODEBASE = AGENT + 5
NATIVE = CODEBASE + 6
CANVAS_START = NATIVE + 3
PHOTO_START = CANVAS_START + 4.5
DAYBREAK = PHOTO_START + 4.5
SUNRISE = DAYBREAK + 3
FINALE = SUNRISE + 12
DURATION = FINALE + 6

SCENES = [
    (0, "In 2013"),
    (WEB_CUE, "Browser-based UIs"),
    (18, "Easy to use?"),
    (CHOICES, "What React leaves out"),
    (PLATFORMS, "Three platforms"),
    (POWER, "The power of the machine"),
    (GALLERY, "Beyond the browser UI"),
    (DIMENSIONS, "The cost of going native"),
    (BRIEF, "A more ambitious idea"),
    (MISSION, "ContextBridge"),
    (BOTH, "Ease of use and power"),
    (DROP, "Rouge"),
    (EASE, "1. Ease of use"),
    (UI, "Declarative UI"),
    (BUILT_IN, "Built into Rouge"),
    (AGENT, "Testing with an agent"),
    (CODEBASE, "One Rust codebase"),
    (NATIVE, "2. Native power"),
    (CANVAS_START, "A canvas for a whole project"),
    (PHOTO_START, "Editing the light"),
    (DAYBREAK, "Planning the shot"),
    (SUNRISE, "Move the sun"),
    (FINALE, "Aim higher"),
]
