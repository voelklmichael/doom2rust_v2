use crate::src::d_loop::{NetUpdate};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_bsp::{R_ClearClipSegs, R_ClearDrawSegs, R_RenderBSPNode};
use crate::src::r_data::{R_InitData};
use crate::src::r_draw::{R_DrawColumn, R_DrawColumnLow, R_DrawFuzzColumn, R_DrawFuzzColumnLow, R_DrawSpan, R_DrawSpanLow, R_DrawTranslatedColumn, R_DrawTranslatedColumnLow, R_InitBuffer, R_InitTranslationTables};
use crate::src::r_plane::{R_ClearPlanes, R_DrawPlanes, R_InitPlanes};
use crate::src::r_sky::{R_InitSkyMap};
use crate::src::r_things::{R_ClearSprites, R_DrawMasked};
use crate::src::tables::{SlopeDiv};
use crate::types::{
    ANG180,
    ANG270,
    ANG90,
    ANGLETOFINESHIFT,
    BOXBOTTOM,
    BOXLEFT,
    BOXRIGHT,
    BOXTOP,
    DBITS,
    DISTMAP,
    FIELDOFVIEW,
    FINEANGLES,
    FRACBITS,
    FRACUNIT,
    LIGHTLEVELS,
    LIGHTSCALESHIFT,
    LIGHTZSHIFT,
    MAXLIGHTSCALE,
    MAXLIGHTZ,
    NF_SUBSECTOR,
    NUMCOLORMAPS,
    SCREENHEIGHT,
    SCREENWIDTH,
    angle_t,
    boolean,
    false_0,
    fixed_t,
    lighttable_t,
    node_t,
    player_t,
    seg_t,
    subsector_t,
    true_0,
};
use crate::src::game::GAME;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_AddPointToBox(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut box_0: *mut fixed_t,
) {
    if x < *box_0.offset(BOXLEFT as ::core::ffi::c_int as isize) {
        *box_0.offset(BOXLEFT as ::core::ffi::c_int as isize) = x as fixed_t;
    }
    if x > *box_0.offset(BOXRIGHT as ::core::ffi::c_int as isize) {
        *box_0.offset(BOXRIGHT as ::core::ffi::c_int as isize) = x as fixed_t;
    }
    if y < *box_0.offset(BOXBOTTOM as ::core::ffi::c_int as isize) {
        *box_0.offset(BOXBOTTOM as ::core::ffi::c_int as isize) = y as fixed_t;
    }
    if y > *box_0.offset(BOXTOP as ::core::ffi::c_int as isize) {
        *box_0.offset(BOXTOP as ::core::ffi::c_int as isize) = y as fixed_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_PointOnSide(
    mut x: fixed_t,
    mut y: fixed_t,
    mut node: *mut node_t,
) -> ::core::ffi::c_int {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if (*node).dx == 0 {
        if x <= (*node).x {
            return ((*node).dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if (*node).dy == 0 {
        if y <= (*node).y {
            return ((*node).dx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - (*node).x;
    dy = y - (*node).y;
    if ((*node).dy ^ (*node).dx ^ dx ^ dy) as ::core::ffi::c_uint
        & 0x80000000 as ::core::ffi::c_uint
        != 0
    {
        if ((*node).dy ^ dx) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    left = FixedMul((*node).dy >> FRACBITS, dx);
    right = FixedMul(dy, (*node).dx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_PointOnSegSide(
    mut x: fixed_t,
    mut y: fixed_t,
    mut line: *mut seg_t,
) -> ::core::ffi::c_int {
    let mut lx: fixed_t = 0;
    let mut ly: fixed_t = 0;
    let mut ldx: fixed_t = 0;
    let mut ldy: fixed_t = 0;
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    lx = (*(*line).v1).x;
    ly = (*(*line).v1).y;
    ldx = (*(*line).v2).x - lx;
    ldy = (*(*line).v2).y - ly;
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return (ldy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return (ldx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - lx;
    dy = y - ly;
    if (ldy ^ ldx ^ dx ^ dy) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
        if (ldy ^ dx) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    left = FixedMul(ldy >> FRACBITS, dx);
    right = FixedMul(dy, ldx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_PointToAngle(mut x: fixed_t, mut y: fixed_t) -> angle_t {
    x -= GAME.r_main.viewx;
    y -= GAME.r_main.viewy;
    if x == 0 && y == 0 {
        return 0 as angle_t;
    }
    if x >= 0 as ::core::ffi::c_int {
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return GAME.tables.tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize];
            } else {
                return ((ANG90 - 1 as ::core::ffi::c_int) as angle_t).wrapping_sub(
                    GAME.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return GAME.tables.tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize]
                    .wrapping_neg();
            } else {
                return ANG270.wrapping_add(
                    GAME.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        }
    } else {
        x = -x;
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return ANG180.wrapping_sub(1 as angle_t).wrapping_sub(
                    GAME.tables.tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return (ANG90 as angle_t).wrapping_add(
                    GAME.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return ANG180.wrapping_add(
                    GAME.tables.tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return ANG270.wrapping_sub(1 as angle_t).wrapping_sub(
                    GAME.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn R_PointToAngle2(
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
) -> angle_t {
    GAME.r_main.viewx = x1;
    GAME.r_main.viewy = y1;
    return R_PointToAngle(x2, y2);
}
#[no_mangle]
pub unsafe extern "C" fn R_PointToDist(mut x: fixed_t, mut y: fixed_t) -> fixed_t {
    let mut angle: ::core::ffi::c_int = 0;
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut temp: fixed_t = 0;
    let mut dist: fixed_t = 0;
    let mut frac: fixed_t = 0;
    dx = abs(x as ::core::ffi::c_int - GAME.r_main.viewx as ::core::ffi::c_int) as fixed_t;
    dy = abs(y as ::core::ffi::c_int - GAME.r_main.viewy as ::core::ffi::c_int) as fixed_t;
    if dy > dx {
        temp = dx;
        dx = dy;
        dy = temp;
    }
    if dx != 0 as ::core::ffi::c_int {
        frac = FixedDiv(dy, dx);
    } else {
        frac = 0 as ::core::ffi::c_int as fixed_t;
    }
    angle = (GAME.tables.tantoangle[(frac >> DBITS) as usize].wrapping_add(ANG90 as angle_t)
        >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    dist = FixedDiv(dx, GAME.tables.finesine[angle as usize]);
    return dist;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitPointToAngle() {}
#[no_mangle]
pub unsafe extern "C" fn R_ScaleFromGlobalAngle(mut visangle: angle_t) -> fixed_t {
    let mut scale: fixed_t = 0;
    let mut anglea: angle_t = 0;
    let mut angleb: angle_t = 0;
    let mut sinea: ::core::ffi::c_int = 0;
    let mut sineb: ::core::ffi::c_int = 0;
    let mut num: fixed_t = 0;
    let mut den: ::core::ffi::c_int = 0;
    anglea = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(GAME.r_main.viewangle));
    angleb = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(GAME.r_segs.rw_normalangle));
    sinea = GAME.tables.finesine[(anglea >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    sineb = GAME.tables.finesine[(angleb >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    num = FixedMul(GAME.r_main.projection, sineb as fixed_t) << GAME.r_main.detailshift;
    den = FixedMul(GAME.r_segs.rw_distance, sinea as fixed_t) as ::core::ffi::c_int;
    if den > num >> 16 as ::core::ffi::c_int {
        scale = FixedDiv(num, den as fixed_t);
        if scale > 64 as ::core::ffi::c_int * FRACUNIT {
            scale = (64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        } else if scale < 256 as ::core::ffi::c_int {
            scale = 256 as ::core::ffi::c_int as fixed_t;
        }
    } else {
        scale = (64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    return scale;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitTables() {}
#[no_mangle]
pub unsafe extern "C" fn R_InitTextureMapping() {
    let mut i: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut focallength: fixed_t = 0;
    focallength = FixedDiv(
        GAME.r_main.centerxfrac,
        GAME.tables.finetangent[(FINEANGLES / 4 as ::core::ffi::c_int + FIELDOFVIEW / 2 as ::core::ffi::c_int)
            as usize],
    );
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        if GAME.tables.finetangent[i as usize] > FRACUNIT * 2 as ::core::ffi::c_int {
            t = -(1 as ::core::ffi::c_int);
        } else if GAME.tables.finetangent[i as usize] < -FRACUNIT * 2 as ::core::ffi::c_int {
            t = GAME.r_draw.viewwidth + 1 as ::core::ffi::c_int;
        } else {
            t = FixedMul(GAME.tables.finetangent[i as usize], focallength) as ::core::ffi::c_int;
            t = GAME.r_main.centerxfrac as ::core::ffi::c_int - t + FRACUNIT - 1 as ::core::ffi::c_int
                >> FRACBITS;
            if t < -(1 as ::core::ffi::c_int) {
                t = -(1 as ::core::ffi::c_int);
            } else if t > GAME.r_draw.viewwidth + 1 as ::core::ffi::c_int {
                t = GAME.r_draw.viewwidth + 1 as ::core::ffi::c_int;
            }
        }
        GAME.r_main.viewangletox[i as usize] = t;
        i += 1;
    }
    x = 0 as ::core::ffi::c_int;
    while x <= GAME.r_draw.viewwidth {
        i = 0 as ::core::ffi::c_int;
        while GAME.r_main.viewangletox[i as usize] > x {
            i += 1;
        }
        GAME.r_main.xtoviewangle[x as usize] = ((i << ANGLETOFINESHIFT) - ANG90) as angle_t;
        x += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        t = FixedMul(GAME.tables.finetangent[i as usize], focallength) as ::core::ffi::c_int;
        t = GAME.r_main.centerx - t;
        if GAME.r_main.viewangletox[i as usize] == -(1 as ::core::ffi::c_int) {
            GAME.r_main.viewangletox[i as usize] = 0 as ::core::ffi::c_int;
        } else if GAME.r_main.viewangletox[i as usize] == GAME.r_draw.viewwidth + 1 as ::core::ffi::c_int {
            GAME.r_main.viewangletox[i as usize] = GAME.r_draw.viewwidth;
        }
        i += 1;
    }
    GAME.r_main.clipangle = GAME.r_main.xtoviewangle[0 as ::core::ffi::c_int as usize];
}
#[no_mangle]
pub unsafe extern "C" fn R_InitLightTables() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut level: ::core::ffi::c_int = 0;
    let mut startmap: ::core::ffi::c_int = 0;
    let mut scale: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < LIGHTLEVELS {
        startmap =
            (LIGHTLEVELS - 1 as ::core::ffi::c_int - i) * 2 as ::core::ffi::c_int * NUMCOLORMAPS
                / LIGHTLEVELS;
        j = 0 as ::core::ffi::c_int;
        while j < MAXLIGHTZ {
            scale = FixedDiv(
                SCREENWIDTH / 2 as fixed_t * FRACUNIT,
                (j as fixed_t + 1 as fixed_t) << LIGHTZSHIFT,
            ) as ::core::ffi::c_int;
            scale >>= LIGHTSCALESHIFT;
            level = startmap - scale / DISTMAP;
            if level < 0 as ::core::ffi::c_int {
                level = 0 as ::core::ffi::c_int;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1 as ::core::ffi::c_int;
            }
            GAME.r_main.zlight[i as usize][j as usize] =
                GAME.r_data.colormaps.offset((level * 256 as ::core::ffi::c_int) as isize);
            j += 1;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_SetViewSize(
    mut blocks: ::core::ffi::c_int,
    mut detail: ::core::ffi::c_int,
) {
    GAME.r_main.setsizeneeded = true_0 as boolean;
    GAME.r_main.setblocks = blocks;
    GAME.r_main.setdetail = detail;
}
#[no_mangle]
pub unsafe extern "C" fn R_ExecuteSetViewSize() {
    let mut cosadj: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut level: ::core::ffi::c_int = 0;
    let mut startmap: ::core::ffi::c_int = 0;
    GAME.r_main.setsizeneeded = false_0 as boolean;
    if GAME.r_main.setblocks == 11 as ::core::ffi::c_int {
        GAME.r_draw.scaledviewwidth = SCREENWIDTH;
        GAME.r_draw.viewheight = SCREENHEIGHT;
    } else {
        GAME.r_draw.scaledviewwidth = GAME.r_main.setblocks * 32 as ::core::ffi::c_int;
        GAME.r_draw.viewheight = GAME.r_main.setblocks * 168 as ::core::ffi::c_int / 10 as ::core::ffi::c_int
            & !(7 as ::core::ffi::c_int);
    }
    GAME.r_main.detailshift = GAME.r_main.setdetail;
    GAME.r_draw.viewwidth = GAME.r_draw.scaledviewwidth >> GAME.r_main.detailshift;
    GAME.r_main.centery = GAME.r_draw.viewheight / 2 as ::core::ffi::c_int;
    GAME.r_main.centerx = GAME.r_draw.viewwidth / 2 as ::core::ffi::c_int;
    GAME.r_main.centerxfrac = (GAME.r_main.centerx << FRACBITS) as fixed_t;
    GAME.r_main.centeryfrac = (GAME.r_main.centery << FRACBITS) as fixed_t;
    GAME.r_main.projection = GAME.r_main.centerxfrac;
    if GAME.r_main.detailshift == 0 {
        GAME.r_main.basecolfunc = Some(R_DrawColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.colfunc = GAME.r_main.basecolfunc;
        GAME.r_main.fuzzcolfunc = Some(R_DrawFuzzColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.transcolfunc = Some(R_DrawTranslatedColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.spanfunc = Some(R_DrawSpan as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
    } else {
        GAME.r_main.basecolfunc = Some(R_DrawColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.colfunc = GAME.r_main.basecolfunc;
        GAME.r_main.fuzzcolfunc = Some(R_DrawFuzzColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.transcolfunc = Some(R_DrawTranslatedColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        GAME.r_main.spanfunc = Some(R_DrawSpanLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
    }
    R_InitBuffer(GAME.r_draw.scaledviewwidth, GAME.r_draw.viewheight);
    R_InitTextureMapping();
    GAME.r_things.pspritescale = (FRACUNIT * GAME.r_draw.viewwidth / SCREENWIDTH) as fixed_t;
    GAME.r_things.pspriteiscale = (FRACUNIT * SCREENWIDTH / GAME.r_draw.viewwidth) as fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.r_draw.viewwidth {
        GAME.r_things.screenheightarray[i as usize] = GAME.r_draw.viewheight as ::core::ffi::c_short;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.r_draw.viewheight {
        dy = (((i - GAME.r_draw.viewheight / 2 as ::core::ffi::c_int) << FRACBITS)
            + FRACUNIT / 2 as ::core::ffi::c_int) as fixed_t;
        dy = abs(dy as ::core::ffi::c_int) as fixed_t;
        GAME.r_plane.yslope[i as usize] = FixedDiv(
            ((GAME.r_draw.viewwidth as fixed_t) << GAME.r_main.detailshift) / 2 as fixed_t * FRACUNIT,
            dy,
        );
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.r_draw.viewwidth {
        cosadj = abs(
            *GAME.tables.finecosine.offset((GAME.r_main.xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as isize)
                as ::core::ffi::c_int,
        ) as fixed_t;
        GAME.r_plane.distscale[i as usize] = FixedDiv(FRACUNIT, cosadj);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LIGHTLEVELS {
        startmap =
            (LIGHTLEVELS - 1 as ::core::ffi::c_int - i) * 2 as ::core::ffi::c_int * NUMCOLORMAPS
                / LIGHTLEVELS;
        j = 0 as ::core::ffi::c_int;
        while j < MAXLIGHTSCALE {
            level = startmap - j * SCREENWIDTH / (GAME.r_draw.viewwidth << GAME.r_main.detailshift) / DISTMAP;
            if level < 0 as ::core::ffi::c_int {
                level = 0 as ::core::ffi::c_int;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1 as ::core::ffi::c_int;
            }
            GAME.r_main.scalelight[i as usize][j as usize] =
                GAME.r_data.colormaps.offset((level * 256 as ::core::ffi::c_int) as isize);
            j += 1;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_Init() {
    R_InitData();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitPointToAngle();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitTables();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_SetViewSize(GAME.m_menu.screenblocks, GAME.m_menu.detailLevel);
    R_InitPlanes();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitLightTables();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitSkyMap(&mut GAME);
    R_InitTranslationTables();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    GAME.r_main.framecount = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_PointInSubsector(mut x: fixed_t, mut y: fixed_t) -> *mut subsector_t {
    let mut node: *mut node_t = ::core::ptr::null_mut::<node_t>();
    let mut side: ::core::ffi::c_int = 0;
    let mut nodenum: ::core::ffi::c_int = 0;
    if GAME.p_setup.numnodes == 0 {
        return GAME.p_setup.subsectors;
    }
    nodenum = GAME.p_setup.numnodes - 1 as ::core::ffi::c_int;
    while nodenum & NF_SUBSECTOR == 0 {
        node = GAME.p_setup.nodes.offset(nodenum as isize) as *mut node_t;
        side = R_PointOnSide(x, y, node);
        nodenum = (*node).children[side as usize] as ::core::ffi::c_int;
    }
    return GAME.p_setup.subsectors.offset((nodenum & !NF_SUBSECTOR) as isize) as *mut subsector_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_SetupFrame(mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    GAME.r_main.viewplayer = player;
    GAME.r_main.viewx = (*(*player).mo).x;
    GAME.r_main.viewy = (*(*player).mo).y;
    GAME.r_main.viewangle = (*(*player).mo)
        .angle
        .wrapping_add(GAME.r_main.viewangleoffset as angle_t);
    GAME.r_main.extralight = (*player).extralight;
    GAME.r_main.viewz = (*player).viewz;
    GAME.r_main.viewsin = GAME.tables.finesine[(GAME.r_main.viewangle >> ANGLETOFINESHIFT) as usize];
    GAME.r_main.viewcos = *GAME.tables.finecosine.offset((GAME.r_main.viewangle >> ANGLETOFINESHIFT) as isize);
    GAME.r_main.sscount = 0 as ::core::ffi::c_int;
    if (*player).fixedcolormap != 0 {
        GAME.r_main.fixedcolormap = GAME.r_data.colormaps.offset(
            (((*player).fixedcolormap * 256 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<lighttable_t>() as usize) as isize,
        );
        GAME.r_segs.walllights = &raw mut GAME.r_main.scalelightfixed as *mut *mut lighttable_t;
        i = 0 as ::core::ffi::c_int;
        while i < MAXLIGHTSCALE {
            GAME.r_main.scalelightfixed[i as usize] = GAME.r_main.fixedcolormap;
            i += 1;
        }
    } else {
        GAME.r_main.fixedcolormap = ::core::ptr::null_mut::<lighttable_t>();
    }
    GAME.r_main.framecount += 1;
    GAME.r_main.validcount += 1;
}
#[no_mangle]
pub unsafe extern "C" fn R_RenderPlayerView(mut player: *mut player_t) {
    R_SetupFrame(player);
    R_ClearClipSegs();
    R_ClearDrawSegs();
    R_ClearPlanes();
    R_ClearSprites();
    NetUpdate();
    R_RenderBSPNode(GAME.p_setup.numnodes - 1 as ::core::ffi::c_int);
    NetUpdate();
    R_DrawPlanes();
    NetUpdate();
    R_DrawMasked();
    NetUpdate();
}

pub struct RMainState {
    pub viewangleoffset: ::core::ffi::c_int,
    pub fixedcolormap: *mut lighttable_t,
    pub centerx: ::core::ffi::c_int,
    pub centery: ::core::ffi::c_int,
    pub centerxfrac: fixed_t,
    pub centeryfrac: fixed_t,
    pub projection: fixed_t,
    pub framecount: ::core::ffi::c_int,
    pub sscount: ::core::ffi::c_int,
    pub linecount: ::core::ffi::c_int,
    pub loopcount: ::core::ffi::c_int,
    pub viewx: fixed_t,
    pub viewy: fixed_t,
    pub viewz: fixed_t,
    pub viewangle: angle_t,
    pub viewcos: fixed_t,
    pub viewsin: fixed_t,
    pub viewplayer: *mut player_t,
    pub detailshift: ::core::ffi::c_int,
    pub clipangle: angle_t,
    pub viewangletox: [::core::ffi::c_int; 4096],
    pub xtoviewangle: [angle_t; 321],
    pub scalelight: [[*mut lighttable_t; 48]; 16],
    pub scalelightfixed: [*mut lighttable_t; 48],
    pub zlight: [[*mut lighttable_t; 128]; 16],
    pub extralight: ::core::ffi::c_int,
    pub colfunc: Option<unsafe extern "C" fn() -> ()>,
    pub basecolfunc: Option<unsafe extern "C" fn() -> ()>,
    pub fuzzcolfunc: Option<unsafe extern "C" fn() -> ()>,
    pub transcolfunc: Option<unsafe extern "C" fn() -> ()>,
    pub spanfunc: Option<unsafe extern "C" fn() -> ()>,
    pub setsizeneeded: boolean,
    pub setblocks: ::core::ffi::c_int,
    pub setdetail: ::core::ffi::c_int,
    pub validcount: ::core::ffi::c_int,
}
impl RMainState {
    pub const fn new() -> Self {
        Self {
            viewangleoffset: 0,
            fixedcolormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            framecount: 0,
            sscount: 0,
            linecount: 0,
            loopcount: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewcos: 0,
            viewsin: 0,
            viewplayer: ::core::ptr::null::<player_t>() as *mut player_t,
            detailshift: 0,
            clipangle: 0,
            viewangletox: [0; 4096],
            xtoviewangle: [0; 321],
            scalelight: [[::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 48]; 16],
            scalelightfixed: [::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 48],
            zlight: [[::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 128]; 16],
            extralight: 0,
            colfunc: None,
            basecolfunc: None,
            fuzzcolfunc: None,
            transcolfunc: None,
            spanfunc: None,
            setsizeneeded: 0,
            setblocks: 0,
            setdetail: 0,
            validcount: 1 as ::core::ffi::c_int,
        }
    }
}
