use crate::types::*;
extern "C" {
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn Z_FreeTags(lowtag: ::core::ffi::c_int, hightag: ::core::ffi::c_int);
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
    fn M_CheckParm(check: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    fn M_ClearBox(box_0: *mut fixed_t);
    fn M_AddToBox(box_0: *mut fixed_t, x: fixed_t, y: fixed_t);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn G_DeathMatchSpawnPlayer(playernum: ::core::ffi::c_int);
    fn I_GetMemoryValue(
        offset: ::core::ffi::c_uint,
        value: *mut ::core::ffi::c_void,
        size: ::core::ffi::c_int,
    ) -> boolean;
    fn W_GetNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn W_LumpLength(lump: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    fn W_ReadLump(lump: ::core::ffi::c_uint, dest: *mut ::core::ffi::c_void);
    fn W_CacheLumpNum(
        lump: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_ReleaseLumpNum(lump: ::core::ffi::c_int);
    static mut sprnames: [*mut ::core::ffi::c_char; 0];
    fn P_SpawnMapThing(mthing: *mut mapthing_t);
    fn R_PrecacheLevel();
    fn R_FlatNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn R_TextureNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn R_InitSprites(namelist: *mut *mut ::core::ffi::c_char);
    fn P_InitThinkers();
    static mut iquehead: ::core::ffi::c_int;
    static mut iquetail: ::core::ffi::c_int;
    fn P_InitPicAnims();
    fn P_SpawnSpecials();
    fn P_InitSwitchList();
    fn S_Start();
    static mut gamemode: GameMode_t;
    static mut deathmatch: ::core::ffi::c_int;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut totalkills: ::core::ffi::c_int;
    static mut totalitems: ::core::ffi::c_int;
    static mut totalsecret: ::core::ffi::c_int;
    static mut leveltime: ::core::ffi::c_int;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
    static mut wminfo: wbstartstruct_t;
    static mut precache: boolean;
    static mut bodyqueslot: ::core::ffi::c_int;
}
#[no_mangle]
pub static mut numvertexes: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut vertexes: *mut vertex_t = ::core::ptr::null::<vertex_t>() as *mut vertex_t;
#[no_mangle]
pub static mut numsegs: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut segs: *mut seg_t = ::core::ptr::null::<seg_t>() as *mut seg_t;
#[no_mangle]
pub static mut numsectors: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut sectors: *mut sector_t = ::core::ptr::null::<sector_t>() as *mut sector_t;
#[no_mangle]
pub static mut numsubsectors: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut subsectors: *mut subsector_t =
    ::core::ptr::null::<subsector_t>() as *mut subsector_t;
#[no_mangle]
pub static mut numnodes: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut nodes: *mut node_t = ::core::ptr::null::<node_t>() as *mut node_t;
#[no_mangle]
pub static mut numlines: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut lines: *mut line_t = ::core::ptr::null::<line_t>() as *mut line_t;
#[no_mangle]
pub static mut numsides: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut sides: *mut side_t = ::core::ptr::null::<side_t>() as *mut side_t;
static mut totallines: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut bmapwidth: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut bmapheight: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut blockmap: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub static mut blockmaplump: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub static mut bmaporgx: fixed_t = 0;
#[no_mangle]
pub static mut bmaporgy: fixed_t = 0;
#[no_mangle]
pub static mut blocklinks: *mut *mut mobj_t =
    ::core::ptr::null::<*mut mobj_t>() as *mut *mut mobj_t;
#[no_mangle]
pub static mut rejectmatrix: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
#[no_mangle]
pub static mut deathmatchstarts: [mapthing_t; 10] = [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 10];
#[no_mangle]
pub static mut deathmatch_p: *mut mapthing_t = ::core::ptr::null::<mapthing_t>() as *mut mapthing_t;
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
    numvertexes = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapvertex_t>() as usize)
        as ::core::ffi::c_int;
    vertexes = Z_Malloc(
        (numvertexes as usize).wrapping_mul(::core::mem::size_of::<vertex_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut vertex_t;
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ml = data as *mut mapvertex_t;
    li = vertexes;
    i = 0 as ::core::ffi::c_int;
    while i < numvertexes {
        (*li).x = (((*ml).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*li).y = (((*ml).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
    W_ReleaseLumpNum(lump);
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
        I_GetMemoryValue(
            0 as ::core::ffi::c_uint,
            &raw mut null_sector.floorheight as *mut ::core::ffi::c_void,
            4 as ::core::ffi::c_int,
        );
        I_GetMemoryValue(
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
    numsegs = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapseg_t>() as usize)
        as ::core::ffi::c_int;
    segs = Z_Malloc(
        (numsegs as usize).wrapping_mul(::core::mem::size_of::<seg_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut seg_t;
    memset(
        segs as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (numsegs as size_t).wrapping_mul(::core::mem::size_of::<seg_t>() as size_t),
    );
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ml = data as *mut mapseg_t;
    li = segs;
    i = 0 as ::core::ffi::c_int;
    while i < numsegs {
        (*li).v1 = vertexes.offset((*ml).v1 as isize) as *mut vertex_t;
        (*li).v2 = vertexes.offset((*ml).v2 as isize) as *mut vertex_t;
        (*li).angle = (((*ml).angle as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as angle_t;
        (*li).offset =
            (((*ml).offset as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as fixed_t;
        linedef = (*ml).linedef as ::core::ffi::c_int;
        ldef = lines.offset(linedef as isize) as *mut line_t;
        (*li).linedef = ldef;
        side = (*ml).side as ::core::ffi::c_int;
        (*li).sidedef = sides.offset(
            *(&raw mut (*ldef).sidenum as *mut ::core::ffi::c_short).offset(side as isize) as isize,
        ) as *mut side_t;
        (*li).frontsector = (*sides.offset((*ldef).sidenum[side as usize] as isize)).sector;
        if (*ldef).flags as ::core::ffi::c_int & ML_TWOSIDED != 0 {
            sidenum =
                (*ldef).sidenum[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int;
            if sidenum < 0 as ::core::ffi::c_int || sidenum >= numsides {
                (*li).backsector = GetSectorAtNullAddress();
            } else {
                (*li).backsector = (*sides.offset(sidenum as isize)).sector;
            }
        } else {
            (*li).backsector = ::core::ptr::null_mut::<sector_t>();
        }
        i += 1;
        li = li.offset(1);
        ml = ml.offset(1);
    }
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSubsectors(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsubsector_t = ::core::ptr::null_mut::<mapsubsector_t>();
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    numsubsectors = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsubsector_t>() as usize)
        as ::core::ffi::c_int;
    subsectors = Z_Malloc(
        (numsubsectors as usize).wrapping_mul(::core::mem::size_of::<subsector_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut subsector_t;
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ms = data as *mut mapsubsector_t;
    memset(
        subsectors as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (numsubsectors as size_t).wrapping_mul(::core::mem::size_of::<subsector_t>() as size_t),
    );
    ss = subsectors;
    i = 0 as ::core::ffi::c_int;
    while i < numsubsectors {
        (*ss).numlines = (*ms).numsegs;
        (*ss).firstline = (*ms).firstseg;
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSectors(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ms: *mut mapsector_t = ::core::ptr::null_mut::<mapsector_t>();
    let mut ss: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    numsectors = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsector_t>() as usize)
        as ::core::ffi::c_int;
    sectors = Z_Malloc(
        (numsectors as usize).wrapping_mul(::core::mem::size_of::<sector_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut sector_t;
    memset(
        sectors as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (numsectors as size_t).wrapping_mul(::core::mem::size_of::<sector_t>() as size_t),
    );
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    ms = data as *mut mapsector_t;
    ss = sectors;
    i = 0 as ::core::ffi::c_int;
    while i < numsectors {
        (*ss).floorheight = (((*ms).floorheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).ceilingheight = (((*ms).ceilingheight as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*ss).floorpic = R_FlatNumForName(&raw mut (*ms).floorpic as *mut ::core::ffi::c_char)
            as ::core::ffi::c_short;
        (*ss).ceilingpic = R_FlatNumForName(&raw mut (*ms).ceilingpic as *mut ::core::ffi::c_char)
            as ::core::ffi::c_short;
        (*ss).lightlevel = (*ms).lightlevel;
        (*ss).special = (*ms).special;
        (*ss).tag = (*ms).tag;
        (*ss).thinglist = ::core::ptr::null_mut::<mobj_t>();
        i += 1;
        ss = ss.offset(1);
        ms = ms.offset(1);
    }
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadNodes(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut mn: *mut mapnode_t = ::core::ptr::null_mut::<mapnode_t>();
    let mut no: *mut node_t = ::core::ptr::null_mut::<node_t>();
    numnodes = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapnode_t>() as usize)
        as ::core::ffi::c_int;
    nodes = Z_Malloc(
        (numnodes as usize).wrapping_mul(::core::mem::size_of::<node_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut node_t;
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    mn = data as *mut mapnode_t;
    no = nodes;
    i = 0 as ::core::ffi::c_int;
    while i < numnodes {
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
    W_ReleaseLumpNum(lump);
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
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    numthings = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapthing_t>() as usize)
        as ::core::ffi::c_int;
    mt = data as *mut mapthing_t;
    i = 0 as ::core::ffi::c_int;
    while i < numthings {
        spawn = true_0 as boolean;
        if gamemode as ::core::ffi::c_uint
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
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadLineDefs(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut mld: *mut maplinedef_t = ::core::ptr::null_mut::<maplinedef_t>();
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut v1: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    let mut v2: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    numlines = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<maplinedef_t>() as usize)
        as ::core::ffi::c_int;
    lines = Z_Malloc(
        (numlines as usize).wrapping_mul(::core::mem::size_of::<line_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut line_t;
    memset(
        lines as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (numlines as size_t).wrapping_mul(::core::mem::size_of::<line_t>() as size_t),
    );
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    mld = data as *mut maplinedef_t;
    ld = lines;
    i = 0 as ::core::ffi::c_int;
    while i < numlines {
        (*ld).flags = (*mld).flags;
        (*ld).special = (*mld).special;
        (*ld).tag = (*mld).tag;
        (*ld).v1 = vertexes.offset((*mld).v1 as isize) as *mut vertex_t;
        v1 = (*ld).v1;
        (*ld).v2 = vertexes.offset((*mld).v2 as isize) as *mut vertex_t;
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
                (*sides.offset((*ld).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector;
        } else {
            (*ld).frontsector = ::core::ptr::null_mut::<sector_t>();
        }
        if (*ld).sidenum[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != -(1 as ::core::ffi::c_int)
        {
            (*ld).backsector =
                (*sides.offset((*ld).sidenum[1 as ::core::ffi::c_int as usize] as isize)).sector;
        } else {
            (*ld).backsector = ::core::ptr::null_mut::<sector_t>();
        }
        i += 1;
        mld = mld.offset(1);
        ld = ld.offset(1);
    }
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadSideDefs(mut lump: ::core::ffi::c_int) {
    let mut data: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut i: ::core::ffi::c_int = 0;
    let mut msd: *mut mapsidedef_t = ::core::ptr::null_mut::<mapsidedef_t>();
    let mut sd: *mut side_t = ::core::ptr::null_mut::<side_t>();
    numsides = (W_LumpLength(lump as ::core::ffi::c_uint) as usize)
        .wrapping_div(::core::mem::size_of::<mapsidedef_t>() as usize)
        as ::core::ffi::c_int;
    sides = Z_Malloc(
        (numsides as usize).wrapping_mul(::core::mem::size_of::<side_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut side_t;
    memset(
        sides as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (numsides as size_t).wrapping_mul(::core::mem::size_of::<side_t>() as size_t),
    );
    data = W_CacheLumpNum(lump, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    msd = data as *mut mapsidedef_t;
    sd = sides;
    i = 0 as ::core::ffi::c_int;
    while i < numsides {
        (*sd).textureoffset = (((*msd).textureoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).rowoffset = (((*msd).rowoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sd).toptexture =
            R_TextureNumForName(&raw mut (*msd).toptexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).bottomtexture =
            R_TextureNumForName(&raw mut (*msd).bottomtexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).midtexture =
            R_TextureNumForName(&raw mut (*msd).midtexture as *mut ::core::ffi::c_char)
                as ::core::ffi::c_short;
        (*sd).sector = sectors.offset((*msd).sector as isize) as *mut sector_t;
        i += 1;
        msd = msd.offset(1);
        sd = sd.offset(1);
    }
    W_ReleaseLumpNum(lump);
}
#[no_mangle]
pub unsafe extern "C" fn P_LoadBlockMap(mut lump: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut lumplen: ::core::ffi::c_int = 0;
    lumplen = W_LumpLength(lump as ::core::ffi::c_uint);
    count = lumplen / 2 as ::core::ffi::c_int;
    blockmaplump =
        Z_Malloc(lumplen, PU_LEVEL as ::core::ffi::c_int, NULL) as *mut ::core::ffi::c_short;
    W_ReadLump(
        lump as ::core::ffi::c_uint,
        blockmaplump as *mut ::core::ffi::c_void,
    );
    blockmap = blockmaplump.offset(4 as ::core::ffi::c_int as isize);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *blockmaplump.offset(i as isize) = *blockmaplump.offset(i as isize);
        i += 1;
    }
    bmaporgx = ((*blockmaplump.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    bmaporgy = ((*blockmaplump.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
        << FRACBITS) as fixed_t;
    bmapwidth = *blockmaplump.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    bmapheight = *blockmaplump.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int;
    count = (::core::mem::size_of::<*mut mobj_t>() as usize)
        .wrapping_mul(bmapwidth as usize)
        .wrapping_mul(bmapheight as usize) as ::core::ffi::c_int;
    blocklinks = Z_Malloc(
        count,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut mobj_t;
    memset(
        blocklinks as *mut ::core::ffi::c_void,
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
    ss = subsectors;
    i = 0 as ::core::ffi::c_int;
    while i < numsubsectors {
        seg = segs.offset((*ss).firstline as isize) as *mut seg_t;
        (*ss).sector = (*(*seg).sidedef).sector;
        i += 1;
        ss = ss.offset(1);
    }
    li = lines;
    totallines = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < numlines {
        totallines += 1;
        (*(*li).frontsector).linecount += 1;
        if !(*li).backsector.is_null() && (*li).backsector != (*li).frontsector {
            (*(*li).backsector).linecount += 1;
            totallines += 1;
        }
        i += 1;
        li = li.offset(1);
    }
    linebuffer = Z_Malloc(
        (totallines as usize).wrapping_mul(::core::mem::size_of::<*mut line_t>() as usize)
            as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut line_t;
    i = 0 as ::core::ffi::c_int;
    while i < numsectors {
        let ref mut fresh0 = (*sectors.offset(i as isize)).lines;
        *fresh0 = linebuffer as *mut *mut line_s;
        linebuffer = linebuffer.offset((*sectors.offset(i as isize)).linecount as isize);
        (*sectors.offset(i as isize)).linecount = 0 as ::core::ffi::c_int;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < numlines {
        li = lines.offset(i as isize) as *mut line_t;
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
    sector = sectors;
    i = 0 as ::core::ffi::c_int;
    while i < numsectors {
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
        ((totallines * 4 as ::core::ffi::c_int + 3 as ::core::ffi::c_int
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
        if M_CheckParm(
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
    minlength = (numsectors * numsectors + 7 as ::core::ffi::c_int) / 8 as ::core::ffi::c_int;
    lumplen = W_LumpLength(lumpnum as ::core::ffi::c_uint);
    if lumplen >= minlength {
        rejectmatrix = W_CacheLumpNum(lumpnum, PU_LEVEL as ::core::ffi::c_int) as *mut byte;
    } else {
        rejectmatrix = Z_Malloc(
            minlength,
            PU_LEVEL as ::core::ffi::c_int,
            &raw mut rejectmatrix as *mut ::core::ffi::c_void,
        ) as *mut byte;
        W_ReadLump(
            lumpnum as ::core::ffi::c_uint,
            rejectmatrix as *mut ::core::ffi::c_void,
        );
        PadRejectArray(
            rejectmatrix.offset(lumplen as isize),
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
    wminfo.maxfrags = 0 as ::core::ffi::c_int;
    totalsecret = wminfo.maxfrags;
    totalitems = totalsecret;
    totalkills = totalitems;
    wminfo.partime = 180 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        players[i as usize].itemcount = 0 as ::core::ffi::c_int;
        players[i as usize].secretcount = players[i as usize].itemcount;
        players[i as usize].killcount = players[i as usize].secretcount;
        i += 1;
    }
    players[consoleplayer as usize].viewz = 1 as ::core::ffi::c_int as fixed_t;
    S_Start();
    Z_FreeTags(
        PU_LEVEL as ::core::ffi::c_int,
        PU_PURGELEVEL as ::core::ffi::c_int - 1 as ::core::ffi::c_int,
    );
    P_InitThinkers();
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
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
    lumpnum = W_GetNumForName(&raw mut lumpname as *mut ::core::ffi::c_char);
    leveltime = 0 as ::core::ffi::c_int;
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
    bodyqueslot = 0 as ::core::ffi::c_int;
    deathmatch_p = &raw mut deathmatchstarts as *mut mapthing_t;
    P_LoadThings(lumpnum + ML_THINGS as ::core::ffi::c_int);
    if deathmatch != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if playeringame[i as usize] != 0 {
                players[i as usize].mo = ::core::ptr::null_mut::<mobj_t>();
                G_DeathMatchSpawnPlayer(i);
            }
            i += 1;
        }
    }
    iquetail = 0 as ::core::ffi::c_int;
    iquehead = iquetail;
    P_SpawnSpecials();
    if precache != 0 {
        R_PrecacheLevel();
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_Init() {
    P_InitSwitchList();
    P_InitPicAnims();
    R_InitSprites(&raw mut sprnames as *mut *mut ::core::ffi::c_char);
}
