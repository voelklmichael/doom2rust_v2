"""Shapes, materials and light for the pictures of the weapons.

The eye is at the origin and looks along +Y, Z is up.
"""

import bpy, bmesh, math
from mathutils import Vector as V, Matrix as M, Euler

pi = math.pi


def finish(o, mat, bevel=0, smooth=True, seg=3):
    o.data.materials.append(MAT[mat])
    if bevel:
        b = o.modifiers.new("b", "BEVEL")
        b.width = bevel
        b.segments = seg
        b.limit_method = "ANGLE"
        b.angle_limit = 0.6
        b.harden_normals = True
    if smooth:
        for p in o.data.polygons:
            p.use_smooth = True
        o.data.use_auto_smooth = True
        o.data.auto_smooth_angle = 0.7
    return o


def mesh(name, verts, faces):
    m = bpy.data.meshes.new(name)
    m.from_pydata(verts, [], faces)
    m.validate()
    bm = bmesh.new()
    bm.from_mesh(m)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(m)
    bm.free()
    o = bpy.data.objects.new(name, m)
    bpy.context.scene.collection.objects.link(o)
    return o


def loft(sections, mat, bevel=0, cap=True):
    """sections: lists of points with the same length, one after another"""
    n = len(sections[0])
    v = [p for s in sections for p in s]
    f = []
    for i in range(len(sections) - 1):
        for k in range(n):
            f.append((i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k))
    if cap:
        f += [tuple(range(n)), tuple(range(len(v) - n, len(v)))]
    return finish(mesh("loft", v, f), mat, bevel)


def ring(c, rx, rz, y, n=64, p=2.0, lift=0):
    out = []
    for k in range(n):
        t = 2 * pi * k / n
        s, co = math.sin(t), math.cos(t)
        e = 2 / p
        x = math.copysign(abs(co) ** e, co) * rx
        z = math.copysign(abs(s) ** e, s) * rz
        out.append((c[0] + x, y, c[1] + z + (lift if s > 0 else 0) * abs(s)))
    return out


def lathe(c, prof, mat, n=96, bevel=0, p=2.0, sq=1.0):
    return loft([ring(c, r, r * sq, y, n, p) for y, r in prof], mat, bevel)


def box(c, s, mat, bevel=0.01, rot=(0, 0, 0), taper=1.0):
    x, y, z = [a / 2 for a in s]
    v = [
        (sx * x * (taper if sy > 0 else 1), sy * y, sz * z * (taper if sy > 0 else 1))
        for sx in (-1, 1)
        for sy in (-1, 1)
        for sz in (-1, 1)
    ]
    o = mesh("box", v, [(0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5)])
    o.location = c
    o.rotation_euler = [math.radians(a) for a in rot]
    return finish(o, mat, bevel)


def tube(points, r, mat, n=16):
    cu = bpy.data.curves.new("t", "CURVE")
    cu.dimensions = "3D"
    cu.bevel_depth = r
    cu.bevel_resolution = 6
    s = cu.splines.new("NURBS")
    s.points.add(len(points) - 1)
    for q, p in zip(s.points, points):
        q.co = (*p, 1)
    s.use_endpoint_u = True
    s.order_u = 3
    cu.use_fill_caps = True
    o = bpy.data.objects.new("t", cu)
    bpy.context.scene.collection.objects.link(o)
    cu.materials.append(MAT[mat])
    return o


def torus(c, R, r, mat, axis="Y", arc=None):
    bpy.ops.mesh.primitive_torus_add(
        location=c,
        major_radius=R,
        minor_radius=r,
        major_segments=96,
        minor_segments=16,
        rotation=(pi / 2, 0, 0) if axis == "Y" else (0, 0, 0),
    )
    return finish(bpy.context.object, mat)


def cut(o, cutter):
    b = o.modifiers.new("c", "BOOLEAN")
    b.object = cutter
    b.solver = "EXACT"
    cutter.hide_render = True
    cutter.hide_viewport = True
    # before the bevel
    while o.modifiers[0] != b:
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.modifier_move_up(modifier=b.name)


GROUPS = {}


class group:
    """Everything made inside moves together; `inside` another group it moves with that one too."""

    def __init__(s, name, inside=None):
        s.name, s.inside = name, inside

    def __enter__(s):
        e = s.e = bpy.data.objects.new("group " + s.name, None)
        bpy.context.scene.collection.objects.link(e)
        s.before = set(bpy.data.objects)
        if s.inside:
            e.parent = GROUPS[s.inside]
        GROUPS[s.name] = e

    def __exit__(s, *_):
        for o in set(bpy.data.objects) - s.before:
            if o.parent is None:
                o.parent = s.e


def freeze():
    """Finished meshes in place of modifiers and bones, so that only places change from picture to picture."""
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    done = []
    for o in list(bpy.data.objects):
        if o.type in ("MESH", "CURVE") and (o.modifiers or o.type == "CURVE") and not o.hide_render:
            done.append((o, bpy.data.meshes.new_from_object(o.evaluated_get(dg), depsgraph=dg), o.matrix_world.copy()))
    for o, m, w in done:
        parent = o.parent
        while parent and parent.type == "ARMATURE":
            parent = parent.parent
        n = bpy.data.objects.new(o.name + " done", m)
        bpy.context.scene.collection.objects.link(n)
        n.parent = parent
        n.matrix_basis = (parent.matrix_world.inverted() if parent else M()) @ w
        bpy.data.objects.remove(o)


def pose(moves):
    """group -> (offset, turn in degrees, the point it turns around)"""
    for n, e in GROUPS.items():
        d, t, p = (tuple(moves.get(n, ())) + ((0, 0, 0),) * 3)[:3] if n in moves else ((0, 0, 0),) * 3
        e.matrix_basis = (
            M.Translation(V(d) + V(p)) @ Euler([math.radians(a) for a in t]).to_matrix().to_4x4() @ M.Translation(-V(p))
        )


# --- materials
MAT = {}


def material(
    name,
    color,
    metal,
    rough,
    bump=0,
    scale=30,
    wear=0,
    dirt=0.35,
    emit=0,
    stretch=(1, 1, 1),
    wearcolor=(0.55, 0.55, 0.56),
    detail=6,
):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    N = t.nodes
    L = t.links
    b = N["Principled BSDF"]
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rough
    tc = N.new("ShaderNodeTexCoord")
    mp = N.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = stretch
    L.new(tc.outputs["Object"], mp.inputs["Vector"])
    no = N.new("ShaderNodeTexNoise")
    no.inputs["Scale"].default_value = scale
    no.inputs["Detail"].default_value = detail
    no.inputs["Roughness"].default_value = 0.65
    L.new(mp.outputs[0], no.inputs["Vector"])
    big = N.new("ShaderNodeTexNoise")
    big.inputs["Scale"].default_value = 5
    big.inputs["Detail"].default_value = 5
    # the hands are in millimetres: without the scale nothing of this would be seen on them
    L.new(mp.outputs[0] if name in ("skin", "leather") else tc.outputs["Object"], big.inputs["Vector"])

    def ramp(src, a, b_, ca, cb):
        r = N.new("ShaderNodeValToRGB")
        r.color_ramp.elements[0].position = a
        r.color_ramp.elements[1].position = b_
        r.color_ramp.elements[0].color = (*ca, 1)
        r.color_ramp.elements[1].color = (*cb, 1)
        L.new(src, r.inputs[0])
        return r

    c = (
        ramp(no.outputs["Fac"], 0.40, 0.62, [x * (1 - dirt) for x in color], color)
        if name == "wood"
        else ramp(big.outputs["Fac"], 0.35, 0.68, [x * (1 - dirt) for x in color], color)
    )
    col = c.outputs[0]
    if wear:
        g = N.new("ShaderNodeNewGeometry")
        r = ramp(g.outputs["Pointiness"], 0.53, 0.60, (0, 0, 0), (1, 1, 1))
        mu = N.new("ShaderNodeMath")
        mu.operation = "MULTIPLY"
        L.new(r.outputs[0], mu.inputs[0])
        r2 = ramp(no.outputs["Fac"], 0.40, 0.58, (0, 0, 0), (wear,) * 3)
        L.new(r2.outputs[0], mu.inputs[1])
        mix = N.new("ShaderNodeMixRGB")
        L.new(mu.outputs[0], mix.inputs[0])
        L.new(col, mix.inputs[1])
        mix.inputs[2].default_value = (*wearcolor, 1)
        col = mix.outputs[0]
    # grime where surfaces meet
    ao = N.new("ShaderNodeAmbientOcclusion")
    ao.inputs["Distance"].default_value = 0.06
    ao.samples = 6
    rr = ramp(ao.outputs["AO"], 0.25, 0.85, (0.22, 0.20, 0.18), (1, 1, 1))
    mm = N.new("ShaderNodeMixRGB")
    mm.blend_type = "MULTIPLY"
    mm.inputs[0].default_value = 1
    L.new(col, mm.inputs[1])
    L.new(rr.outputs[0], mm.inputs[2])
    L.new(mm.outputs[0], b.inputs["Base Color"])
    ro = N.new("ShaderNodeMapRange")
    ro.inputs[3].default_value = max(rough - 0.12, 0.04)
    ro.inputs[4].default_value = rough + 0.16
    L.new(no.outputs["Fac"], ro.inputs[0])
    L.new(ro.outputs[0], b.inputs["Roughness"])
    if bump:
        bu = N.new("ShaderNodeBump")
        bu.inputs["Strength"].default_value = bump
        bu.inputs["Distance"].default_value = 0.01
        L.new(no.outputs["Fac"], bu.inputs["Height"])
        L.new(bu.outputs[0], b.inputs["Normal"])
    if emit:
        b.inputs["Emission Color"].default_value = (*color, 1)
        b.inputs["Emission Strength"].default_value = emit
    MAT[name] = m


def hairs(m):
    """Short dark hairs along the bare arm, but not on the hand."""
    t = m.node_tree
    N, L = t.nodes, t.links

    def node(kind, inputs=(), **settings):
        n = N.new("ShaderNode" + kind)
        for key, value in settings.items():
            setattr(n, key, value)
        for key, value in inputs:
            if isinstance(value, bpy.types.NodeSocket):
                L.new(value, n.inputs[key])
            else:
                n.inputs[key].default_value = value
        return n.outputs[0]

    where = N.new("ShaderNodeTexCoord").outputs["Object"]  # millimetres, the arm goes along z
    waves = node("TexNoise", [("Vector", where), ("Scale", 0.045), ("Detail", 1)])
    lean = node("VectorMath", [(0, (28, 28, 0)), ("Scale", waves)], operation="SCALE")
    lean = node("VectorMath", [(0, where), (1, lean)], operation="ADD")
    thin = node("Mapping", [("Vector", lean), ("Scale", (1.5, 1.5, 0.16))])
    strand = node("TexNoise", [("Vector", thin), ("Scale", 1), ("Detail", 3), ("Roughness", 0.6)])
    strand = node("MapRange", [("Value", strand), (1, 0.54), (2, 0.72), (3, 0), (4, 1)])
    height = node("SeparateXYZ", [("Vector", where)])
    height = N[-1].outputs["Z"]
    there = node("MapRange", [("Value", height), (1, 45), (2, 130), (3, 0), (4, 0.55)])
    amount = node("Math", [(0, strand), (1, there)], operation="MULTIPLY")
    b = N["Principled BSDF"]
    skin = b.inputs["Base Color"].links[0].from_socket
    mix = node("MixRGB", [(0, amount), (1, skin), (2, (0.10, 0.035, 0.012, 1))])
    L.new(mix, b.inputs["Base Color"])
    bump = b.inputs["Normal"].links[0].from_node
    raised = node("Bump", [("Strength", 0.25), ("Distance", 0.01), ("Height", amount), ("Normal", bump.outputs[0])])
    L.new(raised, b.inputs["Normal"])


def materials():
    material("chrome", (0.62, 0.63, 0.66), 1, 0.17, 0.04, 60, dirt=0.30, stretch=(1, 0.15, 1))
    material("steel", (0.30, 0.31, 0.33), 1, 0.30, 0.08, 70, wear=0.8, dirt=0.4)
    material("gunmetal", (0.105, 0.110, 0.122), 1, 0.30, 0.06, 80, wear=0.6, dirt=0.4, stretch=(1, 0.3, 1))
    material(
        "tubesteel",
        (0.045, 0.047, 0.052),
        1,
        0.34,
        0.05,
        80,
        wear=0.35,
        dirt=0.35,
        stretch=(1, 0.3, 1),
        wearcolor=(0.30, 0.31, 0.33),
    )
    material("blued", (0.060, 0.066, 0.082), 1, 0.24, 0.04, 90, wear=0.6, dirt=0.4, stretch=(1, 0.2, 1))
    material("black", (0.018, 0.018, 0.020), 0, 0.42, 0.25, 120, wear=0.25, wearcolor=(0.10, 0.10, 0.10))
    material("rubber", (0.012, 0.012, 0.012), 0, 0.62, 0.5, 160)
    material("bronze", (0.46, 0.31, 0.20), 1, 0.34, 0.10, 60, wear=0.5, wearcolor=(0.85, 0.66, 0.48), dirt=0.45)
    material("olive", (0.075, 0.090, 0.045), 0.3, 0.48, 0.15, 60, wear=0.8, dirt=0.4)
    material("wood", (0.17, 0.058, 0.019), 0, 0.30, 0.10, 55, dirt=0.80, stretch=(1, 0.05, 1))
    material("barrel", (0.040, 0.043, 0.052), 1, 0.24, 0, 60, dirt=0.15, stretch=(1, 0.01, 1))
    h = (0.0052,) * 3  # hands are in millimetres
    material(
        "leather",
        (0.120, 0.052, 0.024),
        0,
        0.46,
        0.65,
        38,
        dirt=0.5,
        wear=0.6,
        wearcolor=(0.30, 0.15, 0.065),
        detail=9,
        stretch=h,
    )
    material("skin", (0.74, 0.33, 0.135), 0, 0.42, 0.35, 45, dirt=0.45, stretch=h, detail=9)
    hairs(MAT["skin"])
    material("white", (0.56, 0.565, 0.58), 0.15, 0.36, 0.06, 60, dirt=0.45, wear=0.6, wearcolor=(0.10, 0.10, 0.10))
    material("shell", (0.42, 0.015, 0.010), 0, 0.32, 0.10, 40, dirt=0.3)
    material("red", (0.8, 0.02, 0.01), 0, 0.3, emit=1.2)
    material("cyan", (0.1, 0.75, 1), 0, 0.3, emit=5)
    material("dark", (0.004, 0.004, 0.004), 0, 0.7)
    material("brass", (0.72, 0.45, 0.14), 1, 0.25, 0.05)


def bolt(c, r, mat="steel", d=(0, -1, 0)):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=6, radius=r, depth=r * 1.1, location=c, rotation=V(d).to_track_quat("Z", "Y").to_euler()
    )
    return finish(bpy.context.object, mat, r * 0.18)


# --- the picture
def gpu(sc):
    p = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA"):
        try:
            p.compute_device_type = kind
            p.get_devices()
        except TypeError:
            continue
        d = [x for x in p.devices if x.type == kind]
        if d:
            for x in p.devices:
                x.use = x.type == kind
            sc.cycles.device = "GPU"
            print("GPU", kind, [x.name for x in d])
            break
    sc.cycles.use_denoising = True
    sc.cycles.denoiser = "OPENIMAGEDENOISE"
    sc.render.use_persistent_data = True


def stage(samples):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples = samples
    sc.cycles.max_bounces = 5
    gpu(sc)
    sc.render.film_transparent = True
    sc.render.resolution_x = 960
    sc.render.resolution_y = 720
    sc.render.use_border = True
    sc.render.use_crop_to_border = False
    sc.render.border_min_x = 0.1
    sc.render.border_max_x = 0.9
    sc.render.border_min_y = 0.15
    sc.render.border_max_y = 0.62
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Filmic"
    sc.view_settings.look = "Medium High Contrast"
    c = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    sc.collection.objects.link(c)
    sc.camera = c
    c.rotation_euler = (pi / 2, 0, 0)
    c.data.angle = 2 * math.atan(0.6)
    c.data.shift_y = -0.06
    c.data.clip_start = 0.01
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    t = w.node_tree
    bg = t.nodes["Background"]
    tc = t.nodes.new("ShaderNodeTexCoord")
    no = t.nodes.new("ShaderNodeTexNoise")
    no.inputs["Scale"].default_value = 2.2
    no.inputs["Detail"].default_value = 3
    r = t.nodes.new("ShaderNodeValToRGB")
    r.color_ramp.elements[0].position = 0.40
    r.color_ramp.elements[0].color = (0.02, 0.02, 0.025, 1)
    r.color_ramp.elements[1].position = 0.70
    r.color_ramp.elements[1].color = (0.55, 0.52, 0.48, 1)
    t.links.new(tc.outputs["Generated"], no.inputs["Vector"])
    t.links.new(no.outputs["Fac"], r.inputs[0])
    t.links.new(r.outputs[0], bg.inputs[0])
    bg.inputs[1].default_value = 0.45
    for loc, power, size, col in (
        ((-0.9, 1.2, 1.7), 26, (0.5, 2.2), (1, 0.95, 0.88)),
        ((1.3, 2.6, 1.2), 17, (0.35, 2.6), (0.80, 0.88, 1)),
        ((0, 5.6, 1.4), 34, (2.2, 0.5), (1, 0.86, 0.70)),
        ((0, -0.6, 0.9), 4, (1.2, 0.4), (1, 1, 1)),
    ):
        l = bpy.data.objects.new("l", bpy.data.lights.new("l", "AREA"))
        l.data.shape = "RECTANGLE"
        l.data.size, l.data.size_y = size
        l.data.energy = power
        l.data.color = col
        sc.collection.objects.link(l)
        l.matrix_world = (
            M.Translation(V(loc)) @ (V((0, 2.4, -0.5)) - V(loc)).to_track_quat("-Z", "Y").to_matrix().to_4x4()
        )
