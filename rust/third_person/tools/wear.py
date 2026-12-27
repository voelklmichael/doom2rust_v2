"""Makes the surfaces of a model look used, right before its picture is baked: dirt, rust, worn edges, scratches, soot.

It works on the whole model as build_items.whole() leaves it: about 1 large, and standing on the ground.
"""

import bpy

# What a material is made of. Others, such as fire, flesh and the magic spheres, stay as they are.
KINDS = {
    "metal": ("lamp black", "burnt drum", "base", "iron", "steel", "gunmetal", "lamp brass", "bronze", "chain", "dark plate",
              "plate", "tubesteel", "blued", "brass", "chrome", "barrel", "olive"),
    "noble": ("gold", "copper"),
    "paint": ("drum", "visor", "case", "box white", "green paint", "blue paint", "helmet paint",
              "orange paint", "rocket", "shell",
              "MI_Props_Batch1", "MI_Props_Batch2", "MI_Props_Crates", "MI_Guns_Batch2"),
    "clear paint": ("cross red", "carton"),
    "leather": ("bag", "bag light", "strap", "black", "rubber", "red boots"),
    "cloth": ("suit", "boots", "cuff", "camo", "green cloth", "vest", "rope", "canvas", "dark canvas", "cloth white"),
    "stone": ("green marble", "red marble", "brown rock", "gray rock"),
    "wood": ("post", "bark", "burnt bark", "heartwood", "wax", "wood"),
    "skin": ("pale skin",),
    "bone": ("blue bone", "yellow bone", "red bone", "warm bone", "old bone", "raw bone"),
}
# What shows where the surface is rubbed off.
BARE = {"metal": (0.30, 0.29, 0.28), "noble": (0.95, 0.62, 0.22), "paint": (0.36, 0.34, 0.32), "clear paint": (0.36, 0.34, 0.32), "leather": (0.17, 0.12, 0.085), "stone": (0.36, 0.33, 0.27), "wood": (0.34, 0.20, 0.10)}
# How much of what, from 0 to 1: rust or tarnish, dirt in the corners, dirt from the ground, streaks, edges, scratches, cracks
AMOUNTS = {
    "metal": (0.55, 0.9, 0.8, 0.6, 0.8, 0.6, 0),
    "noble": (0.35, 1.0, 0.5, 0.5, 0.6, 0.2, 0),
    "paint": (0.55, 0.9, 0.8, 0.8, 0.9, 0.9, 0),
    "clear paint": (0, 0.6, 0.5, 0.4, 0.3, 0.5, 0),
    "leather": (0, 0.8, 0.8, 0.3, 0.9, 0.8, 0),
    "cloth": (0, 0.8, 1.0, 0.5, 0, 0, 0),
    "stone": (0, 0.9, 0.9, 0.7, 0.4, 0, 0.9),
    "wood": (0, 0.9, 1.0, 0.8, 0.5, 0.3, 0),
    "skin": (0, 1.0, 0, 0.5, 0, 0, 0),
    "bone": (0, 1.0, 0.4, 0.5, 0, 0, 0.9),
}
RUST = ((0.060, 0.020, 0.008), (0.25, 0.075, 0.016))
TARNISH = ((0.030, 0.024, 0.012), (0.045, 0.060, 0.035))
GRIME, MUD, SOOT = (0.016, 0.011, 0.007), (0.085, 0.055, 0.028), (0.004, 0.004, 0.004)


class Coat:
    """Layers of color on a material."""

    def __init__(self, material):
        self.nodes, self.links = material.node_tree.nodes, material.node_tree.links
        self.skin = self.nodes["Principled BSDF"]
        self.place = self.node("TexCoord").outputs["Object"]
        self.x = self.node("SeparateXYZ", self.place)
        self.high = self.x.outputs[2]
        color = self.skin.inputs["Base Color"]
        if not color.links:
            plain = self.node("RGB")
            plain.outputs[0].default_value = color.default_value
            self.links.new(plain.outputs[0], color)

    def node(self, kind, *inputs, **settings):
        node = self.nodes.new("ShaderNode" + kind)
        for name, value in settings.items():
            setattr(node, name, value)
        for i, value in enumerate(inputs):
            if value is None:
                continue
            if isinstance(value, bpy.types.NodeSocket):
                self.links.new(value, node.inputs[i])
            else:
                node.inputs[i].default_value = value
        return node

    def math(self, what, a, b=None):
        return self.node("Math", a, b, operation=what).outputs[0]

    def noise(self, scale, detail=6, stretch=(1, 1, 1), turn=(0, 0, 0), at=0.0):
        place = self.node("Mapping", self.place, (at, at * 0.7, at * 1.3), turn, stretch)
        noise = self.node("TexNoise", place.outputs[0])
        noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value, noise.inputs["Roughness"].default_value = scale, detail, 0.65
        return noise.outputs["Fac"]

    def step(self, value, low, high):
        """0 below `low`, 1 above `high`, or the other way round if `low` is the larger."""
        node = self.node("MapRange", value, low, high, 0.0, 1.0, clamp=True)
        return node.outputs[0]

    def all(self, *factors):
        out = factors[0]
        for factor in factors[1:]:
            out = self.math("MULTIPLY", out, factor)
        return out

    def layer(self, factor, color):
        """`color` where the factor is 1."""
        base = self.skin.inputs["Base Color"]
        mix = self.node("MixRGB", factor, base.links[0].from_socket, (*color, 1))
        self.links.new(mix.outputs[0], base)


# What gives light through dirty glass. Fire does not.
GLASS = ("glow lamp", "glow white", "glow yellow", "glow red", "glow core", "glow blue", "glow screen", "glow lines", "orb red",
         "glow green", "glow cell", "potion", "glass")
IRIS = ("orb", "orb light", "orb purple", "orb rim", "orb red", "glow red")


def dimmed(c, factor):
    """Light and color times the factor."""
    for name in ("Emission Color", "Base Color"):
        socket = c.skin.inputs[name]
        if name == "Base Color" and not socket.links:
            continue
        old = socket.links[0].from_socket if socket.links else tuple(socket.default_value)
        mix = c.node("MixRGB", 1.0, old, factor, blend_type="MULTIPLY")
        c.links.new(mix.outputs[0], socket)


def dirty_glass(c, seed):
    """Darker where it meets its frame, with smudges and a few scratches."""
    hidden = c.node("AmbientOcclusion", samples=8)
    hidden.inputs["Distance"].default_value = 0.09
    edge = c.node("MapRange", hidden.outputs["AO"], 0.35, 0.95, 0.30, 1.0, clamp=True).outputs[0]
    smudge = c.node("MapRange", c.noise(9, 7, at=seed), 0.36, 0.60, 0.55, 1.0, clamp=True).outputs[0]
    line = c.math("ABSOLUTE", c.math("SUBTRACT", c.noise(22, 1, (1, 1, 0.07), (0, 0.6, 0.3), seed), 0.5))
    scratch = c.node("MapRange", line, 0.004, 0.012, 0.6, 1.0, clamp=True).outputs[0]
    dimmed(c, c.all(edge, smudge, scratch))


def iris(c, tall):
    """Fine rays around the middle of an eye that looks to -Y, and a soft change from ring to ring."""
    up = c.math("SUBTRACT", c.high, tall / 2)
    turn = c.math("ARCTAN2", c.x.outputs[0], up)
    far = c.math("SQRT", c.math("ADD", c.math("MULTIPLY", up, up), c.math("MULTIPLY", c.x.outputs[0], c.x.outputs[0])))
    around = c.node("CombineXYZ", c.math("MULTIPLY", turn, 9.0), c.math("MULTIPLY", far, 5.0), 0.0)
    rays = c.node("TexNoise", around.outputs[0], None, 2.2, 5.0)
    dimmed(c, c.node("MapRange", rays.outputs["Fac"], 0.32, 0.66, 0.35, 1.25, clamp=True).outputs[0])


def mirrored(*places):
    return [(side * x, *rest) for side in (-1, 1) for x, *rest in places]


# Soft light on the two faces and the potion, as in their pictures: x and z from the middle, half of how wide and high, how strong; for a face of height 1.
SHINE = {
    "SOUL": ((0.22, 0.27, 1.0), [(-0.04, 0.315, 0.20, 0.075, 0.7), (-0.17, 0.28, 0.065, 0.10, 0.9), (0.0, 0.32, 0.09, 0.035, 0.7), (0, -0.095, 0.075, 0.028, 0.8), (0, -0.40, 0.07, 0.035, 0.8),
                                 *mirrored((0.225, -0.035, 0.085, 0.035, 0.75), (0.215, -0.25, 0.032, 0.095, 0.7))]),
    "PINV": ((0.045, 0.42, 0.055), [(0, 0.33, 0.33, 0.16, 0.75), (0, 0.14, 0.06, 0.09, 0.6),
                                 *mirrored((0.22, -0.075, 0.095, 0.050, 0.85), (0.30, 0.07, 0.030, 0.055, 0.7), (0.33, -0.15, 0.036, 0.12, 0.7), (0.17, -0.34, 0.036, 0.060, 0.8))]),
    "BON1": ((0.02, 0.05, 1.0), [(0.20, -0.03, 0.070, 0.050, 0.9), (0.27, -0.16, 0.050, 0.075, 0.7), (-0.02, 0.27, 0.030, 0.090, 0.6), (-0.24, -0.33, 0.07, 0.035, 0.45),
                                 (0.16, -0.36, 0.10, 0.030, 0.45)]),
}


def shine(c, sprite, tall):
    """Light spots with soft edges, and darker toward the rim."""
    color, places = SHINE[sprite]
    x, z = c.math("DIVIDE", c.x.outputs[0], tall), c.math("SUBTRACT", c.math("DIVIDE", c.high, tall), 0.5)

    def far(x0, z0, wide, high):
        a, b = c.math("DIVIDE", c.math("SUBTRACT", x, x0), wide), c.math("DIVIDE", c.math("SUBTRACT", z, z0), high)
        return c.math("SQRT", c.math("ADD", c.math("MULTIPLY", a, a), c.math("MULTIPLY", b, b)))

    if sprite != "BON1":
        c.layer(c.math("MULTIPLY", c.step(far(0, 0, 0.44, 0.50), 0.58, 0.93), 0.96), tuple(0.03 * v for v in color))
    for x0, z0, wide, high, strength in places:
        c.layer(c.math("MULTIPLY", c.step(far(x0, z0, wide, high), 1.15, 0.35), strength), color)
    c.layer(c.math("MULTIPLY", c.step(far(-0.17, 0.29, 0.035, 0.040), 1.1, 0.2), 0.9), (0.8, 0.9, 1.0))


def worn(o, sprite, soot=None, amount=1.0):
    """`soot` says between which parts of the height it gets black, from the bottom up."""
    tall = max(v.co.z for v in o.data.vertices)
    kinds = {name: kind for kind, names in KINDS.items() for name in names}
    seed = sum(map(ord, sprite)) % 17
    for material in {slot.material for slot in o.material_slots if slot.material}:
        name = material.name.split(".")[0]
        if sprite in SHINE and name in ("orb", "orb green", "potion", "glass"):
            shine(Coat(material), sprite, tall)
        if sprite == "PINS" and name in IRIS:
            iris(Coat(material), tall)
        elif sprite not in ("SOUL", "PINV", "MEGA", "PINS", "CEYE") and name in GLASS:
            dirty_glass(Coat(material), seed)
        if name not in kinds:
            continue
        kind = kinds[name]
        rust, corners, ground, streaks, edges, scratches, cracks = (x * amount for x in AMOUNTS[kind])
        c = Coat(material)
        # cloth soaks up the dirt, so it climbs higher
        low = c.step(c.high, (0.60 if kind == "cloth" else 0.30) * tall, 0.0)
        if rust:
            dark, light = RUST if kind != "noble" else TARNISH
            # more of it near the ground
            field = c.math("ADD", c.noise(6.5, 10, at=seed), c.math("MULTIPLY", low, 0.10))
            edge = 0.68 - 0.20 * rust
            c.layer(c.math("MULTIPLY", c.step(field, edge, edge + 0.025), 0.92), dark)
            c.layer(c.all(c.step(field, edge + 0.025, edge + 0.09), c.step(c.noise(30, 5), 0.35, 0.60), 0.85), light)
        if name in ("bark", "brown rock", "gray rock"):
            # scales on the bark, long flakes on the rocks; light in the middle, and here and there a dark gap
            is_bark = name == "bark"
            bent = c.node("MixRGB", 0.05, c.place, c.node("TexNoise", c.place, None, 18.0).outputs["Color"])
            long = c.node("Mapping", bent.outputs[0], None, None, (1, 1, 0.75 if is_bark else 0.28))
            cells = c.node("TexVoronoi", long.outputs[0], None, 62.0 if is_bark else 34.0, feature="DISTANCE_TO_EDGE").outputs["Distance"]
            base = c.skin.inputs["Base Color"].links[0].from_socket
            light = c.node("MixRGB", 1.0, base, (1.8, 1.6, 1.45, 1), blend_type="MULTIPLY").outputs[0]
            mix = c.node("MixRGB", c.all(c.step(cells, 0.12, 0.45), c.step(c.noise(24, 4, at=seed), 0.40, 0.62), 0.9), base, light)
            c.links.new(mix.outputs[0], c.skin.inputs["Base Color"])
            c.layer(c.all(c.step(cells, 0.14, 0.0), c.step(c.noise(13, 5, at=seed + 1), 0.40, 0.62), 0.55), GRIME)
        if name in ("burnt bark", "heartwood", "post"):
            # grain and furrows along the trunk
            for scale, dark in ((22, 0.75), (60, 0.5)):
                c.layer(c.math("MULTIPLY", c.step(c.noise(scale, 5, (1, 1, 0.10), at=scale), 0.52, 0.64), dark), GRIME)
            c.layer(c.math("MULTIPLY", c.step(c.noise(34, 5, (1, 1, 0.12), at=3), 0.58, 0.70), 0.45), BARE["wood"] if name != "burnt bark" else (0.20, 0.20, 0.205))
        if cracks:
            bent = c.node("MixRGB", 0.12, c.place, c.node("TexNoise", c.place, None, 7.0).outputs["Color"])
            cells = c.node("TexVoronoi", bent.outputs[0], None, 5.5, feature="DISTANCE_TO_EDGE")
            c.layer(c.all(c.step(cells.outputs["Distance"], 0.020, 0.006), c.step(c.noise(3.5, 3, at=seed), 0.46, 0.54), cracks), GRIME)
        if edges:
            # where the surface bends
            bevel = c.node("Bevel", 0.010, samples=4)
            normal = c.node("NewGeometry").outputs["Normal"]
            flat = c.node("VectorMath", bevel.outputs[0], normal, operation="DOT_PRODUCT").outputs["Value"]
            c.layer(c.all(c.step(flat, 0.985, 0.90), c.step(c.noise(16, 6, at=seed), 0.42, 0.54), edges), BARE[kind])
        if scratches:
            for turn, at in ((0.5, 1.0), (-0.9, 4.0), (1.5, 9.0)):
                line = c.math("ABSOLUTE", c.math("SUBTRACT", c.noise(26, 1, (1, 1, 0.06), (0, turn, turn * 0.6), at + seed), 0.5))
                c.layer(c.all(c.step(line, 0.011, 0.004), c.step(c.noise(6, 3, at=at + seed), 0.54, 0.60), scratches * 0.8), BARE[kind])
        if streaks:
            tone = RUST[0] if kind in ("metal", "paint") else GRIME
            c.layer(c.all(c.step(c.noise(17, 4, (1, 1, 0.045), at=seed), 0.50, 0.66), c.step(c.noise(3.2, 3, at=seed + 3), 0.38, 0.60), streaks * 0.75), tone)
        if corners:
            hidden = c.node("AmbientOcclusion", samples=6)
            hidden.inputs["Distance"].default_value = 0.055
            c.layer(c.all(c.step(hidden.outputs["AO"], 0.90, 0.45), c.step(c.noise(12, 6), 0.25, 0.60), corners * 0.9), GRIME)
            # and blotches of old dirt all over
            c.layer(c.all(c.step(c.noise(4.5, 9, at=seed + 6), 0.50, 0.72), corners * 0.60), GRIME)
        if kind == "cloth":
            stains = c.noise(5.5, 8, at=seed + 11)
            c.layer(c.math("MULTIPLY", c.step(stains, 0.50, 0.62), 0.70), MUD)
            # a stain is darkest at its rim
            c.layer(c.math("MULTIPLY", c.all(c.step(stains, 0.50, 0.525), c.step(stains, 0.56, 0.53)), 0.45), GRIME)
            c.layer(c.math("MULTIPLY", c.step(c.noise(8, 6, at=seed + 2), 0.60, 0.64), 0.75), (0.030, 0.024, 0.018))
        if kind == "skin":
            # bruises, and dried blood
            c.layer(c.math("MULTIPLY", c.step(c.noise(5, 7, at=seed + 4), 0.50, 0.66), 0.60), (0.20, 0.055, 0.060))
            c.layer(c.math("MULTIPLY", c.step(c.noise(11, 8, at=seed + 8), 0.58, 0.63), 0.80), (0.115, 0.010, 0.007))
        if ground:
            up = c.math("ADD", low, c.math("SUBTRACT", c.noise(9, 7, (1, 1, 0.5), at=seed), 0.5))
            c.layer(c.math("MULTIPLY", c.step(up, 0.62, 0.95), ground * 0.8), MUD)
        # dust on what looks up
        up = c.node("SeparateXYZ", c.node("NewGeometry").outputs["Normal"]).outputs[2]
        c.layer(c.all(c.step(up, 0.60, 0.95), c.step(c.noise(8, 6), 0.35, 0.65), 0.35 * amount), (0.20, 0.165, 0.12))
        if soot:
            burnt = c.math("ADD", c.step(c.high, soot[0] * tall, soot[1] * tall), c.math("SUBTRACT", c.noise(6, 6, (1, 1, 0.35)), 0.5))
            c.layer(c.math("MULTIPLY", c.step(burnt, 0.25, 0.85), 0.93), SOOT)
        c.skin.inputs["Roughness"].default_value = max(0.55, c.skin.inputs["Roughness"].default_value)
