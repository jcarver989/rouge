import math
import os
import sys
from pathlib import Path

import bpy
import numpy as np

args = sys.argv[sys.argv.index("--") + 1 :]
width, samples = map(int, args[:2])
frames = map(int, args[2:]) if len(args) > 2 else range(181)
root = Path("build/stack").resolve()
root.mkdir(exist_ok=True, parents=True)
pi = math.pi
exp = np.exp
sin = np.sin
cos = np.cos
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.render.resolution_x = width
scene.render.resolution_y = width * 4 // 5
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.image_settings.compression = 12
scene.render.use_persistent_data = True
scene.cycles.samples = samples
scene.cycles.use_adaptive_sampling = False
scene.cycles.use_denoising = True
scene.cycles.denoiser = "OPENIMAGEDENOISE"
scene.cycles.denoising_input_passes = "RGB"
scene.cycles.max_bounces = 16
scene.cycles.transmission_bounces = 14
scene.cycles.glossy_bounces = 8
scene.cycles.diffuse_bounces = 0
scene.cycles.blur_glossy = 0
scene.cycles.sample_clamp_indirect = 12
scene.cycles.seed = 19
scene.cycles.use_animated_seed = False
prefs = bpy.context.preferences.addons["cycles"].preferences
if sys.platform == "darwin" and os.getenv("CYCLES_DEVICE") != "CPU":
    prefs.compute_device_type = "METAL"
    prefs.refresh_devices()
    for device in prefs.devices:
        device.use = device.type == "METAL"
    scene.cycles.device = "GPU"
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - Medium High Contrast"


def studio():
    n = 2048
    x = np.linspace(-pi, pi, n, dtype="f")[None, :]
    y = np.linspace(-pi / 2, pi / 2, n // 2, dtype="f")[:, None]
    x = np.angle(np.exp(1j * (pi / 2 + x)))
    pixels = np.ones((n // 2, n, 4), dtype="f")
    rgb = pixels[:, :, :3]
    rgb[:] = [0.003, 0.006, 0.007]

    def panel(a, b, w, h, color, p=2, roll=0.0):
        u = np.angle(np.exp(1j * (x - a)))
        g = exp(-(abs(u / w) ** p + abs((y - b + roll * u) / h) ** p))
        rgb[:] += g[:, :, None] * np.array(color, dtype="f")

    panel(0.3, 0.21, 1.3, 0.23, [0.016, 0.036, 0.034])
    panel(-0.02, -0.91, 0.93, 0.36, [0.005, 0.066, 0.044])
    panel(0.16, -1.32, 0.29, 0.09, [0.018, 0.15, 0.091])
    panel(-0.42, 0.195, 0.29, 0.08, [0.21, 0.42, 0.37], 2, 0.05)
    panel(0.34, 0.29, 0.25, 0.105, [0.16, 0.58, 0.32], 2, -0.08)
    panel(-0.27, 0.34, 0.15, 0.029, [3.0, 5.4, 5.0], 4, -0.18)
    panel(0.59, 0.09, 0.37, 0.018, [1.5, 4.8, 3.4], 4, 0.08)
    panel(-1.15, 0.32, 0.06, 0.75, [3.2, 4.3, 5.4], 6)
    panel(1.33, 0.44, 0.18, 0.55, [0.56, 2.6, 1.38], 6)
    panel(1.61, 0.65, 0.036, 0.68, [7, 8, 7], 6)
    panel(-2.41, 0.7, 0.15, 0.21, [5, 6, 5], 4)
    panel(2.79, 0.39, 0.013, 0.7, [0.8, 1.24, 1.11], 6)
    panel(-0.31, 1.12, 1.18, 0.08, [4.6, 5.7, 5.1], 4, 0.14)
    panel(0.105, 0.221, 0.12, 0.012, [1.15, 1.68, 1.47], 2, -0.04)
    panel(-0.022, 0.015, 0.108, 0.029, [7.8, 11, 9.4])
    panel(0.03, 0.085, 0.28, 0.06, [0.14, 0.38, 0.25])
    panel(-1.68, 0.047, 0.22, 0.55, [2.3, 3.8, 3.9], 4)
    panel(1.94, 0.16, 0.11, 0.65, [3.4, 4.6, 2.7], 4)
    panel(0.09, -0.38, 0.46, 0.14, [0.11, 0.31, 0.19], 2, -0.29)
    panel(0.51, -0.93, 0.13, 0.064, [0.16, 0.77, 0.43])
    panel(-0.43, -0.85, 0.14, 0.056, [0.22, 0.41, 0.36], 4)
    panel(2.01, -0.64, 0.14, 0.29, [0.08, 0.29, 0.20], 4)
    panel(-0.89, -0.75, 0.21, 0.19, [0.16, 0.31, 0.23])
    panel(-0.04, -1.46, 2.36, 0.16, [0.16, 0.38, 0.24])
    panel(-0.092, 0.287, 0.058, 0.014, [6.6, 9.9, 8.7], 2, -0.25)
    panel(0.22, 0.399, 0.058, 0.078, [5.5, 6.6, 5.7], 2)
    panel(-0.15, -0.612, 0.13, 0.040, [0.82, 1.74, 1.72], 4, 0.14)
    panel(0.72, -0.789, 0.167, 0.057, [0.83, 1.55, 0.95], 4)
    panel(0.25, -1.063, 0.045, 0.24, [2.9, 4.6, 3.7], 4)
    panel(-1.9, 0.27, 0.041, 0.66, [11.0, 13.0, 10.8], 6)
    panel(2.44, 0.12, 0.029, 0.55, [7.4, 8.8, 8.0], 6)
    world = bpy.data.worlds.new("Strip lights")
    scene.world = world
    tree = world.node_tree
    env = tree.nodes.new("ShaderNodeTexEnvironment")
    env.image = bpy.data.images.new(
        "Nisene studio", width=n, height=n // 2, float_buffer=True
    )
    env.image.pixels.foreach_set(pixels.ravel())
    env.image.update()
    tree.links.new(env.outputs[0], tree.nodes["Background"].inputs[0])
    world.cycles.sampling_method = "NONE"


studio()
scene.render.film_transparent = True
scene.view_settings.exposure = 0.06
scene.cycles.transparent_max_bounces = 20
bpy.ops.object.camera_add()
camera = bpy.context.object
scene.camera = camera
camera.data.type = "ORTHO"
camera.data.ortho_scale = 12.5


def slab(i):
    w, h, r = 4.6, 4.6 * 848 / 1440, 0.24
    ring = []
    for q, (x, y) in enumerate(
        [(w - r, h - r), (-w + r, h - r), (-w + r, -h + r), (w - r, -h + r)]
    ):
        for a in np.linspace(q * pi / 2, (q + 1) * pi / 2, 17):
            ring.append((x + r * cos(a), y + r * sin(a)))
    n = len(ring)
    vertices = [(x, y, z) for z in (-0.063, 0.063) for x, y in ring]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [
        (j, (j + 1) % n, (j + 1) % n + n, j + n) for j in range(n)
    ]
    mesh = bpy.data.meshes.new("Layer")
    mesh.from_pydata(vertices, [], faces)
    obj = bpy.data.objects.new("Plane", mesh)
    scene.collection.objects.link(obj)
    bevel = obj.modifiers.new("Cut", "BEVEL")
    bevel.width = 0.045
    bevel.segments = 6
    obj.modifiers.new("Polish", "WEIGHTED_NORMAL")
    mat = bpy.data.materials.new("Edge")
    t = mat.node_tree
    bs = t.nodes["Principled BSDF"]
    bs.inputs["Base Color"].default_value = (0.40, 0.94, 0.73, 1)
    bs.inputs["Metallic"].default_value = 0.34
    bs.inputs["Roughness"].default_value = 0.14
    bs.inputs["Transmission Weight"].default_value = 0.6
    bs.inputs["Emission Color"].default_value = (0.008, 0.07, 0.04, 1)
    bs.inputs["Emission Strength"].default_value = 0.9
    mesh.materials.append(mat)
    bevel.material = 0
    mat = bpy.data.materials.new("Display")
    mesh.materials.append(mat)
    mesh.polygons[0].material_index = mesh.polygons[1].material_index = 1
    t = mat.node_tree
    bs = t.nodes["Principled BSDF"]
    bs.inputs["Base Color"].default_value = (0.003, 0.018, 0.017, 1)
    bs.inputs["Metallic"].default_value = 0.85
    bs.inputs["Roughness"].default_value = 0.24
    out = t.nodes["Material Output"]
    mix = t.nodes.new("ShaderNodeMixShader")
    mix.inputs[0].default_value = 0.88 if i else 0
    alpha = t.nodes.new("ShaderNodeBsdfTransparent")
    alpha.inputs[0].default_value = (0.83, 0.995, 0.964, 1)
    t.links.new(bs.outputs[0], mix.inputs[1])
    t.links.new(alpha.outputs[0], mix.inputs[2])
    t.links.new(mix.outputs[0], out.inputs[0])
    if i:
        mesh = bpy.data.meshes.new("Pixels")
        mesh.from_pydata([(x, y, 0.065) for x, y in ring], [], [tuple(range(n))])
        uv = mesh.uv_layers.new()
        for j, (x, y) in enumerate(ring):
            uv.data[j].uv = (0.5 + x / (2 * w), 0.5 + y / (2 * h))
        plate = bpy.data.objects.new("Content", mesh)
        scene.collection.objects.link(plate)
        plate.parent = obj
        mat = bpy.data.materials.new("Screen")
        mesh.materials.append(mat)
        t = mat.node_tree
        tex = t.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(str(root.parent / f"plane{i}.png"))
        mix = t.nodes.new("ShaderNodeMixShader")
        alpha = t.nodes.new("ShaderNodeBsdfTransparent")
        emit = t.nodes.new("ShaderNodeEmission")
        emit.inputs[1].default_value = 2.35
        t.links.new(tex.outputs[0], emit.inputs[0])
        t.links.new(tex.outputs[1], mix.inputs[0])
        t.links.new(alpha.outputs[0], mix.inputs[1])
        t.links.new(emit.outputs[0], mix.inputs[2])
        t.links.new(mix.outputs[0], t.nodes["Material Output"].inputs[0])
    return obj


layers = [slab(i) for i in range(5)]
for f in frames:
    v = f / 180
    a = math.radians(37 - 43 * v)
    q = min(1, max(0, (v - 0.65) / 0.35))
    q = q * q * (3 - 2 * q)
    elev = math.radians(23 + v * 10 + q * 56)
    a *= 1 - q
    camera.location = (
        18 * sin(a) * cos(elev),
        -18 * cos(a) * cos(elev),
        18 * sin(elev),
    )
    camera.rotation_euler = (pi / 2 - elev, 0, a)
    camera.data.ortho_scale = 12.6 - 1.5 * q
    for i, layer in enumerate(layers):
        layer.location.z = (i - 2) * (0.14 + (1 - q) * 1.17)
    scene.render.filepath = str(root / f"{f:03d}.png")
    bpy.ops.render.render(write_still=True)
