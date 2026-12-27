#!/usr/bin/env python3
"""Make contact sheets of original pictures, for an image model to redraw.

Usage: contact_sheets.py WAD OUTDIR

Writes OUTDIR/NAME.png and OUTDIR/layout.json, which says where on a sheet each
picture is, so that the redrawn sheet can be cut up again. The sheets are game
data: keep them out of version control.
"""

import json
import sys
from pathlib import Path

from PIL import Image

from extract_assets import Wad, patch_image, textures

GREEN = (0, 255, 0)
MAGENTA = (255, 0, 255)
GRAY = (128, 128, 128)
TALL = 1.2  # the pixels of the original screen are higher than wide


def faces(level):
    names = [f"STFST{level}{i}" for i in range(3)]
    return [*names, f"STFOUCH{level}", f"STFTL{level}0", f"STFTR{level}0", f"STFEVL{level}", f"STFKILL{level}"]


# name: (columns, rows, size in pixels, background, height of a pixel, room around the pictures, pictures)
SHEETS = {
    **{f"face_{i + 1}": (4, 2, (2048, 1152), GREEN, TALL, 0.86, faces(i)) for i in range(5)},
    "face_6": (2, 1, (2048, 1152), GREEN, TALL, 0.86, ["STFGOD0", "STFDEAD0"]),
    "digits": (4, 3, (2048, 1536), GREEN, TALL, 0.75, [*(f"STTNUM{i}" for i in range(10)), "STTPRCNT", "STTMINUS"]),
    "icons": (4, 3, (2048, 1536), MAGENTA, TALL, 0.75,
              [*(f"STKEYS{i}" for i in range(6)), "CLIPA0", "SHELA0", "ROCKA0", "CELLA0", "ARM1A0", "ARM2A0"]),
    "things_1": (4, 3, (2048, 1536), MAGENTA, TALL, 0.80,
                 ["SOULA0", "PINVA0", "PSTRA0", "SUITA0", "PVISA0", "PMAPA0", "BAR1A0", "COLUA0", "CANDA0", "ELECA0", "TRE1A0", "COL1A0"]),
    "things_2": (4, 3, (2048, 1536), GREEN, TALL, 0.80,
                 ["PINSA0", "CBRAA0", "TREDA0", "SMRTA0", "TBLUA0", "FCANA0", "TRE2A0", "SMITA0", "COL3A0", "FSKUA0", "COL6A0", "SMT2A0"]),
    "small_digits": (4, 3, (2048, 1536), GREEN, TALL, 0.75, [f"STYSNUM{i}" for i in range(10)]),
    "font": (8, 8, (2048, 2048), GREEN, TALL, 0.6, [f"STCFN{i:03}" for i in range(33, 96)]),
    # the status bar in three parts, below each other
    "bar": (1, 3, (2048, 2048), GRAY, TALL, 0.95, [f"BAR{i}" for i in range(3)]),
    "walls_test": (2, 2, (2048, 2048), GRAY, 1, 0.94, ["STARTAN3", "BROWN1", "BIGDOOR2", "TEKWALL1"]),
}


# where the parts of the status bar begin and end
BAR = (0, 104, 236, 320)
ARMS = 104  # where the weapons are on it


def bar(wad, palette):
    """The status bar with the weapons, in parts."""
    whole = patch_image(wad.get("STBAR"), palette)[0]
    arms = patch_image(wad.get("STARMS"), palette)[0]
    whole.paste(arms, (ARMS, 0), arms)
    return {f"BAR{i}": whole.crop((a, 0, b, whole.height)) for i, (a, b) in enumerate(zip(BAR, BAR[1:]))}


def enlarge(image, size):
    """Without dark edges where the picture ends."""
    red, green, blue, alpha = image.convert("RGBa").resize(size, Image.Resampling.BICUBIC).convert("RGBA").split()
    return Image.merge("RGBA", (red, green, blue, alpha))


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    wad, out = Wad(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    playpal = wad.get("PLAYPAL")
    palette = [(*playpal[3 * i: 3 * i + 3], 255) for i in range(256)]
    composed = {**dict(textures(wad, palette)), **bar(wad, palette)}

    layout = {}
    for sheet, (columns, rows, size, background, tall, room, names) in SHEETS.items():
        pictures = [composed[n] if n in composed else patch_image(wad.get(n), palette)[0] for n in names]
        cell = size[0] // columns, size[1] // rows
        page = Image.new("RGB", size, background)
        # most keep their sizes to each other; the others fill their cells
        fit = [min(cell[0] * room / p.width, cell[1] * room / (p.height * tall)) for p in pictures]
        if sheet not in ("icons", "walls_test", "things_1", "things_2"):
            fit = [min(fit)] * len(fit)
        places = {}
        for i, (name, picture, scale) in enumerate(zip(names, pictures, fit)):
            width, height = round(picture.width * scale), round(picture.height * tall * scale)
            x = i % columns * cell[0] + (cell[0] - width) // 2
            y = i // columns * cell[1] + (cell[1] - height) // 2
            large = enlarge(picture, (width, height))
            page.paste(large, (x, y), large)
            places[name] = {"place": [x, y, width, height], "size": list(picture.size)}
        page.save(out / f"{sheet}.png")
        layout[sheet] = {"size": size, "background": background, "pictures": places}
    (out / "layout.json").write_text(json.dumps(layout, indent=1))
    print(f"{len(layout)} sheets -> {out}")


if __name__ == "__main__":
    main()
