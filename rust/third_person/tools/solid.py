"""Round shapes that melt into each other, for Blender: skulls, flames, cloth.

A solid is a function that says for points (an array of x, y, z) how far they are outside; inside it is negative.
"""

import math

import numpy as np

import shapes


def ball(center, radius):
    """An ellipsoid; `radius` is a number or one for each axis."""
    center, radius = np.array(center, float), np.broadcast_to(np.array(radius, float), 3)
    return lambda p: (np.linalg.norm((p - center) / radius, axis=-1) - 1) * radius.min()


def rod(a, b, r, r2=None):
    """A stick with round ends from a to b, `r2` thick at b."""
    a, b, r2 = np.array(a, float), np.array(b, float), r if r2 is None else r2

    def far(p):
        t = np.clip(((p - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
        return np.linalg.norm(p - a - t[..., None] * (b - a), axis=-1) - (r + (r2 - r) * t)

    return far


def block(center, size, round=0.02):
    center, half = np.array(center, float), np.array(size, float) / 2 - round

    def far(p):
        q = np.abs(p - center) - half
        return np.linalg.norm(np.maximum(q, 0), axis=-1) + np.minimum(q.max(-1), 0) - round

    return far


def melt(k, *solids):
    """All of them, with soft seams that are about `k` wide."""

    def far(p):
        out = solids[0](p)
        for solid in solids[1:]:
            other = solid(p)
            h = np.clip(0.5 + 0.5 * (other - out) / k, 0, 1)
            out = other + (out - other) * h - k * h * (1 - h)
        return out

    return far


def without(solid, k, *holes):
    hole = melt(k, *holes) if len(holes) > 1 else holes[0]
    return lambda p: -melt(k, lambda q: -solid(q), hole)(p)


def both(solid):
    """The solid and its mirror image at x = 0."""
    return lambda p: solid(np.stack([np.abs(p[..., 0]), p[..., 1], p[..., 2]], -1))


def moved(solid, at, size=1.0, turn=0.0, nod=0.0):
    """`turn` around the upright axis, after a `nod` to the front, in degrees."""
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    d, t = math.cos(math.radians(nod)), math.sin(math.radians(nod))
    place = np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]]) @ np.array([[1, 0, 0], [0, d, -t], [0, t, d]])
    return lambda p: solid((p - np.array(at)) @ place / size) * size


def rough(solid, depth, scale, seed=0):
    """With bumps and dents of about 1 / `scale`."""
    random = np.random.default_rng(seed)
    waves = [(random.normal(size=3) * scale * 2 ** (i // 4), random.uniform(0, 7), 0.6 ** (i // 4)) for i in range(12)]

    def far(p):
        return solid(p) + depth * sum(a * np.sin(p @ w + o) for w, o, a in waves) / 3

    return far


def surface(solid, low, high, step, mat, smooth=2):
    """The skin of the solid as a mesh; the corners low and high have to lie outside of it."""
    axes = [np.arange(a, b + step, step) for a, b in zip(low, high)]
    grid = np.stack(np.meshgrid(*axes, indexing="ij"), -1)
    value = np.concatenate([solid(part) for part in np.array_split(grid, 16)])
    inside = value < 0
    cells = tuple(n - 1 for n in value.shape)
    total, count = np.zeros((*cells, 3)), np.zeros(cells)
    faces = []
    for axis in range(3):
        one, two = [slice(None)] * 3, [slice(None)] * 3
        one[axis], two[axis] = slice(None, -1), slice(1, None)
        a, b = value[tuple(one)], value[tuple(two)]
        at = np.argwhere(inside[tuple(one)] != inside[tuple(two)])
        t = (a / np.where(a == b, 1, a - b))[tuple(at.T)]
        point = grid[tuple(at.T)].copy()
        point[:, axis] += t * step
        u, v = (np.eye(3, dtype=int)[(axis + i) % 3] for i in (1, 2))
        around = [at - u - v, at - v, at, at - u]
        inner = np.all([(c >= 0).all(1) & (c < cells).all(1) for c in around], axis=0)
        for c in around:
            c = tuple(c[inner].T)
            np.add.at(total, c, point[inner])
            np.add.at(count, c, 1)
        flip = inside[tuple(one)][tuple(at.T)][inner]
        quads = np.stack([np.ravel_multi_index(tuple(c[inner].T), cells) for c in around], 1)
        faces.append(np.where(flip[:, None], quads, quads[:, ::-1]))
    used = np.flatnonzero(count.ravel())
    number = np.zeros(count.size, int)
    number[used] = np.arange(len(used))
    corners = total.reshape(-1, 3)[used] / count.ravel()[used][:, None]
    o = shapes.mesh("solid", corners.tolist(), number[np.concatenate(faces)].tolist())
    shapes.finish(o, mat)
    if smooth:
        s = o.modifiers.new("s", "SMOOTH")
        s.factor, s.iterations = 0.5, smooth
    return o


def paint(o, **looks):
    """Another material for the faces where its function of x, y, z is true; the first one that fits counts."""
    first = len(o.data.materials)
    for name in looks:
        o.data.materials.append(shapes.MAT[name.replace("_", " ")])
    for face in o.data.polygons:
        for i, holds in enumerate(looks.values()):
            if holds(*face.center):
                face.material_index = first + i
                break
    return o
