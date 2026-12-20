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
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn NetUpdate();
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    static mut detailLevel: ::core::ffi::c_int;
    static mut screenblocks: ::core::ffi::c_int;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static finetangent: [fixed_t; 4096];
    static tantoangle: [angle_t; 2049];
    fn SlopeDiv(num: ::core::ffi::c_uint, den: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    static mut walllights: *mut *mut lighttable_t;
    fn R_InitData();
    static mut colormaps: *mut lighttable_t;
    static mut viewwidth: ::core::ffi::c_int;
    static mut scaledviewwidth: ::core::ffi::c_int;
    static mut viewheight: ::core::ffi::c_int;
    static mut subsectors: *mut subsector_t;
    static mut numnodes: ::core::ffi::c_int;
    static mut nodes: *mut node_t;
    static mut rw_distance: fixed_t;
    static mut rw_normalangle: angle_t;
    fn R_ClearClipSegs();
    fn R_ClearDrawSegs();
    fn R_RenderBSPNode(bspnum: ::core::ffi::c_int);
    static mut yslope: [fixed_t; 200];
    static mut distscale: [fixed_t; 320];
    fn R_InitPlanes();
    fn R_ClearPlanes();
    fn R_DrawPlanes();
    static mut screenheightarray: [::core::ffi::c_short; 320];
    static mut pspritescale: fixed_t;
    static mut pspriteiscale: fixed_t;
    fn R_ClearSprites();
    fn R_DrawMasked();
    fn R_DrawColumn();
    fn R_DrawColumnLow();
    fn R_DrawFuzzColumn();
    fn R_DrawFuzzColumnLow();
    fn R_DrawTranslatedColumn();
    fn R_DrawTranslatedColumnLow();
    fn R_DrawSpan();
    fn R_DrawSpanLow();
    fn R_InitBuffer(width: ::core::ffi::c_int, height: ::core::ffi::c_int);
    fn R_InitTranslationTables();
    fn R_InitSkyMap();
}
#[no_mangle]
pub static mut viewangleoffset: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut validcount: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut fixedcolormap: *mut lighttable_t =
    ::core::ptr::null::<lighttable_t>() as *mut lighttable_t;
#[no_mangle]
pub static mut centerx: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut centery: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut centerxfrac: fixed_t = 0;
#[no_mangle]
pub static mut centeryfrac: fixed_t = 0;
#[no_mangle]
pub static mut projection: fixed_t = 0;
#[no_mangle]
pub static mut framecount: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut sscount: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut linecount: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut loopcount: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut viewx: fixed_t = 0;
#[no_mangle]
pub static mut viewy: fixed_t = 0;
#[no_mangle]
pub static mut viewz: fixed_t = 0;
#[no_mangle]
pub static mut viewangle: angle_t = 0;
#[no_mangle]
pub static mut viewcos: fixed_t = 0;
#[no_mangle]
pub static mut viewsin: fixed_t = 0;
#[no_mangle]
pub static mut viewplayer: *mut player_t = ::core::ptr::null::<player_t>() as *mut player_t;
#[no_mangle]
pub static mut detailshift: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut clipangle: angle_t = 0;
#[no_mangle]
pub static mut viewangletox: [::core::ffi::c_int; 4096] = [0; 4096];
#[no_mangle]
pub static mut xtoviewangle: [angle_t; 321] = [0; 321];
#[no_mangle]
pub static mut scalelight: [[*mut lighttable_t; 48]; 16] =
    [[::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 48]; 16];
#[no_mangle]
pub static mut scalelightfixed: [*mut lighttable_t; 48] =
    [::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 48];
#[no_mangle]
pub static mut zlight: [[*mut lighttable_t; 128]; 16] =
    [[::core::ptr::null::<lighttable_t>() as *mut lighttable_t; 128]; 16];
#[no_mangle]
pub static mut extralight: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut colfunc: Option<unsafe extern "C" fn() -> ()> = None;
#[no_mangle]
pub static mut basecolfunc: Option<unsafe extern "C" fn() -> ()> = None;
#[no_mangle]
pub static mut fuzzcolfunc: Option<unsafe extern "C" fn() -> ()> = None;
#[no_mangle]
pub static mut transcolfunc: Option<unsafe extern "C" fn() -> ()> = None;
#[no_mangle]
pub static mut spanfunc: Option<unsafe extern "C" fn() -> ()> = None;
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
    x -= viewx;
    y -= viewy;
    if x == 0 && y == 0 {
        return 0 as angle_t;
    }
    if x >= 0 as ::core::ffi::c_int {
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize];
            } else {
                return ((ANG90 - 1 as ::core::ffi::c_int) as angle_t).wrapping_sub(
                    tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize]
                    .wrapping_neg();
            } else {
                return ANG270.wrapping_add(
                    tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        }
    } else {
        x = -x;
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return ANG180.wrapping_sub(1 as angle_t).wrapping_sub(
                    tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return (ANG90 as angle_t).wrapping_add(
                    tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return ANG180.wrapping_add(
                    tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return ANG270.wrapping_sub(1 as angle_t).wrapping_sub(
                    tantoangle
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
    viewx = x1;
    viewy = y1;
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
    dx = abs(x as ::core::ffi::c_int - viewx as ::core::ffi::c_int) as fixed_t;
    dy = abs(y as ::core::ffi::c_int - viewy as ::core::ffi::c_int) as fixed_t;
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
    angle = (tantoangle[(frac >> DBITS) as usize].wrapping_add(ANG90 as angle_t)
        >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    dist = FixedDiv(dx, finesine[angle as usize]);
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
    anglea = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(viewangle));
    angleb = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(rw_normalangle));
    sinea = finesine[(anglea >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    sineb = finesine[(angleb >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    num = FixedMul(projection, sineb as fixed_t) << detailshift;
    den = FixedMul(rw_distance, sinea as fixed_t) as ::core::ffi::c_int;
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
        centerxfrac,
        finetangent[(FINEANGLES / 4 as ::core::ffi::c_int + FIELDOFVIEW / 2 as ::core::ffi::c_int)
            as usize],
    );
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        if finetangent[i as usize] > FRACUNIT * 2 as ::core::ffi::c_int {
            t = -(1 as ::core::ffi::c_int);
        } else if finetangent[i as usize] < -FRACUNIT * 2 as ::core::ffi::c_int {
            t = viewwidth + 1 as ::core::ffi::c_int;
        } else {
            t = FixedMul(finetangent[i as usize], focallength) as ::core::ffi::c_int;
            t = centerxfrac as ::core::ffi::c_int - t + FRACUNIT - 1 as ::core::ffi::c_int
                >> FRACBITS;
            if t < -(1 as ::core::ffi::c_int) {
                t = -(1 as ::core::ffi::c_int);
            } else if t > viewwidth + 1 as ::core::ffi::c_int {
                t = viewwidth + 1 as ::core::ffi::c_int;
            }
        }
        viewangletox[i as usize] = t;
        i += 1;
    }
    x = 0 as ::core::ffi::c_int;
    while x <= viewwidth {
        i = 0 as ::core::ffi::c_int;
        while viewangletox[i as usize] > x {
            i += 1;
        }
        xtoviewangle[x as usize] = ((i << ANGLETOFINESHIFT) - ANG90) as angle_t;
        x += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        t = FixedMul(finetangent[i as usize], focallength) as ::core::ffi::c_int;
        t = centerx - t;
        if viewangletox[i as usize] == -(1 as ::core::ffi::c_int) {
            viewangletox[i as usize] = 0 as ::core::ffi::c_int;
        } else if viewangletox[i as usize] == viewwidth + 1 as ::core::ffi::c_int {
            viewangletox[i as usize] = viewwidth;
        }
        i += 1;
    }
    clipangle = xtoviewangle[0 as ::core::ffi::c_int as usize];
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
            zlight[i as usize][j as usize] =
                colormaps.offset((level * 256 as ::core::ffi::c_int) as isize);
            j += 1;
        }
        i += 1;
    }
}
#[no_mangle]
pub static mut setsizeneeded: boolean = 0;
#[no_mangle]
pub static mut setblocks: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut setdetail: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn R_SetViewSize(
    mut blocks: ::core::ffi::c_int,
    mut detail: ::core::ffi::c_int,
) {
    setsizeneeded = true_0 as boolean;
    setblocks = blocks;
    setdetail = detail;
}
#[no_mangle]
pub unsafe extern "C" fn R_ExecuteSetViewSize() {
    let mut cosadj: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut level: ::core::ffi::c_int = 0;
    let mut startmap: ::core::ffi::c_int = 0;
    setsizeneeded = false_0 as boolean;
    if setblocks == 11 as ::core::ffi::c_int {
        scaledviewwidth = SCREENWIDTH;
        viewheight = SCREENHEIGHT;
    } else {
        scaledviewwidth = setblocks * 32 as ::core::ffi::c_int;
        viewheight = setblocks * 168 as ::core::ffi::c_int / 10 as ::core::ffi::c_int
            & !(7 as ::core::ffi::c_int);
    }
    detailshift = setdetail;
    viewwidth = scaledviewwidth >> detailshift;
    centery = viewheight / 2 as ::core::ffi::c_int;
    centerx = viewwidth / 2 as ::core::ffi::c_int;
    centerxfrac = (centerx << FRACBITS) as fixed_t;
    centeryfrac = (centery << FRACBITS) as fixed_t;
    projection = centerxfrac;
    if detailshift == 0 {
        basecolfunc = Some(R_DrawColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        colfunc = basecolfunc;
        fuzzcolfunc = Some(R_DrawFuzzColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        transcolfunc = Some(R_DrawTranslatedColumn as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        spanfunc = Some(R_DrawSpan as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
    } else {
        basecolfunc = Some(R_DrawColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        colfunc = basecolfunc;
        fuzzcolfunc = Some(R_DrawFuzzColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        transcolfunc = Some(R_DrawTranslatedColumnLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
        spanfunc = Some(R_DrawSpanLow as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
    }
    R_InitBuffer(scaledviewwidth, viewheight);
    R_InitTextureMapping();
    pspritescale = (FRACUNIT * viewwidth / SCREENWIDTH) as fixed_t;
    pspriteiscale = (FRACUNIT * SCREENWIDTH / viewwidth) as fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < viewwidth {
        screenheightarray[i as usize] = viewheight as ::core::ffi::c_short;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < viewheight {
        dy = (((i - viewheight / 2 as ::core::ffi::c_int) << FRACBITS)
            + FRACUNIT / 2 as ::core::ffi::c_int) as fixed_t;
        dy = abs(dy as ::core::ffi::c_int) as fixed_t;
        yslope[i as usize] = FixedDiv(
            ((viewwidth as fixed_t) << detailshift) / 2 as fixed_t * FRACUNIT,
            dy,
        );
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < viewwidth {
        cosadj = abs(
            *finecosine.offset((xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as isize)
                as ::core::ffi::c_int,
        ) as fixed_t;
        distscale[i as usize] = FixedDiv(FRACUNIT, cosadj);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LIGHTLEVELS {
        startmap =
            (LIGHTLEVELS - 1 as ::core::ffi::c_int - i) * 2 as ::core::ffi::c_int * NUMCOLORMAPS
                / LIGHTLEVELS;
        j = 0 as ::core::ffi::c_int;
        while j < MAXLIGHTSCALE {
            level = startmap - j * SCREENWIDTH / (viewwidth << detailshift) / DISTMAP;
            if level < 0 as ::core::ffi::c_int {
                level = 0 as ::core::ffi::c_int;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1 as ::core::ffi::c_int;
            }
            scalelight[i as usize][j as usize] =
                colormaps.offset((level * 256 as ::core::ffi::c_int) as isize);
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
    R_SetViewSize(screenblocks, detailLevel);
    R_InitPlanes();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitLightTables();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitSkyMap();
    R_InitTranslationTables();
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    framecount = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_PointInSubsector(mut x: fixed_t, mut y: fixed_t) -> *mut subsector_t {
    let mut node: *mut node_t = ::core::ptr::null_mut::<node_t>();
    let mut side: ::core::ffi::c_int = 0;
    let mut nodenum: ::core::ffi::c_int = 0;
    if numnodes == 0 {
        return subsectors;
    }
    nodenum = numnodes - 1 as ::core::ffi::c_int;
    while nodenum & NF_SUBSECTOR == 0 {
        node = nodes.offset(nodenum as isize) as *mut node_t;
        side = R_PointOnSide(x, y, node);
        nodenum = (*node).children[side as usize] as ::core::ffi::c_int;
    }
    return subsectors.offset((nodenum & !NF_SUBSECTOR) as isize) as *mut subsector_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_SetupFrame(mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    viewplayer = player;
    viewx = (*(*player).mo).x;
    viewy = (*(*player).mo).y;
    viewangle = (*(*player).mo)
        .angle
        .wrapping_add(viewangleoffset as angle_t);
    extralight = (*player).extralight;
    viewz = (*player).viewz;
    viewsin = finesine[(viewangle >> ANGLETOFINESHIFT) as usize];
    viewcos = *finecosine.offset((viewangle >> ANGLETOFINESHIFT) as isize);
    sscount = 0 as ::core::ffi::c_int;
    if (*player).fixedcolormap != 0 {
        fixedcolormap = colormaps.offset(
            (((*player).fixedcolormap * 256 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<lighttable_t>() as usize) as isize,
        );
        walllights = &raw mut scalelightfixed as *mut *mut lighttable_t;
        i = 0 as ::core::ffi::c_int;
        while i < MAXLIGHTSCALE {
            scalelightfixed[i as usize] = fixedcolormap;
            i += 1;
        }
    } else {
        fixedcolormap = ::core::ptr::null_mut::<lighttable_t>();
    }
    framecount += 1;
    validcount += 1;
}
#[no_mangle]
pub unsafe extern "C" fn R_RenderPlayerView(mut player: *mut player_t) {
    R_SetupFrame(player);
    R_ClearClipSegs();
    R_ClearDrawSegs();
    R_ClearPlanes();
    R_ClearSprites();
    NetUpdate();
    R_RenderBSPNode(numnodes - 1 as ::core::ffi::c_int);
    NetUpdate();
    R_DrawPlanes();
    NetUpdate();
    R_DrawMasked();
    NetUpdate();
}
