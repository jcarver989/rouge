SCENES = [
    ("ceiling", 0, "The ceiling"),
    ("corner", 38, "Rouge"),
    ("photo", 48, "Photo editor"),
    ("canvas", 70, "Canvas"),
    ("amp", 92, "Amp"),
    ("team", 114, "Your team"),
    ("higher", 134, "Aim higher"),
]
DURATION = 162
START = {name: at for name, at, _ in SCENES}
CHAPTERS = [(at, title) for _, at, title in SCENES]
