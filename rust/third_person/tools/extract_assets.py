#!/usr/bin/env python3
"""Extract sprites, wall textures and flats from a Doom IWAD to PNG.

Usage: extract_assets.py WAD OUTDIR

Writes OUTDIR/{sprites,textures,flats}/*.png and OUTDIR/sprites.csv with the
size and drawing offset of every sprite. The output is game data from the WAD:
keep it out of version control.
"""

import csv
import struct
import sys
from pathlib import Path

from PIL import Image


def name_of(raw):
    return raw.split(b"\0")[0].decode("ascii").upper()


class Wad:
    def __init__(self, path):
        self.data = Path(path).read_bytes()
        kind, count, table = struct.unpack_from("<4sii", self.data, 0)
        if kind not in (b"IWAD", b"PWAD"):
            sys.exit(f"{path}: not a WAD file")
        self.lumps = []
        for i in range(count):
            pos, size, name = struct.unpack_from("<ii8s", self.data, table + 16 * i)
            self.lumps.append((name_of(name), pos, size))
        self.index = {name: i for i, (name, _, _) in enumerate(self.lumps)}

    def lump(self, i):
        _, pos, size = self.lumps[i]
        return self.data[pos : pos + size]

    def get(self, name):
        return self.lump(self.index[name])

    def between(self, start, end):
        for i in range(self.index[start] + 1, self.index[end]):
            if self.lumps[i][2]:
                yield self.lumps[i][0], self.lump(i)


def patch_image(raw, palette):
    """Decode a column-based patch; return (RGBA image, left, top offset)."""
    width, height, left, top = struct.unpack_from("<hhhh", raw, 0)
    image = Image.new("RGBA", (width, height))
    pixels = image.load()
    for x in range(width):
        pos = struct.unpack_from("<i", raw, 8 + 4 * x)[0]
        while raw[pos] != 0xFF:
            row, length = raw[pos], raw[pos + 1]
            for i in range(length):
                if row + i < height:
                    pixels[x, row + i] = palette[raw[pos + 3 + i]]
            pos += length + 4
    return image, left, top


def textures(wad, palette):
    """Compose every wall texture from its patches."""
    pnames = wad.get("PNAMES")
    count = struct.unpack_from("<i", pnames, 0)[0]
    names = [name_of(pnames[4 + 8 * i : 12 + 8 * i]) for i in range(count)]
    patches = {}
    for lump in ("TEXTURE1", "TEXTURE2"):
        if lump not in wad.index:
            continue
        raw = wad.get(lump)
        total = struct.unpack_from("<i", raw, 0)[0]
        for offset in struct.unpack_from(f"<{total}i", raw, 4):
            name, _, width, height, _, parts = struct.unpack_from("<8sihhih", raw, offset)
            image = Image.new("RGBA", (width, height))
            for p in range(parts):
                x, y, number = struct.unpack_from("<hhh", raw, offset + 22 + 10 * p)
                patch = names[number]
                if patch not in patches:
                    patches[patch] = patch_image(wad.get(patch), palette)[0]
                image.paste(patches[patch], (x, y), patches[patch])
            yield name_of(name), image


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    wad = Wad(sys.argv[1])
    out = Path(sys.argv[2])
    for folder in ("sprites", "textures", "flats"):
        (out / folder).mkdir(parents=True, exist_ok=True)

    playpal = wad.get("PLAYPAL")
    palette = [(*playpal[3 * i : 3 * i + 3], 255) for i in range(256)]
    # Sprite frame letters run past 'Z' into characters unsafe in file names.
    safe = str.maketrans({"[": "(", "]": ")", "\\": "^"})

    rows = []
    for name, raw in wad.between("S_START", "S_END"):
        image, left, top = patch_image(raw, palette)
        file = name.translate(safe) + ".png"
        image.save(out / "sprites" / file)
        rows.append((name, file, image.width, image.height, left, top))
    with open(out / "sprites.csv", "w", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow(("lump", "file", "width", "height", "left", "top"))
        writer.writerows(rows)

    walls = 0
    for name, image in textures(wad, palette):
        image.save(out / "textures" / (name.translate(safe) + ".png"))
        walls += 1

    flats = 0
    for name, raw in wad.between("F_START", "F_END"):
        if len(raw) != 64 * 64:
            continue
        image = Image.new("RGBA", (64, 64))
        image.putdata([palette[b] for b in raw])
        image.save(out / "flats" / (name.translate(safe) + ".png"))
        flats += 1

    print(f"{len(rows)} sprites, {walls} textures, {flats} flats -> {out}")


if __name__ == "__main__":
    main()
