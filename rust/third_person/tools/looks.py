"""What build_models.py changes on the characters so that they look more like their sprites.

LOOKS has a function for each sprite. It gets a `Body` and may take parts away, dye them, bend and resize limbs, and add blood
that only the dead have. Places are in metres: x to its left, y up, z to the front.
"""

import re

import numpy as np
from PIL import Image

from paint import noise, step


def is_in(name, clip):
    """Whether a clip is the one meant, also with a certain weapon: death3 is a death."""
    return bool(name) and name.rstrip("0123456789") == clip


class Part:
    """Some triangles of a piece that hang together, such as a horn."""

    def __init__(self, piece, chosen, joint):
        self.piece, self.chosen, self.joint = piece, chosen, joint
        at = piece.corners["f"][np.unique(piece.three[chosen]), :3]
        low, high = at.min(0), at.max(0)
        self.at, self.size, self.count = (low + high) / 2, high - low, chosen.sum()


def globe(times):
    """A ball made of triangles."""
    g = (1 + 5**0.5) / 2
    at = [(-1, g, 0), (1, g, 0), (-1, -g, 0), (1, -g, 0), (0, -1, g), (0, 1, g),
           (0, -1, -g), (0, 1, -g), (g, 0, -1), (g, 0, 1), (-g, 0, -1), (-g, 0, 1)]
    at = [np.array(p) / np.linalg.norm(p) for p in at]
    three = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6),
              (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    for _ in range(times):
        middle, new = {}, []

        def half(a, b):
            key = (min(a, b), max(a, b))
            if key not in middle:
                middle[key] = len(at)
                at.append((at[a] + at[b]) / np.linalg.norm(at[a] + at[b]))
            return middle[key]

        for a, b, c in three:
            ab, bc, ca = half(a, b), half(b, c), half(c, a)
            new += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
        three = new
    return np.array(at), np.array(three)


def hang_together(at, three):
    """For each triangle the number of the part it belongs to."""
    _, same = np.unique(np.round(at, 4), axis=0, return_inverse=True)
    corners = same.ravel()[three]
    label = np.arange(corners.max() + 1)
    while True:
        least, new = label[corners].min(1), label.copy()
        for k in range(3):
            np.minimum.at(new, corners[:, k], least)
        new = new[new]
        if (new == label).all():
            return label[corners[:, 0]]
        label = new


class Body:
    def __init__(self, model, clips):
        self.model, self.clips = model, clips
        self.number = {n.get("name"): i for i, n in enumerate(model.glb.nodes)}
        self.dyed = {}
        self.middle = next(name for name in ("pelvis", "Hips", "body") if name in self.number)

    def joint_name(self, number):
        joint = self.model.joints[number]
        return getattr(joint, "name", "") if callable(joint) else self.model.glb.nodes[joint[0]]["name"]

    def joint_number(self, name):
        return next(i for i in range(len(self.model.joints)) if self.joint_name(i) == name)

    def start_of(self, name):
        """Where a joint is in the body as it was made."""
        return np.linalg.inv(self.model.joints[self.joint_number(name)][1])[:3, 3]

    def parts(self, material):
        """All separate parts of a material."""
        out = []
        for piece in self.model.pieces:
            if piece.material == material and len(piece.three):
                label = hang_together(piece.corners["f"][:, :3], piece.three)
                main = piece.corners["b"][:, 4:8][np.arange(len(piece.corners)), piece.corners["b"][:, 8:12].argmax(1)]
                for one in np.unique(label):
                    chosen = label == one
                    out.append(Part(piece, chosen, self.joint_name(np.bincount(main[piece.three[chosen]].ravel()).argmax())))
        return out

    def drop(self, material, test=lambda part: True):
        """Takes parts away."""
        gone = {}
        for part in self.parts(material):
            if test(part):
                gone[part.piece] = gone.get(part.piece, False) | part.chosen
        for piece, chosen in gone.items():
            piece.three = piece.three[~chosen]

    def copy(self, material, test, shift):
        """Some parts once more, elsewhere."""
        for part in [part for part in self.parts(material) if test(part)]:
            corners, number = np.unique(part.piece.three[part.chosen], return_inverse=True)
            new = part.piece.corners[corners].copy()
            new["f"][:, :3] += np.array(shift)
            self.model.pieces.append(type(part.piece)(
                part.piece.name, f"{material}_copy", part.piece.kind, new, number.reshape(-1, 3)))

    def middle_of(self, material, test):
        """The middle of some parts together."""
        return np.mean([part.at for part in self.parts(material) if test(part)], 0)

    def dye(self, material, color, test=None):
        """Changes the colors, a function from and to numbers from 0 to 1, of all or of some parts."""
        chosen_of = {}
        if test is None:
            chosen_of = {p: np.ones(len(p.three), bool) for p in self.model.pieces if p.material == material}
        else:
            for part in self.parts(material):
                if test(part):
                    chosen_of[part.piece] = chosen_of.get(part.piece, False) | part.chosen
        for piece, chosen in chosen_of.items():
            self.dye_some(piece, chosen, color)

    def tint(self, *factors):
        """Makes all but fire, eyes and blood darker, by a factor for red, green and blue."""
        change = darker(lambda c: c, factors)
        for piece in list(self.model.pieces):
            if not re.search("(?i)eye|fire|flame|ember|glow|lens|blood|lump", piece.material + piece.name):
                self.dye_some(piece, np.ones(len(piece.three), bool), change)

    def dye_some(self, piece, chosen, color):
        flags, texture, is_ink = piece.kind
        corners, number = np.unique(piece.three[chosen], return_inverse=True)
        new = piece.corners[corners].copy()
        if texture:
            key = (texture, color)
            if key not in self.dyed:
                pixels = np.asarray(self.model.textures[texture], float) / 255
                pixels = np.dstack([np.clip(color(pixels[:, :, :3]), 0, 1), pixels[:, :, 3]])
                self.dyed[key] = len(self.model.textures)
                self.model.textures.append(Image.fromarray(np.round(pixels * 255).astype("u1")))
            texture = self.dyed[key]
        else:
            new["b"][:, :3] = np.round(np.clip(color(new["b"][:, :3] / 255), 0, 1) * 255)
        piece.three = piece.three[~chosen]
        self.model.pieces.append(type(piece)(piece.name, piece.material, (flags, texture, is_ink),
                                 new, number.reshape(-1, 3), piece.clip))

    def mend(self, material, small):
        """Where the picture consists of patches with fewer triangles than this, single ones have wrong colors. There the
        corners get the colors instead, without those that differ much from what is around them."""
        for piece in [piece for piece in self.model.pieces if piece.material == material and piece.kind[1] and len(piece.three)]:
            flags, texture, is_ink = piece.kind
            pixels = np.asarray(self.model.textures[texture], float)[:, :, :3]
            label = hang_together(piece.corners["f"][:, [0, 1, 2, 6, 7]], piece.three)
            chosen = np.bincount(label)[label] < small
            if not chosen.any():
                continue
            high, wide = pixels.shape[:2]
            middle = piece.corners["f"][piece.three, 6:8].mean(1)
            x, y = (np.floor(middle * (wide, high)).astype(int) % (wide, high)).T
            _, same = np.unique(np.round(piece.corners["f"][:, :3], 4), axis=0, return_inverse=True)
            three = same.ravel()[piece.three]
            color = pixels[y, x]
            count = np.maximum(np.bincount(three.ravel()), 1)[:, None]
            for much in (30, 20, None):
                at_corner = np.stack([np.bincount(three.ravel(), np.repeat(color[:, i], 3)) for i in range(3)], 1) / count
                around = at_corner[three].mean(1)
                if much:
                    color = np.where(abs(color - around).max(1, keepdims=True) > much, around, color)
            corners, number = np.unique(piece.three[chosen], return_inverse=True)
            new = piece.corners[corners].copy()
            new["b"][:, :3] = np.round(new["b"][:, :3] / 255 * at_corner[same.ravel()[corners]])
            piece.three = piece.three[~chosen]
            self.model.pieces.append(type(piece)(piece.name, piece.material, (flags, 0, is_ink), new, number.reshape(-1, 3), piece.clip))

    def shade(self, material, much=0.4, least=0.3):
        """Darkens the furrows between muscles: what lies deeper than the smoothed body. And what looks down."""
        pieces = [piece for piece in self.model.pieces if piece.material == material and len(piece.three)]
        first = np.cumsum([0] + [len(piece.corners) for piece in pieces])
        at = np.concatenate([piece.corners["f"][:, :3] for piece in pieces]).astype(float)
        normal = np.concatenate([piece.corners["f"][:, 3:6] for piece in pieces]).astype(float)
        three = np.concatenate([piece.three + start for piece, start in zip(pieces, first)])
        _, one, same = np.unique(np.round(at, 4), axis=0, return_index=True, return_inverse=True)
        same = same.ravel()
        points, three = at[one], same[three]
        edges = np.concatenate([three[:, [0, 1]], three[:, [1, 2]], three[:, [2, 0]]])
        edges = np.concatenate([edges, edges[:, ::-1]])
        count = np.maximum(np.bincount(edges[:, 0], minlength=len(points)), 1)[:, None]

        def spread(values):
            return np.stack([np.bincount(edges[:, 0], values[edges[:, 1], i], len(points)) for i in range(values.shape[1])], 1) / count

        out = np.stack([np.bincount(same, normal[:, i], len(points)) for i in range(3)], 1)
        out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-6)
        smooth, high = points, np.zeros(len(points))
        for i in range(1, 41):
            smooth = spread(smooth)
            if i in (4, 14, 40):
                rise = ((points - smooth) * out).sum(1)
                high += rise / rise.std() / 3
        high = (high + spread(high[:, None])[:, 0]) / 2
        light = np.clip(1 - much * np.clip(0.7 - high, 0, None), least, 1)
        # and what looks down
        light = (light * (1 - 0.55 * np.clip(-out[:, 1] - 0.05, 0, 1)))[same]
        for piece, start in zip(pieces, first):
            part = light[start: start + len(piece.corners), None]
            # what is dark is also redder
            piece.corners["b"][:, :3] = np.round(piece.corners["b"][:, :3] * part ** np.array([0.85, 1.0, 1.15]))

    # ---- the shape ----

    def below(self, joint):
        """The numbers of a node and of all that hang on it."""
        out, stack = [], [self.number[joint]]
        while stack:
            out.append(stack.pop())
            stack += self.model.glb.nodes[out[-1]].get("children", [])
        return out

    def bend(self, joint, axis=(1, 0, 0), degrees=0.0, size=1.0, shift=(0, 0, 0)):
        """Turns a limb around its joint, in all clips, makes it larger or smaller (also different in x, y, z), and shifts it."""
        some, pivot = self.below(joint), self.number[joint]
        axis, angle = np.array(axis, float) / np.linalg.norm(axis), np.radians(degrees)
        cross = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
        change = (np.eye(3) + np.sin(angle) * cross + (1 - np.cos(angle)) * cross @ cross) * np.broadcast_to(size, 3)[:, None]

        def apply(_, nodes):
            nodes = nodes.copy()
            at = nodes[:, pivot, :3, 3][:, None]
            limb = nodes[:, some]
            limb[:, :, :3, :3] = change @ limb[:, :, :3, :3]
            limb[:, :, :3, 3] = (limb[:, :, :3, 3] - at) @ change.T + at + np.array(shift)
            nodes[:, some] = limb
            return nodes

        self.model.bends.append(apply)

    def stand(self):
        """After bends: the lowest joint is as high above the ground as before them."""
        some = self.below(self.middle)
        bends = self.model.bends[:]

        def apply(name, nodes):
            before = nodes
            for bend in bends:
                nodes = bend(name, nodes)
            nodes[:, :, 1, 3] += (before[:, some][:, :, 1, 3].min(1) - nodes[:, some][:, :, 1, 3].min(1))[:, None]
            return nodes

        self.model.bends[:] = [apply]

    def slim(self, limbs):
        """Makes limbs thinner or thicker around their bones: {joint: (the joint at its end, factor)}."""
        for number, joint in enumerate(self.model.joints):
            name = self.joint_name(number)
            if name not in limbs:
                continue
            end, factor = limbs[name]
            start = np.linalg.inv(joint[1])[:3, 3]
            ends = [np.linalg.inv(j[1])[:3, 3] for i, j in enumerate(self.model.joints) if self.joint_name(i) == end]
            axis = (ends[0] - start) / np.linalg.norm(ends[0] - start)
            for piece in self.model.pieces:
                much = ((piece.corners["b"][:, 4:8] == number) * piece.corners["b"][:, 8:12]).sum(1) / 255
                away = piece.corners["f"][:, :3] - start
                away = away - (away @ axis)[:, None] * axis
                piece.corners["f"][:, :3] += (factor - 1) * much[:, None] * away

    def mirror_below(self, height, sides=("_l", "_r")):
        """Swaps the legs."""
        swap = {}
        for number in range(len(self.model.joints)):
            name = self.joint_name(number)
            for one, other in (sides, sides[::-1]):
                if name.endswith(one):
                    swap[number] = self.joint_number(name[: -len(one)] + other)
        is_leg = [self.joint_name(i).startswith(("thigh", "calf", "foot", "ball")) for i in range(len(self.model.joints))]
        for piece in [piece for piece in self.model.pieces if len(piece.three)]:
            at = piece.corners["f"][:, 1]
            main = piece.corners["b"][:, 4:8][np.arange(len(at)), piece.corners["b"][:, 8:12].argmax(1)]
            label = hang_together(piece.corners["f"][:, :3], piece.three)
            chosen = np.zeros(len(piece.three), bool)
            for one in np.unique(label):
                part = label == one
                if np.ptp(at[piece.three[part]]) > 1.0:
                    chosen[part] = (at[piece.three[part]] < height).all(1)
                else:
                    chosen[part] = is_leg[np.bincount(main[piece.three[part]].ravel()).argmax()]
            if not chosen.any():
                continue
            corners, number = np.unique(piece.three[chosen], return_inverse=True)
            new = piece.corners[corners].copy()
            new["f"][:, [0, 3]] *= -1
            new["b"][:, 4:8] = np.vectorize(lambda n: swap.get(n, n))(new["b"][:, 4:8])
            piece.three = piece.three[~chosen]
            self.model.pieces.append(type(piece)(piece.name, piece.material, piece.kind,
                                     new, number.reshape(-1, 3)[:, ::-1], piece.clip))

    def add(self, name, at, normal, three, joint, color, glow=0, clip=None, alpha=1.0, texture=0):
        """New triangles on one joint, given by its number."""
        corner = np.zeros(len(at), self.model.pieces[0].corners.dtype)
        corner["f"][:, :3], corner["f"][:, 3:6] = at, normal
        corner["b"][:, :3], corner["b"][:, 3] = np.round(np.clip(color, 0, 1) * 255), np.round(alpha * 255)
        corner["f"][:, 6:8] = corner["f"][:, :2] * 2 + corner["f"][:, 2:3]
        corner["b"][:, 4], corner["b"][:, 8], corner["b"][:, 12:] = joint, 255, glow
        kind = (int(np.min(alpha) < 1), texture, False)
        self.model.pieces.append(type(self.model.pieces[0])(name, name, kind, corner, np.array(three), clip))

    def horn(self, joint, path, thick, base, tip, rings=0.0):
        """A horn along a path of places in the body as it was made, and its mirror image."""
        sides, count = 14, 26
        path = np.array(path, float)
        t = np.linspace(0, 1, count)[:, None]
        line = path[:1] * (1 - t) ** 3 + 3 * path[1:2] * t * (1 - t) ** 2 + 3 * path[2:3] * t**2 * (1 - t) + path[3:] * t**3
        along = np.gradient(line, axis=0)
        along /= np.linalg.norm(along, axis=1, keepdims=True)
        across = np.cross(along, (0.0, 0.31, 0.95))
        across /= np.linalg.norm(across, axis=1, keepdims=True)
        up = np.cross(across, along)
        angle = np.arange(sides) / sides * 2 * np.pi
        out = across[:, None] * np.cos(angle)[None, :, None] + up[:, None] * np.sin(angle)[None, :, None]
        wide = thick * (1 - t) ** 0.7 * (1 + rings * np.sin(t * 60)) + 0.001
        at = (line[:, None] + out * wide[:, None]).reshape(-1, 3)
        grain = 0.80 + 0.35 * noise(at, (40,) * 3, 4)[:, None]
        color = (np.array(base) * (1 - t) + np.array(tip) * t)[:, None].repeat(sides, 1).reshape(-1, 3) * grain
        three = []
        for i in range(count - 1):
            for k in range(sides):
                a, b = i * sides + k, i * sides + (k + 1) % sides
                three += [(a, b, a + sides), (b, b + sides, a + sides)]
        three, number = np.array(three), self.joint_number(joint)
        for sign in (1, -1):
            turn = np.array([sign, 1, 1])
            # seen from outside, whichever way the path goes
            a, b, c = (at * turn)[three[0]]
            is_out = np.dot(np.cross(b - a, c - a), (out.reshape(-1, 3) * turn)[three[0][0]]) > 0
            self.add("Horn", at * turn, out.reshape(-1, 3) * turn, three if is_out else three[:, ::-1], number, color)

    # ---- the death ----

    def change_joints(self, change):
        """Passes each frame of each joint through a function (name of the node, name of the clip, nodes, matrices)."""
        for number, joint in enumerate(self.model.joints):
            name = self.joint_name(number)
            if name:
                def where(clip, nodes, joint=joint, name=name):
                    return change(name, clip, nodes, joint(clip, nodes) if callable(joint) else nodes[:, joint[0]] @ joint[1])

                where.name = name
                self.model.joints[number] = where

    def freeze(self, clip, at):
        """From some time on, a clip stands still."""
        def apply(name, nodes):
            if is_in(name, clip):
                nodes = nodes.copy()
                still = round(at * (len(nodes) - 1))
                nodes[still:] = nodes[still]
            return nodes

        self.model.bends.append(apply)

    def turn_to(self, nodes, joint, end, height, much):
        """Turns a limb up or down until its end is at a height; `much` is how far on the way there, for each frame."""
        some, one, two = self.below(joint), self.number[joint], self.number[end]
        start = nodes[:, one, :3, 3].copy()
        along = nodes[:, two, :3, 3] - start
        length, flat = np.linalg.norm(along, axis=1), np.hypot(along[:, 0], along[:, 2]) + 1e-9
        now = np.arctan2(along[:, 1], flat)
        then = np.arcsin(np.clip((height - start[:, 1]) / length, -0.98, 0.98))
        angle = (then - now) * much
        axis = np.stack([-along[:, 2] / flat, 0 * flat, along[:, 0] / flat], 1)
        cross = np.cross(np.eye(3)[None], axis[:, None])
        turn = np.eye(3) + np.sin(angle)[:, None, None] * cross + (1 - np.cos(angle))[:, None, None] * cross @ cross
        for i in some:
            nodes[:, i, :3, 3] = np.einsum("fij,fj->fi", turn, nodes[:, i, :3, 3] - start) + start
            nodes[:, i, :3, :3] = turn @ nodes[:, i, :3, :3]

    def topple(self, degrees, first=0.45, last=0.85):
        """The dying one falls to its side."""
        def apply(name, nodes):
            if not is_in(name, "death"):
                return nodes
            nodes = nodes.copy()
            angle = np.radians(degrees) * step(np.linspace(0, 1, len(nodes)), first, last) ** 2
            turn = np.tile(np.eye(3), (len(nodes), 1, 1))
            turn[:, 0, 0], turn[:, 0, 1] = np.cos(angle), -np.sin(angle)
            turn[:, 1, 0], turn[:, 1, 1] = np.sin(angle), np.cos(angle)
            middle = nodes[:, self.number["pelvis"], 0, 3].copy()
            nodes[:, :, :3, 3] = np.einsum("fij,fnj->fni", turn, nodes[:, :, :3, 3])
            nodes[:, :, :3, :3] = turn[:, None] @ nodes[:, :, :3, :3]
            nodes[:, :, 0, 3] += (middle - nodes[:, self.number["pelvis"], 0, 3])[:, None]
            return nodes

        self.model.bends.append(apply)

    def go_limp(self, limbs, thick=0.07, rests_on=("pelvis", "thigh"), back=None):
        """The limbs of the dead one sink to the ground, and it lies there instead of floating: on what hangs on `rests_on`.
        If its trunk is arched, `back` is how high the neck comes to lie."""
        ground = np.percentile(self.placed_in("stand", 0), 0.5)
        low = np.percentile(self.placed_in("death", -1, rests_on), 2.0)

        def apply(name, nodes):
            if is_in(name, "death"):
                nodes = nodes.copy()
                much = step(np.linspace(0, 1, len(nodes)), 0.35, 0.9)
                nodes[:, :, 1, 3] += (much * (ground - low))[:, None]
                if back:
                    self.turn_to(nodes, "spine_01", "neck_01", ground + back, much)
                for joint, end in limbs:
                    self.turn_to(nodes, joint, end, ground + thick, much)
            return nodes

        self.model.bends.append(apply)

    def lower_arm(self, side, share):
        """An arm that is thrown up over the head goes up less high, and more to the side."""
        def apply(name, nodes):
            if not is_in(name, "missile"):
                return nodes
            nodes = nodes.copy()
            for joint, end in ((f"upperarm_{side}", f"lowerarm_{side}"), (f"lowerarm_{side}", f"hand_{side}")):
                start = nodes[:, self.number[joint], :3, 3].copy()
                along = nodes[:, self.number[end], :3, 3] - start
                up = np.clip(along[:, 1] / np.linalg.norm(along, axis=1), 0, 1)
                angle = share * up * (1 if side == "r" else -1)
                turn = np.tile(np.eye(3), (len(nodes), 1, 1))
                turn[:, 0, 0], turn[:, 0, 1], turn[:, 1, 0], turn[:, 1, 1] = np.cos(
                    angle), -np.sin(angle), np.sin(angle), np.cos(angle)
                for i in self.below(joint):
                    nodes[:, i, :3, 3] = np.einsum("fij,fj->fi", turn, nodes[:, i, :3, 3] - start) + start
                    nodes[:, i, :3, :3] = turn @ nodes[:, i, :3, :3]
            return nodes

        self.model.bends.append(apply)

    def squash(self, low, wide, first):
        """The dead one slumps: `low` and `wide` are what is left of its height and width."""
        ground = self.ground()

        def change(_, clip, nodes, out):
            if clip == "death":
                much = step(np.linspace(0, 1, len(out)), first, 1.0)[:, None]
                middle = nodes[:, self.number[self.middle], :3, 3]
                size = 1 + (np.array([wide, low, wide]) - 1) * much
                out = out.copy()
                pivot = middle.copy()
                pivot[:, 1] = ground
                out[:, :3, 3] = (out[:, :3, 3] - pivot) * size + pivot
                out[:, :3, :3] = size[:, :, None] * out[:, :3, :3]
            return out

        self.change_joints(change)

    def burst(self, joints, first, count, size, colors, reach=1.0, seed=2, stay=(), fires=12, clip="death", vanish=False, pile=0.0):
        """These limbs burst into lumps during the death, in a flash of fire. What hangs on the joints in `stay` stays. The lumps
        pile up this high."""
        names = [n.get("name") for n in self.model.glb.nodes]
        kept = {names[i]: names[self.number[joint]] for joint in stay for i in self.below(joint)}
        gone = {names[i]: joints[0] for joint in joints for i in self.below(joint) if names[i] not in kept}
        for joint in stay:
            # the thigh shrinks toward the knee, or skin would reach from the knee to the heart
            parent = self.model.glb.parent[self.number[joint]]
            if names[parent] in gone:
                gone[names[parent]] = joint
        middle, ground = self.number[joints[0]], self.ground()
        self.tear(gone, first, clip)

        def change(name, now, nodes, out):
            if is_in(now, clip) and name in gone:
                left = 1 - step(np.linspace(0, 1, len(out)), first, first + 0.06)
                out = out.copy()
                heart = nodes[:, self.number[gone[name]], :3, 3]
                out[:, :3, :3] *= left[:, None, None]
                out[:, :3, 3] = heart + (out[:, :3, 3] - heart) * left[:, None]
            return out

        self.change_joints(change)
        ball, faces = globe(2)
        random = np.random.default_rng(seed)
        for k in range(count + fires):
            is_fire = k >= count
            is_bone = not is_fire and k % 4 == 3
            shape = 0.35 + 1.3 * noise(ball + 7 * k, (2.3,) * 3, seed + k, 3)
            big = size * random.uniform(0.35, 1.2) * (1.5 if is_fire else 1)
            stretch = np.array([0.16, 0.16, 1.3]) if is_bone else random.uniform(0.5, 1.4, 3)
            at = ball * shape[:, None] * big * stretch
            way = random.normal(size=3)
            way = way / np.linalg.norm(way) * np.array([1, 0.6, 1]) + (0, 0.5, 0)
            speed, lands = reach * random.uniform(0.6, 1.7), random.uniform(0.40, 0.75)
            rest = big * 0.12
            if pile:
                # the ones that do not fly far lie on top of each other
                rest += pile * random.uniform(0.0, 1.0) * max(0.0, 1.2 - speed / reach * np.hypot(way[0], way[2]))

            def where(now, nodes, way=way, speed=speed, lands=lands, rest=rest, is_fire=is_fire):
                out = np.zeros((len(nodes), 4, 4))
                out[:, 3, 3] = 1
                out[:, :3, 3] = nodes[:, self.number[self.middle], :3, 3]
                if is_in(now, clip):
                    through = np.linspace(0, 1, len(nodes))
                    since = (through - first) / (1 - first)
                    grown = step(since, 0.0, 0.08) * (1 - vanish * step(since, 0.7, 1.0))
                    start = nodes[round(first * (len(nodes) - 1)), middle, :3, 3]
                    if is_fire:
                        grown = grown * (1 - step(since, 0.18, 0.42))
                        place = start + way * speed * 0.35 * np.clip(since, 0, 1)[:, None]
                    else:
                        fly = np.clip(since / lands, 0, 1)
                        place = start + way * speed * np.array([1, 0, 1]) * fly[:, None]
                        # up and down again until it lies on the ground
                        place[:, 1] = start[1] + (ground + rest - start[1]) * fly**2 + 4 * 0.35 * speed * way[1] * fly * (1 - fly)
                    out[:, :3, 3] = np.where(grown[:, None] > 0, place, out[:, :3, 3])
                    out[:, [0, 1, 2], [0, 1, 2]] = grown[:, None]
                return out

            self.model.joints.append(where)
            joint, grain = len(self.model.joints) - 1, noise(ball + k, (4.0,) * 3, seed + 40)[:, None]
            if is_fire:
                hot = step(grain, 0.3, 0.7)
                self.add("Fire", at, ball, faces, joint, np.array([1.0, 0.82, 0.25])
                         * hot + np.array([0.85, 0.16, 0.02]) * (1 - hot), 255, clip)
            elif is_bone:
                self.add("Bone", at, ball, faces, joint, np.array([0.78, 0.66, 0.52])
                         * (1.1 - 0.9 * step(grain, 0.5, 0.6) * [0.4, 1, 1]), 0, clip)
            else:
                self.add("Lump", at, ball, faces, joint, np.array(colors[k % len(colors)]) * (0.4 + 1.1 * grain), 0, clip)

    def tear(self, gone, first, clip):
        """Skin that hangs on limbs which burst toward different places vanishes, or it would be drawn out into spikes."""
        names = [self.joint_name(i) for i in range(len(self.model.joints))]
        places = sorted(set(gone.values()))
        # for each joint the place it shrinks to: 0 is none
        place = np.array([1 + places.index(gone[n]) if n in gone else 0 for n in names])
        side = np.array([1 + places.index(p) if p in places else 0 for p in (self.stays_with(n, places) for n in names)])
        swap = {}
        for piece in self.model.pieces[:]:
            if piece.clip or not len(piece.three):
                continue
            joints, weights = piece.corners["b"][:, 4:8], piece.corners["b"][:, 8:12] > 0
            to = np.where(place[joints] > 0, place[joints], side[joints])
            low, high = np.where(weights, to, 99).min(1), np.where(weights, to, 0).max(1)
            is_gone = (weights & (place[joints] > 0)).any(1)
            torn = is_gone[piece.three].any(1) & (low[piece.three].min(1) != high[piece.three].max(1))
            if not torn.any():
                continue
            corners, number = np.unique(piece.three[torn], return_inverse=True)
            new = piece.corners[corners].copy()
            for joint in np.unique(new["b"][:, 4:8][new["b"][:, 8:12] > 0]):
                if joint not in swap:
                    swap[joint] = self.until(self.model.joints[joint], first, clip)
            new["b"][:, 4:8] = np.vectorize(lambda n: swap.get(n, 0))(new["b"][:, 4:8])
            piece.three = piece.three[~torn]
            self.model.pieces.append(type(piece)(piece.name, piece.material, piece.kind, new, number.reshape(-1, 3)))

    def stays_with(self, name, places):
        """The first of some joints that this one hangs on."""
        i = self.number.get(name)
        while i is not None:
            if self.model.glb.nodes[i].get("name") in places:
                return self.model.glb.nodes[i]["name"]
            i = self.model.glb.parent.get(i)
        return None

    def until(self, joint, first, clip):
        """The number of a joint that is like another until some time in a clip."""
        middle = self.number[self.middle]

        def where(now, nodes):
            out = joint(now, nodes).copy() if callable(joint) else nodes[:, joint[0]] @ joint[1]
            hidden = is_in(now, clip) & (np.linspace(0, 1, len(out)) > first)
            out[hidden, :3, :3] = 0
            out[hidden, :3, 3] = nodes[hidden][:, middle, :3, 3]
            return out

        self.model.joints.append(where)
        return len(self.model.joints) - 1

    def hand_fire(self, joint, size, dark, light, ahead=(0, 0, 0)):
        """A small fire that burns on a hand as long as the monster lives."""
        ball, faces = globe(2)
        hand = self.number[joint]
        for k in range(5):
            tall = 1.0 + 0.35 * k
            at = ball * size * (0.55 + 0.9 * noise(ball + 5 * k, (2.1,) * 3, k, 2))[:, None] * (1 - 0.12 * k)
            at[:, 1] = np.where(at[:, 1] > 0, at[:, 1] * tall * 1.6, at[:, 1])

            def where(clip, nodes, k=k):
                out = np.zeros((len(nodes), 4, 4))
                time = np.arange(len(nodes)) * 2 * np.pi * max(1, round(len(nodes) / 9)) / len(nodes)
                burns = (0.85 + 0.25 * np.sin(time + 1.9 * k)) * (clip != "death")
                out[:, [0, 1, 2], [0, 1, 2]] = np.stack([burns, burns * (1 + 0.3 * np.cos(time + 2.6 * k)), burns], 1)
                shift = np.stack([np.cos(time + k), 0.8 + np.sin(time * 2 + k), np.sin(time + 2 * k)], 1) * size * 0.35
                out[:, :3, 3] = nodes[:, hand, :3, 3] + shift + nodes[:, hand, :3, :3] @ np.array(ahead, float)
                out[:, 3, 3] = 1
                return out

            self.model.joints.append(where)
            hot = step(noise(ball + k, (2.6,) * 3, 30 + k), 0.35, 0.65)[:, None]
            self.add("Fire", at, ball, faces, len(self.model.joints) - 1,
                     np.array(light) * hot + np.array(dark) * (1 - hot), 255, None, 0.55)

    # ---- what is only there at times ----

    def double(self, material, test, color, clip, first, last, larger=1.02):
        """In a part of a clip some parts have another color."""
        for part in self.parts(material):
            if test(part):
                corners, number = np.unique(part.piece.three[part.chosen], return_inverse=True)
                new = part.piece.corners[corners].copy()
                new["f"][:, :3] = (new["f"][:, :3] - part.at) * larger + part.at
                copy = type(part.piece)("Double", part.piece.material, part.piece.kind, new, number.reshape(-1, 3))
                self.model.pieces.append(copy)
                self.dye_some(copy, np.ones(len(copy.three), bool), color)
                self.model.pieces[-1].name = f"Double_{clip}"
        self.only_in(clip, first, last, f"Double_{clip}")

    def only_in(self, clip, first, last, *names):
        """Shows pieces only in a part of one clip (0 to 1)."""
        swap = {}
        for piece in self.model.pieces:
            if piece.name in names:
                for number in np.unique(piece.corners["b"][:, 4:8][piece.corners["b"][:, 8:12] > 0]):
                    if number not in swap:
                        swap[number] = self.sometimes(self.model.joints[number], clip, first, last)
                piece.corners["b"][:, 4:8] = np.vectorize(lambda n: swap.get(n, 0))(piece.corners["b"][:, 4:8])
                piece.clip = clip

    def carried(self, piece_name, weapon):
        """Shows a weapon only in the clips where it is in the hands. `weapon` is the number in their names, or empty."""
        middle = self.number[self.middle]
        for piece in self.model.pieces:
            if piece.name == piece_name:
                joint = self.model.joints[piece.corners["b"][0, 4]]

                def where(now, nodes, joint=joint):
                    out = nodes[:, joint[0]] @ joint[1]
                    if now is None or now.lstrip("abcdefghijklmnopqrstuvwxyz") != weapon or now == "gib":
                        out[:, :3, :3], out[:, :3, 3] = 0, nodes[:, middle, :3, 3]
                    return out

                self.model.joints.append(where)
                piece.corners["b"][:, 4] = len(self.model.joints) - 1
                piece.clip = "stand" + weapon

    def sometimes(self, joint, clip, first, last):
        """The number of a joint that is like another, but shrunk to nothing outside of a part of a clip."""
        middle = self.number[self.middle]

        def where(name, nodes):
            out = joint(name, nodes).copy() if callable(joint) else nodes[:, joint[0]] @ joint[1]
            through = np.arange(len(out)) / max(1, len(out) - 1)
            hidden = ~(is_in(name, clip) & (through >= first) & (through <= last))
            # all in one place, or skin between two joints would still be seen
            out[hidden, :3, :3] = 0
            out[hidden, :3, 3] = nodes[hidden][:, middle, :3, 3]
            return out

        self.model.joints.append(where)
        return len(self.model.joints) - 1

    def blood_texture(self, color):
        key = ("blood", color)
        if key not in self.dyed:
            size = 256
            y, x = np.mgrid[0:size, 0:size] / size
            # goes there and back, so that there is no seam
            at = np.stack([np.abs(x * 2 - 1), np.abs(y * 2 - 1), 0 * x], -1).reshape(-1, 3)
            thick = noise(at, (7.0,) * 3, 5, 5).reshape(size, size)
            shade = 0.50 + 0.55 * step(thick, 0.2, 0.8) + 0.5 * step(noise(at, (19.0,) * 3, 8, 3).reshape(size, size), 0.62, 0.74)
            pixels = np.clip(np.array(color) * shade[:, :, None], 0, 1)
            self.dyed[key] = len(self.model.textures)
            self.model.textures.append(Image.fromarray(np.round(np.dstack([pixels, np.ones((size, size))]) * 255).astype("u1")))
        return self.dyed[key]

    def wound(self, middle, size, seed, color=(0.68, 0.02, 0.02), first=0.15, thick=0.008):
        """Blood on the skin of the dead, around a place. If `first` is None the living have it too."""
        swap, new = {}, []
        for piece in self.model.pieces:
            if piece.clip or piece.kind[2] or piece.kind[0] & 1 or "eye" in piece.material.lower():
                continue
            at = piece.corners["f"][:, :3].astype(float)
            far = np.sqrt((((at - middle) / size) ** 2).sum(1))
            amount = step(1.1 - far + 1.3 * (noise(at, (13,) * 3, seed) - 0.5) + \
                          0.6 * (noise(at, (45,) * 3, seed + 9) - 0.5), 0.0, 0.25)
            chosen = (amount[piece.three] > 0.05).any(1)
            if not chosen.any():
                continue
            corners, number = np.unique(piece.three[chosen], return_inverse=True)
            skin = piece.corners[corners].copy()
            skin["f"][:, :3] += thick * skin["f"][:, 3:6] * amount[corners][:, None]
            skin["f"][:, 6:8] = skin["f"][:, :2] * 2.5 + skin["f"][:, 2:3] * 1.7
            skin["b"][:, :3], skin["b"][:, 3], skin["b"][:, 12:] = 255, np.round(amount[corners] * 245), 0
            for joint in np.unique(skin["b"][:, 4:8][skin["b"][:, 8:12] > 0]):
                if joint not in swap:
                    swap[joint] = joint if first is None else self.sometimes(self.model.joints[joint], "death", first, 1)
            skin["b"][:, 4:8] = np.vectorize(lambda n: swap.get(n, 0))(skin["b"][:, 4:8])
            new.append(type(piece)("Wound", "Blood", (1, self.blood_texture(color), False), skin, number.reshape(-1, 3),
                                   None if first is None else "death"))
        self.model.pieces += new

    def pool(self, joint, size, color=(0.60, 0.015, 0.015), first=0.55, seed=1, clip="death"):
        """A pool on the ground below the place where a joint ends up, spreading at the end of the death."""
        spokes, rings = 48, 5
        angle = np.arange(spokes) / spokes * 2 * np.pi
        around = np.stack([np.cos(angle), 0 * angle, np.sin(angle)], 1)
        edge = 0.62 + 0.75 * noise(around, (1.6,) * 3, seed, 3)
        at, alpha, three = [np.zeros(3)], [1.0], []
        for ring in range(1, rings + 1):
            for k in range(spokes):
                at.append(around[k] * edge[k] * size * (ring / rings) ** 0.8)
                alpha.append(1.0 if ring < rings else 0.0)
                one, two = 1 + (ring - 1) * spokes + k, 1 + (ring - 1) * spokes + (k + 1) % spokes
                if ring == 1:
                    three.append((0, two, one))
                else:
                    three += [(one - spokes, two - spokes, one), (two - spokes, two, one)]
        corner = np.zeros(len(at), self.model.pieces[0].corners.dtype)
        at = np.array(at)
        corner["f"][:, :3], corner["f"][:, 3:6], corner["f"][:, 6:8] = at, (0, 1, 0), at[:, ::2] * 1.2
        corner["b"][:, :3], corner["b"][:, 3] = 255, np.round(np.array(alpha) * 250)
        corner["b"][:, 4], corner["b"][:, 8] = len(self.model.joints), 255
        body, feet = self.number[joint], self.ground()

        def where(name, nodes):
            out = np.zeros((len(nodes), 4, 4))
            out[:, 3, 3] = 1
            out[:, :3, 3] = nodes[-1, body, :3, 3]
            out[:, 1, 3] = feet
            if is_in(name, clip):
                through = np.linspace(0, 1, len(nodes))
                grown = step(through, first, 1.0)
                out[:, [0, 1, 2], [0, 1, 2]] = grown[:, None]
            return out

        self.model.on_ground.append(len(self.model.joints))
        self.model.joints.append(where)
        self.model.pieces.append(type(self.model.pieces[0])(
            "Pool", "Blood", (1, self.blood_texture(color), False), corner, np.array(three), clip))

    def placed_in(self, name, frame, joints_named=("",)):
        """How high the corners of the body, or of what hangs on some joints, are in one frame of a clip."""
        nodes = self.model.nodes(name, self.clips[name])
        nodes = nodes[[frame]]
        joints = np.stack([joint(None, nodes) if callable(joint) else nodes[:, joint[0]] @ joint[1]
                          for joint in self.model.joints], 1)[0]
        meant = np.array([self.joint_name(i).startswith(joints_named) for i in range(len(self.model.joints))])
        is_body = np.concatenate([meant[piece.corners["b"][:, 4]] & (piece.clip is None) for piece in self.model.pieces])
        return self.model.placed(joints)[is_body, 1]

    def ground(self):
        """Just above the ground the dead one lies on."""
        return np.percentile(self.placed_in("death", -1), 1.0) + 0.012

    def resize(self, material, test, size, base):
        """Makes parts smaller or larger; `base` tells for places which one stays where it is: the one with the least."""
        for part in self.parts(material):
            if test(part):
                corners = np.unique(part.piece.three[part.chosen])
                at = part.piece.corners["f"][corners, :3]
                still = at[np.argsort(base(at))[: max(1, len(at) // 12)]].mean(0)
                part.piece.corners["f"][corners, :3] = (at - still) * size + still

    def dye_where(self, material, test, color):
        """Changes the colors of the triangles at some places."""
        for piece in [piece for piece in self.model.pieces if piece.material == material and len(piece.three)]:
            middle = piece.corners["f"][piece.three, :3].astype(float).mean(1)
            chosen = test(middle)
            if chosen.any():
                self.dye_some(piece, chosen, color)


# ---- colors ----

def toward(color, share=1.0, light=1.0):
    """Takes on another color; what is light and dark stays."""
    def change(c):
        gray = c.mean(-1, keepdims=True)
        return c * (1 - share) + gray * light * np.array(color) / np.mean(color) * share
    return change


def rgb(red, green, blue, share=0.9, light=1.0):
    """Toward a color as a painting program names it, for a part whose own colors are of medium brightness."""
    return toward((red, green, blue), share, light)


def darker(change, factors):
    """What a change makes, times a factor for red, green and blue."""
    return lambda c: change(c) * np.array(factors)


def but_red(change):
    """Leaves blood as it is."""
    def apply(c):
        is_red = step(c[..., :1] - 1.7 * c[..., 1:2], 0.02, 0.10)
        return c * is_red + change(c) * (1 - is_red)
    return apply


def flat(red, green, blue):
    return lambda c: np.ones_like(c) * np.array([red, green, blue]) / 255


BONE = rgb(219, 222, 224, light=2.0)
GRAY = rgb(205, 205, 205, light=1.4)
DARK = rgb(76, 71, 69, light=0.6)
PINK = darker(rgb(214, 97, 94, 0.65, 1.55), (0.92, 0.70, 0.72))
RED = darker(rgb(230, 25, 18, 0.75, 0.9), (0.95, 0.62, 0.65))
GORE = ((0.62, 0.03, 0.03), (0.44, 0.02, 0.02), (0.55, 0.10, 0.07), (0.62, 0.32, 0.23))


def red_shadows(c):
    """In the game dark pink becomes brown, as in the original, but deep red stays red."""
    is_light = step(c[..., :1], 0.25, 0.75)
    red = 0.88 * np.maximum(c[..., :1], 0) ** 0.55
    return np.concatenate([red, c[..., 1:] * (0.2 + 0.8 * is_light + 0.12 * step(c[..., :1], 0.7, 1.0))], -1)


def narrow(body, legs, arms=0.0):
    """Feet and hands closer together."""
    for side, sign in (("l", -1), ("r", 1)):
        body.bend(f"thigh_{side}", (0, 0, 1), sign * legs)
        body.bend(f"foot_{side}", (0, 0, 1), -sign * legs)
        body.bend(f"upperarm_{side}", (0, 0, 1), sign * arms)
    body.stand()


def limbs(arm=1.0, forearm=1.0, thigh=1.0, calf=1.0):
    return {f"{joint}_{side}": (f"{end}_{side}", factor) for side in "lr" for joint, end, factor in (
        ("upperarm", "lowerarm", arm), ("lowerarm", "hand", forearm), ("thigh", "calf", thigh), ("calf", "foot", calf))}


LIMP = [(f"{joint}_{side}", f"{end}_{side}") for side in "lr" for joint, end in (
    ("thigh", "calf"), ("calf", "foot"), ("foot", "ball"), ("upperarm", "lowerarm"), ("lowerarm", "hand"), ("hand", "middle_01"),
    ("middle_01", "middle_03"))]


# ---- who ----

def imp(body):
    body.only_in("missile", 0.0, 0.55, *(n for n in body.number if n and n.startswith(("Ember", "Fire_", "Flame"))))
    is_spike = lambda part: part.count == 156
    # his back is bare
    body.drop("Fiend_Hide", lambda part: is_spike(part) and (part.at[2] < -0.24 or part.joint in ("Head", "neck_01")))
    body.dye("Fiend_Hide", GRAY, is_spike)
    body.resize("Fiend_Hide", lambda part: is_spike(part) and part.at[1] > 1.6, 0.65, lambda at: abs(at[:, 0]))
    # a red mouth
    body.dye("Fiend_Hide", flat(120, 4, 4), lambda part: part.count >=
             316 and part.joint in ("Head", "jaw") and part.at[1] < 1.85)
    body.drop("Fiend_Eye", lambda part: abs(part.at[0]) > 0.08)
    body.resize("Fiend_Eye", lambda part: True, 1.5, lambda at: -at[:, 2])
    for skin in ("Fiend_Skin", "Fiend_Head"):
        body.dye(skin, rgb(128, 84, 43, 0.7, 0.9))
    body.slim(limbs(0.80, 0.78, 0.86, 0.95))
    for side in "lr":
        body.bend(f"lowerarm_{side}", size=0.88)
        body.bend(f"hand_{side}", size=0.85)
    body.bend("jaw", degrees=9)
    narrow(body, 11, 9)
    body.lower_arm("r", 0.9)
    body.go_limp(LIMP, back=0.24)
    body.wound((0, 1.4, 0.2), (0.30, 0.48, 0.45), 3)
    body.pool("spine_02", 0.95)


def demon(body):
    skin = "Brute_Painted"
    claws = ("jaw", "Head", "ball", "foot", "index", "middle", "ring", "thumb")
    # smooth but for his toes and teeth, and with two horns
    body.drop(skin, lambda part: part.count < 2000 and (part.count == 320 or not part.joint.startswith(claws)))
    body.drop(skin, lambda part: part.count < 600 and part.joint == "Head" and part.at[1] > 1.45)
    body.drop("Brute_Drool")
    body.dye(skin, PINK, lambda part: part.count > 2000)
    body.dye(skin, rgb(215, 190, 145, light=1.9), lambda part: part.count < 600 and part.joint in ("Head", "jaw"))
    body.dye(skin, GRAY, lambda part: part.count < 600 and part.joint not in ("Head", "jaw", ""))
    body.dye(skin, red_shadows, lambda part: part.count > 2000)
    body.mend(skin, 200)
    body.dye("Brute_Eye", rgb(255, 217, 25, 1.0, 1.6))
    at = body.start_of("Head")
    body.horn("Head", at + [(0.15, 0.08, 0.06), (0.24, 0.09, 0.07), (0.28, 0.11, 0.12),
              (0.30, 0.14, 0.18)], 0.046, (0.42, 0.40, 0.38), (0.75, 0.75, 0.74))
    body.slim(limbs(0.85, 0.80, 1.0, 1.0))
    for side in "lr":
        body.bend(f"upperarm_{side}", (1, 0, 0), 8, 0.66)
    body.bend("spine_01", (1, 0, 0), -16)
    # the head sits between the shoulders
    body.bend("neck_01", shift=(0, -0.21, -0.21))
    body.bend("Head", (1, 0, 0), 14, 1.30)
    body.bend("jaw", (1, 0, 0), 12)
    body.stand()
    body.topple(80)
    body.go_limp([pair for pair in LIMP if pair[0][:-2] in ("thigh", "calf", "upperarm", "lowerarm")], 0.24,
                 rests_on=("pelvis", "spine", "Head", "jaw"))
    body.wound(body.start_of("spine_02") + (0, -0.1, 0.35), (0.42, 0.42, 0.5), 3)
    body.pool("spine_02", 0.95)


def lost_soul(body):
    body.drop("Skull_Bone", lambda part: abs(part.at[0]) > 0.2 and part.count > 200)
    body.drop("Skull_Flame", lambda part: part.joint.startswith("smoke"))
    body.dye("Skull_Bone", rgb(150, 116, 83, 0.85, 0.95))
    body.dye("Skull_Flame", lambda c: c * np.array([1.0, 0.45, 0.25]))
    body.horn("head", [(0.17, 1.50, 0.02), (0.33, 1.50, 0.02), (0.41, 1.52, 0.04),
              (0.51, 1.60, 0.06)], 0.080, (0.40, 0.32, 0.24), (0.66, 0.57, 0.46), 0.03)
    # the back of the head is all flames
    for shift in ((0.0, -0.10, 0.10), (0.05, 0.08, 0.13), (-0.06, -0.02, 0.12)):
        body.copy("Skull_Flame", lambda part: part.joint.startswith("back_"), shift)
    ball, faces = globe(4)
    lumps = 0.72 + 0.70 * noise(ball, (5.0,) * 3, 11, 4)
    at = ball * lumps[:, None] * (0.215, 0.245, 0.225) + (0, 1.46, -0.10)
    at[:, 1] += 0.10 * np.clip(-ball[:, 2], 0, 1) * np.clip(ball[:, 1], 0, 1)
    hot = step(noise(ball, (8.0,) * 3, 12), 0.45, 0.62)[:, None]
    keep = (at[faces][:, :, 2] < 0.02).all(1) & (at[faces][:, :, 1] > 1.24).all(1)
    body.add("Embers", at, ball, faces[keep], body.joint_number("head"), np.array(
        [0.95, 0.36, 0.05]) * hot + np.array([0.55, 0.02, 0.01]) * (1 - hot), 255)
    # high flames, narrow at the top
    for piece in body.model.pieces:
        if piece.material.startswith("Skull_Flame"):
            high = piece.corners["f"][:, 1]
            piece.corners["f"][:, 0] *= 1 - 0.45 * step(high, 1.5, 2.1)
            piece.corners["f"][:, 1] = high + 0.45 * np.maximum(high - 1.55, 0)
    # nothing stays of it
    body.freeze("death", 0.30)
    body.burst(["body"], 0.30, 26, 0.10, ((0.52, 0.42, 0.31), (0.38, 0.29, 0.21), (0.80, 0.16, 0.03)), 0.75, fires=26, vanish=True)


def raw_waist(body):
    """Red strands between chest and hips, and skin at the back."""
    # how high, how wide to the sides, to the front and to the back
    rows = np.array([(1.00, 0.20, 0.14, 0.14), (1.05, 0.30, 0.20, 0.21), (1.10, 0.33, 0.225, 0.235),
                     (1.17, 0.305, 0.205, 0.235), (1.25, 0.268, 0.185, 0.22), (1.33, 0.238, 0.165, 0.20),
                     (1.40, 0.243, 0.155, 0.20), (1.46, 0.262, 0.165, 0.205), (1.50, 0.20, 0.12, 0.16)])
    sides, high = 72, np.linspace(1.00, 1.50, 34)
    wide = np.stack([np.interp(high, rows[:, 0], rows[:, k]) for k in (1, 2, 3)], 1)
    angle = np.arange(sides) / sides * 2 * np.pi
    sin, cos = np.sin(angle), np.cos(angle)
    # each strand is a ridge that wavers on its way down
    around = np.stack([np.repeat(cos[None], len(high), 0), np.repeat(
        high[:, None] * 2, sides, 1), np.repeat(sin[None], len(high), 0)], -1)
    waver = noise(around.reshape(-1, 3), (2.5,) * 3, 21, 2).reshape(len(high), sides) - 0.5
    strand = np.abs(np.sin((angle[None] + 0.5 * waver) * 13))
    is_front = step(sin[None] + 0.5 * waver, -0.35, -0.10) * step(high[:, None] + 0.12 * waver, 1.085, 1.105)
    ridge = 1 + is_front * (0.07 * strand - 0.05)
    deep = np.where(sin[None] > 0, wide[:, 1:2], wide[:, 2:3])
    at = np.stack([wide[:, :1] * cos * ridge, np.repeat(high[:, None], sides, 1), deep * sin * ridge - 0.015], -1).reshape(-1, 3)
    normal = np.stack([np.repeat(cos[None], len(high), 0), 0 * strand, np.repeat(sin[None], len(high), 0)], -1).reshape(-1, 3)
    red = np.array([0.46, 0.04, 0.028]) * (0.10 + 0.90 * strand[..., None] ** 1.5) + np.array([0.05, 0.03, 0.02]) * waver[..., None]
    fine = noise(around.reshape(-1, 3), (13.0,) * 3, 33, 4).reshape(len(high), sides) - 0.5
    spine = 1 - 0.35 * np.exp(-((cos[None] / 0.10) ** 2)) * (sin[None] < 0)
    skin = np.array([0.46, 0.240, 0.150]) * ((1.0 + 0.5 * waver + 0.7 * fine) * spine)[..., None]
    color = (red * is_front[..., None] + skin * (1 - is_front[..., None])).reshape(-1, 3)
    one = np.arange(len(high) - 1)[:, None] * sides + np.arange(sides)
    two = np.arange(len(high) - 1)[:, None] * sides + (np.arange(sides) + 1) % sides
    three = np.stack([np.stack([one, one + sides, two], -1), np.stack([two, one + sides, two + sides], -1)]).reshape(-1, 3)
    body.add("Waist", at, normal, three, body.joint_number("pelvis"), color)
    corner = body.model.pieces[-1].corners["b"]
    upper = np.round(255 * step(at[:, 1], 1.12, 1.42))
    corner[:, 5], corner[:, 8], corner[:, 9] = body.joint_number("spine_01"), 255 - upper, upper


def cyberdemon(body):
    parts = "Demon_Parts_PBR"
    skin = darker(rgb(178, 112, 70, 0.75, 1.10), (0.92, 0.84, 0.80))
    body.dye(parts, DARK, lambda part: part.joint == "Head" and part.at[1] > 2.0)
    # no thorns on his arm, and no belt
    body.drop(parts, lambda part: part.joint in ("upperarm_r", "lowerarm_r") and part.count == 10)
    body.drop(parts, lambda part: part.joint == "pelvis" and part.at[1] < 1.27)
    body.dye("Demon_Skin", skin)
    body.dye("Head_Hide", skin)
    body.shade("Demon_Skin", 0.8, 0.16)
    body.shade("Head_Hide", 0.6, 0.2)
    body.dye(
    parts, rgb(
        168, 168, 173, 0.6, 1.5), lambda part: part.joint.startswith(
            ("thigh", "calf", "foot", "ball", "lowerarm")))
    body.mirror_below(1.14)
    body.bend("lowerarm_l", size=0.86)
    body.bend("Head", size=1.10)
    raw_waist(body)
    body.freeze("death", 0.22)
    body.pool("pelvis", 1.5, first=0.3)
    body.burst(["spine_01", "pelvis"], 0.22, 34, 0.12, GORE + ((0.35, 0.35, 0.37),), 0.85, stay=("calf_l", "calf_r"))
    for side in (1, -1):
        body.wound((side * 0.22, 0.75, 0.0), (0.24, 0.30, 0.30), 9 + side, first=0.24)


def cacodemon(body):
    body.drop("CacoDrool")
    is_spike = lambda part: part.joint == "head" and part.size.max() > 0.06 and (part.at[1] > 1.45 or part.at[2] < 0.3)
    # two large horns, and a smaller one at each side
    is_horn = lambda part: part.size.max() > 0.45 or (abs(part.at[0]) > 0.6 and part.at[1] > 1.55)
    body.drop("CacoParts", lambda part: is_spike(part) and not is_horn(part))
    body.resize("CacoParts", lambda part: is_spike(part) and is_horn(part), 0.85, lambda at: np.hypot(at[:, 0], at[:, 1] - 1.2))
    body.dye("CacoParts", darker(BONE, (0.8, 0.8, 0.8)), is_spike)
    is_tooth = lambda part: part.joint in ("head", "jaw") and not is_spike(part)
    body.resize("CacoParts", is_tooth, 0.80, lambda at: -abs(at[:, 1] - 1.2))
    body.dye("CacoParts", rgb(225, 220, 205, light=1.2), is_tooth)
    body.dye("CacoParts", rgb(12, 24, 170, 0.95, 0.8), lambda part: part.joint.startswith("tongue"))
    # pink lips
    body.dye_where("CacoSkin", lambda at: at[:, 2] + 0.12 * noise(at, (6,) * 3, 5) - \
                   0.6 * abs(at[:, 1] - 1.35) > 0.46, rgb(205, 88, 85, 0.75, 1.0))
    body.dye("CacoSkin", darker(RED, (0.92, 0.75, 0.75)), lambda part: part.count > 5000)
    body.double("CacoParts", lambda part: part.joint == "eye", rgb(255, 217, 25, 0.95, 1.5), "missile", 0.0, 1.0)
    for name in list(body.number):
        if name and name.startswith("root") and name.endswith(".1"):
            body.bend(name, size=0.45)
        if name and name.startswith("arm."):
            body.bend(name, size=0.55)
    # a small green eye with a heavy lid
    body.dye("CacoParts", lambda c: c * np.array([0.25, 0.52, 0.30]), lambda part: part.joint == "eye")
    body.bend("eye", size=0.86)
    body.bend("lid", (1, 0, 0), 14)
    body.squash(0.62, 1.12, 0.4)
    blue = (0.05, 0.08, 0.60)
    body.wound((0, 0.95, 0.5), (0.50, 0.32, 0.5), 3, blue, first=0.3)
    body.wound((0.25, 1.65, 0.3), (0.35, 0.35, 0.5), 8, first=0.3)
    body.pool("body", 1.1, (0.05, 0.07, 0.50))
    body.burst(["tongue1"], 0.45, 22, 0.13, (blue, (0.04, 0.05, 0.42), GORE[0]), 0.55, fires=0)


def baron(body):
    is_horn = lambda part: part.joint == "Head" and part.count == 1316
    body.dye("Hellion_Hide", DARK, is_horn)
    body.resize("Hellion_Hide", is_horn, 0.78, lambda at: abs(at[:, 0]))
    fur = rgb(150, 92, 46, 0.75, 0.82)
    body.dye_where("Hellion_Skin", lambda at: at[:, 1] < 1.18, fur)
    body.dye_where("Hellion_Skin", lambda at: abs(at[:, 0]) > 1.16 + 0.12 * noise(at, (14,) * 3, 3), rgb(170, 115, 65, 0.85, 1.2))
    for piece in [piece for piece in body.model.pieces if piece.material == "Hellion_Skin" and piece.kind[1] == 1]:
        body.dye_some(piece, np.ones(len(piece.three), bool), PINK)
    body.dye("Hellion_Head", PINK)
    body.dye("Hellion_Hide", fur, lambda part: "Fur" in part.piece.name)
    body.shade("Hellion_Skin", 0.5, 0.3)
    body.shade("Hellion_Head", 0.5, 0.25)
    body.slim(limbs(0.92, 0.90, 0.95, 1.0))
    # the right hand hangs lower and would get into the leg
    body.bend("upperarm_l", (0, 0, 1), -20)
    narrow(body, 12, 8)
    for side in "lr":
        body.hand_fire(f"middle_01_{side}", 0.075, (0.02, 0.55, 0.04), (0.45, 1.0, 0.30))
    body.lower_arm("l", 0.9)
    body.go_limp(LIMP, back=0.24)
    body.wound((0, 1.45, 0.2), (0.24, 0.32, 0.45), 3)
    body.pool("spine_02", 0.8)


def mastermind(body):
    is_foot = lambda part: part.joint.startswith(("foot", "claw"))
    is_hull = lambda part: part.joint in ("body", "gun_yaw")
    body.dye("M_Flesh", rgb(214, 145, 112, 0.8, 1.15))
    body.dye("M_Metal", DARK, is_foot)
    body.dye("M_Metal", rgb(225, 205, 185, 0.75, 2.2), is_hull)
    body.dye("M_Metal", rgb(160, 157, 152, 0.7, 2.1), lambda part: part.joint.startswith(("swivel", "coxa", "upper", "shin")))
    for corner in ("F.L", "F.R", "B.L", "B.R"):
        body.bend(f"swivel.{corner}", size=1.38)
    # wide and low, right on the hull
    body.bend("neck", size=(1.22, 0.92, 1.05), shift=(0, -0.22, 0))
    body.stand()
    body.squash(0.55, 1.12, 0.45)
    body.pool("body", 2.4, first=0.45)
    body.burst(["neck"], 0.35, 50, 0.17, GORE + ((0.72, 0.45, 0.36),), 1.6)
    body.wound(body.middle_of("M_Metal", is_hull), (0.9, 0.5, 0.9), 5, first=0.4)


def soldier(body, name):
    """Without his backpack and what hangs on his belt."""
    body.drop(f"{name}_Chest_Painted", lambda part: part.at[2] < -0.045)
    body.drop(f"{name}_Gear_Painted", lambda part: abs(part.at[0]) > 0.19 and part.at[1] > 0.6)


def zombieman(body):
    soldier(body, "Zombieman")
    body.dye("Zombieman_Chest_Painted", but_red(rgb(150, 124, 98, 0.85, 1.75)))
    body.dye_where("Zombieman_Arms_Painted", lambda at: abs(at[:, 0]) < 0.27, but_red(rgb(150, 124, 98, 0.85, 1.6)))
    body.dye("Zombieman_Trousers_Painted", but_red(rgb(119, 92, 71, 0.8, 1.5)))
    body.dye("Zombieman_Gear_Painted", rgb(110, 116, 86, 0.9, 1.7))
    body.pool("Hips", 0.55)


def shotgun_guy(body):
    soldier(body, "ShotgunGuy")
    # without his headset
    body.drop("ShotgunGuy_Head_Painted", lambda part: part.count in (
        236, 212, 44) and (abs(part.at[0]) > 0.085 or part.at[1] > 1.72))
    body.dye("ShotgunGuy_Gear_Painted", rgb(56, 50, 50, 0.92, 0.9))
    body.dye("ShotgunGuy_Chest_Painted", rgb(56, 50, 50, 0.95, 0.9), lambda part: part.at[1] < 1.05)
    body.dye("ShotgunGuy_Gun_Shotgun_Painted", lambda c: c * 0.5)
    body.pool("Hips", 0.6)


def marine(body):
    soldier(body, "Soldier")
    body.drop("Soldier_Helmet_Painted", lambda part: abs(part.at[0]) > 0.125)
    boots = rgb(130, 133, 105, 0.85, 1.5)
    body.dye("Soldier_Chest_Painted", rgb(75, 159, 63, 0.85, 1.6), lambda part: part.at[2] < 0.03)
    # a gray visor, and no eyes behind it
    body.drop("Eye_Glow")
    body.dye("Soldier_Helmet_Painted", rgb(120, 122, 130, 0.95, 1.2), lambda part: part.at[2] > 0.13 and 1.64 < part.at[1] < 1.70)
    body.dye("Soldier_Helmet_Painted", rgb(158, 134, 108, 0.7, 1.05), lambda part: part.piece.kind[1] and part.at[2] <= 0.13)
    body.dye_where("Soldier_Trousers_Painted", lambda at: at[:, 1] < 0.44, boots)
    body.dye("Soldier_Gear_Painted", boots, lambda part: part.at[1] < 0.62)
    body.dye_where("Soldier_Arms_Painted", lambda at: abs(at[:, 0]) < 0.27,
                   lambda c: flat(62, 132, 52)(c) * (0.75 + 0.6 * c.mean(-1, keepdims=True)))
    body.dye_where("Soldier_Arms_Painted", lambda at: abs(at[:, 0]) > 0.66, rgb(214, 150, 110, 0.8, 1.7))
    for weapon, name in {"": "shotgun", "1": "pistol", "3": "chaingun",
        "4": "rocket_launcher", "5": "plasma_rifle", "6": "bfg9000", "7": "chainsaw"}.items():
        body.carried(f"Weapon_{name}", weapon)
    body.pool("Hips", 0.55)
    body.pool("Hips", 1.0, first=0.1, seed=4, clip="gib")
    body.burst(["Hips"], 0.02, 44, 0.13, GORE + GORE + ((0.10, 0.36, 0.08),), 0.50, fires=0, clip="gib")
    # nothing stays whole, all lies in one heap
    heap = ((0.40, 0.015, 0.015), (0.10, 0.30, 0.08), (0.26, 0.010, 0.010), (0.55, 0.03, 0.03), (0.30, 0.012, 0.012), (0.62, 0.30, 0.22), (0.08, 0.22, 0.06))
    for side, seed in (("L", 5), ("R", 8)):
        body.burst([f"UpperLeg.{side}", f"LowerLeg.{side}", f"Foot.{side}"], 0.06, 48, 0.115, heap, 0.42, seed, fires=0, clip="gib", pile=0.55)


# how much darker than the characters the sprites are, for red, green and blue
TINTS = {
    "POSS": (0.84, 0.84, 0.80), "SPOS": (1.0, 0.87, 0.75), "TROO": (0.82, 0.88, 0.85), "SPID": (0.95, 0.95, 0.92),
}

LOOKS = {
    "PLAY": marine,
    "POSS": zombieman,
    "SPOS": shotgun_guy,
    "TROO": imp,
    "SARG": demon,
    "SKUL": lost_soul,
    "CYBR": cyberdemon,
    "HEAD": cacodemon,
    "BOSS": baron,
     "SPID": mastermind}
