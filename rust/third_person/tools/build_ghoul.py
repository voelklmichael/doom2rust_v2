#!/usr/bin/env python3
"""The Gallwretch: an eyeless, ash-grey bile thrower (the imp's role). An original design.

Usage: build_ghoul.py OUTDIR

Writes gallwretch.gltf (one skinned body; Idle, Walk, Shoot, Hit, Death),
gallwretch.mesh (baked frames, laid out like zombie.mesh) and gallwretch.png.
"""

import base64
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.dont_write_bytecode = True
import build_cast as bc
from build_cast import TAU, blob, pulse, rod, rot, unit

VOXEL = 0.03
BLEND = 0.045
COLOURS = {
    "ash": (142, 136, 130), "ashdark": (90, 84, 86), "belly": (168, 156, 138),
    "raw": (140, 34, 30), "gum": (96, 28, 40), "bone": (218, 206, 170), "claw": (48, 38, 36),
    "lit_bile": (196, 232, 40), "lit_vein": (150, 180, 30),
}
# joint: parent, place
JOINTS = {
    "root": (None, (0, 0, 0)), "pelvis": ("root", (0, 0.72, -0.08)), "spine": ("pelvis", (0, 0.90, -0.07)),
    "chest": ("spine", (0, 1.09, 0.0)), "neck": ("chest", (0, 1.23, 0.10)), "head": ("neck", (0, 1.31, 0.24)),
    "jaw": ("head", (0, 1.25, 0.28)),
    "thigh_l": ("pelvis", (0.13, 0.70, -0.08)), "shin_l": ("thigh_l", (0.19, 0.46, 0.15)),
    "foot_l": ("shin_l", (0.19, 0.21, -0.13)),
    "thigh_r": ("pelvis", (-0.13, 0.70, -0.08)), "shin_r": ("thigh_r", (-0.19, 0.46, 0.15)),
    "foot_r": ("shin_r", (-0.19, 0.21, -0.13)),
    "arm_l": ("chest", (0.24, 1.14, 0.02)), "fore_l": ("arm_l", (0.37, 0.90, -0.03)),
    "hand_l": ("fore_l", (0.38, 0.66, 0.12)),
    "arm_r": ("chest", (-0.28, 1.15, 0.0)), "fore_r": ("arm_r", (-0.47, 0.88, -0.05)),
    "hand_r": ("fore_r", (-0.51, 0.55, 0.10)), "glob": ("hand_r", (-0.53, 0.40, 0.20)),
}
# flesh: bone, from, to, radius at each end
FLESH = [
    ("pelvis", (0, 0.70, -0.09), (0, 0.82, -0.08), 0.14, 0.11),
    ("spine", (0, 0.82, -0.08), (0, 1.00, -0.05), 0.095, 0.13),
    ("chest", (0, 1.04, -0.06), (0, 1.17, -0.03), 0.18, 0.19),
    ("chest", (-0.18, 1.16, -0.02), (0.16, 1.15, 0.0), 0.12, 0.09),
    ("chest", (0, 1.06, 0.12), (0, 1.02, 0.13), 0.12, 0.11),  # the bile sac
    ("neck", (0, 1.19, 0.05), (0, 1.29, 0.22), 0.085, 0.07),
    ("head", (0, 1.34, 0.29), (0, 1.46, 0.05), 0.11, 0.055),  # a long blind skull
    ("head", (0, 1.31, 0.30), (0, 1.31, 0.37), 0.095, 0.082),
    ("jaw", (0, 1.22, 0.29), (0, 1.19, 0.40), 0.062, 0.045),
    ("arm_r", JOINTS["arm_r"][1], JOINTS["fore_r"][1], 0.11, 0.065),
    ("fore_r", JOINTS["fore_r"][1], JOINTS["hand_r"][1], 0.075, 0.095),
    ("hand_r", JOINTS["hand_r"][1], (-0.52, 0.45, 0.15), 0.09, 0.07),
    ("arm_l", JOINTS["arm_l"][1], JOINTS["fore_l"][1], 0.062, 0.038),
    ("fore_l", JOINTS["fore_l"][1], JOINTS["hand_l"][1], 0.045, 0.038),
    ("hand_l", JOINTS["hand_l"][1], (0.38, 0.58, 0.16), 0.046, 0.032),
]
for _s, _side in ((1, "l"), (-1, "r")):
    FLESH += [("thigh_" + _side, JOINTS["thigh_" + _side][1], JOINTS["shin_" + _side][1], 0.105, 0.058),
              ("shin_" + _side, JOINTS["shin_" + _side][1], JOINTS["foot_" + _side][1], 0.064, 0.036),
              ("foot_" + _side, JOINTS["foot_" + _side][1], (_s * 0.20, 0.05, 0.03), 0.045, 0.05)]
BONES = list(JOINTS)


def distances(points):
    """From each point to the skin of each piece of flesh."""
    out = []
    for _, a, b, r0, r1 in FLESH:
        a, b = np.array(a, float), np.array(b, float)
        t = np.clip((points - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        out.append(np.linalg.norm(points - a - t[:, None] * (b - a), axis=1) - (r0 + (r1 - r0) * t))
    return np.array(out)


def field(points):
    d = distances(points)
    low = d.min(axis=0)
    return low - BLEND * np.log(np.exp(-(d - low) / BLEND).sum(axis=0)) * 0.6


def surface():
    """Naive surface nets over the flesh: vertices and triangles."""
    low, high = np.array([-0.75, -0.04, -0.35]), np.array([0.6, 1.62, 0.55])
    shape = np.ceil((high - low) / VOXEL).astype(int) + 1
    grid = np.stack(np.meshgrid(*[np.arange(n) for n in shape], indexing="ij"), axis=-1)
    value = field((low + grid.reshape(-1, 3) * VOXEL)).reshape(shape)
    inside = value < 0
    total, count = np.zeros((*(shape - 1), 3)), np.zeros(shape - 1)
    corners = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    for a in corners:
        for axis in range(3):
            if a[axis]:
                continue
            b = tuple(1 if n == axis else a[n] for n in range(3))
            sa = tuple(slice(o, o + n - 1) for o, n in zip(a, shape))
            sb = tuple(slice(o, o + n - 1) for o, n in zip(b, shape))
            cross = inside[sa] != inside[sb]
            t = np.where(cross, value[sa] / np.where(cross, value[sa] - value[sb], 1), 0)
            point = np.array(a, float) + t[..., None] * (np.array(b) - a)
            total += np.where(cross[..., None], point, 0)
            count += cross
    number = np.full(count.shape, -1)
    cells = np.argwhere(count > 0)
    number[count > 0] = np.arange(len(cells))
    verts = low + (cells + total[count > 0] / count[count > 0][:, None]) * VOXEL
    faces = []
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        step = np.eye(3, dtype=int)
        first = inside[tuple(slice(0, -1) if n == axis else slice(None) for n in range(3))]
        second = inside[tuple(slice(1, None) if n == axis else slice(None) for n in range(3))]
        for edge in np.argwhere(first != second):
            if edge[u] == 0 or edge[v] == 0 or edge[u] >= shape[u] - 1 or edge[v] >= shape[v] - 1:
                continue
            quad = [number[tuple(edge - a * step[u] - b * step[v])] for a, b in ((1, 1), (0, 1), (0, 0), (1, 0))]
            if not inside[tuple(edge)]:
                quad = quad[::-1]
            faces += [(quad[0], quad[1], quad[2]), (quad[0], quad[2], quad[3])]
    faces = np.array(faces)
    edges = np.concatenate([faces[:, [0, 1]], faces[:, [1, 2]], faces[:, [2, 0]]])
    edges = np.concatenate([edges, edges[:, ::-1]])
    for _ in range(3):  # take the steps of the grid out of the skin
        total, count = np.zeros_like(verts), np.zeros(len(verts))
        np.add.at(total, edges[:, 0], verts[edges[:, 1]])
        np.add.at(count, edges[:, 0], 1)
        verts = verts + 0.6 * (total / np.maximum(count, 1)[:, None] - verts)
    return verts, faces


def weights_of(verts):
    d = distances(verts)
    near = np.exp(-(d - d.min(axis=0)) / 0.022)
    w = np.zeros((len(verts), len(BONES)))
    for (bone, *_), row in zip(FLESH, near):
        w[:, BONES.index(bone)] = np.maximum(w[:, BONES.index(bone)], row)
    best = np.argsort(-w, axis=1)[:, :4]
    out = np.zeros_like(w)
    np.put_along_axis(out, best, np.take_along_axis(w, best, 1), 1)
    return out / out.sum(axis=1, keepdims=True)


def noise(p, scale, seed):
    rng = np.random.default_rng(seed)
    total = 0
    for _ in range(5):
        way = unit(rng.normal(size=3)) * scale * rng.uniform(0.7, 1.4)
        total = total + np.sin(p @ way + rng.uniform(0, TAU))
    return total / 5


def paint(tris):
    """A colour name for each triangle of the body."""
    p = tris.mean(axis=1)
    normal = np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0])
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
    colour = np.full(len(p), "ash", object)
    colour[(noise(p, 16, 1) > 0.22) | (normal[:, 2] < -0.55)] = "ashdark"
    colour[(normal[:, 2] > 0.5) & (np.abs(p[:, 0]) < 0.15) & (p[:, 1] > 0.68) & (p[:, 1] < 1.0)] = "belly"
    colour[(noise(p, 27, 7) > 0.46)] = "raw"
    sac = np.linalg.norm((p - [0, 1.04, 0.23]) / [1.0, 1.0, 1.2], axis=1)
    front = p[:, 2] > 0.08
    colour[(sac < 0.15) & front] = "lit_vein"
    colour[(sac < 0.115) & front] = "lit_bile"
    colour[(sac >= 0.15) & (sac < 0.175) & front] = "raw"  # where the skin has split around it
    colour[(p[:, 1] > 1.17) & (p[:, 1] < 1.30) & (p[:, 2] > 0.31)] = "gum"
    colour[p[:, 1] < 0.09] = "claw"
    return list(colour)


def extras():
    """Rigid details: bone, colour, triangles."""
    out = []

    def add(bone, colour, *shapes):
        out.extend((bone, colour, s) for s in shapes)

    # two rings of teeth around the gaping mouth
    for k in range(9):
        x = (k - 4) / 4 * 0.066
        front = 0.452 - 2.6 * x * x
        add("head", "bone", rod((x, 1.280, front - 0.012), (x * 1.06, 1.222 - 0.016 * (k % 2), front), 0.012, 0.001, 4))
        if k < 8:
            x += 0.008
            add("jaw", "bone", rod((x * 0.8, 1.200, front - 0.028), (x * 0.85, 1.262 + 0.012 * (k % 2), front - 0.01), 0.010, 0.001, 4))
    # nostril slits where eyes would be looked for
    for s in (1, -1):
        add("head", "claw", rod((s * 0.018, 1.345, 0.463), (s * 0.030, 1.385, 0.447), 0.009, 0.003, 4))
        add("head", "ashdark", rod((s * 0.09, 1.34, 0.30), (s * 0.085, 1.42, 0.12), 0.024, 0.006, 5))
    # the spine breaking through the back
    for bone, y, z, size in (("pelvis", 0.80, -0.19, 0.07), ("spine", 0.91, -0.17, 0.09), ("chest", 1.03, -0.23, 0.12),
                             ("chest", 1.15, -0.21, 0.15), ("chest", 1.27, -0.14, 0.11), ("neck", 1.32, 0.07, 0.07)):
        add(bone, "bone", rod((0, y, z + 0.02), (0, y + size * 0.6, z - size), size * 0.28, 0.003, 5))
    # hooked claws
    for bone, hand, size in (("hand_r", (-0.52, 0.43, 0.16), 1.0), ("hand_l", (0.38, 0.57, 0.17), 0.65)):
        for k in (-1, 0, 1):
            root = np.array(hand) + np.array([0.045 * k, 0, 0.01]) * size
            mid = root + np.array([0.012 * k, -0.085, 0.045]) * size
            add(bone, "claw", rod(root, mid, 0.022 * size, 0.014 * size, 5),
                rod(mid, mid + np.array([0, -0.055, -0.01]) * size, 0.014 * size, 0.001, 5))
    for s, side in ((1, "l"), (-1, "r")):
        for k in (-1, 0, 1):
            root = np.array([s * 0.20 + 0.035 * k, 0.05, 0.04])
            add("foot_" + side, "claw", rod(root, root + [0.03 * k, -0.04, 0.11], 0.022, 0.002, 5))
    add("glob", "lit_bile", blob(JOINTS["glob"][1], 0.11, 0.11, 0.11, 9, 6))
    for k in range(4):
        way = unit([np.cos(k * 2.3), np.sin(k * 1.7), np.cos(k * 3.1)])
        add("glob", "lit_vein", blob(np.array(JOINTS["glob"][1]) + way * 0.11, 0.04, 0.04, 0.04, 6, 4))
    return out


class Ghoul(bc.Model):
    def __init__(self):
        super().__init__("gallwretch", "Gallwretch", "bile thrower (imp's role)", COLOURS)
        self.joints = {n: (p, np.array(at, float)) for n, (p, at) in JOINTS.items()}
        verts, faces = surface()
        w = weights_of(verts)
        tris, weight = verts[faces], w[faces]
        colour = paint(tris)
        for bone, name, shape in extras():
            tris = np.concatenate([tris, shape])
            one = np.zeros((len(shape), 3, len(BONES)))
            one[..., BONES.index(bone)] = 1
            weight = np.concatenate([weight, one])
            colour += [name] * len(shape)
        self.rest, self.weight, self.colour = tris, weight, colour
        self.clips = {n: getattr(self, n.lower()) for n in CLIPS}

    def pose(self, clip, t):
        """As the other models, with a size for the glob; the lowest point rests on the floor."""
        moves = self.clips[clip](t)
        pose = {j: (moves.get(j, {}).get("turn", np.eye(3)) * moves.get(j, {}).get("size", 1.0),
                    np.array(moves.get(j, {}).get("shift", (0, 0, 0)), float)) for j in self.joints}
        if "glob" not in moves:
            pose["glob"] = (np.eye(3) * 0.001, np.zeros(3))
        lowest = self.skin(pose)[..., 1].min()
        turn, shift = pose["root"]
        pose["root"] = (turn, shift - [0, lowest, 0])
        return pose

    def skin(self, pose):
        world = self.world(pose)
        v, w = self.rest.reshape(-1, 3), self.weight.reshape(-1, len(BONES))
        out = np.zeros_like(v)
        for k, bone in enumerate(BONES):
            used = w[:, k] > 0
            if used.any():
                m, p = world[bone]
                out[used] += w[used, k, None] * ((v[used] - self.joints[bone][1]) @ m.T + p)
        return out.reshape(-1, 3, 3)

    def triangles(self, clip="Idle", t=0.0):
        return self.skin(self.pose(clip, t)), self.colour

    # ---- clips: phase 0..1 -> what each joint does

    def idle(self, t):
        wave, twitch = np.sin(TAU * t), pulse(t, 0.62, 0.07)
        return {"chest": bc.move(rot(x=3 * np.sin(2 * TAU * t))), "neck": bc.move(rot(y=10 * wave)),
                "head": bc.move(rot(y=16 * wave - 30 * twitch, z=18 * twitch)),
                "jaw": bc.move(rot(x=9 + 7 * np.sin(2 * TAU * t))),
                "arm_r": bc.move(rot(x=3 * wave)), "arm_l": bc.move(rot(x=-5 * wave)),
                "hand_l": bc.move(rot(x=-25 * twitch))}

    def walk(self, t):
        """A loping prowl, head low and searching."""
        out = {}
        for side, phase in (("l", 0.0), ("r", 0.5)):
            a = TAU * (t + phase)
            swing, lift = np.sin(a), max(0.0, np.cos(a))
            out["thigh_" + side] = bc.move(rot(x=-30 * swing - 16 * lift))
            out["shin_" + side] = bc.move(rot(x=30 * lift))
            out["foot_" + side] = bc.move(rot(x=30 * swing - 8 * lift))
        a = TAU * t
        out["pelvis"] = bc.move(rot(x=10, y=9 * np.sin(a), z=5 * np.cos(a)), (0, 0.03 * np.cos(2 * a), 0))
        out["chest"] = bc.move(rot(x=8, y=-16 * np.sin(a)))
        out["neck"] = bc.move(rot(x=8, y=14 * np.sin(a + 1)))
        out["head"] = bc.move(rot(x=-18, z=8 * np.sin(2 * a)))
        out["jaw"] = bc.move(rot(x=12))
        out["arm_r"] = bc.move(rot(x=24 * np.sin(a)))
        out["fore_r"] = bc.move(rot(x=-16 - 10 * np.sin(a)))
        out["arm_l"] = bc.move(rot(x=-36 * np.sin(a)))
        return out

    def shoot(self, t):
        """Retch bile into the big hand, wind up, hurl."""
        smooth = lambda u: u * u * (3 - 2 * u)
        back = smooth(np.clip(t / 0.45, 0, 1)) * (1 - smooth(np.clip((t - 0.5) / 0.14, 0, 1)))
        throw = smooth(np.clip((t - 0.5) / 0.14, 0, 1)) * (1 - smooth(np.clip((t - 0.78) / 0.22, 0, 1)))
        out = {"chest": bc.move(rot(x=-14 * back + 22 * throw, y=-34 * back + 30 * throw)),
               "pelvis": bc.move(rot(y=-12 * back + 10 * throw)),
               "neck": bc.move(rot(y=24 * back - 20 * throw)),
               "head": bc.move(rot(x=-16 * back)), "jaw": bc.move(rot(x=10 + 30 * max(back, throw))),
               "arm_r": bc.move(rot(x=85 * back - 105 * throw, z=-55 * back - 20 * throw)),
               "fore_r": bc.move(rot(x=-65 * back - 5 * throw)),
               "arm_l": bc.move(rot(x=-62 * back + 30 * throw, z=18 * back)),
               "thigh_l": bc.move(rot(x=-18 * throw)), "thigh_r": bc.move(rot(x=16 * throw))}
        if 0.14 < t < 0.6:
            out["glob"] = {"size": float(np.clip((t - 0.14) / 0.28, 0.05, 1))}
        return out

    def hit(self, t):
        k = np.sin(np.pi * min(t * 1.3, 1))
        return {"pelvis": bc.move(rot(x=-12 * k), (0, 0, -0.06 * k)), "chest": bc.move(rot(x=-26 * k, y=20 * k)),
                "head": bc.move(rot(x=-34 * k, z=-20 * k)), "jaw": bc.move(rot(x=10 + 34 * k)),
                "arm_r": bc.move(rot(x=-20 * k, z=-34 * k)), "arm_l": bc.move(rot(x=-34 * k, z=48 * k)),
                "thigh_r": bc.move(rot(x=18 * k)), "shin_r": bc.move(rot(x=14 * k))}

    def death(self, t):
        """Knees give, then flat on its face; the sac bursts into a slack sprawl."""
        buckle = np.clip(t / 0.42, 0, 1) ** 2
        fall = np.clip((t - 0.3) / 0.6, 0, 1) ** 2
        out = {"root": bc.move(rot(x=86 * fall), (0, 0, -0.65 * fall)),
               "pelvis": bc.move(rot(x=-14 * buckle * (1 - fall))),
               "chest": bc.move(rot(x=20 * buckle - 18 * fall, y=12 * fall)),
               "neck": bc.move(rot(x=18 * buckle - 40 * fall)),
               "head": bc.move(rot(y=55 * fall, z=20 * fall)), "jaw": bc.move(rot(x=10 + 28 * buckle)),
               "arm_r": bc.move(rot(x=-162 * fall, z=-30 * fall)), "arm_l": bc.move(rot(x=6 * fall, z=34 * fall)),
               "fore_r": bc.move(rot(x=-40 * buckle * (1 - fall)))}
        for side, s in (("l", 1), ("r", -1)):
            out["thigh_" + side] = bc.move(rot(x=-52 * buckle * (1 - fall) + 6 * fall, z=s * 14 * fall))
            out["shin_" + side] = bc.move(rot(x=62 * buckle * (1 - fall) - 8 * fall))
            out["foot_" + side] = bc.move(rot(x=-20 * buckle * (1 - fall) + 40 * fall))
        return out


# name: seconds, keys, loops, frames baked for the game
CLIPS = {"Idle": (2.2, 45, True, 16), "Walk": (1.0, 33, True, 16), "Shoot": (0.75, 31, False, 14),
         "Hit": (0.35, 12, False, 4), "Death": (0.9, 30, False, 10)}
UNITS = 38


def write_gltf(model, out):
    data = bytearray()
    views, accessors = [], []

    def accessor(array, kind, component=5126, bounds=False):
        array = np.ascontiguousarray(array, "<f4" if component == 5126 else "u1")
        data.extend(bytes(-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": array.nbytes})
        data.extend(array.tobytes())
        entry = {"bufferView": len(views) - 1, "count": len(array), "type": kind, "componentType": component}
        if bounds:
            flat = array.reshape(len(array), -1)
            entry["min"], entry["max"] = flat.min(axis=0).tolist(), flat.max(axis=0).tolist()
        accessors.append(entry)
        return len(accessors) - 1

    materials, primitives = [], []
    colour = np.array(model.colour)
    for name, rgb in model.colours.items():
        linear = [round((c / 255) ** 2.2, 4) for c in rgb]
        material = {"name": name, "pbrMetallicRoughness": {
            "baseColorFactor": linear + [1.0], "metallicFactor": 0, "roughnessFactor": 0.85}}
        if name.startswith("lit_"):
            material["emissiveFactor"] = linear
        materials.append(material)
        t = model.rest[colour == name]
        if not len(t):
            continue
        w = model.weight[colour == name].reshape(-1, len(BONES))
        best = np.argsort(-w, axis=1)[:, :4]
        top = np.take_along_axis(w, best, 1)
        best[top == 0] = 0
        normal = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
        normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
        primitives.append({"material": len(materials) - 1, "attributes": {
            "POSITION": accessor(t.reshape(-1, 3), "VEC3", bounds=True),
            "NORMAL": accessor(np.repeat(normal, 3, axis=0), "VEC3"),
            "JOINTS_0": accessor(best, "VEC4", 5121), "WEIGHTS_0": accessor(top, "VEC4")}})

    nodes = []
    for name in BONES:
        parent, at = model.joints[name]
        node = {"name": name, "translation": (at - (model.joints[parent][1] if parent else 0)).tolist()}
        children = [i for i, n in enumerate(BONES) if model.joints[n][0] == name]
        if children:
            node["children"] = children
        nodes.append(node)
    nodes.append({"name": "Gallwretch", "mesh": 0, "skin": 0})
    inverse = np.tile(np.eye(4), (len(BONES), 1, 1))
    for k, name in enumerate(BONES):
        inverse[k, :3, 3] = -model.joints[name][1]
    skin = {"joints": list(range(len(BONES))),
            "inverseBindMatrices": accessor(inverse.transpose(0, 2, 1).reshape(-1, 16), "MAT4")}

    animations = []
    for clip, (seconds, keys, loops, _) in CLIPS.items():
        poses = [model.pose(clip, i / (keys - 1) % 1 if loops else i / (keys - 1)) for i in range(keys)]
        stamp = accessor(np.linspace(0, seconds, keys), "SCALAR", bounds=True)
        animation = {"name": clip, "samplers": [], "channels": []}

        def channel(node, path, values, kind):
            animation["channels"].append(
                {"sampler": len(animation["samplers"]), "target": {"node": node, "path": path}})
            animation["samplers"].append({"input": stamp, "output": accessor(values, kind)})

        for n, name in enumerate(BONES):
            size = np.array([np.linalg.norm(p[name][0], axis=0) for p in poses])
            q = np.array([bc.quaternion(p[name][0] / s) for p, s in zip(poses, size)])
            for i in range(1, len(q)):
                if q[i] @ q[i - 1] < 0:
                    q[i] = -q[i]
            channel(n, "rotation", q, "VEC4")
            rest = np.array(nodes[n]["translation"])
            channel(n, "translation", np.array([rest + p[name][1] for p in poses]), "VEC3")
            if name == "glob":
                channel(n, "scale", size, "VEC3")
        animations.append(animation)

    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0, len(BONES)]}],
           "nodes": nodes, "meshes": [{"name": "Gallwretch", "primitives": primitives}], "skins": [skin],
           "materials": materials, "animations": animations, "accessors": accessors, "bufferViews": views,
           "buffers": [{"byteLength": len(data), "uri": "data:application/octet-stream;base64,"
                        + base64.b64encode(data).decode()}]}
    out.write_text(json.dumps(doc))


def bake(model, out):
    """Frames for the game: light baked into the colours, facing +x, z up, map units."""
    light = unit((0.4, 0.75, 0.5))
    rgb = np.array([model.colours[c] for c in model.colour], float) / 255
    glow = np.array([c.startswith("lit_") for c in model.colour])
    frames = []
    for name, (_, _, loops, count) in CLIPS.items():
        for i in range(count):
            t = model.triangles(name, i / count if loops else i / (count - 1))[0]
            normal = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
            normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
            shade = 0.6 + 0.6 * np.maximum(normal @ light, 0)
            shade[glow] = 1.1
            colour = np.clip(rgb * shade[:, None], 0, 1)
            at = t.reshape(-1, 3)[:, [2, 0, 1]] * UNITS
            frames.append(np.column_stack([at, np.repeat(colour, 3, axis=0)]).astype("<f4"))
    header = struct.pack(f"<{2 + len(CLIPS)}I", len(frames[0]), len(CLIPS), *(c[3] for c in CLIPS.values()))
    out.write_bytes(header + b"".join(f.tobytes() for f in frames))


def preview(model, out):
    """Views on top, then a strip of each clip."""
    page = Image.new("RGB", (1500, 520 + 5 * 270), bc.BACK)
    views = [("front", 0, 6), ("three quarters", -40, 12), ("game view", -45, 50)]
    for i, (label, yaw, pitch) in enumerate(views):
        page.paste(bc.render([(model, "Idle", 0, 0)], 500, 520, yaw, pitch, 280, 470), (i * 500, 0))
        ImageDraw.Draw(page).text((i * 500 + 10, 496), label, (180, 170, 156), bc.font(14))
    phases = {"Idle": (0, 0.25, 0.5, 0.62, 0.75), "Walk": (0, 0.2, 0.4, 0.6, 0.8),
              "Shoot": (0.2, 0.42, 0.56, 0.66, 0.85), "Hit": (0, 0.2, 0.4, 0.65, 0.9),
              "Death": (0.15, 0.4, 0.6, 0.75, 1.0)}
    for row, (clip, times) in enumerate(phases.items()):
        for col, t in enumerate(times):
            page.paste(bc.render([(model, clip, t, 0)], 300, 270, -60, 14, 125, 220), (col * 300, 520 + row * 270))
        ImageDraw.Draw(page).text((10, 526 + row * 270), clip, (240, 232, 216), bc.font(18))
    ImageDraw.Draw(page).text((10, 8), "Gallwretch", (240, 232, 216), bc.font(24))
    page.save(out)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    model = Ghoul()
    write_gltf(model, out / "gallwretch.gltf")
    bake(model, out / "gallwretch.mesh")
    preview(model, out / "gallwretch.png")
    print(f"{len(model.rest)} triangles, {len(BONES)} joints, {', '.join(CLIPS)}")


if __name__ == "__main__":
    main()
