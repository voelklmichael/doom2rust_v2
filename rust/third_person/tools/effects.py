#!/usr/bin/env python3
"""Finer pictures of fire, explosions, plasma, blood and smoke, made from those of the original.

Usage: effects.py WAD OUTDIR [SHEET.png]

OUTDIR is the folder for -textures; the pictures go into its folder "sprites" and are game data: keep them out of version control.
Each is blown up smoothly, torn by turbulence at its edges, and gets fine structure inside. SHEET shows the original above the new one.
"""

import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from cut_sheets import save
from extract_assets import Wad, patch_image
from paint import noise, step

FINER = 6  # pixels for each of the original
# those that show nothing solid: how far turbulence carries them (pixels of the original), how strong the structure inside is
KINDS = {
    r"BAL[127]": (1.0, 0.45), r"MISL[B-D]": (2.2, 0.75), "BEXPC": (0.6, 0.15), "BEXP[DE]": (2.0, 0.65), "PLSE": (0.5, 0.25), "PLSS": (0.2, 0.15),
    "BFS1": (0.6, 0.25), "BFE1[A-C]": (0.8, 0.35), "BFE1[D-F]": (0.0, 0.0), "BFE2": (0.8, 0.35), "TFOG[AB]": (0.8, 0.35),
    "TFOG": (0.5, 0.25), "IFOG": (0.4, 0.25), "PUFF": (0.7, 0.45), "BLUD": (0.5, 0.35),
}


def soft(layer):
    """Mixes each pixel with its neighbors, so that single ones do not stand out."""
    for axis in (0, 1):
        layer = 0.8 * layer + 0.1 * (np.roll(layer, 1, axis) + np.roll(layer, -1, axis))
    return layer


def finer(image, far, strong, seed):
    """Colors and alpha of a picture with a margin of one pixel, both from 0 to 1."""
    old = np.zeros((image.height + 2, image.width + 2, 4))
    old[1:-1, 1:-1] = np.asarray(image, float) / 255
    old[..., :3] *= old[..., 3:]
    high, wide = old.shape[0] * FINER, old.shape[1] * FINER
    layers = [Image.fromarray(soft(old[..., i]).astype(np.float32)).resize((wide, high), Image.BICUBIC) for i in range(4)]
    smooth = np.clip(np.stack([np.asarray(layer) for layer in layers], -1), 0, 1)
    # small ones would lose their shape
    small = min(1.0, min(image.size) / 40)
    far, strong = far * small, strong * small
    y, x = np.mgrid[0:high, 0:wide]
    # not more waves on a large picture than its size asks for
    wave = 1.6 / max(4.0, min(image.size) ** 0.75)
    at = np.stack([x.ravel() / FINER, y.ravel() / FINER, np.full(x.size, seed * 0.37)], 1)
    field = lambda scale, number, octaves=4: noise(at, (scale, scale, 1.0), seed * 7 + number, octaves).reshape(high, wide)
    # turbulence moves everything a bit, the rim most
    push = far * FINER * 2
    from_x = np.clip(x + push * (field(wave * 1.5, 1) - 0.5), 0, wide - 1).astype(int)
    from_y = np.clip(y + push * (field(wave * 1.5, 2) - 0.5), 0, high - 1).astype(int)
    moved = smooth[from_y, from_x]
    alpha = moved[..., 3]
    colors = moved[..., :3] / np.maximum(alpha, 0.02)[..., None]
    # bright veins between dark cells, but what glows brightest has no dark spots
    veins = np.clip(1 - np.abs(2 * field(wave * 2.2, 3, 5) - 1) * 2.2, 0, 1)
    calm = 1 - step(colors @ (0.3, 0.6, 0.1), 0.55, 0.85)
    colors = colors * (1 + strong * calm * (veins - 0.55))[..., None]
    # lightning stays sharp
    light = lambda c: c @ np.array((0.3, 0.6, 0.1))
    around = Image.fromarray(light(colors).astype(np.float32)).resize((image.width // 4 + 1, image.height // 4 + 1), Image.BOX)
    around = np.asarray(around.resize((wide, high), Image.BICUBIC))
    spark = step(light(colors) - around, 0.04, 0.22)[..., None]
    colors = colors * (1 + 0.5 * spark) + 0.1 * spark * (colors.max(-1, keepdims=True) > 0.6)
    alpha = step(alpha + min(0.55, far * 0.5) * (field(wave * 3.0, 4) - 0.5), 0.25, 0.75)
    # the outermost pixels stay empty, else the picture would end at a line
    rim = np.minimum(np.minimum(x, wide - 1 - x), np.minimum(y, high - 1 - y)) / FINER
    return np.clip(colors, 0, 1), alpha * step(rim, 0.0, 0.8)


def main():
    wad, out = Wad(sys.argv[1]), Path(sys.argv[2]) / "sprites"
    out.mkdir(parents=True, exist_ok=True)
    raw, pairs = wad.get("PLAYPAL"), []
    palette = [(*raw[3 * i : 3 * i + 3], 255) for i in range(256)]
    names = sorted(name for name, _ in wad.between("S_START", "S_END") if any(re.match(kind, name) for kind in KINDS))
    for seed, name in enumerate(names):
        far, strong = next(value for kind, value in KINDS.items() if re.match(kind, name))
        image = patch_image(wad.get(name), palette)[0]
        colors, alpha = finer(image, far, strong, seed)
        save(out / f"{name}.rgba", colors, alpha, (image.width + 2, image.height + 2))
        pairs.append((image, Image.fromarray((np.dstack([colors, alpha]) * 255 + 0.5).astype(np.uint8))))
    print(len(pairs), "pictures")
    if len(sys.argv) > 3:
        size, across = 150, 12
        sheet = Image.new("RGB", (size * across, 2 * size * -(-len(pairs) // across)), (60, 60, 64))
        for i, (old, new) in enumerate(pairs):
            for k, image in enumerate((old, new)):
                small = min((size - 6) / (old.width + 2), (size - 6) / (old.height + 2), 4)
                margin = 2 if k else 0
                shape = max(1, round((old.width + margin) * small)), max(1, round((old.height + margin) * small))
                image = image.resize(shape, Image.LANCZOS if k else Image.NEAREST)
                sheet.paste(image, (i % across * size + 3, (i // across * 2 + k) * size + 3), image)
        sheet.save(sys.argv[3])


if __name__ == "__main__":
    main()
