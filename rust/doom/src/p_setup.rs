use crate::types::*;
use crate::src::g_game::{G_DeathMatchSpawnPlayer};
use crate::src::i_system::{I_GetMemoryValue};
use crate::src::m_argv::{M_CheckParm};
use crate::src::m_bbox::{M_AddToBox, M_ClearBox};
use crate::src::m_fixed::{FixedDiv};
use crate::src::p_mobj::{P_SpawnMapThing};
use crate::src::p_spec::{P_InitPicAnims, P_SpawnSpecials};
use crate::src::p_switch::{P_InitSwitchList};
use crate::src::p_tick::{P_InitThinkers};
use crate::src::r_data::{R_FlatNumForName, R_PrecacheLevel, R_TextureNumForName};
use crate::src::r_things::{R_InitSprites};
use crate::src::s_sound::{S_Start};
use crate::src::w_wad::{W_CacheLumpNum, W_GetNumForName, W_LumpLength, W_ReadLump, W_ReleaseLumpNum};
use crate::src::z_zone::{Z_FreeTags, Z_Malloc};
use crate::src::game::GAME;
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
#[no_mangle]
pub static mut bmapwidth: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut bmapheight: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut bmaporgx: fixed_t = 0;
#[no_mangle]
pub static mut bmaporgy: fixed_t = 0;
#[no_mangle]
pub static mut playerstarts: [mapthing_t; 4] = [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 4];
#[no_mangle]
pub unsafe extern "C" fn P_LoadVertexes(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ml: *mut mapvertex_t = ::core::ptr::null_mut::<mapvertex_t>();
    let mut li: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    GAME.p_setup.numvertexes = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapvertex_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.vertexes = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numvertexes as usize).wrapping_mul(::core::mem::size_of::<vertex_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut vertex_t;
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ml = data as *mut mapvertex_t;
    li = GAME.p_setup.vertexes;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numvertexes {
        (*li).x = (((*ml).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*li).y = (((*ml).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn GetSectorAtNullAddress() -> *mut sector_t {
    static mut null_sector_is_initialized: boolean = false_0 as boolean;
    static mut null_sector: sector_t = sector_t {
        floorheight: 0,
        ceilingheight: 0,
        floorpic: 0,
        ceilingpic: 0,
        lightlevel: 0,
        special: 0,
        tag: 0,
        soundtraversed: 0,
        soundtarget: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
        blockbox: [0; 4],
        soundorg: degenmobj_t {
            thinker: thinker_s {
                prev: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
                next: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
                function: actionf_t { acv: None },
            },
            x: 0,
            y: 0,
            z: 0,
        },
        validcount: 0,
        thinglist: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
        specialdata: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        linecount: 0,
        lines: ::core::ptr::null::<*mut line_s>() as *mut *mut line_s,
    };
    if null_sector_is_initialized == 0 {
        memset(
            &raw mut null_sector as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sector_t>() as size_t,
        );
        I_GetMemoryValue(&mut GAME, 
            0 as ::core::ffi::c_uint,
            &raw mut null_sector.floorheight as *mut ::core::ffi::c_void,
            4 as ::core::ffi::c_int,
        );
        I_GetMemoryValue(&mut GAME, 
            4 as ::core::ffi::c_uint,
            &raw mut null_sector.ceilingheight as *mut ::core::ffi::c_void,
            4 as ::core::ffi::c_int,
        );
        null_sector_is_initialized = true_0 as boolean;
    }
    return &raw mut null_sector;
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSegs(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ml: *mut mapseg_t = ::core::ptr::null_mut::<mapseg_t>();
    let mut li: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut ldef: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut linedef: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut sidenum: ::core::ffi::c_int = 0;
    GAME.p_setup.numsegs = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapseg_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.segs = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numsegs as usize).wrapping_mul(::core::mem::size_of::<seg_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut seg_t;
    memset(
        GAME.p_setup.segs as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (GAME.p_setup.numsegs as size_t).wrapping_mul(::core::mem::size_of::<seg_t>() as size_t),
    );
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ml = data as *mut mapseg_t;
    li = GAME.p_setup.segs;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsegs {
        (*li).v1 = GAME.p_setup.vertexes.offset((*ml).v1 as isize) as *mut vertex_t;
        (*li).v2 = GAME.p_setup.vertexes.offset((*ml).v2 as isize) as *mut vertex_t;
        (*li).angle = (((*ml).angle as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as angle_t;
        (*li).offset =
            (((*ml).offset as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as fixed_t;
        linedef = (*ml).linedef as ::core::ffi::c_int;
        ldef = GAME.p_setup.lines.offset(linedef as isize) as *mut line_t;
        (*li).linedef = ldef;
        side = (*ml).side as ::core::ffi::c_int;
        (*li).sidedef = GAME.p_setup.sides.offset(
            *(&raw mut (*ldef).sidenum as *mut ::core::ffi::c_short).offset(side as isize) as isize,
        ) as *mut side_t;
        (*li).frontsector = (*GAME.p_setup.sides.offset((*ldef).sidenum[side as usize] as isize)).sector;
        if (*ldef).flags as ::core::ffi::c_int & ML_TWOSIDED != 0 {
            sidenum =
                (*ldef).sidenum[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int;
            if sidenum < 0 as ::core::ffi::c_int || sidenum >= GAME.p_setup.numsides {
                (*li).backsector = GetSectorAtNullAddress();
            } else {
                (*li).backsector = (*GAME.p_setup.sides.offset(sidenum as isize)).sector;
            }
        } else {
            (*li).backsector = ::core::ptr::null_mut::<sector_t>();
        }
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSubsectors(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsubsector_t = ::core::ptr::null_mut::<mapsubsector_t>();
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    GAME.p_setup.numsubsectors = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsubsector_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.subsectors = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numsubsectors as usize).wrapping_mul(::core::mem::size_of::<subsector_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut subsector_t;
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ms = data as *mut mapsubsector_t;
    memset(
        GAME.p_setup.subsectors as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (GAME.p_setup.numsubsectors as size_t).wrapping_mul(::core::mem::size_of::<subsector_t>() as size_t),
    );
    ss = GAME.p_setup.subsectors;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsubsectors {
        (*ss).numlines = (*ms).numsegs;
        (*ss).firstline = (*ms).firstseg;
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSectors(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsector_t = ::core::ptr::null_mut::<mapsector_t>();
    let mut ss: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    GAME.p_setup.numsectors = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsector_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.sectors = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numsectors as usize).wrapping_mul(::core::mem::size_of::<sector_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut sector_t;
    memset(
        GAME.p_setup.sectors as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (GAME.p_setup.numsectors as size_t).wrapping_mul(::core::mem::size_of::<sector_t>() as size_t),
    );
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ms = data as *mut mapsector_t;
    ss = GAME.p_setup.sectors;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsectors {
        (*ss).floorheight = (((*ms).floorheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).ceilingheight = (((*ms).ceilingheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).floorpic = R_FlatNumForName(&mut GAME, &raw mut (*ms).floorpic as *mut ::core::ffi::c_char)
            as ::core::ffi::c_short;
        (*ss).ceilingpic = R_FlatNumForName(&mut GAME, &raw mut (*ms).ceilingpic as *mut ::core::ffi::c_char)
            as ::core::ffi::c_short;
        (*ss).lightlevel = (*ms).lightlevel;
        (*ss).special = (*ms).special;
        (*ss).tag = (*ms).tag;
        (*ss).thinglist = ::core::ptr::null_mut::<mobj_t>();
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadNodes(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut mn: *mut mapnode_t = ::core::ptr::null_mut::<mapnode_t>();
    let mut no: *mut node_t = ::core::ptr::null_mut::<node_t>();
    GAME.p_setup.numnodes = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapnode_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.nodes = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numnodes as usize).wrapping_mul(::core::mem::size_of::<node_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut node_t;
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    mn = data as *mut mapnode_t;
    no = GAME.p_setup.nodes;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numnodes {
        (*no).x = (((*mn).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*no).y = (((*mn).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*no).dx = (((*mn).dx as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*no).dy = (((*mn).dy as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        j = 0 as ::core::ffi::c_int;
        while j < 2 as ::core::ffi::c_int {
            (*no).children[j as usize] =
                (*mn).children[j as usize] as ::core::ffi::c_short as ::core::ffi::c_ushort;
            k = 0 as ::core::ffi::c_int;
            while k < 4 as ::core::ffi::c_int {
                (*no).bbox[j as usize][k as usize] = (((*mn).bbox[j as usize][k as usize]
                    as ::core::ffi::c_int)
                    << FRACBITS) as fixed_t;
                k += 1;
            }
            j += 1;
        }
        i += 1;
        no = no.offset(1);
        mn = mn.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadThings(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut mt: *mut mapthing_t = ::core::ptr::null_mut::<mapthing_t>();
    let mut spawnthing: mapthing_t = mapthing_t {
        x: 0,
        y: 0,
        angle: 0,
        type_0: 0,
        options: 0,
    };
    let mut numthings: ::core::ffi::c_int = 0;
    let mut spawn: boolean = 0;
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    numthings = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapthing_t>() as usize)
        as ::core::ffi::c_int;
    mt = data as *mut mapthing_t;
    i = 0 as ::core::ffi::c_int;
    while i < numthings {
        spawn = true_0 as boolean;
        if GAME.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut current_block_5: u64;
            match (*mt).type_0 as ::core::ffi::c_int {
                64 => {
                    current_block_5 = 8866822359449587361;
                }
                88 => {
                    current_block_5 = 8866822359449587361;
                }
                89 => {
                    current_block_5 = 10487254568932816404;
                }
                69 => {
                    current_block_5 = 2335874976616023681;
                }
                67 => {
                    current_block_5 = 13549375070572378437;
                }
                71 => {
                    current_block_5 = 11826707980157276219;
                }
                65 => {
                    current_block_5 = 10189548017381314309;
                }
                66 => {
                    current_block_5 = 2243318143352781714;
                }
                68 | 84 => {
                    current_block_5 = 15296335137412334192;
                }
                _ => {
                    current_block_5 = 2979737022853876585;
                }
            }
            match current_block_5 {
                8866822359449587361 => {
                    current_block_5 = 10487254568932816404;
                }
                _ => {}
            }
            match current_block_5 {
                10487254568932816404 => {
                    current_block_5 = 2335874976616023681;
                }
                _ => {}
            }
            match current_block_5 {
                2335874976616023681 => {
                    current_block_5 = 13549375070572378437;
                }
                _ => {}
            }
            match current_block_5 {
                13549375070572378437 => {
                    current_block_5 = 11826707980157276219;
                }
                _ => {}
            }
            match current_block_5 {
                11826707980157276219 => {
                    current_block_5 = 10189548017381314309;
                }
                _ => {}
            }
            match current_block_5 {
                10189548017381314309 => {
                    current_block_5 = 2243318143352781714;
                }
                _ => {}
            }
            match current_block_5 {
                2243318143352781714 => {
                    current_block_5 = 15296335137412334192;
                }
                _ => {}
            }
            match current_block_5 {
                15296335137412334192 => {
                    spawn = false_0 as boolean;
                }
                _ => {}
            }
        }
        if spawn == false_0 as boolean {
            break;
        }
        spawnthing.x = (*mt).x;
        spawnthing.y = (*mt).y;
        spawnthing.angle = (*mt).angle;
        spawnthing.type_0 = (*mt).type_0;
        spawnthing.options = (*mt).options;
        P_SpawnMapThing(&raw mut spawnthing);
        i += 1;
        mt = mt.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadLineDefs(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut mld: *mut maplinedef_t = ::core::ptr::null_mut::<maplinedef_t>();
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut v1: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    let mut v2: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    GAME.p_setup.numlines = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<maplinedef_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.lines = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numlines as usize).wrapping_mul(::core::mem::size_of::<line_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut line_t;
    memset(
        GAME.p_setup.lines as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (GAME.p_setup.numlines as size_t).wrapping_mul(::core::mem::size_of::<line_t>() as size_t),
    );
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    mld = data as *mut maplinedef_t;
    ld = GAME.p_setup.lines;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numlines {
        (*ld).flags = (*mld).flags;
        (*ld).special = (*mld).special;
        (*ld).tag = (*mld).tag;
        (*ld).v1 = GAME.p_setup.vertexes.offset((*mld).v1 as isize) as *mut vertex_t;
        v1 = (*ld).v1;
        (*ld).v2 = GAME.p_setup.vertexes.offset((*mld).v2 as isize) as *mut vertex_t;
        v2 = (*ld).v2;
        (*ld).dx = (*v2).x - (*v1).x;
        (*ld).dy = (*v2).y - (*v1).y;
        if (*ld).dx == 0 {
            (*ld).slopetype = ST_VERTICAL;
        } else if (*ld).dy == 0 {
            (*ld).slopetype = ST_HORIZONTAL;
        } else if FixedDiv((*ld).dy, (*ld).dx) > 0 as ::core::ffi::c_int {
            (*ld).slopetype = ST_POSITIVE;
        } else {
            (*ld).slopetype = ST_NEGATIVE;
        }
        if (*v1).x < (*v2).x {
            (*ld).bbox[BOXLEFT as ::core::ffi::c_int as usize] = (*v1).x;
            (*ld).bbox[BOXRIGHT as ::core::ffi::c_int as usize] = (*v2).x;
        } else {
            (*ld).bbox[BOXLEFT as ::core::ffi::c_int as usize] = (*v2).x;
            (*ld).bbox[BOXRIGHT as ::core::ffi::c_int as usize] = (*v1).x;
        }
        if (*v1).y < (*v2).y {
            (*ld).bbox[BOXBOTTOM as ::core::ffi::c_int as usize] = (*v1).y;
            (*ld).bbox[BOXTOP as ::core::ffi::c_int as usize] = (*v2).y;
        } else {
            (*ld).bbox[BOXBOTTOM as ::core::ffi::c_int as usize] = (*v2).y;
            (*ld).bbox[BOXTOP as ::core::ffi::c_int as usize] = (*v1).y;
        }
        (*ld).sidenum[0 as ::core::ffi::c_int as usize] =
            (*mld).sidenum[0 as ::core::ffi::c_int as usize];
        (*ld).sidenum[1 as ::core::ffi::c_int as usize] =
            (*mld).sidenum[1 as ::core::ffi::c_int as usize];
        if (*ld).sidenum[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int)
        {
            (*ld).frontsector =
                (*GAME.p_setup.sides.offset((*ld).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector;
        } else {
            (*ld).frontsector = ::core::ptr::null_mut::<sector_t>();
        }
        if (*ld).sidenum[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int)
        {
            (*ld).backsector =
                (*GAME.p_setup.sides.offset((*ld).sidenum[1 as ::core::ffi::c_int as usize] as isize)).sector;
        } else {
            (*ld).backsector = ::core::ptr::null_mut::<sector_t>();
        }
        i += 1;
        mld = mld.offset(1);
        ld = ld.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSideDefs(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut msd: *mut mapsidedef_t = ::core::ptr::null_mut::<mapsidedef_t>();
    let mut sd: *mut side_t = ::core::ptr::null_mut::<side_t>();
    GAME.p_setup.numsides = (W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsidedef_t>() as usize)
        as ::core::ffi::c_int;
    GAME.p_setup.sides = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.numsides as usize).wrapping_mul(::core::mem::size_of::<side_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut side_t;
    memset(
        GAME.p_setup.sides as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (GAME.p_setup.numsides as size_t).wrapping_mul(::core::mem::size_of::<side_t>() as size_t),
    );
    data = W_CacheLumpNum(&mut GAME, lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    msd = data as *mut mapsidedef_t;
    sd = GAME.p_setup.sides;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsides {
        (*sd).textureoffset = (((*msd).textureoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).rowoffset = (((*msd).rowoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).toptexture =
            R_TextureNumForName(&mut GAME, &raw mut (*msd).toptexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).bottomtexture =
            R_TextureNumForName(&mut GAME, &raw mut (*msd).bottomtexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).midtexture =
            R_TextureNumForName(&mut GAME, &raw mut (*msd).midtexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).sector = GAME.p_setup.sectors.offset((*msd).sector as isize) as *mut sector_t;
        i += 1;
        msd = msd.offset(1);
        sd = sd.offset(1);
    }
    W_ReleaseLumpNum(&mut GAME, lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadBlockMap(mut lump: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut lumplen: ::core::ffi::c_int = 0;
    lumplen = W_LumpLength(&mut GAME, lump as ::core::ffi::c_uint);
    count = lumplen / 2 as ::core::ffi::c_int;
    GAME.p_setup.blockmaplump =
        Z_Malloc(&mut GAME, lumplen, PU_LEVEL as ::core::ffi::c_int, NULL) as *mut ::core::ffi::c_short;
    W_ReadLump(GAME.alias(), 
        lump as ::core::ffi::c_uint,
        GAME.p_setup.blockmaplump as *mut ::core::ffi::c_void,
    );
    GAME.p_setup.blockmap = GAME.p_setup.blockmaplump.offset(4 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *GAME.p_setup.blockmaplump.offset(i as isize) = *GAME.p_setup.blockmaplump.offset(i as isize);
        i += 1;
    }
    bmaporgx = ((*GAME.p_setup.blockmaplump.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    bmaporgy = ((*GAME.p_setup.blockmaplump.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    bmapwidth = *GAME.p_setup.blockmaplump.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    bmapheight = *GAME.p_setup.blockmaplump.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    count = (::core::mem::size_of::<*mut mobj_t>() as usize)
        .wrapping_mul(bmapwidth as usize)
        .wrapping_mul(bmapheight as usize) as ::core::ffi::c_int;
    GAME.p_setup.blocklinks = Z_Malloc(&mut GAME, 
        count,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut mobj_t;
    memset(
        GAME.p_setup.blocklinks as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        count as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_GroupLines() {
    let mut linebuffer: *mut *mut line_t = ::core::ptr::null_mut::<*mut line_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut seg: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut bbox: [fixed_t; 4] = [0; 4];
    let mut block: ::core::ffi::c_int = 0;
    ss = GAME.p_setup.subsectors;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsubsectors {
        seg = GAME.p_setup.segs.offset((*ss).firstline as isize) as *mut seg_t;
        (*ss).sector = (*(*seg).sidedef).sector;
        i += 1;
        ss = ss.offset(1);
    }
    li = GAME.p_setup.lines;
    GAME.p_setup.totallines = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numlines {
        GAME.p_setup.totallines += 1;
        (*(*li).frontsector).linecount += 1;
        if !(*li).backsector.is_null() && (*li).backsector != (*li).frontsector {
            (*(*li).backsector).linecount += 1;
            GAME.p_setup.totallines += 1;
        }
        i += 1;
        li = li.offset(1);
    }
    linebuffer = Z_Malloc(GAME.alias(), 
        (GAME.p_setup.totallines as usize).wrapping_mul(::core::mem::size_of::<*mut line_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut line_t;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsectors {
        let ref mut fresh0 = (*GAME.p_setup.sectors.offset(i as isize)).lines;
        *fresh0 = linebuffer as *mut *mut line_s;
        linebuffer = linebuffer.offset((*GAME.p_setup.sectors.offset(i as isize)).linecount as isize);
        (*GAME.p_setup.sectors.offset(i as isize)).linecount = 0 as ::core::ffi::c_int;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numlines {
        li = GAME.p_setup.lines.offset(i as isize) as *mut line_t;
        if !(*li).frontsector.is_null() {
            sector = (*li).frontsector;
            let ref mut fresh1 = *(*sector).lines.offset((*sector).linecount as isize);
            *fresh1 = li as *mut line_s;
            (*sector).linecount += 1;
        }
        if !(*li).backsector.is_null() && (*li).frontsector != (*li).backsector {
            sector = (*li).backsector;
            let ref mut fresh2 = *(*sector).lines.offset((*sector).linecount as isize);
            *fresh2 = li as *mut line_s;
            (*sector).linecount += 1;
        }
        i += 1;
    }
    sector = GAME.p_setup.sectors;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsectors {
        M_ClearBox(&raw mut bbox as *mut fixed_t);
        j = 0 as ::core::ffi::c_int;
        while j < (*sector).linecount {
            li = *(*sector).lines.offset(j as isize) as *mut line_t;
            M_AddToBox(&raw mut bbox as *mut fixed_t, (*(*li).v1).x, (*(*li).v1).y);
            M_AddToBox(&raw mut bbox as *mut fixed_t, (*(*li).v2).x, (*(*li).v2).y);
            j += 1;
        }
        (*sector).soundorg.x = ((bbox[BOXRIGHT as ::core::ffi::c_int as usize]
            + bbox[BOXLEFT as ::core::ffi::c_int as usize])
            / 2 as ::core::ffi::c_int) as fixed_t;
        (*sector).soundorg.y = ((bbox[BOXTOP as ::core::ffi::c_int as usize]
            + bbox[BOXBOTTOM as ::core::ffi::c_int as usize])
            / 2 as ::core::ffi::c_int) as fixed_t;
        block = bbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block >= bmapheight {
            bmapheight - 1 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXTOP as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXBOTTOM as ::core::ffi::c_int as usize]
            - bmaporgy as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block < 0 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXBOTTOM as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block >= bmapwidth {
            bmapwidth - 1 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXRIGHT as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXLEFT as ::core::ffi::c_int as usize]
            - bmaporgx as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block < 0 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXLEFT as ::core::ffi::c_int as usize] = block;
        i += 1;
        sector = sector.offset(1);
    }
}
unsafe extern "C" fn PadRejectArray(mut array: *mut byte, mut len: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut byte_num: ::core::ffi::c_uint = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut padvalue: ::core::ffi::c_uint = 0;
    let mut rejectpad: [::core::ffi::c_uint; 4] = [
        ((GAME.p_setup.totallines * 4 as ::core::ffi::c_int + 3 as ::core::ffi::c_int
            & !(3 as ::core::ffi::c_int))
            + 24 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_int as ::core::ffi::c_uint,
        50 as ::core::ffi::c_int as ::core::ffi::c_uint,
        0x1d4a11 as ::core::ffi::c_int as ::core::ffi::c_uint,
    ];
    dest = array;
    i = 0 as ::core::ffi::c_uint;
    while i < len && (i as usize) < ::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as usize {
        byte_num = i.wrapping_rem(4 as ::core::ffi::c_uint);
        *dest = (rejectpad[i.wrapping_div(4 as ::core::ffi::c_uint) as usize]
            >> byte_num.wrapping_mul(8 as ::core::ffi::c_uint)
            & 0xff as ::core::ffi::c_uint) as byte;
        dest = dest.offset(1);
        i = i.wrapping_add(1);
    }
    if len as usize > ::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as usize {
        fprintf(
            stderr,
            b"PadRejectArray: REJECT lump too short to pad! (%i > %i)\n\0" as *const u8
                as *const ::core::ffi::c_char,
            len,
            ::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as ::core::ffi::c_int,
        );
        if M_CheckParm(&mut GAME, 
            b"-reject_pad_with_ff\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        ) != 0
        {
            padvalue = 0xff as ::core::ffi::c_uint;
        } else {
            padvalue = 0xf00 as ::core::ffi::c_uint;
        }
        memset(
            array.offset(::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as usize as isize)
                as *mut ::core::ffi::c_void,
            padvalue as ::core::ffi::c_int,
            (len as size_t)
                .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as size_t),
        );
    }
}
unsafe extern "C" fn P_LoadReject(mut lumpnum: ::core::ffi::c_int) {
    let mut minlength: ::core::ffi::c_int = 0;
    let mut lumplen: ::core::ffi::c_int = 0;
    minlength = (GAME.p_setup.numsectors * GAME.p_setup.numsectors + 7 as ::core::ffi::c_int) / 8 as ::core::ffi::c_int;
    lumplen = W_LumpLength(&mut GAME, lumpnum as ::core::ffi::c_uint);
    if lumplen >= minlength {
        GAME.p_setup.rejectmatrix = W_CacheLumpNum(&mut GAME, lumpnum, PU_LEVEL as ::core::ffi::c_int) as *mut byte;
    } else {
        GAME.p_setup.rejectmatrix = Z_Malloc(GAME.alias(), 
            minlength,
            PU_LEVEL as ::core::ffi::c_int,
            &raw mut GAME.p_setup.rejectmatrix as *mut ::core::ffi::c_void,
        ) as *mut byte;
        W_ReadLump(GAME.alias(), 
            lumpnum as ::core::ffi::c_uint,
            GAME.p_setup.rejectmatrix as *mut ::core::ffi::c_void,
        );
        PadRejectArray(
            GAME.p_setup.rejectmatrix.offset(lumplen as isize),
            (minlength - lumplen) as ::core::ffi::c_uint,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SetupLevel(
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
    mut playermask: ::core::ffi::c_int,
    mut skill: skill_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut lumpname: [::core::ffi::c_char; 9] = [0; 9];
    let mut lumpnum: ::core::ffi::c_int = 0;
    GAME.g_game.wminfo.maxfrags = 0 as ::core::ffi::c_int;
    GAME.g_game.totalsecret = GAME.g_game.wminfo.maxfrags;
    GAME.g_game.totalitems = GAME.g_game.totalsecret;
    GAME.g_game.totalkills = GAME.g_game.totalitems;
    GAME.g_game.wminfo.partime = 180 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        GAME.g_game.players[i as usize].itemcount = 0 as ::core::ffi::c_int;
        GAME.g_game.players[i as usize].secretcount = GAME.g_game.players[i as usize].itemcount;
        GAME.g_game.players[i as usize].killcount = GAME.g_game.players[i as usize].secretcount;
        i += 1;
    }
    GAME.g_game.players[GAME.g_game.consoleplayer as usize].viewz = 1 as ::core::ffi::c_int as fixed_t;
    S_Start(&mut GAME);
    Z_FreeTags(&mut GAME, 
        PU_LEVEL as ::core::ffi::c_int,
        PU_PURGELEVEL as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
    );
    P_InitThinkers();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if map < 10 as ::core::ffi::c_int {
            snprintf(
                &raw mut lumpname as *mut ::core::ffi::c_char,
                9 as size_t,
                b"map0%i\0" as *const u8 as *const ::core::ffi::c_char,
                map,
            );
        } else {
            snprintf(
                &raw mut lumpname as *mut ::core::ffi::c_char,
                9 as size_t,
                b"map%i\0" as *const u8 as *const ::core::ffi::c_char,
                map,
            );
        }
    } else {
        lumpname[0 as ::core::ffi::c_int as usize] = 'E' as i32 as ::core::ffi::c_char;
        lumpname[1 as ::core::ffi::c_int as usize] = ('0' as i32 + episode) as ::core::ffi::c_char;
        lumpname[2 as ::core::ffi::c_int as usize] = 'M' as i32 as ::core::ffi::c_char;
        lumpname[3 as ::core::ffi::c_int as usize] = ('0' as i32 + map) as ::core::ffi::c_char;
        lumpname[4 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
    }
    lumpnum = W_GetNumForName(&mut GAME, &raw mut lumpname as *mut ::core::ffi::c_char);
    GAME.p_tick.leveltime = 0 as ::core::ffi::c_int;
    P_LoadBlockMap(lumpnum + ML_BLOCKMAP as ::core::ffi::c_int);
    P_LoadVertexes(lumpnum + ML_VERTEXES as ::core::ffi::c_int);
    P_LoadSectors(lumpnum + ML_SECTORS as ::core::ffi::c_int);
    P_LoadSideDefs(lumpnum + ML_SIDEDEFS as ::core::ffi::c_int);
    P_LoadLineDefs(lumpnum + ML_LINEDEFS as ::core::ffi::c_int);
    P_LoadSubsectors(lumpnum + ML_SSECTORS as ::core::ffi::c_int);
    P_LoadNodes(lumpnum + ML_NODES as ::core::ffi::c_int);
    P_LoadSegs(lumpnum + ML_SEGS as ::core::ffi::c_int);
    P_GroupLines();
    P_LoadReject(lumpnum + ML_REJECT as ::core::ffi::c_int);
    GAME.g_game.bodyqueslot = 0 as ::core::ffi::c_int;
    GAME.p_setup.deathmatch_p = &raw mut GAME.p_setup.deathmatchstarts as *mut mapthing_t;
    P_LoadThings(lumpnum + ML_THINGS as ::core::ffi::c_int);
    if GAME.g_game.deathmatch != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if GAME.g_game.playeringame[i as usize] != 0 {
                GAME.g_game.players[i as usize].mo = ::core::ptr::null_mut::<mobj_t>();
                G_DeathMatchSpawnPlayer(i);
            }
            i += 1;
        }
    }
    GAME.p_mobj.iquetail = 0 as ::core::ffi::c_int;
    GAME.p_mobj.iquehead = GAME.p_mobj.iquetail;
    P_SpawnSpecials(&mut GAME);
    if GAME.g_game.precache != 0 {
        R_PrecacheLevel(&mut GAME);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_Init() {
    P_InitSwitchList(&mut GAME);
    P_InitPicAnims(&mut GAME);
    R_InitSprites(GAME.alias(), &raw mut GAME.info.sprnames as *mut *mut ::core::ffi::c_char);
}

pub struct PSetupState {
    pub numvertexes: ::core::ffi::c_int,
    pub vertexes: *mut vertex_t,
    pub numsegs: ::core::ffi::c_int,
    pub segs: *mut seg_t,
    pub numsectors: ::core::ffi::c_int,
    pub sectors: *mut sector_t,
    pub numsubsectors: ::core::ffi::c_int,
    pub subsectors: *mut subsector_t,
    pub numnodes: ::core::ffi::c_int,
    pub nodes: *mut node_t,
    pub numlines: ::core::ffi::c_int,
    pub numsides: ::core::ffi::c_int,
    pub sides: *mut side_t,
    pub totallines: ::core::ffi::c_int,
    pub blockmap: *mut ::core::ffi::c_short,
    pub blockmaplump: *mut ::core::ffi::c_short,
    pub blocklinks: *mut *mut mobj_t,
    pub rejectmatrix: *mut byte,
    pub deathmatchstarts: [mapthing_t; 10],
    pub deathmatch_p: *mut mapthing_t,
    pub lines: *mut line_t,
}
impl PSetupState {
    pub const fn new() -> Self {
        Self {
            numvertexes: 0,
            vertexes: ::core::ptr::null::<vertex_t>() as *mut vertex_t,
            numsegs: 0,
            segs: ::core::ptr::null::<seg_t>() as *mut seg_t,
            numsectors: 0,
            sectors: ::core::ptr::null::<sector_t>() as *mut sector_t,
            numsubsectors: 0,
            subsectors: ::core::ptr::null::<subsector_t>() as *mut subsector_t,
            numnodes: 0,
            nodes: ::core::ptr::null::<node_t>() as *mut node_t,
            numlines: 0,
            numsides: 0,
            sides: ::core::ptr::null::<side_t>() as *mut side_t,
            totallines: 0,
            blockmap: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            blockmaplump: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            blocklinks: ::core::ptr::null::<*mut mobj_t>() as *mut *mut mobj_t,
            rejectmatrix: ::core::ptr::null::<byte>() as *mut byte,
            deathmatchstarts: [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 10],
            deathmatch_p: ::core::ptr::null::<mapthing_t>() as *mut mapthing_t,
            lines: ::core::ptr::null::<line_t>() as *mut line_t,
        }
    }
}
