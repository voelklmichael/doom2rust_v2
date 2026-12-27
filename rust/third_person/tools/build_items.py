"""Models of the things to pick up, from Quaternius packs (CC0) and shapes of our own.

Usage: blender -b --factory-startup -P build_items.py -- PACKS OUTDIR [SPRITE ...]

PACKS is a folder with the zips of the packs, as they are. OUTDIR is the folder for -textures; the models go into its
folder "models", named after the sprites they stand for, in the format that build_models.py describes. With SPRITEs only
those are made. All get the colors of the original and signs of use (wear.py), and the light is baked into their pictures.

While a thing is built it looks to -Y and is as large as the pack made it; ITEMS says how wide or high it is in the game.
"""

import json
import math
import os
import struct
import sys
import tempfile
import zipfile
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix as M, Vector as V

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE / "weapons")]
import shapes
import tones
import wear
from shapes import box, finish, lathe, loft, material, tube
from solid import ball, block, both, melt, rod, rough, surface, without

TEXTURE = 512  # pixels
SAMPLES = 8 if "DRAFT" in os.environ else 32
MOST = 12000  # triangles
ROUND = 32  # corners of what is round on the weapons

PACKS = {}  # file name: (zip, path in it)
FOLDER = Path(tempfile.mkdtemp())


# --- parts from the packs
def fetch(name):
    """Unpacks a model, with what belongs to it."""
    if not PACKS.get(name):
        sys.exit(f"{name}: in none of the packs")
    pack, inside = PACKS[name]
    out = FOLDER / Path(name).stem
    out.mkdir(exist_ok=True)
    with zipfile.ZipFile(pack) as z:
        (out / name).write_bytes(z.read(inside))
        if name.endswith(".gltf"):
            doc = json.loads(z.read(inside))
            for part in doc.get("buffers", []) + doc.get("images", []):
                uri = part.get("uri", "data:")
                if not uri.startswith("data:"):
                    # nothing outside of the folder
                    (out / Path(uri).name).write_bytes(z.read(f"{Path(inside).parent.as_posix()}/{uri}"))
    return str(out / name)


def pack(name, looks=None):
    """A model of a pack as one mesh. `looks` gives our material for each of its own."""
    before = set(bpy.data.objects)
    if name.endswith(".gltf"):
        bpy.ops.import_scene.gltf(filepath=fetch(name))
    else:
        bpy.ops.import_scene.fbx(filepath=fetch(name))
    new = [o for o in bpy.data.objects if o not in before]
    bpy.context.view_layer.update()
    meshes = [o for o in new if o.type == "MESH"]
    for o in meshes:
        world = o.matrix_world.copy()
        o.modifiers.clear()
        o.parent = None
        o.matrix_world = world
        o.vertex_groups.clear()
        for slot in o.material_slots:
            if looks:
                kind = slot.material.name.split(".")[0]
                slot.material = shapes.MAT[looks[kind] if isinstance(looks, dict) else looks]
    for o in new:
        if o.type != "MESH":
            bpy.data.objects.remove(o)
    return join(meshes)


def join(objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    if len(objects) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return o


def dye(o, plain, bright=None):
    """Colors the textured parts of a pack: gray becomes `plain`, and what has a color becomes `bright`."""
    for m in {slot.material for slot in o.material_slots}:
        nodes, links = m.node_tree.nodes, m.node_tree.links
        skin = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        old = skin.inputs["Base Color"].links[0].from_socket
        parts = nodes.new("ShaderNodeSeparateColor")
        parts.mode = "HSV"
        links.new(old, parts.inputs[0])
        is_bright = nodes.new("ShaderNodeMapRange")
        is_bright.inputs[1].default_value, is_bright.inputs[2].default_value = 0.35, 0.55
        links.new(parts.outputs[1], is_bright.inputs[0])

        def times(color):
            mix = nodes.new("ShaderNodeMixRGB")
            mix.blend_type = "MULTIPLY"
            mix.inputs[0].default_value = 1
            links.new(parts.outputs[2], mix.inputs[1])
            mix.inputs[2].default_value = (*color, 1)
            return mix.outputs[0]

        both = nodes.new("ShaderNodeMixRGB")
        links.new(is_bright.outputs[0], both.inputs[0])
        links.new(times(plain), both.inputs[1])
        links.new(times(bright) if bright else old, both.inputs[2])
        links.new(both.outputs[0], skin.inputs["Base Color"])
        for link in list(skin.inputs["Metallic"].links):
            links.remove(link)
        skin.inputs["Metallic"].default_value = 0.2


def bounds(o):
    at = [o.matrix_world @ v.co for v in o.data.vertices]
    return V(map(min, *at)), V(map(max, *at))


def cut_off(o, point, normal, fill=None):
    """Takes away what lies in front of a plane, and closes the hole."""
    b = bmesh.new()
    b.from_mesh(o.data)
    geometry = b.verts[:] + b.edges[:] + b.faces[:]
    done = bmesh.ops.bisect_plane(b, geom=geometry, plane_co=point, plane_no=normal, clear_outer=True)
    if fill:
        edges = [e for e in done["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
        faces = bmesh.ops.edgeloop_fill(b, edges=edges)["faces"]
        o.data.materials.append(shapes.MAT[fill])
        for face in faces:
            face.material_index = len(o.data.materials) - 1
    b.to_mesh(o.data)
    b.free()


def upright(profile, mat, at=(0, 0), n=40, bevel=0):
    """A round body that stands: heights and radiuses."""
    o = lathe((0, 0), profile, mat, n, bevel)
    o.matrix_world = M.Translation((*at, 0)) @ M.Rotation(math.pi / 2, 4, "X")
    return o


# --- the things
def materials():
    shapes.materials()
    # no worn edges on what comes from the packs: it has so few corners that all of it would count as an edge
    material("green paint", (0.035, 0.22, 0.03), 0.2, 0.36, 0.06, 40, dirt=0.6)
    material("blue paint", (0.02, 0.05, 0.42), 0.2, 0.32, 0.06, 40, dirt=0.6)
    material("helmet paint", (0.26, 0.13, 0.05), 0.3, 0.40, 0.08, 40, dirt=0.6)
    material("canvas", (0.20, 0.115, 0.05), 0, 0.85, 0.5, 120, dirt=0.45)
    material("dark canvas", (0.10, 0.055, 0.025), 0, 0.85, 0.5, 120, dirt=0.45)
    material("strap", (0.05, 0.035, 0.02), 0, 0.7, 0.3, 90, dirt=0.4)
    material("cloth white", (0.62, 0.60, 0.55), 0, 0.75, 0.3, 90, dirt=0.35)
    material("box white", (0.68, 0.67, 0.63), 0, 0.42, 0.05, 50, dirt=0.35)
    material("cross red", (0.85, 0.006, 0.006), 0, 0.4, 0.05, 50, dirt=0.10)
    without_gloss("cross red", "blue paint")
    material("carton", (0.30, 0.17, 0.055), 0, 0.8, 0.15, 60, dirt=0.4)
    material("glow lemon", (1.0, 0.80, 0.12), 0, 0.3, emit=1.0)
    material("rocket", (0.24, 0.15, 0.075), 0.3, 0.42, 0.08, 40, dirt=0.5)
    material("potion", (0.002, 0.004, 0.62), 0, 0.25, dirt=0.4)
    material("glass", (0.004, 0.008, 0.50), 0, 0.25, dirt=0.2)
    material("orange paint", (0.62, 0.22, 0.02), 0.1, 0.38, 0.06, 40, dirt=0.5)
    material("plate", (0.20, 0.21, 0.23), 0.6, 0.35, 0.06, 50, dirt=0.4)
    material("cell lid", (0.13, 0.14, 0.12), 0.4, 0.45, 0.08, 50, dirt=0.5)
    material("yellow brass", (0.80, 0.42, 0.05), 0.15, 0.35, 0.05, 50, dirt=0.35)
    material("chest brown", (0.30, 0.17, 0.10), 0, 0.75, 0.15, 25)
    material("bright steel", (0.62, 0.63, 0.65), 0.6, 0.35, 0.05, 60, dirt=0.3)
    material("faint letters", (0.20, 0.19, 0.18), 0, 0.8, 0.1, 30)
    material("ammo letters", (0.60, 0.22, 0.12), 0, 0.7, 0.1, 30)
    material("letters", (0.03, 0.10, 0.02), 0, 0.6, dirt=0.3)
    material("glow cell", (1.0, 0.36, 0.05), 0, 0.3, emit=1.0)
    material("glow white", (1.0, 0.95, 0.75), 0, 0.3, emit=1.0)
    material("glow green", (0.12, 0.95, 0.15), 0, 0.3, emit=1.0)


def without_gloss(*names):
    """Pure colors stay pure: the light that a gloss adds is white."""
    for name in names:
        for node in shapes.MAT[name].node_tree.nodes:
            if node.type == "BSDF_PRINCIPLED":
                node.inputs["Specular IOR Level"].default_value = 0.0


def medikit():
    # the pack has a white cross on red
    o = pack("FirstAidKit_Hard.fbx", {"White": "box white", "Red": "box white", "LightGrey": "plate", "Grey": "plate"})
    low, high = bounds(o)
    size, middle = high - low, (low + high) / 2
    for y in (low.y, high.y):
        for x, wide, tall in ((0, 0.11, 0.33), (-0.11, 0.11, 0.11), (0.11, 0.11, 0.11)):
            box((middle.x + x * size.x, y, low.z + 0.46 * size.z), (wide * size.x, 0.04 * size.x, tall * size.x), "cross red", 0)


def stimpack():
    o = pack("FirstAidKit.fbx", {"Red": "box white", "White": "cloth white", "Black": "strap"})
    # the cross has the color of the bag there
    low, high = bounds(o)
    o.data.materials.append(shapes.MAT["cross red"])
    for face in o.data.polygons:
        x, y, z = face.center
        is_bag = o.data.materials[face.material_index].name == "box white"
        if is_bag and abs(x) < 0.4 and abs(y) > 0.6 * high.y and abs(z - low.z - 0.42 * (high.z - low.z)) < 0.4:
            face.material_index = len(o.data.materials) - 1


def clip():
    o = pack("Gun_Sniper_Ammo.gltf")
    dye(o, (0.40, 0.40, 0.42))
    o.data.transform(M.Diagonal((1.05, 2.2, 0.85, 1)))
    low, high = bounds(o)
    wide, tall = high.x - low.x, high.z - low.z
    middle = (low + high) / 2
    # the lips, and the first round between them
    for side in (-1, 1):
        box((middle.x, middle.y + side * 0.40 * (high.y - low.y), high.z + 0.02 * tall), (0.86 * wide, 0.10 * (high.y - low.y), 0.10 * tall), "plate", 0.01)
    r = 0.085 * tall
    round_ = upright([(-0.40 * wide, 0), (-0.40 * wide, r), (0.12 * wide, r), (0.18 * wide, 0.75 * r), (0.32 * wide, 0.70 * r), (0.42 * wide, 0.35 * r), (0.45 * wide, 0)], "brass", n=18)
    round_.matrix_world = M.Translation((middle.x, middle.y, high.z + 0.05 * tall)) @ M.Rotation(math.pi / 2, 4, "Y") @ round_.matrix_world
    # ribs in the metal
    for y in (low.y, high.y):
        for x in (-0.25, 0, 0.25):
            box((middle.x + x * wide, y, middle.z - 0.06 * tall), (0.10 * wide, 0.05 * (high.y - low.y), 0.62 * tall), "rubber", 0.01)


def chest(size, lid, paint, frame, clasps, clasp):
    """With a lid that slopes on all four sides, a frame, clasps and handles."""
    wide, deep, high = size
    box((0, 0, high / 2), size, paint, 0.03)
    o = box((0, 0, (high + lid) / 2), (wide, deep, lid - high), paint, 0.03)
    for v in o.data.vertices:
        if v.co.z + o.location.z > (high + lid) / 2:
            v.co.x -= math.copysign(0.13, v.co.x)
            v.co.y *= 0.74
    box((0, 0, high), (wide + 0.03, deep + 0.03, 0.05), frame, 0.008)
    box((0, 0, 0.03), (wide + 0.03, deep + 0.03, 0.06), frame, 0.008)
    for x in (-1, 1):
        for y in (-1, 1):
            box((x * wide / 2, y * deep / 2, high / 2), (0.07, 0.07, high), frame, 0.01)
        tube([(x * (wide / 2 + 0.01), -0.20, 0.44), (x * (wide / 2 + 0.07), -0.17, 0.40), (x * (wide / 2 + 0.07), 0.17, 0.40), (x * (wide / 2 + 0.01), 0.20, 0.44)], 0.022, "gunmetal")
        for at in clasps:
            box((at, x * (deep / 2 + 0.02), high - 0.02), (0.19, 0.04, 0.24), frame, 0.008)
            box((at, x * (deep / 2 + 0.04), high), (0.11, 0.05, 0.17), clasp, 0.012)


def bullets():
    """A green chest with a brown frame and a clasp, as in the original."""
    chest((1.75, 1.05, 0.72), 1.02, "olive", "helmet paint", (0,), "plate")
    for side in (-1, 1):
        y = side * (1.05 / 2 + 0.012)
        words("AMMO", 0.34, (0, y, 0.35), side > 0, "ammo letters")
        words("7.62 MM  X 50", 0.12, (0, y, 0.14), side > 0, "ammo letters")


def shell(at):
    upright([(0, 0.080), (0.02, 0.080), (0.02, 0.070), (0.17, 0.070)], "shell", at)
    upright([(0.17, 0.071), (0.27, 0.071), (0.285, 0.060), (0.285, 0.0)], "yellow brass", at)


def shells():
    without_gloss("shell", "yellow brass", "cross red")
    for i in range(4):
        shell((0.165 * (i - 1.5), 0.02 * (-1) ** i))


def shell_box():
    """A white carton, and out of its right end comes the brown tray with the shells."""
    # x, from where to where
    white, tray = (-0.86, 0.36), (0.36, 0.86)
    box(((white[0] + white[1]) / 2, 0, 0.29), (white[1] - white[0], 0.74, 0.58), "box white", 0.025)
    box(((white[0] + white[1]) / 2, 0, 0.585), (0.92 * (white[1] - white[0]), 0.70, 0.025), "box white", 0.01)
    middle, wide = (tray[0] + tray[1]) / 2, tray[1] - tray[0]
    box((middle, 0, 0.02), (wide, 0.68, 0.04), "carton", 0.005)
    for y in (-0.32, 0.32):
        box((middle, y, 0.245), (wide, 0.04, 0.49), "carton", 0.008)
    box((tray[1] - 0.02, 0, 0.245), (0.04, 0.68, 0.49), "carton", 0.008)
    for i in range(2):
        for k in range(3):
            # the brass is at the bottom
            at = tray[0] + 0.13 + 0.21 * i, 0.20 * (k - 1)
            upright([(0.04, 0.0), (0.04, 0.088), (0.12, 0.088), (0.12, 0.0)], "brass", at)
            upright([(0.12, 0.085), (0.52, 0.085), (0.54, 0.070), (0.53, 0.0)], "cross red", at)
    for y, side in ((-0.37, -1), (0.37, 1)):
        x = (white[0] + white[1]) / 2
        words("SHELLS", 0.27, (x, y + side * 0.012, 0.35), side > 0, "faint letters")
        words("12 GAUGE  00", 0.095, (x, y + side * 0.012, 0.15), side > 0, "faint letters")


def rocket(skin="rocket", fins="olive", ring=1.02, turn=math.pi / 4, reach=0.34):
    upright([(0, 0.13), (0.06, 0.16), (0.10, 0.19), (1.25, 0.19), (1.27, 0.20), (1.33, 0.20), (1.35, 0.19), (1.55, 0.175),
             (1.75, 0.13), (1.90, 0.07), (1.96, 0.02), (1.965, 0.0)], skin, n=48)
    upright([(-0.06, 0.09), (0.0, 0.11), (0.02, 0.10)], "gunmetal")
    upright([(ring, 0.193), (ring + 0.08, 0.193)], "cross red", n=48)
    for i in range(4):
        fin = shapes.mesh("fin", [(x, y, z) for y in (-0.018, 0.018)
                                  for x, z in ((0.17, 0.0), (reach, 0.0), (reach, 0.30), (0.17, 0.62))],
                          [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)])
        finish(fin, fins, 0.006)
        fin.rotation_euler = (0, 0, turn + i * math.pi / 2)
    # as stout as in the original
    bpy.context.view_layer.update()
    for o in bpy.data.objects:
        o.matrix_world = M.Diagonal((1.5, 1.5, 1, 1)) @ o.matrix_world


def flying_rocket():
    """The rocket on its way, with its flame."""
    material("dark hull", (0.27, 0.165, 0.075), 0.2, 0.5)
    material("glow fire", (1.0, 0.03, 0.01), 0, 0.3, emit=1.0)
    rocket("dark hull", "dark hull", ring=1.42, turn=0, reach=0.27)
    upright([(1.80, 0.118), (1.86, 0.094)], "cross red", n=48)
    upright([(-0.40, 0.09), (-0.24, 0.16), (-0.10, 0.22), (-0.03, 0.15)], "glow fire", n=24)
    upright([(-0.46, 0.05), (-0.40, 0.105), (-0.38, 0.10)], "glow cell", n=24)
    upright([(-0.50, 0.0), (-0.46, 0.055), (-0.44, 0.05)], "glow white", n=24)
    bpy.context.view_layer.update()
    for o in bpy.data.objects:
        o.matrix_world = M.Rotation(math.pi / 2, 4, "X") @ o.matrix_world


def cell():
    o = pack("Prop_Ammo_Closed.gltf")
    dye(o, (0.35, 0.37, 0.33), (0.35, 0.37, 0.33))
    o.data.transform(M.Diagonal((1, 1, 1.45, 1)) @ M.Rotation(math.pi / 2, 4, "Z"))
    low, high = bounds(o)
    middle = (low.x + high.x) / 2
    # a lid instead of the handle
    top, wide, deep = low.z + 0.70 * (high.z - low.z), high.x - low.x, high.y - low.y
    cut_off(o, (0, 0, top), (0, 0, 1))
    box((middle, (low.y + high.y) / 2, top + 0.02), (0.96 * wide, 0.94 * deep, 0.10), "cell lid", 0.03)
    box((middle, (low.y + high.y) / 2, top + 0.075), (0.84 * wide, 0.78 * deep, 0.03), "cell lid", 0.012)
    for y in (low.y, high.y):
        box((middle, y, 0.17), (0.44, 0.02, 0.17), "black", 0.004)
        for i in range(5):
            box((middle + 0.075 * (i - 2), y * 1.02, 0.205), (0.036, 0.03, 0.045), "glow green", 0.01)
            box((middle + 0.075 * (i - 2), y * 1.02, 0.135), (0.036, 0.03, 0.018), "plate", 0.004)


def armor(paint):
    """A breastplate with caps on the shoulders, about 2 wide. Where the body was, it is dark."""

    def build():
        def trunk(shrink):
            zs, wide = [0, 0.06, 0.14, 0.42, 0.72, 0.92, 1.06], np.array([0.36, 0.45, 0.44, 0.49, 0.62, 0.62, 0.46]) - shrink

            def far(p):
                w = np.interp(p[..., 2], zs, wide)
                return np.maximum((np.hypot(p[..., 0] / w, p[..., 1] / (0.62 * w)) - 1) * 0.62 * w, np.abs(p[..., 2] - 0.53) - 0.53)

            return far

        low, high = (-1.12, -0.62, -0.05), (1.12, 0.62, 1.2)
        chest = melt(0.03, trunk(0.0), both(ball((0.285, -0.25, 0.72), (0.27, 0.19, 0.18))), both(ball((0.25, 0.24, 0.74), (0.26, 0.13, 0.22))), ball((0, -0.26, 0.28), (0.24, 0.08, 0.17)))
        neck = ball((0, -0.12, 1.10), (0.30, 0.36, 0.30))
        furrows = [rod((0, -0.47, 0.60), (0, -0.44, 0.95), 0.035), both(rod((0.0, -0.45, 0.545), (0.34, -0.43, 0.50), 0.035)), both(rod((0.34, -0.43, 0.50), (0.60, -0.20, 0.58), 0.035)),
                   both(rod((0.29, -0.27, 0.10), (0.33, -0.29, 0.46), 0.030))]
        surface(without(chest, 0.02, neck, *furrows), low, high, 0.018, paint, 1)
        surface(lambda p: np.maximum(ball((0, -0.12, 1.10), (0.33, 0.39, 0.33))(p), p[..., 2] - 0.96), low, high, 0.03, "dark", 1)
        # the caps, which slope outward, with a groove where they begin
        def cap(more):
            whole = ball((0.66, 0, 0.72), (0.40 + more, 0.36 + more, 0.36 + more))
            return lambda p: np.maximum(whole(p), (0.62 - more - p[..., 2]) + 0.22 * (p[..., 0] - 0.62))

        surface(both(without(cap(0.0), 0.012, rod((0.42, -0.42, 0.90), (0.42, 0.42, 0.90), 0.025))), low, high, 0.018, paint, 1)
        surface(both(lambda p: np.maximum(cap(-0.05)(p), p[..., 2] - 0.70)), low, high, 0.03, "dark", 1)
        # straps at the sides
        for z in (0.22, 0.40):
            band = lambda p, z=z: np.max([trunk(-0.02)(p), np.abs(p[..., 2] - z) - 0.035, 0.30 - np.abs(p[..., 0])], 0)
            surface(band, low, high, 0.018, "strap", 1)

    return build


def backpack():
    """Upright and square, with two straps over the lid, two pouches and a roll below."""
    wide, deep, high = 2.0, 0.85, 2.45
    soft = lambda center, size, round, mat, step=0.03: surface(
        rough(block(center, size, round), 0.012, 5, 2), np.array(center) - np.array(size) / 2 - 0.1, np.array(center) + np.array(size) / 2 + 0.1, step, mat, 1)
    soft((0, 0, high / 2 + 0.10), (wide, deep, high - 0.20), 0.16, "canvas")
    # the lid hangs over the front
    soft((0, -0.03, high - 0.10), (wide + 0.06, deep + 0.12, 0.30), 0.13, "canvas")
    soft((0, -deep / 2 - 0.02, high - 0.48), (wide - 0.06, 0.14, 0.78), 0.06, "canvas")
    for x in (-1, 1):
        # pouches with a flap and a button
        soft((x * 0.46, -deep / 2 - 0.13, 0.88), (0.80, 0.30, 0.66), 0.09, "canvas")
        soft((x * 0.46, -deep / 2 - 0.17, 1.10), (0.86, 0.32, 0.26), 0.07, "dark canvas")
        box((x * 0.46, -deep / 2 - 0.34, 1.03), (0.15, 0.04, 0.17), "gunmetal", 0.015)
        # straps with buckles
        tube([(x * 0.40, y, z) for y, z in ((0.30, high + 0.05), (-0.30, high + 0.07), (-deep / 2 - 0.10, high - 0.08), (-deep / 2 - 0.13, high - 0.5), (-deep / 2 - 0.13, high - 1.05))], 0.065, "strap")
        box((x * 0.40, -deep / 2 - 0.17, high - 0.92), (0.30, 0.06, 0.13), "gunmetal", 0.015)
        # for the shoulders, above the lid and behind
        tube([(x * 0.68, y, z) for y, z in ((0.10, high - 0.02), (0.18, high + 0.20), (0.34, high + 0.20), (0.62, high - 0.35), (0.62, 0.9), (0.42, 0.35))], 0.085, "canvas")
        box((x * 0.68, 0.24, high + 0.17), (0.32, 0.22, 0.09), "strap", 0.02)
        soft((x * (wide / 2 + 0.05), 0.02, 0.95), (0.24, 0.55, 0.85), 0.09, "dark canvas")
    # the roll
    surface(rough(rod((-0.98, -0.06, 0.24), (0.98, -0.06, 0.24), 0.24), 0.012, 5, 4), (-1.35, -0.45, -0.1), (1.35, 0.35, 0.6), 0.03, "dark canvas", 1)
    for x in (-0.62, 0.62):
        tube([(x, -0.06 + 0.26 * math.cos(t), 0.24 + 0.26 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 14)], 0.035, "strap")


def helmet():
    """Brown, with a broad gray band over the top and guards for the cheeks and the nose."""
    def dome(more):
        return melt(0.03, ball((0, 0, 0.54), (0.47 + more, 0.52 + more, 0.44 + more)), lambda p: np.maximum((np.hypot(p[..., 0] / 0.47, p[..., 1] / 0.52) - 1) * 0.47 - more, np.abs(p[..., 2] - 0.27) - 0.27))

    above = lambda z: lambda p: z - p[..., 2]
    middle = lambda wide: lambda p: np.abs(p[..., 0]) - wide
    low, high = (-0.62, -0.68, -0.05), (0.62, 0.68, 1.08)
    surface(lambda p: np.max([dome(0.0)(p), above(0.40)(p)], 0), low, high, 0.016, "helmet paint", 1)
    surface(lambda p: np.max([dome(0.022)(p), above(0.40)(p), middle(0.12)(p)], 0), low, high, 0.014, "plate", 1)
    # the lower half is a gray shell, open in front, so that the guards for the cheeks stay
    opening = block((0, -0.50, 0.14), (0.64, 0.80, 0.52), 0.05)
    shell = lambda p: np.max([dome(0.014)(p), -dome(-0.05)(p), p[..., 2] - 0.42], 0)
    lower = without(shell, 0.012, opening, both(ball((0.50, 0.30, 0.0), (0.30, 0.34, 0.12))), rod((-0.7, -0.05, 0.34), (0.7, -0.05, 0.34), 0.014))
    surface(lower, low, high, 0.014, "plate", 1)
    surface(rod((0, -0.555, 0.44), (0, -0.565, 0.05), 0.065, 0.050), (-0.2, -0.7, -0.1), (0.2, -0.4, 0.6), 0.014, "plate", 1)
    surface(both(rod((0.33, -0.43, 0.36), (0.30, -0.47, 0.03), 0.035)), (-0.5, -0.6, -0.1), (0.5, -0.3, 0.5), 0.014, "plate", 1)
    surface(lambda p: np.maximum(dome(-0.07)(p), 0.03 - p[..., 2]), low, high, 0.03, "dark", 1)
    for side in (-1, 1):
        for y in (-0.30, 0.28):
            surface(ball((side * 0.43, y, 0.42), 0.03), (side * 0.43 - 0.06, y - 0.06, 0.34), (side * 0.43 + 0.06, y + 0.06, 0.5), 0.010, "gunmetal", 1)


def key_card(color):
    """A flat board with a step in its outline, sunk fields and three lamps, as in the original."""
    def build():
        material("key", color, 0, 0.45, 0.03, 40, dirt=0.5)
        material("key dark", [c * 0.12 for c in color], 0, 0.6, dirt=0.2)
        material("key black", (0.004, 0.004, 0.004), 0, 0.6, dirt=0.1)
        without_gloss("key", "key dark", "key black")
        outline = [(0, 0), (1.12, 0), (1.12, 0.75), (0.88, 0.75), (0.88, 1.35), (0.22, 1.35), (0, 1.15)]
        n = len(outline)
        o = shapes.mesh("key", [(x, y, z) for y in (-0.06, 0.06) for x, z in outline],
                        [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(i, i + n, (i + 1) % n + n, (i + 1) % n) for i in range(n)])
        finish(o, "key", 0.02)
        for side in (-1, 1):
            def on_board(x, z, wide, high, up, mat):
                box((x, side * (0.05 + up / 2), z), (wide, 0.02 + up, high), mat, 0.004)

            # sunk fields, with paths and parts in them
            for x, z, wide, high in ((0.37, 0.98, 0.20, 0.58), (0.70, 0.93, 0.17, 0.70), (0.40, 0.32, 0.30, 0.44), (0.70, 0.29, 0.13, 0.38), (0.97, 0.37, 0.18, 0.58)):
                on_board(x, z, wide, high, 0.012, "key dark")
            for x, z, wide, high in ((0.33, 0.98, 0.035, 0.58), (0.41, 1.12, 0.10, 0.03), (0.41, 0.86, 0.10, 0.03), (0.40, 0.98, 0.05, 0.12), (0.68, 0.95, 0.035, 0.60),
                                      (0.74, 1.10, 0.09, 0.03), (0.74, 0.78, 0.09, 0.03), (0.32, 0.34, 0.035, 0.40), (0.44, 0.40, 0.12, 0.14), (0.44, 0.22, 0.05, 0.22),
                                      (0.70, 0.30, 0.035, 0.34), (0.95, 0.37, 0.035, 0.52), (1.01, 0.50, 0.08, 0.03), (1.01, 0.30, 0.08, 0.03)):
                on_board(x, z, wide, high, 0.026, "key")
            for x, z in ((0.57, 1.18), (0.57, 0.90), (0.57, 0.62), (0.22, 1.08), (0.22, 0.86), (0.83, 0.62), (0.83, 0.20)):
                on_board(x, z, 0.035, 0.05, 0.016, "key black")
            for z in (0.32, 0.50, 0.68):
                on_board(0.12, z, 0.085, 0.085, 0.045, "glow lemon")

    return build


def flask():
    without_gloss("potion", "glass")
    upright([(0, 0.0), (0, 0.22), (0.03, 0.29), (0.12, 0.35), (0.24, 0.36), (0.36, 0.31), (0.47, 0.20)],
            "potion", n=48)
    upright([(0.47, 0.20), (0.53, 0.125), (0.59, 0.105), (0.70, 0.100), (0.71, 0.120), (0.74, 0.120), (0.75, 0.09)], "glass", n=48)
    upright([(0.72, 0.075), (0.81, 0.085), (0.82, 0.07), (0.82, 0.0)], "strap")


def words(text, size, at, behind, mat="letters"):
    curve = bpy.data.curves.new("words", "FONT")
    curve.body, curve.size, curve.extrude, curve.offset, curve.space_character = text, size, 0.012, 0.022 * size, 1.12
    curve.align_x = curve.align_y = "CENTER"
    flat = bpy.data.objects.new("words", curve)
    bpy.context.scene.collection.objects.link(flat)
    bpy.context.view_layer.update()
    o = bpy.data.objects.new("words", bpy.data.meshes.new_from_object(flat))
    bpy.context.scene.collection.objects.link(o)
    bpy.data.objects.remove(flat)
    o.location, o.rotation_euler = at, (math.pi / 2, 0, math.pi if behind else 0)
    finish(o, mat, smooth=False)


def rockets():
    """A long brown chest with two clasps and a sign, as in the original."""
    chest((2.70, 1.15, 0.74), 1.02, "chest brown", "rocket", (-0.80, 0.80), "plate")
    for side in (-1, 1):
        y = side * (1.15 / 2 + 0.012)
        words("UAC ROCKETS", 0.27, (0, y, 0.20), side > 0)
        # the sign is a ring that is open above and below
        for half in (-1, 1):
            arc = [(half * (0.04 + 0.21 * math.cos(t)), y - side * 0.02, 0.485 + 0.125 * math.sin(t)) for t in np.linspace(-1.35, 1.35, 12)]
            tube(arc, 0.038, "letters")


def cells():
    """A dark case with a sloped lid and three lamps on it; the cells glow behind bars. Not all are full."""
    wide, deep, high, lid = 2.0, 1.05, 0.98, 1.30
    for z, size in ((0.10, (wide, deep, 0.20)), (0.90, (wide, deep, 0.16))):
        box((0, 0, z), size, "gunmetal", 0.02)
    box((0, 0, 0.52), (wide - 0.12, deep - 0.18, 0.72), "black", 0.01)
    for x in (-1, 1):
        for y in (-1, 1):
            box((x * (wide / 2 - 0.07), y * (deep / 2 - 0.05), 0.52), (0.14, 0.10, 0.72), "helmet paint", 0.012)
    o = box((0, 0, (high + lid) / 2), (wide, deep, lid - high), "gunmetal", 0.03)
    for v in o.data.vertices:
        if v.co.z + o.location.z > (high + lid) / 2:
            v.co.x -= math.copysign(0.20, v.co.x)
            v.co.y *= 0.62
    for side in (-1, 1):
        y = side * deep / 2
        box((0, y, 0.93), (wide - 0.10, 0.04, 0.05), "helmet paint", 0.008)
        box((0, y, 0.22), (wide - 0.24, 0.05, 0.06), "plate", 0.012)
        for i, full in enumerate((0.52, 0.42, 0.24)):
            x = side * 0.40 * (1.3 - i)
            tube([(x, y - side * 0.09, 0.24), (x, y - side * 0.09, 0.24 + full)], 0.075, "glow cell")
        for i in range(5):
            x = 0.40 * (i - 2) - side * 0.08
            tube([(x, y - side * 0.02, 0.18), (x, y - side * 0.02, 0.86)], 0.028, "gunmetal")
        # the lamps, on the slope
        for x in (-0.42, 0, 0.42):
            lamp = box((x, side * 0.435, 1.15), (0.22, 0.06, 0.15), "bright steel", 0.02)
            lamp.rotation_euler = (side * math.radians(32), 0, 0)


def coarse_torus(c, large, small, mat):
    bpy.ops.mesh.primitive_torus_add(location=c, major_radius=large, minor_radius=small, major_segments=ROUND,
                                     minor_segments=6, rotation=(math.pi / 2, 0, 0))
    return finish(bpy.context.object, mat)


def weapon(name, stock="black", rest=None, roll=-35, thick=1.0):
    """The one from the hands, without them. `rest` adds what is not to be seen there: the hands hold only the front.
    `roll` is how far it has fallen over, `thick` makes it thicker than it is in the hands."""

    def build():
        import build_weapons
        shapes.MAT["black"] = shapes.MAT[stock]
        build_weapons.hands.hand = lambda *_, **__: None
        # as round as they have to be at this size
        build_weapons.ring = lambda c, rx, rz, y, n=64, *more: shapes.ring(c, rx, rz, y, min(n, ROUND), *more)
        build_weapons.lathe = lambda c, profile, mat, n=96, *more: lathe(c, profile, mat, min(n, ROUND), *more)
        build_weapons.torus = coarse_torus
        build_weapons.WEAPONS[name][0]()
        if rest:
            with shapes.group("rest"):
                rest(build_weapons.section)
        bpy.context.view_layer.update()
        # it points forward there; here it lies there with its side to the front
        for o in [o for o in bpy.data.objects if o.parent is None]:
            o.matrix_world = M.Rotation(math.radians(roll), 4, "X") @ M.Rotation(-math.pi / 2, 4, "Z") @ M.Diagonal((thick, 1, thick, 1)) @ o.matrix_world

    return build


# The rest of the weapons, forward is +Y. `section` is a slice: where it is, half its width, its top, its bottom, how square.
def grip(section, y, top, size=1.0, mat="black"):
    turned = loft([section(k * 0.62 * size, w * size, 0.17 * size, -0.17 * size, 3)
                   for k, w in ((0, 0.10), (0.3, 0.115), (0.8, 0.105), (1, 0.12))], mat, 0.01)
    turned.matrix_world = M.Translation((0, y, top)) @ M.Rotation(math.radians(-105), 4, "X")


def rest_of_launcher(section):
    middle = (0, -0.74)
    lathe(middle, [(-1.75, 0.40), (-1.74, 0.53), (-1.62, 0.55), (-1.25, 0.49), (-1.20, 0.462), (-0.35, 0.462), (-0.33, 0.49),
                   (-0.17, 0.49), (-0.15, 0.462), (0.46, 0.470)], "tubesteel", ROUND, 0.005)
    lathe(middle, [(-1.70, 0.42), (-1.69, 0.0)], "dark", ROUND)
    for y in (-1.02, 0.18):
        coarse_torus((0, y, -0.74), 0.468, 0.022, "steel")
    box((0, 0.55, -1.27), (0.24, 1.3, 0.16), "gunmetal", 0.03)
    grip(section, 0.15, -1.30)
    grip(section, 1.10, -1.30, 0.85)
    box((0.47, -0.1, -0.52), (0.12, 0.55, 0.16), "gunmetal", 0.03)


def rest_of_plasma(section):
    loft([section(y, w, -0.70 + h, -0.70 - low, 3.2) for y, w, h, low in
          ((-0.62, 0.30, 0.27, 0.32), (-0.55, 0.36, 0.33, 0.38), (0.05, 0.44, 0.385, 0.42), (0.42, 0.48, 0.405, 0.405))], "olive", 0.01)
    box((0, -0.12, -0.31), (0.30, 0.55, 0.10), "gunmetal", 0.03)
    for side in (-1, 1):
        lathe((side * 0.445, -0.47), [(-0.40, 0.03), (-0.38, 0.052), (0.46, 0.052)], "chrome", 32)
    loft([section(y, w, -0.70 + h, -0.70 - low, 3) for y, w, h, low in
          ((-1.50, 0.15, 0.16, 0.62), (-1.44, 0.17, 0.19, 0.64), (-1.05, 0.14, 0.17, 0.36), (-0.60, 0.17, 0.20, 0.24))], "black", 0.01)
    grip(section, -0.10, -1.06)
    box((0, 1.35, -1.12), (0.34, 1.0, 0.14), "gunmetal", 0.03)


def rest_of_bfg(section):
    loft([section(y, w, top, low, 4) for y, w, top, low in
          ((-1.10, 0.42, -0.60, -1.34), (-1.02, 0.50, -0.52, -1.42), (-0.30, 0.66, -0.44, -1.5), (0.46, 0.74, -0.42, -1.5))],
         "gunmetal", 0.01)
    for side in (-1, 1):
        loft([section(y, w, top, -1.3, 3, side * x) for y, w, top, x in
              ((-0.60, 0.14, -0.50, 0.50), (-0.52, 0.18, -0.42, 0.52), (0.51, 0.20, -0.355, 0.62))], "white", 0.02)
        box((side * 0.70, -0.05, -0.80), (0.10, 0.42, 0.20), "gunmetal", 0.03)
        box((side * 0.76, -0.05, -0.80), (0.02, 0.26, 0.07), "red", 0.005)
    loft([section(y, w, top, low, 3) for y, w, top, low in
          ((-1.62, 0.26, -0.62, -1.48), (-1.55, 0.29, -0.58, -1.52), (-1.08, 0.27, -0.66, -1.28))], "rubber", 0.01)
    tube([(0, 0.25, -0.40), (0, 0.18, -0.10), (0, -0.55, -0.10), (0, -0.62, -0.46)], 0.055, "black")
    grip(section, 0.0, -1.46, 1.1)


def rest_of_chaingun(section):
    lathe((0, -0.70), [(-0.62, 0.30), (-0.60, 0.44), (-0.45, 0.50), (0.38, 0.50), (0.42, 0.46), (0.62, 0.46), (0.64, 0.40)],
          "gunmetal", ROUND, 0.01)
    lathe((0, -0.70), [(-1.15, 0.20), (-1.12, 0.29), (-0.66, 0.31), (-0.60, 0.25)], "steel", ROUND, 0.01)
    box((0.50, -0.05, -0.80), (0.34, 0.75, 0.50), "olive", 0.03)
    tube([(0, 0.45, -0.22), (0, 0.38, 0.10), (0, -0.40, 0.10), (0, -0.47, -0.22)], 0.06, "black")
    grip(section, -0.20, -1.14)


def rest_of_chainsaw(_):
    # the bar points up in the hands; on the ground it is level, and one can see that it belongs to the engine
    start, along = V((0.20, 2.28, -0.86)), V((-0.035, 0.62, 0.37)).normalized()
    up = V((0.80, along.z * 0.6, -along.y * 0.6))
    up = (up - along * up.dot(along)).normalized()
    level = M((along.cross(up), along, up)).to_4x4()
    shapes.GROUPS["bar"].matrix_basis = M.Translation((0.14, 2.36, -1.12)) @ M.Scale(1.45, 4) @ level @ M.Translation(-start)
    for o in shapes.GROUPS["bar"].children_recursive:
        for i, m in enumerate(o.data.materials if o.type == "MESH" else []):
            if m.name == "steel":
                o.data.materials[i] = shapes.MAT["tubesteel"]
    for side in (-1, 1):
        box((side * 0.25, 1.98, -1.14), (0.05, 0.52, 0.30), "gunmetal", 0.03)
        for i in range(4):
            box((side * 0.27, 1.80 + 0.12 * i, -1.14), (0.03, 0.05, 0.22), "rubber", 0.008)
    box((0.14, 2.38, -1.12), (0.16, 0.20, 0.40), "gunmetal", 0.03)


# sprite: what builds it, and how wide or (negative) high it is in map units
ITEMS = {
    "CLIP": (clip, -11), "AMMO": (bullets, 28.5), "SHEL": (shells, 15), "SBOX": (shell_box, 31), "ROCK": (rocket, -27), "MISL": (flying_rocket, -14),
    "CELL": (cell, 18), "STIM": (stimpack, 15), "MEDI": (medikit, 27), "BON1": (flask, -17), "BON2": (helmet, -15),
    "ARM1": (armor("green paint"), 31), "ARM2": (armor("blue paint"), 31), "BPAK": (backpack, -27),
    "BKEY": (key_card((0.0008, 0.0013, 0.62)), -17), "YKEY": (key_card((0.56, 0.27, 0.02)), -17),
    "RKEY": (key_card((0.66, 0.0006, 0.0005)), -17), "SHOT": (weapon("shotgun", "wood", thick=1.35), 60),
    "SGN2": (weapon("supershotgun", "wood", roll=42), 52), "MGUN": (weapon("chaingun", rest=rest_of_chaingun), 54), "LAUN": (weapon("rocket", rest=rest_of_launcher), 60),
    "PLAS": (weapon("plasma", rest=rest_of_plasma), 52), "BFUG": (weapon("bfg", rest=rest_of_bfg), 58),
    "CSAW": (weapon("chainsaw", "orange paint", rest_of_chainsaw), 60),
    "BROK": (rockets, 50), "CELP": (cells, 32),
}


# --- from Blender to the game
def whole(size):
    """All that was built as one mesh, in map units, standing on the ground."""
    shapes.freeze()
    bpy.context.view_layer.update()
    places = {o: o.matrix_world.copy() for o in bpy.data.objects if o.type == "MESH" and not o.hide_render}
    for o, place in places.items():
        o.parent = None
        o.data = o.data.copy()
        o.matrix_world = place
    for o in [o for o in bpy.data.objects if o not in places]:
        bpy.data.objects.remove(o)
    o = join(list(bpy.data.objects))
    low, high = bounds(o)
    scale = size / (high.x - low.x) if size > 0 else -size / (high.z - low.z)
    middle = (low + high) / 2
    # the materials are made for things about as large as a hand is wide, so the baking happens at that size
    small = 1 / (high - low).length
    o.data.transform(M.Scale(small, 4) @ M.Translation((-middle.x, -middle.y, -low.z)))
    count = sum(len(p.vertices) - 2 for p in o.data.polygons)
    if count > MOST:
        print(f"{count} triangles, {MOST} are the most")
        fewer = o.modifiers.new("fewer", "DECIMATE")
        fewer.ratio = MOST / count
        bpy.ops.object.modifier_apply(modifier="fewer")
    return o, scale / small


def bake(o, below=(0.45, 0.45, 0.48), above=(1.5, 1.45, 1.35)):
    """The picture of the whole surface in the light of a studio, which is `below` and `above` as bright as that."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = SAMPLES
    scene.cycles.use_denoising = False  # not every build of Blender can, and it leaves the picture black
    scene.cycles.max_bounces = 3
    world = bpy.data.worlds.new("studio")
    scene.world = world
    world.use_nodes = True
    nodes, links = world.node_tree.nodes, world.node_tree.links
    place = nodes.new("ShaderNodeTexCoord")
    height = nodes.new("ShaderNodeSeparateXYZ")
    links.new(place.outputs["Generated"], height.inputs[0])
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (*below, 1)
    ramp.color_ramp.elements[1].color = (*above, 1)
    links.new(height.outputs[2], ramp.inputs[0])
    links.new(ramp.outputs[0], nodes["Background"].inputs[0])

    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    uv = o.data.uv_layers.new(name="baked")
    # textures of a pack keep using their own
    old = next((layer.name for layer in o.data.uv_layers if layer.name != "baked"), None)
    o.data.uv_layers.active = uv
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.quads_convert_to_tris()
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.004)
    bpy.ops.object.mode_set(mode="OBJECT")
    picture = bpy.data.images.new("baked", TEXTURE, TEXTURE)
    for m in {slot.material for slot in o.material_slots if slot.material}:
        nodes, links = m.node_tree.nodes, m.node_tree.links
        for node in [n for n in nodes if n.type == "TEX_IMAGE" and not n.inputs[0].links]:
            source = nodes.new("ShaderNodeUVMap")
            source.uv_map = old
            links.new(source.outputs[0], node.inputs[0])
        target = nodes.new("ShaderNodeTexImage")
        target.image = picture
        nodes.active = target
    bpy.ops.object.bake(type="COMBINED", margin=6, use_clear=True)
    pixels = np.array(picture.pixels[:]).reshape(TEXTURE, TEXTURE, 4)
    pixels[..., 3] = 1
    return (np.clip(pixels, 0, 1) * 255).round().astype(np.uint8)[::-1]


def store(o, scale, picture, path):
    mesh = o.data
    mesh.calc_normals_split()
    n = len(mesh.loops)
    corners = np.zeros(n, [("place", "<f4", 8), ("bytes", "u1", 16)])
    vertices = np.zeros(3 * len(mesh.vertices))
    mesh.vertices.foreach_get("co", vertices)
    at = np.zeros(n, int)
    mesh.loops.foreach_get("vertex_index", at)
    normals, uv = np.zeros(3 * n), np.zeros(2 * n)
    mesh.loops.foreach_get("normal", normals)
    mesh.uv_layers["baked"].data.foreach_get("uv", uv)
    # what looks to -Y looks to x in the game
    turn = np.array([[0, -1, 0], [1, 0, 0], [0, 0, 1]])
    corners["place"][:, :3] = vertices.reshape(-1, 3)[at] @ turn.T * scale
    corners["place"][:, 3:6] = normals.reshape(-1, 3) @ turn.T
    corners["place"][:, 6:] = uv.reshape(-1, 2) * (1, -1) + (0, 1)
    corners["bytes"][:, :4] = 255
    corners["bytes"][:, 8] = 255
    glows = [m is not None and m.name.startswith("glow") for m in mesh.materials]
    for face in mesh.polygons:
        if glows and glows[face.material_index]:
            corners["bytes"][face.loop_start: face.loop_start + 3, 12:] = 255
    corners, indices = np.unique(corners, return_inverse=True)
    pose = np.eye(4)[:3].astype("<f4")
    path.write_bytes(b"".join([
        b"DM01", struct.pack("<6I", 1, 1, len(corners), n, 1, 1),
        struct.pack("<2I", TEXTURE, TEXTURE), tones.toned(path.stem, picture).tobytes(), struct.pack("<5I", 0, 0, 0, n, 0),
        corners.tobytes(), indices.astype("<u4").tobytes(), struct.pack("<16sI", b"stand", 1), pose.tobytes()]))
    print("DONE", path.name, n // 3, "triangles", path.stat().st_size >> 10, "KB", flush=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    folder, out = Path(arguments[0]), Path(arguments[1]) / "models"
    out.mkdir(parents=True, exist_ok=True)
    for path in sorted(folder.glob("*.zip")):
        with zipfile.ZipFile(path) as z:
            for name in z.namelist():
                PACKS.setdefault(name.split("/")[-1], (path, name))
    for sprite in arguments[2:] or ITEMS:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        shapes.MAT.clear()
        shapes.GROUPS.clear()
        materials()
        build, size = ITEMS[sprite]
        build()
        o, scale = whole(size)
        # the color of a key has to be clear in the dark too, and shells are too small for spots
        wear.worn(o, sprite, amount=0.3 if sprite.endswith("KEY") or sprite == "SHEL" else 1.0)
        store(o, scale, bake(o), out / f"{sprite}.model")


if __name__ == "__main__":
    main()
