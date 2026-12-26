#!/usr/bin/env python3
"""Prototype rigs for an original cast: the player and nine kinds of enemy.

Usage: build_cast.py OUTDIR

Writes one glTF per character (jointed rigid parts; clips Idle, Walk, Attack) and
sheet.png, lineup.png to judge them by. Facing +z, y up, metres.
"""

import base64
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

TAU = 2 * np.pi


def unit(v):
    return np.asarray(v, float) / np.linalg.norm(v)


def rot(x=0.0, y=0.0, z=0.0):
    """Degrees: x pitches forwards, y turns to the left, z rolls."""
    a, b, c = np.radians([x, y, z])
    rx = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    ry = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]])
    rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    return ry @ rx @ rz


# ---- shapes: each a list of triangles, wound outwards

def loft(rings):
    """A closed surface through rings of equally many points."""
    out = []
    n = len(rings[0])
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            out += [(a[i], a[j], b[j]), (a[i], b[j], b[i])]
    for i in range(1, n - 1):
        out += [(rings[0][0], rings[0][i + 1], rings[0][i]),
                (rings[-1][0], rings[-1][i], rings[-1][i + 1])]
    t = np.array(out, float)
    volume = np.einsum("ij,ij->i", t[:, 0], np.cross(t[:, 1], t[:, 2])).sum()
    return t if volume >= 0 else t[:, ::-1]


def rod(a, b, r0, r1=None, sides=7):
    """A tapered prism from `a` to `b`."""
    a, b = np.array(a, float), np.array(b, float)
    r1 = r0 if r1 is None else r1
    d = unit(b - a)
    side = unit(np.cross(d, [0, 0, 1] if abs(d[2]) < 0.9 else [1, 0, 0]))
    up = np.cross(d, side)
    angles = np.arange(sides) / sides * TAU
    return loft([[p + r * (np.cos(t) * side + np.sin(t) * up) for t in angles]
                 for p, r in ((a, r0), (b, max(r1, 0.002)))])


def blob(c, rx, ry, rz, sides=10, stacks=6, low=-1.0, high=1.0):
    """An ellipsoid, or the slice of it between the heights `low` and `high`."""
    c = np.array(c, float)
    rings = []
    for phi in np.linspace(np.arcsin(low * 0.985), np.arcsin(high * 0.985), stacks):
        rings.append([c + [rx * np.cos(phi) * np.cos(t), ry * np.sin(phi),
                           rz * np.cos(phi) * np.sin(t)]
                      for t in np.arange(sides) / sides * TAU])
    return loft(rings)


def box(c, size, turn=None, taper=1.0):
    """A box; `taper` narrows its top."""
    c, h = np.array(c, float), np.array(size, float) / 2
    turn = np.eye(3) if turn is None else turn
    ring = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    return loft([[c + turn @ (np.array([x * f, y, z * f]) * h) for x, z in ring]
                 for y, f in ((-1, 1.0), (1, taper))])


class Model:
    def __init__(self, name, title, role, colours):
        self.name, self.title, self.role = name, title, role
        self.colours = colours  # name: sRGB; names starting "lit_" glow
        self.joints = {"root": (None, np.zeros(3))}
        self.parts = []  # joint, colour, triangles in the model's space
        self.clips = {}
        self.alpha = 1.0

    def joint(self, name, parent, at):
        self.joints[name] = (parent, np.array(at, float))
        return name

    def add(self, joint, colour, *shapes):
        for s in shapes:
            self.parts.append((joint, colour, s))

    def pose(self, clip, t):
        """Each joint's turn and shift from rest."""
        moves = self.clips[clip](t)
        return {j: (moves.get(j, {}).get("turn", np.eye(3)),
                    np.array(moves.get(j, {}).get("shift", (0, 0, 0)), float))
                for j in self.joints}

    def world(self, pose):
        done = {}

        def of(name):
            if name not in done:
                parent, at = self.joints[name]
                turn, shift = pose[name]
                if parent is None:
                    done[name] = (turn, at + shift)
                else:
                    m, p = of(parent)
                    done[name] = (m @ turn, p + m @ (at - self.joints[parent][1] + shift))
            return done[name]

        for name in self.joints:
            of(name)
        return done

    def triangles(self, clip="Idle", t=0.0):
        world = self.world(self.pose(clip, t))
        tris, colours = [], []
        for joint, colour, s in self.parts:
            m, p = world[joint]
            tris.append((s - self.joints[joint][1]) @ m.T + p)
            colours += [colour] * len(s)
        return np.concatenate(tris), colours


def move(turn=None, shift=None):
    out = {}
    if turn is not None:
        out["turn"] = turn
    if shift is not None:
        out["shift"] = shift
    return out


def pulse(t, at, width):
    return max(0.0, 1 - abs(t - at) / width)


# ---- shared skeletons

def legs(m, hip, height, spread, thick, colour, foot, backward=False):
    """Two jointed legs under `hip`; `backward` bends the knee the bird's way."""
    for s, side in ((1, "l"), (-1, "r")):
        top = np.array([s * spread, height, 0])
        knee = np.array([s * spread, height * 0.52, -0.16 if backward else 0.05])
        ankle = np.array([s * spread, 0.09, 0])
        m.joint("thigh_" + side, hip, top)
        m.joint("shin_" + side, "thigh_" + side, knee)
        m.add("thigh_" + side, colour, rod(top, knee, thick, thick * 0.8), blob(top, thick, thick, thick))
        m.add("shin_" + side, colour, rod(knee, ankle, thick * 0.8, thick * 0.65),
              blob(knee, thick * 0.9, thick * 0.9, thick * 0.9))
        foot(m, "shin_" + side, ankle)


def stride(t, amount=30, bend=35):
    out = {}
    for side, phase in (("l", 0.0), ("r", 0.5)):
        a = TAU * (t + phase)
        out["thigh_" + side] = move(rot(x=-amount * np.sin(a)))
        out["shin_" + side] = move(rot(x=bend * max(0.0, np.cos(a))))
    return out


def arm(m, parent, side, shoulder, elbow, hand, thick, upper, lower):
    s = "l" if side > 0 else "r"
    shoulder, elbow, hand = (np.array(p, float) * [side, 1, 1] for p in (shoulder, elbow, hand))
    m.joint("arm_" + s, parent, shoulder)
    m.joint("fore_" + s, "arm_" + s, elbow)
    m.add("arm_" + s, upper, rod(shoulder, elbow, thick, thick * 0.8), blob(shoulder, *[thick * 1.15] * 3))
    m.add("fore_" + s, lower, rod(elbow, hand, thick * 0.85, thick * 0.7), blob(elbow, *[thick * 0.9] * 3))
    return "fore_" + s, hand


# ---- the cast

def surveyor():
    m = Model("surveyor", "Surveyor", "player", {
        "suit": (38, 128, 132), "dark": (36, 52, 62), "orange": (232, 128, 40),
        "brass": (192, 158, 84), "lit_lamp": (255, 238, 170), "glass": (70, 96, 120),
        "metal": (138, 146, 152)})
    m.joint("body", "root", (0, 0.66, 0))

    def boot(m, j, a):
        m.add(j, "dark", box(a + [0, -0.035, 0.05], (0.17, 0.11, 0.27), taper=0.8))
        m.add(j, "orange", rod(a + [0, 0.02, 0], a + [0, 0.11, 0], 0.082))

    legs(m, "body", 0.66, 0.13, 0.085, "suit", boot)
    m.add("body", "dark", rod((0, 0.6, 0), (0, 0.76, 0), 0.17, 0.18, 9))
    m.add("body", "suit", rod((0, 0.76, 0), (0, 1.12, 0), 0.19, 0.24, 9))
    m.add("body", "orange", rod((0, 1.10, 0), (0, 1.17, 0), 0.245, 0.17, 9))
    m.add("body", "brass", box((0, 0.72, 0.18), (0.12, 0.08, 0.05)))
    for x in (-0.09, 0.09):
        m.add("body", "metal", rod((x, 0.74, -0.27), (x, 1.16, -0.27), 0.085),
              blob((x, 1.16, -0.27), 0.085, 0.06, 0.085))
    m.joint("head", "body", (0, 1.18, 0))
    m.add("head", "brass", blob((0, 1.34, 0), 0.19, 0.19, 0.19, 12, 8),
          rod((0, 1.17, 0), (0, 1.22, 0), 0.16, 0.16, 12))
    m.add("head", "glass", blob((0, 1.34, 0.13), 0.12, 0.10, 0.09))
    m.add("head", "lit_lamp", rod((0, 1.50, 0.08), (0, 1.52, 0.17), 0.045, 0.05))
    for s in (1, -1):
        hand_joint, hand = arm(m, "body", s, (0.27, 1.07, 0), (0.33, 0.85, 0.02),
                               (0.18, 0.80, 0.26) if s > 0 else (0.24, 0.78, 0.18), 0.072, "suit", "orange")
        m.add(hand_joint, "dark", blob(hand, 0.075, 0.075, 0.075))
    # the rivet lance, held in the right hand
    m.add("fore_r", "metal", rod((-0.22, 0.80, 0.0), (-0.12, 0.83, 0.62), 0.05),
          box((-0.20, 0.79, 0.12), (0.13, 0.14, 0.24)))
    m.add("fore_r", "orange", rod((-0.14, 0.825, 0.50), (-0.13, 0.828, 0.58), 0.075))
    m.add("fore_r", "lit_lamp", blob((-0.117, 0.831, 0.64), 0.035, 0.035, 0.035))

    def idle(t):
        breathe = np.sin(TAU * t)
        return {"body": move(shift=(0, 0.012 * breathe, 0)), "head": move(rot(y=14 * np.sin(TAU * t)))}

    def walk(t):
        out = stride(t)
        out["body"] = move(rot(x=7), (0, 0.035 * abs(np.cos(TAU * t)), 0))
        out["arm_l"] = move(rot(x=18 * np.sin(TAU * t)))
        return out

    def attack(t):
        k = pulse(t, 0.35, 0.25)
        return {"body": move(rot(x=-7 * k)), "arm_r": move(rot(x=-10 * k), (0, 0, -0.07 * k)),
                "arm_l": move(rot(x=-10 * k), (0, 0, -0.07 * k))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def kiln_warden():
    m = Model("kiln_warden", "Kiln Warden", "scatter gunner (shotgun guy's role)", {
        "porcelain": (222, 214, 196), "copper": (176, 100, 62), "soot": (44, 38, 36),
        "lit_fire": (255, 140, 30), "iron": (96, 98, 104)})
    m.joint("body", "root", (0, 0.55, 0))

    def hoof(m, j, a):
        m.add(j, "copper", rod(a + [0, 0.06, 0], a + [0, -0.09, 0], 0.07, 0.13))

    legs(m, "body", 0.55, 0.17, 0.065, "iron", hoof)
    m.add("body", "porcelain", rod((0, 0.5, 0), (0, 0.78, 0), 0.36, 0.29, 11),
          rod((0, 0.78, 0), (0, 1.12, 0), 0.29, 0.23, 11), blob((0, 1.12, 0), 0.23, 0.12, 0.23, 11))
    m.add("body", "copper", rod((0, 0.50, 0), (0, 0.55, 0), 0.38, 0.375, 11),
          rod((0, 0.76, 0), (0, 0.81, 0), 0.31, 0.30, 11))
    m.add("body", "soot", box((0, 0.93, 0.245), (0.22, 0.17, 0.06)))
    for x in (-0.06, 0, 0.06):
        m.add("body", "lit_fire", box((x, 0.93, 0.28), (0.032, 0.13, 0.015)))
    m.add("body", "iron", rod((0.1, 1.1, -0.2), (0.12, 1.52, -0.24), 0.055, 0.075))
    m.joint("head", "body", (0, 1.22, 0.02))
    m.add("head", "copper", blob((0, 1.28, 0.03), 0.13, 0.11, 0.13),
          rod((0, 1.35, 0.03), (0, 1.40, 0.03), 0.20, 0.03, 11))
    m.add("head", "lit_fire", box((0, 1.28, 0.155), (0.14, 0.028, 0.02)))
    arm(m, "body", 1, (0.31, 1.02, 0), (0.42, 0.78, 0.08), (0.14, 0.72, 0.38), 0.07, "iron", "porcelain")
    arm(m, "body", -1, (0.31, 1.02, 0), (0.42, 0.78, -0.04), (0.28, 0.72, 0.14), 0.07, "iron", "porcelain")
    m.add("fore_r", "copper", box((-0.2, 0.74, 0.18), (0.16, 0.17, 0.30)),
          rod((-0.16, 0.73, 0.22), (-0.06, 0.73, 0.34), 0.11))
    for y in (0.705, 0.79):
        m.add("fore_r", "iron", rod((-0.19, y, 0.30), (-0.14, y, 0.82), 0.05, 0.055))
        m.add("fore_r", "soot", rod((-0.14, y, 0.82), (-0.138, y, 0.84), 0.038))

    def idle(t):
        return {"body": move(rot(z=2 * np.sin(TAU * t))),
                "head": move(rot(y=30 * np.sin(TAU * t)), (0, 0.015 * pulse(t, 0.7, 0.08), 0))}

    def walk(t):
        out = stride(t, 24, 28)
        out["body"] = move(rot(x=5, z=8 * np.sin(TAU * t)), (0, 0.03 * abs(np.cos(TAU * t)), 0))
        return out

    def attack(t):
        k = pulse(t, 0.45, 0.3)
        return {"body": move(rot(x=-16 * k), (0, 0, -0.08 * k)), "head": move(rot(x=12 * k)),
                "arm_r": move(rot(x=-14 * k)), "arm_l": move(rot(x=-14 * k))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def cinder_heron():
    m = Model("cinder_heron", "Cinder Heron", "fireball thrower (imp's role)", {
        "plume": (44, 52, 92), "belly": (96, 104, 140), "leg": (188, 172, 150),
        "beak": (214, 188, 120), "lit_ember": (255, 96, 24), "crest": (150, 36, 46)})
    m.joint("body", "root", (0, 0.82, 0))

    def claw(m, j, a):
        for d in ((-0.10, 0.15), (0, 0.19), (0.10, 0.15), (0, -0.12)):
            m.add(j, "leg", rod(a + [0, -0.04, 0], a + [d[0], -0.085, d[1]], 0.028, 0.006, 5))

    legs(m, "body", 0.82, 0.13, 0.05, "leg", claw, backward=True)
    m.add("body", "plume", blob((0, 0.93, -0.06), 0.22, 0.20, 0.33))
    m.add("body", "belly", blob((0, 0.87, 0.08), 0.17, 0.15, 0.19))
    for x, z in ((-0.1, -0.62), (0, -0.70), (0.1, -0.62)):
        m.add("body", "crest", rod((x * 0.5, 0.95, -0.3), (x, 0.82, z), 0.06, 0.01, 5))
    m.joint("neck", "body", (0, 1.0, 0.18))
    m.add("neck", "plume", rod((0, 0.98, 0.16), (0, 1.25, 0.34), 0.09, 0.055),
          rod((0, 1.25, 0.34), (0, 1.43, 0.26), 0.055, 0.05))
    m.add("neck", "lit_ember", blob((0, 1.10, 0.31), 0.085, 0.10, 0.085))
    m.joint("head", "neck", (0, 1.43, 0.26))
    m.add("head", "plume", blob((0, 1.46, 0.29), 0.09, 0.085, 0.12))
    m.add("head", "beak", rod((0, 1.45, 0.37), (0, 1.33, 0.74), 0.05, 0.006, 5))
    for x in (-0.072, 0.072):
        m.add("head", "lit_ember", blob((x, 1.48, 0.34), 0.026, 0.026, 0.026, 6, 4))
    for k in range(3):
        m.add("head", "crest", rod((0, 1.52, 0.24 - 0.04 * k), (0, 1.66 - 0.06 * k, -0.02 - 0.09 * k), 0.03, 0.004, 5))
    for s, side in ((1, "l"), (-1, "r")):
        m.joint("wing_" + side, "body", (s * 0.2, 1.02, 0.06))
        for k in range(4):
            m.add("wing_" + side, "plume" if k % 2 else "crest",
                  rod((s * 0.2, 1.01, 0.06), (s * (0.36 - 0.02 * k), 0.82 - 0.06 * k, -0.08 - 0.13 * k),
                      0.065, 0.008, 4))

    def idle(t):
        peck = pulse(t, 0.6, 0.15)
        return {"body": move(shift=(0, 0.015 * np.sin(TAU * t), 0)),
                "neck": move(rot(x=6 * np.sin(TAU * t) + 24 * peck)), "head": move(rot(y=25 * np.sin(TAU * t)))}

    def walk(t):
        out = stride(t, 34, -30)
        bob = np.sin(2 * TAU * t)
        out["body"] = move(rot(x=4), (0, 0.04 * abs(np.cos(TAU * t)), 0))
        out["neck"] = move(rot(x=8 * bob), (0, 0, 0.03 * bob))
        return out

    def attack(t):
        back, spit = pulse(t, 0.3, 0.3), pulse(t, 0.65, 0.2)
        return {"neck": move(rot(x=-34 * back + 38 * spit)), "head": move(rot(x=-20 * spit)),
                "wing_l": move(rot(y=-30 * back, z=55 * back)), "wing_r": move(rot(y=30 * back, z=-55 * back))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def plough_beetle(name, title, role, colours, alpha=1.0):
    m = Model(name, title, role, colours)
    m.alpha = alpha
    m.joint("body", "root", (0, 0.55, 0))
    for s, side in ((1, "l"), (-1, "r")):
        for k, z in enumerate((0.36, 0.0, -0.36)):
            leg = m.joint(f"leg_{side}{k}", "body", (s * 0.34, 0.52, z))
            knee = (s * 0.66, 0.60, z * 1.35)
            m.add(leg, "leg", rod((s * 0.34, 0.52, z), knee, 0.085, 0.07), blob(knee, 0.085, 0.085, 0.085),
                  rod(knee, (s * 0.72, 0.02, z * 1.6), 0.07, 0.025))
    m.add("body", "shell", blob((0, 0.66, -0.14), 0.46, 0.38, 0.62, 12, 7))
    m.add("body", "belly", blob((0, 0.52, -0.05), 0.36, 0.22, 0.56))
    for z in (-0.44, -0.18, 0.08):
        m.add("body", "horn", rod((0, 0.95, z), (0, 1.17, z - 0.12), 0.07, 0.008, 5))
    m.joint("head", "body", (0, 0.62, 0.42))
    m.add("head", "shell", blob((0, 0.62, 0.52), 0.30, 0.25, 0.23))
    m.add("head", "horn", box((0, 0.52, 0.76), (0.70, 0.34, 0.12), rot(x=-28), 0.6))
    for x in (-0.3, 0.3):
        m.add("head", "horn", rod((x, 0.62, 0.66), (x * 1.55, 0.97, 0.84), 0.075, 0.008, 5))
    for x in (-0.15, 0.15):
        m.add("head", "lit_eye", blob((x, 0.76, 0.70), 0.05, 0.04, 0.04, 6, 4))

    def scuttle(t, amount):
        out = {}
        for s, side in ((1, "l"), (-1, "r")):
            for k in range(3):
                a = TAU * (t + (k + (s < 0)) % 2 * 0.5)
                out[f"leg_{side}{k}"] = move(rot(y=-s * amount * np.sin(a), z=s * 18 * max(0.0, np.cos(a))))
        return out

    def idle(t):
        return {"body": move(shift=(0, 0.02 * np.sin(TAU * t), 0)), "head": move(rot(x=5 * np.sin(TAU * t)))}

    def walk(t):
        out = scuttle(t, 24)
        out["body"] = move(shift=(0, 0.02 * abs(np.sin(2 * TAU * t)), 0))
        return out

    def attack(t):
        low, toss = pulse(t, 0.3, 0.3), pulse(t, 0.65, 0.22)
        return {"body": move(shift=(0, 0, 0.22 * toss)), "head": move(rot(x=30 * low - 38 * toss))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def ramshell():
    return plough_beetle("ramshell", "Ramshell", "charging biter (demon's role)", {
        "shell": (158, 148, 50), "belly": (120, 80, 48), "leg": (74, 60, 40),
        "horn": (226, 214, 180), "lit_eye": (120, 255, 90)})


def glass_ramshell():
    return plough_beetle("glass_ramshell", "Glass Ramshell", "half-seen charger (spectre's role)", {
        "shell": (140, 200, 220), "belly": (110, 160, 190), "leg": (150, 210, 228),
        "horn": (224, 244, 250), "lit_eye": (255, 255, 255)}, alpha=0.38)


def tin_wasp():
    m = Model("tin_wasp", "Tin Wasp", "flying dart (lost soul's role)", {
        "tin": (168, 176, 182), "band": (222, 176, 40), "black": (40, 38, 44),
        "lit_core": (90, 210, 255), "vane": (206, 224, 232)})
    m.joint("body", "root", (0, 1.05, 0))
    m.add("body", "tin", blob((0, 1.05, 0.14), 0.17, 0.17, 0.19))
    m.add("body", "black", rod((0, 1.05, -0.04), (0, 1.03, -0.10), 0.10))
    m.add("body", "band", blob((0, 1.01, -0.30), 0.18, 0.17, 0.24))
    for z, r in ((-0.22, 0.182), (-0.38, 0.172)):
        m.add("body", "black", rod((0, 1.01, z), (0, 1.01, z - 0.05), r, r * 0.96, 10))
    m.add("body", "tin", rod((0, 0.99, -0.50), (0, 0.90, -0.86), 0.065, 0.004, 6))
    m.add("body", "lit_core", blob((0, 1.05, 0.31), 0.085, 0.085, 0.05))
    for s in (1, -1):
        m.add("body", "black", rod((s * 0.07, 1.18, 0.22), (s * 0.19, 1.40, 0.38), 0.018, 0.008, 5))
        m.add("body", "black", rod((s * 0.08, 0.94, 0.24), (s * 0.05, 0.82, 0.46), 0.04, 0.005, 5))
        for k, z in enumerate((0.04, -0.08, -0.20)):
            m.add("body", "black", rod((s * 0.1, 0.94, z), (s * 0.25, 0.70 - 0.02 * k, z - 0.1), 0.018, 0.008, 4))
    for s, side in ((1, "l"), (-1, "r")):
        m.joint("wing_" + side, "body", (s * 0.1, 1.18, 0))
        m.add("wing_" + side, "vane", box((s * 0.44, 1.21, -0.02), (0.64, 0.012, 0.17), rot(y=s * 16)),
              box((s * 0.34, 1.19, -0.22), (0.44, 0.012, 0.10), rot(y=s * 36)))

    def wings(t, beats):
        a = 34 * np.sin(TAU * beats * t)
        return {"wing_l": move(rot(z=a)), "wing_r": move(rot(z=-a))}

    def idle(t):
        return {**wings(t, 6), "body": move(rot(y=8 * np.sin(TAU * t)), (0, 0.07 * np.sin(TAU * t), 0))}

    def walk(t):
        return {**wings(t, 6), "body": move(rot(x=16, z=10 * np.sin(TAU * t)), (0, 0.04 * np.sin(2 * TAU * t), 0))}

    def attack(t):
        coil, dash = pulse(t, 0.25, 0.25), pulse(t, 0.65, 0.32)
        return {**wings(t, 8), "body": move(rot(x=-24 * coil + 32 * dash), (0, 0, -0.15 * coil + 0.5 * dash))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def lantern_jelly():
    m = Model("lantern_jelly", "Lantern Jelly", "floating spitter (cacodemon's role)", {
        "bell": (132, 72, 168), "frill": (222, 130, 196), "tentacle": (176, 112, 200),
        "lit_heart": (130, 255, 214), "dark": (52, 26, 68)})
    m.joint("body", "root", (0, 1.05, 0))
    m.add("body", "bell", blob((0, 1.14, 0), 0.54, 0.46, 0.54, 14, 7, low=-0.1))
    m.add("body", "frill", rod((0, 1.05, 0), (0, 1.11, 0), 0.60, 0.53, 14))
    m.add("body", "dark", blob((0, 1.01, 0), 0.38, 0.10, 0.38, 12, 4))
    m.add("body", "lit_heart", blob((0, 0.86, 0), 0.18, 0.21, 0.18))
    for t in (np.arange(5) - 2) * 0.42:
        p = np.array([np.sin(t) * 0.50, 1.27, np.cos(t) * 0.50])
        m.add("body", "lit_heart", blob(p, 0.052, 0.07, 0.052, 6, 4))
    for k in range(8):
        a = (k + 0.5) / 8 * TAU
        out = np.array([np.cos(a), 0, np.sin(a)])
        p0 = out * 0.40 + [0, 1.03, 0]
        p1 = out * 0.48 + [0, 0.66, 0]
        p2 = out * 0.40 + [0, 0.30 + 0.1 * (k % 2), 0]
        upper = m.joint(f"tent{k}", "body", p0)
        lower = m.joint(f"tip{k}", upper, p1)
        m.add(upper, "tentacle", rod(p0, p1, 0.065, 0.045, 5), blob(p0, 0.07, 0.07, 0.07, 6, 4))
        m.add(lower, "frill", rod(p1, p2, 0.045, 0.012, 5), blob(p1, 0.05, 0.05, 0.05, 6, 4))

    def drift(t, spread, trail):
        out = {}
        for k in range(8):
            a = (k + 0.5) / 8 * TAU
            for j, lag, f in ((f"tent{k}", 0.0, 1.0), (f"tip{k}", 0.22, 1.6)):
                swing = f * (14 * np.sin(TAU * (t - lag) + k % 2) + spread)
                out[j] = move(rot(x=-swing * np.sin(a) + f * trail, z=swing * np.cos(a)))
        return out

    def idle(t):
        return {**drift(t, 0, 0), "body": move(shift=(0, 0.08 * np.sin(TAU * t), 0))}

    def walk(t):
        return {**drift(t, 0, 16), "body": move(rot(x=10), (0, 0.06 * np.sin(TAU * t), 0))}

    def attack(t):
        k = pulse(t, 0.5, 0.4)
        return {**drift(t, 34 * k, 0), "body": move(rot(x=-32 * k), (0, 0.1 * k, 0))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def cairn_colossus():
    m = Model("cairn_colossus", "Cairn Colossus", "heavy brute (baron's role)", {
        "stone": (128, 130, 122), "slate": (82, 86, 92), "moss": (86, 128, 56),
        "lit_rune": (255, 206, 60), "crystal": (110, 224, 190)})
    m.joint("body", "root", (0, 0.66, 0))

    def stump(m, j, a):
        m.add(j, "slate", box(a + [0, 0.02, 0.02], (0.34, 0.22, 0.40), taper=0.75))

    legs(m, "body", 0.66, 0.24, 0.13, "stone", stump)
    m.add("body", "slate", box((0, 0.72, 0), (0.48, 0.26, 0.34), rot(y=8)))
    m.add("body", "stone", box((0, 1.12, 0.02), (0.66, 0.56, 0.48), rot(x=6), 1.3))
    m.add("body", "moss", blob((0.12, 1.42, -0.12), 0.38, 0.13, 0.27, 8, 4))
    for y, w in ((1.27, 0.28), (1.18, 0.19), (1.09, 0.10)):
        m.add("body", "lit_rune", box((0, y, 0.262 + (y - 0.84) * 0.14), (w, 0.04, 0.06), rot(x=6)))
    for x, y, lean in ((-0.34, 1.70, 26), (-0.18, 1.82, 8), (0.34, 1.64, -30)):
        m.add("body", "crystal", rod((x * 0.8, 1.36, -0.14), (x * (1.1 if lean else 1), y, -0.22), 0.09, 0.006, 5))
    m.joint("head", "body", (0, 1.40, 0.16))
    m.add("head", "stone", box((0, 1.50, 0.22), (0.27, 0.24, 0.26), taper=0.75))
    m.add("head", "slate", box((0, 1.57, 0.30), (0.31, 0.07, 0.14)))
    for x in (-0.065, 0.065):
        m.add("head", "lit_rune", box((x, 1.50, 0.355), (0.055, 0.035, 0.02)))
    for s in (1, -1):
        j, hand = arm(m, "body", s, (0.56, 1.30, 0), (0.70, 0.88, 0.04), (0.70, 0.45, 0.14), 0.13, "slate", "stone")
        m.add(j, "stone", box(hand + [0, -0.04, 0], (0.30, 0.30, 0.32), rot(y=s * 14), 0.8))
        m.add("arm_" + ("l" if s > 0 else "r"), "moss", blob((s * 0.56, 1.40, 0), 0.22, 0.14, 0.22, 8, 4))

    def idle(t):
        return {"body": move(shift=(0, 0.015 * np.sin(TAU * t), 0)), "head": move(rot(y=18 * np.sin(TAU * t))),
                "arm_l": move(rot(z=2 * np.sin(TAU * t))), "arm_r": move(rot(z=-2 * np.sin(TAU * t)))}

    def walk(t):
        out = stride(t, 22, 26)
        out["body"] = move(rot(x=9, y=8 * np.sin(TAU * t), z=5 * np.sin(TAU * t)),
                           (0, 0.04 * abs(np.cos(TAU * t)), 0))
        out["arm_l"] = move(rot(x=22 * np.sin(TAU * t)))
        out["arm_r"] = move(rot(x=-22 * np.sin(TAU * t)))
        return out

    def attack(t):
        up, slam = pulse(t, 0.35, 0.35), pulse(t, 0.7, 0.2)
        lift = move(rot(x=-140 * up - 45 * slam))
        return {"body": move(rot(x=-10 * up + 22 * slam)), "arm_l": lift, "arm_r": lift}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def foundry_strider():
    m = Model("foundry_strider", "Foundry Strider", "rocket boss (cyberdemon's role)", {
        "paint": (200, 148, 36), "iron": (74, 76, 82), "rust": (138, 72, 46),
        "lit_window": (255, 84, 44), "steel": (156, 162, 168)})
    m.joint("body", "root", (0, 1.85, 0))
    for name, hip, knee, foot in (
            ("leg_a", (0.38, 1.75, 0.2), (0.95, 1.42, 0.55), (1.0, 0.05, 0.75)),
            ("leg_b", (-0.38, 1.75, 0.2), (-0.95, 1.42, 0.55), (-1.0, 0.05, 0.75)),
            ("leg_c", (0, 1.75, -0.4), (0, 1.55, -1.1), (0, 0.05, -1.15))):
        m.joint(name, "body", hip)
        m.add(name, "iron", rod(hip, knee, 0.13, 0.11), blob(knee, 0.17, 0.17, 0.17))
        m.add(name, "paint", rod(knee, foot, 0.14, 0.07))
        m.add(name, "rust", rod(foot, (foot[0], 0.0, foot[2]), 0.14, 0.24, 9))
    m.add("body", "iron", rod((0, 1.62, 0), (0, 1.88, 0), 0.40, 0.46, 10))
    m.joint("turret", "body", (0, 1.9, 0))
    m.add("turret", "paint", box((0, 2.20, -0.05), (0.90, 0.60, 0.86), taper=0.78))
    m.add("turret", "iron", box((0, 2.18, 0.40), (0.56, 0.30, 0.10)))
    for x in (-0.17, 0, 0.17):
        m.add("turret", "lit_window", box((x, 2.20, 0.46), (0.12, 0.16, 0.02)))
    for x in (-0.22, 0.22):
        m.add("turret", "rust", rod((x, 2.45, -0.34), (x, 2.90, -0.40), 0.09, 0.11, 8))
    m.joint("boom", "turret", (0.55, 2.28, 0))
    m.add("boom", "iron", blob((0.55, 2.28, 0), 0.18, 0.18, 0.18))
    m.add("boom", "rust", box((0.76, 2.28, 0.16), (0.34, 0.38, 0.84)))
    for x, y in ((0.68, 2.37), (0.84, 2.37), (0.68, 2.19), (0.84, 2.19)):
        m.add("boom", "steel", rod((x, y, 0.55), (x, y, 0.98), 0.075, 0.075, 8))
        m.add("boom", "iron", rod((x, y, 0.98), (x, y, 1.0), 0.052, 0.052, 8))
    m.add("turret", "steel", rod((-0.45, 2.30, 0), (-0.80, 2.62, 0.1), 0.06),
          rod((-0.80, 2.62, 0.1), (-0.84, 2.15, 0.45), 0.05))
    m.add("turret", "iron", blob((-0.80, 2.62, 0.1), 0.09, 0.09, 0.09),
          box((-0.84, 2.08, 0.47), (0.20, 0.12, 0.20)))

    def idle(t):
        return {"body": move(shift=(0, 0.02 * np.sin(2 * TAU * t), 0)), "turret": move(rot(y=28 * np.sin(TAU * t)))}

    def walk(t):
        out = {"body": move(rot(z=4 * np.sin(TAU * t)), (0, 0.04 * abs(np.sin(3 * np.pi * t)), 0))}
        for k, leg in enumerate(("leg_a", "leg_b", "leg_c")):
            a = TAU * (t + k / 3)
            out[leg] = move(rot(x=-13 * np.sin(a)), (0, 0.22 * max(0.0, np.cos(a)), 0))
        return out

    def attack(t):
        fire = pulse(t, 0.45, 0.2)
        return {"body": move(rot(x=-7 * fire)), "boom": move(rot(x=-6 * fire), (0, 0, -0.28 * fire))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


def organ_crawler():
    m = Model("organ_crawler", "Organ Crawler", "gun boss (spider mastermind's role)", {
        "wood": (112, 46, 40), "gilt": (206, 166, 66), "pipe": (178, 186, 194),
        "track": (44, 42, 46), "lit_glow": (190, 110, 255)})
    m.joint("body", "root", (0, 0.55, 0))
    for s in (1, -1):
        for z in (0.62, -0.62):
            wheel = m.joint(f"wheel_{'l' if s > 0 else 'r'}{'f' if z > 0 else 'b'}", "root", (s * 1.12, 0.34, z))
            m.add(wheel, "track", rod((s * 0.94, 0.34, z), (s * 1.30, 0.34, z), 0.34, 0.34, 12))
            m.add(wheel, "gilt", box((s * 1.31, 0.34, z), (0.03, 0.46, 0.09)),
                  box((s * 1.31, 0.34, z), (0.03, 0.09, 0.46)))
        m.add("body", "track", box((s * 1.12, 0.70, 0), (0.34, 0.10, 1.75)))
    m.add("body", "wood", box((0, 0.74, -0.05), (1.90, 0.55, 1.55), taper=0.92))
    m.add("body", "gilt", box((0, 1.04, -0.05), (1.84, 0.07, 1.50)), box((0, 0.50, 0.73), (1.92, 0.08, 0.06)))
    m.add("body", "wood", box((0, 1.32, -0.50), (1.55, 0.55, 0.50)))
    for k in range(-5, 6):
        x, top = k * 0.135, 2.55 - abs(k) * 0.14
        m.add("body", "pipe", rod((x, 1.55, -0.50), (x, top, -0.50), 0.058, 0.058, 7))
        m.add("body", "gilt", rod((x, top, -0.50), (x, top + 0.06, -0.50), 0.070, 0.070, 7))
    m.joint("face", "body", (0, 1.25, 0.15))
    m.add("face", "gilt", blob((0, 1.34, 0.20), 0.36, 0.34, 0.20, 12, 6))
    m.add("face", "lit_glow", blob((0, 1.36, 0.38), 0.17, 0.17, 0.07))
    m.add("face", "track", blob((0, 1.36, 0.445), 0.055, 0.13, 0.02, 8, 4))
    for s, side in ((1, "l"), (-1, "r")):
        gun = m.joint("gun_" + side, "body", (s * 0.68, 1.22, 0.35))
        m.add(gun, "wood", box((s * 0.68, 1.22, 0.34), (0.34, 0.32, 0.44)))
        spin = m.joint("spin_" + side, gun, (s * 0.68, 1.22, 0.56))
        for k in range(6):
            a = k / 6 * TAU
            x, y = s * 0.68 + 0.10 * np.cos(a), 1.22 + 0.10 * np.sin(a)
            m.add(spin, "pipe", rod((x, y, 0.54), (x, y, 1.14), 0.038, 0.038, 6))
        m.add(spin, "gilt", rod((s * 0.68, 1.22, 0.96), (s * 0.68, 1.22, 1.02), 0.155, 0.155, 10))

    def wheels(t, turns):
        return {f"wheel_{s}{e}": move(rot(x=360 * turns * t)) for s in "lr" for e in "fb"}

    def idle(t):
        return {"face": move(rot(y=24 * np.sin(TAU * t))), "body": move(shift=(0, 0.01 * np.sin(8 * np.pi * t), 0))}

    def walk(t):
        return {**wheels(t, 1), "body": move(rot(z=1.5 * np.sin(2 * TAU * t)), (0, 0.02 * abs(np.sin(2 * TAU * t)), 0))}

    def attack(t):
        shake = 0.05 * np.sin(12 * np.pi * t)
        return {"spin_l": move(rot(z=720 * t)), "spin_r": move(rot(z=-720 * t)),
                "gun_l": move(shift=(0, 0, shake)), "gun_r": move(shift=(0, 0, -shake))}

    m.clips = {"Idle": idle, "Walk": walk, "Attack": attack}
    return m


CAST = [surveyor, kiln_warden, cinder_heron, ramshell, glass_ramshell, tin_wasp,
        lantern_jelly, cairn_colossus, foundry_strider, organ_crawler]
# name: seconds, keys (enough for the fastest spin and wing beat)
CLIPS = {"Idle": (2.0, 49), "Walk": (1.2, 49), "Attack": (0.9, 37)}


# ---- glTF

def quaternion(m):
    k = np.array([
        [m[0, 0] - m[1, 1] - m[2, 2], 0, 0, 0],
        [m[0, 1] + m[1, 0], m[1, 1] - m[0, 0] - m[2, 2], 0, 0],
        [m[0, 2] + m[2, 0], m[1, 2] + m[2, 1], m[2, 2] - m[0, 0] - m[1, 1], 0],
        [m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], np.trace(m)]]) / 3
    _, vectors = np.linalg.eigh(k)
    q = vectors[:, -1]
    return q if q[3] >= 0 else -q


def write_gltf(model, out):
    data = bytearray()
    views, accessors = [], []

    def accessor(array, kind, bounds=False):
        array = np.ascontiguousarray(array, "<f4")
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": array.nbytes})
        data.extend(array.tobytes())
        entry = {"bufferView": len(views) - 1, "count": len(array), "type": kind, "componentType": 5126}
        if bounds:
            flat = array.reshape(len(array), -1)
            entry["min"], entry["max"] = flat.min(axis=0).tolist(), flat.max(axis=0).tolist()
        accessors.append(entry)
        return len(accessors) - 1

    materials = []
    for name, colour in model.colours.items():
        linear = [round((c / 255) ** 2.2, 4) for c in colour]
        material = {"name": name, "pbrMetallicRoughness": {
            "baseColorFactor": linear + [model.alpha], "metallicFactor": 0, "roughnessFactor": 0.8}}
        if name.startswith("lit_"):
            material["emissiveFactor"] = linear
        if model.alpha < 1:
            material["alphaMode"] = "BLEND"
        materials.append(material)
    index = list(model.colours)

    names = list(model.joints)
    nodes, meshes = [], []
    for name in names:
        parent, at = model.joints[name]
        local = at - (model.joints[parent][1] if parent else 0)
        node = {"name": name, "translation": local.tolist()}
        children = [i for i, n in enumerate(names) if model.joints[n][0] == name]
        if children:
            node["children"] = children
        primitives = []
        for colour in index:
            own = [s for j, c, s in model.parts if j == name and c == colour]
            if not own:
                continue
            t = np.concatenate(own) - at
            normal = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
            normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
            primitives.append({"material": index.index(colour), "attributes": {
                "POSITION": accessor(t.reshape(-1, 3), "VEC3", True),
                "NORMAL": accessor(np.repeat(normal, 3, axis=0), "VEC3")}})
        if primitives:
            node["mesh"] = len(meshes)
            meshes.append({"name": name, "primitives": primitives})
        nodes.append(node)

    animations = []
    for clip, (seconds, keys) in CLIPS.items():
        poses = [model.pose(clip, i / (keys - 1)) for i in range(keys)]
        stamp = accessor(np.linspace(0, seconds, keys), "SCALAR", True)
        animation = {"name": clip, "samplers": [], "channels": []}

        def channel(node, path, values, kind):
            animation["channels"].append(
                {"sampler": len(animation["samplers"]), "target": {"node": node, "path": path}})
            animation["samplers"].append({"input": stamp, "output": accessor(values, kind)})

        for n, name in enumerate(names):
            q = np.array([quaternion(p[name][0]) for p in poses])
            for i in range(1, len(q)):
                if q[i] @ q[i - 1] < 0:
                    q[i] = -q[i]
            channel(n, "rotation", q, "VEC4")
            rest = np.array(nodes[n]["translation"])
            channel(n, "translation", np.array([rest + p[name][1] for p in poses]), "VEC3")
        animations.append(animation)

    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
           "nodes": nodes, "meshes": meshes, "materials": materials, "animations": animations,
           "accessors": accessors, "bufferViews": views,
           "buffers": [{"byteLength": len(data), "uri": "data:application/octet-stream;base64,"
                        + base64.b64encode(data).decode()}]}
    out.write_text(json.dumps(doc))


# ---- previews

FLOOR = (64, 58, 52)
BACK = (34, 31, 30)


def render(items, width, height, yaw, pitch, scale, floor_y):
    """Orthographic picture of `items`: (model, clip, phase, x offset in metres)."""
    ss = 2
    w, h = width * ss, height * ss
    image = np.tile(np.array(BACK, float), (h, w, 1))
    image[int(floor_y * ss):] = FLOOR
    depth = np.full((h, w), -np.inf)
    view = rot(x=pitch) @ rot(y=yaw)
    light = unit((-0.4, 0.8, 0.55))
    for model, clip, phase, offset in sorted(items, key=lambda i: -i[0].alpha):
        tris, colours = model.triangles(clip, phase)
        p = tris @ view.T
        normal = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
        normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
        sx = (p[..., 0] + offset) * scale * ss
        sx += w / 2
        sy = floor_y * ss - p[..., 1] * scale * ss
        colour_of = np.array([model.colours[c] for c in colours], float)
        shade = 0.5 + 0.65 * np.maximum(normal @ light, 0)
        glow = np.array([c.startswith("lit_") for c in colours])
        shade[glow] = 1.1
        rgb = np.clip(colour_of * shade[:, None], 0, 255)
        layer, ldepth = image.copy(), depth.copy()
        for i in np.nonzero(normal[:, 2] > 0)[0]:
            x, y, z = sx[i], sy[i], p[i, :, 2]
            x0, x1 = max(int(x.min()), 0), min(int(x.max()) + 2, w)
            y0, y1 = max(int(y.min()), 0), min(int(y.max()) + 2, h)
            area = (x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0])
            if x0 >= x1 or y0 >= y1 or abs(area) < 1e-9:
                continue
            gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
            a = ((x[1] - gx) * (y[2] - gy) - (x[2] - gx) * (y[1] - gy)) / area
            b = ((x[2] - gx) * (y[0] - gy) - (x[0] - gx) * (y[2] - gy)) / area
            c = 1 - a - b
            zz = a * z[0] + b * z[1] + c * z[2]
            hit = (a >= -1e-6) & (b >= -1e-6) & (c >= -1e-6) & (zz > ldepth[y0:y1, x0:x1])
            ldepth[y0:y1, x0:x1][hit] = zz[hit]
            layer[y0:y1, x0:x1][hit] = rgb[i]
        image = image * (1 - model.alpha) + layer * model.alpha
        if model.alpha == 1:
            depth = ldepth
    return Image.fromarray(image.astype(np.uint8)).resize((width, height), Image.LANCZOS)


def font(size):
    try:
        return ImageFont.truetype("DejaVuSans.ttf", size)
    except OSError:
        return ImageFont.load_default()


def sheet(models, out):
    """A row each: front, three quarters, as the game looks down, walking, attacking."""
    cell, high = 300, 290
    columns = [("front", "Idle", 0, 0, 8), ("three quarters", "Idle", 0, -40, 14), ("game view", "Idle", 0, -45, 50),
               ("walk", "Walk", 0.2, -80, 10), ("attack", "Attack", 0.42, -60, 12)]
    page = Image.new("RGB", (cell * len(columns), high * len(models)), BACK)
    for row, m in enumerate(models):
        tris = m.triangles()[0]
        reach = max(np.hypot(tris[..., 0], tris[..., 2]).max() * 2, tris[..., 1].max() * 1.15)
        scale = min(150, 240 / reach)
        for col, (label, clip, phase, yaw, pitch) in enumerate(columns):
            floor = 232 if pitch < 30 else 215
            page.paste(render([(m, clip, phase, 0)], cell, high, yaw, pitch, scale, floor),
                       (col * cell, row * high))
            ImageDraw.Draw(page).text((col * cell + 8, row * high + high - 18), label,
                                      (170, 160, 148), font(12))
        draw = ImageDraw.Draw(page)
        draw.text((8, row * high + 6), m.title, (240, 232, 216), font(20))
        draw.text((8, row * high + 32), m.role, (180, 170, 156), font(13))
        draw.line([(0, row * high), (page.width, row * high)], (90, 82, 74), 2)
    page.save(out)


def lineup(models, out):
    """All of them side by side at one scale."""
    scale, width, height = 100, 1800, 760
    page = Image.new("RGB", (width, height), BACK)
    for half, row in enumerate((models[:6], models[6:])):
        spans = [np.ptp((m.triangles()[0] @ rot(y=-30).T)[..., 0]) for m in row]
        gap = (width / scale - sum(spans)) / (len(row) + 1)
        items, x, places = [], -width / scale / 2 + gap, []
        for m, span in zip(row, spans):
            left = (m.triangles()[0] @ rot(y=-30).T)[..., 0].min()
            items.append((m, "Idle", 0, x - left))
            places.append(x + span / 2)
            x += span + gap
        strip = render(items, width, 380, -30, 12, scale, 335)
        draw = ImageDraw.Draw(strip)
        for m, at in zip(row, places):
            draw.text((width / 2 + at * scale, 362), m.title, (240, 232, 216), font(15), anchor="mm")
        page.paste(strip, (0, half * 380))
    page.save(out)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    models = [make() for make in CAST]
    for m in models:
        write_gltf(m, out / f"{m.name}.gltf")
        print(f"{m.name}: {sum(len(s) for _, _, s in m.parts)} triangles, {len(m.joints)} joints")
    sheet(models, out / "sheet.png")
    lineup(models, out / "lineup.png")


if __name__ == "__main__":
    main()
