#!/usr/bin/env python3
"""Build the zombieman rig: a heavy zombie soldier made from Quaternius packs (CC0).

Usage: build_zombie.py PACK_DIR OUTFILE.gltf

PACK_DIR holds the downloaded character pack with "Swat" and "Suit" (under any name). The Swat body and the Suit head share a
skeleton; their base mesh is made heavier and the head squarer, the rifle gets a
node of its own on the right wrist, and the zombie's animations are keyframed
onto the skeleton, the rifle is made here: Idle, Walk, Shoot, Hit, Death. Facing +z, y up, metres.

The game cannot skin, so zombie.mesh is baked from the rig next to it: u32 corners
per frame, u32 number of clips, u32 frames of each, then all frames in the order of
CLIPS, each corner six f32: position in map units (facing +x, z up) and colour.
"""

import base64
import functools
import json
import struct
import sys
import zipfile
from pathlib import Path

import numpy as np

CHARACTER = "Individual Characters/glTF/{}.gltf"
DTYPES = {5121: "<u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
SIZES = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}

# how much thicker than the pack's, around each bone
BULK = {"Hips": 1.3, "Abdomen": 1.55, "Torso": 1.6, "Chest": 1.55, "Neck": 2.0,
        "Shoulder": 1.45, "UpperLeg": 1.45, "LowerLeg": 1.35}
SHOULDERS_OUT = 0.085
HAND_SIZE = 1.35
GUN_SIZE = 1.22
# the arms' thickness along the T-pose: distance from the middle, factor
ARM = [(0.20, 1.6), (0.31, 2.15), (0.42, 1.6), (0.50, 2.05), (0.58, 1.65), (0.66, 1.3), (0.70, 1.0)]
HEAD_SIZE = 1.22
SQUARE = 0.95  # 0 = as it was, 1 = a box

# sRGB
COLOURS = {
    "skin": (184, 150, 112), "vest": (158, 132, 94), "webbing": (86, 88, 58),
    "trousers": (100, 100, 66), "straps": (92, 68, 46), "boots": (125, 48, 32),
    "hair": (60, 80, 36), "brow": (128, 96, 70), "socket": (46, 22, 20), "eye": (214, 30, 14),
    "glint": (255, 150, 60), "nose": (188, 142, 104),
    "lip": (112, 34, 28), "tooth": (222, 208, 160),
    "pad": (132, 128, 108), "rim": (66, 62, 48), "blood": (122, 16, 12),
    "gore": (162, 26, 18), "gun": (86, 90, 96),
    "gundark": (38, 39, 44), "gunlight": (124, 128, 136), "cuff": (112, 94, 64)}
PAINT = {"Swat_Body": {"Skin": "skin", "Swat": "vest", "Swat_Black": "webbing"},
         "Swat_Legs": {"Swat": "trousers", "Swat_Black": "straps"},
         "Swat_Feet": {"Swat_Black": "boots"},
         "Suit_Head": {"Skin": "skin", "Hair": "hair", "Eyebrows": "brow", "Eye": "eye"}}
# wounds on the base mesh: centre, radius
SPLATS = [((0.09, 1.33, 0.17), 0.13), ((-0.09, 1.12, 0.17), 0.10), ((-0.13, 0.62, 0.11), 0.07), ((0.14, 0.37, 0.10), 0.055), ((-0.68, 1.40, 0.02), 0.10),
          ((0.76, 1.40, 0.02), 0.09), ((0.11, 1.27, -0.2), 0.09)]


class Rig:
    """A glTF file: reading it, posing it, adding to it."""

    def __init__(self, doc):
        self.doc = doc
        self.buffer = bytearray()
        for i, b in enumerate(doc["buffers"]):
            start = len(self.buffer)
            self.buffer += base64.b64decode(b["uri"].split(",", 1)[1])
            for view in doc["bufferViews"]:
                if view["buffer"] == i:
                    view["byteOffset"] = view.get("byteOffset", 0) + start
                    view["buffer"] = 0
        self.parent = {c: i for i, n in enumerate(doc["nodes"]) for c in n.get("children", [])}
        self.names = {n.get("name"): i for i, n in enumerate(doc["nodes"])}
        self.read = functools.lru_cache(maxsize=None)(self._read)

    def _read(self, index):
        a = self.doc["accessors"][index]
        view = self.doc["bufferViews"][a["bufferView"]]
        kind, size = np.dtype(DTYPES[a["componentType"]]), SIZES[a["type"]]
        start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        step = view.get("byteStride", kind.itemsize * size)
        raw = np.frombuffer(bytes(self.buffer[start:start + step * a["count"]]), np.uint8)
        rows = np.arange(a["count"])[:, None] * step + np.arange(kind.itemsize * size)
        return raw[rows].view(kind).reshape(a["count"], size)

    def accessor(self, array, kind, component=5126, bounds=False):
        array = np.ascontiguousarray(array, DTYPES[component])
        self.buffer += bytes(-len(self.buffer) % 4)
        self.doc["bufferViews"].append(
            {"buffer": 0, "byteOffset": len(self.buffer), "byteLength": array.nbytes})
        self.buffer += array.tobytes()
        entry = {"bufferView": len(self.doc["bufferViews"]) - 1, "count": len(array),
                 "type": kind, "componentType": component}
        if bounds:
            flat = array.reshape(len(array), -1)
            entry["min"], entry["max"] = flat.min(axis=0).tolist(), flat.max(axis=0).tolist()
        self.doc["accessors"].append(entry)
        return len(self.doc["accessors"]) - 1

    def animation(self, name):
        return next(a for a in self.doc["animations"] if a["name"] == name)

    def duration(self, name):
        return max(self.doc["accessors"][s["input"]]["max"][0]
                   for s in self.animation(name)["samplers"])

    def pose(self, name=None, time=0.0):
        """Each node's translation, rotation and scale at `time` of an animation."""
        pose = [{"translation": np.array(n.get("translation", [0, 0, 0]), float),
                 "rotation": np.array(n.get("rotation", [0, 0, 0, 1]), float),
                 "scale": np.array(n.get("scale", [1, 1, 1]), float)}
                for n in self.doc["nodes"]]
        if name is None:
            return pose
        animation = self.animation(name)
        for channel in animation["channels"]:
            sampler = animation["samplers"][channel["sampler"]]
            times = self.read(sampler["input"])[:, 0]
            values = self.read(sampler["output"]).astype(float)
            i = int(np.clip(np.searchsorted(times, time, "right") - 1, 0, len(times) - 1))
            j = min(i + 1, len(times) - 1)
            t = 0.0 if i == j else float(np.clip((time - times[i]) / (times[j] - times[i]), 0, 1))
            a, b = values[i], values[j]
            path = channel["target"]["path"]
            if path == "rotation" and np.dot(a, b) < 0:
                b = -b
            v = a + (b - a) * t
            if path == "rotation":
                v /= np.linalg.norm(v)
            pose[channel["target"]["node"]][path] = v
        return pose

    def globals(self, pose):
        done = {}

        def of(i):
            if i not in done:
                m = np.eye(4)
                m[:3, :3] = matrix(pose[i]["rotation"]) * pose[i]["scale"]
                m[:3, 3] = pose[i]["translation"]
                done[i] = of(self.parent[i]) @ m if i in self.parent else m
            return done[i]

        return [of(i) for i in range(len(pose))]

    def at(self, pose, name):
        return self.globals(pose)[self.names[name]][:3, 3]

    def turn(self, pose, bone, m):
        """Turn a bone by the rotation `m` in the model's space."""
        i = self.names[bone]
        world = self.globals(pose)
        pose[i]["rotation"] = quaternion(
            rotation(world[self.parent[i]]).T @ m @ rotation(world[i]))

    def aim(self, pose, bone, tip, target):
        """Turn `bone` so that the point `tip` (given in its own space) heads for `target`."""
        world = self.globals(pose)[self.names[bone]]
        now = (world @ np.append(tip, 1))[:3] - world[:3, 3]
        self.turn(pose, bone, between(now, target - world[:3, 3]))

    def place(self, pose, bone, point):
        """Move a bone to `point` in the model's space."""
        i = self.names[bone]
        parent = self.globals(pose)[self.parent[i]]
        pose[i]["translation"] = (np.linalg.inv(parent) @ np.append(point, 1))[:3]


def matrix(q):
    x, y, z, w = q
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def quaternion(m):
    """Of a rotation matrix."""
    k = np.array([
        [m[0, 0] - m[1, 1] - m[2, 2], 0, 0, 0],
        [m[0, 1] + m[1, 0], m[1, 1] - m[0, 0] - m[2, 2], 0, 0],
        [m[0, 2] + m[2, 0], m[1, 2] + m[2, 1], m[2, 2] - m[0, 0] - m[1, 1], 0],
        [m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], np.trace(m)]]) / 3
    values, vectors = np.linalg.eigh(k)  # reads the lower triangle
    q = vectors[:, np.argmax(values)]
    return q if q[3] >= 0 else -q


def rotation(m):
    u, _, vt = np.linalg.svd(m[:3, :3])
    return u @ vt


def unit(v):
    return np.asarray(v, float) / np.linalg.norm(v)


def between(a, b):
    """The smallest rotation taking direction `a` to direction `b`."""
    a, b = unit(a), unit(b)
    q = np.append(np.cross(a, b), 1 + np.dot(a, b))
    return matrix(unit(q))


def about(axis, degrees):
    half = np.radians(degrees) / 2
    return matrix(np.append(unit(axis) * np.sin(half), np.cos(half)))


# pitch bends forwards, yaw turns to the zombie's left, roll tips towards its right
def pitch(d):
    return about((1, 0, 0), d)


def yaw(d):
    return about((0, 1, 0), d)


def roll(d):
    return about((0, 0, 1), d)


def family(bone):
    return bone.split(".")[0]


def character(packs, name):
    for archive in sorted(packs.glob("*.zip")):
        try:
            with zipfile.ZipFile(archive) as z:
                for entry in z.namelist():
                    if entry.endswith(CHARACTER.format(name)):
                        return Rig(json.loads(z.read(entry)))
        except zipfile.BadZipFile:
            pass
    sys.exit(f"no zip in {packs} holds {CHARACTER.format(name)}")


def base_mesh(rig, wanted, joints):
    """Triangles of the parts `wanted`: corners, a weight per joint of `joints`, part, material."""
    for node in rig.doc["nodes"]:
        if node.get("name") not in wanted or "mesh" not in node:
            continue
        skin = rig.doc["skins"][node["skin"]]
        order = [joints.index(rig.doc["nodes"][j]["name"]) for j in skin["joints"]]
        for p in rig.doc["meshes"][node["mesh"]]["primitives"]:
            a = p["attributes"]
            v = rig.read(a["POSITION"]).astype(float)
            w = rig.read(a["WEIGHTS_0"]).astype(float)
            w /= w.sum(axis=1, keepdims=True)
            full = np.zeros((len(v), len(joints)))
            index = np.array(order)[rig.read(a["JOINTS_0"]).astype(int)]
            np.add.at(full, (np.arange(len(v))[:, None], index), w)
            tri = rig.read(p["indices"])[:, 0].astype(int).reshape(-1, 3)
            yield v[tri], full[tri], node["name"], rig.doc["materials"][p["material"]]["name"]


def thicken(v, w, joints, bind):
    """Push the vertices away from the bones they hang on."""
    out = np.zeros_like(v)
    for k, bone in enumerate(joints):
        used = w[:, k] > 0
        if not used.any():
            continue
        factor = BULK.get(family(bone), 1.0)
        here = bind[bone]
        arm = family(bone) in ("Shoulder", "UpperArm", "LowerArm", "Wrist")
        axis = np.array([1.0, 0, 0]) if arm else np.array([0, 1.0, 0])
        along = ((v[used] - here) @ axis)[:, None] * axis
        off = v[used] - here - along
        out[used] += w[used, k, None] * off * (factor - 1)
        if family(bone) in ("UpperArm", "LowerArm", "Wrist") or bone[:-2].rstrip("1234") in (
                "Index", "Middle", "Ring", "Pinky", "Thumb"):
            out[used, 0] += w[used, k] * np.sign(here[0]) * SHOULDERS_OUT
    # upper arm, elbow, forearm and wrist in one smooth shape
    limb = [k for k, b in enumerate(joints) if family(b) in ("UpperArm", "LowerArm", "Wrist")]
    share = w[:, limb].sum(axis=1)
    x = np.abs(v[:, 0])
    factor = np.interp(x, *zip(*ARM))
    axis = np.column_stack([v[:, 0], np.full(len(v), bind["LowerArm.L"][1]),
                            np.interp(x, [0.42, 0.66], [bind["LowerArm.L"][2], bind["Wrist.L"][2]])])
    out += (v - axis) * ((factor - 1) * share)[:, None]
    return v + out


def square(v, neck):
    """A bigger head, pushed from round towards a box."""
    centre = (v.max(axis=0) + v.min(axis=0)) / 2
    half = np.ptp(v, axis=0) / 2
    u = (v - centre) / half
    ratio = np.linalg.norm(u, axis=1) / np.maximum(np.abs(u).max(axis=1), 1e-6)
    v = centre + (v - centre) * (1 + SQUARE * (ratio - 1))[:, None]
    # a heavy jaw
    low = np.clip((centre[1] - v[:, 1]) / half[1], 0, 1)
    v[:, 0] *= 1 + 0.34 * low
    return neck + (v - neck) * HEAD_SIZE * np.array([1.14, 0.85, 1.05])


def depth(skin, x, y):
    """How far forward the face reaches at `(x, y)`."""
    a, b, c = skin[:, 0], skin[:, 1], skin[:, 2]
    u, v = b - a, c - a
    area = u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]
    ok = np.abs(area) > 1e-12
    a, u, v, area = a[ok], u[ok], v[ok], area[ok]
    px, py = x - a[:, 0], y - a[:, 1]
    s = (px * v[:, 1] - py * v[:, 0]) / area
    t = (u[:, 0] * py - u[:, 1] * px) / area
    inside = (s >= -1e-6) & (t >= -1e-6) & (s + t <= 1 + 1e-6)
    return (a[:, 2] + s * u[:, 2] + t * v[:, 2])[inside].max()


def flatten_nose(skin, y):
    """Take the pack's thin nose off the face, around height `y`."""
    v = skin.reshape(-1, 3).copy()
    near = (np.abs(v[:, 0]) < 0.045) & (np.abs(v[:, 1] - y) < 0.07) & (v[:, 2] > 0)
    cheek = max(depth(skin, side * 0.055, y) for side in (-1, 1))
    v[near, 2] = np.minimum(v[near, 2], cheek)
    return v.reshape(-1, 3, 3)


def features(skin, x, y):
    """Eyes at `(+-x, y)` in dark sockets, a heavy brow, a big broad nose and an open mouth."""
    def on(px, py, out):
        return np.array([px, py, depth(skin, px, py) + out])

    def fan(cx, cy, rx, ry, out, colour, sides=8):
        middle = on(cx, cy, out)
        ring = [on(cx + rx * np.cos(a), cy + ry * np.sin(a), out)
                for a in np.arange(sides) / sides * 2 * np.pi]
        for i in range(sides):
            yield np.array([middle, ring[i], ring[(i + 1) % sides]]), colour

    def face(points, colour):
        for i in range(2, len(points)):
            yield np.array([points[0], points[i - 1], points[i]]), colour

    for side in (-1, 1):
        yield from fan(side * x, y, 0.038, 0.020, 0.006, "socket")
        yield from fan(side * x, y - 0.003, 0.015, 0.009, 0.010, "eye")
        yield from fan(side * (x - 0.003), y - 0.002, 0.004, 0.004, 0.013, "glint", 6)
        # the brow comes down towards the nose and overhangs the sockets
        inner, outer = side * 0.012, side * (x + 0.048)
        low = [on(inner, y + 0.004, 0.040), on(outer, y + 0.024, 0.028)]
        high = [on(inner, y + 0.040, 0.024), on(outer, y + 0.054, 0.010)]
        yield from face([low[0], low[1], high[1], high[0]], "brow")
        under = [on(inner, y + 0.015, 0.004), on(outer, y + 0.030, 0.004)]
        yield from face([low[0], under[0], under[1], low[1]], "socket")

    bridge = [on(-0.019, y - 0.002, 0.020), on(0.019, y - 0.002, 0.020)]
    tip = [on(-0.036, y - 0.060, 0.050), on(0.036, y - 0.060, 0.050)]
    wing = [on(-0.062, y - 0.085, 0.012), on(0.062, y - 0.085, 0.012)]
    base = on(0, y - 0.086, 0.032)
    yield from face([bridge[0], tip[0], tip[1], bridge[1]], "nose")
    for i in (0, 1):
        yield from face([bridge[i], wing[i], tip[i]], "brow")
        yield from face([tip[i], wing[i], base], "socket")
    yield from face([tip[0], base, tip[1]], "nose")

    # the mouth is shut, its corners turned down: points along it and half its thickness
    middle = y - 0.128
    line = [(-0.098, -0.012, 0.004), (-0.055, -0.001, 0.014), (-0.016, 0.002, 0.014),
            (0.016, 0.002, 0.014), (0.055, -0.001, 0.014), (0.098, -0.012, 0.004)]
    for (x0, y0, h0), (x1, y1, h1) in zip(line, line[1:]):
        for near, far, colour, out in ((1, 0.15, "lip", 0.018), (0.15, -0.15, "socket", 0.020),
                                       (-0.15, -1, "lip", 0.018)):
            yield from face([on(x0, middle + y0 + h0 * near, out), on(x1, middle + y1 + h1 * near, out),
                             on(x1, middle + y1 + h1 * far, out), on(x0, middle + y0 + h0 * far, out)],
                            colour)

    # blood: streaks running down, each ending in a drop
    def streak(points, width, colour):
        for i, ((x0, y0), (x1, y1)) in enumerate(zip(points, points[1:])):
            w0, w1 = width * (1 - 0.25 * i), width * (1 - 0.25 * (i + 1))
            yield from face([on(x0 - w0, y0, 0.024), on(x0 + w0, y0, 0.024),
                             on(x1 + w1, y1, 0.024), on(x1 - w1, y1, 0.024)], colour)
        yield from fan(points[-1][0], points[-1][1], width * 1.1, width * 1.4, 0.027, colour, 6)

    yield from streak([(-0.074, middle - 0.004), (-0.078, middle - 0.030)], 0.009, "blood")
    yield from face([on(-0.092, middle - 0.006, 0.024), on(-0.050, middle + 0.004, 0.024),
                     on(-0.058, middle - 0.022, 0.024)], "blood")


def crop(skin, eye_y):
    """Raise a flat top on the skull; returns the new skin and which triangles are hair."""
    v = skin.reshape(-1, 3).copy()
    top = v[:, 1].max()
    back = (v[:, 2].max() + v[:, 2].min()) / 2 - 0.02
    lift = np.clip((v[:, 1] - eye_y - 0.07) / 0.035, 0, 1)
    v[:, 1] = np.minimum(v[:, 1] + 0.018 * lift, top - 0.012)
    out = v.reshape(-1, 3, 3)
    middle = skin.mean(axis=1)
    side = np.abs(middle[:, 0]) > np.abs(skin[..., 0]).max() * 0.68
    hairy = ((middle[:, 1] > eye_y + 0.088) | ((middle[:, 2] < back) & (middle[:, 1] > eye_y - 0.02))
             | (side & (middle[:, 2] < back + 0.09) & (middle[:, 1] > eye_y + 0.02)))
    return out, hairy


def quarters(t):
    a, b, c = t
    ab, bc, ca = (a + b) / 2, (b + c) / 2, (c + a) / 2
    return [np.array(q) for q in ((a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca))]


def pad(centre, side):
    """A squarish shoulder pad: the upper part of a rounded box."""
    def point(i, j):
        a, b = i / 8 * 2 * np.pi + np.pi / 8, j / 3 * np.pi / 2
        c, s = np.cos(a), np.sin(a)
        square_ = max(abs(c), abs(s)) ** -0.7
        return centre + np.array([0.19 * c * square_ * np.cos(b) + side * 0.02,
                                  0.17 * np.sin(b) + 0.03,
                                  0.20 * s * square_ * np.cos(b)])
    for i in range(8):
        for j in range(3):
            q = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)]
            colour = "pad" if j else "rim"
            yield np.array([q[0], q[2], q[1]]), colour
            if j < 2:
                yield np.array([q[0], q[3], q[2]]), colour


def droplet(radius=0.020):
    """A falling drop, pointed at the top."""
    ring = [np.array([np.cos(a), 0, np.sin(a)]) * radius for a in np.arange(6) / 6 * 2 * np.pi]
    top, bottom = np.array([0, radius * 2.6, 0]), np.array([0, -radius, 0])
    return np.array([[p, q, r] for i in range(6)
                     for p, q, r in ((top, ring[i], ring[(i + 1) % 6]),
                                     (bottom, ring[(i + 1) % 6], ring[i]))])


def build_body(rig, head, packs_joints, bind):
    """The one skinned mesh: heavier, square headed, painted and bloodied."""
    joints = packs_joints
    pieces = {}  # colour: [(corners, weights)]
    rng = np.random.default_rng(5)
    parts = list(base_mesh(rig, ("Swat_Body", "Swat_Legs", "Swat_Feet"), joints))
    parts += list(base_mesh(head, ("Suit_Head",), joints))
    skull = np.concatenate([v.reshape(-1, 3) for v, _, part, _ in parts if part == "Suit_Head"])
    squared = square(skull, bind["Head"])
    head_parts, at = {}, 0
    for v, _, part, name in parts:
        if part == "Suit_Head":
            head_parts[name] = squared[at:at + v.shape[0] * 3].reshape(-1, 3, 3)
            at += v.shape[0] * 3
    eyes = head_parts["Eye"].reshape(-1, 3)
    eye_x, eye_y = np.abs(eyes[:, 0]).mean(), eyes[:, 1].mean()
    face = flatten_nose(head_parts["Skin"], eye_y - 0.05)
    face, hairy = crop(face, eye_y)
    start = 0
    for v, w, part, material in parts:
        count = v.shape[0] * 3
        if part == "Suit_Head":
            v = squared[start:start + count].reshape(-1, 3, 3)
            start += count
            if material in ("Eye", "Eyebrows", "Hair"):
                continue
            if material == "Skin":
                v = face
        else:
            v = thicken(v.reshape(-1, 3), w.reshape(-1, w.shape[2]), joints, bind).reshape(v.shape)
        for number, (tri, weights) in enumerate(zip(v, w)):
            colour = PAINT[part][material]
            if part == "Suit_Head" and material == "Skin" and hairy[number]:
                colour = "hair"
            if part == "Swat_Body":
                bone = joints[weights.sum(axis=0).argmax()]
                if bone.startswith("LowerArm"):
                    colour = "skin"
                # a rolled up sleeve above the elbow
                if bone.startswith(("UpperArm", "LowerArm")) and 0.36 < abs(tri[:, 0].mean()) < 0.43:
                    colour = "cuff"
            middle = tri.mean(axis=0)
            wounded = colour != "hair" and any(
                np.linalg.norm(middle - c) < r + 0.07 for c, r in SPLATS)
            if not wounded:
                pieces.setdefault(colour, []).append((tri, weights))
                continue
            for q, qw in zip(quarters(tri), quarters(weights)):
                size = 0.6 + 0.6 * rng.random()
                hit = any(np.linalg.norm(q.mean(axis=0) - c) < r * size for c, r in SPLATS)
                red = ("blood" if rng.random() < 0.6 or middle[1] < 0.9 else "gore") if hit else colour
                pieces.setdefault(red, []).append((q, qw))
    nod = np.zeros((3, len(joints)))
    nod[:, joints.index("Head")] = 1
    for tri, colour in features(face, eye_x, eye_y):
        pieces.setdefault(colour, []).append((tri, nod))
    chin = np.array([-0.078, eye_y - 0.158, depth(face, -0.078, eye_y - 0.153) + 0.02])
    for side, sign in (("L", 1), ("R", -1)):
        centre = bind["UpperArm." + side] + [sign * SHOULDERS_OUT, 0, 0]
        weight = np.zeros((3, len(joints)))
        weight[:, joints.index("UpperArm." + side)] = 0.5
        weight[:, joints.index("Shoulder." + side)] = 0.5
        for tri, colour in pad(centre, sign):
            pieces.setdefault(colour, []).append((tri, weight))
    return pieces, chin


def linear(colour):
    return [round((c / 255) ** 2.2, 4) for c in colour] + [1.0]


def material(rig, name):
    materials = rig.doc["materials"]
    for i, m in enumerate(materials):
        if m["name"] == name:
            return i
    materials.append({"name": name, "doubleSided": True, "pbrMetallicRoughness": {
        "baseColorFactor": linear(COLOURS[name]), "metallicFactor": 0, "roughnessFactor": 0.9}})
    return len(materials) - 1


def primitive(rig, corners, colour, weights=None):
    v = corners.reshape(-1, 3)
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
    attributes = {"POSITION": rig.accessor(v, "VEC3", bounds=True),
                  "NORMAL": rig.accessor(np.repeat(normal, 3, axis=0), "VEC3")}
    if weights is not None:
        w = weights.reshape(len(v), -1)
        best = np.argsort(-w, axis=1)[:, :4]
        top = np.take_along_axis(w, best, axis=1)
        top /= top.sum(axis=1, keepdims=True)
        best[top == 0] = 0
        attributes["JOINTS_0"] = rig.accessor(best, "VEC4", 5121)
        attributes["WEIGHTS_0"] = rig.accessor(top, "VEC4")
    return {"attributes": attributes, "material": material(rig, colour)}


def block(side, half):
    """A part cut out of a plate: its outline seen from the side, and half its width."""
    left = [np.array([x, y, -half]) for x, y in side]
    right = [np.array([x, y, half]) for x, y in side]
    for i in range(2, len(side)):
        yield np.array([left[0], left[i], left[i - 1]])
        yield np.array([right[0], right[i - 1], right[i]])
    for i in range(len(side)):
        j = (i + 1) % len(side)
        yield np.array([left[i], left[j], right[j]])
        yield np.array([left[i], right[j], right[i]])


def tube(x0, x1, y, radius, sides=8):
    def ring(x):
        a = (np.arange(sides) + 0.5) / sides * 2 * np.pi
        return [np.array([x, y + radius * np.sin(t), radius * np.cos(t)]) for t in a]
    a, b = ring(x0), ring(x1)
    for i in range(sides):
        j = (i + 1) % sides
        yield np.array([a[i], b[j], b[i]])
        yield np.array([a[i], a[j], b[j]])
    for i in range(2, sides):
        yield np.array([a[0], a[i], a[i - 1]])
        yield np.array([b[0], b[i - 1], b[i]])


def rifle():
    """A battle rifle pointing along +x, y up; the pistol grip is at the origin."""
    parts = {
        "gun": [
            # a deep, flat body and a square forend
            block([(-0.10, 0.038), (0.23, 0.038), (0.23, 0.142), (-0.07, 0.142),
                   (-0.10, 0.120)], 0.043),
            block([(0.23, 0.036), (0.43, 0.036), (0.46, 0.060), (0.46, 0.128),
                   (0.23, 0.128)], 0.046),
            # short stock
            block([(-0.27, -0.025), (-0.22, -0.030), (-0.10, 0.040), (-0.10, 0.118),
                   (-0.27, 0.108)], 0.032),
            # low flat handle
            block([(-0.01, 0.142), (0.02, 0.142), (0.03, 0.166), (0.00, 0.166)], 0.014),
            block([(0.17, 0.142), (0.20, 0.142), (0.19, 0.166), (0.16, 0.166)], 0.014),
            block([(-0.01, 0.160), (0.20, 0.160), (0.19, 0.176), (0.00, 0.176)], 0.018),
        ],
        "gundark": [
            # pistol grip and trigger guard
            block([(-0.030, 0.042), (0.026, 0.042), (-0.008, -0.085), (-0.064, -0.075)], 0.022),
            block([(0.022, -0.006), (0.078, -0.006), (0.078, 0.006), (0.020, 0.006)], 0.007),
            block([(0.072, -0.004), (0.084, -0.004), (0.084, 0.042), (0.072, 0.042)], 0.007),
            block([(0.040, 0.010), (0.050, 0.010), (0.046, 0.042), (0.036, 0.042)], 0.005),
            # box magazine
            block([(0.095, 0.040), (0.185, 0.040), (0.205, -0.085), (0.120, -0.095)], 0.029),
            # butt plate
            block([(-0.295, -0.032), (-0.265, -0.032), (-0.265, 0.114), (-0.295, 0.114)], 0.036),
            tube(0.46, 0.55, 0.090, 0.030),
        ],
        "gunlight": [
            tube(0.54, 0.61, 0.090, 0.040),
            block([(0.405, 0.128), (0.430, 0.128), (0.423, 0.165), (0.412, 0.165)], 0.007),
            # raised side plates and vents
            block([(-0.05, 0.075), (0.16, 0.075), (0.16, 0.112), (-0.05, 0.112)], 0.047),
        ] + [
            block([(x, 0.084), (x + 0.025, 0.084), (x + 0.040, 0.112), (x + 0.015, 0.112)], 0.049)
            for x in (0.265, 0.320, 0.375)
        ],
    }
    return {c: np.array([t for piece in p for t in piece]) * GUN_SIZE for c, p in parts.items()}


# hands on the rifle, in its space: where the palm lies, where the fingers head, where it faces
HANDS = {"R": ((-0.022, -0.020, 0.022), (1.0, -0.25, 0.0), (0.0, 0.0, -1.0)),
         "L": (None, (0.12, 0.0, 1.0), (0.0, 1.0, 0.0))}
# the left hand is placed by its knuckles: a finger's thickness under the handguard
KNUCKLES = (0.39, 0.016, 0.040)
# how far each joint bends, degrees: around the pistol grip, around the handguard
CURL = {"R": (55, 75, 60), "L": (38, 42, 24)}


def basis(forward, palm):
    f = unit(forward)
    n = unit(np.asarray(palm, float) - f * np.dot(palm, f))
    return np.column_stack([f, n, np.cross(f, n)])


def hand_in_gun(side):
    """The hand's turn from the bind pose and the wrist's place, in the rifle's space."""
    at, forward, palm = HANDS[side]
    turned = basis(forward, palm)
    # in the bind pose the fingers point out sideways and the palms down
    bind = basis((1 if side == "L" else -1, 0, 0), (0, -1, 0))
    if side == "L":
        wrist = np.array(KNUCKLES) - turned[:, 0] * 0.15 * HAND_SIZE
    else:
        wrist = (np.array(at) * GUN_SIZE - turned[:, 0] * 0.085 * HAND_SIZE
                 - turned[:, 1] * 0.035 * HAND_SIZE)
    return turned @ bind.T, wrist


class Zombie:
    """The poses, all made on the pack's skeleton."""

    def __init__(self, rig, gun, bind_turns):
        self.bind = bind_turns
        self.rig = rig
        self.gun = gun
        rest = rig.globals(rig.pose("Idle"))
        at = {n: rest[i] for n, i in rig.names.items()}
        # in each leg's own space, where its far end is
        self.ankle = {s: (np.linalg.inv(at["LowerLeg." + s]) @ np.append(at["Foot." + s][:3, 3], 1))[:3]
                      for s in "LR"}
        self.foot = {s: rotation(at["Foot." + s]) for s in "LR"}
        self.stance = {s: at["Foot." + s][:3, 3].copy() for s in "LR"}

    def tip(self, pose, bone, child):
        world = self.rig.globals(pose)
        a, b = world[self.rig.names[bone]], world[self.rig.names[child]]
        return (np.linalg.inv(a) @ b[:, 3])[:3]

    def reach(self, pose, side, target, elbow_out):
        """Two bones to a point: the elbow bends towards `elbow_out`."""
        rig = self.rig
        upper, lower, wrist = (f"{b}.{side}" for b in ("UpperArm", "LowerArm", "Wrist"))
        s, e, w = (rig.at(pose, b) for b in (upper, lower, wrist))
        a, b = np.linalg.norm(e - s), np.linalg.norm(w - e)
        way = target - s
        d = np.clip(np.linalg.norm(way), abs(a - b) + 1e-3, a + b - 1e-3)
        way = unit(way)
        along = (a * a - b * b + d * d) / (2 * d)
        bend = unit(elbow_out - way * np.dot(elbow_out, way))
        elbow = s + way * along + bend * np.sqrt(max(a * a - along * along, 0))
        rig.aim(pose, upper, self.tip(pose, upper, lower), elbow)
        rig.aim(pose, lower, self.tip(pose, lower, wrist), target)

    def wrist(self, pose, side, turned):
        """Set the hand's turn from how it lies in the bind pose."""
        rig = self.rig
        bone = "Wrist." + side
        i = rig.names[bone]
        parent = rotation(rig.globals(pose)[rig.parent[i]])
        pose[i]["rotation"] = quaternion(parent.T @ turned @ self.bind[bone])
        pose[i]["scale"] = np.full(3, HAND_SIZE)

    def fingers(self, pose, tight=1.0):
        rig = self.rig
        for side, sign in (("L", 1), ("R", -1)):
            out, palm = np.array([sign, 0, 0]), np.array([0, -1.0, 0])
            chains = [([f"{f}{k}.{side}" for k in (1, 2, 3, 4)], np.cross(out, palm),
                       (0, *CURL[side])) for f in ("Index", "Middle", "Ring", "Pinky")]
            thumb = unit(np.array([sign * 0.6, -0.2, 0.8]))
            chains.append(([f"Thumb{k}.{side}" for k in (1, 2, 3)],
                           unit(np.cross(thumb, palm + out * 0.5)), (10, 30, 35) if side == "R" else (-12, 12, 20)))
            for bones, axis, bends in chains:
                total = 0
                above = "Wrist." + side
                for bone, bend in zip(bones, bends):
                    # the index finger of the trigger hand rests a little straighter
                    less = 0.55 if side == "R" and bone.startswith("Index") else 1.0
                    before = about(axis, total) @ self.bind[above]
                    total += bend * tight * less
                    pose[rig.names[bone]]["rotation"] = quaternion(
                        before.T @ about(axis, total) @ self.bind[bone])
                    above = bone

    def spine(self, pose, hunch, twist=0.0, sway=0.0, head=(12, 0, 18)):
        """`head` is nod, turn and tilt: it juts out and lolls to one side."""
        rig = self.rig
        for bone, share in (("Abdomen", 0.5), ("Torso", 0.3), ("Chest", 0.2)):
            rig.turn(pose, bone, yaw(twist * share) @ roll(sway * share) @ pitch(hunch * share))
        nod, turn, tilt = head
        # the neck bends forwards, the head looks up out of the hunch and against the twist
        rig.turn(pose, "Neck", pitch(nod * 0.6) @ yaw(-twist * 0.5))
        rig.turn(pose, "Head", yaw(turn - twist * 0.5) @ roll(tilt) @ pitch(-hunch * 0.95))

    def hips(self, pose, side=0.0, drop=0.0):
        self.rig.place(pose, "Body", self.rig.at(pose, "Body") + [side, -drop, 0])

    def legs(self, pose, feet):
        """Put each foot at `(x, height, z, toe turned out, toe down)` from where it stands."""
        rig = self.rig
        for s, sign in (("L", 1), ("R", -1)):
            x, up, z, out, down = feet[s]
            goal = self.stance[s] + [x, up, z]
            upper, lower = "UpperLeg." + s, "LowerLeg." + s
            hip, knee = rig.at(pose, upper), rig.at(pose, lower)
            end = (rig.globals(pose)[rig.names[lower]] @ np.append(self.ankle[s], 1))[:3]
            a, b = np.linalg.norm(knee - hip), np.linalg.norm(end - knee)
            way = goal - hip
            d = np.clip(np.linalg.norm(way), abs(a - b) + 1e-3, a + b - 1e-3)
            way = unit(way)
            along = (a * a - b * b + d * d) / (2 * d)
            bend = np.array([sign * 0.25, 0, 1.0])
            bend = unit(bend - way * np.dot(bend, way))
            knee = hip + way * along + bend * np.sqrt(max(a * a - along * along, 0))
            rig.aim(pose, upper, self.tip(pose, upper, lower), knee)
            rig.aim(pose, lower, self.ankle[s], goal)
            foot = "Foot." + s
            rig.place(pose, foot, (rig.globals(pose)[rig.names[lower]]
                                   @ np.append(self.ankle[s], 1))[:3])
            i = rig.names[foot]
            parent = rotation(rig.globals(pose)[rig.parent[i]])
            pose[i]["rotation"] = quaternion(
                parent.T @ yaw(sign * out) @ pitch(down) @ self.foot[s])

    def hold(self, pose, grip, way, kick=0.0):
        """Both hands on the rifle: `grip` is from the chest, `way` is where it points."""
        rig = self.rig
        way = unit(np.array(way, float) + [0, kick, 0])
        grip = rig.at(pose, "Chest") + grip - way * kick * 0.25
        up = unit(np.array([0, 1.0, 0]) - way * way[1])
        frame = np.eye(4)
        frame[:3, :3] = np.column_stack([way, up, np.cross(way, up)])
        frame[:3, 3] = grip
        for side, elbow in (("R", (-1.0, -0.5, -0.3)), ("L", (0.7, -1.0, -0.2))):
            turned, wrist = hand_in_gun(side)
            self.reach(pose, side, grip + frame[:3, :3] @ wrist, np.array(elbow))
            self.wrist(pose, side, frame[:3, :3] @ turned)
        self.fingers(pose)
        return frame

    def carried(self, pose):
        """The rifle where the right hand has it, when the arms move on their own."""
        world = self.rig.globals(pose)[self.rig.names["Wrist.R"]]
        turned, wrist = hand_in_gun("R")
        hand = rotation(world) @ self.bind["Wrist.R"].T
        frame = np.eye(4)
        frame[:3, :3] = hand @ turned.T
        frame[:3, 3] = world[:3, 3] - frame[:3, :3] @ wrist
        return frame

    # each clip: phase 0..1 -> (pose, the rifle's place)

    def idle(self, t):
        pose = self.rig.pose("Idle", 0)
        wave = np.sin(2 * np.pi * t)
        twitch = max(0.0, 1 - abs(t - 0.62) / 0.05)
        self.hips(pose, side=0.035 * wave, drop=0.07 + 0.012 * np.sin(4 * np.pi * t))
        self.spine(pose, 24 + 4 * np.sin(4 * np.pi * t), sway=-6 * wave,
                   head=(16, 10 * twitch, 20 + 6 * wave - 34 * twitch))
        self.legs(pose, {"L": (0.07, 0, 0.08, 12, 0), "R": (-0.07, 0, -0.08, 22, 0)})
        return pose, self.hold(pose, np.array([-0.2, -0.33, 0.27]), (0.82, 0.02 + 0.04 * wave, 0.55))

    def walk(self, t):
        """A shamble: the left leg steps, the right one is stiff and dragged after it."""
        pose = self.rig.pose("Idle", 0)
        if t < 0.55:  # the step: lurch onto the left
            u = t / 0.55
            left = (0.06, 0.13 * np.sin(np.pi * u), -0.2 + 0.46 * u, 10, -12 + 20 * u)
            right = (-0.08, 0.02 * u, -0.02 - 0.22 * u, 30, 6 + 18 * u)
        else:  # the drag
            u = (t - 0.55) / 0.45
            ease = u * u * (3 - 2 * u)
            left = (0.06, 0, 0.26 - 0.46 * ease, 10, 8 - 20 * ease)
            right = (-0.08, 0.02 * (1 - u), -0.24 + 0.22 * ease, 30, 24 * (1 - ease))
        lurch = np.sin(np.pi * min(t / 0.6, 1)) - 0.5 * np.sin(np.pi * max((t - 0.6) / 0.4, 0))
        jolt = max(0.0, 1 - abs(t - 0.55) / 0.12)
        self.hips(pose, side=0.085 * lurch, drop=0.09 + 0.045 * jolt)
        self.spine(pose, 30 + 6 * jolt, twist=7 * np.cos(2 * np.pi * t), sway=-11 * lurch,
                   head=(20 + 14 * jolt, 0, 22 - 16 * jolt + 6 * lurch))
        self.legs(pose, {"L": left, "R": right})
        return pose, self.hold(pose, np.array([-0.22, -0.35 - 0.012 * jolt, 0.26]),
                               (0.8, 0.0, 0.58))

    def shoot(self, t):
        """Haul the rifle up to the hip, fire, get thrown by it."""
        pose = self.rig.pose("Idle", 0)
        ready = np.clip(t / 0.38, 0, 1)
        ready = ready * ready * (3 - 2 * ready)
        kick = max(0.0, 1 - (t - 0.42) / 0.3) if t >= 0.42 else 0.0
        self.hips(pose, drop=0.08 + 0.02 * ready)
        self.spine(pose, 24 - 8 * ready - 10 * kick, twist=-30 * ready - 8 * kick,
                   head=(14, 0, 18 - 8 * kick))
        self.legs(pose, {"L": (0.1, 0, 0.08 + 0.14 * ready, 8, 0),
                         "R": (-0.1, 0, -0.08 - 0.1 * ready, 40, 0)})
        low, high = np.array([-0.2, -0.33, 0.27]), np.array([-0.24, -0.27, 0.2])
        way = unit((0.82, 0.02, 0.55)) * (1 - ready) + np.array([0.05, -0.02, 1.0]) * ready
        return pose, self.hold(pose, low + (high - low) * ready, way, 0.22 * kick)

    def hit(self, t):
        pose = self.rig.pose("Idle", 0)
        jerk = np.sin(np.pi * min(t * 1.6, 1) / 2) if t < 0.62 else 1 - (t - 0.62) / 0.38
        self.hips(pose, side=-0.05 * jerk, drop=0.07 + 0.05 * jerk)
        self.spine(pose, 24 - 50 * jerk, twist=18 * jerk, sway=10 * jerk,
                   head=(14 - 45 * jerk, -20 * jerk, 18 + 20 * jerk))
        self.legs(pose, {"L": (0.07, 0, 0.08, 12, 0),
                         "R": (-0.09, 0, -0.08 - 0.18 * jerk, 30, 0)})
        return pose, self.hold(pose, np.array([-0.24, -0.34 + 0.06 * jerk, 0.25]),
                               (0.75, 0.1 + 0.5 * jerk, 0.55))

    def death(self, t):
        rig = self.rig
        pose = rig.pose("Death", t * rig.duration("Death"))
        limp = min(t * 2, 1)
        rig.turn(pose, "Neck", roll(14 * limp))
        rig.turn(pose, "Head", roll(24 * limp))
        for side in "LR":
            pose[rig.names["Wrist." + side]]["scale"] = np.full(3, HAND_SIZE)
        self.fingers(pose, 1 - 0.7 * limp)
        frame = self.carried(pose)
        # the hand lets go and the rifle drops flat beside the body
        fall = np.clip((t - 0.12) / 0.5, 0, 1)
        if fall > 0:
            held = rig.pose("Death", 0.12 * rig.duration("Death"))
            start = self.carried(held)
            lying = yaw(35) @ pitch(90)
            thick = -self.gun[..., 2].min()
            end = np.array([-0.55, thick + 0.01, 0.05])
            turn = between(start[:3, 0], lying[:, 0])
            angle = np.arccos(np.clip((np.trace(turn) - 1) / 2, -1, 1))
            axis = np.array([turn[2, 1] - turn[1, 2], turn[0, 2] - turn[2, 0],
                             turn[1, 0] - turn[0, 1]])
            if fall >= 1 or np.linalg.norm(axis) < 1e-6:
                frame[:3, :3] = lying
            else:
                frame[:3, :3] = about(axis, np.degrees(angle) * fall) @ start[:3, :3]
            frame[:3, 3] = start[:3, 3] + (end - start[:3, 3]) * [fall, fall * fall, fall]
        return pose, frame


# name, seconds, keys, loops
CLIPS = [("Idle", 2.0, 40, True), ("Walk", 1.15, 32, True), ("Shoot", 26 / 35, 20, False),
         ("Hit", 0.35, 10, False), ("Death", 0.8, 20, False)]


def animate(rig, zombie, joint_nodes, rifle_node, drops, chin):
    """`chin` is where the drops start, in the head bone's space."""
    made = []
    wrist = rig.names["Wrist.R"]
    for name, seconds, keys, loops in CLIPS:
        times = [seconds * i / (keys - 1) for i in range(keys)]
        poses = []
        for i in range(keys):
            pose, frame = getattr(zombie, name.lower())(i / (keys - 1) % 1 if loops else i / (keys - 1))
            local = np.linalg.inv(rig.globals(pose)[wrist]) @ frame
            size = np.linalg.norm(local[:3, :3], axis=0)
            pose[rifle_node] = {"translation": local[:3, 3], "scale": size,
                                "rotation": quaternion(rotation(local))}
            world = rig.globals(pose)
            start = (world[rig.names["Head"]] @ np.append(chin, 1))[:3]
            for k, node in enumerate(drops):
                # swells on the chin, then falls; whole turns per clip, so that loops join up
                turns = max(1, round(seconds / 0.9))
                phase = (i / (keys - 1) * turns + k / len(drops)) % 1
                swell = min(phase / 0.45, 1)
                fall = max(phase - 0.45, 0) / 0.55
                size = 0.001 if name == "Death" or phase > 0.95 else max(swell, 0.001)
                pose[node] = {"translation": start - [0, 0.75 * fall * fall, 0],
                              "rotation": np.array([0, 0, 0, 1.0]), "scale": np.full(3, size)}
            poses.append(pose)
        stamp = rig.accessor(times, "SCALAR", bounds=True)
        animation = {"name": name, "samplers": [], "channels": []}
        for node in joint_nodes + [rifle_node] + drops:
            for path, kind in (("translation", "VEC3"), ("rotation", "VEC4"), ("scale", "VEC3")):
                values = np.array([p[node][path] for p in poses])
                if path == "rotation":
                    for i in range(1, len(values)):
                        if values[i] @ values[i - 1] < 0:
                            values[i] = -values[i]
                animation["channels"].append(
                    {"sampler": len(animation["samplers"]),
                     "target": {"node": node, "path": path}})
                animation["samplers"].append({"input": stamp, "interpolation": "LINEAR",
                                              "output": rig.accessor(values, kind)})
        made.append(animation)
    rig.doc["animations"] = made


# frames the game gets of each clip, and map units per metre (hunched, the zombie stands about as tall as the player)
FRAMES = {"Idle": 16, "Walk": 16, "Shoot": 14, "Hit": 4, "Death": 10}
UNITS = 38


def posed(rig, pose):
    """Every triangle of the rig in `pose`: corners, and a colour each."""
    world = rig.globals(pose)
    corners, colours = [], []
    for n, node in enumerate(rig.doc["nodes"]):
        if "mesh" not in node:
            continue
        for p in rig.doc["meshes"][node["mesh"]]["primitives"]:
            a = p["attributes"]
            v = rig.read(a["POSITION"])
            if "skin" in node:
                skin = rig.doc["skins"][node["skin"]]
                inverse = rig.read(skin["inverseBindMatrices"]).reshape(-1, 4, 4)
                bones = np.array([world[j] @ inverse[k].T for k, j in enumerate(skin["joints"])])
                m = np.einsum("vk,vkij->vij", rig.read(a["WEIGHTS_0"]),
                              bones[rig.read(a["JOINTS_0"]).astype(int)])
            else:
                m = np.broadcast_to(world[n], (len(v), 4, 4))
            at = np.einsum("vij,vj->vi", m[:, :3, :3], v) + m[:, :3, 3]
            colour = rig.doc["materials"][p["material"]]["pbrMetallicRoughness"]["baseColorFactor"]
            corners.append(at.reshape(-1, 3, 3))
            colours.append(np.tile(np.array(colour[:3]) ** (1 / 2.2), (len(at) // 3, 1)))
    return np.concatenate(corners), np.concatenate(colours)


def bake(rig, out):
    """The animations as the game draws them, with the light baked into the colours."""
    light = np.array([0.4, 0.75, 0.5])
    light /= np.linalg.norm(light)
    frames = []
    for name, seconds, _, loops in CLIPS:
        count = FRAMES[name]
        for i in range(count):
            t = i / count if loops else i / (count - 1)
            pose = rig.pose(name, t * seconds)
            corners, colours = posed(rig, pose)
            normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
            normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
            shade = 0.6 + 0.6 * np.maximum(normal @ light, 0)
            colour = np.clip(colours * shade[:, None], 0, 1)
            # the muzzle flashes while the gun kicks
            flash = np.zeros((8, 3, 3))
            if name == "Shoot" and 0.39 <= t <= 0.62:
                gun = rig.globals(pose)[rig.names["Rifle"]]
                tip = (gun @ [0.68 * GUN_SIZE, 0.09 * GUN_SIZE, 0, 1])[:3]
                ahead = unit(gun[:3, 0])
                side, up = unit(gun[:3, 2]), unit(gun[:3, 1])
                ring = [tip + side * 0.09, tip + up * 0.09, tip - side * 0.09, tip - up * 0.09]
                for k in range(4):
                    flash[k] = [ring[k], ring[(k + 1) % 4], tip + ahead * 0.26]
                    flash[k + 4] = [ring[(k + 1) % 4], ring[k], tip - ahead * 0.06]
            else:
                flash[:] = corners[0, 0]
            corners = np.concatenate([corners, flash])
            colour = np.concatenate([colour, np.tile([1.0, 0.8, 0.25], (8, 1))])
            at = corners.reshape(-1, 3)[:, [2, 0, 1]] * UNITS
            frames.append(np.column_stack([at, np.repeat(colour, 3, axis=0)]).astype("<f4"))
    header = struct.pack(f"<{2 + len(CLIPS)}I", len(frames[0]), len(CLIPS),
                         *(FRAMES[c[0]] for c in CLIPS))
    out.write_bytes(header + b"".join(f.tobytes() for f in frames))


def compact(rig):
    """Keep only what is still referred to."""
    doc = rig.doc
    used = []
    for m in doc["meshes"]:
        for p in m["primitives"]:
            used += list(p["attributes"].values())
            if "indices" in p:
                used.append(p["indices"])
    used += [s["inverseBindMatrices"] for s in doc["skins"]]
    used += [s[k] for a in doc["animations"] for s in a["samplers"] for k in ("input", "output")]
    number, accessors, views, data = {}, [], [], bytearray()
    for old in dict.fromkeys(used):
        entry = dict(doc["accessors"][old])
        array = rig.read(old)
        data += bytes(-len(data) % 4)
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": array.nbytes})
        data += array.tobytes()
        entry["bufferView"] = len(views) - 1
        entry.pop("byteOffset", None)
        number[old] = len(accessors)
        accessors.append(entry)
    for m in doc["meshes"]:
        for p in m["primitives"]:
            p["attributes"] = {k: number[v] for k, v in p["attributes"].items()}
            if "indices" in p:
                p["indices"] = number[p["indices"]]
    for s in doc["skins"]:
        s["inverseBindMatrices"] = number[s["inverseBindMatrices"]]
    for a in doc["animations"]:
        for s in a["samplers"]:
            s["input"], s["output"] = number[s["input"]], number[s["output"]]
    doc["accessors"], doc["bufferViews"] = accessors, views
    doc["buffers"] = [{"byteLength": len(data), "uri": "data:application/octet-stream;base64,"
                       + base64.b64encode(data).decode()}]


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    packs, out = Path(sys.argv[1]), Path(sys.argv[2])
    rig, head = character(packs, "Swat"), character(packs, "Suit")
    doc = rig.doc
    nodes = doc["nodes"]
    skin = doc["skins"][0]
    joint_nodes = list(skin["joints"])
    joints = [nodes[j]["name"] for j in joint_nodes]
    inverse = rig.read(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    bind = {n: np.linalg.inv(m)[:3, 3] for n, m in zip(joints, inverse)}

    # the arms move out to make room for the chest
    for side, sign in (("L", 1), ("R", -1)):
        i = rig.names["UpperArm." + side]
        world = rig.globals(rig.pose())[rig.parent[i]]
        shift = np.linalg.inv(world[:3, :3]) @ [sign * SHOULDERS_OUT, 0, 0]
        nodes[i]["translation"] = (np.array(nodes[i].get("translation", [0, 0, 0])) + shift).tolist()
        for a in doc["animations"]:
            for c in a["channels"]:
                if c["target"] == {"node": i, "path": "translation"}:
                    s = a["samplers"][c["sampler"]]
                    s["output"] = rig.accessor(rig.read(s["output"]) + shift, "VEC3")
    moved = inverse.copy()
    for k, name in enumerate(joints):
        chain = joint_nodes[k]
        while chain in rig.parent and not nodes[chain]["name"].startswith("UpperArm"):
            chain = rig.parent[chain]
        if nodes[chain]["name"].startswith("UpperArm"):
            back = np.eye(4)
            back[0, 3] = -SHOULDERS_OUT * np.sign(bind[name][0])
            moved[k] = inverse[k] @ back
    skin["inverseBindMatrices"] = rig.accessor(
        moved.transpose(0, 2, 1).reshape(-1, 16), "MAT4")

    pieces, chin = build_body(rig, head, joints, bind)
    doc["materials"], doc["images"], doc["textures"] = [], [], []
    body = [primitive(rig, np.array([t for t, _ in p]), colour, np.array([w for _, w in p]))
            for colour, p in pieces.items()]
    parts = rifle()
    gun = np.concatenate(list(parts.values()))
    doc["meshes"] = [{"name": "Zombieman", "primitives": body},
                     {"name": "Rifle",
                      "primitives": [primitive(rig, p, c) for c, p in parts.items()]},
                     {"name": "Drop", "primitives": [primitive(rig, droplet(), "gore")]}]
    for n in nodes:
        n.pop("mesh", None)
        n.pop("skin", None)
    armature = rig.names["CharacterArmature"]
    nodes.append({"name": "Zombieman", "mesh": 0, "skin": 0})
    nodes.append({"name": "Rifle", "mesh": 1})
    skinned, held = len(nodes) - 2, len(nodes) - 1
    # the pack's own mesh nodes are left as empty names: take them out of the tree
    spare = {i for i, n in enumerate(nodes)
             if n.get("name", "").startswith(("Swat_", "Pistol"))}
    nodes[armature]["children"] = [c for c in nodes[armature]["children"] if c not in spare]
    nodes[armature]["children"].append(skinned)
    nodes[rig.names["Wrist.R"]].setdefault("children", []).append(held)
    rig.parent[skinned], rig.parent[held] = armature, rig.names["Wrist.R"]
    rig.names["Rifle"] = held
    doc["skins"] = [skin]
    k = joints.index("Head")
    local_chin = (moved[k] @ np.append(chin, 1))[:3]
    at_rest = (rig.globals(rig.pose())[rig.names["Head"]] @ np.append(local_chin, 1))[:3]
    drops = []
    for i in range(2):
        nodes.append({"name": f"Drop{i + 1}", "mesh": 2, "translation": at_rest.tolist()})
        drops.append(len(nodes) - 1)
        doc["scenes"][0]["nodes"].append(drops[-1])
    for key in ("images", "textures"):
        doc.pop(key)
    doc.pop("samplers", None)

    bind_turns = {n: rotation(np.linalg.inv(m)) for n, m in zip(joints, inverse)}
    for side in "LR":
        nodes[rig.names["Wrist." + side]]["scale"] = [HAND_SIZE] * 3
    animate(rig, Zombie(rig, gun, bind_turns), joint_nodes, held, drops, local_chin)
    compact(rig)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(doc))
    # read it back: compacting has renumbered what the reader remembered
    bake(Rig(json.loads(out.read_text())), out.with_name("zombie.mesh"))
    triangles = sum(len(p) for p in pieces.values()) + len(gun)
    print(f"{triangles} triangles, {len(joints)} bones, "
          f"{', '.join(c[0] for c in CLIPS)} -> {out}")


if __name__ == "__main__":
    main()
