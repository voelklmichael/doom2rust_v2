"""Draws the pictures of the weapon bar from the models of the items and from the pictures of the weapons in the hands.

    python3 icons.py TEXTURES
"""
import pathlib
import struct
import sys
from multiprocessing import Pool

import numpy as np
from PIL import Image

from cut_sheets import save

# the pictures that the bar shows, with the models of the same things
MODELS = {"SHOTA0": "SHOT", "SGN2A0": "SGN2", "MGUNA0": "MGUN", "LAUNA0": "LAUN", "PLASA0": "PLAS", "BFUGA0": "BFUG", "CSAWA0": "CSAW"}
HANDS = {"PUNGA0": "fist", "PISGA0": "pistol"}
WIDTH = 168
FINER = 4
# what the bar has room for, in its own pixels, so that every icon is as large as it can be
ROOM = 84, 46


def read(path):
    """The corners (place, normal, texture, color, glow) of a model as it stands, triangle by triangle, and the textures."""
    data = path.read_bytes()
    textures, parts, corners, indices, joints, clips = struct.unpack_from("<6I", data, 4)
    at, pictures = 28, []
    for _ in range(textures):
        w, h = struct.unpack_from("<2I", data, at)
        pictures.append(np.frombuffer(data, "u1", w * h * 4, at + 8).reshape(h, w, 4) / 255)
        at += 8 + w * h * 4
    parts = [struct.unpack_from("<5I", data, at + 20 * i) for i in range(parts)]
    at += 20 * len(parts)
    corner = np.frombuffer(data, np.dtype([("f", "<f4", 8), ("b", "u1", 16)]), corners, at)
    index = np.frombuffer(data, "<u4", indices, at + 48 * corners)
    at += 48 * corners + 4 * indices + 20 * clips
    # the frames of all clips follow each other; the first one is how it lies there
    pose = np.frombuffer(data, "<f4", joints * 12, at).reshape(joints, 3, 4)
    f, b = corner["f"], corner["b"] / 255
    bones = corner["b"][:, 4:8]
    place = np.einsum("nk,nkij,nj->ni", b[:, 8:12], pose[bones], np.c_[f[:, :3], np.ones(corners)])
    normal = np.einsum("nk,nkij,nj->ni", b[:, 8:12], pose[bones][..., :3], f[:, 3:6])
    normal /= np.linalg.norm(normal, axis=1)[:, None] + 1e-6
    for detail, picture, first, count, _ in parts:
        if detail == 0 and count:
            yield pictures[picture], [a[index[first:first + count]].reshape(-1, 3, a.shape[1]) for a in (place, normal, f[:, 6:8], b[:, :4], b[:, 12:13])]


def draw(path):
    """The front of a model, lit from the top left."""
    parts = list(read(path))
    seen = np.concatenate([p[0].reshape(-1, 3) for _, p in parts])
    low, high = seen.min(0), seen.max(0)
    scale = WIDTH * FINER / (high[1] - low[1])
    w, h = WIDTH * FINER, int((high[2] - low[2]) * scale) + 1
    colors, depth, alpha = np.zeros((h, w, 3)), np.full((h, w), -np.inf), np.zeros((h, w))
    light = np.array([0.55, -0.45, 0.70])
    for picture, (place, normal, uv, color, glow) in parts:
        x, y = (place[..., 1] - low[1]) * scale, (high[2] - place[..., 2]) * scale
        area = (x[:, 1] - x[:, 0]) * (y[:, 2] - y[:, 0]) - (x[:, 2] - x[:, 0]) * (y[:, 1] - y[:, 0])
        for t in np.flatnonzero(np.abs(area) > 1e-3):
            x0, x1 = int(max(x[t].min(), 0)), int(min(x[t].max() + 1, w - 1))
            y0, y1 = int(max(y[t].min(), 0)), int(min(y[t].max() + 1, h - 1))
            px, py = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
            b = ((px - x[t, 0]) * (y[t, 2] - y[t, 0]) - (x[t, 2] - x[t, 0]) * (py - y[t, 0])) / area[t]
            c = ((x[t, 1] - x[t, 0]) * (py - y[t, 0]) - (px - x[t, 0]) * (y[t, 1] - y[t, 0])) / area[t]
            of = np.stack([1 - b - c, b, c], -1)
            far = of @ place[t, :, 0]
            inside = (of >= -1e-4).all(-1) & (far > depth[py, px])
            if not inside.any():
                continue
            of, px, py, far = of[inside], px[inside], py[inside], far[inside]
            u, v = (of @ uv[t]).T
            texel = picture[(v % 1 * picture.shape[0]).astype(int) % picture.shape[0], (u % 1 * picture.shape[1]).astype(int) % picture.shape[1]]
            kept = texel[:, 3] > 0.5
            n = of @ normal[t]
            lit = 0.55 + 1.25 * np.clip(n @ light, 0, 1)
            g = of @ glow[t]
            lit = lit[:, None] * (1 - g) + g
            shade = texel[:, :3] * (of @ color[t])[:, :3] * lit
            colors[py[kept], px[kept]], depth[py[kept], px[kept]], alpha[py[kept], px[kept]] = shade[kept], far[kept], 1
    return np.dstack([np.clip(colors, 0, 1), alpha])


def in_hands(path):
    """The part of a picture of a weapon in the hands that shows something."""
    w, h = struct.unpack_from("<2I", path.read_bytes())
    image = np.frombuffer(path.read_bytes(), "u1", w * h * 4, 24).reshape(h, w, 4) / 255
    rows, columns = np.flatnonzero(image[..., 3].max(1) > 0.1), np.flatnonzero(image[..., 3].max(0) > 0.1)
    image = image[rows[0]:rows[-1] + 1, columns[0]:columns[-1] + 1]
    # no more of the arm than fits
    return image[:int(image.shape[1] * 1.15)]


def smaller(image, width):
    """With the colors weighed by how much of a pixel is covered, so that the edge does not become dark."""
    size = width, max(1, round(image.shape[0] * width / image.shape[1]))
    bands = np.dstack([image[..., :3] * image[..., 3:], image[..., 3:]])
    bands = np.dstack([Image.fromarray(bands[..., i].astype("f4")).resize(size, Image.BOX) for i in range(4)])
    return bands[..., :3] / np.maximum(bands[..., 3:], 1e-3), bands[..., 3]


def main(folder):
    with Pool(4) as pool:
        drawn = pool.map(draw, [folder / "models" / f"{name}.model" for name in MODELS.values()], chunksize=1)
    pictures = dict(zip(MODELS, drawn))
    pictures |= {icon: in_hands(sorted((folder / "weapons").glob(f"{name}_ready_*.rgba"))[0]) for icon, name in HANDS.items()}
    for icon, image in pictures.items():
        colors, alpha = smaller(image, WIDTH if icon in MODELS else WIDTH * 2 // 3)
        scale = min(ROOM[0] / alpha.shape[1], ROOM[1] / alpha.shape[0])
        save(folder / "sprites" / f"{icon}.rgba", colors, alpha, [max(1, round(side * scale)) for side in alpha.shape[::-1]])


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
