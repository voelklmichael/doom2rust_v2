#!/usr/bin/env python3
"""Redraw walls and floors with an image model.

Usage: wall_sheets.py make WAD SHEETS
       wall_sheets.py assemble WAD SHEETS TEXTURES [REDRAWN]

`make` writes SHEETS/walls_N.png and floors_N.png with everything that the levels of
the WAD show, what is used most first, and SHEETS/walls.json with where it is. Many
walls share pieces: each piece is there once, with what is around it, so that all
walls with it will match. If there are sheets already, it adds new ones for what they
do not show yet, for example with DOOM.WAD after those of DOOM1.WAD.

`assemble` takes the redrawn sheets, SHEETS/redrawn or REDRAWN, and puts all walls and
floors together whose pieces are there: TEXTURES/textures/NAME.rgba and
TEXTURES/flats/NAME.rgba. The coarse colors are always those of the original, so that
walls fit together and rooms look as they did. All of this is game data, which has to
stay out of version control.
"""

import json
import re
import struct
import sys
from collections import Counter
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

from extract_assets import Wad, name_of, patch_image

SCALE = 8  # pixels for each of the original, on the sheets and in the results
SHEET = 280  # in pixels of the original: two walls fit beside each other. The first sheets have FIRST_SHEET.
FIRST_SHEET = 256
GAP = 4  # between the regions of a sheet
MARGIN = 4  # how much of what is around a region is on the sheet
LEAST = 16  # smaller regions get more around them
GRAY = (128, 128, 128)
COARSE = 3.0  # what is larger than this keeps the original color
FARTHEST = 3  # how far a redrawn region may be from its place
# frames of an animation get the detail of its first one, else they would flicker
SAME_DETAIL = {f"{name}{i}": f"{name}1" for name in ("NUKAGE", "FWATER", "LAVA", "BLOOD") for i in (2, 3, 4)}


class Walls:
    """The textures of a WAD, and for each of their pixels the piece that shows there."""

    def __init__(self, path):
        self.wad = wad = Wad(path)
        playpal = wad.get("PLAYPAL")
        self.palette = [(*playpal[3 * i: 3 * i + 3], 255) for i in range(256)]
        raw = wad.get("PNAMES")
        names = [name_of(raw[4 + 8 * i: 12 + 8 * i]) for i in range(struct.unpack_from("<i", raw)[0])]
        self.pieces, self.firsts = {}, 0
        self.textures = {}  # name: (pixels, number of the pixel of a piece or -1)
        used = self.used()
        for lump in ("TEXTURE1", "TEXTURE2"):
            if lump not in wad.index:
                continue
            raw = wad.get(lump)
            for at in struct.unpack_from(f"<{struct.unpack_from('<i', raw)[0]}i", raw, 4):
                name, _, width, height, _, count = struct.unpack_from("<8sihhih", raw, at)
                if used[name_of(name)]:
                    patches = [struct.unpack_from("<hhh", raw, at + 22 + 10 * i) for i in range(count)]
                    self.textures[name_of(name)] = self.compose(
                        width, height, [(x, y, names[number]) for x, y, number in patches])
        self.walls = sorted(self.textures, key=lambda name: (-used[name], name))
        self.flats = [name for name, _ in used.most_common() if name in wad.index and name not in self.textures
                      and name != "F_SKY1" and len(wad.get(name)) == 4096]

    def used(self):
        """How often the levels show each texture and flat."""
        used = Counter()
        for i, (level, _, _) in enumerate(self.wad.lumps):
            if re.fullmatch(r"E\dM\d|MAP\d\d", level):
                for lump, size, fields in ((i + 3, 30, (4, 12, 20)), (i + 8, 26, (4, 12))):
                    raw = self.wad.lump(lump)
                    used.update(name_of(raw[at + k: at + k + 8]) for at in range(0, len(raw), size) for k in fields)
        for name in list(used):  # a switch that is pressed
            if name.startswith("SW1"):
                used["SW2" + name[3:]] += used[name]
            if name.startswith("SW2"):
                used["SW1" + name[3:]] += 1
        for frame, first in SAME_DETAIL.items():  # an animation shows all its frames
            if used[first] or used[frame]:
                used[first] += 1
                used[frame] += 1
        for name in ("SLADRIP", "BLODRIP", "FIREMAG", "BFALL", "SFALL", "WFALL", "DBRAIN", "BLODGR", "ROCKRED"):
            frames = [f"{name}{i}" for i in range(1, 5)]
            if any(used[frame] for frame in frames):
                used.update(frames)
        return used

    def piece(self, name):
        if name not in self.pieces:
            image = np.array(patch_image(self.wad.get(name), self.palette)[0])
            self.pieces[name] = image, self.firsts
            self.firsts += image.shape[0] * image.shape[1]
        return self.pieces[name]

    def compose(self, width, height, patches):
        pixels = np.zeros((height, width, 4), np.uint8)
        owner = np.full((height, width), -1)
        for x, y, name in patches:
            image, first = self.piece(name)
            rows, columns = np.nonzero(image[..., 3])
            inside = (0 <= rows + y) & (rows + y < height) & (0 <= columns + x) & (columns + x < width)
            rows, columns = rows[inside], columns[inside]
            pixels[rows + y, columns + x] = image[rows, columns]
            owner[rows + y, columns + x] = first + rows * image.shape[1] + columns
        return pixels, owner

    def flat(self, name):
        return np.array(self.palette, np.uint8)[np.frombuffer(self.wad.get(name), np.uint8)].reshape(64, 64, 4)

    def original(self, name):
        return self.textures[name][0] if name in self.textures else self.flat(name)


def regions(walls, layout):
    """Parts of textures that together show every piece that is not on the sheets of the layout."""
    is_shown = np.zeros(walls.firsts, bool)
    for item in (item for items in layout.values() for item in items if item["name"] in walls.textures):
        x, y, width, height = item["box"]
        shown = walls.textures[item["name"]][1][y: y + height, x: x + width]
        is_shown[shown[shown >= 0]] = True
    for name in walls.walls:
        owner = walls.textures[name][1]
        numbers, first = np.unique(owner, return_index=True)
        first = first[(numbers >= 0) & ~is_shown[numbers]]
        is_new = np.zeros(owner.shape, bool)
        is_new.flat[first] = True
        # what is only a few pixels apart is one region
        areas, _ = ndimage.label(ndimage.binary_closing(np.pad(is_new, 4), np.ones((3, 3)), 2)[4:-4, 4:-4] | is_new)
        for rows, columns in ndimage.find_objects(areas):
            sides = []
            for part, length in ((columns, owner.shape[1]), (rows, owner.shape[0])):
                size = min(max(part.stop - part.start, LEAST), length)
                sides.append((min(max((part.start + part.stop - size) // 2, 0), length - size), size))
            (x, width), (y, height) = sides
            shown = owner[y: y + height, x: x + width]
            is_shown[shown[shown >= 0]] = True
            yield name, [x, y, width, height]


def around(pixels, box):
    """A region with its margin; the picture goes on at the other side."""
    x, y, width, height = box
    rows = np.arange(y - MARGIN, y + height + MARGIN) % pixels.shape[0]
    columns = np.arange(x - MARGIN, x + width + MARGIN) % pixels.shape[1]
    return pixels[rows][:, columns]


def larger(pixels, size=None):
    height, width = pixels.shape[:2]
    image = Image.fromarray(np.where(pixels[..., 3:] > 0, pixels, 0)[..., :3].astype(np.uint8))
    return image.resize(size or (width * SCALE, height * SCALE), Image.Resampling.BICUBIC)


class Page:
    """Finds places on a sheet, along the skyline of what is there."""

    def __init__(self):
        self.tops = np.zeros(SHEET, int)
        self.items = []

    def add(self, name, box):
        width, height = (side + 2 * MARGIN + GAP for side in box[2:])
        places = [(self.tops[x: x + width].max(), x) for x in range(0, SHEET - width + 1, 4)]
        y, x = min(places, default=(SHEET, 0))
        if y + height > SHEET:
            return False
        self.tops[x: x + width] = y + height
        self.items.append({"name": name, "box": box, "at": [int(x + GAP // 2), int(y + GAP // 2)], "sheet": SHEET})
        return True


def pages(items):
    out = []
    for name, box in items:
        if not any(page.add(name, box) for page in out):
            out.append(Page())
            if not out[-1].add(name, box):
                sys.exit(f"{name}: too large for a sheet")
    return [page.items for page in out]


def make(walls, folder):
    folder.mkdir(parents=True, exist_ok=True)
    file = folder / "walls.json"
    layout = json.loads(file.read_text()) if file.exists() else {}
    there = {item["name"] for items in layout.values() for item in items}
    parts = [(name, box) for name, box in regions(walls, layout)]
    floors = [(name, [0, 0, 64, 64]) for name in walls.flats if name not in there and SAME_DETAIL.get(name) not in walls.flats]
    for kind, items in (("walls", parts), ("floors", floors)):
        # a wide region has to leave room for the margin
        cut = []
        for name, (x, y, width, height) in items:
            most = SHEET - 2 * MARGIN - GAP
            for start in range(0, width, most):
                cut.append((name, [x + start, y, min(most, width - start), height]))
        for number, page in enumerate(pages(cut), 1 + sum(sheet.startswith(kind) for sheet in layout)):
            image = Image.new("RGB", (SHEET * SCALE,) * 2, GRAY)
            for item in page:
                large = larger(around(walls.original(item["name"]), item["box"]))
                image.paste(large, tuple(v * SCALE for v in item["at"]))
            image.save(folder / f"{kind}_{number}.png")
            layout[f"{kind}_{number}"] = page
            print(f"{kind}_{number}: {len(page)} regions of {', '.join(dict.fromkeys(i['name'] for i in page))}")
    file.write_text(json.dumps(layout))


def gray(pixels):
    return np.asarray(pixels, float)[..., :3] @ (0.3, 0.59, 0.11)


def shift(redrawn, original):
    """How far, in pixels, the redrawn region is from its place, and how alike they are."""
    def edges(pixels):
        image = ndimage.gaussian_filter(gray(pixels), SCALE / 2)
        image = np.hypot(ndimage.sobel(image, 0), ndimage.sobel(image, 1))
        return (image - image.mean()) / (image.std() + 1e-6)

    a, b = edges(redrawn), edges(original)
    match = np.fft.ifft2(np.fft.fft2(a) * np.conj(np.fft.fft2(b))).real / a.size
    most = FARTHEST * SCALE
    near = np.roll(match, (most, most), (0, 1))[: 2 * most + 1, : 2 * most + 1]
    y, x = np.unravel_index(near.argmax(), near.shape)
    return (y - most, x - most), near.max()


def fit(redrawn, original):
    """The detail of the redrawn region on the coarse colors of the original."""
    def coarse(pixels):
        return ndimage.gaussian_filter(np.asarray(pixels, float), (COARSE * SCALE, COARSE * SCALE, 0), mode="nearest")

    return np.clip(redrawn - coarse(redrawn) + coarse(original), 0, 255)


def close(region, box, size):
    """Cuts the margin off. Where the region is as wide or high as the picture, its ends will fit together."""
    edge = MARGIN * SCALE
    for axis in (0, 1):
        length = region.shape[axis] - 2 * edge
        region = np.moveaxis(region, axis, 0)
        inner = region[edge: edge + length].copy()
        if box[3 - axis] == size[axis]:
            share = np.linspace(0.5, 0, edge)[:, None, None]
            inner[:edge] = inner[:edge] * (1 - share) + region[edge + length:] * share
            inner[-edge:] = inner[-edge:] * (1 - share[::-1]) + region[:edge] * share[::-1]
        region = np.moveaxis(inner, 0, axis)
    return region


def blocks(pixels):
    """Rows, columns, SCALE, SCALE, 3: the pixels for each one of the original."""
    height, width = (side // SCALE for side in pixels.shape[:2])
    return pixels.reshape(height, SCALE, width, SCALE, 3).swapaxes(1, 2)


def save(path, pixels, opacity):
    height, width = opacity.shape
    alpha = np.full((height * SCALE, width * SCALE), 255, np.uint8)
    if opacity.min() == 0:
        soft = Image.fromarray(opacity).resize(alpha.shape[::-1], Image.Resampling.BICUBIC)
        alpha = np.clip((np.asarray(soft, float) - 127.5) * SCALE / 2 + 127.5, 0, 255).astype(np.uint8)
    data = np.dstack([pixels.round().astype(np.uint8), alpha])
    path.write_bytes(struct.pack("<4I", width * SCALE, height * SCALE, width, height) + data.tobytes())


def cut(walls, path, items):
    """The regions of a redrawn sheet, and those that are hardly like the original."""
    size = items[0].get("sheet", FIRST_SHEET) * SCALE
    page = np.asarray(Image.open(path).convert("RGB").resize((size, size), Image.Resampling.LANCZOS), float)
    page = np.pad(page, ((FARTHEST * SCALE,) * 2,) * 2 + ((0, 0),), mode="edge")
    out, doubtful = [], []
    for item in items:
        name, box = item["name"], item["box"]
        whole = walls.original(name)
        original = np.asarray(larger(around(whole, box)), float)
        height, width = original.shape[:2]
        x, y = ((v + FARTHEST) * SCALE for v in item["at"])
        (down, right), likeness = shift(page[y: y + height, x: x + width], original)
        if likeness < 0.35:
            doubtful.append(f"{name} ({likeness:.2f})")
            down = right = 0
        region = page[y + down: y + down + height, x + right: x + right + width]
        out.append(close(fit(region, original), box, whole.shape).round().astype(np.uint8))
    return out, doubtful


def assemble(walls, sheets, out, redrawn):
    layout = json.loads((sheets / "walls.json").read_text())
    detail = np.zeros((walls.firsts, SCALE, SCALE, 3), np.uint8)
    is_there = np.zeros(walls.firsts, bool)
    floors = {}
    jobs = []
    for sheet, items in layout.items():
        path = next((p for end in ("png", "jpg", "jpeg", "webp") if (p := redrawn / f"{sheet}.{end}").exists()), None)
        if path:
            jobs.append((walls, path, items))
    with Pool(6) as pool:
        sheets_cut = pool.starmap(cut, jobs, 1)
    for (_, path, items), (parts, doubtful) in zip(jobs, sheets_cut):
        for item, region in zip(items, parts):
            name = item["name"]
            if name in walls.textures:
                left, top, columns, rows = item["box"]
                owner = walls.textures[name][1][top: top + rows, left: left + columns]
                is_new = (owner >= 0) & ~is_there[owner]
                detail[owner[is_new]] = blocks(region)[is_new]
                is_there[owner[is_new]] = True
            else:
                floors[name] = region
        print(f"{path.stem}: {len(items)} regions" + (f", hardly like the original: {', '.join(doubtful)}" if doubtful else ""))
    for frame, first in SAME_DETAIL.items():
        if first in floors and frame in walls.flats:
            floors[frame] = fit(floors[first], np.asarray(larger(walls.flat(frame)), float))

    for kind in ("textures", "flats"):
        (out / kind).mkdir(parents=True, exist_ok=True)
    missing = []
    for name in walls.walls:
        pixels, owner = walls.textures[name]
        if not is_there[owner[owner >= 0]].all():
            missing.append(name)
            continue
        together = np.where((owner >= 0)[..., None, None, None], detail[owner], 0).swapaxes(1, 2)
        together = together.reshape(owner.shape[0] * SCALE, owner.shape[1] * SCALE, 3)
        save(out / "textures" / f"{name}.rgba", together.astype(float), pixels[..., 3])
    for name, pixels in floors.items():
        save(out / "flats" / f"{name}.rgba", pixels, np.full((64, 64), 255, np.uint8))
    print(f"{len(walls.walls) - len(missing)} of {len(walls.walls)} walls, {len(floors)} of {len(walls.flats)} floors -> {out}")
    if missing:
        print("not all pieces are there for:", *missing)


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "make":
        make(Walls(sys.argv[2]), Path(sys.argv[3]))
    elif len(sys.argv) in (5, 6) and sys.argv[1] == "assemble":
        sheets = Path(sys.argv[3])
        redrawn = Path(sys.argv[5]) if len(sys.argv) == 6 else sheets / "redrawn"
        assemble(Walls(sys.argv[2]), sheets, Path(sys.argv[4]), redrawn)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
