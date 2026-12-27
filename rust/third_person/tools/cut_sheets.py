#!/usr/bin/env python3
"""Cut redrawn contact sheets into the pictures of the status bar, the font and some items.

Usage: cut_sheets.py WAD SHEETS OUTDIR

SHEETS is the output of contact_sheets.py. Those that are in SHEETS/redrawn become OUTDIR/sprites/NAME.rgba: four u32
(width and height in pixels, and in pixels of the original with a margin of one at each side), then the pixels.
"""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from contact_sheets import ARMS, BAR, enlarge
from extract_assets import Wad, patch_image

SKIPPED = ("walls_test",)  # not for this script
SMALLEST_BAR = 6  # pixels of the bar for one of the original


def opened(page, background):
    """The picture without its background, from 0 to 1: colors, and how opaque they are."""
    page = np.asarray(page.convert("RGB")).astype(float) / 255
    red, green, blue = page[..., 0], page[..., 1], page[..., 2]
    # how much more of the background's color there is than any color of a picture has
    seen = green - np.maximum(red, blue) if background == [0, 255, 0] else np.minimum(red, blue) - green
    alpha = np.clip((1 - np.clip(seen, 0, 1) - 0.06) / 0.88, 0, 1)
    back = np.array(background) / 255
    colors = (page - (1 - alpha[..., None]) * back) / np.maximum(alpha[..., None], 0.05)
    colors = np.clip(colors, 0, 1)
    # what is left of the background's color at the edges
    if background == [0, 255, 0]:
        colors[..., 1] = np.minimum(colors[..., 1], np.maximum(colors[..., 0], colors[..., 2]))
    return colors, alpha


def spread(colors, alpha):
    """Gives what is empty the colors next to it, which smooth filters mix into the edges."""
    known = alpha > 0.5
    colors = np.where(known[..., None], colors, 0)
    for _ in range(12):
        near, count = np.zeros_like(colors), np.zeros(known.shape)
        for axis in (0, 1):
            for step in (-1, 1):
                near += np.roll(colors * known[..., None], step, axis)
                count += np.roll(known, step, axis)
        new = ~known & (count > 0)
        colors[new] = near[new] / count[new][:, None]
        known |= new
    return colors


def save(path, colors, alpha, size):
    pixels = (np.dstack([colors, alpha]) * 255 + 0.5).astype(np.uint8)
    path.write_bytes(struct.pack("<4I", pixels.shape[1], pixels.shape[0], *size) + pixels.tobytes())


def with_margin(image, scale):
    """An opaque picture, enlarged, with the margin of one pixel of the original."""
    margin = scale, scale
    pixels = np.asarray(image.convert("RGB")).astype(float) / 255
    colors = np.pad(pixels, (margin, margin, (0, 0)), mode="edge")
    alpha = np.pad(np.ones(pixels.shape[:2]), (margin, margin))
    return colors, alpha


def bar(page, places, ratio, wad, out):
    """Puts the parts of the status bar together again."""
    playpal = wad.get("PLAYPAL")
    palette = [(*playpal[3 * i: 3 * i + 3], 255) for i in range(256)]
    old = patch_image(wad.get("STBAR"), palette)[0]
    scale = max(SMALLEST_BAR, round(places["BAR0"]["place"][2] * ratio / places["BAR0"]["size"][0]))
    whole = Image.new("RGB", (old.width * scale, old.height * scale))
    for i, (start, end) in enumerate(zip(BAR, BAR[1:])):
        x, y, width, height = (v * ratio for v in places[f"BAR{i}"]["place"])
        size = (end - start) * scale, old.height * scale
        whole.paste(page.convert("RGB").resize(size, Image.Resampling.LANCZOS, (x, y, x + width, y + height)), (start * scale, 0))
    arms = patch_image(wad.get("STARMS"), palette)[0]
    place = ARMS * scale, 0, (ARMS + arms.width) * scale, arms.height * scale
    save(out / "STARMS.rgba", *with_margin(whole.crop(place), scale), (arms.width + 2, arms.height + 2))
    # below the weapons is what deathmatches show there
    frags = old.crop((ARMS, 0, ARMS + arms.width, old.height))
    whole.paste(enlarge(frags, (frags.width * scale, frags.height * scale)).convert("RGB"), place[:2])
    save(out / "STBAR.rgba", *with_margin(whole, scale), (old.width + 2, old.height + 2))


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    wad, sheets, out = Wad(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]) / "sprites"
    out.mkdir(parents=True, exist_ok=True)
    for name, sheet in json.loads((sheets / "layout.json").read_text()).items():
        file = sheets / "redrawn" / f"{name}.png"
        if name in SKIPPED or not file.exists():
            continue
        page = Image.open(file)
        ratio = page.width / sheet["size"][0]
        if abs(page.height / sheet["size"][1] / ratio - 1) > 0.02:
            print(f"{name}: has another shape than the sheet, left out")
            continue
        if name == "bar":
            bar(page, sheet["pictures"], ratio, wad, out)
        else:
            colors, alpha = opened(page, sheet["background"])
            for picture, entry in sheet["pictures"].items():
                x, y, width, height = (v * ratio for v in entry["place"])
                across, down = width / entry["size"][0], height / entry["size"][1]  # a pixel of the original
                left, top = round(x - across), round(y - down)
                part = slice(top, round(y + height + down)), slice(left, round(x + width + across))
                size = entry["size"][0] + 2, entry["size"][1] + 2
                cut = spread(colors[part], alpha[part])
                save(out / f"{picture}.rgba", cut, alpha[part], size)
                if name == "small_digits":
                    # the same in gray, for weapons that the player does not have
                    gray = np.repeat(cut.max(2, keepdims=True) * 0.6, 3, 2)
                    save(out / f"{picture.replace('STYS', 'STG')}.rgba", gray, alpha[part], size)
        print(f"{name}: {len(sheet['pictures'])} pictures")


if __name__ == "__main__":
    main()
