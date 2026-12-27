"""Hands made from the realistic hand of Blender's human base meshes: bones, a glove, and poses."""

import bpy, bmesh, math
from mathutils import Vector as V, Matrix as M
import shapes

# joints in mm: thumb at +x, palm at +y, fingers down
JOINTS = {
    "index": ((36, -92), (45, -139), (51, -163), (55, -187)),
    "middle": ((13, -97), (15, -147), (18, -175), (19, -203)),
    "ring": ((-10, -94), (-12, -141), (-12, -167), (-12, -192)),
    "pinky": ((-31, -88), (-44, -126), (-48.5, -145), (-52, -165)),
    "thumb": ((27, -27), (54, -60), (73, -86), (91, -111)),
}
WRIST = (2, -2)
FILE = None  # the bundle with the hand
_mesh = None


def base():
    """The hand of the bundle, in millimetres."""
    global _mesh
    if _mesh and _mesh.name in bpy.data.meshes:
        return _mesh
    with bpy.data.libraries.load(FILE) as (a, b):
        b.objects = ["Hand  - Realistic"]
    o = b.objects[0]
    bpy.context.scene.collection.objects.link(o)
    o.location = (0, 0, 0)
    o.modifiers[0].levels = 1
    m = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    m.transform(M.Scale(1000, 4))
    m.materials.clear()
    bpy.data.objects.remove(o)
    m.use_fake_user = True
    _mesh = m
    return m


def middle(m, x, z):
    """How deep the middle of the hand is there."""
    r = 9
    y = [v.co.y for v in m.vertices if (v.co.x - x) ** 2 + (v.co.z - z) ** 2 < r * r]
    return (min(y) + max(y)) / 2


def lengthen(me, arm):
    """A bare arm goes on from the hand without a seam."""
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.z > 69], context="VERTS")
    c = V((2, -6, 0))
    side = (29.5, 23.5)  # half the width and depth of the wrist
    follows = {}
    for edge in bm.edges:
        if edge.is_boundary:
            loop = edge.link_loops[0]
            follows[loop.link_loop_next.vert] = loop.vert
    ring = [next(iter(follows))]
    while follows[ring[-1]] != ring[0]:
        ring.append(follows[ring[-1]])
    points = [((v.co.x - c.x) / side[0], (v.co.y - c.y) / side[1]) for v in ring]
    turn = sum(x * v - y * u for (x, y), (u, v) in zip(points, points[1:]))
    even = [math.copysign(2 * math.pi, turn) * i / len(ring) for i in range(len(ring))]
    off = [math.atan2(y, x) - e for (x, y), e in zip(points, even)]
    start = math.atan2(sum(map(math.sin, off)), sum(map(math.cos, off)))
    round_ = [(math.cos(start + e), math.sin(start + e)) for e in even]
    top, steps = [v.co.z for v in ring], 24
    for i in range(1, steps + 1):
        # a strong forearm: much thicker than the wrist, and rounder; the grooves of the wrist end soon
        t = min(i / steps * arm / 210, 1)
        t = t * t * (3 - 2 * t)
        smooth = 1 - 0.7**i
        new = []
        for p, q, z in zip(points, round_, top):
            x, y = (p[k] + (q[k] - p[k]) * smooth for k in (0, 1))
            new.append(bm.verts.new((c.x + x * side[0] * (1 + 0.62 * t), c.y + y * side[1] * (1 + 0.85 * t), z + arm * i / steps)))
        for k in range(len(ring)):
            bm.faces.new((ring[k - 1], ring[k], new[k], new[k - 1]))
        ring = new
    bm.to_mesh(me)
    bm.free()


def hand(
    where,
    fingers,
    palm,
    curl,
    thumb,
    spread=None,
    left=False,
    scale=0.0052,
    mat="leather",
    elbow=None,
    thick=1.6,
    arm=300,
    cuff=True,
):
    """`where` the middle of the palm is, `fingers` where the back of the hand points to, `palm` where the palm looks to.
    curl: finger -> angles of its three joints; thumb: (forward, across the palm, joint 2, joint 3)."""
    src = base()
    me = src.copy()
    if mat == "skin":
        lengthen(me, arm)
        arm = 0
    o = bpy.data.objects.new("hand", me)
    sc = bpy.context.scene
    sc.collection.objects.link(o)
    ar = bpy.data.armatures.new("a")
    rig = bpy.data.objects.new("rig", ar)
    sc.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    E = ar.edit_bones

    def P(q):
        return V((q[0], middle(src, *q), q[1]))

    w = P(WRIST)
    pb = E.new("palm")
    pb.head = w
    pb.tail = w.lerp(P(JOINTS["middle"][0]), 0.35)
    f = E.new("arm")
    f.head = w
    f.tail = (2, -6, 76)
    f.parent = pb
    for n, js in JOINTS.items():
        p = [P(q) for q in js]
        if n != "thumb":
            b = E.new(n + "0")
            b.head = w.lerp(p[0], 0.25)
            b.tail = p[0]
            b.parent = pb
            par = b
        else:
            par = pb
        for i in range(3):
            b = E.new(f"{n}{i + 1}")
            b.head = p[i]
            b.tail = p[i + 1]
            b.parent = par
            par = b
            b.align_roll((0, -1, 0) if n != "thumb" else (0.75, -0.62, 0.35))
    pb.align_roll((0, -1, 0))
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    rig.select_set(True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.parent_set(type="ARMATURE_AUTO")
    R = math.radians
    spread = spread or {}
    for n, a in curl.items():
        for i in range(3):
            b = rig.pose.bones[f"{n}{i + 1}"]
            b.rotation_mode = "XYZ"
            b.rotation_euler = (-R(a[i]), 0, R(spread.get(n, 0)) if i == 0 else 0)
    b = rig.pose.bones["thumb1"]
    b.rotation_mode = "XYZ"
    b.rotation_euler = (-R(thumb[0]), R(thumb[4]) if len(thumb) > 4 else 0, R(thumb[1]))
    for i in (2, 3):
        b = rig.pose.bones[f"thumb{i}"]
        b.rotation_mode = "XYZ"
        b.rotation_euler = (-R(thumb[i]), 0, 0)
    c = o.modifiers.new("k", "CORRECTIVE_SMOOTH")
    c.factor = 0.5
    c.iterations = 8
    c.use_only_smooth = False
    c.rest_source = "ORCO"
    s = o.modifiers.new("s", "SUBSURF")
    s.levels = s.render_levels = 2
    if mat != "skin":
        d = o.modifiers.new("d", "DISPLACE")
        d.strength = thick * 2
        d.mid_level = 0.5
    me.materials.append(shapes.MAT[mat])
    for p in me.polygons:
        p.use_smooth = True
    # hand space -> world: -z fingers, +y palm
    z = -V(fingers).normalized()
    y = V(palm)
    y = (y - z * y.dot(z)).normalized()
    x = y.cross(z)
    if left:
        x = -x
    rot = M((x, y, z)).transposed().to_4x4()
    c0 = V((0, 10, -62))
    rig.matrix_world = M.Translation(V(where)) @ rot @ M.Scale(scale, 4) @ M.Translation(-c0)
    if elbow:  # where the arm comes from
        b = rig.pose.bones["arm"]
        B = b.bone.matrix_local.to_3x3()
        d = (rot.to_3x3().inverted() @ V(elbow)).normalized()
        up = V(b.bone.tail_local - b.bone.head_local).normalized()
        b.rotation_mode = "QUATERNION"
        b.rotation_quaternion = (B.inverted() @ up.rotation_difference(d).to_matrix() @ B).to_quaternion()

    def on_arm(a):
        a.parent = rig
        a.vertex_groups.new(name="arm").add(range(len(a.data.vertices)), 1, "REPLACE")
        a.modifiers.new("a", "ARMATURE").object = rig

    parts = [rig, o]
    if arm:  # the bare arm out of the glove, or on from the hand
        S = []
        n = 64
        m = 30
        r0 = 0.94 if mat != "skin" else 1.0
        for i in range(m):
            t = i / (m - 1)
            zz = 60 + t * arm
            k = t**0.8
            S.append(
                [
                    ((2 + (29.5 + k * 17) * r0 * math.cos(a)), -6 + (23.5 + k * 20) * r0 * math.sin(a), zz)
                    for a in [2 * math.pi * q / n for q in range(n)]
                ]
            )
        a = shapes.loft(S, "skin")
        parts.append(a)
        on_arm(a)
        if cuff and mat != "skin":
            S = []
            C = [
                (38, 1.06),
                (44, 1.13),
                (50, 1.10),
                (56, 1.15),
                (66, 1.10),
                (74, 1.13),
                (82, 1.12),
                (86, 1.17),
                (91, 1.18),
                (93, 1.13),
                (90, 1.02),
            ]
            for zz, q in C:
                S.append(
                    [
                        (
                            2 + 30.5 * q * (1 + 0.018 * math.sin(5 * a_ + zz * 0.2)) * math.cos(a_),
                            -6 + 24.5 * q * (1 + 0.018 * math.sin(4 * a_ - zz * 0.15)) * math.sin(a_),
                            zz + 1.6 * math.sin(3 * a_),
                        )
                        for a_ in [2 * math.pi * q_ / n for q_ in range(n)]
                    ]
                )
            a = shapes.loft(S, mat, 0, False)
            on_arm(a)
            parts.append(a)
            u = a.modifiers.new("s", "SUBSURF")
            u.levels = u.render_levels = 2
    return parts


FIST = {"index": (80, 95, 60), "middle": (82, 98, 62), "ring": (84, 98, 62), "pinky": (86, 96, 60)}
