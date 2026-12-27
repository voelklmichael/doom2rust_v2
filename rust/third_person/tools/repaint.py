#!/usr/bin/env python3
"""Make the soldiers look more like their sprites.

Usage: repaint.py CHARACTER.glb OUT.glb

The name of the file says who it is, see LOOKS: the zombieman and the shotgun guy get blood and red eyes, the marine (player.glb)
gets his bright green. It paints into the textures, at places on the body. The rest of the file stays as it is.
"""

import io
import json
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

from build_models import Glb

SIZE = 1024  # pixels, as large as the game shows them


def places(glb, part, name):
    """For each pixel of a texture the place on the body and which way it looks, and whether anything is there."""
    place, out = np.zeros((SIZE, SIZE, 3)), np.zeros((SIZE, SIZE, 3))
    is_used = np.zeros((SIZE, SIZE), bool)
    for node in glb.nodes:
        if node.get("name") != part:
            continue
        for primitive in glb.doc["meshes"][node["mesh"]]["primitives"]:
            if glb.doc["materials"][primitive["material"]]["name"] != name:
                continue
            at = glb.array(primitive["attributes"]["POSITION"])
            normal = glb.array(primitive["attributes"]["NORMAL"])
            uv = glb.array(primitive["attributes"]["TEXCOORD_0"]) * SIZE
            for three in glb.array(primitive["indices"])[:, 0].reshape(-1, 3):
                a, b, c = uv[three]
                area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
                if abs(area) < 1e-9:
                    continue
                # a bit beyond the edge, so that no seam shows
                low = np.floor(np.min([a, b, c], 0) - 2).astype(int).clip(0, SIZE - 1)
                high = np.ceil(np.max([a, b, c], 0) + 2).astype(int).clip(1, SIZE)
                x, y = np.meshgrid(np.arange(low[0], high[0]) + 0.5, np.arange(low[1], high[1]) + 0.5)
                v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
                w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
                weights = np.stack([1 - v - w, v, w], -1)
                margin = 1.5 * np.max([np.hypot(*(b - a)), np.hypot(*(c - b)), np.hypot(*(a - c))]) / abs(area)
                spot = np.s_[low[1]:high[1], low[0]:high[0]]
                least = weights.min(-1)
                hit = (least >= 0) | ((least > -margin) & ~is_used[spot])
                place[spot][hit] = (weights @ at[three])[hit]
                out[spot][hit] = (weights @ normal[three])[hit]
                is_used[spot] |= hit
    return place, out, is_used


def noise(p, scale, seed, octaves=4):
    """Smooth and random, about 0 to 1."""
    total, much = 0, 0
    for octave in range(octaves):
        q = p * np.array(scale, np.float32) * 2**octave + 100
        cell = np.floor(q).astype(int)
        t = q - cell
        t = t * t * (3 - 2 * t)
        x, y, z = (np.stack([cell, cell + 1]) % 64).transpose(2, 0, 1)
        value = np.random.default_rng(seed + octave).random((64, 64, 64), np.float32)
        plane = [[value[x[a], y[b], z[0]] * (1 - t[:, 2]) + value[x[a], y[b], z[1]] * t[:, 2] for b in (0, 1)] for a in (0, 1)]
        line = [b[0] * (1 - t[:, 1]) + b[1] * t[:, 1] for b in plane]
        total = total + (line[0] * (1 - t[:, 0]) + line[1] * t[:, 0]) / 2**octave
        much += 1 / 2**octave
    return total / much


def step(value, low, high):
    t = np.clip((value - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def stain(p, middle, size, seed, runs=0.0):
    """A stain around a place, frayed at its edge; `runs` is how far it runs down in drops."""
    away = (p - np.array(middle)) / np.array(size)
    if runs:
        # below the middle it is as if it were nearer, in some narrow columns
        column = step(noise(p, (55, 2.0, 55), seed + 50, 2), 0.52, 0.70)
        below = np.clip(-away[..., 1], 0, None)
        away = away.copy()
        away[..., 1] = np.where(away[..., 1] < 0, -below / (1 + runs * column), away[..., 1])
    far = np.sqrt((away**2).sum(-1))
    return step(1.0 - far + 1.5 * (noise(p, (24,) * 3, seed) - 0.5) + 0.5 * (noise(p, (90,) * 3, seed + 9) - 0.5), 0.0, 0.10)


def splashes(p, middle, size, seed):
    """Drops around a place."""
    far = np.sqrt((((p - np.array(middle)) / np.array(size)) ** 2).sum(-1))
    return step(noise(p, (70,) * 3, seed, 2) - 0.16 * far, 0.56, 0.60) * (far < 1.6)


def bleed(color, p, amount, seed):
    """Dark where it is thick, dried brown at its rim; the folds and scratches below it still show."""
    light = color.mean(-1, keepdims=True)
    light = light / (light.mean() + 1e-6)
    thick = step(noise(p, (14,) * 3, seed + 77), 0.35, 0.65)[:, None]
    red = np.array([0.24, 0.008, 0.006]) * (1 - thick) + np.array([0.085, 0.002, 0.002]) * thick
    red = red * (0.45 + 0.55 * np.clip(light, 0, 2.2))
    amount = amount[:, None]
    rim = step(amount, 0.02, 0.4) * (1 - step(amount, 0.6, 1.0))
    red = red * (1 - rim) + np.array([0.075, 0.008, 0.005]) * rim
    cover = amount * (0.80 + 0.17 * thick)
    return color * (1 - cover) + red * cover


def painted(path, part, name, paint):
    """The picture of a part with its paint, as a PNG."""
    glb = Glb(path)
    material = next(m for m in glb.doc["materials"] if m["name"] == name)
    source, image = glb.image(material["pbrMetallicRoughness"]["baseColorTexture"])
    color = (np.asarray(image.convert("RGB").resize((SIZE, SIZE), Image.LANCZOS)) / 255.0) ** 2.2
    p, out, is_used = places(glb, part, name)
    color[is_used] = paint(*(a[is_used].astype(np.float32) for a in (color, p, out)))
    file = io.BytesIO()
    Image.fromarray((np.clip(color, 0, 1) ** (1 / 2.2) * 255 + 0.5).astype(np.uint8)).save(file, "PNG")
    return source, file.getvalue()


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source_file, out = Path(sys.argv[1]), Path(sys.argv[2])
    if out.resolve() == source_file.resolve():
        sys.exit("OUT has to be another file")
    looks = LOOKS[source_file.stem.lower()]
    glb = Glb(source_file)
    doc = glb.doc
    new = {}
    with ProcessPoolExecutor() as pool:
        for source, picture in pool.map(painted, [source_file] * len(looks), *zip(*looks)):
            new[doc["images"][source]["bufferView"]] = picture
            doc["images"][source]["mimeType"] = "image/png"
    for material in doc["materials"]:
        if material["name"] == "Eye_Glow" and looks is not MARINE:
            material["pbrMetallicRoughness"]["baseColorFactor"] = [0.45, 0.0, 0.0, 1]
            material["emissiveFactor"] = [1.0, 0.03, 0.01]
    pieces, length = [], 0
    for number, view in enumerate(doc["bufferViews"]):
        piece = new.get(number) or glb.view(number)[0]
        view["byteOffset"], view["byteLength"] = length, len(piece)
        pieces += [piece, b"\0" * (-len(piece) % 4)]
        length += len(piece) + -len(piece) % 4
    data = b"".join(pieces)
    doc["buffers"][0]["byteLength"] = len(data)
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    chunks = struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(data), b"BIN\0") + data
    out.write_bytes(struct.pack("<4sII", b"glTF", 2, 12 + len(chunks)) + chunks)


# places in metres: x to his left, y up, z to the front
def front(p, out):
    return step(out[..., 2], -0.05, 0.35) * step(p[..., 2], 0.0, 0.05)


def chest(color, p, out):
    amount = np.maximum(stain(p, (0.02, 1.36, 0.2), (0.15, 0.13, 0.4), 1, 2.5), splashes(p, (0, 1.3, 0.2), (0.22, 0.25, 0.4), 2))
    return bleed(color, p, amount * front(p, out), 1)


def gear(color, p, out):
    return bleed(color, p, splashes(p, (0.05, 0.80, 0.2), (0.25, 0.25, 0.4), 2) * front(p, out), 1)


def trousers(color, p, out):
    amount = np.maximum.reduce([
        stain(p, (0.13, 0.83, 0.1), (0.075, 0.09, 0.2), 11, 2.0), stain(p, (-0.13, 0.74, 0.1), (0.05, 0.07, 0.2), 12, 2.0),
        splashes(p, (0, 0.7, 0.1), (0.28, 0.30, 0.3), 13),
    ])
    # his are greener than the camouflage
    return bleed(color * np.array([0.80, 0.95, 0.72]), p, amount * front(p, out), 11)


def boots(color, p, out):
    gray = color.mean(-1, keepdims=True)
    red = gray * np.array([2.7, 0.20, 0.16]) * (0.6 + 0.8 * noise(p, (12,) * 3, 41)[:, None])
    upper = step(p[:, 1:2], 0.02, 0.04)
    return color * (1 - 0.92 * upper) + red * 0.92 * upper


def arms(color, p, out):
    # the hand that holds the barrel is red, up to somewhere on the forearm
    hand = step(p[:, 0] + 0.16 * (noise(p, (16,) * 3, 21) - 0.5), 0.70, 0.73)
    drops = splashes(p, (-0.62, 1.2, 0), (0.18, 0.4, 0.4), 22)
    return bleed(color, p, np.maximum(hand, drops), 21)


def head(color, p, out):
    amount = np.maximum(stain(p, (0.0, 1.515, 0.12), (0.034, 0.026, 0.08), 31, 1.5), stain(p, (0.075, 1.70, 0.08), (0.02, 0.03, 0.06), 33, 2.5))
    return bleed(color, p, amount, 31)


def black_chest(color, p, out):
    amount = np.maximum(stain(p, (0.0, 1.33, 0.2), (0.12, 0.15, 0.4), 51, 2.0), splashes(p, (0, 1.3, 0.2), (0.22, 0.25, 0.4), 52))
    return bleed(color, p, amount * front(p, out), 51)


def black_trousers(color, p, out):
    # in front and behind
    amount = np.maximum.reduce([
        stain(p, (0.12, 0.82, 0.1), (0.075, 0.10, 0.25), 61, 2.0), stain(p, (-0.12, 0.76, 0.1), (0.055, 0.08, 0.25), 62, 2.0),
        splashes(p, (0, 0.72, 0.05), (0.30, 0.32, 0.3), 63),
    ])
    return bleed(color, p, amount, 61)


def both_hands(color, p, out):
    hands = step(np.abs(p[:, 0]) + 0.16 * (noise(p, (16,) * 3, 71) - 0.5), 0.68, 0.71)
    return bleed(color, p, hands, 71)


def red_eyes(color, p, out):
    aside = np.stack([np.abs(p[:, 0]), p[:, 1]], -1)
    far = np.sqrt((((aside - np.array([0.0325, 1.658])) / np.array([0.013, 0.007])) ** 2).sum(-1))
    eye = (step(1.25 - far, 0.0, 0.3) * step(p[:, 2], 0.10, 0.115))[:, None]
    return head(color * (1 - eye) + np.array([1.0, 0.02, 0.01]) * eye, p, out)


def dyed(color, dye, share=1.0):
    """The cloth in another color; its folds, seams and dirt stay."""
    gray = color.mean(-1, keepdims=True)
    return color * (1 - share) + gray * np.array(dye) * share


def green_armor(color, p, out):
    return dyed(color, (0.55, 3.1, 0.42), 0.92)


def green_gear(color, p, out):
    return dyed(color, (0.55, 1.9, 0.40), 0.55)


def green_trousers(color, p, out):
    return dyed(color, (0.42, 2.3, 0.28), 0.90)


def tan_boots(color, p, out):
    return dyed(color, (2.6, 2.3, 1.55), 0.9)


def tan_helmet(color, p, out):
    return np.clip(color * np.array([1.45, 1.30, 1.15]), 0, 1)


def light_arms(color, p, out):
    return np.clip(color * np.array([1.45, 1.35, 1.30]), 0, 1)


# whose, which part, which material, how
ZOMBIEMAN = (
    ("Zombieman_Chest", "Zombieman_Chest_Painted", chest),
    ("Zombieman_Gear", "Zombieman_Gear_Painted", gear),
    ("Zombieman_Legs", "Zombieman_Trousers_Painted", trousers),
    ("Zombieman_Feet", "Zombieman_Boots_Painted", boots),
    ("Zombieman_Body", "Zombieman_Arms_Painted", arms),
    ("Zombieman_Head", "Zombieman_Head_Painted", head),
)
SHOTGUNGUY = (
    ("ShotgunGuy_Chest", "ShotgunGuy_Chest_Painted", black_chest),
    ("ShotgunGuy_Gear", "ShotgunGuy_Gear_Painted", gear),
    ("ShotgunGuy_Legs", "ShotgunGuy_Trousers_Painted", black_trousers),
    ("ShotgunGuy_Body", "ShotgunGuy_Arms_Painted", both_hands),
    ("ShotgunGuy_Head", "ShotgunGuy_Head_Painted", red_eyes),
)
MARINE = (
    ("Soldier_Chest", "Soldier_Chest_Painted", green_armor),
    ("Soldier_Gear", "Soldier_Gear_Painted", green_gear),
    ("Soldier_Legs", "Soldier_Trousers_Painted", green_trousers),
    ("Soldier_Feet", "Soldier_Boots_Painted", tan_boots),
    ("Soldier_Head", "Soldier_Helmet_Painted", tan_helmet),
    ("Soldier_Body", "Soldier_Arms_Painted", light_arms),
)
LOOKS = {"zombieman": ZOMBIEMAN, "shotgunguy": SHOTGUNGUY, "player": MARINE}

if __name__ == "__main__":
    main()
