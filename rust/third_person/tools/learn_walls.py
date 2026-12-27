#!/usr/bin/env python3
"""Gives the walls and floors that nobody has redrawn the fine detail of those that were.

Usage: learn_walls.py WAD TEXTURES OUT [NAME ...]

TEXTURES holds what `wall_sheets.py assemble` made. For the surroundings of each pixel, the most similar
ones on the redrawn walls are looked up, and what was drawn there is put on the coarse colors of the original.
What is in TEXTURES or OUT already is left out, unless it is named.
OUT/learned.txt tells what was made here. Copy it together with the pictures, so that nothing is learned from them.
"""

import struct
import sys
import zlib
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

from wall_sheets import SCALE, Walls, save

NEAR = 2  # so many pixels to each side are compared
SAMPLES = 250_000
KINDS = 24  # numbers that are left of the surroundings
GROUPS = 400  # of similar places
CHOICES = 6  # similar places, of which the one that goes best with its neighbors is taken
REACH = 3 * SCALE  # the detail that is put down for one pixel: also half of the pixels around it
SEED = 5
# frames that differ in their colors only: the detail is that of the first one
LIKE_FIRST = {f"{name}{i}": f"{name}1" for name in ("ROCKRED", "FIREMAG", "FIREBLU", "FIREWAL", "FIRELAV") for i in (2, 3)}


def gray(pixels):
    return np.asarray(pixels, float)[..., :3] @ (0.3, 0.59, 0.11)


def larger(pixels):
    """Smooth, and it goes on at the other side."""
    edge = 4
    around = np.pad(pixels, ((edge, edge), (edge, edge)) + ((0, 0),) * (pixels.ndim - 2), mode="wrap").astype(np.float32)
    layers = around[..., None] if around.ndim == 2 else around
    size = (around.shape[1] * SCALE, around.shape[0] * SCALE)
    big = np.dstack([np.asarray(Image.fromarray(layers[..., i]).resize(size, Image.Resampling.BICUBIC)) for i in range(layers.shape[-1])])
    cut = edge * SCALE
    big = big[cut:-cut, cut:-cut]
    return big[..., 0] if pixels.ndim == 2 else big


def surroundings(image):
    """For each pixel those around it, without their mean and contrast, and the contrast."""
    around = np.pad(image, NEAR, mode="wrap")
    side = 2 * NEAR + 1
    parts = np.lib.stride_tricks.sliding_window_view(around, (side, side)).reshape(*image.shape, -1)
    parts = parts - parts.mean(-1, keepdims=True)
    contrast = np.sqrt((parts ** 2).mean(-1)) + 3
    return parts / contrast[..., None], contrast


def details(fine):
    """For each pixel of the original the REACH x REACH pixels around its middle."""
    edge = (REACH - SCALE) // 2
    around = np.pad(fine, edge, mode="wrap")
    return np.lib.stride_tricks.sliding_window_view(around, (REACH, REACH))[::SCALE, ::SCALE]


def redrawn(walls, folder):
    note = folder / "learned.txt"
    learned = set(note.read_text().split("\n")) if note.exists() else set()
    for kind, names in (("textures", walls.walls), ("flats", walls.flats)):
        for name in names:
            path = folder / kind / f"{name}.rgba"
            if path.exists():
                raw = path.read_bytes()
                if f"{name} {zlib.crc32(raw)}" in learned:
                    continue
                width, height = struct.unpack_from("<2I", raw)
                yield kind, name, np.frombuffer(raw, np.uint8, offset=16).reshape(height, width, 4)


def learn(walls, folder, without):
    random = np.random.default_rng(SEED)
    examples = [(name, pixels) for _, name, pixels in redrawn(walls, folder) if name not in without]
    most = SAMPLES // len(examples)
    keys, fines = [], []
    for name, pixels in examples:
        original = walls.original(name)
        image = gray(original)
        parts, contrast = surroundings(image)
        fine = details(gray(pixels) - larger(image))
        solid = np.flatnonzero(ndimage.minimum_filter(original[..., 3], 2 * NEAR + 1, mode="wrap").ravel())
        chosen = random.permutation(solid)[:most]
        rows, columns = np.unravel_index(chosen, image.shape)
        found = fine[rows, columns] / contrast[rows, columns, None, None]
        # what differs much from the original is another drawing, not detail
        good = np.abs(found).mean((1, 2)) < 1.2
        keys.append(parts[rows, columns][good])
        fines.append(found[good].astype(np.float32))
    keys, fines = np.concatenate(keys), np.concatenate(fines)
    _, axes = np.linalg.eigh(keys.T @ keys)
    axes = axes[:, -KINDS:]
    keys = (keys @ axes).astype(np.float32)
    middles, order, starts = grouped(keys, random)
    return keys[order], middles, starts, axes, fines[order]


def closest(points, keys, count=1):
    """The numbers of the `count` closest points for each key."""
    out = []
    for part in np.array_split(keys, len(keys) // 4096 + 1):
        alike = part @ points.T - (points ** 2).sum(1) / 2
        out.append(np.argpartition(-alike, count, 1)[:, :count])
    return np.concatenate(out)


def grouped(keys, random):
    """Sorts similar places into groups: their middles, the order of the places, and where each group starts."""
    middles = keys[random.choice(len(keys), GROUPS, replace=False)]
    for _ in range(4):
        group = closest(middles, keys)[:, 0]
        size = np.bincount(group, minlength=GROUPS)
        sums = np.stack([np.bincount(group, keys[:, i], GROUPS) for i in range(keys.shape[1])], 1)
        middles = np.where(size[:, None] > 0, sums / np.maximum(size, 1)[:, None], middles).astype(np.float32)
    group = closest(middles, keys)[:, 0]
    return middles, np.argsort(group, kind="stable"), np.searchsorted(np.sort(group), np.arange(GROUPS + 1))


def nearest(keys, middles, starts, asked):
    """The most similar place in each of the CHOICES closest groups, and how far each is off."""
    near, apart = np.zeros((len(asked), CHOICES), int), np.full((len(asked), CHOICES), 1e9)
    asked = asked.astype(np.float32)
    groups = closest(middles, asked, CHOICES)
    for group in range(GROUPS):
        rows, columns = np.nonzero(groups == group)
        first, last = starts[group], starts[group + 1]
        if len(rows) and last > first:
            places, part = keys[first:last], asked[rows]
            alike = part @ places.T - (places ** 2).sum(1) / 2
            best = alike.argmax(1)
            near[rows, columns] = first + best
            apart[rows, columns] = (part ** 2).sum(1) - 2 * alike[np.arange(len(rows)), best]
    return near, apart


def window():
    ramp = np.minimum(np.arange(REACH) + 0.5, REACH - np.arange(REACH) - 0.5) / SCALE
    ramp = np.clip(ramp, 0, 1) ** 2
    return np.outer(ramp, ramp)


def detail(original):
    """How much brighter or darker each pixel becomes than the smooth picture."""
    keys, middles, starts, axes, fines = LEARNED
    image = gray(original)
    height, width = image.shape
    parts, contrast = surroundings(image)
    near, apart = nearest(keys, middles, starts, (parts @ axes).reshape(-1, axes.shape[1]))
    near, apart = near.reshape(height, width, -1), apart.reshape(height, width, -1)
    weight, edge = window(), (REACH - SCALE) // 2
    total = np.zeros((height * SCALE + 2 * edge, width * SCALE + 2 * edge))
    weights = np.full(total.shape, 1e-6)
    for y in range(height):
        for x in range(width):
            here = np.s_[y * SCALE: y * SCALE + REACH, x * SCALE: x * SCALE + REACH]
            options = fines[near[y, x]].astype(np.float32) * contrast[y, x]
            there = total[here] / weights[here]
            known = weights[here] > 0.01
            off = ((options - there) ** 2 * known).sum((1, 2)) / (known.sum() + 1) / contrast[y, x] ** 2
            best = options[np.argmin(off + 0.5 * apart[y, x] / KINDS)]
            total[here] += best * weight
            weights[here] += weight
    fine = (total / weights)[edge:-edge, edge:-edge]
    # each pixel keeps its mean brightness
    mean = fine.reshape(height, SCALE, width, SCALE).mean((1, 3))
    smooth = np.maximum(larger(image), 6)
    return np.clip((smooth + fine - larger(mean)) / smooth, 0.25, 2.5)


def draw(job):
    name, original, alike = job
    colors = original[..., :3].astype(float)
    # single pixels of another color are from the palette, not from the wall
    bright = gray(colors)[..., None]
    calm = ndimage.median_filter(colors - bright, (3, 3, 1), mode="wrap") + bright
    colors = np.where(np.abs(calm - colors).max(-1, keepdims=True) < 40, calm, colors)
    return name, np.clip(larger(colors) * detail(alike)[..., None], 0, 255)


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    walls, folder, out, named = Walls(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4:]
    there = {name for _, name, _ in redrawn(walls, folder)}
    done = {path.stem for path in out.glob("*/*.rgba")}  # by a run that was stopped
    todo = named or [name for name in walls.walls + walls.flats if name not in there | done]
    global LEARNED
    LEARNED = learn(walls, folder, set(named))
    print(f"{len(LEARNED[0])} places learned, {len(todo)} to draw", flush=True)
    for kind in ("textures", "flats"):
        (out / kind).mkdir(parents=True, exist_ok=True)
    jobs = []
    for name in todo:
        first = LIKE_FIRST.get(name, name)
        jobs.append((name, walls.original(name), walls.original(first if first in walls.textures else name)))
    with Pool(8) as pool:
        for name, pixels in pool.imap_unordered(draw, jobs):
            kind = "textures" if name in walls.textures else "flats"
            save(out / kind / f"{name}.rgba", pixels, walls.original(name)[..., 3])
    notes = [f"{path.stem} {zlib.crc32(path.read_bytes())}" for path in sorted(out.glob("*/*.rgba"))]
    (out / "learned.txt").write_text("\n".join(notes) + "\n")


if __name__ == "__main__":
    main()
