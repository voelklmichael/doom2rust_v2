use crate::types::MobjRef;
use crate::types::*;
use crate::src::p_map::{P_TeleportMove};
use crate::src::p_mobj::{P_SpawnMobj};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn EV_Teleport(g: &mut GameState, 
    mut line: *mut line_t,
    mut side: ::core::ffi::c_int,
    thing: MobjRef,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut m: MobjRef = MobjRef::NONE;
    let mut fog: MobjRef = MobjRef::NONE;
    let mut an: ::core::ffi::c_uint = 0;
    let mut thinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut oldx: fixed_t = 0;
    let mut oldy: fixed_t = 0;
    let mut oldz: fixed_t = 0;
    if g.p_tick.mobj(thing).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if side == 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    tag = (*line).tag as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if (*g.p_setup.sectors.as_mut_ptr().offset(i as isize)).tag as ::core::ffi::c_int == tag {
            let mut ti_thinker: usize = 0;
            while ti_thinker < g.p_tick.thinkers.len() {
                thinker = g.p_tick.thinker_ptr(ti_thinker);
                ti_thinker += 1;
                if thinker.is_null() {
                    continue;
                }
                if !thinker.is_null() {
                    m = MobjRef::of(thinker as *mut mobj_t);
                    if !(g.p_tick.mobj(m).type_0 as ::core::ffi::c_uint
                        != MT_TELEPORTMAN as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        sector = (*g.p_tick.mobj(m).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup);
                        if !(sector.offset_from(g.p_setup.sectors.as_mut_ptr()) as ::core::ffi::c_long
                            != i as ::core::ffi::c_long)
                        {
                            oldx = g.p_tick.mobj(thing).x;
                            oldy = g.p_tick.mobj(thing).y;
                            oldz = g.p_tick.mobj(thing).z;
                            if P_TeleportMove(g, thing, g.p_tick.mobj(m).x, g.p_tick.mobj(m).y) == 0 {
                                return 0 as ::core::ffi::c_int;
                            }
                            if g.doomstat.gameversion as ::core::ffi::c_uint
                                != exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                g.p_tick.mobj_mut(thing).z = g.p_tick.mobj(thing).floorz;
                            }
                            if !g.p_tick.mobj(thing).player.ptr(&g.g_game).is_null() {
                                (*g.p_tick.mobj(thing).player.ptr(&g.g_game)).viewz =
                                    g.p_tick.mobj(thing).z + (*g.p_tick.mobj(thing).player.ptr(&g.g_game)).viewheight;
                            }
                            fog = P_SpawnMobj(g, oldx, oldy, oldz, MT_TFOG);
                            S_StartSound(g, SoundOrigin::Mobj(fog),
                                sfx_telept as ::core::ffi::c_int,
                            );
                            an = (g.p_tick.mobj(m).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
                            fog = { let __a0 = g.p_tick.mobj(m).x + 20 as fixed_t * *g.tables.finecosine.offset(an as isize); let __a1 = g.p_tick.mobj(m).y + 20 as fixed_t * g.tables.finesine[an as usize]; P_SpawnMobj(g, __a0, __a1, g.p_tick.mobj(thing).z, MT_TFOG) };
                            S_StartSound(g, SoundOrigin::Mobj(fog),
                                sfx_telept as ::core::ffi::c_int,
                            );
                            if !g.p_tick.mobj(thing).player.ptr(&g.g_game).is_null() {
                                g.p_tick.mobj_mut(thing).reactiontime = 18 as ::core::ffi::c_int;
                            }
                            g.p_tick.mobj_mut(thing).angle = g.p_tick.mobj(m).angle;
                            g.p_tick.mobj_mut(thing).momz = 0 as ::core::ffi::c_int as fixed_t;
                            g.p_tick.mobj_mut(thing).momy = g.p_tick.mobj(thing).momz;
                            g.p_tick.mobj_mut(thing).momx = g.p_tick.mobj(thing).momy;
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
