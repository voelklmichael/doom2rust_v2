"""Bodies on poles and chains, for build_props.py. One pixel of the original is one here; x = 0 is the pole or the chain."""

import math

import numpy as np
from mathutils import Matrix as M, Vector as V

import shapes
from shapes import material, tube
from solid import ball, both, melt, moved, rod, rough, surface, without


def materials(spots):
    material("pale skin", (0.72, 0.29, 0.105), 0, 0.5, 0.2, 50, dirt=0.75)
    spots("pale skin", (0.34, 0.014, 0.008), 7, 0.50, 0.60)
    material("camo", (0.32, 0.235, 0.125), 0, 0.8, 0.6, 60, dirt=0.75)
    spots("camo", (0.022, 0.025, 0.012), 27, 0.46, 0.52)
    spots("camo", (0.27, 0.010, 0.007), 6, 0.53, 0.60)
    material("soaked", (0.22, 0.010, 0.008), 0, 0.5, 0.4, 60, dirt=0.75)
    spots("soaked", (0.10, 0.075, 0.035), 27, 0.52, 0.60)
    material("green cloth", (0.075, 0.105, 0.045), 0, 0.75, 0.5, 60, dirt=0.6)
    spots("green cloth", (0.34, 0.014, 0.012), 7, 0.47, 0.54)
    material("vest", (0.23, 0.17, 0.09), 0.1, 0.55, 0.2, 40, dirt=0.65)
    spots("vest", (0.30, 0.010, 0.008), 6, 0.54, 0.62)
    material("red boots", (0.30, 0.022, 0.018), 0, 0.5, 0.25, 40, dirt=0.65)
    material("fat", (0.70, 0.27, 0.13), 0, 0.4, 0.2, 40, dirt=0.5)
    material("rope", (0.17, 0.115, 0.055), 0, 0.8, 0.3, 40, dirt=0.6)
    material("old blood", (0.105, 0.001, 0.001), 0, 0.3, 0.1, 20, dirt=0.5)
    material("chain", (0.26, 0.26, 0.265), 0.6, 0.4, 0.1, 6, dirt=0.5)


def part(solid, low, high, mat, bumps=0.25, seed=1, step=0.42):
    return surface(rough(solid, bumps, 0.7, seed), low, high, step, mat, 1)


def path(points, radii, k=1.0):
    return melt(k, *[rod(a, b, r, r2) for a, b, r, r2 in zip(points, points[1:], radii, radii[1:])])


def folds(solid, depth=0.22, wide=1.5):
    return lambda p: solid(p) + depth * np.sin(p[..., 2] * wide + 2.2 * np.sin(p[..., 0] * 0.55 + p[..., 1] * 0.4))


def raw(at, r, drips=()):
    """Where something is missing: torn flesh, and what hangs down from it."""
    x, y, z = at
    lumps = [ball(at, (r, r, r * 0.8))]
    lumps += [ball((x + r * 0.55 * math.cos(a), y + r * 0.55 * math.sin(a), z + 0.3 * math.sin(3 * a)), r * 0.5) for a in np.arange(5) * 1.26]
    lumps += [rod((x + dx, y, z), (x + dx * 1.15, y, z - length), 0.8, 0.28) for dx, length in drips]
    far = r * 1.6 + max([abs(d[0]) for d in drips], default=0) + 1
    down = max([d[1] for d in drips], default=0) + r * 1.5 + 1
    surface(rough(melt(0.8, *lumps), 0.22, 1.5, 3), (x - far, y - r * 1.8 - 1, z - down), (x + far, y + r * 1.8 + 1, z + r * 1.8 + 1), 0.36, "flesh", 1)
    # the end of a bone
    surface(ball((x, y - r * 0.35, z - r * 0.55), (r * 0.30, r * 0.30, r * 0.42)), (x - r, y - 2 * r, z - 2 * r), (x + r, y + r, z + r), 0.25, "old bone")


def pole(high, *splashes):
    pool = [ball((dx, dy, 0), (r, r * 0.8, 0.5)) for dx, dy, r in ((0, 0, 8), (7, 1, 5), (-6, -1, 5), (2, -4, 4.5), (-2, 4, 5), (12, 0, 2), *splashes)]
    surface(melt(0.6, *pool), (min([-14, *[x - 5 for x, *_ in splashes]]), -9, -0.6), (17, 9, 1.5), 0.35, "old blood")
    o = shapes.lathe((0, 0), [(0, 1.35), (high * 0.7, 1.2), (high - 4, 1.0), (high, 0.05)], "old blood", 14)
    o.matrix_world = M.Rotation(math.pi / 2, 4, "X")


def chain(low, high, x=0.0):
    n = max(2, round((high - low) / 3.2))
    for i in range(n):
        shapes.torus((x, 0, low + (i + 0.5) * (high - low) / n), 1.55, 0.58, "chain", "Y")
        o = shapes.bpy.context.object
        o.data.transform(M.Diagonal((0.72, 1.32, 1, 1)))
        if i % 2:
            o.rotation_euler.z += math.pi / 2


def head(at, r, nod=0, turn=0, mat="pale skin"):
    """Bald, and thrown back or forward."""
    face = melt(
        0.35,
        ball((0, 0.15, 0.35), (0.80, 0.95, 0.85)),
        ball((0, -0.25, -0.35), (0.60, 0.62, 0.65)),
        rod((0, -0.86, 0.08), (0, -0.98, -0.25), 0.10, 0.15),
        both(rod((0.45, -0.72, 0.28), (0.10, -0.85, 0.24), 0.12)),
        both(ball((0.80, 0.05, -0.05), (0.10, 0.18, 0.25))),
    )
    face = without(face, 0.10, both(ball((0.30, -0.90, 0.08), (0.19, 0.20, 0.13))), ball((0, -0.90, -0.60), (0.24, 0.24, 0.14)))
    o = surface(face, (-1.2, -1.4, -1.3), (1.2, 1.4, 1.5), 0.075, mat, 1)
    dark = surface(melt(0.05, both(ball((0.30, -0.70, 0.08), (0.17, 0.10, 0.11))), ball((0, -0.68, -0.60), (0.22, 0.10, 0.12))), (-0.8, -1.2, -1), (0.8, 0, 0.5), 0.06, "dark")
    place = M.Translation(at) @ M.Rotation(math.radians(turn), 4, "Z") @ M.Rotation(math.radians(nod), 4, "X") @ M.Scale(r, 4)
    o.matrix_world = place
    dark.matrix_world = place


def around(points, r):
    return [min(p[i] for p in points) - r for i in range(3)], [max(p[i] for p in points) + r for i in range(3)]


def limb(points, radii, mat, wrinkled=True, seed=1):
    """An arm or a leg through these points."""
    solid = path(points, radii)
    return part(folds(solid) if wrinkled else solid, *around(points, max(radii) + 1.5), mat, 0.25 if wrinkled else 0.12, seed)


def hand(at, way, r=1.5):
    x, y, z = at
    fingers = [rod(at, (x + way[0] * 3.6 + dx, y + way[1] * 3.6 - 0.3, z + way[2] * 3.6), r * 0.45, r * 0.3) for dx in (-r * 0.7, 0, r * 0.7)]
    part(melt(0.5, ball(at, (r, r * 0.8, r * 1.2)), *fingers), *around([at], 6), "pale skin", 0.04, 2, 0.3)


def boot(ankle, toe, top, mat="red boots"):
    solid = melt(0.9, rod(top, ankle, 3.2, 2.7), rod(ankle, toe, 2.7, 2.1))
    part(solid, *around([ankle, toe, top], 4.5), mat, 0.12)


def cut(at, r, down):
    """The end of something cut off, which one sees from the front: skin, flesh in it, and bone."""
    down = V(down).normalized()
    at = V(at)
    for size, far, mat, bumps in ((1.0, 0.0, "pale skin", 0.12), (0.80, 0.24, "flesh", 0.30)):
        middle = at + down * r * far
        part(ball(tuple(middle), (r * size, r * size * 0.9, r * 0.85)), *around([middle], r * 1.3), mat, bumps, 5)
    # torn strands around the bone
    side = down.cross(V((0, 1, 0))).normalized()
    ends = [at + down * r * 0.92 + side * math.cos(a) * r * 0.5 + V((0, -math.sin(a) * r * 0.4, 0)) for a in np.arange(9) * 0.7]
    strands = [rod(tuple(at + down * r * 0.5), tuple(p + down * r * (0.12 + 0.10 * (i % 3))), r * 0.22, r * 0.10) for i, p in enumerate(ends)]
    part(melt(0.5, *strands), *around(ends, r * 0.8), "flesh", 0.2, 4, 0.3)
    middle = at + down * r * 1.05
    part(rod(tuple(at), tuple(middle), r * 0.20), *around([at, middle], r * 0.5), "fat", 0.05, 2, 0.24)


def run_down(places, mat="flesh"):
    """Blood that hangs in strings: x, y, z, how long and how thick."""
    drops = [rod((x, y, z + 1.5), (x + 0.3 * math.sin(3 * x), y, z - length), r, r * 0.35) for x, y, z, length, r in places]
    ends = [(x, y, z + 2) for x, y, z, *_ in places] + [(x, y, z - length) for x, y, z, length, _ in places]
    part(melt(0.7, *drops), *around(ends, 2.5), mat, 0.12, 3, 0.32)


def impaled(has_arm):
    """Two that hang bent over on a pole. All places are those of the pixels of the original, from the pole and the ground."""

    def build():
        pole(66, *(() if has_arm else ((-13, 0, 4.0), (-18.5, 1, 3.0), (-22, -1, 1.4))))
        if has_arm:  # from behind, the head hangs forward
            part(folds(melt(2.0, ball((-0.3, 0, 34), (8.2, 4.6, 5.0)), ball((0.5, -0.4, 38), (6.8, 4.4, 4.0)))), (-13, -9, 25), (13, 9, 46), "vest")
            part(melt(2.0, ball((3.2, -0.8, 40.5), (6.8, 4.6, 4.6)), ball((4.5, -1.2, 45.0), (7.4, 4.8, 3.8))), (-9, -9, 31), (17, 8, 53), "pale skin", 0.12)
            head((6.6, -2.2, 49.2), 3.9, 60, 12)
            for x, z, wide in ((-4.6, 45.4, 4.6), (9.4, 46.2, 5.0)):
                part(without(ball((x, -1, z), (wide, 5.4, 3.5)), 0.4, ball((x, -1, z - 3.6), (wide, 5.0, 3.6))), (x - 8, -9, z - 6), (x + 8, 8, z + 6), "vest", 0.10, 4, 0.36)
            limb([(11.6, -0.8, 45), (14.0, -0.6, 36.5), (11.8, -2.4, 28.5)], [3.4, 2.7, 2.0], "pale skin", False)
            hand((11.4, -2.8, 26.4), (-0.15, -0.1, -0.9), 1.8)
            limb([(-6.6, -0.5, 44), (-7.4, -0.5, 39.5)], [3.0, 2.2], "pale skin", False)
            run_down([(-7.4, -0.8, 38.5, 4, 1.2), (-6.2, -0.6, 38.5, 7, 0.9), (0.8, -4.2, 42, 5, 1.0), (1.8, -4.2, 41, 9, 0.7)])
            limb([(-5.2, 0, 33), (-9.6, -2.4, 27), (-11.8, -0.8, 17)], [5.0, 4.3, 3.2], "green cloth")
            boot((-12.0, -0.8, 12.5), (-15.0, -3.2, 9.2), (-11.8, -0.8, 17))
            limb([(3.0, 0, 33), (3.4, -2.6, 26), (3.4, -0.8, 17)], [5.0, 4.3, 3.3], "green cloth", seed=4)
            boot((3.4, -0.8, 12.8), (3.6, -3.4, 9.2), (3.4, -0.8, 17))
        else:
            part(folds(melt(2.0, ball((-1.0, 0, 37.5), (6.6, 4.4, 5.0)), ball((-1.2, -0.4, 42), (5.4, 4.2, 4.5)))), (-13, -9, 28), (12, 9, 52), "vest")
            chest = melt(2.2, ball((-2.6, -0.8, 47), (6.6, 4.6, 4.8)), rod((-11, -0.8, 47.5), (4.2, -0.8, 50.5), 3.4, 3.0), ball((-6.0, -0.6, 50.4), (4.6, 4.0, 3.6)))
            part(chest, (-19, -9, 37), (12, 8, 58), "pale skin", 0.15)
            for x, z, wide in ((-12.0, 48.0, 4.6), (5.6, 51.0, 4.4)):
                part(without(ball((x, -1, z), (wide, 5.2, 4.2)), 0.4, ball((x, -1, z - 4.2), (wide, 4.8, 3.8))), (x - 8, -9, z - 6), (x + 8, 8, z + 7), "vest", 0.10, 4, 0.36)
            limb([(-12.4, -0.8, 47), (-13.0, -1.2, 43.2)], [3.1, 2.4], "pale skin", False)
            raw((-12.8, -1.4, 42.2), 2.3, ((-0.6, 3), (0.9, 5)))
            raw((-3.6, -2.4, 52.0), 2.5)
            # the wound goes across the chest
            tear = path([(-10.0, -4.2, 43.5), (-6.0, -4.9, 45.5), (-1.5, -5.0, 47.2), (0.6, -4.4, 50.4)], [1.0, 1.9, 1.8, 1.0], 0.8)
            part(tear, (-14, -9, 39), (5, -1, 54), "flesh", 0.35, 6, 0.32)
            run_down([(-8.6, -4.0, 42.5, 6, 0.9), (-6.4, -4.4, 43, 9, 0.7), (1.4, -4.0, 36, 9, 1.3), (2.8, -3.6, 36, 13, 0.9)])
            limb([(-3.0, 0, 36.5), (-4.8, -2.2, 29), (-5.6, -0.8, 21)], [4.7, 4.0, 3.0], "green cloth")
            boot((-5.7, -0.8, 17), (-5.8, -3.0, 13.8), (-5.6, -0.8, 21.5))
            limb([(3.4, 0, 39.5), (10.6, -2.0, 34), (12.6, -0.8, 23)], [4.6, 4.3, 3.2], "green cloth", seed=4)
            boot((13.2, -0.8, 18), (15.2, -2.8, 14.6), (12.6, -0.8, 23))

    return build


def hung_by_neck():
    """The rest of a body: an open chest, and it ends at the hips."""
    chain(53, 68, -3.6)
    head((-0.4, -0.8, 49.4), 4.9, 14, -22)
    limb([(0.6, 0, 47), (0.4, 0, 42)], [2.4, 3.0], "pale skin", False)
    trunk = melt(2.0, ball((-0.6, 0, 38), (9.0, 4.8, 5.2)), ball((-0.4, 0, 31), (6.8, 4.6, 5.5)), ball((-0.2, 0, 23), (5.8, 4.6, 6.5)), ball((-0.8, 0, 14.5), (6.2, 4.6, 5.0)))
    part(folds(trunk, 0.18), (-13, -8, 6), (12, 8, 47), "camo")
    # the jacket is open over the chest
    part(ball((-2.6, -1.6, 36.4), (6.9, 4.5, 6.8)), (-11, -8, 28), (6, 5, 45), "pale skin", 0.12)
    ribs = [path([(-7.2, -4.6, z - 0.8), (-2.6, -6.5, z), (2.2, -4.8, z - 0.8)], [0.45, 0.6, 0.4], 0.4) for z in (33.2, 35.6, 38.0, 40.2)]
    part(ball((-2.6, -3.0, 36.6), (4.9, 3.5, 5.2)), (-9, -8, 30), (4, 2, 43), "flesh", 0.3, 5, 0.34)
    part(melt(0.3, *ribs), (-10, -9, 30), (5, -2, 43), "raw bone", 0.05, 5, 0.26)
    limb([(-9.0, 0, 41), (-11.6, -0.4, 32), (-11.6, -1.4, 23)], [3.5, 2.9, 2.6], "camo")
    limb([(6.0, 0, 40.5), (9.0, -0.4, 32), (12.0, -0.8, 24.5)], [3.4, 3.0, 3.2], "camo", seed=4)
    hand((-11.6, -1.6, 20.4), (0.1, -0.1, -0.9), 1.6)
    hand((12.0, -1.0, 21.8), (0.1, -0.1, -0.9), 1.6)
    torn = melt(1.5, ball((-2.4, -0.4, 11.5), (5.4, 4.2, 3.6)), rod((-5.2, -1.0, 12), (-4.8, -1.2, 7.0), 2.6, 1.6), rod((0.2, -0.6, 11), (0.4, -0.6, 4.0), 2.4, 1.2))
    part(torn, (-11, -8, 1), (6, 6, 18), "flesh", 0.45, 6, 0.36)
    run_down([(-3.0, -1.6, 8, 4, 0.9), (0.6, -0.8, 4, 4, 0.8), (-5.4, -1.2, 7, 2, 0.8)])


def upside_down(has_both_legs):
    """Hangs from the feet, or from one of them, and the arms point down."""

    def build():
        if has_both_legs:
            chain(66, 84)
            boot((0, 0, 63), (0, -3.6, 65.5), (0, 0, 58))
            legs = melt(1.2, path([(-1.0, 0, 60), (-3.4, -0.6, 49), (-3.8, 0, 36)], [3.0, 5.2, 5.9]), path([(1.6, 0.4, 60), (4.2, 0.2, 49), (4.4, 0, 36)], [2.8, 5.0, 5.9]))
            part(folds(legs), (-12, -9, 28), (13, 9, 65), "camo")
            # blood ran down from the feet
            soaked = lambda p: np.max([legs(p) - 0.3, 53 + 2.6 * np.sin(p[..., 0] * 1.1 + p[..., 1] * 0.7) + 1.4 * np.sin(p[..., 0] * 2.7) - p[..., 2]], 0)
            part(folds(soaked), (-12, -9, 46), (13, 9, 65), "soaked")
            belly = melt(1.8, ball((0, -1.2, 31), (7.2, 5.4, 5.6)), ball((0, -1.0, 24.5), (9.0, 5.2, 5.0)))
            part(belly, (-11, -8, 17), (11, 7, 37), "pale skin", 0.12)
            # the jacket fell down over the shoulders
            coat = without(melt(2.0, rod((-6.0, 0, 23), (-12.5, -1.0, 16), 4.4, 4.2), rod((6.0, 0, 23), (12.5, -0.8, 16), 4.4, 4.2), ball((0, 1.0, 20.5), (8.5, 4.0, 4.0))), 0.6, ball((0, -4.0, 15), (4.6, 5.0, 5.5)))
            part(folds(coat), (-19, -8, 9), (19, 8, 30), "camo", seed=2)
            limb([(-12.0, -1.0, 16.5), (-19.5, -1.6, 10.5)], [4.2, 3.2], "camo", seed=5)
            limb([(12.0, -0.8, 16.5), (17.0, -1.2, 11), (16.0, -1.6, 4.5)], [4.2, 3.8, 3.2], "camo", seed=6)
            hand((-21.4, -2.0, 8.2), (-0.5, -0.1, -0.6), 1.7)
            hand((15.8, -1.8, 2.2), (-0.05, -0.1, -0.7), 1.7)
            raw((0, -4.0, 20.6), 1.6, ((-2.4, 1), (2.4, 1)))
            head((0.2, -2.2, 14.2), 4.2, 164, 0)
            run_down([(-4.4, -3.2, 21, 5, 1.0), (-2.6, -4.2, 21, 4, 0.8), (3.0, -4.2, 21, 5, 0.9), (4.8, -3.0, 21, 3, 1.0)])
        else:
            chain(68, 79, -3.0)
            boot((-2.6, 0, 66), (-2.6, -3.4, 68), (-2.2, 0, 60), "strap")
            limb([(-2.0, 0, 60), (-1.6, 0, 54.5)], [2.6, 3.4], "pale skin", False)
            part(ball((-1.8, -1.0, 54), (3.6, 3.4, 3.8)), (-7, -6, 48), (4, 5, 60), "flesh", 0.3)
            limb([(-1.8, 0, 53), (-1.0, -0.8, 43), (0.4, 0, 33)], [4.8, 6.0, 6.8], "camo")
            limb([(-3.4, 0, 31), (-9.0, -1.8, 30)], [5.2, 4.6], "camo", seed=3)
            cut((-12.0, -2.8, 29.8), 4.6, (-0.75, -0.65, -0.1))
            trunk = melt(2.0, ball((2.0, 0, 32), (8.6, 4.8, 5.6)), ball((1.6, 0, 24), (8.6, 4.8, 5.8)), ball((9.4, 0.4, 28), (3.8, 4.0, 9.0)))
            part(folds(trunk), (-10, -8, 13), (17, 8, 41), "camo", seed=2)
            part(ball((0.4, -2.0, 23), (5.4, 3.8, 3.4)), (-7, -8, 17), (8, 3, 29), "pale skin", 0.12)
            part(ball((0.4, -3.6, 22.4), (4.0, 3.0, 2.1)), (-6, -8, 18), (7, 1, 27), "flesh", 0.3, 5, 0.32)
            limb([(-6.0, 0, 20), (-9.4, -1.0, 13), (-9.4, -1.6, 4.8)], [4.6, 4.2, 3.4], "camo", seed=5)
            limb([(9.0, 0, 22), (14.6, -0.8, 14), (17.6, -1.4, 4.8)], [4.8, 4.2, 3.4], "camo", seed=6)
            hand((-9.0, -1.8, 2.6), (0.05, -0.1, -0.6), 1.6)
            hand((17.8, -1.6, 2.6), (0.05, -0.1, -0.6), 1.6)
            head((4.2, -2.4, 11.0), 4.2, 164, 10)

    return build


def two_legs():
    """What is left are the legs."""
    chain(48, 67)
    for side in (-1, 1):
        boot((side * 0.9, 0, 46.5), (side * 1.0, -3.2, 48.0), (side * 1.4, 0, 41), "strap")
    legs = melt(0.7, *[path([(side * 1.6, 0, 43), (side * 3.9, -0.8, 28), (side * 4.0, 0, 17)], [2.3, 4.4, 4.7]) for side in (-1, 1)])
    part(melt(0.6, *[ball((side * 1.7, -0.3, 39.5), (3.3, 3.2, 3.6)) for side in (-1, 1)]), (-7, -6, 34), (7, 5, 46), "flesh", 0.3)
    part(folds(legs, 0.3), (-11, -7, 6), (11, 7, 47), "camo")
    for side in (-1, 1):
        cut((side * 3.8, -0.4, 10.0), 4.9, (side * 0.1, -0.62, -0.78))
    run_down([(-2.0, -3.4, 4, 2, 0.6), (1.2, -3.0, 3.6, 2.6, 0.7)])


def one_leg():
    chain(44, 53, -1.6)
    boot((-1.0, 0, 41), (-1.0, -3.0, 43), (-0.8, 0, 36), "strap")
    limb([(-0.6, 0, 37), (-0.4, 0, 30)], [2.5, 3.2], "pale skin", False)
    part(ball((-0.6, -0.6, 29.5), (4.2, 3.8, 4.4)), (-7, -6, 23), (6, 5, 36), "flesh", 0.3)
    limb([(-0.4, 0, 27), (0.2, -0.6, 19), (0, 0, 11)], [4.6, 5.6, 5.8], "camo")
    cut((0, -0.4, 8.0), 6.2, (0, -0.62, -0.78))
    run_down([(-1.5, -4.0, 2.4, 1.6, 0.6)])


def hung_by_hands(high, hands, shoulder, has_head, legs, spine=False):
    """Doom II: hung by the hands, and open from the neck to the hips. `hands` and `shoulder` are heights."""

    def build():
        twine = lambda turn: [(0.42 * math.cos(z * 1.3 + turn), 0.42 * math.sin(z * 1.3 + turn), z) for z in np.arange(hands, high + 0.01, 0.6)]
        for turn in (0, 2.1, 4.2):
            tube(twine(turn), 0.46, "blood" if not has_head else "rope", 6)
        hand((-0.9, -0.3, hands), (0.1, 0, 0.6), 1.4)
        hand((0.9, 0.3, hands), (-0.1, 0, 0.6), 1.4)
        for side in (-1, 1):
            elbow = (side * 8.6, 0, hands - 0.52 * (hands - shoulder) - 1)
            limb([(side * 1.4, 0, hands - 1.5), elbow, (side * 8.4, 0, shoulder)], [1.5, 2.3, 2.7], "pale skin", False)
            # half of the chest hangs from each arm
            flank = path([(side * 7.9, 0, shoulder + 1), (side * 7.8, 0.4, shoulder - 6), (side * 7.6, 0.2, shoulder - 12)], [2.8, 2.9, 2.0])
            part(flank, *around([(side * 8, 0, shoulder), (side * 8, 0, shoulder - 12)], 5), "pale skin", 0.25, 3)
            run_down([(side * 7.8, -0.4, shoulder - 13, 2.5, 1.7), (side * 5.8, -0.6, shoulder - 11, 5, 1.0), (side * 9.0, 0, shoulder - 13, 4.5, 0.7)])
        inner = melt(1.0, ball((0, 1.2, shoulder - 3.5), (6.8, 3.0, 6.5)), rod((0, 1.4, shoulder + 1), (0, 1.0, shoulder - 12), 2.4, 1.5))
        part(inner, (-9, -5, shoulder - 16), (9, 7, shoulder + 6), "blood", 0.35, 6)
        for i in range(5):
            z = shoulder + 0.6 - 2.3 * i
            for side in (-1, 1):
                rib = path([(side * 1.0, 0.4, z), (side * 4.2, -2.2, z - 0.6), (side * 6.4, -2.6, z - 1.6)], [0.6, 0.6, 0.45], 0.3)
                part(rib, *around([(side, 0, z), (side * 6.4, -2.6, z - 1.6)], 2), "flesh", 0.06, 2, 0.26)
        if has_head == "open":  # without skin, and thrown back
            head((0, -0.6, shoulder + 3.6), 4.2, -48 if high > 60 else 10, 0, "flesh")
        elif has_head:
            head((0, -2.0, shoulder + 4.2), 4.3, 38, 0)
        else:
            raw((0, 0, shoulder + 3.0), 2.4)
        if spine:
            bones = [ball((0.25 * (-1) ** i, 0.6, z), (1.8 + (0.8 if z < 5 else 0), 1.5, 0.95)) for i, z in enumerate(np.arange(1.0, shoulder - 9, 1.8))]
            part(melt(0.3, *bones), (-5, -3, -1), (5, 5, shoulder - 5), "flesh", 0.1, 2, 0.3)
            run_down([(-3.6, 0, shoulder - 11, 4, 1.0), (3.4, 0, shoulder - 11, 3, 0.9)], "blood")
            return
        if not legs:
            run_down([(-3.4, 0, shoulder - 10, 13 if not has_head else 9, 1.3), (0.4, 0, shoulder - 11, 10, 1.1), (2.6, 0, shoulder - 10, 7, 0.9)], "blood")
            return
        # only the spine is left between the halves
        joints = [ball((0.25 * (-1) ** i, 0.8, z), (1.7, 1.6, 0.95)) for i, z in enumerate(np.arange(33.5, shoulder - 9, 1.8))]
        part(melt(0.25, *joints), (-4, -3, 30), (4, 5, shoulder - 5), "raw bone", 0.08, 2, 0.28)
        part(melt(1.5, ball((0, 0, 33.5), (6.4, 3.8, 3.4)), both(ball((4.4, 0, 31), (3.4, 3.6, 4.0)))), (-10, -7, 24), (10, 7, 40), "flesh", 0.35, 4)
        for side in (-1, 1):
            low = 20 if legs == "one" and side < 0 else 8.5
            limb([(side * 3.8, 0, 32), (side * 4.0, -0.8, max(low, 21)), (side * 3.4 if low < 10 else side * 4.4, 0, low)], [3.5, 2.8 if legs == "one" else 3.1, 2.0 if low < 10 else 1.2], "flesh", True, 5)
            if low < 10:
                # what is left of the skin, in strips
                for dx, y, r in ((-1.7, -2.4, 0.75), (1.9, -2.0, 0.65), (0.2, 2.4, 1.0)):
                    strip = [(side * 3.8 + dx * 1.2, y * 1.25, 31), (side * 4.0 + dx, y - 0.8, 21), (side * 3.4 + dx * 0.8, y * 0.75, 10)]
                    part(path(strip, [r, r * 1.1, r]), *around(strip, 2), "pale skin", 0.12, 3, 0.3)
                foot = melt(0.6, rod((side * 3.3, 0, 8.5), (side * 3.0, -0.2, 4.5), 2.0, 1.8), rod((side * 3.0, -0.4, 4.5), (side * 2.6, -2.8, 1.6), 1.8, 1.3))
                part(foot, *around([(side * 3, -1, 4)], 7), "flesh" if legs == "one" else "raw bone", 0.08, 2, 0.32)
            else:
                run_down([(side * 4.4, 0, 20, 4, 0.8), (side * 3.6, 0, 21, 3, 0.8)])
        if legs == "both":
            # a rope around both, tight
            both_legs = melt(2.2, *[rod((side * 3.4, 0, 6), (side * 3.5, 0, 14), 2.9) for side in (-1, 1)])
            for z in (9.2, 10.4):
                turn = lambda p, z=z: np.hypot(np.maximum(np.abs(both_legs(p)) - 0.1, 0), p[..., 2] - z - 0.10 * p[..., 0]) - 0.62
                part(turn, (-8, -5, 6), (8, 5, 14), "rope", 0.08, 2, 0.26)

    return build


# sprite: what builds it, how wide or (negative) high it is in map units, and how far above the ground
BODIES = {
    "POL1": (impaled(False), -66, 0), "POL6": (impaled(True), -66, 0),
    "GOR1": (hung_by_neck, -68, 0), "GOR2": (upside_down(True), -84, 0), "GOR3": (upside_down(False), -79, 4),
    "GOR4": (two_legs, -67, 0), "GOR5": (one_leg, -53, 0),
    "HDB1": (hung_by_hands(88, 70, 53, True, "both"), -88, 0), "HDB2": (hung_by_hands(85, 67, 50, False, "one"), -85, 0),
    "HDB3": (hung_by_hands(64, 37, 23, True, None), -64, 0), "HDB4": (hung_by_hands(64, 41, 25, "open", None, True), -64, 0), "HDB5": (hung_by_hands(57, 41, 24, "open", None, True), -57, 0),
    "HDB6": (hung_by_hands(61, 40, 24, False, None), -61, 0),
}
