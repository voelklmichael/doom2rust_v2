use crate::types::*;
use crate::src::p_map::{P_TeleportMove};
use crate::src::p_mobj::{P_MobjThinker, P_SpawnMobj};
use crate::src::s_sound::{S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn EV_Teleport(g: &mut GameState, 
    mut line: *mut line_t,
    mut side: ::core::ffi::c_int,
    mut thing: *mut mobj_t,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut m: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_uint = 0;
    let mut thinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut oldx: fixed_t = 0;
    let mut oldy: fixed_t = 0;
    let mut oldz: fixed_t = 0;
    if (*thing).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if side == 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    tag = (*line).tag as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if (*g.p_setup.sectors.offset(i as isize)).tag as ::core::ffi::c_int == tag {
            let mut ti_thinker: usize = 0;
            while ti_thinker < g.p_tick.thinkers.len() {
                thinker = g.p_tick.thinker_ptr(ti_thinker);
                ti_thinker += 1;
                if thinker.is_null() {
                    continue;
                }
                if !((*thinker).function.acp1
                    != ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> (),
                    )))
                {
                    m = thinker as *mut mobj_t;
                    if !((*m).type_0 as ::core::ffi::c_uint
                        != MT_TELEPORTMAN as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        sector = (*(*m).subsector).sector;
                        if !(sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long
                            != i as ::core::ffi::c_long)
                        {
                            oldx = (*thing).x;
                            oldy = (*thing).y;
                            oldz = (*thing).z;
                            if P_TeleportMove(g, thing, (*m).x, (*m).y) == 0 {
                                return 0 as ::core::ffi::c_int;
                            }
                            if g.doomstat.gameversion as ::core::ffi::c_uint
                                != exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                (*thing).z = (*thing).floorz;
                            }
                            if !(*thing).player.is_null() {
                                (*(*thing).player).viewz =
                                    (*thing).z + (*(*thing).player).viewheight;
                            }
                            fog = P_SpawnMobj(g, oldx, oldy, oldz, MT_TFOG);
                            S_StartSound(g, 
                                fog as *mut ::core::ffi::c_void,
                                sfx_telept as ::core::ffi::c_int,
                            );
                            an = ((*m).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
                            fog = P_SpawnMobj(g.alias(), 
                                (*m).x + 20 as fixed_t * *g.tables.finecosine.offset(an as isize),
                                (*m).y + 20 as fixed_t * g.tables.finesine[an as usize],
                                (*thing).z,
                                MT_TFOG,
                            );
                            S_StartSound(g, 
                                fog as *mut ::core::ffi::c_void,
                                sfx_telept as ::core::ffi::c_int,
                            );
                            if !(*thing).player.is_null() {
                                (*thing).reactiontime = 18 as ::core::ffi::c_int;
                            }
                            (*thing).angle = (*m).angle;
                            (*thing).momz = 0 as ::core::ffi::c_int as fixed_t;
                            (*thing).momy = (*thing).momz;
                            (*thing).momx = (*thing).momy;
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
