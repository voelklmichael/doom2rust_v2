//! Line-of-sight checks (C: p_sight.c).
use crate::p_setup::Level;
use crate::sim::Sim;
use crate::types::LineFlags;
use crate::types::{Divline, FRACBITS, Fixed, MobjRef, NF_SUBSECTOR, SegRef, SubsectorRef};

/// One line of sight from a looker's eyes to a target, narrowed by the openings it crosses.
struct SightTrace {
    /// Eye height of the looker.
    zstart: Fixed,
    /// Highest and lowest slope from the eyes that still reaches the target.
    topslope: Fixed,
    bottomslope: Fixed,
    /// From the looker to the target.
    line: Divline,
    /// Target position.
    t2x: Fixed,
    t2y: Fixed,
    /// Marks lines already checked (`validcount`).
    validcount: i32,
}

/// Which side of `node` the point is on: 0 front, 1 back, 2 on the line.
fn divline_side(x: Fixed, y: Fixed, node: Divline) -> i32 {
    if node.dx == Fixed(0) {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > Fixed(0)) as i32;
        }
        return (node.dy < Fixed(0)) as i32;
    }
    if node.dy == Fixed(0) {
        // vanilla bug, kept: compares x with the line's y
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < Fixed(0)) as i32;
        }
        return (node.dx > Fixed(0)) as i32;
    }
    let dx = x - node.x;
    let dy = y - node.y;
    let left = Fixed((node.dy >> FRACBITS) * (dx >> FRACBITS));
    let right = Fixed((dy >> FRACBITS) * (node.dx >> FRACBITS));
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

/// Fraction along `v2` at which `v1` crosses it (0 if parallel).
fn intercept_vector(v2: Divline, v1: Divline) -> Fixed {
    let den = (Fixed(v1.dy >> 8) * v2.dx) - (Fixed(v1.dx >> 8) * v2.dy);
    if den == Fixed(0) {
        return Fixed(0);
    }
    let num = (Fixed((v1.x - v2.x) >> 8) * v1.dy) + (Fixed((v2.y - v1.y) >> 8) * v1.dx);
    num / den
}

impl SightTrace {
    /// False if a line of subsector `num` blocks the sight.
    fn cross_subsector(&mut self, level: &mut Level, num: usize) -> bool {
        assert!(
            num < level.subsectors.len(),
            "P_CrossSubsector: ss {num} with numss = {}",
            level.subsectors.len()
        );
        let sub = SubsectorRef(num);
        let first = level[sub].firstline as usize;
        for i in 0..level[sub].numlines as usize {
            let seg = SegRef(first + i);
            let line = level[seg].linedef;
            if level[line].validcount == self.validcount {
                continue;
            }
            level[line].validcount = self.validcount;

            let v1 = level[level[line].v1];
            let v2 = level[level[line].v2];
            if divline_side(v1.x, v1.y, self.line) == divline_side(v2.x, v2.y, self.line) {
                continue;
            }
            let divl = Divline {
                x: v1.x,
                y: v1.y,
                dx: v2.x - v1.x,
                dy: v2.y - v1.y,
            };
            if divline_side(self.line.x, self.line.y, divl)
                == divline_side(self.t2x, self.t2y, divl)
            {
                continue;
            }
            if level[line].backsector.is_none()
                || !level[line].flags.intersects(LineFlags::TWOSIDED)
            {
                return false;
            }
            let front = &level[level[seg].frontsector];
            let back = level[seg]
                .backsector
                .expect("a seg of a two-sided line has a back sector");
            let back = &level[back];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(self.line, divl);
            if front.floorheight != back.floorheight {
                self.bottomslope = self.bottomslope.max((openbottom - self.zstart) / frac);
            }
            if front.ceilingheight != back.ceilingheight {
                self.topslope = self.topslope.min((opentop - self.zstart) / frac);
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }

    /// False if something below BSP node `bspnum` blocks the sight.
    fn cross_bsp_node(&mut self, level: &mut Level, bspnum: usize) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            let num = if bspnum == usize::MAX {
                0
            } else {
                bspnum & !NF_SUBSECTOR
            };
            return self.cross_subsector(level, num);
        }
        let bsp = level.nodes[bspnum];
        let partition = Divline {
            x: bsp.x,
            y: bsp.y,
            dx: bsp.dx,
            dy: bsp.dy,
        };
        let mut side = divline_side(self.line.x, self.line.y, partition);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(level, bsp.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, partition) {
            return true;
        }
        self.cross_bsp_node(level, bsp.children[(side ^ 1) as usize])
    }
}

/// True if `t1` can see any part of `t2`.
pub fn check_sight(g: &mut Sim, t1: MobjRef, t2: MobjRef) -> bool {
    let looker = &g.world.thinkers[t1];
    let target = &g.world.thinkers[t2];

    // The REJECT lump rules out most sector pairs.
    let s1 = g.world.level[looker.subsector].sector.0;
    let s2 = g.world.level[target.subsector].sector.0;
    let pnum = s1 * g.world.level.numsectors + s2;
    let reject = g.world.level.rejectmatrix.get(pnum >> 3);
    if reject.copied().unwrap_or(0) as i32 & (1 << (pnum & 7)) != 0 {
        return false;
    }

    g.world.level.validcount += 1;
    let zstart = looker.z + looker.height - Fixed(looker.height >> 2);
    let mut trace = SightTrace {
        zstart,
        topslope: target.z + target.height - zstart,
        bottomslope: target.z - zstart,
        line: Divline {
            x: looker.x,
            y: looker.y,
            dx: target.x - looker.x,
            dy: target.y - looker.y,
        },
        t2x: target.x,
        t2y: target.y,
        validcount: g.world.level.validcount,
    };
    let root = g.world.level.nodes.len().wrapping_sub(1);
    trace.cross_bsp_node(&mut g.world.level, root)
}
