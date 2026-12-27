"""Models of the things that build_items.py leaves out: skull keys, power-ups, barrels, lamps and other decoration.

Usage: blender -b --factory-startup -P build_props.py -- OUTDIR [SPRITE ...]

All shapes are our own. The rest is as for build_items.py. With LOOK=FOLDER it also saves pictures of the finished models there,
from the front and from above.
"""

import math
import os
import struct
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix as M, Vector as V

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE / "weapons")]
import bodies
import build_items as items
import shapes
import wear
from build_items import upright
from shapes import box, finish, material, tube
from solid import ball, block, both, melt, moved, paint, rod, rough, surface, without


def materials():
    items.materials()
    for name, color in (("blue", (0.012, 0.035, 0.80)), ("yellow", (0.92, 0.31, 0.025)), ("red", (0.66, 0.008, 0.008))):
        material(f"{name} bone", color, 0, 0.42, 0.06, 40, dirt=0.5)
    material("orb", (0.004, 0.010, 0.72), 0, 0.50, emit=0.12, dirt=0.35)
    material("orb rim", (0.002, 0.004, 0.10), 0, 0.30, emit=0.1, dirt=0.2)
    material("orb light", (0.04, 0.12, 0.85), 0, 0.32, emit=0.25, dirt=0.1)
    material("orb red", (0.68, 0.004, 0.006), 0, 0.30, emit=0.25, dirt=0.3)
    material("orb purple", (0.30, 0.006, 0.36), 0, 0.30, emit=0.2, dirt=0.3)
    material("orb green", (0.005, 0.095, 0.006), 0, 0.45, emit=0.06, dirt=0.4)
    # the light on them is painted (wear.py), and a gloss would make the colors pale
    for name in ("orb", "orb green"):
        shapes.MAT[name].node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0.0
    material("orb black", (0.002, 0.002, 0.010), 0, 0.08)
    material("glow red", (0.95, 0.012, 0.008), 0, 0.3, emit=1.0)
    material("glow orange", (1.0, 0.22, 0.015), 0, 0.3, emit=0.9)
    material("glow ember", (1.0, 0.30, 0.02), 0, 0.3, emit=1.0)
    material("glow yellow", (1.0, 0.56, 0.06), 0, 0.3, emit=0.9)
    material("glow white", (1.0, 0.86, 0.50), 0, 0.3, emit=1.0)
    material("glow slime", (0.025, 0.36, 0.012), 0, 0.16, 0.8, 16, emit=0.35, dirt=0.75)
    material("glow foam", (0.10, 0.62, 0.05), 0, 0.16, emit=0.5, dirt=0.2)
    material("glow screen", (0.010, 0.14, 0.02), 0, 0.25, emit=0.6, dirt=0.3)
    material("glow lines", (0.16, 0.85, 0.16), 0, 0.2, emit=0.9)
    material("suit", (0.40, 0.40, 0.42), 0, 0.7, 0.35, 60, dirt=0.45)
    material("boots", (0.13, 0.17, 0.07), 0, 0.5, 0.2, 60, dirt=0.5)
    material("cuff", (0.42, 0.15, 0.02), 0, 0.6, 0.2, 60, dirt=0.4)
    material("drum", (0.20, 0.235, 0.125), 0.2, 0.46, 0.12, 40, dirt=0.6)
    spots("drum", (0.24, 0.115, 0.05))
    material("lamp black", (0.010, 0.010, 0.012), 0.2, 0.42, 0.05, 50, dirt=0.3)
    material("burnt drum", (0.050, 0.046, 0.042), 0.2, 0.55, 0.25, 40, dirt=0.5)
    material("lamp gray", (0.125, 0.125, 0.118), 0.6, 0.30, 0.04, 50, dirt=0.35, stretch=(1, 1, 0.2))
    material("glow lemon", (1.0, 0.80, 0.12), 0, 0.3, emit=1.2)
    material("glow bright", (1.0, 0.86, 0.22), 0, 0.3, emit=1.3)
    material("base", (0.11, 0.11, 0.12), 0.5, 0.40, 0.05, 50, dirt=0.4)
    material("gold", (0.92, 0.42, 0.05), 0.45, 0.34, 0.08, 50, dirt=0.6)
    material("copper", (0.48, 0.18, 0.065), 0.45, 0.40, 0.10, 50, dirt=0.6)
    material("iron", (0.060, 0.042, 0.034), 0.4, 0.45, 0.15, 50, dirt=0.5)
    material("wax", (0.010, 0.010, 0.013), 0, 0.42, 0.05, 40, dirt=0.3)
    material("flesh", (0.46, 0.006, 0.004), 0, 0.26, 0.3, 30, dirt=0.7)
    material("blood", (0.22, 0.002, 0.002), 0, 0.22, 0.1, 20, dirt=0.5)
    material("old bone", (0.27, 0.155, 0.075), 0, 0.55, 0.35, 40, dirt=0.75)
    material("visor", (0.26, 0.26, 0.27), 0.2, 0.45, 0.08, 40, dirt=0.45)
    material("glow core", (1.0, 0.45, 0.34), 0, 0.3, emit=1.0)
    material("glow blue", (0.10, 0.16, 1.0), 0, 0.3, emit=0.9)
    material("bag", (0.010, 0.010, 0.011), 0, 0.5, 0.15, 60, dirt=0.3)
    material("bag light", (0.036, 0.036, 0.040), 0, 0.5, 0.1, 60, dirt=0.3)
    material("glow pale", (0.32, 0.34, 0.34), 0, 0.3, emit=0.55)
    material("glow lamp", (0.55, 0.68, 1.0), 0, 0.3, emit=1.0)
    material("green marble", (0.070, 0.088, 0.040), 0, 0.45, 0.10, 30, dirt=0.75)
    spots("green marble", (0.20, 0.21, 0.13), 5, 0.52, 0.72)
    material("red marble", (0.60, 0.001, 0.001), 0, 0.50, 0.10, 30, dirt=0.75)
    spots("red marble", (1.0, 0.018, 0.012), 5, 0.52, 0.70)
    material("bark", (0.25, 0.122, 0.042), 0, 0.75, 0.9, 40, dirt=0.65)
    material("burnt bark", (0.085, 0.085, 0.088), 0, 0.8, 0.6, 26, dirt=0.7)
    material("heartwood", (0.29, 0.135, 0.050), 0, 0.65, 0.5, 26, dirt=0.6)
    material("brown rock", (0.20, 0.105, 0.034), 0, 0.8, 0.8, 34, dirt=0.65)
    material("gray rock", (0.115, 0.115, 0.118), 0, 0.8, 0.8, 34, dirt=0.65)
    material("vine", (0.045, 0.32, 0.030), 0, 0.42, 0.3, 30, dirt=0.6)
    material("eyelid", (0.45, 0.022, 0.024), 0, 0.40, 0.3, 30, dirt=0.6)
    material("eyeball", (0.85, 0.13, 0.10), 0, 0.2, emit=0.2, dirt=0.3)
    material("tan orb", (0.36, 0.215, 0.125), 0, 0.34, emit=0.04, dirt=0.6)
    material("raw bone", (0.66, 0.36, 0.19), 0, 0.5, 0.35, 40, dirt=0.75)
    spots("raw bone", (0.36, 0.010, 0.008), 5, 0.50, 0.60)
    material("ember bone", (0.30, 0.008, 0.005), 0, 0.6, 0.3, 40, dirt=0.6, emit=0.12)
    material("warm bone", (0.62, 0.40, 0.23), 0, 0.45, 0.2, 40, dirt=0.6)
    material("brain", (0.42, 0.27, 0.19), 0, 0.4, 0.1, 40, dirt=0.8)
    material("soil", (0.13, 0.055, 0.03), 0, 0.75, 0.5, 20, dirt=0.6)
    material("lamp brass", (0.22, 0.135, 0.065), 0.4, 0.42, 0.08, 40, dirt=0.6)
    material("post", (0.23, 0.13, 0.06), 0, 0.65, 0.3, 30, dirt=0.6)
    material("case", (0.17, 0.18, 0.095), 0.1, 0.50, 0.10, 50, dirt=0.5)

    bodies.materials(spots)
    for name in ("orb", "orb red", "orb green", "tan orb"):
        rim(name)
    material("glow fire", (1, 1, 1), 0, 0.3, emit=1.0)
    t = shapes.MAT["glow fire"].node_tree
    color = t.nodes.new("ShaderNodeVertexColor")
    color.layer_name = "fire"
    t.links.new(color.outputs[0], t.nodes["Principled BSDF"].inputs["Emission Color"])
    for name, look in shapes.MAT.items():
        if name.startswith("glow") and name not in ("glow slime", "glow foam", "glow screen"):
            skin = look.node_tree.nodes["Principled BSDF"]
            look.node_tree.links.remove(skin.inputs["Base Color"].links[0])
            skin.inputs["Base Color"].default_value = (0, 0, 0, 1)
            skin.inputs["Specular IOR Level"].default_value = 0
        elif not name.startswith("orb"):
            # the gray light around takes the colors away
            look.node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0.18


def rim(name):
    """Dark where it turns away from the front, as the original is at its edge. What has it always shows its front."""
    t = shapes.MAT[name].node_tree
    skin = t.nodes["Principled BSDF"]
    shape, parts, edge = (t.nodes.new("ShaderNode" + kind) for kind in ("NewGeometry", "SeparateXYZ", "ValToRGB"))
    # -Y is the front
    edge.color_ramp.elements[0].position, edge.color_ramp.elements[1].position = 0.0, 0.68
    edge.color_ramp.elements[0].color, edge.color_ramp.elements[1].color = (1, 1, 1, 1), (0.10, 0.10, 0.10, 1)
    shift = t.nodes.new("ShaderNodeMath")
    shift.inputs[1].default_value = 0.80
    t.links.new(shape.outputs["Normal"], parts.inputs[0])
    t.links.new(parts.outputs["Y"], shift.inputs[0])
    t.links.new(shift.outputs[0], edge.inputs[0])
    for kind in ("Base Color", "Emission Color"):
        links = skin.inputs[kind].links
        mix = t.nodes.new("ShaderNodeMixRGB")
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1
        if links:
            t.links.new(links[0].from_socket, mix.inputs[1])
        else:
            mix.inputs[1].default_value = skin.inputs[kind].default_value
        t.links.new(edge.outputs[0], mix.inputs[2])
        t.links.new(mix.outputs[0], skin.inputs[kind])


def spots(name, color, scale=7, start=0.50, end=0.60):
    """Rust or veins on a material."""
    t = shapes.MAT[name].node_tree
    skin = t.nodes["Principled BSDF"]
    old = skin.inputs["Base Color"].links[0].from_socket
    place, noise, edge = (t.nodes.new("ShaderNode" + kind) for kind in ("TexCoord", "TexNoise", "ValToRGB"))
    noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = scale, 9
    edge.color_ramp.elements[0].position, edge.color_ramp.elements[1].position = start, end
    t.links.new(place.outputs["Object"], noise.inputs["Vector"])
    t.links.new(noise.outputs["Fac"], edge.inputs[0])
    mix = t.nodes.new("ShaderNodeMixRGB")
    t.links.new(edge.outputs[0], mix.inputs[0])
    t.links.new(old, mix.inputs[1])
    mix.inputs[2].default_value = (*color, 1)
    t.links.new(mix.outputs[0], skin.inputs["Base Color"])


# --- parts
FIRE_COLORS = {
    "white": (1.0, 0.88, 0.50), "yellow": (1.0, 0.62, 0.07), "orange": (1.0, 0.16, 0.005), "dark orange": (0.55, 0.075, 0.004), "red": (0.90, 0.004, 0.001), "dark red": (0.40, 0.001, 0.001),
    "blue white": (0.30, 0.42, 1.0), "blue": (0.001, 0.003, 0.95), "dark blue": (0.001, 0.001, 0.45),
    "green white": (0.55, 1.0, 0.45), "green": (0.05, 0.75, 0.06), "dark green": (0.006, 0.22, 0.008),
}
FRAMES = 72  # of moving fire, 24 for a second
FIRES = []  # where the flames of the thing are, how wide and how high


def branch(points, radii, mat, n=7):
    """A crooked stick, thinner or thicker from point to point."""
    points = [V(p) for p in points]
    rings = []
    for i, p in enumerate(points):
        way = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
        side = way.cross(V((0.31, 0.95, 0.05))).normalized()
        up = way.cross(side)
        rings.append([tuple(p + (side * math.cos(a) + up * math.sin(a)) * radii[i]) for a in np.arange(n) * 2 * math.pi / n])
    return shapes.loft(rings, mat)


def bent_rods(points, radii, k):
    """The same as a solid, for thick ones."""
    return melt(k, *[rod(a, b, r, r2) for a, b, r, r2 in zip(points, points[1:], radii, radii[1:])])


def twigs(at, way, length, r, mat, random, depth=3):
    """What grows at the end of a branch, mostly in the plane that faces the viewer."""
    way = V(way).normalized()
    points = [V(at)]
    for _ in range(3):
        way = (way + V((random.normal() * 0.28, random.normal() * 0.18, random.normal() * 0.22))).normalized()
        points.append(points[-1] + way * length / 3)
    branch(points, [r, r * 0.85, r * 0.7, r * 0.5], mat, 5)
    if depth:
        for i in (1, 2, 3):
            for side in (-1, 1):
                if random.uniform() < 0.72:
                    turn = M.Rotation(side * random.uniform(0.5, 1.0), 3, "Y") @ M.Rotation(random.uniform(-0.5, 0.5), 3, "X")
                    twigs(points[i], turn @ way, length * random.uniform(0.45, 0.62), r * 0.58, mat, random, depth - 1)


def skull_solid():
    """About 0.8 wide and one high, it looks to -Y."""
    head = melt(
        0.08,
        ball((0, 0.10, 0.68), (0.355, 0.43, 0.32)),
        ball((0, -0.12, 0.42), (0.29, 0.28, 0.25)),
        both(ball((0.255, -0.24, 0.355), (0.115, 0.15, 0.08))),
        block((0, -0.19, 0.13), (0.44, 0.36, 0.26), 0.07),
    )
    brow = both(rod((0.29, -0.30, 0.62), (0.05, -0.40, 0.535), 0.06))
    head = without(
        melt(0.04, head, brow),
        0.02,
        both(ball((0.155, -0.46, 0.455), (0.115, 0.22, 0.085))),
        both(ball((0.036, -0.46, 0.285), (0.045, 0.16, 0.085))),
        both(ball((0.34, -0.30, 0.17), (0.10, 0.20, 0.10))),
        block((0, -0.42, 0.105), (0.36, 0.14, 0.17), 0.03),
    )
    teeth = [
        rod((x, -0.345 + 0.9 * x * x, z + 0.026), (x, -0.345 + 0.9 * x * x, z - 0.026), 0.028)
        for x in (-0.145, -0.087, -0.029, 0.029, 0.087, 0.145)
        for z in (0.155, 0.055)
    ]
    return melt(0.008, head, *teeth)


def skull(mat, step=0.018):
    o = surface(skull_solid(), (-0.6, -0.7, -0.15), (0.6, 0.75, 1.15), step, mat, 1)
    if step < 0.03:
        # it is dark deep in the eyes, the nose and between the teeth
        pits = [both(ball((0.155, -0.27, 0.455), (0.115, 0.07, 0.085))), both(ball((0.036, -0.33, 0.285), (0.04, 0.05, 0.075)))]
        surface(melt(0.005, *pits), (-0.4, -0.5, 0.1), (0.4, 0, 0.7), 0.012, "dark")
        box((0, -0.335, 0.105), (0.32, 0.03, 0.03), "dark", 0.004)
        parts = [o, *bpy.context.scene.collection.objects[-2:]]
        bpy.ops.object.select_all(action="DESELECT")
        for part in parts:
            part.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.convert(target="MESH")
        o = items.join(parts)
    return o


def skulls(mat, places, step):
    """Several small ones in one mesh: where, how large and turned how far."""
    for at, size, turn, nod in places:
        o = skull(mat, max(step, 0.03))
        o.matrix_world = M.Translation(at) @ M.Rotation(math.radians(turn), 4, "Z") @ M.Rotation(math.radians(nod), 4, "X") @ M.Scale(size, 4)


def flame(at, wide, high, colors, seed=0, sparks=0, lean=0.0, wall=None):
    """Tongues of fire, `wide` in the middle; `colors` from the bottom to the top. Up to the height of a `wall` around the origin, they
    stay inside its radius."""
    random = np.random.default_rng(seed)
    tongues = [ball((0, 0, wide * 0.42), (wide * 0.46, wide * 0.46, wide * 0.44)), rod((0, 0, wide * 0.5), (0, 0, high), wide * 0.36, 0.01)]
    for i in range(7 if sparks else 4):
        turn, up = i * 2.4, random.uniform(*((0.38, 0.66) if sparks > 5 else (0.40, 0.80)))
        x, y = math.cos(turn) * wide * 0.5, math.sin(turn) * wide * 0.5
        tongues.append(rod((x * 0.6, y * 0.6, wide * 0.4), (x * (1.1 - (1.1 if sparks > 5 else 0.5) * up), y * (1.1 - (1.1 if sparks > 5 else 0.5) * up), high * up), wide * 0.24, 0.008))
    for i in range(sparks):
        turn, up = random.uniform(0, 7), random.uniform(0.75, 1.08)
        tongues.append(ball((math.cos(turn) * wide * 0.24, math.sin(turn) * wide * 0.24, high * up), wide * random.uniform(0.03, 0.06) * np.array([1, 1, 1.8])))
    fire = melt(wide * 0.12, *tongues)
    lumps = rough(fire, wide * 0.075, 8 / wide, seed)

    def bent(p):
        # it sways more the higher it gets
        sway = np.clip(p[..., 2] / high, 0, None) ** 1.5 * wide * (0.16 if sparks else 0.06)
        angle = p[..., 2] / high * 7 + seed
        q = np.stack([p[..., 0] + sway * np.sin(angle) - lean * np.clip(p[..., 2], 0, None), p[..., 1] + sway * np.cos(angle), p[..., 2]], -1)
        d = lumps(q) if sparks else fire(q)
        if wall:
            outside = np.hypot(p[..., 0] + at[0], p[..., 1] + at[1]) - wall[0]
            d = np.maximum(d, np.minimum(outside, wall[1] - at[2] - p[..., 2]))
        return d

    o = surface(bent, (-wide, -wide, -wide * 0.3), (wide + lean * high * 1.2, wide, high * 1.2), wide / 20, "glow fire", 1)
    glow = o.data.color_attributes.new("fire", "FLOAT_COLOR", "POINT")
    p = np.array([v.co for v in o.data.vertices])
    turn = np.arctan2(p[:, 1], p[:, 0] - lean * p[:, 2])
    t = p[:, 2] / high + 0.10 * np.sin(3 * turn + seed) + 0.07 * np.sin(8 * turn + 9 * p[:, 2] / high) + 0.05 * np.sin(17 * turn + 5 * p[:, 2] / wide)
    # hotter in the furrows, where one looks deeper into the fire
    if sparks:
        # darker clouds in it
        q = p / wide
        t += 0.02 + 0.24 * np.sin(9 * q[:, 0] + 5 * q[:, 2] + seed) * np.sin(8 * q[:, 1] - 6 * q[:, 2]) + 0.16 * np.sin(17 * q[:, 0] - 11 * q[:, 2]) * np.sin(15 * q[:, 1] + 13 * q[:, 2])
        # bright at the foot only, and in tongues that rise from there
        t = np.maximum(t, 1.15 * p[:, 2] / high)
        rise = p[:, 2] / high / (0.06 + 0.42 * (0.5 + 0.5 * np.cos(3 * turn + seed)))
        t *= np.clip(rise, 0, 1) ** 0.8
    t += (0.12 if sparks > 5 else 0.35) * (np.hypot(p[:, 0] - lean * p[:, 2], p[:, 1]) / (0.5 * wide) - 0.75) * np.clip(1 - p[:, 2] / high, 0, 1)
    tones = np.array([FIRE_COLORS[c] for c in colors])
    at_tone = np.linspace(0.02, 0.9, len(colors))
    rgb = np.stack([np.interp(t, at_tone, tones[:, i]) for i in range(3)], 1)
    if sparks:
        # and dark ones on the outside
        cloud = np.sin(7 * q[:, 0] + 6 * q[:, 2] + 2 * seed) * np.sin(7 * q[:, 1] - 5 * q[:, 2] + 1) + 0.5 * np.sin(15 * q[:, 0] + 12 * q[:, 2]) * np.sin(14 * q[:, 1] - 13 * q[:, 2])
        rgb *= 1 - 0.75 * (np.clip(1.4 * cloud, 0, 1) * np.clip(4 * t - 0.4, 0, 1))[:, None]
    glow.data.foreach_set("color", np.column_stack([rgb, np.ones(len(rgb))]).ravel())
    o.location = at
    FIRES.append((at, wide, high))
    return o


def twisted(low, high, r, mat, turns, at=(0, 0), strands=3):
    """A rope of metal that stands."""
    for k in range(strands):
        points = []
        for i in range(12 * turns + 1):
            t = i / (12 * turns)
            a = 2 * math.pi * (turns * t + k / strands)
            points.append((at[0] + r * 0.5 * math.cos(a), at[1] + r * 0.5 * math.sin(a), low + (high - low) * t))
        tube(points, r * 0.62, mat, 8)


def candle(at, r, high, fire=1.0):
    upright([(0, r), (high * 0.92, r), (high, r * 0.82), (high * 0.96, r * 0.3), (high * 0.96, 0)], "wax", at[:2], 20).location.z = at[2]
    if r > 0.03:
        random = np.random.default_rng(int(1000 * r))
        runs = []
        for i in range(6):
            a, end = i * 1.05 + random.uniform(-0.3, 0.3), high * random.uniform(0.30, 0.80)
            x, y = at[0] + 1.02 * r * math.cos(a), at[1] + 1.02 * r * math.sin(a)
            runs += [rod((x, y, at[2] + 0.95 * high), (x, y, at[2] + end), 0.13 * r, 0.10 * r), ball((x, y, at[2] + end), (0.17 * r, 0.17 * r, 0.26 * r))]
        surface(melt(0.06 * r, *runs), (at[0] - 1.5 * r, at[1] - 1.5 * r, at[2]), (at[0] + 1.5 * r, at[1] + 1.5 * r, at[2] + 1.1 * high), 0.055 * r, "wax", 1)
    if fire:
        flame((at[0], at[1], at[2] + high * 1.0), r * 0.9 * fire, r * 2.0 * fire, ["white", "yellow", "orange"], 1)


# --- keys and power-ups
def skull_key(color):
    return lambda: skull(f"{color} bone", 0.014)


def face_orb(mat, dark, eyes, is_skull=False):
    """A sphere with a face in it, which screams or is the one of a skull."""

    def build():
        parts = [
            ball((0, 0, 0), 0.5),
            ball((0, -0.30, 0.24), (0.21, 0.16, 0.13)),
            both(rod((0.27, -0.36, 0.18), (0.06, -0.455, 0.10), 0.045)),
            both(ball((0.23, -0.35, -0.03), (0.09, 0.09, 0.07))),
            both(rod((0.17, -0.40, -0.10), (0.16, -0.38, -0.30), 0.035)),
            *([both(ball((0.20, -0.39, -0.055), (0.10, 0.07, 0.045))), ball((0, -0.42, -0.225), (0.15, 0.06, 0.12))] if is_skull else []),
            ball((0, -0.36, -0.35), (0.12, 0.09, 0.06)),
        ]
        eye = ball((0.145, -0.48, 0.055), (0.100, 0.14, 0.066 if is_skull else 0.055))
        holes, depths = [both(eye)], [both(ball((0.145, -0.355, 0.052), (0.085, 0.045, 0.044)))]
        if is_skull:
            holes += [both(ball((0.225, -0.44, -0.185), (0.060, 0.09, 0.095))), both(ball((0.030, -0.50, -0.075), (0.032, 0.10, 0.050))), rod((-0.13, -0.47, -0.225), (0.13, -0.47, -0.225), 0.075)]
            depths += [both(ball((0.030, -0.42, -0.075), (0.032, 0.05, 0.050))), rod((-0.13, -0.385, -0.225), (0.13, -0.385, -0.225), 0.07)]
            rows = [rod((x, -0.445 + 0.6 * x * x, z + 0.016), (x, -0.445 + 0.6 * x * x, z - 0.016), 0.021)
                    for x in np.arange(-2.5, 3) * 0.046 for z in (-0.185, -0.262)]
        else:
            parts.append(rod((0, -0.46, 0.10), (0, -0.51, -0.045), 0.030, 0.050))
            holes.append(ball((0, -0.48, -0.195), (0.10, 0.18, 0.095)))
            depths.append(ball((0, -0.32, -0.195), (0.10, 0.05, 0.095)))
        k = 1.30 if is_skull else 1.15

        def wide(solid):
            def far(p):
                x, z = p[..., 0] / k, p[..., 2] / k
                y = np.sqrt(np.maximum((p ** 2).sum(-1) - x * x - z * z, 0))
                return np.where(p[..., 1] < 0, solid(np.stack([x, -y, z], -1)), solid(p))

            return far

        face = without(melt(0.05, *parts), 0.022, *holes)
        if is_skull:
            # on their own: with the face, they would share the place of what is behind them in the texture
            surface(wide(melt(0.002, *rows)), (-0.3, -0.68, -0.4), (0.3, -0.2, 0.0), 0.0085, mat, 1)
        surface(wide(face), (-0.6, -0.68, -0.6), (0.6, 0.6, 0.6), 0.013, mat, 1)
        surface(wide(melt(0.005, *depths)), (-0.5, -0.6, -0.5), (0.5, -0.01, 0.4), 0.012, dark)
        size = (0.056, 0.025, 0.026) if is_skull else (0.036, 0.02, 0.020)
        surface(wide(both(ball((0.140, -0.408, 0.056), size))), (-0.4, -0.5, -0.1), (0.4, -0.2, 0.25), 0.007, eyes)

    return build


def eye_orb():
    """Partial invisibility: rings around a red spark, turned up a bit so that they are also seen from above."""
    rings = [("glow red", 10), ("orb black", 21), ("orb light", 26), ("orb", 37), ("orb rim", 43), ("orb purple", 50), ("orb red", 180)]
    start = 0
    for look, end in rings:
        turns = np.radians(np.linspace(start, end, max(3, (end - start) // 4)))
        o = upright([(-0.5 * math.cos(a), 0.5 * math.sin(a)) for a in turns], look, n=64)
        # its lower end becomes the front
        o.matrix_world = M.Rotation(math.radians(-90 - 8), 4, "X") @ o.matrix_world
        start = end
    for at, size, look in (((-0.20, -0.42, 0.20), 0.050, "glow core"), ((-0.095, -0.475, 0.125), 0.028, "box white")):
        surface(ball(at, (size, 0.03, size)), (-0.4, -0.6, 0), (0.1, -0.3, 0.5), 0.008, look)


def suit():
    """Empty, but it stands: narrow, with its arms at its sides."""
    sleeve = melt(0.04, rod((0.27, 0.01, 1.56), (0.345, 0, 1.22), 0.115, 0.095), rod((0.345, 0, 1.22), (0.35, -0.05, 0.93), 0.095, 0.085))
    leg = melt(0.04, rod((0.115, 0, 0.98), (0.125, -0.02, 0.60), 0.145, 0.125), rod((0.125, -0.02, 0.60), (0.13, 0.01, 0.36), 0.125, 0.135))
    body = melt(
        0.05,
        block((0, 0, 1.42), (0.56, 0.32, 0.52), 0.14),
        block((0, 0, 1.08), (0.46, 0.29, 0.42), 0.13),
        both(leg),
        both(rod((0.09, 0.02, 1.68), (0.26, 0.01, 1.60), 0.085)),
    )
    body = melt(0.035, body, both(sleeve))
    # folds: across at the knees, the elbows and the waist
    smooth = body
    body = lambda p: smooth(p) + 0.010 * np.sin(p[..., 2] * 46 + 5 * np.sin(p[..., 0] * 9)) * np.exp(-((((p[..., 2] - 0.60) % 0.62) - 0.31) / 0.16) ** 2)
    neck = melt(0.04, ball((0, -0.03, 1.74), (0.12, 0.13, 0.17)), rod((0, -0.20, 1.66), (0, -0.21, 1.40), 0.085, 0.012))
    body = without(rough(body, 0.008, 9, 3), 0.012, neck)
    collar = both(rod((0.125, -0.13, 1.70), (0.025, -0.195, 1.38), 0.036, 0.020))
    surface(melt(0.012, body, collar), (-0.6, -0.4, 0.2), (0.6, 0.4, 1.95), 0.016, "suit", 1)
    surface(ball((0, 0.02, 1.52), (0.17, 0.125, 0.20)), (-0.3, -0.3, 1.2), (0.3, 0.3, 1.8), 0.015, "dark")
    boot = melt(0.04, rod((0.135, 0.01, 0.40), (0.135, 0.01, 0.12), 0.165, 0.125), ball((0.145, -0.10, 0.08), (0.110, 0.19, 0.095)))
    top = lambda p: np.maximum(both(boot)(p), p[..., 2] - 0.47)
    surface(rough(top, 0.008, 12, 8), (-0.4, -0.4, 0.0), (0.4, 0.3, 0.65), 0.016, "boots", 1)
    for side in (-1, 1):
        box((side * 0.14, -0.09, 0.012), (0.23, 0.40, 0.045), "rubber", 0.015)
        cuff = upright([(-0.03, 0.098), (0.03, 0.098)], "cuff", n=24)
        cuff.matrix_world = M.Translation((side * 0.35, -0.045, 0.96)) @ cuff.matrix_world
        glove = surface(ball((side * 0.35, -0.055, 0.87), (0.062, 0.08, 0.10)), (-0.5, -0.3, 0.7), (0.5, 0.2, 1.1), 0.014, "suit")
        box((side * 0.16, -0.165, 1.30), (0.15, 0.03, 0.13), "suit", 0.012)
    box((0, -0.168, 1.13), (0.022, 0.03, 0.44), "steel", 0.006)  # the zip


def goggles():
    """One heavy housing, twice as wide as high, with a notch for the nose."""
    case = block((0, 0.05, 0.27), (1.0, 0.40, 0.44), 0.05)
    # the front leans, and the top gets lower to the front
    lean = lambda p: (p[..., 1] * -0.35 + p[..., 2] - 0.545)
    nose = melt(0.03, rod((0, -0.4, 0.05), (0, 0.4, 0.05), 0.085), both(rod((0.05, -0.4, 0.0), (0.05, 0.4, 0.0), 0.08)))
    lenses = both(block((0.255, -0.20, 0.245), (0.40, 0.16, 0.225), 0.05))
    body = without(lambda p: np.maximum(case(p), lean(p)), 0.012, nose, lenses)
    surface(body, (-0.6, -0.3, -0.05), (0.6, 0.4, 0.6), 0.0125, "visor", 1)
    for side in (-1, 1):
        at = lambda x: side * x
        box((at(0.255), -0.105, 0.245), (0.385, 0.03, 0.21), "black", 0.01)
        for mat, size, y in (("orb red", (0.170, 0.05, 0.090), -0.118), ("glow red", (0.130, 0.05, 0.066), -0.132), ("glow core", (0.075, 0.05, 0.036), -0.146)):
            low, high = (-0.5, -0.3, 0.1), (0.5, 0.1, 0.4)
            surface(ball((at(0.255), y, 0.240), size), low, high, 0.008, mat)
        box((at(0.485), 0.10, 0.27), (0.06, 0.20, 0.22), "gunmetal", 0.02)
        tube([(at(0.49), 0.18, 0.27), (at(0.47), 0.36, 0.27), (at(0.28), 0.50, 0.27), (0, 0.53, 0.27)], 0.022, "strap")
        shapes.bolt((at(0.30), -0.165, 0.425), 0.020, "bronze")
    box((0, -0.165, 0.335), (0.15, 0.05, 0.055), "glow blue", 0.015)
    for i in range(5):
        box((0.11 * (i - 2), 0.10, 0.478), (0.05, 0.16, 0.03), "gunmetal", 0.008)


def computer_map():
    """A radar that fits into two hands: olive case, dark frame, a round screen with corners."""
    box((0, 0.02, 0.485), (1.0, 0.30, 0.97), "case", 0.06)
    box((0, -0.115, 0.50), (0.80, 0.08, 0.80), "gunmetal", 0.03)
    box((0, -0.150, 0.54), (0.62, 0.03, 0.62), "dark", 0.01)
    for x in (-0.355, 0.355):  # rails beside the screen
        box((x, -0.155, 0.54), (0.06, 0.05, 0.60), "plate", 0.012)
        for z in (0.36, 0.54, 0.72):
            box((x, -0.175, z), (0.075, 0.03, 0.05), "black", 0.008)
    box((0, -0.155, 0.875), (0.46, 0.05, 0.05), "bronze", 0.012)
    screen = shapes.lathe((0, 0), [(0, 0.292), (0.03, 0.280), (0.045, 0.22), (0.05, 0.0)], "glow screen", 8, 0.006)
    screen.matrix_world = M.Translation((0, -0.155, 0.54)) @ M.Rotation(math.pi, 4, "Z") @ M.Rotation(math.pi / 8, 4, "Y")
    lines = {(0, 0): (0.44, 0.030), (0.07, 0.11): (0.030, 0.24), (-0.14, -0.09): (0.030, 0.20), (-0.02, -0.185): (0.26, 0.030),
             (0.14, 0.05): (0.030, 0.12), (-0.13, 0.12): (0.15, 0.030), (0.12, -0.10): (0.14, 0.030)}
    for (x, z), (w, h) in lines.items():
        box((x, -0.203, 0.54 + z), (w, 0.022, h), "glow lines", 0.003)
    box((0, -0.212, 0.70), (0.085, 0.022, 0.045), "glow yellow", 0.006)
    box((0, -0.150, 0.135), (0.17, 0.10, 0.13), "glow red", 0.025)
    for x in (-0.24, 0.24):
        for z in (0.10, 0.165):
            box((x, -0.150, z), (0.16, 0.05, 0.035), "black", 0.008)
    for x in (-0.43, 0.43):
        for z in (0.07, 0.90):
            shapes.bolt((x, -0.135, z), 0.026)


# --- decoration
def dented(o, dents):
    """Pushes in what was turned on a lathe: turn, height, size and depth of each dent."""
    back = o.matrix_world.inverted()
    for v in o.data.vertices:
        p = o.matrix_world @ v.co
        r, a = math.hypot(p.x, p.y), math.atan2(p.y, p.x)
        push = 0.004 * math.sin(3 * a + 5 * p.z) + 0.003 * math.sin(7 * a - 9 * p.z)
        for turn, z, size, depth in dents:
            away = (a - math.radians(turn) + math.pi) % (2 * math.pi) - math.pi
            push += depth * math.exp(-((away * 0.47) ** 2 + (p.z - z) ** 2) / size ** 2)
        if r > 0.3:
            v.co = back @ V((p.x * (1 - push / r), p.y * (1 - push / r), p.z - 0.5 * push * (p.z > 1.2)))


def barrel_body(mat, dents):
    profile = [(0, 0.0), (0, 0.46), (0.02, 0.485), (0.05, 0.485), (0.07, 0.465)]
    z = 0.10
    for rib in (0.44, 0.87, 1.34):
        while z < rib - 0.07:
            profile.append((z, 0.465))
            z += 0.035
        if rib < 1:
            profile += [(rib - 0.05, 0.465), (rib - 0.02, 0.495), (rib + 0.02, 0.495), (rib + 0.05, 0.465)]
        z = rib + 0.075
    profile += [(1.29, 0.465), (1.31, 0.49), (1.345, 0.495), (1.36, 0.48), (1.36, 0.455), (1.25, 0.45), (1.25, 0.0)]
    dented(upright(profile, mat, n=96), dents)


def barrel():
    barrel_body("drum", [(-62, 0.68, 0.15, 0.075), (-125, 0.99, 0.09, 0.045), (20, 0.25, 0.13, 0.060), (120, 0.80, 0.16, 0.050), (-40, 1.36, 0.08, 0.022), (175, 1.1, 0.12, 0.035)])
    ooze = rough(block((0, 0, 1.245), (1.2, 1.2, 0.16), 0.02), 0.022, 9, 2)
    surface(lambda p: np.maximum(ooze(p), np.linalg.norm(p[..., :2], axis=-1) - 0.452), (-0.6, -0.6, 1.05), (0.6, 0.6, 1.4), 0.02, "glow slime")
    # some ran over the rim
    runs = []
    for turn, low, r in ((-52, 0.98, 0.028), (-44, 1.16, 0.022), (-61, 1.20, 0.018), (150, 1.05, 0.026)):
        x, y = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        runs += [rod((0.40 * x, 0.40 * y, 1.32), (0.475 * x, 0.475 * y, 1.365), r * 1.2), rod((0.475 * x, 0.475 * y, 1.365), (0.500 * x, 0.500 * y, 1.33), r * 1.2),
                 rod((0.500 * x, 0.500 * y, 1.33), (0.468 * x, 0.468 * y, 1.27), r), rod((0.468 * x, 0.468 * y, 1.27), (0.466 * x, 0.466 * y, low), r, r * 0.7), ball((0.468 * x, 0.468 * y, low), r * 1.15)]
    surface(melt(0.015, *runs), (-0.6, -0.6, 0.85), (0.6, 0.6, 1.45), 0.012, "glow slime")
    bubbles = [ball((x, y, 1.325), (r, r, r * 0.6)) for x, y, r in ((0.12, -0.18, 0.07), (-0.20, 0.05, 0.05), (0.22, 0.14, 0.045), (-0.08, -0.26, 0.04), (-0.1, 0.25, 0.06))]
    surface(melt(0.01, *bubbles), (-0.5, -0.5, 1.1), (0.5, 0.5, 1.5), 0.014, "glow foam")


def floor_lamp():
    upright([(0, 0), (0, 0.48), (0.04, 0.48), (0.08, 0.40), (0.16, 0.30), (0.24, 0.27)], "lamp gray", n=48)
    for z in (0.26, 0.36, 0.46):
        upright([(z, 0.24), (z + 0.01, 0.285), (z + 0.05, 0.285), (z + 0.06, 0.24)], "lamp gray", n=48)
    upright([(0.24, 0.225), (1.72, 0.225)], "lamp gray", n=48)
    upright([(1.70, 0.235), (1.70, 0.255), (1.74, 0.255), (1.74, 0.23)], "steel", n=48)
    upright([(1.72, 0.247), (1.77, 0.247)], "glow lemon", n=48)
    upright([(1.77, 0.245), (1.86, 0.245)], "glow bright", n=48)
    upright([(1.86, 0.247), (1.92, 0.247)], "glow lemon", n=48)
    upright([(1.90, 0.23), (1.90, 0.262), (1.95, 0.262), (2.0, 0.22), (2.02, 0.0)], "lamp black", n=48)


def candelabra():
    skulls("gold", [((0.27 * math.sin(a), -0.27 * math.cos(a), 0.0), 0.34, math.degrees(a), 0) for a in np.arange(5) * 2 * math.pi / 5], 0.045)
    upright([(0.0, 0.30), (0.12, 0.28), (0.24, 0.12), (0.34, 0.09)], "gold", n=32)
    twisted(0.30, 1.72, 0.10, "gold", 4)
    upright([(1.68, 0.07), (1.74, 0.15), (1.80, 0.15), (1.86, 0.07), (2.10, 0.06)], "gold", n=32)
    for x, z in ((-0.42, 2.0), (0, 2.12), (0.42, 2.0)):
        if x:
            tube([(0, 0, 1.78), (x * 0.5, 0, 1.66), (x, 0, 1.70), (x, 0, z)], 0.045, "gold")
        upright([(0, 0.04), (0.03, 0.12), (0.07, 0.15), (0.09, 0.15), (0.09, 0.0)], "gold", (x, 0), 28).location.z = z
        candle((x, 0, z + 0.09), 0.085, 0.27)


def one_candle():
    upright([(0, 0.0), (0, 0.32), (0.035, 0.34), (0.045, 0.41), (0.075, 0.42), (0.075, 0.39), (0.06, 0.30), (0.055, 0.0)], "lamp black", n=40)
    upright([(0.05, 0.235), (0.10, 0.225), (0.12, 0.19), (0.12, 0.0)], "wax", n=32)
    candle((0, 0, 0.08), 0.120, 0.76, 0.62)


def tech_pillar():
    """A fluted foot, and above it bright electronics behind thin bars."""
    upright([(0, 0.0), (0, 0.52), (0.13, 0.52), (0.18, 0.47), (0.18, 0.42), (1.00, 0.42), (1.00, 0.0)], "lamp black", n=48)
    for i in range(16):
        a = i * math.pi / 8
        upright([(0.18, 0.062), (0.98, 0.062)], "base", (0.415 * math.cos(a), 0.415 * math.sin(a)), 10)
    for z in (0.96, 1.05, 1.14):
        upright([(z, 0.44), (z + 0.01, 0.50), (z + 0.05, 0.50), (z + 0.06, 0.44)], "base", n=48)
    upright([(1.18, 0.0), (1.18, 0.47), (1.24, 0.45), (1.24, 0.0)], "lamp black", n=48)
    upright([(3.10, 0.0), (3.10, 0.45), (3.14, 0.52), (3.32, 0.52), (3.34, 0.48), (3.34, 0.0)], "lamp black", n=48)
    upright([(1.22, 0.36), (3.12, 0.36)], "black", n=32)
    for i in range(10):
        a = (i + 0.5) * math.pi / 5
        upright([(1.22, 0.022), (3.12, 0.022)], "gunmetal", (0.445 * math.cos(a), 0.445 * math.sin(a)), 8)
    # boards, chips and lamps
    random = np.random.default_rng(4)
    for i in range(560):
        a, z = random.uniform(0, 2 * math.pi), random.uniform(1.30, 3.04)
        wide, high = [(0.022, 0.26), (0.10, 0.022), (0.05, 0.05), (0.022, 0.14), (0.07, 0.10)][random.integers(5)]
        look = random.choice(["glow pale", "box white", "dark", "brass", "steel"], p=[0.30, 0.03, 0.35, 0.08, 0.24])
        o = box((0, 0, 0), (wide, 0.05, high), str(look), 0)
        o.matrix_world = M.Rotation(a, 4, "Z") @ M.Translation((0, -0.365 - random.uniform(0, 0.012), z))


def tall_torch(fire):
    def build():
        ring = [((r * math.sin(a), -r * math.cos(a), z), size, math.degrees(a), 0) for r, z, size, turn in ((0.36, 0.0, 0.32, 0), (0.17, 0.21, 0.29, 0.5)) for a in (np.arange(6) + turn) * math.pi / 3]
        skulls("copper", ring, 0.05)
        upright([(0, 0.40), (0.14, 0.34), (0.26, 0.20), (0.46, 0.13), (0.56, 0.075)], "copper", n=32)
        twisted(0.28, 2.02, 0.075, "iron", 6)
        upright([(1.98, 0.06), (2.02, 0.13), (2.07, 0.13), (2.12, 0.07)], "iron", n=28)
        # a basket that holds the fire
        for i in range(6):
            x, y = math.cos(i * math.pi / 3), math.sin(i * math.pi / 3)
            tube([(x * 0.06, y * 0.06, 2.08), (x * 0.27, y * 0.27, 2.12), (x * 0.28, y * 0.28, 2.36), (x * 0.17, y * 0.17, 2.56)], 0.028, "iron", 8)
        shapes.torus((0, 0, 2.30), 0.262, 0.026, "iron", "Z")
        flame((0, 0, 2.08), 0.58, 1.52, fire, 2, 9)

    return build


def remains():
    """What is left of somebody, in a pool."""
    random = np.random.default_rng(11)
    pool = [ball((x, y, 0), (r, r * 0.8, 0.035)) for x, y, r in ((0, 0, 0.60), (0.48, 0.08, 0.36), (-0.52, -0.05, 0.36), (0.12, -0.26, 0.34), (-0.2, 0.24, 0.34), (0.80, 0, 0.13), (-0.86, 0.06, 0.12))]
    surface(melt(0.03, *pool), (-1.1, -0.8, -0.02), (1.1, 0.8, 0.2), 0.02, "blood")
    lumps = [ball((random.normal() * 0.34, random.normal() * 0.17, 0.05), random.uniform(0.06, 0.15, 3) * (1, 1, 0.8)) for _ in range(16)]
    surface(above_ground(rough(melt(0.05, *lumps), 0.012, 16, 5)), (-1.1, -0.8, -0.1), (1.1, 0.8, 0.4), 0.02, "flesh")
    for i in range(3):
        points = [(0.10 * k - 0.5 + 0.2 * i, 0.12 * math.sin(k * 1.9 + i * 2) - 0.12 + 0.12 * i, 0.09 + 0.04 * math.cos(k * 1.3 + i)) for k in range(9)]
        tube(points, 0.035, "flesh", 10)
    for x, y, turn in ((-0.30, -0.16, 20), (-0.18, -0.20, 28), (-0.06, -0.21, 36), (0.42, 0.05, -35)):
        o = tube([(-0.14, 0, 0.06), (-0.07, 0, 0.17), (0.05, 0, 0.18), (0.13, 0, 0.08)], 0.019, "old bone", 8)
        o.matrix_world = M.Translation((x, y, 0)) @ M.Rotation(math.radians(turn + 60), 4, "Z")


# --- more decoration
def short_torch(fire):
    def build():
        upright([(0, 0), (0, 0.17), (0.06, 0.17), (0.09, 0.115), (1.55, 0.095), (1.58, 0.125), (1.66, 0.125), (1.66, 0)], "post", n=20)
        flame((0, 0, 1.22), 0.78, 1.62, fire, 4, 9)

    return build


def column(high, mat, top=None):
    """Marble with carved bands, `high` for a width of 2."""

    def build():
        zs = np.array([0, 0.05, 0.16, 0.30, 0.42, 0.50, 0.58, high - 0.95, high - 0.62, high - 0.52, high - 0.40, high - 0.30, high - 0.16, high - 0.12, high])
        rs = np.array([0.82, 0.88, 0.90, 0.88, 0.80, 0.82, 0.72, 0.72, 0.73, 0.77, 0.74, 0.78, 0.94, 1.0, 1.0])

        def far(p):
            z, a = p[..., 2], np.arctan2(p[..., 1], p[..., 0])
            r = np.interp(z, zs, rs)
            for low, up, n in ((0.10, 0.34, 26), (high - 0.95, high - 0.63, 26)):
                inside = np.clip(np.minimum(z - low, up - z) / 0.03, 0, 1)
                r = r - 0.045 * inside * np.clip(3 * np.sin(a * n / 2) * np.sin((z - low) / (up - low) * 3 * math.pi) + 0.5, 0, 1)
            return np.maximum((np.hypot(p[..., 0], p[..., 1]) - r) * 0.8, np.abs(z - high / 2) - high / 2)

        random = np.random.default_rng(int(high * 100))
        chips = []
        for i in range(15):
            a, z = i * 2.4 + random.uniform(-0.4, 0.4), [high - 0.02, 0.28, high - 0.08][i % 3]
            r = np.interp(z, zs, rs) + 0.05
            chips.append(ball((r * math.cos(a), r * math.sin(a), z + 0.03), random.uniform(0.06, 0.15, 3)))
        whole = far
        far = rough(without(whole, 0.012, lambda p: np.min([chip(p) for chip in chips], 0)), 0.006, 14, 3)
        surface(rough(far, 0.008, 4, 6), (-1.1, -1.1, -0.1), (1.1, 1.1, high + 0.1), 0.020, mat, 0)
        if top:
            top(high)

    return build


def heart(z):
    lump = melt(0.07, ball((-0.10, 0, 0.17), (0.20, 0.17, 0.20)), ball((0.12, 0, 0.19), (0.17, 0.16, 0.18)), rod((0.02, 0, 0.12), (0.05, 0, -0.02), 0.16, 0.12))
    pipes = [rod((0.10, 0, 0.32), (0.17, 0.02, 0.46), 0.055, 0.05), rod((-0.05, 0.03, 0.30), (-0.03, 0.06, 0.42), 0.045)]
    surface(moved(rough(melt(0.03, lump, *pipes), 0.010, 14, 2), (0, 0, z)), (-0.5, -0.5, z - 0.1), (0.5, 0.5, z + 0.7), 0.022, "flesh")
    pool = [ball((0, 0, z), (0.45, 0.42, 0.03)), ball((0.35, -0.42, z), (0.3, 0.28, 0.03)), ball((-0.3, 0.1, z), (0.3, 0.25, 0.03))]
    runs = [rod((0.55, -0.85, z), (0.55, -0.84, z - 0.12), 0.05), rod((0.50, -0.70, z - 0.12), (0.47, -0.62, z - 0.45), 0.05, 0.03), rod((0.42, -0.62, z - 0.45), (0.40, -0.62, z - 0.75), 0.035, 0.02)]
    surface(melt(0.05, *pool, *runs), (-1, -1.1, z - 0.9), (1, 0.6, z + 0.1), 0.028, "flesh")


def skull_on_top(z):
    o = skull("warm bone", 0.020)
    o.matrix_world = M.Translation((0, 0.02, z)) @ M.Scale(0.70, 4)


def burnt_tree():
    # places in pixels of the original, 70 high
    at = lambda x, z, y=0.0: ((x - 25.5) / 70, y / 70, z / 70)
    thick = lambda *r: [n / 70 for n in r]
    wood = [bent_rods([at(27, -1), at(27, 12), at(28, 25), at(30, 38), at(31, 50), at(31, 57)], thick(8.5, 7.8, 7.0, 7.2, 7.2, 5.5), 0.03)]
    roots = [((22, 8, 0), (12, 3.5, -1), (1, 3, 0)), ((32, 8, 0), (40, 4, -1), (49, 2, 0)), ((28, 5, -4), (30, 3, -12), (34, 0, -17)), ((26, 5, 4), (22, 3, 12), (18, 0, 17)), ((24, 5, -4), (18, 3, -10), (13, 0, -14))]
    wood += [bent_rods([at(x, z, y) for x, z, y in root], thick(3.8, 2.2, 0.9), 0.02) for root in roots]
    limbs = [((26, 54, 0), (18, 60, 1), (11, 59, -1)), ((25, 55, 0), (21.5, 61, -2), (21, 66, -1)), ((31, 57, 0), (32, 62, 2), (31, 67, 1)), ((36, 53, 0), (41, 60, 0), (43.5, 69, 1)),
             ((37, 52, 0), (44, 58, -2), (49, 63, -1)), ((35, 45, 0), (42, 50, 1), (50, 51, 0)), ((30, 52, 4), (28, 58, 11), (31, 65, 15)), ((30, 50, -4), (26, 55, -11), (22, 60, -15))]
    wood += [bent_rods([at(x, z, y) for x, z, y in limb], thick(4.0, 2.6, 1.3), 0.015) for limb in limbs]
    tree = melt(0.018, *wood)
    ribbed = lambda p: tree(p) + 0.011 * np.sin(np.arctan2(p[..., 1], p[..., 0] - 0.05) * 9 + p[..., 2] * 7)
    o = surface(rough(ribbed, 0.012, 13, 1), (-0.5, -0.45, -0.04), (0.5, 0.45, 1.05), 0.0125, "burnt bark", 1)
    random = np.random.default_rng(3)
    for limb in limbs:
        middle, end = (V(at(x, z, y)) for x, z, y in limb[1:])
        twigs(end - (end - middle) * 0.25, end - middle, 0.10, 0.014, "burnt bark", random, 1)
    # where the bark is gone: narrow at the top, and it covers the foot
    def bare(x, y, z):
        px, pz = x * 70 + 25.5, z * 70
        ragged = 1.5 * math.sin(pz * 0.9) + 1.2 * math.sin(pz * 2.3 + 1)
        return y < 0.05 and pz < 39 + ragged and px > np.interp(pz, [0, 6, 14, 26, 32, 39], [27, 24, 23, 23.5, 26, 30]) + ragged

    paint(o, heartwood=bare)


def twisted_tree():
    # up on the right, over, down, to the left, and back up over itself; places in pixels of the original, 124 high
    at = lambda x, z, y=0.0: ((x - 62) / 124, y / 124, z / 124)
    thick = lambda *r: [n / 124 for n in r]
    trunk = [at(98, -2), at(99, 20), at(96, 42), at(88, 60), at(74, 73), at(60, 64, -1), at(49, 51, -2), at(38, 48, -2), at(24, 57, -1), at(11, 67), at(12, 79, 2), at(28, 85, 3), at(50, 89, 2), at(65, 97), at(71, 104)]
    root = [at(90, 12, -3), at(64, 13, -6), at(51, 19, -6), at(41, 27, -4), at(31, 28), at(19, 20, 1), at(9, 19), at(3, 7)]
    wood = [bent_rods(trunk, thick(19, 16, 14.5, 14, 12.5, 12, 12, 11, 9.5, 8.5, 7.5, 6.3, 5.6, 4.6, 3.0), 0.05), bent_rods(root, thick(13, 9.5, 8, 6.5, 5.5, 5, 3.6, 2.0), 0.03),
            bent_rods([at(23, 22), at(25, 13, -2), at(22, 3, -3)], thick(4, 2.8, 1.8), 0.02), bent_rods([at(10, 19), at(12, 11, 3), at(9, 3, 4)], thick(3, 2.2, 1.6), 0.02)]
    # folds of roots around the foot
    for i, far in enumerate((25, 30, 24, 31, 26, 28, 24, 30, 26)):
        a = i * 0.7 + 0.2
        x, y = math.cos(a), math.sin(a)
        wood.append(bent_rods([at(98 + 9 * x, 24, 9 * y), at(98 + 0.72 * far * x, 9, 0.72 * far * y), at(98 + far * x, 0, far * y)], thick(6.5, 5.0, 2.4), 0.02))
    tree = melt(0.035, *wood)
    scales = lambda p: tree(p) - 0.009 * np.abs(np.sin(p[..., 0] * 62 + 2 * np.sin(p[..., 2] * 20)) * np.sin(p[..., 2] * 58 + 2 * np.sin(p[..., 0] * 17)) * np.cos(p[..., 1] * 40)) ** 0.7
    surface(rough(scales, 0.007, 26, 7), (-0.6, -0.42, -0.06), (0.66, 0.42, 0.95), 0.0105, "bark", 0)
    random = np.random.default_rng(12)
    ends = [((69, 102), (-0.9, 0, 0.5), 30, 2.4), ((71, 103), (0.2, 0, 1), 16, 2.4), ((70, 101), (1, 0, 0.5), 32, 2.2), ((54, 91), (-0.8, 0.2, 0.7), 26, 2.2), ((32, 87), (-0.3, -0.2, 1), 16, 1.6),
            ((11, 80), (-0.4, 0, 0.9), 18, 2.0), ((8, 65), (-0.8, 0, -0.5), 9, 1.6), ((52, 44), (0.2, -0.1, -1), 15, 1.8), ((20, 52), (-0.3, 0, -1), 13, 1.6), ((102, 58), (0.9, 0, 0.5), 20, 1.8),
            ((108, 42), (1, 0, 0.3), 12, 1.6), ((4, 10), (-0.7, 0, -0.6), 6, 1.2), ((62, 95), (0.2, 0.9, 0.7), 24, 1.9), ((62, 95), (0.1, -0.9, 0.6), 22, 1.8)]
    for i, (place, way, length, r) in enumerate(ends):
        twigs(at(*place), way, length / 124, r / 124, "burnt bark" if i in (2, 9, 10) else "bark", random, 2)


def spikes(mat, places, seed):
    def build():
        cones = [rod((x, y, 0), (x + dx, y + dy, z), r, 0.004) for x, y, r, dx, dy, z in places]
        rock = melt(0.022, *cones)
        ridge = lambda t: 1 - np.abs(np.sin(t))

        def furrowed(p):
            a = np.arctan2(p[..., 1], p[..., 0])
            return rock(p) - 0.020 * ridge(a * 9 + 2.0 * np.sin(p[..., 2] * 7 + seed)) - 0.012 * ridge(p[..., 0] * 40 + p[..., 1] * 31 + 3 * np.sin(p[..., 2] * 12))

        jagged = rough(furrowed, 0.007, 30, seed)
        surface(lambda p: np.maximum(jagged(p) + 0.012, -p[..., 2]), (-0.75, -0.7, -0.05), (0.75, 0.7, 1.08), 0.013, mat, 0)

    return build


BROWN_SPIKES = [(0, 0, 0.21, 0.04, 0, 1.0), (-0.13, -0.02, 0.11, -0.02, 0, 0.62), (0.16, 0.04, 0.10, 0.03, 0, 0.42), (-0.30, 0, 0.095, -0.17, 0, 0.48), (0.32, 0.02, 0.09, 0.15, 0, 0.44),
                (0, -0.26, 0.13, 0.02, -0.12, 0.42), (0.05, 0.28, 0.13, 0, 0.12, 0.44), (-0.20, 0.22, 0.10, -0.08, 0.08, 0.30), (0.24, -0.20, 0.10, 0.06, -0.06, 0.28), (-0.22, -0.22, 0.09, -0.06, -0.05, 0.24)]
GRAY_SPIKES = [(0, 0, 0.23, 0.02, 0, 1.0), (-0.13, -0.03, 0.13, -0.02, 0, 0.55), (0.12, 0.05, 0.13, 0.03, 0.02, 0.36), (0.02, -0.14, 0.12, 0.01, -0.03, 0.40), (-0.02, 0.15, 0.13, -0.02, 0.03, 0.46)]


def evil_eye():
    """An eye in a woven frame, and a candle under it; one pixel of the original is one here."""
    at = lambda x, z, y=0.0: (x - 24, y, z)
    frame = lambda x, z, y=0.0: at(x, 59.5 - (59.5 - z) * 0.85, y)
    vines = [
        ([(1, 57), (6, 53), (9, 48), (7, 38), (7, 27), (10, 19), (13, 13), (6, 10)], 1.5),
        ([(7, 59), (7, 52), (6, 42), (9, 33), (6, 24), (9, 14), (12, 9)], 1.2),
        ([(8, 50), (16, 53), (26, 52), (34, 47), (39, 39), (46, 31)], 1.7),
        ([(12, 49), (20, 50), (30, 45), (37, 42), (42, 33), (39, 27)], 1.2),
        ([(46, 31), (39, 24), (32, 16), (24, 12), (15, 13), (8, 15)], 1.7),
        ([(40, 36), (38, 22), (28, 14), (18, 16), (11, 12)], 1.2),
        ([(10, 47), (20, 43), (30, 38), (45, 32)], 1.4),
        ([(10, 16), (20, 19), (31, 25), (45, 30)], 1.4),
    ]
    for i, (points, r) in enumerate(vines):
        fine = [V(frame(*p, y=1.7 * math.sin(k * 2.2 + i))) for k, p in enumerate(points)]
        tube([tuple(p) for p in fine], 0.9 * r, "vine", 8)
    c = at(21, 35.5)
    lids = melt(1.0, *[ball((c[0], c[1], c[2] + s * 0.4), (12.2, 5.6, 7.4)) for s in (-1, 1)])
    slit = lambda p: np.maximum(ball((c[0], c[1], c[2] - 6.0), (12.6, 30, 10.9))(p), ball((c[0], c[1], c[2] + 6.0), (12.6, 30, 10.9))(p))
    lids = without(rough(lids, 0.25, 0.9, 3), 0.5, slit)
    surface(lids, (c[0] - 14, -8, c[2] - 10), (c[0] + 14, 8, c[2] + 10), 0.38, "eyelid", 1)
    surface(ball(c, (9.8, 4.8, 5.4)), (c[0] - 10, -6, c[2] - 6), (c[0] + 10, 6, c[2] + 6), 0.4, "eyeball")
    for side in (-1, 1):  # it looks to both sides
        for look, r, y in (("glow yellow", (5.0, 1.0, 4.0), 4.3), ("glow orange", (3.6, 0.9, 2.9), 4.75), ("orb black", (1.3, 0.8, 2.9), 5.25)):
            surface(ball((c[0] + 1, side * y, c[2] + 0.6), r), (c[0] - 6, -8, c[2] - 6), (c[0] + 8, 8, c[2] + 7), 0.28, look)
    # the candle
    upright([(0, 0), (0, 5.0), (0.6, 5.6), (1.2, 7.4), (1.6, 7.4), (1.0, 5.0), (0.9, 0)], "lamp black", (-2, 0), 28)
    candle((-2, 0, 1.0), 2.1, 8.0)


def burning_skulls():
    places = [((0.0, -0.20, 0.56), 0.42, 0, 8), ((-0.30, 0.08, 0.60), 0.42, -75, 8), ((0.30, 0.08, 0.60), 0.42, 75, 8), ((0.02, 0.24, 0.56), 0.40, 180, 8)]
    for at, size, turn, nod in places:
        o = skull("ember bone", 0.026)
        o.matrix_world = M.Translation(at) @ M.Rotation(math.radians(turn), 4, "Z") @ M.Rotation(math.radians(nod), 4, "X") @ M.Scale(size, 4)
    # they grow out of one burning lump
    lump = melt(0.10, ball((0, 0.02, 0.60), (0.40, 0.27, 0.17)), both(ball((0.27, 0.06, 0.66), (0.17, 0.20, 0.17))), ball((0, -0.12, 0.60), (0.19, 0.16, 0.17)))
    surface(rough(lump, 0.022, 13, 4), (-0.6, -0.5, 0.3), (0.6, 0.5, 1.0), 0.018, "ember bone", 1)
    # the fire hangs down from them
    for (x, y), wide, high, seed in (((0, 0), 0.62, 0.86, 3), ((-0.24, 0.04), 0.36, 0.52, 5), ((0.24, 0.04), 0.36, 0.60, 6), ((0.02, -0.18), 0.32, 0.50, 7)):
        o = flame((x, y, 0.72), wide, high, ["dark red", "dark orange", "orange", "yellow"], seed, 0)
        o.rotation_euler = (math.pi, 0, 0)


def burning_drum():
    barrel_body("burnt drum", [(-60, 0.62, 0.15, 0.055), (-115, 0.24, 0.12, 0.040), (-100, 1.36, 0.10, 0.035), (15, 0.98, 0.12, 0.035), (90, 0.66, 0.17, 0.060), (165, 1.36, 0.10, 0.040), (200, 0.3, 0.13, 0.045)])
    upright([(1.10, 0.44), (1.10, 0.0)], "glow orange", n=32)
    # the fire shows where the wall has burnt through
    random = np.random.default_rng(6)
    for i in range(11):
        a = math.radians(i * 360 / 11 + random.uniform(-9, 9))
        at = V((math.sin(a), -math.cos(a), 0)) * 0.452 + V((0, 0, 1.06 + random.uniform(-0.05, 0.05)))
        hole = [ball((random.normal() * 0.028, 0, random.normal() * 0.011), (random.uniform(0.018, 0.050), 0.026, random.uniform(0.010, 0.024))) for _ in range(4)]
        o = surface(melt(0.006, *hole), (-0.18, -0.05, -0.09), (0.18, 0.05, 0.09), 0.006, "glow ember")
        o.matrix_world = M.Translation(at) @ M.Rotation(a, 4, "Z")
    fire = ["white", "yellow", "yellow", "orange", "dark orange"]
    tongues = [(0, 0, 0.62, 1.10), (-0.24, -0.08, 0.44, 0.70), (0.20, -0.06, 0.46, 1.00), (-0.08, -0.24, 0.46, 0.80), (0.12, -0.24, 0.40, 0.92),
               (-0.10, 0.22, 0.44, 0.84), (0.15, 0.22, 0.42, 0.98), (-0.30, 0.10, 0.34, 0.58), (0.02, -0.10, 0.38, 1.30)]
    for i, (x, y, wide, high) in enumerate(tongues):
        flame((x, y, 1.06), wide, high * 1.12, fire, i, 3 if i in (0, 8) else 0, 0.42, (0.43, 1.34))


def black_bag():
    box((0, 0, 0.235), (1.0, 0.42, 0.47), "bag", 0.045)
    # the lid, and the flap that comes down over the front
    shapes.loft([[(x * w, y, z) for x, y in ((-1, -0.215 * d), (1, -0.215 * d), (1, 0.215 * d), (-1, 0.215 * d))] for z, w, d in ((0.44, 0.50, 1.04), (0.60, 0.47, 0.94), (0.68, 0.40, 0.66))], "bag light", 0.03)
    flap = shapes.mesh("flap", [(x, y, z) for y in (-0.255, -0.205) for x, z in ((-0.49, 0.50), (0.49, 0.50), (0.44, 0.36), (0.33, 0.24), (-0.33, 0.24), (-0.44, 0.36))],
                       [tuple(range(6)), tuple(range(11, 5, -1)), *[(i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6) for i in range(6)]])
    finish(flap, "bag light", 0.014)
    for w, h in ((0.055, 0.21), (0.20, 0.065)):
        box((0, -0.262 - w / 50, 0.41), (w, 0.03, h), "cross red", 0.004)
        box((0, 0, 0.683 + w / 50), (w, h * 1.1, 0.02), "cross red", 0.004)
    for x in (-0.24, 0.24):
        box((x, -0.235, 0.17), (0.085, 0.05, 0.36), "bag light", 0.012)
        box((x, -0.268, 0.30), (0.10, 0.03, 0.085), "steel", 0.012)
        box((x, -0.285, 0.30), (0.05, 0.02, 0.04), "bag", 0.006)


def mound(wide, high, seed):
    """Soil and remains at the foot of a pole."""
    random = np.random.default_rng(seed)
    lumps = [ball((0, 0, 0), (wide * 0.55, wide * 0.5, high))]
    lumps += [ball((random.normal() * wide * 0.42, random.normal() * wide * 0.36, 0.01), random.uniform(0.10, 0.24, 3) * wide * (1, 1, 0.45)) for _ in range(22)]
    heap = rough(melt(0.04 * wide, *lumps), 0.014 * wide, 9 / wide, seed)
    o = surface(lambda p: np.maximum(heap(p), -p[..., 2]), (-1.5 * wide, -1.5 * wide, -0.05), (1.5 * wide, 1.5 * wide, 2.2 * high + 0.1), wide / 34, "soil", 1)
    paint(o, flesh=lambda x, y, z: math.sin(11 * x / wide + 3 * math.sin(7 * y / wide)) + math.sin(13 * y / wide + 2) > 0.45)


def skulls_on_pole():
    mound(0.53, 0.10, 4)
    branch([(0, 0, 0), (0.01, 0, 0.6), (-0.01, 0, 1.25), (0.01, 0, 1.70), (0.02, 0, 1.86)], [0.045, 0.045, 0.04, 0.03, 0.004], "blood", 10)
    for z, x, turn, nod in ((0.20, 0.02, 12, 6), (0.52, 0.0, -30, -5), (0.80, -0.04, 24, 10), (1.10, 0.04, -14, -8), (1.44, 0.0, 4, 0)):
        o = skull("raw bone", 0.024)
        o.matrix_world = M.Translation((x, 0, z)) @ M.Rotation(math.radians(turn), 4, "Z") @ M.Rotation(math.radians(nod), 4, "X") @ M.Scale(0.38, 4)


def skull_on_stake():
    mound(0.60, 0.10, 9)
    branch([(0.01, 0, 0), (-0.01, 0, 0.5), (0.01, 0, 1.0), (0, 0, 1.40)], [0.042, 0.042, 0.052, 0.05], "blood", 10)
    drops = [rod((x, y, 1.24), (x * 1.1, y * 1.1, z), 0.035, 0.018) for x, y, z in ((0.05, -0.03, 0.92), (-0.045, 0.02, 1.02), (0.0, 0.05, 0.86), (-0.02, -0.05, 1.05))]
    surface(melt(0.04, *drops), (-0.3, -0.3, 0.7), (0.3, 0.3, 1.4), 0.014, "flesh")
    o = skull("raw bone", 0.018)
    o.matrix_world = M.Translation((0, 0, 1.20)) @ M.Scale(0.38, 4)


def skulls_and_candles():
    mound(0.62, 0.12, 6)
    rings = [(6, 0.42, 0.04), (5, 0.27, 0.27)]
    places = []
    for n, r, z in rings:
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (n == 5)) / n
            places.append(((r * math.sin(a), -r * math.cos(a), z), 0.34, math.degrees(a), 6))
    skulls("raw bone", places, 0.03)
    # it glows between them
    for i in range(5):
        a = 2 * math.pi * i / 5 + 0.6
        flame((0.17 * math.sin(a), -0.17 * math.cos(a), 0.06), 0.26, 0.50, ["yellow", "orange", "dark orange", "dark red"], i, 0)
    # three that look down from a stake above the fire
    branch([(0, 0, 0.1), (0, 0, 0.95)], [0.05, 0.04], "blood", 10)
    for a in (0, 120, 240):
        t = math.radians(a)
        o = skull("old bone", 0.024)
        o.matrix_world = M.Translation((0.19 * math.sin(t), -0.19 * math.cos(t), 0.80)) @ M.Rotation(t, 4, "Z") @ M.Rotation(math.radians(8), 4, "X") @ M.Scale(0.36, 4)
    flame((0, 0, 0.50), 0.30, 0.42, ["yellow", "orange", "dark orange"], 3, 0)
    for i in range(5):
        a = 2 * math.pi * i / 5 + 0.3
        candle((0.52 * math.sin(a), -0.52 * math.cos(a), 0.10 + 0.07 * (i % 2)), 0.040, 0.26)


def pool(half, seed, mat="blood", flat=0.03):
    """A puddle, twice `half` wide."""
    random = np.random.default_rng(seed)
    spots = [ball((0, 0, 0), (0.62 * half, 0.46 * half, flat))]
    for i in range(9):
        a = i * 0.7 + random.uniform(0, 0.4)
        r = random.uniform(0.16, 0.34) * half
        spots.append(ball((math.cos(a) * (half - r), math.sin(a) * (0.68 * half - r), 0), (r, r * 0.8, flat)))
    surface(melt(0.03, *spots), (-1.1 * half, -half, -0.01), (1.1 * half, half, 0.1), half / 45, mat)


def guts():
    pool(0.62, 3)
    random = np.random.default_rng(5)
    for mat, seed in (("flesh", 0), ("old bone", 1)):
        lumps = [ball((random.normal() * 0.20, random.normal() * 0.13, 0.03), random.uniform(0.04, 0.10, 3) * (1.2, 1, 0.8)) for _ in range(11 if seed == 0 else 5)]
        surface(above_ground(rough(melt(0.04, *lumps), 0.012, 18, seed)), (-0.8, -0.6, -0.08), (0.8, 0.6, 0.3), 0.014, mat)
    for i in range(3):
        points = [(0.11 * k - 0.45 + 0.06 * i, 0.09 * math.sin(k * 1.8 + i * 2) - 0.12 + 0.12 * i, 0.07 + 0.03 * math.cos(k * 1.3 + i)) for k in range(9)]
        tube(points, 0.030, "flesh", 10)


def brain():
    """It lies in a pool, with the spine still on it."""
    pool(0.52, 8)
    at = [(-0.44 + 0.062 * i, 0.04 * math.sin(i * 0.8), 0.050 + 0.0006 * i * i) for i in range(10)]
    bones = [rod(a, b, 0.024) for a, b in zip(at, at[1:])]
    for x, y, z in at:
        bones += [ball((x, y, z), (0.021, 0.055, 0.042)), rod((x, y, z), (x - 0.02, y, z + 0.066), 0.015, 0.007)]
    surface(melt(0.012, *bones), (-0.6, -0.2, -0.05), (0.3, 0.2, 0.25), 0.0085, "flesh", 1)
    lobes = melt(0.012, ball((0.22, -0.070, 0.13), (0.150, 0.080, 0.115)), ball((0.22, 0.070, 0.13), (0.150, 0.080, 0.115)), ball((0.10, 0, 0.09), (0.05, 0.07, 0.05)))
    # its furrows wind
    furrows = lambda p: lobes(p) + 0.011 * np.abs(np.sin(p[..., 0] * 46 + 2.4 * np.sin(p[..., 2] * 40) + 2.0 * np.sin(p[..., 1] * 37))) ** 0.5
    surface(furrows, (0.0, -0.2, -0.02), (0.42, 0.2, 0.28), 0.0065, "brain", 1)


def tech_lamp(high, head=1.0):
    """A lamp of Doom II, `high` for a width of 1; the `head` is wider than usual."""

    def build():
        neck = high - 0.80
        upright([(0, 0), (0, 0.48), (0.05, 0.50), (0.14, 0.42), (0.22, 0.26), (0.28, 0.24)], "lamp brass", n=40)
        for z in (0.26, 0.38, 0.50):
            upright([(z, 0.22), (z + 0.01, 0.30), (z + 0.07, 0.30), (z + 0.08, 0.22)], "lamp brass", n=40)
        upright([(0.26, 0.25), (neck * 0.45, 0.25), (neck * 0.45 + 0.03, 0.29), (neck * 0.45 + 0.09, 0.29), (neck * 0.45 + 0.12, 0.25), (neck - 0.12, 0.25)], "lamp brass", n=40)
        for i in range(4):
            a = i * math.pi / 2 + math.pi / 4
            x, y = math.cos(a), math.sin(a)
            tube([(x * 0.24, y * 0.24, 0.62), (x * 0.36, y * 0.36, 0.66), (x * 0.36, y * 0.36, neck * 0.42), (x * 0.24, y * 0.24, neck * 0.45)], 0.035, "lamp black", 8)
            upright([(neck, 0.030), (high - 0.06, 0.030)], "lamp black", (x * 0.305 * head, y * 0.305 * head), 10)
        upright([(neck * 0.72, 0.262), (neck * 0.72 + 0.03, 0.262)], "glow blue", n=40)
        upright([(neck - 0.14, 0.24), (neck - 0.08, 0.34 * head), (neck, 0.34 * head), (neck + 0.02, 0.28 * head), (neck + 0.02, 0)], "lamp black", n=40)
        upright([(neck + 0.01, 0.285 * head), (high - 0.07, 0.285 * head)], "glow lamp", n=40)
        upright([(high - 0.08, 0), (high - 0.08, 0.34 * head), (high - 0.03, 0.34 * head), (high, 0.26 * head), (high, 0)], "lamp black", n=40)

    return build


RED_FIRE = ["yellow", "orange", "red", "dark red", "red", "dark red", "dark red"]
BLUE_FIRE = ["blue white", "blue", "blue", "dark blue", "blue", "dark blue", "dark blue"]
GREEN_FIRE = ["green white", "green", "green", "dark green", "green", "dark green", "dark green"]

def above_ground(solid):
    return lambda p: np.maximum(solid(p), -p[..., 2])


def higher(build, times):
    """The same, stretched upwards."""

    def stretched():
        build()
        shapes.freeze()
        bpy.context.view_layer.update()
        for o in [o for o in bpy.data.objects if o.type == "MESH" and not o.hide_render]:
            o.matrix_world = M.Diagonal((1, 1, times, 1)) @ o.matrix_world

    return stretched


# sprite: what builds it, how wide or (negative) high it is in map units, and how far above the ground
PROPS = {
    "BSKU": (skull_key("blue"), -16, 2), "YSKU": (skull_key("yellow"), -16, 2), "RSKU": (skull_key("red"), -16, 2),
    "SOUL": (face_orb("orb", "orb black", "glow white"), 25, 14), "PINV": (face_orb("orb green", "orb black", "glow red", True), 25, 0),
    "MEGA": (face_orb("tan orb", "dark", "glow yellow", True), 25, 7), "PINS": (eye_orb, 25, 14), "PSTR": (black_bag, 28, 0), "SUIT": (suit, -47, 4),
    "PVIS": (goggles, 28, 0), "PMAP": (computer_map, 26, 0),
    "BAR1": (barrel, 23, 0), "COLU": (floor_lamp, -48, 0), "CBRA": (candelabra, -61, 0), "CAND": (one_candle, 16, 0), "ELEC": (tech_pillar, -128, 0),
    "TRED": (tall_torch(RED_FIRE), -96, 0), "TBLU": (tall_torch(BLUE_FIRE), -96, 0), "TGRN": (tall_torch(GREEN_FIRE), -96, 0),
    "SMRT": (short_torch(RED_FIRE), -68, 0), "SMBT": (short_torch(BLUE_FIRE), -68, 0), "SMGT": (short_torch(GREEN_FIRE), -68, 0),
    "COL1": (column(3.03, "green marble"), 35, 0), "COL2": (column(2.29, "green marble"), 35, 0), "COL3": (column(3.03, "red marble"), 35, 0),
    "COL4": (column(2.29, "red marble"), 35, 0), "COL5": (column(2.23, "green marble", heart), 35, 0), "COL6": (column(2.25, "red marble", skull_on_top), 35, 0),
    "TRE1": (burnt_tree, -70, 0), "TRE2": (twisted_tree, 124, 0), "SMIT": (spikes("brown rock", BROWN_SPIKES, 2), -47, 0), "SMT2": (spikes("gray rock", GRAY_SPIKES, 5), -47, 0),
    "CEYE": (evil_eye, -60, 0), "FSKU": (burning_skulls, 32, 14), "FCAN": (burning_drum, -54, 0),
    "POL2": (skulls_on_pole, -67, 0), "POL3": (skulls_and_candles, 41, 0), "POL4": (skull_on_stake, -56, 0), "POL5": (higher(remains, 1.65), 55, 0),
    "TLMP": (tech_lamp(3.48, 1.42), -80, 0), "TLP2": (tech_lamp(2.86), -60, 0),
    "POB1": (higher(guts, 1.5), 41, 0), "POB2": (lambda: pool(0.5, 14), 32, 0), "BRS1": (brain, 29, 0),
    **bodies.BODIES,
}


SOOT = {"FCAN": (0.42, 0.66), "TRED": (0.58, 0.68), "TBLU": (0.58, 0.68), "TGRN": (0.58, 0.68), "SMRT": (0.10, 0.42), "SMBT": (0.10, 0.42), "SMGT": (0.10, 0.42), "CAND": (0.62, 0.72)}
WEAR = {**{name: 1.4 for name in ("TRED", "TBLU", "TGRN", "SMRT", "SMBT", "SMGT", "TLMP", "TLP2", "BSKU", "YSKU", "RSKU")}, "COLU": 0.45, "ELEC": 0.6, "CAND": 0.3, "COL3": 0.75, "COL4": 0.75, "COL6": 0.75, "TRE1": 0.6, "TRE2": 0.6, "SMIT": 0.5, "SMT2": 0.5}


# --- from Blender to the game, what build_items.py does not do
def finish_file(path, lift, fires):
    """Lifts the model, and lets its fires move."""
    data = bytearray(path.read_bytes())
    textures, parts, corners, indices, joints, clips = struct.unpack_from("<6I", data, 4)
    assert (textures, parts, joints, clips) == (1, 1, 1, 1)
    start = 28 + 8 + 4 * items.TEXTURE ** 2 + 20
    end = start + 48 * corners
    part = np.frombuffer(data, [("place", "<f4", 8), ("bytes", "u1", 16)], corners, start).copy()
    count = 1 if not fires else FRAMES + 1
    poses = np.tile(np.eye(4)[:3], (count, 1 + len(fires), 1, 1))
    bottom, best = np.zeros(corners), np.full(corners, np.inf)
    for i, (at, wide, high) in enumerate(fires):
        way = part["place"][:, :3] - np.array(at)
        up = way[:, 2] / high  # `high` is negative for fire that hangs down
        near = np.where((up > -0.3) & (up < 1.3) & (part["bytes"][:, 12] > 0), np.hypot(way[:, 0], way[:, 1]) / wide, np.inf)
        mine = near < np.minimum(best, 1.5)
        best[mine] = near[mine]
        weight = np.clip(up, 0, 1) ** 1.4 * 255
        part["bytes"][mine, 4] = i + 1
        bottom[mine] = weight[mine]
        # the tip sways; whole waves, so that the last frame is the first
        t = 2 * math.pi * np.arange(count) / FRAMES
        wave = lambda *kinds: sum(np.sin(n * t + o + i) / n ** 0.4 for n, o in kinds)
        poses[:, i + 1, 0, 3] = wide * 0.20 * wave((2, 0), (5, 1), (9, 4))
        poses[:, i + 1, 1, 3] = wide * 0.20 * wave((3, 2), (5, 5), (8, 0))
        poses[:, i + 1, 2, 3] = high * 0.10 * wave((3, 1), (7, 3), (11, 2))
    is_fire = part["bytes"][:, 4] > 0
    part["bytes"][is_fire, 8] = bottom[is_fire]
    part["bytes"][is_fire, 9] = 255 - part["bytes"][is_fire, 8]
    part["bytes"][is_fire, 5] = 0
    part["place"][:, 2] += lift
    struct.pack_into("<I", data, 20, 1 + len(fires))
    rest = end + 4 * indices
    path.write_bytes(bytes(data[:start]) + part.tobytes() + bytes(data[end:rest]) + struct.pack("<16sI", b"stand", count) + poses.astype("<f4").tobytes())


def look(o, picture, sprite, folder):
    """Pictures of the finished model, as the game would draw it: from the front and from above."""
    image = bpy.data.images.new("look", items.TEXTURE, items.TEXTURE)
    image.pixels = (picture[::-1].astype(float) / 255).ravel()
    m = bpy.data.materials.new("look")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    source, light = nodes.new("ShaderNodeTexImage"), nodes.new("ShaderNodeEmission")
    source.image = image
    place = nodes.new("ShaderNodeUVMap")
    place.uv_map = "baked"
    links.new(place.outputs[0], source.inputs[0])
    links.new(source.outputs[0], light.inputs[0])
    links.new(light.outputs[0], nodes["Material Output"].inputs[0])
    o.data.materials.clear()
    o.data.materials.append(m)
    for face in o.data.polygons:
        face.material_index = 0
    scene = bpy.context.scene
    scene.cycles.samples = 8
    scene.render.film_transparent = True
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x = scene.render.resolution_y = 480
    eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    scene.collection.objects.link(eye)
    scene.camera = eye
    eye.data.type = "ORTHO"
    low, high = items.bounds(o)
    middle = (low + high) / 2
    eye.data.ortho_scale = max(high.x - low.x, high.y - low.y, 1.2 * (high.z - low.z)) * 1.1
    for name, turn, up in (("front", 0, 5), ("above", 35, 50)):
        a, b = math.radians(turn), math.radians(up)
        way = V((math.sin(a) * math.cos(b), -math.cos(a) * math.cos(b), math.sin(b)))
        eye.location = middle * (1.2 if name == "front" else 1) + way * 5
        eye.rotation_euler = (-way).to_track_quat("-Z", "Y").to_euler()
        # the view of the original makes everything higher
        o.scale.z = 1.2 if name == "front" else 1
        scene.render.filepath = str(Path(folder).resolve() / f"{sprite}_{name}.png")
        bpy.ops.render.render(write_still=True)


# triangles, where the usual number is too low
MOST = {"ELEC": 16000, "TRE1": 14000, "TRE2": 22000, "SMIT": 14000, "SMT2": 14000, "FCAN": 14000, "FSKU": 14000, "CEYE": 14000,
        **{name: 14000 for name in ("CBRA", "TRED", "TBLU", "TGRN", "POL2", "POL3", "POL4", "COL1", "COL2", "COL3", "COL4", "COL5", "COL6", *bodies.BODIES)}}


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out = Path(arguments[0]) / "models"
    out.mkdir(parents=True, exist_ok=True)
    for sprite in arguments[1:] or PROPS:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        shapes.MAT.clear()
        shapes.GROUPS.clear()
        materials()
        FIRES.clear()
        build, size, lift = PROPS[sprite]
        build()
        shapes.freeze()
        bpy.context.view_layer.update()
        seen = [items.bounds(o) for o in bpy.data.objects if o.type == "MESH" and not o.hide_render]
        low, high = V(map(min, *[b[0] for b in seen], seen[0][0])), V(map(max, *[b[1] for b in seen], seen[0][1]))
        unit = size / (high.x - low.x) if size > 0 else -size / (high.z - low.z)
        middle = (low + high) / 2
        sign = -1 if sprite == "FSKU" else 1
        # what looks to -Y looks to x in the game
        fires = [((-(y - middle.y) * unit, (x - middle.x) * unit, (z - low.z) * unit), wide * unit, tall * unit * sign) for (x, y, z), wide, tall in FIRES]
        items.MOST = MOST.get(sprite, 9000)
        items.TEXTURE = 1024 if sprite in MOST else 512
        items.SAMPLES = 8 if "DRAFT" in os.environ else 32 if items.TEXTURE == 512 else 14
        o, scale = items.whole(size)
        for turn, up, power in ((-35, 50, 2.7), (140, 25, 0.7)):  # a sun, and a weak one behind
            sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
            sun.data.energy, sun.data.angle = power, 0.3
            sun.rotation_euler = (math.radians(90 - up), 0, math.radians(turn))
            bpy.context.scene.collection.objects.link(sun)
        wear.worn(o, sprite, SOOT.get(sprite), WEAR.get(sprite, 1.0))
        picture = items.bake(o, (0.12, 0.12, 0.14), (0.55, 0.55, 0.55))
        items.store(o, scale, picture, out / f"{sprite}.model")
        finish_file(out / f"{sprite}.model", lift, fires)
        if "LOOK" in os.environ:
            look(o, picture, sprite, os.environ["LOOK"])


if __name__ == "__main__":
    main()
