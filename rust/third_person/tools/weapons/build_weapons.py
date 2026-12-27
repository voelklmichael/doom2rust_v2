"""Render the weapons in the hands, for every moment of their movements.

Usage: blender -b --factory-startup -P build_weapons.py -- HANDS OUTDIR PERCENT SAMPLES WEAPON[:PICTURE,PICTURE...]...

HANDS is human_base_meshes_bundle.blend, see the README. PERCENT is the size of the pictures, 100 for a view of 1920 by
1080, and SAMPLES how often light is traced for a pixel: 100 and 32 are good, 40 and 10 are enough to try something out.
WEAPONs are the names in WEAPONS below, PICTUREs for example ready_000 or attack_017.

Each picture is stored as .png to look at, and as .rgba for the game: the width and height of the picture, how far it is
from the left and the top of the whole view, and the width and height of that view, all as u32, and then the pixels. It may
reach below the view.
"""

import sys, os, math, bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import hands
import shapes
from shapes import *


def all_fingers(a, b, c):
    """All four fingers bent the same, by these angles at their three joints."""
    return {n: (a, b, c) for n in ("index", "middle", "ring", "pinky")}


def curl(i, m, r, p):
    return dict(index=i, middle=m, ring=r, pinky=p)


def section(y, w, top, bot, p=4, x=0):
    """A rounded cross section of something long, with its top and bottom edge."""
    return ring((x, (top + bot) / 2), w, (top - bot) / 2, y, 64, p)


# ---------------------------------------------------------------- weapons
def trigger(y, z, guard=True):
    """A trigger that hangs down from there, with the bow that guards it."""
    tube([(0, y, z + 0.02), (0, y + 0.035, z - 0.05), (0, y - 0.005, z - 0.11)], 0.011, "steel")
    if guard:
        tube(
            [(0, y - 0.10, z + 0.01), (0, y - 0.09, z - 0.15), (0, y + 0.18, z - 0.15), (0, y + 0.21, z + 0.01)],
            0.012,
            "gunmetal",
        )


def pistol():
    z = -0.33
    y0 = 2.0
    with group("gun"):
        with group("slide", "gun"):
            loft(
                [
                    section(y0, 0.066, z + 0.075, z - 0.085, 5),
                    section(y0 + 0.02, 0.072, z + 0.083, z - 0.085, 5),
                    section(y0 + 1.05, 0.070, z + 0.083, z - 0.085, 5),
                    section(y0 + 1.12, 0.055, z + 0.065, z - 0.075, 5),
                ],
                "gunmetal",
                0.006,
            )
            for i in range(7):
                for s in (-1, 1):
                    box((s * 0.073, y0 + 0.07 + i * 0.035, z + 0.01), (0.006, 0.014, 0.13), "black", 0.002)
            for s in (-1, 1):
                box((s * 0.034, y0 + 0.07, z + 0.105), (0.030, 0.05, 0.040), "blued", 0.005)
                bpy.ops.mesh.primitive_uv_sphere_add(radius=0.0075, location=(s * 0.034, y0 + 0.043, z + 0.108))
                finish(bpy.context.object, "chrome")
            box((0, y0 + 1.02, z + 0.10), (0.016, 0.05, 0.034), "blued", 0.004)
        box((0, y0 - 0.03, z + 0.02), (0.036, 0.07, 0.075), "steel", 0.010, (-18, 0, 0))
        box((0, y0 - 0.065, z + 0.055), (0.044, 0.028, 0.03), "steel", 0.008, (-18, 0, 0))
        lathe((0, z), [(y0 + 0.3, 0.04), (y0 + 1.17, 0.04), (y0 + 1.17, 0.026), (y0 + 1.0, 0.026)], "blued", 40, 0.002)
        loft(
            [
                section(y0 - 0.05, 0.058, z - 0.07, z - 0.13, 5),
                section(y0 + 0.06, 0.066, z - 0.07, z - 0.17, 5),
                section(y0 + 0.62, 0.062, z - 0.07, z - 0.15, 5),
                section(y0 + 0.95, 0.055, z - 0.075, z - 0.13, 5),
            ],
            "blued",
            0.006,
        )
        tube(
            [(0, y0 + 0.25, z - 0.14), (0, y0 + 0.24, z - 0.27), (0, y0 + 0.42, z - 0.29), (0, y0 + 0.50, z - 0.14)],
            0.014,
            "blued",
        )
        # the grip leans back, and is slim at the top, where the hand holds it
        rings = []
        for down, half, back, front in (
            (0.10, 0.030, 0.035, 0.150),
            (0.20, 0.032, 0.020, 0.135),
            (0.28, 0.048, -0.035, 0.115),
            (0.42, 0.052, -0.075, 0.080),
            (0.55, 0.052, -0.105, 0.050),
        ):
            flat = ring((0, 0), half, (front - back) / 2, 0, 48, 3)
            rings.append([(x, y0 + (front + back) / 2 + across, z - down) for x, _, across in flat])
        loft(rings, "black", 0.012)
        # one bare hand, as in the original: its web is below the slide, the thumb lies along the left side
        hands.hand(
            (0.055, y0 - 0.10, z - 0.37),
            (0.45, 0.85, -0.1),
            (-0.8, 0.6, 0),
            curl((16, 30, 18), (48, 70, 42), (51, 67, 38), (56, 72, 41)),
            (16, 28, 15, 15, -20),
            elbow=(-0.45, -1, -0.55),
            mat="skin",
            scale=0.0047,
        )


def shotgun():
    z = -0.335
    with group("gun"):
        lathe(
            (0, z),
            [(2.35, 0.062), (5.6, 0.058), (5.6, 0.066), (5.75, 0.066), (5.75, 0.043), (5.4, 0.043)],
            "barrel",
            64,
            0.004,
        )
        lathe(
            (0, z - 0.125),
            [(2.35, 0.055), (4.9, 0.055), (4.92, 0.062), (5.05, 0.062), (5.08, 0.04)],
            "barrel",
            64,
            0.004,
        )
        box((0, 3.9, z + 0.062), (0.030, 3.3, 0.016), "blued", 0.004)
        bpy.ops.mesh.primitive_uv_sphere_add(radius=0.020, location=(0, 5.6, z + 0.085))
        finish(bpy.context.object, "brass")
        loft(
            [
                section(1.55, 0.105, z + 0.075, z - 0.30),
                section(1.62, 0.118, z + 0.095, z - 0.30),
                section(2.25, 0.118, z + 0.095, z - 0.28),
                section(2.38, 0.095, z + 0.075, z - 0.24),
            ],
            "gunmetal",
            0.008,
        )
        box((0, 1.72, z + 0.105), (0.105, 0.05, 0.045), "blued", 0.008)
        for s in (-1, 1):
            box((s * 0.040, 1.71, z + 0.135), (0.028, 0.045, 0.045), "steel", 0.008)
        box((0.121, 2.0, z - 0.02), (0.008, 0.42, 0.10), "chrome", 0.006)
        bolt((-0.12, 1.75, z - 0.03), 0.022, "steel", (-1, 0, 0))
        bolt((-0.12, 2.1, z - 0.12), 0.022, "steel", (-1, 0, 0))
        loft(
            [
                section(0.35, 0.110, z - 0.20, z - 0.85, 3),
                section(0.75, 0.105, z - 0.13, z - 0.62, 3),
                section(0.98, 0.080, z - 0.05, z - 0.36, 3),
                section(1.10, 0.070, z - 0.01, z - 0.26, 3),
                section(1.46, 0.070, z + 0.02, z - 0.21, 3),
                section(1.60, 0.092, z + 0.05, z - 0.28, 3),
            ],
            "black",
            0.004,
        )
        trigger(1.66, z - 0.29)
        # the hand at the trigger is below the picture, as in the original
        with group("pump", "gun"):
            pr = []
            for i in range(12):
                y = 2.95 + i * 0.07
                pr += [(y, 0.092), (y + 0.014, 0.104), (y + 0.056, 0.104), (y + 0.070, 0.092)]
            lathe((0, z - 0.115), [(2.85, 0.075), (2.90, 0.098)] + pr + [(3.84, 0.10), (3.88, 0.075)], "wood", 64)
            hands.hand(
                (-0.029, 3.220, z - 0.277),
                (1, 0.42, 0.05),
                (-0.12, 0, 1),
                curl((32, 50, 30), (40, 60, 36), (40, 60, 36), (44, 65, 39)),
                (16, 36, 14, 14),
                left=True,
                elbow=(-0.75, -1, -0.45),
                scale=0.0047, mat="skin")


# how the super shotgun is turned while it is loaded, how far its barrels are open, and how its barrels lie then
OPEN_TURN, OPEN_ANGLE = (-14, 34, 40), -42
OPEN = Euler([math.radians(a) for a in OPEN_TURN]).to_matrix() @ Euler((math.radians(OPEN_ANGLE), 0, 0)).to_matrix()


def supershotgun():
    z = -0.36
    d = 0.075
    with group("gun"):
        loft(
            [
                section(1.50, 0.10, z + 0.03, z - 0.30, 3),
                section(1.62, 0.150, z + 0.085, z - 0.27, 3),
                section(2.02, 0.155, z + 0.090, z - 0.25, 3.4),
                section(2.10, 0.150, z + 0.085, z - 0.24, 3.4),
            ],
            "gunmetal",
            0.010,
        )
        for s in (-1, 1):  # the round fences behind the barrels, with their hammers
            bpy.ops.mesh.primitive_uv_sphere_add(
                segments=48, ring_count=24, radius=0.092, location=(s * d, 2.02, z + 0.015)
            )
            finish(bpy.context.object, "gunmetal")
            lathe((s * d, z + 0.015), [(2.085, 0.05), (2.11, 0.05)], "steel", 32, 0.004)
            box((s * 0.17, 1.86, z - 0.05), (0.012, 0.26, 0.13), "steel", 0.010)
        box((0, 1.83, z + 0.095), (0.045, 0.16, 0.022), "steel", 0.008)
        box((0, 1.80, z + 0.108), (0.03, 0.07, 0.012), "blued", 0.004)
        loft(
            [
                section(0.35, 0.110, z - 0.26, z - 0.90, 3),
                section(0.75, 0.105, z - 0.19, z - 0.68, 3),
                section(0.98, 0.080, z - 0.10, z - 0.40, 3),
                section(1.08, 0.070, z - 0.05, z - 0.29, 3),
                section(1.42, 0.070, z - 0.02, z - 0.23, 3),
                section(1.56, 0.095, z + 0.02, z - 0.28, 3),
            ],
            "wood",
            0.004,
        )
        trigger(1.64, z - 0.27)
        trigger(1.72, z - 0.27, guard=False)
        with group("holder", "gun"):
            hands.hand(
                (0.138, 1.150, z - 0.096),
                (0.18, 0.70, -0.72),
                (-1, 0.30, -0.35),
                curl((4, 15, 9), (12, 25, 15), (40, 60, 36), (51, 65, 38)),
                (32, 24, 0, 34),
                elbow=(0.35, -1, -0.45),
                scale=0.0047, mat="skin")
        with group("barrels", "gun"):
            for s in (-1, 1):
                lathe(
                    (s * d, z + 0.015),
                    [
                        (2.13, 0.086),
                        (2.6, 0.080),
                        (5.0, 0.066),
                        (5.05, 0.070),
                        (5.10, 0.070),
                        (5.10, 0.052),
                        (4.6, 0.052),
                        (2.12, 0.058),
                        (2.12, 0.084),
                    ],
                    "barrel",
                    64,
                    0.003,
                )
            box((0, 3.6, z + 0.055), (0.036, 2.95, 0.030), "blued", 0.006)
            bpy.ops.mesh.primitive_uv_sphere_add(radius=0.018, location=(0, 5.02, z + 0.085))
            finish(bpy.context.object, "brass")
            loft(
                [
                    section(2.30, 0.10, z - 0.03, z - 0.17, 3),
                    section(2.45, 0.125, z - 0.03, z - 0.20, 3),
                    section(3.7, 0.115, z - 0.03, z - 0.18, 3),
                    section(3.85, 0.09, z - 0.03, z - 0.13, 3),
                ],
                "wood",
                0.01,
            )
            for i in range(9):
                box((0, 2.62 + i * 0.11, z - 0.203), (0.17, 0.012, 0.012), "dark", 0.002)
            # the left arm comes from the side, and from below while the gun is open
            turned = OPEN.inverted()
            for name, elbow in (("support", (-0.75, -1, -0.45)), ("support open", turned @ V((-0.55, -0.55, -1.0)))):
                with group(name, "barrels"):
                    hands.hand(
                        (-0.031, 3.050, z - 0.252),
                        (1, 0.42, 0.05),
                        (-0.12, 0, 1),
                        curl((24, 40, 24), (28, 45, 27), (32, 50, 30), (36, 55, 33)),
                        (16, -24, 0, 0),
                        left=True,
                        elbow=elbow,
                        arm=600,
                        scale=0.0047, mat="skin")
            with group("shells", "barrels"):
                for s in (-1, 1):
                    lathe(
                        (s * d, z + 0.015),
                        [(1.98, 0.062), (2.0, 0.064), (2.055, 0.064), (2.06, 0.055), (2.5, 0.054), (2.52, 0.03)],
                        "shell",
                        40,
                        0.002,
                    )
                    lathe(
                        (s * d, z + 0.015),
                        [(1.972, 0.03), (1.975, 0.064), (2.06, 0.064), (2.065, 0.05)],
                        "brass",
                        40,
                        0.002,
                    )
                    lathe((s * d, z + 0.015), [(1.968, 0.014), (1.99, 0.014)], "steel", 24)
    with group("loader"):  # the hand that brings new shells holds them from above, with the thumb behind them
        hands.hand(
            OPEN @ V((0.10, 0.10, 0.105)),
            OPEN @ V((-1, 0.15, 0)),
            OPEN @ V((0, 0, -1)),
            curl((58, 66, 42), (44, 70, 42), (40, 70, 42), (12, 55, 33)),
            (16, 12, 35, 40),
            elbow=(0.85, -0.70, -0.10),
            scale=0.0047,
            mat="skin",
        )


def chaingun():
    c = (0, -0.70)
    R = 0.285
    with group("gun"):
        with group("barrels", "gun"):
            for k in range(6):
                t = 2 * pi * k / 6 + pi / 2
                cc = (c[0] + R * math.cos(t), c[1] + R * math.sin(t))
                lathe(
                    cc,
                    [(0.5, 0.142), (3.55, 0.142), (3.55, 0.156), (3.80, 0.156), (3.80, 0.095), (3.3, 0.095)],
                    "chrome",
                    64,
                    0.006,
                )
                for y in (1.02, 2.05):
                    lathe(cc, [(y, 0.142), (y + 0.03, 0.158), (y + 0.30, 0.158), (y + 0.33, 0.142)], "steel", 64)
            lathe(c, [(0.5, 0.16), (3.9, 0.16), (4.0, 0.13), (4.0, 0.07)], "steel", 64, 0.006)
            for y, r in ((0.74, 0.470), (1.50, 0.468), (2.70, 0.462), (3.42, 0.455)):
                for k in range(18):
                    t = 2 * pi * (k + 0.5) / 18
                    bolt(
                        (c[0] + (r - 0.050) * math.cos(t), y - 0.002, c[1] + (r - 0.050) * math.sin(t)), 0.014, "steel"
                    )
        for y, r, w in ((0.74, 0.470, 0.10), (1.50, 0.468, 0.13), (2.70, 0.462, 0.16), (3.42, 0.455, 0.10)):
            lathe(
                c,
                [
                    (y, r - 0.05),
                    (y + 0.012, r - 0.012),
                    (y + 0.03, r),
                    (y + w - 0.03, r),
                    (y + w - 0.012, r - 0.012),
                    (y + w, r - 0.05),
                ],
                "chrome",
                160,
            )
            for d in (0.32, 0.68):
                torus((c[0], y + w * d, c[1]), r, 0.008, "gunmetal")
        box((0, 2.78, c[1] + 0.475), (0.075, 0.13, 0.035), "gunmetal", 0.01)


def whole(f):
    def g():
        with group("gun"):
            f()

    return g


def rocket():
    c = (0, -0.74)
    prof = [(0.45, 0.475), (1.58, 0.462), (1.60, 0.44)]
    y = 1.60
    for i in range(4):
        prof += [(y + 0.02, 0.440), (y + 0.035, 0.466), (y + 0.105, 0.466), (y + 0.12, 0.440)]
        y += 0.13
    prof += [
        (y + 0.02, 0.44),
        (y + 0.05, 0.47),
        (2.35, 0.485),
        (2.40, 0.505),
        (2.86, 0.535),
        (2.90, 0.525),
        (2.91, 0.43),
        (2.6, 0.40),
    ]
    body = lathe(c, prof, "tubesteel", 160, 0.005)
    for y, w, d in ((0.90, 0.150, 0.085), (1.28, 0.130, 0.095)):  # vents
        bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=1, location=(0, y, c[1] + 0.475))
        cu = bpy.context.object
        cu.scale = (w, d, 0.05)
        cu.data.materials.append(MAT["dark"])
        cut(body, cu)
    for s in (-1, 1):
        for a, yy, l in ((52, 1.02, 0.26), (62, 2.15, 0.24)):
            q = math.radians(a) * s
            x, z = math.sin(q) * 0.485, c[1] + math.cos(q) * 0.485
            box((x, yy, z), (0.17, l, 0.085), "gunmetal", 0.02, (0, a * s, 0))
            box((x * 1.07, yy, z + 0.02), (0.10, l * 0.6, 0.05), "tubesteel", 0.012, (0, a * s, 0))
        for y in (0.72, 1.10, 1.48):
            q = 0.46 * s
            bolt((math.sin(q) * 0.470, y, c[1] + math.cos(q) * 0.470), 0.013, "steel", (math.sin(q), 0, math.cos(q)))
    torus((0, 2.88, c[1]), 0.522, 0.020, "steel")
    for x in (-0.040, 0.040):
        box((x, 2.62, c[1] + 0.555), (0.026, 0.20, 0.075), "steel", 0.008)
    box((0, 2.62, c[1] + 0.525), (0.13, 0.30, 0.03), "gunmetal", 0.01)
    lathe((0, c[1] + 0.60), [(2.60, 0.020), (2.64, 0.020)], "brass", 32, 0.003)


def plasma():
    c = (0, -0.70)
    prof = []
    n = 12
    y0, y1 = 1.02, 1.98
    st = (y1 - y0) / n
    for i in range(n):  # ribs that get narrower
        y = y0 + i * st
        r = 0.385 - 0.045 * i / n
        prof += [(y, r - 0.024), (y + st * 0.15, r), (y + st * 0.72, r), (y + st * 0.88, r - 0.024)]
    loft([ring(c, r * 1.10, r, yy, 128, 2.8) for yy, r in prof], "bronze", 0)
    loft([ring(c, 0.33, 0.30, yy, 96, 2.8) for yy in (0.5, 2.7)], "dark")
    for i in range(8):  # the grille in front
        y = 2.02 + i * 0.085
        r = 0.375 + 0.055 * math.sin(pi * min(1, i / 4) / 2)
        loft(
            [
                ring(c, (r - e) * 1.12, (r - e) * 1.04, yy, 128, 2.9)
                for yy, e in ((y, 0.012), (y + 0.010, 0), (y + 0.044, 0), (y + 0.054, 0.012))
            ],
            "black",
            0,
        )
    box((0, 2.36, c[1] + 0.440), (0.10, 0.66, 0.07), "gunmetal", 0.015)
    # the works near the eye
    loft(
        [
            ring(c, 0.43 + a, 0.375 + a * 0.6, yy, 128, 3.2)
            for yy, a in ((0.4, 0.05), (0.80, 0.035), (0.98, 0.005), (1.0, -0.03))
        ],
        "olive",
        0.008,
    )
    top = c[1] + 0.385
    for s in (-1, 1):
        box((s * 0.250, 0.84, top + 0.010), (0.150, 0.20, 0.05), "gunmetal", 0.010, (0, s * 9, 0))
        box((s * 0.250, 0.875, top + 0.040), (0.085, 0.060, 0.02), "chrome", 0.006, (0, s * 9, 0))
        box((s * 0.250, 0.795, top + 0.038), (0.10, 0.022, 0.012), "cyan", 0.003, (0, s * 9, 0))
        lathe(
            (s * 0.445, c[1] + 0.23), [(0.45, 0.052), (0.93, 0.052), (0.96, 0.035), (1.18, 0.035)], "chrome", 48, 0.004
        )
        lathe((s * 0.445, c[1] + 0.23), [(0.80, 0.062), (0.86, 0.062)], "gunmetal", 48, 0.006)
        tube(
            [
                (s * 0.125, 0.92, top + 0.01),
                (s * 0.13, 1.02, top + 0.055),
                (s * 0.125, 1.13, top + 0.03),
                (s * 0.12, 1.20, top - 0.01),
            ],
            0.012,
            "rubber",
        )
        for y in (0.76, 0.93):
            bolt((s * 0.155, y, top + 0.018), 0.010, "chrome", (s * 0.1, 0, 1))
    for x in (-0.075, -0.025, 0.025, 0.075):
        lathe((x, top + 0.004), [(0.5, 0.017), (0.985, 0.017)], "chrome" if abs(x) < 0.05 else "brass", 24)
    box((0, 0.955, top + 0.015), (0.22, 0.045, 0.055), "steel", 0.008)


def bfg():
    c = (0, -0.80)
    top = c[1] + 0.44
    with group("gun"):
        # the frame: a wide body that gets narrower towards the front
        loft(
            [
                section(0.45, 0.74, top - 0.06, -1.5, 4),
                section(1.05, 0.66, top - 0.03, -1.4, 4),
                section(1.12, 0.60, top - 0.05, -1.4, 4),
                section(2.2, 0.42, top - 0.02, -1.2, 4),
                section(2.3, 0.40, top - 0.04, -1.2, 4),
            ],
            "gunmetal",
            0.01,
        )
        for i in range(7):  # the dark grille in front
            y = 2.30 + i * 0.085
            r = 0.36 + 0.05 * math.sin(pi * min(1, i / 4) / 2)
            loft(
                [
                    ring((0, c[1] + 0.12), (r - e) * 1.05, (r - e) * 0.95, yy, 128, 2.7)
                    for yy, e in ((y, 0.012), (y + 0.010, 0), (y + 0.044, 0), (y + 0.054, 0.012))
                ],
                "black",
                0,
            )
        box((0, 2.55, c[1] + 0.50), (0.11, 0.60, 0.07), "gunmetal", 0.015)
        for s in (-1, 1):
            # the shoulders near the eye
            loft(
                [
                    section(0.5, 0.20, top + 0.005, -1.3, 3, s * 0.62),
                    section(0.98, 0.185, top + 0.020, -1.3, 3, s * 0.60),
                    section(1.10, 0.15, top - 0.02, -1.3, 3, s * 0.58),
                ],
                "white",
                0.02,
            )
            # the long cylinders
            x = s * 0.325
            lathe(
                (x * 1.02, top + 0.015),
                [
                    (1.15, 0.060),
                    (1.17, 0.092),
                    (1.36, 0.095),
                    (1.38, 0.080),
                    (1.42, 0.080),
                    (1.44, 0.090),
                    (1.78, 0.088),
                    (1.80, 0.075),
                    (1.84, 0.075),
                    (1.86, 0.084),
                    (2.12, 0.082),
                    (2.16, 0.05),
                ],
                "white",
                64,
                0.004,
            )
            for y in (1.24, 1.52, 1.66, 1.98):
                torus((x * 1.02, y, top + 0.015), 0.0915 if y < 1.7 else 0.083, 0.006, "dark")
            # pods at the sides
            for i, (y, w) in enumerate(((1.25, 0.15), (1.50, 0.13), (1.74, 0.11))):
                box((s * (0.60 - 0.035 * i), y, top - 0.05 - 0.01 * i), (w, 0.19, 0.11), "white", 0.018, (0, s * 14, 0))
                box(
                    (s * (0.60 - 0.035 * i), y - 0.02, top + 0.008 - 0.01 * i),
                    (w * 0.6, 0.09, 0.02),
                    "gunmetal",
                    0.006,
                    (0, s * 14, 0),
                )
                box((s * (0.52 - 0.035 * i), y + 0.03, top - 0.03), (0.05, 0.06, 0.10), "dark", 0.01)
            # rails and lamps in the middle
            box((s * 0.180, 1.72, top + 0.020), (0.030, 0.62, 0.045), "white", 0.007)
            box((s * 0.140, 1.72, top + 0.010), (0.016, 0.62, 0.035), "black", 0.004)
            box((s * 0.215, 1.72, top + 0.008), (0.014, 0.62, 0.035), "chrome", 0.004)
            box((s * 0.185, 2.02, top + 0.050), (0.075, 0.045, 0.018), "red", 0.004)
            box((s * 0.185, 2.10, top + 0.045), (0.075, 0.045, 0.018), "dark", 0.004)
            box((s * 0.075, 2.17, top + 0.035), (0.05, 0.03, 0.014), "red", 0.004)
            loft(
                [
                    ring((s * 0.150, top + 0.010), r * 1.05, r, y, 48, 2.4)
                    for y, r in ((1.18, 0.03), (1.20, 0.068), (1.34, 0.070), (1.36, 0.05))
                ],
                "white",
                0.004,
            )
            lathe(
                (s * 0.405, top - 0.005),
                [(0.96, 0.030), (0.98, 0.060), (1.10, 0.060), (1.12, 0.03)],
                "gunmetal",
                48,
                0.004,
            )
            box((s * 0.405, 1.00, top + 0.050), (0.075, 0.045, 0.02), "red", 0.008)
            tube(
                [
                    (s * 0.24, 1.10, top - 0.01),
                    (s * 0.26, 1.02, top + 0.045),
                    (s * 0.31, 0.96, top + 0.03),
                    (s * 0.35, 0.88, top - 0.03),
                ],
                0.014,
                "rubber",
            )
            tube(
                [
                    (s * 0.20, 1.10, top - 0.01),
                    (s * 0.21, 1.00, top + 0.035),
                    (s * 0.25, 0.92, top + 0.02),
                    (s * 0.28, 0.84, top - 0.03),
                ],
                0.011,
                "brass",
            )
            for y in (1.06, 1.42, 1.80, 2.12):
                bolt((s * 0.245, y, top + 0.004), 0.013, "chrome", (0, 0, 1))
        box((0, 1.92, top + 0.012), (0.20, 0.20, 0.05), "white", 0.012)
        box((0, 1.92, top + 0.034), (0.15, 0.11, 0.02), "bronze", 0.006)
        box((0, 1.62, top + 0.005), (0.17, 0.22, 0.05), "gunmetal", 0.012)
        for x in (-0.045, 0, 0.045):
            box((x, 1.60, top + 0.036), (0.020, 0.15, 0.016), "white", 0.004)
        box((0, 1.44, top + 0.012), (0.12, 0.08, 0.06), "black", 0.01)
        lathe(
            (0, top - 0.005),
            [(1.10, 0.03), (1.12, 0.075), (1.16, 0.085), (1.30, 0.085), (1.32, 0.06)],
            "chrome",
            64,
            0.004,
        )
        lathe((0, top - 0.005), [(1.09, 0.040), (1.115, 0.040)], "dark", 48)
        for i in range(4):
            box(
                (0, 0.86 + i * 0.055, top - 0.012), (0.20 - 0.01 * i, 0.026, 0.05), "steel" if i % 2 else "white", 0.006
            )


def chainsaw():
    """One hand holds the handle at the back, the other the side of the big bow in front."""
    z = -0.88
    y = 2.10
    grip = (0.13, 1.36, -0.89)  # the middle of the handle at the back
    held = (-0.70, y, -0.93)  # where the bow is held
    with group("gun"):
        # engine
        loft(
            [
                section(1.62, 0.20, z - 0.02, z - 0.6, 4),
                section(1.74, 0.25, z + 0.04, z - 0.6, 4),
                section(2.25, 0.25, z + 0.06, z - 0.6, 4),
                section(2.36, 0.21, z + 0.02, z - 0.6, 4),
            ],
            "black",
            0.015,
        )
        for i in range(6):
            box((-0.06, 1.80 + i * 0.075, z + 0.06), (0.24, 0.022, 0.035), "gunmetal", 0.005)
        lathe((0.15, z + 0.03), [(1.85, 0.05), (1.87, 0.075), (2.16, 0.075), (2.18, 0.045)], "steel", 48, 0.006)
        for x, q in ((-0.17, 1.72), (0.17, 1.72), (0.19, 2.26)):
            bolt((x, q, z + 0.040), 0.018, "chrome", (0, 0, 1))
        # the handle at the back rises to the front; its trigger is below
        x, q, h = grip
        tube(
            [
                (x, q + 0.42, h + 0.16),
                (x, q + 0.26, h + 0.22),
                (x, q + 0.12, h + 0.18),
                (x, q - 0.09, h - 0.14),
                (x, q - 0.15, h - 0.30),
                (x, q - 0.08, h - 0.44),
                (x, q + 0.40, h - 0.50),
            ],
            0.056,
            "rubber",
            32,
        )
        # the big bow in front, and what holds it on the engine
        x = -held[0]
        tube(
            [
                (-x + 0.10, y - 0.02, z - 0.50),
                (-x, y, z - 0.30),
                (-x, y, z + 0.02),
                (-x + 0.12, y + 0.01, z + 0.17),
                (-x + 0.34, y + 0.02, z + 0.225),
                (0, y + 0.02, z + 0.24),
                (x - 0.34, y + 0.02, z + 0.225),
                (x - 0.12, y + 0.01, z + 0.17),
                (x, y, z + 0.02),
                (x, y, z - 0.30),
                (x - 0.10, y - 0.02, z - 0.50),
            ],
            0.052,
            "rubber",
            32,
        )
        box((-0.10, y - 0.030, z + 0.236), (0.30, 0.08, 0.125), "black", 0.012)
        for row in range(3):  # a plate with writing
            for i in range(6):
                box((-0.205 + 0.042 * i, y - 0.071, z + 0.272 - 0.036 * row), (0.030 - 0.012 * ((i + row) % 3 == 1), 0.006, 0.020), "brass", 0.002)
        tube([(-x, y, z - 0.33), (-0.30, y - 0.02, z - 0.10), (0.30, y - 0.02, z - 0.10), (x, y, z - 0.33)], 0.034, "chrome", 32)
        with group("bar", "gun"):  # the guide bar stands up and points away
            c0 = V((0.20, 2.28, z + 0.02))
            d = V((-0.035, 0.62, 0.37)).normalized()
            up = V((-0.80, -d.z * 0.6, d.y * 0.6))
            up = (up - d * up.dot(d)).normalized()
            up = -up
            side = d.cross(up)
            L = 1.25
            w = 0.115
            pts = []
            n = 20
            for i in range(n + 1):
                a = -pi / 2 + pi * i / n
                pts.append(c0 + d * (L + w * math.cos(a) * 1.0) + up * w * math.sin(a))
            pts = [c0 - up * w] + pts + [c0 + up * w]
            hw = side * 0.016
            loft([[p - hw for p in pts], [p + hw for p in pts]], "steel", 0.004)

            def along(q):  # around the bar
                q %= 2 * L + pi * w
                if q < L:
                    return c0 + d * q + up * w, d, up
                if q < L + pi * w:
                    a = (q - L) / w
                    return (
                        c0 + d * (L + w * math.sin(a)) + up * w * math.cos(a),
                        (d * math.cos(a) - up * math.sin(a)),
                        (up * math.cos(a) + d * math.sin(a)),
                    )
                q -= L + pi * w
                return c0 + d * (L - q) - up * w, -d, -up

            global LINKS
            LINKS = []
            total = 2 * L + pi * w
            k = int(total / 0.062)
            step = total / k
            for i in range(k):
                l = box((0, 0, 0), (0.050, 0.052, 0.030), "gunmetal", 0.004)
                t = mesh(
                    "tooth",
                    [
                        (-0.022, -0.022, 0.012),
                        (0.022, -0.022, 0.012),
                        (0.022, 0.016, 0.012),
                        (-0.022, 0.016, 0.012),
                        (-0.022, 0.018, 0.052),
                        (0.022, 0.018, 0.052),
                    ],
                    [(0, 1, 2, 3), (0, 1, 5, 4), (2, 3, 4, 5), (0, 3, 4), (1, 2, 5)],
                )
                finish(t, "chrome", 0.002)
                t.parent = l
                LINKS.append((l, i * step))

            def run(shift):
                for l, q in LINKS:
                    p, f, u = along(q + shift * step)
                    s = f.cross(u)
                    l.matrix_basis = M.Translation(p + u * 0.012) @ M((s, f, u)).transposed().to_4x4()

            global run_chain
            run_chain = run
            run(0)
        hands.hand(
            (held[0] - 0.066, held[1] - 0.05, held[2]),
            (0.25, 1, 0.05),
            (1, -0.15, 0),
            curl((40, 66, 36), (62, 84, 52), (64, 86, 54), (66, 88, 54)),
            (60, 19, 32, 45),
            left=True,
            elbow=(-0.45, -1, -0.45),
            mat="skin",
            scale=0.0047,
        )
        hands.hand(
            (grip[0] + 0.090, grip[1], grip[2] + 0.02),
            (0.05, 0.85, -0.52),
            (-1, 0, 0),
            curl((62, 82, 50), (62, 84, 52), (64, 86, 54), (66, 88, 54)),
            (62, 20, 30, 45),
            elbow=(0.50, -1, -0.75),
            mat="skin",
            scale=0.0047,
        )


def fist():
    with group("gun"):
        with group("arm", "gun"):
            w = V((-0.13, 2.0, -0.52))
            f = V((0.55, 0.80, 0.22))
            p = V((0.45, -0.10, -0.90))
            rig = hands.hand(
                w, f, p, hands.FIST, (42, -8, 30, 45), left=True, elbow=(-0.62, -0.80, -0.52), mat="skin", scale=0.0062
            )[0]
            bpy.context.view_layer.update()
            tops = []
            for n in ("index", "middle", "ring", "pinky"):
                b = rig.matrix_world @ rig.pose.bones[n + "1"].matrix
                r = 11.5 if n != "pinky" else 10
                bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=2.6, major_segments=64, minor_segments=16)
                o = finish(bpy.context.object, "steel")
                o.matrix_world = b @ M.Translation((0, 17, 0)) @ M.Rotation(pi / 2, 4, "X") @ M.Diagonal((1, 1, 1.8, 1))
                tops.append(b @ V((0, 17, r + 1.5)))
            tube(
                [tops[0] + (tops[0] - tops[1]) * 0.35] + tops + [tops[3] + (tops[3] - tops[2]) * 0.35],
                0.027,
                "steel",
                24,
            )


# ---------------------------------------------------------------- when each part moves; times in tics of the game (35 a second)
def ease(t):
    """From 0 to 1, slowly at both ends."""
    t = min(max(t, 0), 1)
    return t * t * (3 - 2 * t)


def between(t, *keys):
    """keys: (time, values...)"""
    if t <= keys[0][0]:
        return keys[0][1]
    for (a, p), (b, q) in zip(keys, keys[1:]):
        if t <= b:
            k = ease((t - a) / (b - a))
            return tuple(x + (y - x) * k for x, y in zip(p, q))
    return keys[-1][1]


def kick(t, at, back, up, turn, length, pivot):
    """The recoil of a shot fired at the tic `at`."""
    k = 0 if t < at else math.exp(-(t - at) / length * 3) * (1 if t < at + length * 1.4 else 0)
    return ((0, -back * k, up * k), (turn * k, 0, 0), pivot)


def move_pistol(t):
    s = 0.26 if 4 <= t < 6 else (0.12 if 6 <= t < 8 else 0)
    return {"gun": kick(t, 4, 0.10, 0.012, 5, 7, (0, 1.7, -0.7)), "slide": ((0, -s, 0),)}


# shotguns are held near the eye, as in the original
HELD = V((0, -0.45, -0.035))


def held(move, share=1):
    """The movement of a gun, from where it is held."""
    return (tuple(V(move[0]) + HELD * share), *move[1:])


def move_shotgun(t):
    k = between(t, (9, (0,)), (16, (1,)), (24, (1,)), (33, (0,)))[0]
    p = between(t, (14, (0,)), (18, (1,)), (20, (1,)), (24, (0,)))[0]
    g = kick(t, 3, 0.16, 0.01, 3.5, 7, (0, 1.2, -0.9))
    if t > 9:
        g = ((-0.10 * k, 0.10 * k, 0.03 * k), (13 * k, -30 * k, 15 * k), (0, 1.75, -0.45))
    return {"gun": held(g), "pump": ((0, -0.42 * p, 0),)}


def move_supershotgun(t):
    k = between(t, (9, (0,)), (17, (1,)), (50, (1,)), (61, (0,)))[0]
    o = between(t, (15, (0,)), (22, (1,)), (50, (1,)), (54, (0,)))[0]
    g = kick(t, 3, 0.24, 0.02, 5, 7, (0, 1.2, -0.9))
    if t > 9:
        g = ((0.20 * k, 0.85 * k, 0.02 * k), tuple(a * k for a in OPEN_TURN), (0, 2.0, -0.5))
    # spent shells jump out, new ones come with the hand
    e = (t - 20) / 6
    sh = (0, 0, 0), (0, 0, 0)
    if t < 20:
        pass
    elif t < 26:
        sh = ((0.10 * e, -0.95 * e - 0.10, 0.35 * e - 0.5 * e * e), (60 * e, 0, 30 * e))
    elif t < 37:
        sh = (tuple(OPEN.inverted() @ loader_way(t) - V((0, shells_behind(t), 0))), (0, 0, 0))
    return {
        "gun": held(g, 1 - k),
        "barrels": ((0, 0, 0), (OPEN_ANGLE * o, 0, 0), (0, 2.12, -0.50)),
        "shells": (*sh, (0, 2.2, -0.36)),
    }


def shells_behind(t):
    """How far the new shells still are behind the barrels."""
    return 0.80 * (1 - ease((t - 30) / 7)) if t >= 26 else 0


def loader_way(t):
    """How far the hand that loads is beside the gun: it comes from the right, and goes back there."""
    h = 1 - ease((t - 24) / 8) if t < 34 else ease((t - 40) / 8)
    return V((1.75 * h, 0.30 * h, 0.25 * math.sin(pi * h) - 0.10 * h))


def move_chaingun(t):
    j = 0.018 * (1 if int(t) % 4 < 2 else -0.3) if t >= 0 else 0
    return {"gun": ((0, -j, j * 0.35),), "barrels": ((0, 0, 0), (0, max(t, 0) * 7.5, 0), (0, 0, -0.70))}


def move_rocket(t):
    return {"gun": kick(t, 8, 0.20, -0.02, 2.2, 11, (0, 1, -0.9))}


def move_plasma(t):
    if t < 3:
        return {"gun": ((0, -0.03 * (1 + t % 2), 0),)}
    k = between(t, (3, (0,)), (10, (1,)), (14, (1,)), (23, (0,)))[0]
    return {"gun": ((-0.10 * k, -0.02 * k, 0.05 * k), (5 * k, -20 * k, 9 * k), (0, 1.4, -0.8))}


def move_bfg(t):
    if 0 < t < 30:
        j = 0.006 * t / 30 * (1 if int(t) % 4 < 2 else -1)
        return {"gun": ((j, 0, j * 0.5),)}
    return {"gun": kick(t, 30, 0.26, -0.02, 3, 17, (0, 1, -0.9))}


def move_fist(t):
    k = between(t, (0, (0,)), (4, (0.15,)), (8, (1,)), (12, (1,)), (22, (0,)))[0] if t >= 0 else 0
    b = between(t, (0, (0,)), (3, (1,)), (7, (0,)))[0] if t >= 0 else 0
    return {
        "gun": (
            (0.12 * k - 0.05 * b, 0.75 * k - 0.12 * b, 0.18 * k - 0.05 * b),
            (4 * k, 10 * k, -6 * k),
            (-0.5, 1.2, -0.9),
        )
    }


def move_chainsaw(t, attack):
    j = (0, 0.010, 0.002, -0.008)[int(t / 2) % 4]
    return {
        "gun": (
            (j * 0.6, 0.36 + ((0.16 + j) if attack else j * 0.4), (0.12 if attack else 0.10) + j),
            (-4 if attack else 0, j * 60, 0),
            (0, 1.4, -0.7),
        )
    }


# name: build, movement, tics with a picture (ready, attack), flash: tic -> (tic of the attack, kind, size), muzzle
WEAPONS = dict(
    pistol=(
        pistol,
        move_pistol,
        [4, 6, 8, 10, 12, 15],
        {0: (4, "fire", 0.42), 2: (6, "fire", 0.28), 4: None},
        (0, 3.25, -0.33),
    ),
    shotgun=(
        shotgun,
        move_shotgun,
        [3, 5, 7, 9] + list(range(11, 35, 2)),
        {0: (3, "fire", 0.75), 4: (7, "fire", 0.95), 6: (9, "fire", 0.45), 7: None},
        (0, 5.9, -0.335),
    ),
    supershotgun=(
        supershotgun,
        move_supershotgun,
        [3, 5, 7, 9] + list(range(11, 63, 2)),
        {0: (3, "fire", 0.95), 3: (5, "fire", 1.25), 6: (9, "fire", 0.7), 8: None},
        (0, 5.3, -0.345),
    ),
    chaingun=(
        chaingun,
        move_chaingun,
        list(range(0, 8)),
        {0: (0, "fire", 0.85), 2: (2, "fire", 0.62), 4: None, 5: (4, "fire", 0.90), 7: (6, "fire", 0.58), 9: None},
        (0, 4.1, -0.47),
    ),
    rocket=(
        whole(rocket),
        move_rocket,
        [0, 8, 10, 12, 14, 17],
        {
            0: (0, "fire", 0.45),
            3: (3, "fire", 0.75),
            7: (8, "fire", 1.05),
            11: (12, "fire", 0.9),
            13: (14, "fire", 0.55),
            15: None,
        },
        (0, 3.0, -0.55),
    ),
    plasma=(
        whole(plasma),
        move_plasma,
        [0, 1, 3, 4, 6, 8, 10, 15, 17, 19, 21],
        {0: (0, "plasma", 0.62), 2: (1, "plasma", 0.46), 4: (0, "plasma", 0.68), 6: (1, "plasma", 0.42), 8: None},
        (0, 2.8, -0.36),
    ),
    bfg=(
        bfg,
        move_bfg,
        list(range(0, 30, 2)) + [30, 32, 34, 37, 41, 46],
        {
            0: (20, "bfg", 0.35),
            3: (22, "bfg", 0.55),
            6: (26, "bfg", 0.8),
            9: (28, "bfg", 1.1),
            11: (32, "bfg", 1.0),
            14: (34, "bfg", 0.6),
            17: None,
        },
        (0, 3.0, -0.42),
    ),
    fist=(fist, move_fist, [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 13, 14, 15, 16, 17, 18, 19, 20], {}, None),
    chainsaw=(chainsaw, move_chainsaw, [0, 2, 4, 6], {}, None),
)


# ---------------------------------------------------------------- the muzzle flash
def flame_picture(kind, seed, n=384):
    """A burst of flame as seen from behind."""
    r = np.random.default_rng(seed)
    y, x = np.mgrid[-1 : 1 : n * 1j, -1 : 1 : n * 1j]
    rad = np.hypot(x, y)
    a = np.arctan2(y, x)
    spikes = sum(r.uniform(0.3, 1) * np.cos(k * a + r.uniform(0, 6.3)) / k**0.6 for k in range(2, 14))
    spikes = (spikes - spikes.min()) / np.ptp(spikes)
    turb = np.zeros((n, n))
    for o in (4, 8, 16, 32, 64):
        g = r.random((o + 1, o + 1))
        u = np.linspace(0, o - 1e-6, n)
        i = u.astype(int)
        f = u - i
        f = f * f * (3 - 2 * f)
        fy, fx = f[:, None], f[None, :]
        turb += (
            (g[i][:, i] * (1 - fx) + g[i][:, i + 1] * fx) * (1 - fy)
            + (g[i + 1][:, i] * (1 - fx) + g[i + 1][:, i + 1] * fx) * fy
        ) / o**0.6
    turb = (turb - turb.min()) / np.ptp(turb)
    edge = 0.42 + 0.55 * spikes**1.6
    t = np.clip(1 - rad / edge, 0, 1) * 0.95 + (turb - 0.5) * 0.55 * np.clip(1 - rad, 0, 1)
    t = np.clip(t * 1.25, 0, 1) * np.clip((1 - rad) * 6, 0, 1)
    maps = dict(
        fire=[
            (0, (0, 0, 0)),
            (0.12, (0.30, 0.02, 0)),
            (0.30, (0.95, 0.18, 0.02)),
            (0.52, (1, 0.55, 0.10)),
            (0.75, (1, 0.92, 0.50)),
            (1, (1, 1, 0.95)),
        ],
        plasma=[
            (0, (0, 0, 0)),
            (0.12, (0.02, 0.04, 0.30)),
            (0.32, (0.10, 0.25, 1)),
            (0.58, (0.45, 0.70, 1)),
            (0.8, (0.85, 0.95, 1)),
            (1, (1, 1, 1)),
        ],
        bfg=[
            (0, (0, 0, 0)),
            (0.12, (0.01, 0.20, 0.02)),
            (0.32, (0.08, 0.80, 0.10)),
            (0.58, (0.50, 1, 0.25)),
            (0.8, (0.90, 1, 0.65)),
            (1, (1, 1, 0.95)),
        ],
    )[kind]
    q = [m[0] for m in maps]
    rgb = np.stack([np.interp(t, q, [m[1][c] for m in maps]) for c in range(3)], -1)
    al = np.clip(t * 5, 0, 1)
    im = bpy.data.images.new("flame", n, n, alpha=True)
    im.pixels.foreach_set(np.concatenate([rgb, al[..., None]], -1).astype(np.float32).ravel())
    im.update()
    im.pack()
    return im


def flame(kind, seed, size, at):
    """The flame at the muzzle and the light that comes from it."""
    o = mesh("flame", [(-size, 0, -size), (size, 0, -size), (size, 0, size), (-size, 0, size)], [(0, 1, 2, 3)])
    u = o.data.uv_layers.new()
    for l in o.data.loops:
        v = o.data.vertices[l.vertex_index].co
        u.data[l.index].uv = (v.x / size / 2 + 0.5, v.z / size / 2 + 0.5)
    o.location = at
    m = bpy.data.materials.new("flame")
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    N = t.nodes.new
    i = N("ShaderNodeTexImage")
    i.image = flame_picture(kind, seed)
    e = N("ShaderNodeEmission")
    e.inputs[1].default_value = 1.0
    tr = N("ShaderNodeBsdfTransparent")
    mx = N("ShaderNodeMixShader")
    out = N("ShaderNodeOutputMaterial")
    L = t.links.new
    L(i.outputs[0], e.inputs[0])
    L(i.outputs[1], mx.inputs[0])
    L(tr.outputs[0], mx.inputs[1])
    L(e.outputs[0], mx.inputs[2])
    L(mx.outputs[0], out.inputs[0])
    o.data.materials.append(m)
    o.visible_shadow = False
    l = bpy.data.objects.new("fl", bpy.data.lights.new("fl", "POINT"))
    bpy.context.scene.collection.objects.link(l)
    l.location = V(at) + V((0, -0.10, 0.16 + size * 0.25))
    l.data.shadow_soft_size = 0.10 + size * 0.12
    l.data.color = dict(fire=(1, 0.50, 0.16), plasma=(0.25, 0.45, 1), bfg=(0.35, 1, 0.25))[kind]
    l.data.energy = size * size * 46 + size * 8
    return [o, l]


# ---------------------------------------------------------------- pictures
# the size of the view, and the rows below it: with a status bar the middle of the view is higher, and more is seen at its sides
WIDTH, HEIGHT, BELOW = 1920, 1080, 100


def size_of(name, phase, t):
    """What is nearer to the eye here than in the original is shown smaller, so that it hides as little. There, some also come
    nearer when they shoot or load."""
    keys = {
        "fist": [(0, 0.62), (8, 1), (13, 1), (21, 0.62)],
        "chainsaw": [(0, 0.88 if phase == "attack" else 0.76)],
        "pistol": [(2, 0.7), (5, 0.9), (13, 0.9), (18, 0.7)],
        "shotgun": [(6, 0.6), (15, 1.2), (26, 1.2), (34, 0.6)],
        "supershotgun": [(7, 0.68), (13, 1), (56, 1), (62, 0.68)],
        "chaingun": [(0, 0.70)],
        "rocket": [(0, 0.66)],
        "plasma": [(0, 0.75)],
        "bfg": [(0, 0.68)],
    }.get(name, [(0, 1)])
    return between(0 if phase == "ready" else t, *((tic, (size,)) for tic, size in keys))[0]


def store(png, out, add=False, size=1):
    """Cut the empty edges off and write the file for the game; `add` is for light that comes on top.
    With a smaller size, its lower edge stays where it is."""
    im = bpy.data.images.load(png)
    w, h = im.size
    a = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(a)
    bpy.data.images.remove(im)
    a = a.reshape(h, w, 4)[::-1]
    if add:  # light on top of the picture: as bright as its brightest colour
        c = a[..., :3] * a[..., 3:]
        k = c.max(-1, keepdims=True)
        a = np.concatenate([c / np.maximum(k, 1e-4), k], -1)
        a[k[..., 0] < 0.015] = 0
    h = round(h * HEIGHT / (HEIGHT + BELOW))
    b = a[..., 3] > 0.01
    ys, xs = np.where(b.any(1))[0], np.where(b.any(0))[0]
    y0, y1, x0, x1 = (ys[0], ys[-1] + 1, xs[0], xs[-1] + 1) if len(ys) else (0, 1, 0, 1)
    p = (np.clip(a[y0:y1, x0:x1], 0, 1) * 255 + 0.5).astype(np.uint8)
    left, top = x0 + w / 2 * (1 / size - 1), y0 + len(a) * (1 / size - 1)
    np.array([x1 - x0, y1 - y0, left, top, w / size, h / size], "<u4").tofile(out)
    with open(out, "ab") as f:
        f.write(p.tobytes())


def arrange(name, t, attack=True):
    """Put all parts where they are at a tic, and hide the hands that are not there."""
    pose(WEAPONS[name][1](t, attack) if name == "chainsaw" else WEAPONS[name][1](t))
    if name == "chainsaw":
        run_chain(t / 2 * 0.5)
    if name != "supershotgun":
        return
    # the hand that loads moves with the shells, and lets go before it would touch the barrels
    bpy.context.view_layer.update()
    behind = max(shells_behind(t), 0.45)
    rims = GROUPS["barrels"].matrix_world @ V((0, 1.97 - behind, -0.345))
    GROUPS["loader"].matrix_basis = M.Translation(rims + loader_way(t))
    is_open, is_loading = 13 <= t <= 57, 26 <= t <= 48
    for group_name, is_there in (
        ("support", not is_open),
        ("support open", is_open),
        ("holder", 13 <= t <= 58 and not is_loading),  # below the picture while the gun points forward
        ("loader", is_loading),
    ):
        for o in GROUPS[group_name].children_recursive:
            o.hide_render = not is_there


def main():
    a = sys.argv[sys.argv.index("--") + 1 :]
    hands.FILE, out, percent, samples = a[0], a[1], int(a[2]), int(a[3])
    os.makedirs(out, exist_ok=True)
    for arg in a[4:]:
        name, _, only = arg.partition(":")
        only = set(only.split(",")) if only else None
        for o in list(bpy.data.objects):
            bpy.data.objects.remove(o)
        for m in list(bpy.data.materials):
            bpy.data.materials.remove(m)
        shapes.MAT.clear()
        shapes.GROUPS.clear()
        shapes.materials()
        build, _, attack, flash, muzzle = WEAPONS[name]
        jobs = (
            [("ready_000", 0 if name in ("chainsaw", "fist", "chaingun") else -1, None)]
            if name != "chainsaw"
            else [(f"ready_{t:03}", t, None) for t in (0, 2, 4, 6)]
        )
        jobs += [(f"attack_{t:03}", t, None) for t in attack] + [
            (f"flash_{t:03}", f and f[0], f or "none") for t, f in flash.items()
        ]
        jobs = [j for j in jobs if only is None or j[0] in only]
        build()
        if name != "chainsaw":
            freeze()
        stage(samples)
        sc = bpy.context.scene
        sc.camera.data.shift_y = -BELOW / 2 / WIDTH
        sc.camera.data.angle = 2 * math.atan(0.8)
        sc.render.resolution_x = WIDTH
        sc.render.resolution_y = HEIGHT + BELOW
        sc.render.resolution_percentage = percent
        sc.render.border_min_x = 0
        sc.render.border_max_x = 1
        sc.render.border_min_y = 0
        sc.render.border_max_y = ((0.86 if "shotgun" in name else 0.72) * HEIGHT + BELOW) / (HEIGHT + BELOW)
        sc.cycles.use_adaptive_sampling = True
        sc.cycles.adaptive_threshold = 0.02
        lamps = [o for o in sc.objects if o.type == "LIGHT"]
        world = sc.world
        for n, t, f in jobs:
            png = f"{out}/{name}_{n}.png"
            if f == "none":
                np.array([1, 1, 0, 0, WIDTH, HEIGHT, 0], "<u4").tofile(png[:-3] + "rgba")
                continue
            arrange(name, t, n[0] == "a")
            extra = []
            if f:
                m = GROUPS["gun"].matrix_basis @ V(muzzle)
                extra = flame(f[1], seed_of(name + n), f[2], m)
            for l in lamps:
                l.hide_render = bool(f)
            world.node_tree.nodes["Background"].inputs[1].default_value = 0 if f else 0.45
            sc.view_settings.view_transform = "Standard" if f else "Filmic"
            sc.view_settings.look = "None" if f else "Medium High Contrast"
            sc.render.filepath = png
            bpy.ops.render.render(write_still=True)
            phase, tic = n.split("_")
            store(png, png[:-3] + "rgba", bool(f), size_of(name, phase, int(tic)))
            print("DONE", name, n, flush=True)
            for o in extra:
                bpy.data.objects.remove(o)


def seed_of(s):
    import zlib

    return zlib.crc32(s.encode())


if __name__ == "__main__":
    main()
