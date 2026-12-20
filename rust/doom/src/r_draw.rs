use crate::src::i_system::{I_Error};
use crate::src::v_video::{V_DrawPatch, V_MarkRect, V_RestoreBuffer, V_UseBuffer};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::types::{
    FRACBITS,
    FUZZOFF,
    FUZZTABLE,
    GameMode_t,
    NULL,
    PU_CACHE,
    PU_STATIC,
    SBARHEIGHT,
    SCREENHEIGHT,
    SCREENWIDTH,
    byte,
    commercial,
    fixed_t,
    lighttable_t,
    patch_t,
    size_t,
};
use crate::src::game::{GAME, GameState};
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
// If set, column reads at or past this address return 0 (see r_draw.c).
#[inline(always)]
unsafe fn dc_src(g: &mut GameState, i: isize) -> byte {
    let p = g.r_draw.dc_source.offset(i);
    if !g.r_draw.dc_srcend.is_null() && p >= g.r_draw.dc_srcend {
        0
    } else {
        *p
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawColumn() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    if GAME.r_draw.dc_x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            GAME.r_draw.dc_x,
        );
    }
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[GAME.r_draw.dc_x as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest =
            *GAME.r_draw.dc_colormap.offset(dc_src(&mut GAME, 
                (frac as ::core::ffi::c_int >> FRACBITS & 127 as ::core::ffi::c_int) as isize,
            ) as isize) as byte;
        dest = dest.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh0 = count;
        count = count - 1;
        if !(fresh0 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawColumnLow() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest2: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    let mut x: ::core::ffi::c_int = 0;
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    if GAME.r_draw.dc_x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            GAME.r_draw.dc_x,
        );
    }
    x = GAME.r_draw.dc_x << 1 as ::core::ffi::c_int;
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[x as usize] as isize);
    dest2 =
        GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[(x + 1 as ::core::ffi::c_int) as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest =
            *GAME.r_draw.dc_colormap.offset(dc_src(&mut GAME, 
                (frac as ::core::ffi::c_int >> FRACBITS & 127 as ::core::ffi::c_int) as isize,
            ) as isize) as byte;
        *dest2 = *dest;
        dest = dest.offset(SCREENWIDTH as isize);
        dest2 = dest2.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh1 = count;
        count = count - 1;
        if !(fresh1 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawFuzzColumn() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    if GAME.r_draw.dc_yl == 0 {
        GAME.r_draw.dc_yl = 1 as ::core::ffi::c_int;
    }
    if GAME.r_draw.dc_yh == GAME.r_draw.viewheight - 1 as ::core::ffi::c_int {
        GAME.r_draw.dc_yh = GAME.r_draw.viewheight - 2 as ::core::ffi::c_int;
    }
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    if GAME.r_draw.dc_x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawFuzzColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            GAME.r_draw.dc_x,
        );
    }
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[GAME.r_draw.dc_x as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest = *GAME.r_data.colormaps.offset(
            (6 as ::core::ffi::c_int * 256 as ::core::ffi::c_int
                + *dest.offset(GAME.r_draw.fuzzoffset[GAME.r_draw.fuzzpos as usize] as isize) as ::core::ffi::c_int)
                as isize,
        ) as byte;
        GAME.r_draw.fuzzpos += 1;
        if GAME.r_draw.fuzzpos == FUZZTABLE {
            GAME.r_draw.fuzzpos = 0 as ::core::ffi::c_int;
        }
        dest = dest.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh2 = count;
        count = count - 1;
        if !(fresh2 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawFuzzColumnLow() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest2: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    let mut x: ::core::ffi::c_int = 0;
    if GAME.r_draw.dc_yl == 0 {
        GAME.r_draw.dc_yl = 1 as ::core::ffi::c_int;
    }
    if GAME.r_draw.dc_yh == GAME.r_draw.viewheight - 1 as ::core::ffi::c_int {
        GAME.r_draw.dc_yh = GAME.r_draw.viewheight - 2 as ::core::ffi::c_int;
    }
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    x = GAME.r_draw.dc_x << 1 as ::core::ffi::c_int;
    if x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawFuzzColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            GAME.r_draw.dc_x,
        );
    }
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[x as usize] as isize);
    dest2 =
        GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[(x + 1 as ::core::ffi::c_int) as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest = *GAME.r_data.colormaps.offset(
            (6 as ::core::ffi::c_int * 256 as ::core::ffi::c_int
                + *dest.offset(GAME.r_draw.fuzzoffset[GAME.r_draw.fuzzpos as usize] as isize) as ::core::ffi::c_int)
                as isize,
        ) as byte;
        *dest2 = *GAME.r_data.colormaps.offset(
            (6 as ::core::ffi::c_int * 256 as ::core::ffi::c_int
                + *dest2.offset(GAME.r_draw.fuzzoffset[GAME.r_draw.fuzzpos as usize] as isize) as ::core::ffi::c_int)
                as isize,
        ) as byte;
        GAME.r_draw.fuzzpos += 1;
        if GAME.r_draw.fuzzpos == FUZZTABLE {
            GAME.r_draw.fuzzpos = 0 as ::core::ffi::c_int;
        }
        dest = dest.offset(SCREENWIDTH as isize);
        dest2 = dest2.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh3 = count;
        count = count - 1;
        if !(fresh3 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawTranslatedColumn() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    if GAME.r_draw.dc_x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            GAME.r_draw.dc_x,
        );
    }
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[GAME.r_draw.dc_x as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest = *GAME.r_draw.dc_colormap.offset(
            *GAME.r_draw.dc_translation.offset(dc_src(&mut GAME, (frac >> FRACBITS) as isize) as isize)
                as isize,
        ) as byte;
        dest = dest.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh4 = count;
        count = count - 1;
        if !(fresh4 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawTranslatedColumnLow() {
    let mut count: ::core::ffi::c_int = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest2: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut frac: fixed_t = 0;
    let mut fracstep: fixed_t = 0;
    let mut x: ::core::ffi::c_int = 0;
    count = GAME.r_draw.dc_yh - GAME.r_draw.dc_yl;
    if count < 0 as ::core::ffi::c_int {
        return;
    }
    x = GAME.r_draw.dc_x << 1 as ::core::ffi::c_int;
    if x as ::core::ffi::c_uint >= SCREENWIDTH as ::core::ffi::c_uint
        || GAME.r_draw.dc_yl < 0 as ::core::ffi::c_int
        || GAME.r_draw.dc_yh >= SCREENHEIGHT
    {
        I_Error(GAME.alias(), 
            b"R_DrawColumn: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.dc_yl,
            GAME.r_draw.dc_yh,
            x,
        );
    }
    dest = GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[x as usize] as isize);
    dest2 =
        GAME.r_draw.ylookup[GAME.r_draw.dc_yl as usize].offset(GAME.r_draw.columnofs[(x + 1 as ::core::ffi::c_int) as usize] as isize);
    fracstep = GAME.r_draw.dc_iscale;
    frac = GAME.r_draw.dc_texturemid + (GAME.r_draw.dc_yl as fixed_t - GAME.r_main.centery as fixed_t) * fracstep;
    loop {
        *dest = *GAME.r_draw.dc_colormap.offset(
            *GAME.r_draw.dc_translation.offset(dc_src(&mut GAME, (frac >> FRACBITS) as isize) as isize)
                as isize,
        ) as byte;
        *dest2 = *GAME.r_draw.dc_colormap.offset(
            *GAME.r_draw.dc_translation.offset(dc_src(&mut GAME, (frac >> FRACBITS) as isize) as isize)
                as isize,
        ) as byte;
        dest = dest.offset(SCREENWIDTH as isize);
        dest2 = dest2.offset(SCREENWIDTH as isize);
        frac += fracstep;
        let fresh5 = count;
        count = count - 1;
        if !(fresh5 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitTranslationTables(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    g.r_draw.translationtables = Z_Malloc(g, 
        256 as ::core::ffi::c_int * 3 as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut byte;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        if i >= 0x70 as ::core::ffi::c_int && i <= 0x7f as ::core::ffi::c_int {
            *g.r_draw.translationtables.offset(i as isize) =
                (0x60 as ::core::ffi::c_int + (i & 0xf as ::core::ffi::c_int)) as byte;
            *g.r_draw.translationtables.offset((i + 256 as ::core::ffi::c_int) as isize) =
                (0x40 as ::core::ffi::c_int + (i & 0xf as ::core::ffi::c_int)) as byte;
            *g.r_draw.translationtables.offset((i + 512 as ::core::ffi::c_int) as isize) =
                (0x20 as ::core::ffi::c_int + (i & 0xf as ::core::ffi::c_int)) as byte;
        } else {
            let ref mut fresh11 =
                *g.r_draw.translationtables.offset((i + 512 as ::core::ffi::c_int) as isize);
            *fresh11 = i as byte;
            let ref mut fresh12 =
                *g.r_draw.translationtables.offset((i + 256 as ::core::ffi::c_int) as isize);
            *fresh12 = *fresh11;
            *g.r_draw.translationtables.offset(i as isize) = *fresh12;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawSpan() {
    let mut position: ::core::ffi::c_uint = 0;
    let mut step: ::core::ffi::c_uint = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut count: ::core::ffi::c_int = 0;
    let mut spot: ::core::ffi::c_int = 0;
    let mut xtemp: ::core::ffi::c_uint = 0;
    let mut ytemp: ::core::ffi::c_uint = 0;
    if GAME.r_draw.ds_x2 < GAME.r_draw.ds_x1
        || GAME.r_draw.ds_x1 < 0 as ::core::ffi::c_int
        || GAME.r_draw.ds_x2 >= SCREENWIDTH
        || GAME.r_draw.ds_y as ::core::ffi::c_uint > SCREENHEIGHT as ::core::ffi::c_uint
    {
        I_Error(GAME.alias(), 
            b"R_DrawSpan: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.ds_x1,
            GAME.r_draw.ds_x2,
            GAME.r_draw.ds_y,
        );
    }
    position = (GAME.r_draw.ds_xfrac << 10 as ::core::ffi::c_int) as ::core::ffi::c_uint
        & 0xffff0000 as ::core::ffi::c_uint
        | (GAME.r_draw.ds_yfrac as ::core::ffi::c_int >> 6 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    step = (GAME.r_draw.ds_xstep << 10 as ::core::ffi::c_int) as ::core::ffi::c_uint
        & 0xffff0000 as ::core::ffi::c_uint
        | (GAME.r_draw.ds_ystep as ::core::ffi::c_int >> 6 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    dest = GAME.r_draw.ylookup[GAME.r_draw.ds_y as usize].offset(GAME.r_draw.columnofs[GAME.r_draw.ds_x1 as usize] as isize);
    count = GAME.r_draw.ds_x2 - GAME.r_draw.ds_x1;
    loop {
        ytemp = position >> 4 as ::core::ffi::c_int & 0xfc0 as ::core::ffi::c_uint;
        xtemp = position >> 26 as ::core::ffi::c_int;
        spot = (xtemp | ytemp) as ::core::ffi::c_int;
        let fresh6 = dest;
        dest = dest.offset(1);
        *fresh6 = *GAME.r_draw.ds_colormap.offset(*GAME.r_draw.ds_source.offset(spot as isize) as isize) as byte;
        position = position.wrapping_add(step);
        let fresh7 = count;
        count = count - 1;
        if !(fresh7 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawSpanLow() {
    let mut position: ::core::ffi::c_uint = 0;
    let mut step: ::core::ffi::c_uint = 0;
    let mut xtemp: ::core::ffi::c_uint = 0;
    let mut ytemp: ::core::ffi::c_uint = 0;
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut count: ::core::ffi::c_int = 0;
    let mut spot: ::core::ffi::c_int = 0;
    if GAME.r_draw.ds_x2 < GAME.r_draw.ds_x1
        || GAME.r_draw.ds_x1 < 0 as ::core::ffi::c_int
        || GAME.r_draw.ds_x2 >= SCREENWIDTH
        || GAME.r_draw.ds_y as ::core::ffi::c_uint > SCREENHEIGHT as ::core::ffi::c_uint
    {
        I_Error(GAME.alias(), 
            b"R_DrawSpan: %i to %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.r_draw.ds_x1,
            GAME.r_draw.ds_x2,
            GAME.r_draw.ds_y,
        );
    }
    position = (GAME.r_draw.ds_xfrac << 10 as ::core::ffi::c_int) as ::core::ffi::c_uint
        & 0xffff0000 as ::core::ffi::c_uint
        | (GAME.r_draw.ds_yfrac as ::core::ffi::c_int >> 6 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    step = (GAME.r_draw.ds_xstep << 10 as ::core::ffi::c_int) as ::core::ffi::c_uint
        & 0xffff0000 as ::core::ffi::c_uint
        | (GAME.r_draw.ds_ystep as ::core::ffi::c_int >> 6 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int)
            as ::core::ffi::c_uint;
    count = GAME.r_draw.ds_x2 - GAME.r_draw.ds_x1;
    GAME.r_draw.ds_x1 <<= 1 as ::core::ffi::c_int;
    GAME.r_draw.ds_x2 <<= 1 as ::core::ffi::c_int;
    dest = GAME.r_draw.ylookup[GAME.r_draw.ds_y as usize].offset(GAME.r_draw.columnofs[GAME.r_draw.ds_x1 as usize] as isize);
    loop {
        ytemp = position >> 4 as ::core::ffi::c_int & 0xfc0 as ::core::ffi::c_uint;
        xtemp = position >> 26 as ::core::ffi::c_int;
        spot = (xtemp | ytemp) as ::core::ffi::c_int;
        let fresh8 = dest;
        dest = dest.offset(1);
        *fresh8 = *GAME.r_draw.ds_colormap.offset(*GAME.r_draw.ds_source.offset(spot as isize) as isize) as byte;
        let fresh9 = dest;
        dest = dest.offset(1);
        *fresh9 = *GAME.r_draw.ds_colormap.offset(*GAME.r_draw.ds_source.offset(spot as isize) as isize) as byte;
        position = position.wrapping_add(step);
        let fresh10 = count;
        count = count - 1;
        if !(fresh10 != 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitBuffer(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    g.r_draw.viewwindowx = SCREENWIDTH - width >> 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < width {
        g.r_draw.columnofs[i as usize] = g.r_draw.viewwindowx + i;
        i += 1;
    }
    if width == SCREENWIDTH {
        g.r_draw.viewwindowy = 0 as ::core::ffi::c_int;
    } else {
        g.r_draw.viewwindowy = SCREENHEIGHT - SBARHEIGHT - height >> 1 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < height {
        g.r_draw.ylookup[i as usize] = g.i_video.I_VideoBuffer.offset(((i + g.r_draw.viewwindowy) * SCREENWIDTH) as isize);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_FillBackScreen(g: &mut GameState) {
    let mut src: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut patch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    let mut name1: *mut ::core::ffi::c_char =
        b"FLOOR7_2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut name2: *mut ::core::ffi::c_char =
        b"GRNROCK\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if g.r_draw.scaledviewwidth == SCREENWIDTH {
        if !g.r_draw.background_buffer.is_null() {
            Z_Free(g.alias(), g.r_draw.background_buffer as *mut ::core::ffi::c_void);
            g.r_draw.background_buffer = ::core::ptr::null_mut::<byte>();
        }
        return;
    }
    if g.r_draw.background_buffer.is_null() {
        g.r_draw.background_buffer = Z_Malloc(g, 
            SCREENWIDTH * (SCREENHEIGHT - SBARHEIGHT),
            PU_STATIC as ::core::ffi::c_int,
            NULL,
        ) as *mut byte;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        name = name2;
    } else {
        name = name1;
    }
    src = W_CacheLumpName(g, name, PU_CACHE as ::core::ffi::c_int) as *mut byte;
    dest = g.r_draw.background_buffer;
    y = 0 as ::core::ffi::c_int;
    while y < SCREENHEIGHT - SBARHEIGHT {
        x = 0 as ::core::ffi::c_int;
        while x < SCREENWIDTH / 64 as ::core::ffi::c_int {
            memcpy(
                dest as *mut ::core::ffi::c_void,
                src.offset(((y & 63 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as isize)
                    as *const ::core::ffi::c_void,
                64 as size_t,
            );
            dest = dest.offset(64 as ::core::ffi::c_int as isize);
            x += 1;
        }
        if SCREENWIDTH & 63 as ::core::ffi::c_int != 0 {
            memcpy(
                dest as *mut ::core::ffi::c_void,
                src.offset(((y & 63 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as isize)
                    as *const ::core::ffi::c_void,
                (SCREENWIDTH & 63 as ::core::ffi::c_int) as size_t,
            );
            dest = dest.offset((SCREENWIDTH & 63 as ::core::ffi::c_int) as isize);
        }
        y += 1;
    }
    V_UseBuffer(g.alias(), g.r_draw.background_buffer);
    patch = W_CacheLumpName(g, 
        b"brdr_t\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    x = 0 as ::core::ffi::c_int;
    while x < g.r_draw.scaledviewwidth {
        V_DrawPatch(g.alias(), 
            g.r_draw.viewwindowx + x,
            g.r_draw.viewwindowy - 8 as ::core::ffi::c_int,
            patch,
        );
        x += 8 as ::core::ffi::c_int;
    }
    patch = W_CacheLumpName(g, 
        b"brdr_b\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    x = 0 as ::core::ffi::c_int;
    while x < g.r_draw.scaledviewwidth {
        V_DrawPatch(g.alias(), g.r_draw.viewwindowx + x, g.r_draw.viewwindowy + g.r_draw.viewheight, patch);
        x += 8 as ::core::ffi::c_int;
    }
    patch = W_CacheLumpName(g, 
        b"brdr_l\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    y = 0 as ::core::ffi::c_int;
    while y < g.r_draw.viewheight {
        V_DrawPatch(g.alias(), 
            g.r_draw.viewwindowx - 8 as ::core::ffi::c_int,
            g.r_draw.viewwindowy + y,
            patch,
        );
        y += 8 as ::core::ffi::c_int;
    }
    patch = W_CacheLumpName(g, 
        b"brdr_r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    y = 0 as ::core::ffi::c_int;
    while y < g.r_draw.viewheight {
        V_DrawPatch(g.alias(), g.r_draw.viewwindowx + g.r_draw.scaledviewwidth, g.r_draw.viewwindowy + y, patch);
        y += 8 as ::core::ffi::c_int;
    }
    V_DrawPatch(g.alias(), 
        g.r_draw.viewwindowx - 8 as ::core::ffi::c_int,
        g.r_draw.viewwindowy - 8 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"brdr_tl\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatch(g.alias(), 
        g.r_draw.viewwindowx + g.r_draw.scaledviewwidth,
        g.r_draw.viewwindowy - 8 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"brdr_tr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatch(g.alias(), 
        g.r_draw.viewwindowx - 8 as ::core::ffi::c_int,
        g.r_draw.viewwindowy + g.r_draw.viewheight,
        W_CacheLumpName(g, 
            b"brdr_bl\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatch(g.alias(), 
        g.r_draw.viewwindowx + g.r_draw.scaledviewwidth,
        g.r_draw.viewwindowy + g.r_draw.viewheight,
        W_CacheLumpName(g, 
            b"brdr_br\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_RestoreBuffer(g);
}
#[no_mangle]
pub unsafe extern "C" fn R_VideoErase(g: &mut GameState, mut ofs: ::core::ffi::c_uint, mut count: ::core::ffi::c_int) {
    if !g.r_draw.background_buffer.is_null() {
        memcpy(
            g.i_video.I_VideoBuffer.offset(ofs as isize) as *mut ::core::ffi::c_void,
            g.r_draw.background_buffer.offset(ofs as isize) as *const ::core::ffi::c_void,
            count as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawViewBorder(g: &mut GameState) {
    let mut top: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut ofs: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if g.r_draw.scaledviewwidth == SCREENWIDTH {
        return;
    }
    top = (SCREENHEIGHT - SBARHEIGHT - g.r_draw.viewheight) / 2 as ::core::ffi::c_int;
    side = (SCREENWIDTH - g.r_draw.scaledviewwidth) / 2 as ::core::ffi::c_int;
    R_VideoErase(g, 0 as ::core::ffi::c_uint, top * SCREENWIDTH + side);
    ofs = (g.r_draw.viewheight + top) * SCREENWIDTH - side;
    R_VideoErase(g, ofs as ::core::ffi::c_uint, top * SCREENWIDTH + side);
    ofs = top * SCREENWIDTH + SCREENWIDTH - side;
    side <<= 1 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i < g.r_draw.viewheight {
        R_VideoErase(g, ofs as ::core::ffi::c_uint, side);
        ofs += SCREENWIDTH;
        i += 1;
    }
    V_MarkRect(g, 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        SCREENWIDTH,
        SCREENHEIGHT - SBARHEIGHT,
    );
}

pub struct RDrawState {
    pub viewimage: *mut byte,
    pub viewwidth: ::core::ffi::c_int,
    pub scaledviewwidth: ::core::ffi::c_int,
    pub viewheight: ::core::ffi::c_int,
    pub viewwindowx: ::core::ffi::c_int,
    pub viewwindowy: ::core::ffi::c_int,
    pub ylookup: [*mut byte; 832],
    pub columnofs: [::core::ffi::c_int; 1120],
    pub translations: [[byte; 256]; 3],
    pub background_buffer: *mut byte,
    pub dc_colormap: *mut lighttable_t,
    pub dc_x: ::core::ffi::c_int,
    pub dc_yl: ::core::ffi::c_int,
    pub dc_yh: ::core::ffi::c_int,
    pub dc_iscale: fixed_t,
    pub dc_texturemid: fixed_t,
    pub dc_source: *mut byte,
    pub dc_srcend: *mut byte,
    pub dccount: ::core::ffi::c_int,
    pub fuzzoffset: [::core::ffi::c_int; 50],
    pub fuzzpos: ::core::ffi::c_int,
    pub dc_translation: *mut byte,
    pub translationtables: *mut byte,
    pub ds_y: ::core::ffi::c_int,
    pub ds_x1: ::core::ffi::c_int,
    pub ds_x2: ::core::ffi::c_int,
    pub ds_colormap: *mut lighttable_t,
    pub ds_xfrac: fixed_t,
    pub ds_yfrac: fixed_t,
    pub ds_xstep: fixed_t,
    pub ds_ystep: fixed_t,
    pub ds_source: *mut byte,
    pub dscount: ::core::ffi::c_int,
}
impl RDrawState {
    pub const fn new() -> Self {
        Self {
            viewimage: ::core::ptr::null::<byte>() as *mut byte,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            ylookup: [::core::ptr::null::<byte>() as *mut byte; 832],
            columnofs: [0; 1120],
            translations: [[0; 256]; 3],
            background_buffer: ::core::ptr::null::<byte>() as *mut byte,
            dc_colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
            dc_x: 0,
            dc_yl: 0,
            dc_yh: 0,
            dc_iscale: 0,
            dc_texturemid: 0,
            dc_source: ::core::ptr::null::<byte>() as *mut byte,
            dc_srcend: ::core::ptr::null::<byte>() as *mut byte,
            dccount: 0,
            fuzzoffset: [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
],
            fuzzpos: 0 as ::core::ffi::c_int,
            dc_translation: ::core::ptr::null::<byte>() as *mut byte,
            translationtables: ::core::ptr::null::<byte>() as *mut byte,
            ds_y: 0,
            ds_x1: 0,
            ds_x2: 0,
            ds_colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
            ds_xfrac: 0,
            ds_yfrac: 0,
            ds_xstep: 0,
            ds_ystep: 0,
            ds_source: ::core::ptr::null::<byte>() as *mut byte,
            dscount: 0,
        }
    }
}
