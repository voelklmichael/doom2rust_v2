use crate::types::SpecialRef;
use crate::types::MobjRef;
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
use crate::src::r_data::{R_FlatNumForName, R_TextureNumForName};
use crate::src::r_things::{R_InitSprites};
use crate::src::s_sound::{S_Start};
use crate::src::w_wad::{W_GetNumForName, W_LumpLength, W_LumpVec};
use crate::src::z_zone::{Z_FreeTags};
use crate::src::game::{GameState};
/// Zero-initialised, 16 byte aligned memory owned by the current level (freed one level later, like
/// the arena of mobjs, since stale pointers may linger briefly).
fn level_alloc(g: &mut GameState, bytes: usize) -> *mut u8 {
    let mut v = vec![0u128; bytes / 16 + 1];
    let p = v.as_mut_ptr() as *mut u8;
    g.p_setup.level_mem.push(v);
    p
}
/// Copy of a lump in level memory (readable as the packed map structs).
unsafe fn level_lump(g: &mut GameState, lump: ::core::ffi::c_int, min: usize) -> *mut u8 {
    let d = W_LumpVec(g, lump);
    let p = level_alloc(g, d.len().max(min));
    ::core::ptr::copy_nonoverlapping(d.as_ptr(), p, d.len());
    p
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadVertexes(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ml: *mut mapvertex_t = ::core::ptr::null_mut::<mapvertex_t>();
    let mut li: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    g.p_setup.numvertexes = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapvertex_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.vertexes = (0..g.p_setup.numvertexes.max(0)).map(|_| ::core::mem::zeroed::<vertex_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    ml = data as *mut mapvertex_t;
    li = (g.p_setup.vertexes.as_ptr() as *mut vertex_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numvertexes {
        (*li).x = (((*ml).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*li).y = (((*ml).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn GetSectorAtNullAddress(g: &mut GameState) -> *mut sector_t {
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
        soundtarget: MobjRef::NONE,
        blockbox: [0; 4],
        soundorg: degenmobj_t {
            thinker: thinker_s { removed: 0, id: 0 },
            x: 0,
            y: 0,
            z: 0,
        },
        validcount: 0,
        thinglist: MobjRef::NONE,
        specialdata: SpecialRef::NONE,
        linecount: 0,
    };
    if null_sector_is_initialized == 0 {
        ::core::ptr::write_bytes((&raw mut null_sector as *mut ::core::ffi::c_void) as *mut u8, (0 as ::core::ffi::c_int) as u8, (::core::mem::size_of::<sector_t>() as size_t) as usize);
        I_GetMemoryValue(g, 
            0 as ::core::ffi::c_uint,
            &raw mut null_sector.floorheight as *mut ::core::ffi::c_void,
            4 as ::core::ffi::c_int,
        );
        I_GetMemoryValue(g, 
            4 as ::core::ffi::c_uint,
            &raw mut null_sector.ceilingheight as *mut ::core::ffi::c_void,
            4 as ::core::ffi::c_int,
        );
        null_sector_is_initialized = true_0 as boolean;
    }
    return &raw mut null_sector;
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSegs(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ml: *mut mapseg_t = ::core::ptr::null_mut::<mapseg_t>();
    let mut li: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut ldef: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut linedef: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut sidenum: ::core::ffi::c_int = 0;
    g.p_setup.numsegs = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapseg_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.segs = (0..g.p_setup.numsegs.max(0)).map(|_| ::core::mem::zeroed::<seg_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    ml = data as *mut mapseg_t;
    li = (g.p_setup.segs.as_ptr() as *mut seg_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsegs {
        (*li).v1 = VertexRef::of(&g.p_setup, (g.p_setup.vertexes.as_ptr() as *mut vertex_t).offset((*ml).v1 as isize) as *mut vertex_t);
        (*li).v2 = VertexRef::of(&g.p_setup, (g.p_setup.vertexes.as_ptr() as *mut vertex_t).offset((*ml).v2 as isize) as *mut vertex_t);
        (*li).angle = (((*ml).angle as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as angle_t;
        (*li).offset =
            (((*ml).offset as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as fixed_t;
        linedef = (*ml).linedef as ::core::ffi::c_int;
        ldef = (g.p_setup.lines.as_ptr() as *mut line_t).offset(linedef as isize) as *mut line_t;
        (*li).linedef = LineRef::of(&g.p_setup, ldef);
        side = (*ml).side as ::core::ffi::c_int;
        (*li).sidedef = SideRef::of(&g.p_setup, (g.p_setup.sides.as_ptr() as *mut side_t).offset(
            *(&raw mut (*ldef).sidenum as *mut ::core::ffi::c_short).offset(side as isize) as isize,
        ) as *mut side_t);
        (*li).frontsector = SectorRef::of(&g.p_setup, (*(g.p_setup.sides.as_ptr() as *mut side_t).offset((*ldef).sidenum[side as usize] as isize)).sector.ptr(&g.p_setup));
        if (*ldef).flags as ::core::ffi::c_int & ML_TWOSIDED != 0 {
            sidenum =
                (*ldef).sidenum[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int;
            if sidenum < 0 as ::core::ffi::c_int || sidenum >= g.p_setup.numsides {
                { let ns = GetSectorAtNullAddress(g); (*li).backsector = SectorRef::of(&g.p_setup, ns); }
            } else {
                (*li).backsector = SectorRef::of(&g.p_setup, (*(g.p_setup.sides.as_ptr() as *mut side_t).offset(sidenum as isize)).sector.ptr(&g.p_setup));
            }
        } else {
            (*li).backsector = SectorRef::of(&g.p_setup, ::core::ptr::null_mut::<sector_t>());
        }
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSubsectors(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsubsector_t = ::core::ptr::null_mut::<mapsubsector_t>();
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    g.p_setup.numsubsectors = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsubsector_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.subsectors = (0..g.p_setup.numsubsectors.max(0)).map(|_| ::core::mem::zeroed::<subsector_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    ms = data as *mut mapsubsector_t;
    ::core::ptr::write_bytes(((g.p_setup.subsectors.as_ptr() as *mut subsector_t) as *mut ::core::ffi::c_void) as *mut u8, (0 as ::core::ffi::c_int) as u8, ((g.p_setup.numsubsectors as size_t).wrapping_mul(::core::mem::size_of::<subsector_t>() as size_t)) as usize);
    ss = (g.p_setup.subsectors.as_ptr() as *mut subsector_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsubsectors {
        (*ss).numlines = (*ms).numsegs;
        (*ss).firstline = (*ms).firstseg;
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSectors(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsector_t = ::core::ptr::null_mut::<mapsector_t>();
    let mut ss: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    g.p_setup.numsectors = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsector_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.sectors = (0..g.p_setup.numsectors.max(0)).map(|_| ::core::mem::zeroed::<sector_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    ms = data as *mut mapsector_t;
    ss = (g.p_setup.sectors.as_ptr() as *mut sector_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        (*ss).floorheight = (((*ms).floorheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).ceilingheight = (((*ms).ceilingheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).floorpic = R_FlatNumForName(g, crate::src::cstr::name8(&(*ms).floorpic))
            as ::core::ffi::c_short;
        (*ss).ceilingpic = R_FlatNumForName(g, crate::src::cstr::name8(&(*ms).ceilingpic))
            as ::core::ffi::c_short;
        (*ss).lightlevel = (*ms).lightlevel;
        (*ss).special = (*ms).special;
        (*ss).tag = (*ms).tag;
        (*ss).thinglist = MobjRef::NONE;
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadNodes(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut mn: *mut mapnode_t = ::core::ptr::null_mut::<mapnode_t>();
    let mut no: *mut node_t = ::core::ptr::null_mut::<node_t>();
    g.p_setup.numnodes = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapnode_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.nodes = (0..g.p_setup.numnodes.max(0)).map(|_| ::core::mem::zeroed::<node_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    mn = data as *mut mapnode_t;
    no = (g.p_setup.nodes.as_ptr() as *mut node_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numnodes {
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
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadThings(g: &mut GameState, mut lump: ::core::ffi::c_int) {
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
    data = level_lump(g, lump, 0) as *mut byte;
    numthings = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapthing_t>() as usize)
        as ::core::ffi::c_int;
    mt = data as *mut mapthing_t;
    i = 0 as ::core::ffi::c_int;
    while i < numthings {
        spawn = true_0 as boolean;
        if g.doomstat.gamemode as ::core::ffi::c_uint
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
        P_SpawnMapThing(g, &raw mut spawnthing);
        i += 1;
        mt = mt.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadLineDefs(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut mld: *mut maplinedef_t = ::core::ptr::null_mut::<maplinedef_t>();
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut v1: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    let mut v2: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    g.p_setup.numlines = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<maplinedef_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.lines = (0..g.p_setup.numlines.max(0)).map(|_| ::core::mem::zeroed::<line_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    mld = data as *mut maplinedef_t;
    ld = (g.p_setup.lines.as_ptr() as *mut line_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numlines {
        (*ld).flags = (*mld).flags;
        (*ld).special = (*mld).special;
        (*ld).tag = (*mld).tag;
        (*ld).v1 = VertexRef::of(&g.p_setup, (g.p_setup.vertexes.as_ptr() as *mut vertex_t).offset((*mld).v1 as isize) as *mut vertex_t);
        v1 = (*ld).v1.ptr(&g.p_setup);
        (*ld).v2 = VertexRef::of(&g.p_setup, (g.p_setup.vertexes.as_ptr() as *mut vertex_t).offset((*mld).v2 as isize) as *mut vertex_t);
        v2 = (*ld).v2.ptr(&g.p_setup);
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
                SectorRef::of(&g.p_setup, (*(g.p_setup.sides.as_ptr() as *mut side_t).offset((*ld).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector.ptr(&g.p_setup));
        } else {
            (*ld).frontsector = SectorRef::of(&g.p_setup, ::core::ptr::null_mut::<sector_t>());
        }
        if (*ld).sidenum[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int)
        {
            (*ld).backsector =
                SectorRef::of(&g.p_setup, (*(g.p_setup.sides.as_ptr() as *mut side_t).offset((*ld).sidenum[1 as ::core::ffi::c_int as usize] as isize)).sector.ptr(&g.p_setup));
        } else {
            (*ld).backsector = SectorRef::of(&g.p_setup, ::core::ptr::null_mut::<sector_t>());
        }
        i += 1;
        mld = mld.offset(1);
        ld = ld.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSideDefs(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut msd: *mut mapsidedef_t = ::core::ptr::null_mut::<mapsidedef_t>();
    let mut sd: *mut side_t = ::core::ptr::null_mut::<side_t>();
    g.p_setup.numsides = (W_LumpLength(g, lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsidedef_t>() as usize)
        as ::core::ffi::c_int;
    g.p_setup.sides = (0..g.p_setup.numsides.max(0)).map(|_| ::core::mem::zeroed::<side_t>()).collect();
    data = level_lump(g, lump, 0) as *mut byte;
    msd = data as *mut mapsidedef_t;
    sd = (g.p_setup.sides.as_ptr() as *mut side_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsides {
        (*sd).textureoffset = (((*msd).textureoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).rowoffset = (((*msd).rowoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).toptexture =
            R_TextureNumForName(g, crate::src::cstr::name8(&(*msd).toptexture))
                as ::core::ffi::c_short;
        (*sd).bottomtexture =
            R_TextureNumForName(g, crate::src::cstr::name8(&(*msd).bottomtexture))
                as ::core::ffi::c_short;
        (*sd).midtexture =
            R_TextureNumForName(g, crate::src::cstr::name8(&(*msd).midtexture))
                as ::core::ffi::c_short;
        (*sd).sector = SectorRef(((*msd).sector as i64));
        i += 1;
        msd = msd.offset(1);
        sd = sd.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadBlockMap(g: &mut GameState, mut lump: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut lumplen: ::core::ffi::c_int = 0;
    lumplen = W_LumpLength(g, lump as ::core::ffi::c_uint);
    count = lumplen / 2 as ::core::ffi::c_int;
    g.p_setup.blockmaplump = level_lump(g, lump, 0) as *mut ::core::ffi::c_short;
    g.p_setup.blockmap = g.p_setup.blockmaplump.offset(4 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *g.p_setup.blockmaplump.offset(i as isize) = *g.p_setup.blockmaplump.offset(i as isize);
        i += 1;
    }
    g.p_setup.bmaporgx = ((*g.p_setup.blockmaplump.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    g.p_setup.bmaporgy = ((*g.p_setup.blockmaplump.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    g.p_setup.bmapwidth = *g.p_setup.blockmaplump.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    g.p_setup.bmapheight = *g.p_setup.blockmaplump.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    count = (::core::mem::size_of::<*mut mobj_t>() as usize)
        .wrapping_mul(g.p_setup.bmapwidth as usize)
        .wrapping_mul(g.p_setup.bmapheight as usize) as ::core::ffi::c_int;
    g.p_setup.blocklinks = vec![MobjRef::NONE; (g.p_setup.bmapwidth as usize) * (g.p_setup.bmapheight as usize)];
}
#[no_mangle]
pub unsafe extern "C" fn P_GroupLines(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut seg: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut bbox: [fixed_t; 4] = [0; 4];
    let mut block: ::core::ffi::c_int = 0;
    ss = (g.p_setup.subsectors.as_ptr() as *mut subsector_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsubsectors {
        seg = (g.p_setup.segs.as_ptr() as *mut seg_t).offset((*ss).firstline as isize) as *mut seg_t;
        (*ss).sector = SectorRef::of(&g.p_setup, (*(*seg).sidedef.ptr(&g.p_setup)).sector.ptr(&g.p_setup));
        i += 1;
        ss = ss.offset(1);
    }
    li = (g.p_setup.lines.as_ptr() as *mut line_t);
    g.p_setup.totallines = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numlines {
        g.p_setup.totallines += 1;
        (*(*li).frontsector.ptr(&g.p_setup)).linecount += 1;
        if !(*li).backsector.ptr(&g.p_setup).is_null() && (*li).backsector.ptr(&g.p_setup) != (*li).frontsector.ptr(&g.p_setup) {
            (*(*li).backsector.ptr(&g.p_setup)).linecount += 1;
            g.p_setup.totallines += 1;
        }
        i += 1;
        li = li.offset(1);
    }
    g.p_setup.sector_lines = (0..g.p_setup.numsectors).map(|_| Vec::new()).collect();
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        (*(g.p_setup.sectors.as_ptr() as *mut sector_t).offset(i as isize)).linecount = 0;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numlines {
        li = (g.p_setup.lines.as_ptr() as *mut line_t).offset(i as isize) as *mut line_t;
        if !(*li).frontsector.ptr(&g.p_setup).is_null() {
            sector = (*li).frontsector.ptr(&g.p_setup);
            g.p_setup.sector_lines[(*li).frontsector.0 as usize].push(LineRef(i as i64));
            (*sector).linecount += 1;
        }
        if !(*li).backsector.ptr(&g.p_setup).is_null() && (*li).frontsector.ptr(&g.p_setup) != (*li).backsector.ptr(&g.p_setup) {
            sector = (*li).backsector.ptr(&g.p_setup);
            g.p_setup.sector_lines[(*li).backsector.0 as usize].push(LineRef(i as i64));
            (*sector).linecount += 1;
        }
        i += 1;
    }
    sector = (g.p_setup.sectors.as_ptr() as *mut sector_t);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        M_ClearBox(&raw mut bbox as *mut fixed_t);
        j = 0 as ::core::ffi::c_int;
        while j < (*sector).linecount {
            li = g.p_setup.sector_lines[i as usize][j as usize].ptr(&g.p_setup);
            M_AddToBox(&raw mut bbox as *mut fixed_t, (*(*li).v1.ptr(&g.p_setup)).x, (*(*li).v1.ptr(&g.p_setup)).y);
            M_AddToBox(&raw mut bbox as *mut fixed_t, (*(*li).v2.ptr(&g.p_setup)).x, (*(*li).v2.ptr(&g.p_setup)).y);
            j += 1;
        }
        (*sector).soundorg.x = ((bbox[BOXRIGHT as ::core::ffi::c_int as usize]
            + bbox[BOXLEFT as ::core::ffi::c_int as usize])
            / 2 as ::core::ffi::c_int) as fixed_t;
        (*sector).soundorg.y = ((bbox[BOXTOP as ::core::ffi::c_int as usize]
            + bbox[BOXBOTTOM as ::core::ffi::c_int as usize])
            / 2 as ::core::ffi::c_int) as fixed_t;
        block = bbox[BOXTOP as ::core::ffi::c_int as usize] - g.p_setup.bmaporgy as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block >= g.p_setup.bmapheight {
            g.p_setup.bmapheight - 1 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXTOP as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXBOTTOM as ::core::ffi::c_int as usize]
            - g.p_setup.bmaporgy as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block < 0 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXBOTTOM as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXRIGHT as ::core::ffi::c_int as usize] - g.p_setup.bmaporgx as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT
            >> MAPBLOCKSHIFT;
        block = if block >= g.p_setup.bmapwidth {
            g.p_setup.bmapwidth - 1 as ::core::ffi::c_int
        } else {
            block
        };
        (*sector).blockbox[BOXRIGHT as ::core::ffi::c_int as usize] = block;
        block = bbox[BOXLEFT as ::core::ffi::c_int as usize]
            - g.p_setup.bmaporgx as ::core::ffi::c_int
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
unsafe extern "C" fn PadRejectArray(g: &mut GameState, mut array: *mut byte, mut len: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut byte_num: ::core::ffi::c_uint = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut padvalue: ::core::ffi::c_uint = 0;
    let mut rejectpad: [::core::ffi::c_uint; 4] = [
        ((g.p_setup.totallines * 4 as ::core::ffi::c_int + 3 as ::core::ffi::c_int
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
        ::std::eprint!("PadRejectArray: REJECT lump too short to pad! ({} > {})\n", len, ::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as ::core::ffi::c_int);
        if M_CheckParm(g, "-reject_pad_with_ff") != 0
        {
            padvalue = 0xff as ::core::ffi::c_uint;
        } else {
            padvalue = 0xf00 as ::core::ffi::c_uint;
        }
        ::core::ptr::write_bytes((array.offset(::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as usize as isize)
                as *mut ::core::ffi::c_void) as *mut u8, (padvalue as ::core::ffi::c_int) as u8, ((len as size_t)
                .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_uint; 4]>() as size_t)) as usize);
    }
}
unsafe extern "C" fn P_LoadReject(g: &mut GameState, mut lumpnum: ::core::ffi::c_int) {
    let mut minlength: ::core::ffi::c_int = 0;
    let mut lumplen: ::core::ffi::c_int = 0;
    minlength = (g.p_setup.numsectors * g.p_setup.numsectors + 7 as ::core::ffi::c_int) / 8 as ::core::ffi::c_int;
    lumplen = W_LumpLength(g, lumpnum as ::core::ffi::c_uint);
    if lumplen >= minlength {
        g.p_setup.rejectmatrix = level_lump(g, lumpnum, 0) as *mut byte;
    } else {
        g.p_setup.rejectmatrix = level_lump(g, lumpnum, minlength as usize) as *mut byte;
        { let __a0 = g.p_setup.rejectmatrix.offset(lumplen as isize); PadRejectArray(g, __a0, (minlength - lumplen) as ::core::ffi::c_uint); };
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SetupLevel(g: &mut GameState, 
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
    mut playermask: ::core::ffi::c_int,
    mut skill: skill_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut lumpnum: ::core::ffi::c_int = 0;
    g.g_game.wminfo.maxfrags = 0 as ::core::ffi::c_int;
    g.g_game.totalsecret = g.g_game.wminfo.maxfrags;
    g.g_game.totalitems = g.g_game.totalsecret;
    g.g_game.totalkills = g.g_game.totalitems;
    g.g_game.wminfo.partime = 180 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        g.g_game.players[i as usize].itemcount = 0 as ::core::ffi::c_int;
        g.g_game.players[i as usize].secretcount = g.g_game.players[i as usize].itemcount;
        g.g_game.players[i as usize].killcount = g.g_game.players[i as usize].secretcount;
        i += 1;
    }
    g.g_game.players[g.g_game.consoleplayer as usize].viewz = 1 as ::core::ffi::c_int as fixed_t;
    S_Start(g);
    Z_FreeTags(g, 
        PU_LEVEL as ::core::ffi::c_int,
        PU_PURGELEVEL as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
    );
    g.p_setup.prev_level_mem = ::core::mem::take(&mut g.p_setup.level_mem);
    P_InitThinkers(g);
    let lumpname_s: String = if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if map < 10 as ::core::ffi::c_int {
            ::std::format!("map0{}", map)
        } else {
            ::std::format!("map{}", map)
        }
    } else {
        ::std::format!("E{}M{}", ('0' as i32 + episode) as u8 as char, ('0' as i32 + map) as u8 as char)
    };
    lumpnum = W_GetNumForName(g, &lumpname_s);
    g.p_tick.leveltime = 0 as ::core::ffi::c_int;
    P_LoadBlockMap(g, lumpnum + ML_BLOCKMAP as ::core::ffi::c_int);
    P_LoadVertexes(g, lumpnum + ML_VERTEXES as ::core::ffi::c_int);
    P_LoadSectors(g, lumpnum + ML_SECTORS as ::core::ffi::c_int);
    P_LoadSideDefs(g, lumpnum + ML_SIDEDEFS as ::core::ffi::c_int);
    P_LoadLineDefs(g, lumpnum + ML_LINEDEFS as ::core::ffi::c_int);
    P_LoadSubsectors(g, lumpnum + ML_SSECTORS as ::core::ffi::c_int);
    P_LoadNodes(g, lumpnum + ML_NODES as ::core::ffi::c_int);
    P_LoadSegs(g, lumpnum + ML_SEGS as ::core::ffi::c_int);
    P_GroupLines(g);
    P_LoadReject(g, lumpnum + ML_REJECT as ::core::ffi::c_int);
    g.g_game.bodyqueslot = 0 as ::core::ffi::c_int;
    g.p_setup.deathmatch_p = &raw mut g.p_setup.deathmatchstarts as *mut mapthing_t;
    P_LoadThings(g, lumpnum + ML_THINGS as ::core::ffi::c_int);
    if g.g_game.deathmatch != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if g.g_game.playeringame[i as usize] != 0 {
                g.g_game.players[i as usize].mo = MobjRef::of(::core::ptr::null_mut::<mobj_t>());
                G_DeathMatchSpawnPlayer(g, i);
            }
            i += 1;
        }
    }
    g.p_mobj.iquetail = 0 as ::core::ffi::c_int;
    g.p_mobj.iquehead = g.p_mobj.iquetail;
    P_SpawnSpecials(g);
    // R_PrecacheLevel is gone: lumps are always resident (the lump store is never purged).
}
#[no_mangle]
pub unsafe extern "C" fn P_Init(g: &mut GameState) {
    P_InitSwitchList(g);
    P_InitPicAnims(g);
    { let names = g.info.sprnames; R_InitSprites(g, &names); }
}

pub struct PSetupState {
    pub level_mem: Vec<Vec<u128>>,
    pub prev_level_mem: Vec<Vec<u128>>,
    pub numvertexes: ::core::ffi::c_int,
    pub vertexes: Vec<vertex_t>,
    pub numsegs: ::core::ffi::c_int,
    pub segs: Vec<seg_t>,
    pub numsectors: ::core::ffi::c_int,
    pub sectors: Vec<sector_t>,
    /// Lines touching each sector (the transpiled `sector.lines` array).
    pub sector_lines: Vec<Vec<LineRef>>,
    pub numsubsectors: ::core::ffi::c_int,
    pub subsectors: Vec<subsector_t>,
    pub numnodes: ::core::ffi::c_int,
    pub nodes: Vec<node_t>,
    pub numlines: ::core::ffi::c_int,
    pub numsides: ::core::ffi::c_int,
    pub sides: Vec<side_t>,
    pub totallines: ::core::ffi::c_int,
    pub blockmap: *mut ::core::ffi::c_short,
    pub blockmaplump: *mut ::core::ffi::c_short,
    pub blocklinks: Vec<MobjRef>,
    pub rejectmatrix: *mut byte,
    pub deathmatchstarts: [mapthing_t; 10],
    pub deathmatch_p: *mut mapthing_t,
    pub lines: Vec<line_t>,
    pub bmapwidth: ::core::ffi::c_int,
    pub bmapheight: ::core::ffi::c_int,
    pub bmaporgx: fixed_t,
    pub bmaporgy: fixed_t,
    pub playerstarts: [mapthing_t; 4],
}
impl PSetupState {
    pub const fn new() -> Self {
        Self {
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: 0,
            bmaporgy: 0,
            playerstarts: [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 4],
            level_mem: Vec::new(),
            prev_level_mem: Vec::new(),
            numvertexes: 0,
            vertexes: Vec::new(),
            numsegs: 0,
            segs: Vec::new(),
            numsectors: 0,
            sectors: Vec::new(),
            sector_lines: Vec::new(),
            numsubsectors: 0,
            subsectors: Vec::new(),
            numnodes: 0,
            nodes: Vec::new(),
            numlines: 0,
            numsides: 0,
            sides: Vec::new(),
            totallines: 0,
            blockmap: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            blockmaplump: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            blocklinks: Vec::new(),
            rejectmatrix: ::core::ptr::null::<byte>() as *mut byte,
            deathmatchstarts: [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 10],
            deathmatch_p: ::core::ptr::null::<mapthing_t>() as *mut mapthing_t,
            lines: Vec::new(),
        }
    }
}

/// Reference to a sector by its index in `(g.p_setup.sectors.as_ptr() as *mut sector_t)` (what `*mut sector_t` fields of lines,
/// segs, ... were). Resolve with `.ptr(&g.p_setup)`.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct SectorRef(pub i64);
impl SectorRef {
    pub const NONE: SectorRef = SectorRef(i64::MIN);
    pub unsafe fn of(s: &PSetupState, p: *mut sector_t) -> SectorRef {
        if p.is_null() { SectorRef::NONE } else { SectorRef(p.offset_from(s.sectors.as_ptr()) as i64) }
    }
    pub unsafe fn ptr(self, s: &PSetupState) -> *mut sector_t {
        if self == SectorRef::NONE { ::core::ptr::null_mut() } else { (s.sectors.as_ptr() as *mut sector_t).offset(self.0 as isize) }
    }
    pub fn get(self, s: &PSetupState) -> &sector_t { &s.sectors[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut sector_t { &mut s.sectors[self.0 as usize] }
    pub fn is_none(self) -> bool { self == SectorRef::NONE }
    pub fn line(self, s: &PSetupState, i: usize) -> LineRef { s.sector_lines[self.0 as usize][i] }
}

macro_rules! geom_ref {
    ($name:ident, $ty:ty, $base:ident) => {
        /// Index of an element of `g.p_setup.$base` (replaces a `*mut` into that array).
        #[derive(Copy, Clone, PartialEq, Eq, Debug)]
        #[repr(transparent)]
        pub struct $name(pub i64);
        impl $name {
            pub const NONE: $name = $name(i64::MIN);
            pub unsafe fn of(s: &PSetupState, p: *mut $ty) -> $name {
                if p.is_null() { $name::NONE } else { $name(p.offset_from(s.$base.as_ptr()) as i64) }
            }
            pub unsafe fn ptr(self, s: &PSetupState) -> *mut $ty {
                if self == $name::NONE { ::core::ptr::null_mut() } else { (s.$base.as_ptr() as *mut $ty).offset(self.0 as isize) }
            }
        }
    };
}
geom_ref!(VertexRef, vertex_t, vertexes);
impl VertexRef {
    pub fn get(self, s: &PSetupState) -> &vertex_t { &s.vertexes[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut vertex_t { &mut s.vertexes[self.0 as usize] }
}
geom_ref!(LineRef, line_t, lines);
impl LineRef {
    pub fn get(self, s: &PSetupState) -> &line_t { &s.lines[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut line_t { &mut s.lines[self.0 as usize] }
}
geom_ref!(SideRef, side_t, sides);
impl SideRef {
    pub fn get(self, s: &PSetupState) -> &side_t { &s.sides[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut side_t { &mut s.sides[self.0 as usize] }
}
geom_ref!(SubsectorRef, subsector_t, subsectors);
geom_ref!(SegRef, seg_t, segs);
impl SegRef {
    pub fn get(self, s: &PSetupState) -> &seg_t { &s.segs[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut seg_t { &mut s.segs[self.0 as usize] }
}
impl SubsectorRef {
    pub fn get(self, s: &PSetupState) -> &subsector_t { &s.subsectors[self.0 as usize] }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut subsector_t { &mut s.subsectors[self.0 as usize] }
}

#[macro_export]
macro_rules! arr_ref {
    ($name:ident, $ty:ty, $st:ty, $field:ident) => {
        /// Index into `$field` (replaces a `*mut` into that array).
        #[derive(Copy, Clone, PartialEq, Eq, Debug)]
        #[repr(transparent)]
        pub struct $name(pub i64);
        impl $name {
            /// 0 = none, otherwise index + 1 (so zeroed structs hold no reference).
            pub const NONE: $name = $name(0);
            pub fn from_index(i: i64) -> $name { $name(i + 1) }
            pub fn index(self) -> i64 { self.0 - 1 }
            pub fn is_none(self) -> bool { self == $name::NONE }
            pub unsafe fn of(s: &$st, p: *mut $ty) -> $name {
                if p.is_null() { $name::NONE } else { $name(p.offset_from(s.$field.as_ptr()) as i64 + 1) }
            }
            pub unsafe fn ptr(self, s: &$st) -> *mut $ty {
                if self == $name::NONE { ::core::ptr::null_mut() } else { (s.$field.as_ptr() as *mut $ty).offset((self.0 - 1) as isize) }
            }
        }
    };
}
