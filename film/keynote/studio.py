import sys
from math import cos, pi, sin
from pathlib import Path
from random import Random

import bpy
from mathutils import Vector

root = Path(__file__).resolve().parents[1]
assets = root / "build" / "altitude" / "build" / "keynote"
assets.mkdir(exist_ok=True, parents=True)
rng = Random(204)


def scene(width, height):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    if "METAL" in {k[0] for k in prefs.get_device_types(bpy.context)}:
        prefs.compute_device_type = "METAL"
        prefs.refresh_devices()
        for d in prefs.devices:
            d.use = d.type == "METAL"
        if any(d.use for d in prefs.devices):
            s.cycles.device = "GPU"
    s.cycles.samples = 13
    s.render.use_persistent_data = True
    s.cycles.use_denoising = True
    s.cycles.max_bounces = 3
    s.render.resolution_x, s.render.resolution_y = width, height
    s.render.resolution_percentage = 100
    s.render.image_settings.file_format = "PNG"
    s.view_settings.view_transform = "AgX"
    s.view_settings.look = "AgX - Medium High Contrast"
    s.world = bpy.data.worlds.new("Soundstage")
    s.world.color = (0.025, 0.028, 0.032)
    return s


def aim(ob, at):
    ob.rotation_euler = (Vector(at) - ob.location).to_track_quat("-Z", "Y").to_euler()


def lamp(xyz, power, w, h, color, at=(0, 0, 0), roll=0):
    bpy.ops.object.light_add(type="AREA", location=xyz)
    lamp = bpy.context.object
    lamp.data.shape = "RECTANGLE"
    lamp.data.size = w
    lamp.data.size_y = h
    lamp.data.energy = power
    lamp.data.color = color
    aim(lamp, at)
    lamp.rotation_euler.rotate_axis("Z", roll)
    return lamp


def lens(s, xyz, at, length, aperture=0):
    bpy.ops.object.camera_add(location=xyz)
    c = bpy.context.object
    s.camera = c
    aim(c, at)
    c.data.lens = length
    if aperture:
        c.data.dof.use_dof = True
        c.data.dof.focus_distance = (Vector(at) - c.location).length
        c.data.dof.aperture_fstop = aperture
        c.data.dof.aperture_blades = 9
    return c


def material(name, albedo, rough, metal=1):
    m = bpy.data.materials.new(name)
    if bpy.app.version[0] < 5:
        m.use_nodes = True
    q = m.node_tree.nodes.get("Principled BSDF")
    q.inputs["Base Color"].default_value = (*albedo, 1)
    q.inputs["Metallic"].default_value = metal
    q.inputs["Roughness"].default_value = rough
    return m


def render(s, name):
    s.render.filepath = str(assets / (name + ".png"))
    bpy.ops.render.render(write_still=True)


def wafer():
    s = scene(4096, 2432)
    nickel = material("Nickel", (0.33, 0.34, 0.36), 0.21)
    substrate = material("Ceramic", (0.016, 0.02, 0.031), 0.32, 0.5)
    gold = material("Gold", (0.81, 0.48, 0.16), 0.22)
    titanium = material("Titanium", (0.112, 0.135, 0.155), 0.19)
    pad = material("Graphite", (0.059, 0.059, 0.071), 0.28)
    glass = material("Silicon", (0.029, 0.054, 0.093), 0.095)
    copper = material("Copper", (0.48, 0.24, 0.127), 0.21)
    blocks = {}

    def cuboid(x, y, z, w, h, d, mat, bev=0.004):
        vertices, faces = blocks.setdefault((mat, bev), ([], []))
        n = len(vertices)
        for dz in [-d / 2, d / 2]:
            for dx, dy in [(-1, -1), (1, -1), (1, 1), (-1, 1)]:
                vertices.append((x + dx * w / 2, y + dy * h / 2, z + dz))
        faces.extend([(n + 3, n + 2, n + 1, n), (n + 4, n + 5, n + 6, n + 7)])
        for i in range(4):
            j = (i + 1) % 4
            faces.append((n + i, n + j, n + j + 4, n + i + 4))

    cuboid(0, 0, -0.18, 30, 30, 0.32, substrate)
    cuboid(0, 0, 0.09, 6.5, 6.5, 0.22, pad, 0.075)
    cuboid(0, 0, 0.219, 6.28, 6.28, 0.044, titanium, 0.018)
    cuboid(0, 0, 0.298, 4.84, 4.84, 0.14, nickel, 0.024)
    cuboid(0, 0, 0.39, 4.77, 4.77, 0.066, glass, 0.009)
    for i in range(8):
        for j in range(8):
            x, y = (i - 3.5) * 0.575, (j - 3.5) * 0.575
            cuboid(
                x, y, 0.425, 0.565, 0.565, 0.007, rng.choice([pad, glass, titanium]), 0
            )
            for a in range(3):
                for b in range(4):
                    xx, yy = x + (a - 1) * 0.178, y + (b - 1.5) * 0.132
                    cuboid(
                        xx,
                        yy,
                        0.434,
                        0.165,
                        0.119,
                        0.009,
                        rng.choice([glass, glass, pad, titanium]),
                        0.002,
                    )
                    for k in range(10):
                        cuboid(
                            xx - 0.067 + k * 0.0147,
                            yy,
                            0.441,
                            0.005,
                            0.092,
                            0.002,
                            rng.choice([nickel, titanium, copper]),
                            0,
                        )
            cuboid(x - 0.275, y, 0.443, 0.009, 0.54, 0.003, gold, 0)
    for side in [-1, 1]:
        for vert in [True, False]:

            def row(x, y, z, w, h, d, m, bev=0.004, *, vert=vert, side=side):
                if vert:
                    cuboid(x, side * y, z, w, h, d, m, bev)
                else:
                    cuboid(side * y, x, z, h, w, d, m, bev)

            for j in range(56):
                x = (j - 27.5) * 0.109
                row(x, 3.098, 0.252, 0.073, 0.057, 0.017, gold)
                row(x, 2.57, 0.254, 0.043, 0.14, 0.015, gold)
                row(x, 2.87, 0.281, 0.072, 0.172, 0.065, substrate, 0.009)
                for k in [-1, 1]:
                    row(x, 2.87 + k * 0.081, 0.284, 0.076, 0.048, 0.074, nickel, 0.009)
            for j in range(132):
                x = (j - 65.5) * 0.052
                row(x, 5.9, 0, 0.013, 5.6, 0.009, rng.choice([titanium, pad, copper]))
                row(x, 3.38, 0.023, 0.026, 0.34, 0.034, gold)
            for j in range(30):
                x = (j - 14.5) * 0.37
                row(x, 3.83, 0.09, 0.235, 0.36, 0.185, pad, 0.022)
                for k in [-1, 1]:
                    row(x, 3.83 + k * 0.178, 0.09, 0.248, 0.12, 0.194, nickel, 0.023)
            for j in range(4):
                x = (j - 1.5) * 2.27
                row(x, 5.52, 0.17, 2.17, 2.35, 0.36, substrate, 0.07)
                for i in range(19):
                    row(
                        x + (i - 9) * 0.111,
                        4.33,
                        0.072,
                        0.051,
                        0.18,
                        0.12,
                        nickel,
                        0.012,
                    )
    for (m, r), (vs, fs) in blocks.items():
        mesh = bpy.data.meshes.new(m.name)
        mesh.from_pydata(vs, [], fs)
        o = bpy.data.objects.new(m.name, mesh)
        s.collection.objects.link(o)
        o.data.materials.append(m)
        if r:
            mod = o.modifiers.new("Machined", "BEVEL")
            mod.width = r
            mod.segments = 3
    lamp((-5, 7, 6), 1050, 8, 1.5, (0.48, 0.72, 1), roll=0.13)
    lamp((1, 4, 3.8), 410, 0.36, 7, (0.99, 0.65, 0.33), roll=-0.42)
    lamp((6, -3, 1), 460, 5, 0.58, (1, 0.115, 0.033))
    lamp((-4, -1, 1.2), 360, 6, 1, (0.25, 0.38, 1))
    key = lamp((-3.2, 3.8, 2.0), 290, 3, 0.17, (1, 0.54, 0.19))
    lens(s, (5.4, -7.7, 7.8), (0.05, -0.25, 0.435), 43, 0.17)
    render(s, "silicon")
    lens(s, (1.6, -4.9, 1.85), (0, -2.34, 0.412), 55, 0.48)
    render(s, "silicon-close")
    key.location = (2, 1.4, 1.2)
    aim(key, (0, -2, 0.4))
    key.data.energy = 620
    lens(s, (0.4, -3.33, 0.79), (0, -2.53, 0.421), 50, 1.36)
    render(s, "silicon-macro")


def logo():
    s = scene(3648, 2052)
    s.world.color = (0.001, 0.001, 0.001)
    s.render.film_transparent = True
    s.render.image_settings.color_mode = "RGBA"
    bpy.ops.object.text_add()
    o = bpy.context.object
    f = o.data
    f.font = bpy.data.fonts.load(
        str(
            root.parent
            / "crates/rouge-widgets/assets/fonts/inter/InterDisplay-SemiBold.ttf"
        )
    )
    f.body = "Rouge"
    f.space_character = 0.921
    f.align_x = "CENTER"
    f.align_y = "CENTER"
    f.size = 3.2
    f.resolution_u = 40
    f.extrude = 0.145
    f.bevel_depth = 0.031
    f.bevel_resolution = 6
    red = material("Ruby enamel", (0.69, 0.016, 0.009), 0.245, 0.72)
    coat = red.node_tree.nodes.get("Principled BSDF").inputs
    coat["Coat Weight"].default_value = 0.45
    coat["Coat Roughness"].default_value = 0.12
    f.materials.append(red)
    bpy.context.view_layer.update()
    corners = [Vector(k) for k in o.bound_box]
    o.location = -sum(corners, Vector()) / len(corners)
    lamp((-2, 4, 3), 750, 6, 0.75, (1, 0.2, 0.09))
    lamp((5, -2, 1.7), 430, 3, 0.35, (1, 0.84, 0.69), roll=-0.22)
    lamp((-4, -2, 2), 390, 2, 0.5, (1, 0.62, 0.44))
    lamp((-1, 0.5, 5), 46, 6, 4, (1, 0.32, 0.28))
    lamp((0, 4, -2), 620, 6, 0.8, (1, 0.025, 0.008))
    c = lens(s, (0, -0.44, 12), (0, 0, 0), 51)
    c.data.type = "ORTHO"
    c.data.ortho_scale = o.dimensions.x * 1.11
    softbox = lamp((-4.6, 3.6, 4.1), 130, 1.18, 5.3, (1.0, 0.86, 0.74), roll=-0.31)
    for j, x in enumerate([] if "--move" in sys.argv else [-4.6, -2.3, 0, 2.3, 4.6]):
        softbox.location.x = x
        aim(softbox, (x, 0, 0))
        softbox.rotation_euler.rotate_axis("Z", -0.29)
        render(s, "enamel" if j == 4 else f"ruby-{j}")
    s.render.resolution_x, s.render.resolution_y = 2688, 1512
    s.cycles.samples = 4
    s.render.image_settings.compression = 15
    for i in range(69):
        u = i / 68
        p = (1 - u) ** 3 * (1 + 3 * u)
        subject = Vector((-2.81 * p, 0.35 * p, 0))
        c.location = subject + Vector((-2.04 * p, -0.44 - 0.61 * p, 12 - 9.22 * p))
        aim(c, subject)
        c.data.ortho_scale = o.dimensions.x * 1.11 * (0.218**p)
        softbox.location = (4.6 - 9.2 * p, 3.6, 4.1)
        aim(softbox, (softbox.location.x, 0, 0))
        softbox.rotation_euler.rotate_axis("Z", -0.29)
        render(s, f"pull-{i:02}")


def atom():
    s = scene(2048, 2048)
    s.render.film_transparent = True
    s.render.image_settings.color_mode = "RGBA"
    s.world.color = (0.018, 0.047, 0.14)
    m = material("Anodized cyan", (0.075, 0.52, 0.81), 0.18, 0.66)
    q = m.node_tree.nodes.get("Principled BSDF")
    q.inputs["Emission Color"].default_value = (0.024, 0.24, 0.42, 1)
    q.inputs["Emission Strength"].default_value = 0.72
    q.inputs["Coat Weight"].default_value = 0.52
    for i in range(3):
        ring = bpy.data.curves.new("Orbit", "CURVE")
        ring.dimensions = "3D"
        ring.bevel_depth = 0.081
        ring.bevel_resolution = 9
        path = ring.splines.new("POLY")
        path.points.add(511)
        path.use_cyclic_u = True
        for j, p in enumerate(path.points):
            a = 2 * pi * j / 512
            p.co = (2.35 * cos(a), 0.9 * sin(a), 0.43 * sin(2 * a), 1)
        ob = bpy.data.objects.new("Orbit", ring)
        s.collection.objects.link(ob)
        ob.rotation_euler.z = i * pi / 3
        ob.data.materials.append(m)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=64, radius=0.401)
    bpy.ops.object.shade_smooth()
    bpy.context.object.data.materials.append(m)
    lamp((-2, 5, 3.4), 1280, 7, 0.58, (0.42, 0.88, 1))
    lamp((1, -3, 4), 340, 6, 0.38, (0.25, 0.77, 1))
    lamp((-4, -2, 1.6), 700, 0.5, 5, (0.25, 0.57, 1))
    lamp((4, 1.6, 1), 810, 0.6, 7, (0.6, 0.94, 1))
    lamp((1.7, -3, -1), 830, 1.9, 0.54, (0.93, 0.59, 0.36))
    lamp((-0.8, 1, 5), 93, 1, 3, (0.28, 0.74, 1), roll=-0.8)
    cam = lens(s, (0, 0, 12), (0, 0, 0), 70)
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 5.25
    lights = [obj for obj in s.objects if obj.type == "LIGHT"]
    render(s, "atom")
    for light in lights:
        light.data.energy *= 0.033
    q.inputs["Emission Strength"].default_value = 0.03
    for j in range(3):
        light = lights[0]
        light.data.energy = 640
        light.location = (-3 + j * 3, 1.6, 2.6)
        light.data.size = 0.53
        light.data.size_y = 4.2
        aim(light, (0, 0, 0))
        render(s, f"orbit-{j}")


def hardware():
    for phone in [True, False]:
        w, h = (2.86, 5.86) if phone else (6.90, 4.10)
        s = scene(1024, 2048) if phone else scene(2160, 1260)
        s.render.film_transparent = True
        s.render.image_settings.color_mode = "RGBA"
        chrome = material("Polished edge", (0.42, 0.45, 0.50), 0.19)
        body = material("Brushed titanium", (0.17, 0.18, 0.2), 0.32)
        bezel = material("Obsidian", (0.009, 0.012, 0.021), 0.25, 0.36)

        def shell(x, y, z, width, height, r, depth, mat):
            bpy.ops.mesh.primitive_cube_add(location=(x, y, z))
            o = bpy.context.object
            o.dimensions = (width, height, max(depth, 2 * r + 0.005))
            bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
            o.data.materials.append(mat)
            mod = o.modifiers.new("Polish", "BEVEL")
            mod.width = r
            mod.segments = 16
            o.scale.z = depth / max(depth, 2 * r + 0.005)

        shell(0, 0, 0, w, h, 0.47 if phone else 0.26, 0.17, body)
        shell(0, 0, 0.08, w - 0.02, h - 0.02, 0.46 if phone else 0.25, 0.045, chrome)
        shell(0, 0, 0.106, w - 0.074, h - 0.074, 0.43 if phone else 0.23, 0.018, bezel)
        if phone:
            for y in (0.82, 0.24):
                shell(-1.435, y, 0, 0.06, 0.42, 0.022, 0.071, chrome)
            shell(1.435, 0.35, 0, 0.06, 0.64, 0.022, 0.071, chrome)
        else:
            shell(0, -2.065, 0.14, 7.8, 0.2, 0.096, 0.55, chrome)
            shell(0, -2.01, 0.444, 1.22, 0.087, 0.042, 0.05, body)
        lamp((-4.7, 2.3, 1.1), 460, 2, 0.5, (0.69, 0.82, 1))
        lamp((3.9, 2.7, 0.1), 630, 3, 0.6, (1, 0.81, 0.69))
        lamp((1.6, -4.3, 2), 320, 4, 0.17, (0.89, 0.94, 1))
        cam = lens(s, (0, 0, 12), (0, 0, 0), 50)
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = 6.4 if phone else 8.4
        render(s, "phone" if phone else "notebook")


for make in [hardware, atom, logo, wafer]:
    if "--" not in sys.argv or make.__name__ in sys.argv[sys.argv.index("--") + 1 :]:
        make()
