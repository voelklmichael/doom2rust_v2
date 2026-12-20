use crate::types::*;
extern "C" {
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut gameversion: GameVersion_t;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut numsectors: ::core::ffi::c_int;
    static mut sectors: *mut sector_t;
    static mut thinkercap: thinker_t;
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_MobjThinker(mobj: *mut mobj_t);
    fn P_TeleportMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
}
#[no_mangle]
pub unsafe extern "C" fn EV_Teleport(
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
    while i < numsectors {
        if (*sectors.offset(i as isize)).tag as ::core::ffi::c_int == tag {
            thinker = thinkercap.next as *mut thinker_t;
            thinker = thinkercap.next as *mut thinker_t;
            while thinker != &raw mut thinkercap {
                if !((*thinker).function.acp1
                    != ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(*mut mobj_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> (),
                    )))
                {
                    m = thinker as *mut mobj_t;
                    if !((*m).type_0 as ::core::ffi::c_uint
                        != MT_TELEPORTMAN as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        sector = (*(*m).subsector).sector;
                        if !(sector.offset_from(sectors) as ::core::ffi::c_long
                            != i as ::core::ffi::c_long)
                        {
                            oldx = (*thing).x;
                            oldy = (*thing).y;
                            oldz = (*thing).z;
                            if P_TeleportMove(thing, (*m).x, (*m).y) == 0 {
                                return 0 as ::core::ffi::c_int;
                            }
                            if gameversion as ::core::ffi::c_uint
                                != exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                (*thing).z = (*thing).floorz;
                            }
                            if !(*thing).player.is_null() {
                                (*(*thing).player).viewz =
                                    (*thing).z + (*(*thing).player).viewheight;
                            }
                            fog = P_SpawnMobj(oldx, oldy, oldz, MT_TFOG);
                            S_StartSound(
                                fog as *mut ::core::ffi::c_void,
                                sfx_telept as ::core::ffi::c_int,
                            );
                            an = ((*m).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
                            fog = P_SpawnMobj(
                                (*m).x + 20 as fixed_t * *finecosine.offset(an as isize),
                                (*m).y + 20 as fixed_t * finesine[an as usize],
                                (*thing).z,
                                MT_TFOG,
                            );
                            S_StartSound(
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
                thinker = (*thinker).next as *mut thinker_t;
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
