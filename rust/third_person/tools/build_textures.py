#!/usr/bin/env python3
"""Build replacement textures and the barrel model for E1M1 from Quaternius packs (CC0).

Usage: build_textures.py EXTRACTED_WAD_DIR PACK_DIR OUTDIR

EXTRACTED_WAD_DIR is the output of extract_assets.py; only the size and average
colour of the original surfaces are taken from it. PACK_DIR holds the downloaded
"Downtown City" and "Modular SciFi" MegaKit and "Sci-Fi Essentials Kit" zips. Surfaces not listed here keep
their WAD look. Files are NAME.rgba: four u32 (pixel width and height, width and
height in map units) followed by the pixels. props/barrel.mesh is a list of
triangle corners, six f32 each: position in map units (z up), u, v, shade.
"""

import io
import struct
import sys
import zipfile
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image

SCALE = 4  # pixels per map unit
TINT = 0.75  # how far towards the original's average colour
BRIGHTEN = 1.2

CITY = ("Downtown City MegaKit[Standard].zip", "Textures/T_{}.png")
SCIFI = ("Modular SciFi MegaKit[Standard].zip",
         "Modular SciFi MegaKit[Standard]/Textures/T_{}.png")
SOURCES = {
    "brick": (CITY, "RedBrick"),
    "concrete": (CITY, "Concrete"),
    "asphalt": (CITY, "Concrete_Asphalt"),
    "dirt": (CITY, "Dirt"),
    "metal": (CITY, "MetalConcrete"),
    "marble": (CITY, "MarbleFloor"),
    "frames": (SCIFI, "Trim_01"),
    "panels": (SCIFI, "Trim_02"),
}

# strips of a source, top to bottom: (source, first row, last row, share of the height)
PANELS = [("panels", 100, 535, 0.4), ("panels", 500, 1310, 0.6)]
TECH = [("panels", 1300, 1770, 0.5), ("panels", 1300, 1770, 0.5)]
DARK = [("frames", 1030, 1905, 1.0)]
DOOR = [("frames", 0, 700, 0.45), ("frames", 1030, 1905, 0.55)]


def whole(name):
    return [(name, 0, 2048, 1.0)]


# name: (strips, map units after which the strips repeat; None = once across)
WALLS = {
    **{n: (PANELS, 128) for n in ("STARTAN1", "STARTAN3", "STARG3", "STARGR1")},
    **{n: (whole("brick"), 128) for n in ("BROWN1", "BROWN96", "BROWN144")},
    **{n: (DARK, 128) for n in ("BROWNGRN", "SLADWALL")},
    **{n: (TECH, 128) for n in ("COMPUTE2", "COMPTALL", "COMPSPAN", "COMPTILE",
                                "TEKWALL1", "TEKWALL4")},
    **{n: (DOOR, None) for n in ("BIGDOOR2", "BIGDOOR4", "DOOR3")},
    "SUPPORT2": (whole("metal"), 64),
    "STEP1": (whole("concrete"), 128),
    "STEP6": (whole("concrete"), 128),
    "NUKE24": (whole("concrete"), 128),
}
# name: (strips, width and height in map units)
FLATS = {
    "FLOOR4_8": (DARK, (192, 96)),
    "FLOOR5_1": (DARK, (192, 96)),
    "FLOOR5_2": (whole("dirt"), (256, 256)),
    "FLOOR7_1": (whole("dirt"), (256, 256)),
    "FLAT5_5": (whole("asphalt"), (192, 192)),
    "FLAT18": (whole("concrete"), (192, 192)),
    "FLAT20": (whole("marble"), (192, 192)),
    "STEP2": (whole("metal"), (128, 128)),
    "FLAT14": ([("panels", 500, 1310, 1.0)], (128, 64)),
}


@lru_cache(maxsize=None)
def source(packs, name):
    """A source picture with its relief and ambient occlusion baked in."""
    (archive, pattern), stem = SOURCES[name]
    with zipfile.ZipFile(Path(packs) / archive) as z:
        def load(kind, missing=None):
            file = pattern.format(f"{stem}_{kind}")
            if missing and file not in z.namelist():
                return np.broadcast_to(np.array(missing, np.float32), (2048, 2048, 3))
            image = Image.open(io.BytesIO(z.read(file))).convert("RGB")
            return np.asarray(image.resize((2048, 2048)), np.float32) / 255
        colour = load("BaseColor")
        # not every material has both: then it is flat and unoccluded
        normal = load("Normal", (0.5, 0.5, 1.0))
        orm = load("ORM", (1.0, 1.0, 0.0))
    light = np.array([-0.4, 0.5, 0.75], np.float32)
    light /= np.linalg.norm(light)
    relief = 1 + 0.9 * ((normal * 2 - 1) @ light - light[2])
    return np.clip(colour * (relief * (0.4 + 0.6 * orm[..., 0]))[..., None], 0, 1)


def compose(packs, strips, width, height, period):
    """Stack the strips into `width` x `height` pixels, repeating every `period` pixels."""
    tile = Image.new("RGB", (period, height))
    y = 0
    for i, (name, y0, y1, share) in enumerate(strips):
        h = height - y if i == len(strips) - 1 else round(height * share)
        cut = Image.fromarray((source(packs, name)[y0:y1] * 255).astype(np.uint8))
        tile.paste(cut.resize((period, h), Image.LANCZOS), (0, y))
        y += h
    out = Image.new("RGB", (width, height))
    for x in range(0, width, period):
        out.paste(tile, (x, 0))
    return out


def tint(image, original):
    pixels = np.asarray(image, np.float32)
    old = np.asarray(original.convert("RGBA"), np.float32)
    target = old[old[..., 3] > 0][:, :3].mean(axis=0) * BRIGHTEN
    gain = 1 + TINT * (target / np.maximum(pixels.mean(axis=(0, 1)), 1) - 1)
    return Image.fromarray(np.clip(pixels * gain, 0, 255).astype(np.uint8))


def save(path, image, units):
    header = struct.pack("<4I", *image.size, *units)
    path.with_suffix(".rgba").write_bytes(header + image.convert("RGBA").tobytes())
    image.save(path.with_suffix(".png"))


ESSENTIALS = "Sci-Fi Essentials Kit[Standard].zip"
BARREL_HEIGHT = 34  # map units
CAP_COLOUR = (133, 120, 102)
HAZARD = (1.35, 0.45, 0.3)


def barrel(packs, out):
    """Turn the pack's barrel into triangles with the light baked into each corner."""
    with zipfile.ZipFile(packs / ESSENTIALS) as z:
        lines = z.read("OBJ/Prop_Barrel1.obj").decode().splitlines()
        picture = z.read("Textures/T_Props_Batch1_BaseColor.png")
    data = {"v": [], "vt": [], "vn": []}
    corners = []
    for words in map(str.split, lines):
        if not words:
            continue
        if words[0] in data:
            data[words[0]].append([float(w) for w in words[1:]])
        elif words[0] == "f":
            face = [[int(i) - 1 for i in w.split("/")] for w in words[1:]]
            for i in range(2, len(face)):
                corners += [face[0], face[i - 1], face[i]]
    scale = BARREL_HEIGHT / max(v[1] for v in data["v"])
    light = np.array([-0.5, 0.7, 0.5])
    light /= np.linalg.norm(light)
    mesh = bytearray()
    for v, vt, vn in corners:
        x, y, z_ = (c * scale for c in data["v"][v])
        u, w = data["vt"][vt][:2]
        shade = 0.65 + 0.55 * max(0.0, float(np.dot(data["vn"][vn], light)))
        # the model has y up, the map z up
        mesh += struct.pack("<6f", x, -z_, y, u, 1 - w, shade)
    (out / "barrel.mesh").write_bytes(mesh)
    image = Image.open(io.BytesIO(picture)).convert("RGB").resize((1024, 1024), Image.LANCZOS)
    # these explode: paint the grey parts red so that they stand out, keep the coloured ones
    pixels = np.asarray(image, np.float32)
    grey = (pixels.max(axis=2) - pixels.min(axis=2) < 40)[..., None]
    pixels = np.where(grey, np.clip(pixels * HAZARD, 0, 255), pixels)
    save(out / "barrel", Image.fromarray(pixels.astype(np.uint8)), (1, 1))


def cap(packs, out):
    """The top of a wall: a strip of trim, its length along the wall and its width across."""
    image = compose(str(packs), [("panels", 30, 290, 1.0)], 512, 96, 512)
    pixels = np.asarray(image, np.float32)
    pixels = pixels * (np.array(CAP_COLOUR) / pixels.mean(axis=(0, 1)))
    save(out / "CAP", Image.fromarray(np.clip(pixels, 0, 255).astype(np.uint8)), (128, 1))


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    wad, packs, out = map(Path, sys.argv[1:])
    for folder in ("textures", "flats", "props"):
        (out / folder).mkdir(parents=True, exist_ok=True)
    for name, (strips, period) in WALLS.items():
        original = Image.open(wad / "textures" / f"{name}.png")
        w, h = original.size
        image = compose(str(packs), strips, w * SCALE, h * SCALE, (period or w) * SCALE)
        save(out / "textures" / name, tint(image, original), (w, h))
    for name, (strips, (w, h)) in FLATS.items():
        original = Image.open(wad / "flats" / f"{name}.png")
        image = compose(str(packs), strips, w * SCALE, h * SCALE, w * SCALE)
        save(out / "flats" / name, tint(image, original), (w, h))
    barrel(packs, out / "props")
    cap(packs, out / "props")
    print(f"{len(WALLS)} textures, {len(FLATS)} flats, wall tops, barrel -> {out}")


if __name__ == "__main__":
    main()
