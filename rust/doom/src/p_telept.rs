#![forbid(unsafe_code)]
use crate::types::{LineRef, SectorRef};
use crate::types::MobjRef;
use crate::types::*;
use crate::src::p_map::{P_TeleportMove};
use crate::src::p_mobj::{P_SpawnMobj};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
pub fn EV_Teleport(g: &mut GameState, 
    line: LineRef,
    side: i32,
    thing: MobjRef,
) -> i32 {
    let mut i: i32 = 0;
    let mut tag: i32 = 0;
    let mut m: MobjRef = MobjRef::NONE;
    let mut fog: MobjRef = MobjRef::NONE;
    let mut an: u32 = 0;
    let mut thinker: MobjRef = MobjRef::NONE;
    let mut sector: SectorRef = SectorRef::NONE;
    let mut oldx: fixed_t = 0;
    let mut oldy: fixed_t = 0;
    let mut oldz: fixed_t = 0;
    if g.p_tick.mobj(thing).flags & MF_MISSILE as i32 != 0 {
        return 0;
    }
    if side == 1 {
        return 0;
    }
    tag = line.get(&g.p_setup).tag as i32;
    i = 0;
    while i < g.p_setup.numsectors {
        if g.p_setup.sectors[(i) as usize].tag as i32 == tag {
            let mut ti_thinker: usize = 0;
            while ti_thinker < g.p_tick.thinkers.len() {
                thinker = g.p_tick.thinker_mobj(ti_thinker);
                ti_thinker += 1;
                if thinker.is_none() {
                    continue;
                }
                if !thinker.is_none() {
                    m = thinker;
                    if !(g.p_tick.mobj(m).type_0
                        != MT_TELEPORTMAN as i32 as u32)
                    {
                        sector = g.p_tick.mobj(m).subsector.get(&g.p_setup).sector;
                        if !(sector.0
                            != i as i64)
                        {
                            oldx = g.p_tick.mobj(thing).x;
                            oldy = g.p_tick.mobj(thing).y;
                            oldz = g.p_tick.mobj(thing).z;
                            if P_TeleportMove(g, thing, g.p_tick.mobj(m).x, g.p_tick.mobj(m).y) == 0 {
                                return 0;
                            }
                            if g.doomstat.gameversion
                                != exe_final as i32 as u32
                            {
                                g.p_tick.mobj_mut(thing).z = g.p_tick.mobj(thing).floorz;
                            }
                            if !g.p_tick.mobj(thing).player.is_none() {
                                g.p_tick.mobj(thing).player.get_mut(&mut g.g_game).viewz =
                                    g.p_tick.mobj(thing).z + g.p_tick.mobj(thing).player.get(&g.g_game).viewheight;
                            }
                            fog = P_SpawnMobj(g, oldx, oldy, oldz, MT_TFOG);
                            S_StartSound(g, SoundOrigin::Mobj(fog),
                                sfx_telept as i32,
                            );
                            an = g.p_tick.mobj(m).angle >> ANGLETOFINESHIFT;
                            fog = { let __a0 = g.p_tick.mobj(m).x + 20 as fixed_t * g.tables.finesine[2048 + (an) as usize]; let __a1 = g.p_tick.mobj(m).y + 20 as fixed_t * g.tables.finesine[an as usize]; P_SpawnMobj(g, __a0, __a1, g.p_tick.mobj(thing).z, MT_TFOG) };
                            S_StartSound(g, SoundOrigin::Mobj(fog),
                                sfx_telept as i32,
                            );
                            if !g.p_tick.mobj(thing).player.is_none() {
                                g.p_tick.mobj_mut(thing).reactiontime = 18;
                            }
                            g.p_tick.mobj_mut(thing).angle = g.p_tick.mobj(m).angle;
                            g.p_tick.mobj_mut(thing).momz = 0 as fixed_t;
                            g.p_tick.mobj_mut(thing).momy = g.p_tick.mobj(thing).momz;
                            g.p_tick.mobj_mut(thing).momx = g.p_tick.mobj(thing).momy;
                            return 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    return 0;
}
