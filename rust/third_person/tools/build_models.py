#!/usr/bin/env python3
"""Turn rigged characters (.glb) into the models of monsters that the game loads.

Usage: build_models.py CHARACTER_DIR OUTDIR [SPRITE ...]

CHARACTER_DIR is searched for the files in MONSTERS, at any depth; the newest one counts. OUTDIR is the folder for
-textures; the models go into its folder "models", named after the sprites they stand for. A monster without a model
keeps its sprites. With SPRITEs only those are made. A text beside a character with the same name, such as CacoC.txt,
is its license: it is copied beside the model as SPRITE.txt.

A .model file, all little-endian:
  "DM01", then u32: textures, parts, corners, indices, joints, clips
  textures: u32 width, u32 height, RGBA pixels, the top row first
  parts:    u32 detail (0 is the finest), texture, first index, number of indices, 1 if it lets things behind show
            through, plus 2 if it is seen from behind too
  corners:  f32 position (3), normal (3), texture coordinates (2); u8 color (4), joints (4), weights (4), glow (4, equal)
  indices:  u32, three for a triangle
  clips:    16 bytes name, u32 number of frames
  frames of all clips in turn: for each joint the three rows of its matrix, 12 f32
Lengths are in map units, x is forwards, z is up, and the feet are at 0.
"""

import io
import json
import re
import shutil
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from looks import LOOKS, TINTS, Body

FPS = 24
TEXTURE = 512  # pixels, at most
FACE = 1024  # the same for heads and for models with few textures
COARSER = (0.0, 1.0, 2.4)  # for each detail, how near corners may be before they become one, in map units
COMPONENTS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
NUMBERS = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}

FLINCH = "flinch: "  # before the name of a clip: its start, thrown back for a moment
TROOPER = {"stand": "Idle", "walk": "Walk", "missile": "Fire", "pain": "Pain", "death": "Death", "gib": "Gib"}
FIEND = {"stand": "Idle", "walk": "Walk", "melee": "Claw_Swipe", "missile": "Fireball_Throw",
         "pain": "Flinch_Front", "death": "Death_Back"}
BRUTE = {"stand": "Idle", "walk": "Charge", "melee": "Bite", "pain": "Flinch", "death": "Death"}
SKULL = {"stand": "Idle", "walk": "Fly", "missile": "Charge", "pain": "Flinch", "death": "Death"}
CYBER = {"stand": "Idle", "walk": "Walk", "missile": "Cannon_Fire", "pain": "Flinch_Front", "death": "Death_Back"}
CACO = {"stand": "Idle", "walk": "Fly", "melee": "Bite", "missile": "Spit", "pain": "Flinch", "death": "Death"}
HELLION = {"stand": "Idle", "walk": "Walk", "melee": "Claw_Swipe", "missile": "Fireball_Throw",
           "pain": "Flinch_Front", "death": "Death_Back"}
SPIDER = {"stand": "idle", "walk": "walk", "missile": "attack", "pain": "hurt", "death": "death"}
MARINE = {
    "stand": "Rifle_Idle",
    "walk": "Rifle_Run",
    "missile": "Rifle_Aim_Shoot",
    "pain": FLINCH +
    "Rifle_Idle",
    "death": "Death",
     "gib": "Death"}
# with each other weapon he moves in another way; the numbers are those of WeaponType
for number, name in {0: "Fist", 1: "Pistol_Ready", 3: "Chaingun", 4: "Rocket", 5: "Plasma", 6: "BFG", 7: "Saw"}.items():
    shot = {"Fist": "Fist_Punch_Right", "Pistol_Ready": "Pistol_Ready_Shoot", "Saw": "Saw_Attack"}.get(name, f"{name}_Aim_Shoot")
    MARINE |= {f"stand{number}": f"{name}_Idle", f"walk{number}": f"{name}_Run", f"missile{number}": shot,
               f"pain{number}": f"{FLINCH}{name}_Idle", f"death{number}": "Death"}
# he brings some weapons that are not in this game
LEFT_OUT = {"PLAY": r"Magazine_|Weapon_(ak|smg|sniper|rifle)|Holstered"}
# they hover above the ground until they die; this much lower than their clips do
FLOATING = {"HEAD": 8.5}
# sprite: names of the file, height in map units when it stands, clips
MONSTERS = {
    "POSS": (("zombieman.glb",), 54, TROOPER),
    "SPOS": (("shotgunguy.glb",), 54, TROOPER),
    "TROO": (("fiend.glb",), 54, FIEND),
    "SARG": (("brute.glb",), 58, BRUTE),
    "SKUL": (("demon_skull_lod1.glb", "flamingskull.glb"), 46, SKULL),
    "CYBR": (("demon_mech_foot_lod1.glb", "mechdemon.glb"), 107, CYBER),
    "HEAD": (("cacoc.glb",), 70, CACO),
    "BOSS": (("hellion.glb",), 68, HELLION),
    "SPID": (("spider.glb",), 106, SPIDER),
    "PLAY": (("player.glb",), 56, MARINE),
}


class Glb:
    def __init__(self, path):
        data = path.read_bytes()
        size = struct.unpack_from("<I", data, 12)[0]
        self.doc = json.loads(data[20:20 + size])
        self.bytes = data[28 + size:]
        self.nodes = self.doc["nodes"]
        self.parent = {c: i for i, n in enumerate(self.nodes) for c in n.get("children", [])}
        self.order = []
        stack = [i for i in range(len(self.nodes)) if i not in self.parent]
        while stack:
            i = stack.pop()
            self.order.append(i)
            stack += self.nodes[i].get("children", [])

    def view(self, number):
        v = self.doc["bufferViews"][number]
        start = v.get("byteOffset", 0)
        return self.bytes[start:start + v["byteLength"]], v.get("byteStride")

    def array(self, number):
        a = self.doc["accessors"][number]
        n, kind = COMPONENTS[a["type"]], np.dtype(NUMBERS[a["componentType"]])
        data, stride = self.view(a["bufferView"])
        start, width = a.get("byteOffset", 0), n * kind.itemsize
        if stride and stride != width:
            rows = np.frombuffer(data, "u1")[start:]
            rows = np.lib.stride_tricks.as_strided(rows, (a["count"], width), (stride, 1))
            out = np.frombuffer(rows.tobytes(), kind)
        else:
            out = np.frombuffer(data, kind, a["count"] * n, start)
        out = out.reshape(a["count"], n)
        if a.get("normalized"):
            out = out / np.iinfo(kind).max
        return out

    def image(self, texture):
        source = self.doc["textures"][texture["index"]]["source"]
        data, _ = self.view(self.doc["images"][source]["bufferView"])
        return source, Image.open(io.BytesIO(data))

    def clip(self, name):
        for clip in self.doc.get("animations", []):
            if clip["name"] == name:
                return clip
        names = ", ".join(c["name"] for c in self.doc.get("animations", []))
        sys.exit(f"no clip {name}, only {names}")

    def poses(self, name):
        """The matrices of all nodes in each frame of a clip: frames, nodes, 4, 4."""
        channels, length = {}, 0.0
        for channel in self.clip(name)["channels"] if name else []:
            sampler = self.clip(name)["samplers"][channel["sampler"]]
            times = self.array(sampler["input"])[:, 0]
            values = self.array(sampler["output"]).astype(float)
            if sampler.get("interpolation") == "CUBICSPLINE":
                values = values[1::3]
            length = max(length, times[-1])
            is_step = sampler.get("interpolation") == "STEP"
            channels[channel["target"].get("node"), channel["target"]["path"]] = (times, values, is_step)
        count = max(1, round(length * FPS) + 1)
        at = np.linspace(0, length, count)
        out = np.zeros((count, len(self.nodes), 4, 4))
        for i in self.order:
            node = self.nodes[i]
            if "matrix" in node:
                local = np.broadcast_to(np.array(node["matrix"], float).reshape(4, 4).T, (count, 4, 4))
            else:
                part = {}
                for path, rest in (("translation", (0, 0, 0)), ("rotation", (0, 0, 0, 1)), ("scale", (1, 1, 1))):
                    rest = np.array(node.get(path, rest), float)
                    part[path] = sample(channels.get((i, path)), at, path) if (i, path) in channels \
                        else np.broadcast_to(rest, (count, len(rest)))
                local = np.zeros((count, 4, 4))
                local[:, :3, :3] = turn(part["rotation"]) * part["scale"][:, None, :]
                local[:, :3, 3] = part["translation"]
                local[:, 3, 3] = 1
            out[:, i] = out[:, self.parent[i]] @ local if i in self.parent else local
        return out


def sample(channel, at, path):
    times, values, is_step = channel
    after = np.clip(np.searchsorted(times, at, side="right"), 1, max(1, len(times) - 1))
    if len(times) == 1:
        return np.repeat(values, len(at), 0)
    a, b = values[after - 1], values[after]
    t = np.clip((at - times[after - 1]) / (times[after] - times[after - 1]), 0, 1)[:, None]
    if is_step:
        t = np.floor(t)
    if path == "rotation":
        b = np.where((a * b).sum(1, keepdims=True) < 0, -b, b)
        q = a + (b - a) * t
        return q / np.linalg.norm(q, axis=1, keepdims=True)
    return a + (b - a) * t


def turn(q):
    x, y, z, w = q.T
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ]).transpose(2, 0, 1)


def shown(linear):
    """Linear light as the numbers of a picture (sRGB)."""
    c = np.clip(np.asarray(linear, float), 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


class Piece:
    """Triangles that have the same material. Those with a `clip` cannot be seen in others, such as the blood of the dead."""

    def __init__(self, name, material, kind, corners, three, clip=None):
        self.name, self.material, self.kind, self.corners, self.three, self.clip = name, material, kind, corners, three, clip


class Builder:
    """Collects the parts of a model."""

    def __init__(self, glb, left_out=None):
        self.glb = glb
        self.textures, self.numbers = [Image.new("RGBA", (1, 1), (255,) * 4)], {}
        self.joints = []  # (node, what to apply before it), or a function that says where it is in a clip
        self.rigid = {}
        self.pieces = []
        self.bends = []  # functions of the name of a clip and of where all nodes are in it, that change the latter
        # joints of what lies on the ground from the start
        self.on_ground = []
        few = len({m.get("pbrMetallicRoughness", {}).get("baseColorTexture", {}).get("index")
                   for m in glb.doc["materials"]}) <= 4
        for node, n in enumerate(glb.nodes):
            if "mesh" in n and not (left_out and re.match(left_out, n["name"])):
                for primitive in glb.doc["meshes"][n["mesh"]]["primitives"]:
                    self.add(node, primitive, few)

    def texture(self, material, few):
        """The number of the texture, the factor for its colors, and how much it glows."""
        surface = material.get("pbrMetallicRoughness", {})
        base, light = surface.get("baseColorTexture"), material.get("emissiveTexture")
        factor = np.array(surface.get("baseColorFactor", (1, 1, 1, 1)), float)
        emissive = np.array(material.get("emissiveFactor", (0, 0, 0)), float)
        shines = emissive.max() > 0.25
        strength = material.get("extensions", {}).get("KHR_materials_emissive_strength", {}).get("emissiveStrength", 1)
        if shines and strength <= 1 and base and light and self.is_same(base, light):
            # painted with its light, not a lamp
            shines, factor = False, np.append(np.ones(3), factor[3])
        # what has a color of its own only shines in places
        glows = shines and (base is None or factor[:3].max() < 0.5)
        if glows:
            base = light and dict(light, alpha=base)
            factor = np.append(emissive / emissive.max(), factor[3])
        if base is None:
            return 0, factor, glows
        source, image = self.glb.image(base)
        key = (source, glows)
        if key not in self.numbers:
            image = image.convert("RGBA")
            if glows and base.get("alpha"):
                image.putalpha(self.glb.image(base["alpha"])[1].convert("RGBA").getchannel("A").resize(image.size))
            if shines and light and not glows:
                lit = np.asarray(self.glb.image(light)[1].convert("RGB").resize(image.size)) * emissive
                pixels = np.array(image)
                pixels[:, :, :3] = np.minimum(pixels[:, :, :3] + lit, 255)
                image = Image.fromarray(pixels)
            most = FACE if few or "head" in material["name"].lower() else TEXTURE
            if max(image.size) > most:
                image = image.resize([s * most // max(image.size) for s in image.size], Image.LANCZOS)
            self.numbers[key] = len(self.textures)
            self.textures.append(image)
        return self.numbers[key], factor, glows

    def is_same(self, one, other):
        """Whether two textures show the same picture."""
        a, b = (np.asarray(self.glb.image(t)[1].convert("RGB").resize((64, 64)), float) for t in (one, other))
        return np.abs(a - b).mean() < 4

    def add(self, node, primitive, few):
        glb, names = self.glb, primitive["attributes"]
        material = glb.doc["materials"][primitive["material"]]
        texture, factor, glows = self.texture(material, few)
        position = glb.array(names["POSITION"])
        n = len(position)
        color = np.ones((n, 4))
        if "COLOR_0" in names:
            given = glb.array(names["COLOR_0"])
            color[:, :given.shape[1]] = given
        color = color * factor
        color[:, :3] = shown(color[:, :3])
        uv = glb.array(names["TEXCOORD_0"]) if "TEXCOORD_0" in names and texture else np.zeros((n, 2))
        if "skin" in glb.nodes[node]:
            skin = glb.doc["skins"][glb.nodes[node]["skin"]]
            inverse = glb.array(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
            number = np.array([self.joint(j, m) for j, m in zip(skin["joints"], inverse)])
            joints, weights = number[glb.array(names["JOINTS_0"])], glb.array(names["WEIGHTS_0"]).astype(float)
        else:
            joints, weights = np.zeros((n, 4), int), np.zeros((n, 4))
            joints[:, 0], weights[:, 0] = self.joint(node, np.eye(4)), 1
        weights = weights / weights.sum(1, keepdims=True)
        whole = np.floor(weights * 255)
        whole[np.arange(n), weights.argmax(1)] += 255 - whole.sum(1)
        corner = np.zeros(n, [("f", "<f4", 8), ("b", "u1", 16)])
        corner["f"] = np.hstack([position, glb.array(names["NORMAL"]), uv])
        corner["b"] = np.hstack([np.round(np.clip(color, 0, 1) * 255), joints, whole, np.full((n, 4), 255 * glows)])
        is_clear = material.get("alphaMode") == "BLEND"
        flags = is_clear + 2 * material.get("doubleSided", False)
        # a black shell around everything that draws an outline
        is_ink = material["name"].endswith("_Ink")
        three = glb.array(primitive["indices"])[:, 0].astype(int).reshape(-1, 3)
        self.pieces.append(Piece(glb.nodes[node]["name"], material["name"], (flags, texture, is_ink), corner, three))

    def joint(self, node, before):
        key = (node, np.round(before, 5).tobytes())
        if key not in self.rigid:
            self.rigid[key] = len(self.joints)
            self.joints.append((node, before))
        return self.rigid[key]

    def nodes(self, name, clip):
        """Where all nodes are in each frame. The name is ours, such as "walk", and `clip` that in the file."""
        nodes = self.glb.poses(clip.removeprefix(FLINCH))
        for bend in self.bends:
            nodes = bend(name, nodes)
        return flinch(self.glb, nodes[:10]) if clip.startswith(FLINCH) else nodes

    def matrices(self, clips):
        """For each clip frames, joints, 4, 4: from the corners as stored to where they are, still in metres and with y up."""
        out = {}
        for name, clip in clips.items():
            nodes = self.nodes(name, clip)
            out[name] = np.stack([joint(name, nodes) if callable(joint) else nodes[:, joint[0]] @ joint[1]
                                  for joint in self.joints], 1)
        return out

    def tidy(self):
        """Leaves out what no triangle needs any more."""
        self.pieces = [piece for piece in self.pieces if len(piece.three)]
        for piece in self.pieces:
            used, piece.three = np.unique(piece.three, return_inverse=True)
            piece.corners, piece.three = piece.corners[used], piece.three.reshape(-1, 3)
        used = sorted({0} | {piece.kind[1] for piece in self.pieces})
        self.textures = [self.textures[number] for number in used]
        for piece in self.pieces:
            piece.kind = (piece.kind[0], used.index(piece.kind[1]), piece.kind[2])

    def placed(self, matrices):
        """Where the corners are in one frame."""
        corners = np.concatenate([piece.corners for piece in self.pieces])
        joints, weights = corners["b"][:, 4:8], corners["b"][:, 8:12] / 255
        position = np.hstack([corners["f"][:, :3], np.ones((len(corners), 1))])
        return np.einsum("nk,nkij,nj->ni", weights, matrices[joints], position)[:, :3]


def flinch(glb, nodes):
    """The upper body goes back and comes forward again."""
    nodes, some = nodes.copy(), []
    stack = [next(i for i, n in enumerate(glb.nodes) if n.get("name") == "Abdomen")]
    pivot = nodes[:, stack[0], :3, 3].copy()
    while stack:
        some.append(stack.pop())
        stack += glb.nodes[some[-1]].get("children", [])
    for frame, back in enumerate(0.42 * np.sin(np.linspace(0, np.pi, len(nodes))) ** 0.7):
        change = np.array([[1, 0, 0], [0, np.cos(back), np.sin(back)], [0, -np.sin(back), np.cos(back)]])
        limb = nodes[frame, some]
        limb[:, :3, :3] = change @ limb[:, :3, :3]
        limb[:, :3, 3] = (limb[:, :3, 3] - pivot[frame]) @ change.T + pivot[frame]
        nodes[frame, some] = limb
    return nodes


def patches(indices, count):
    """For each corner the least number of all corners that triangles connect it with."""
    least, three = np.arange(count), indices.reshape(-1, 3)
    while True:
        before = least.copy()
        lowest = least[three].min(1)
        for k in range(3):
            np.minimum.at(least, three[:, k], lowest)
        least = least[least]
        if (before == least).all():
            return least


def coarser(indices, corners, places, groups, size, first_new):
    """Triangles between fewer corners: all of a group that are in a cube of this size move to the same place. Each patch of the
    picture keeps corners of its own there, else wrong parts of the picture would show. Gives the triangles and the new corners."""
    used = np.unique(indices)
    # the corners of all pieces decide where a cube has its place, so that the pieces still meet
    cubes = np.column_stack([np.floor(places / size).astype(int), groups])
    _, spot, cube = np.unique(cubes, axis=0, return_index=True, return_inverse=True)
    cube = cube.ravel()
    patch = np.column_stack([cube, patches(indices, len(places))])[used]
    _, first, number = np.unique(patch, axis=0, return_index=True, return_inverse=True)
    new = corners[used[first]].copy()
    there = corners[spot[cube[used[first]]]]
    new["f"][:, :6], new["b"][:, 4:12] = there["f"][:, :6], there["b"][:, 4:12]
    now = np.zeros(len(places), int)
    now[used] = number.ravel()
    three, at = now[indices].reshape(-1, 3), cube[used[first]]
    a, b, c = at[three].T
    three = three[(a != b) & (b != c) & (c != a)]
    _, first = np.unique(np.sort(three, 1), axis=0, return_index=True)
    return three[np.sort(first)].ravel() + first_new, new


def lay_down(model, frames, is_body, ground):
    """The dead one never sinks into the ground, and in the end it lies right on it."""
    lowest = np.array([np.percentile(model.placed(frame)[is_body, 1], 1.0) for frame in frames]) - ground
    end = np.linspace(0, 1, len(frames)) ** 3
    frames[:, :, 1, 3] -= np.where(lowest < 0, lowest, lowest[-1] * end if lowest[-1] > 0 else 0)[:, None]
    # a hair above the floor, else it flickers
    frames[:, model.on_ground, 1, 3] = ground + 0.01


def build(path, height, clips, out):
    model = Builder(Glb(path), LEFT_OUT.get(out.stem))
    if out.stem in LOOKS:
        body = Body(model, clips)
        LOOKS[out.stem](body)
        body.tint(*TINTS.get(out.stem, (1, 1, 1)))
        model.tidy()
    if len(model.joints) > 256:
        sys.exit(f"{path.name}: {len(model.joints)} joints, 256 are the most")
    poses = model.matrices(clips)
    at_rest = model.placed(poses["stand"][0])
    clip_of = np.concatenate([[piece.clip or ""] * len(piece.corners) for piece in model.pieces])
    # what is as good as invisible, such as a flash that is made small, does not count
    low, high = np.percentile(at_rest[clip_of == "", 1], [0.05, 99.95])
    scale = height / (high - low)
    for clip in set(clip_of) - {""}:
        at_rest[clip_of == clip] = model.placed(poses[clip][-1])[clip_of == clip]
    if out.stem in FLOATING:
        # the ground is where the dead one lies
        low = np.percentile(model.placed(poses["death"][-1])[clip_of == "", 1], 0.5)
        low += FLOATING[out.stem] / scale
    for name in [name for name in poses if name.startswith(("death", "gib"))]:
        lay_down(model, poses[name], clip_of == "", low)
    # y up and facing z becomes z up and facing x
    to_map = np.eye(4)
    to_map[:3, :3] = np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]]) * scale
    to_map[2, 3] = -low * scale
    together, first = {}, 0
    for piece in model.pieces:
        together.setdefault(piece.kind, []).append(piece.three.ravel() + first)
        first += len(piece.corners)
    # what is see-through comes last, else it hides what is behind it
    order = sorted(together.items(), key=lambda item: (item[0][0] & 1, item[0]))
    pieces = [(kind, np.concatenate(some)) for kind, some in order]
    corners = [np.concatenate([piece.corners for piece in model.pieces])]
    # what only shows in some clip does not mix with the body
    apart = [(piece.clip or "", piece.kind[0] & 1, piece.kind[2]) for piece in model.pieces]
    groups = np.concatenate([[sorted(set(apart)).index(key)] * len(piece.corners) for key, piece in zip(apart, model.pieces)])
    parts = []
    for detail, size in enumerate(COARSER):
        for kind, piece in pieces:
            # the outline would be thinner than a pixel from afar, and fall apart into dots
            if detail and kind[2]:
                continue
            if detail:
                piece, new = coarser(piece, corners[0], at_rest * scale, groups, size, sum(map(len, corners)))
                corners.append(new)
            parts.append((detail, kind, piece))
    indices = [piece for _, _, piece in parts]
    corners = np.concatenate(corners)
    data = [b"DM01", struct.pack("<6I", len(model.textures), len(parts), len(corners),
                                 sum(map(len, indices)), len(model.joints), len(poses))]
    for image in model.textures:
        data += [struct.pack("<2I", *image.size), image.tobytes()]
    first = 0
    for detail, (flags, texture, _), piece in parts:
        data.append(struct.pack("<5I", detail, texture, first, len(piece), flags))
        first += len(piece)
    data += [corners.tobytes(), np.concatenate(indices).astype("<u4").tobytes()]
    for name, frames in poses.items():
        data.append(struct.pack("<16sI", name.encode(), len(frames)))
    data += [(to_map @ frames)[:, :, :3].astype("<f4").tobytes() for frames in poses.values()]
    data = b"".join(data)
    out.write_bytes(data)
    count = [sum(len(piece) for level, _, piece in parts if level == detail) // 3 for detail in range(len(COARSER))]
    print(f"{out.name}: {path.name}, {' / '.join(map(str, count))} triangles, {len(model.joints)} joints, "
          f"{len(model.textures)} textures, {len(data) >> 20} MB")


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    folder, out = Path(sys.argv[1]), Path(sys.argv[2]) / "models"
    wanted = sys.argv[3:] or MONSTERS
    out.mkdir(parents=True, exist_ok=True)
    found = {}
    for path in folder.rglob("*.glb"):
        found.setdefault(path.name.lower(), []).append(path)
    for sprite in wanted:
        names, height, clips = MONSTERS[sprite]
        files = [path for name in names for path in found.get(name, [])]
        if files:
            path = max(files, key=lambda p: p.stat().st_mtime)
            build(path, height, clips, out / f"{sprite}.model")
            if path.with_suffix(".txt").exists():
                shutil.copyfile(path.with_suffix(".txt"), out / f"{sprite}.txt")
        else:
            print(f"{sprite}: no {' or '.join(names)}")


if __name__ == "__main__":
    main()
