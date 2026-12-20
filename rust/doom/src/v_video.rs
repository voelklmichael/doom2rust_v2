use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::i_video::{I_GetPaletteIndex};
use crate::src::m_bbox::{M_AddToBox};
use crate::src::m_misc::{M_FileExists, M_WriteFile, M_snprintf};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
#[no_mangle]
pub unsafe extern "C" fn V_MarkRect(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    if g.v_video.dest_screen == g.i_video.I_VideoBuffer {
        M_AddToBox(
            &raw mut g.v_video.dirtybox as *mut fixed_t,
            x as fixed_t,
            y as fixed_t,
        );
        M_AddToBox(
            &raw mut g.v_video.dirtybox as *mut fixed_t,
            x as fixed_t + width as fixed_t - 1 as fixed_t,
            y as fixed_t + height as fixed_t - 1 as fixed_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_CopyRect(g: &mut GameState, 
    mut srcx: ::core::ffi::c_int,
    mut srcy: ::core::ffi::c_int,
    mut source: *mut byte,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut destx: ::core::ffi::c_int,
    mut desty: ::core::ffi::c_int,
) {
    let mut src: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    if srcx < 0 as ::core::ffi::c_int
        || srcx + width > SCREENWIDTH
        || srcy < 0 as ::core::ffi::c_int
        || srcy + height > SCREENHEIGHT
        || destx < 0 as ::core::ffi::c_int
        || destx + width > SCREENWIDTH
        || desty < 0 as ::core::ffi::c_int
        || desty + height > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_CopyRect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    V_MarkRect(g, destx, desty, width, height);
    src = source
        .offset((SCREENWIDTH * srcy) as isize)
        .offset(srcx as isize);
    dest = g.v_video.dest_screen
        .offset((SCREENWIDTH * desty) as isize)
        .offset(destx as isize);
    while height > 0 as ::core::ffi::c_int {
        memcpy(
            dest as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            width as size_t,
        );
        src = src.offset(SCREENWIDTH as isize);
        dest = dest.offset(SCREENWIDTH as isize);
        height -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_SetPatchClipCallback(g: &mut GameState, mut func: vpatchclipfunc_t) {
    g.v_video.patchclip_callback = func;
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawPatch(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if g.v_video.patchclip_callback.is_some() {
        if g.v_video.patchclip_callback.expect("non-null function pointer")(g, patch, x, y) == 0 {
            return;
        }
    }
    if x < 0 as ::core::ffi::c_int
        || x + (*patch).width as ::core::ffi::c_int > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + (*patch).height as ::core::ffi::c_int > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawPatch x=%i y=%i patch.width=%i patch.height=%i topoffset=%i leftoffset=%i\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            x,
            y,
            (*patch).width as ::core::ffi::c_int,
            (*patch).height as ::core::ffi::c_int,
            (*patch).topoffset as ::core::ffi::c_int,
            (*patch).leftoffset as ::core::ffi::c_int,
        );
    }
    V_MarkRect(g, 
        x,
        y,
        (*patch).width as ::core::ffi::c_int,
        (*patch).height as ::core::ffi::c_int,
    );
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column =
            (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh0 = count;
                count = count - 1;
                if !(fresh0 != 0) {
                    break;
                }
                let fresh1 = source;
                source = source.offset(1);
                *dest = *fresh1;
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawPatchFlipped(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if g.v_video.patchclip_callback.is_some() {
        if g.v_video.patchclip_callback.expect("non-null function pointer")(g, patch, x, y) == 0 {
            return;
        }
    }
    if x < 0 as ::core::ffi::c_int
        || x + (*patch).width as ::core::ffi::c_int > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + (*patch).height as ::core::ffi::c_int > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawPatchFlipped\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    V_MarkRect(g, 
        x,
        y,
        (*patch).width as ::core::ffi::c_int,
        (*patch).height as ::core::ffi::c_int,
    );
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column = (patch as *mut byte)
            .offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset(((w - 1 as ::core::ffi::c_int - col) as isize)).read_unaligned() as isize)
            as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh2 = count;
                count = count - 1;
                if !(fresh2 != 0) {
                    break;
                }
                let fresh3 = source;
                source = source.offset(1);
                *dest = *fresh3;
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawPatchDirect(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    V_DrawPatch(g, x, y, patch);
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawTLPatch(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if x < 0 as ::core::ffi::c_int
        || x + (*patch).width as ::core::ffi::c_int > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + (*patch).height as ::core::ffi::c_int > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawTLPatch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column =
            (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh4 = count;
                count = count - 1;
                if !(fresh4 != 0) {
                    break;
                }
                let fresh5 = source;
                source = source.offset(1);
                *dest = *g.v_video.tinttable.offset(
                    (((*dest as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        + *fresh5 as ::core::ffi::c_int) as isize,
                );
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawXlaPatch(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if g.v_video.patchclip_callback.is_some() {
        if g.v_video.patchclip_callback.expect("non-null function pointer")(g, patch, x, y) == 0 {
            return;
        }
    }
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column =
            (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh10 = count;
                count = count - 1;
                if !(fresh10 != 0) {
                    break;
                }
                *dest = *g.v_video.xlatab.offset(
                    (*dest as ::core::ffi::c_int
                        + ((*source as ::core::ffi::c_int) << 8 as ::core::ffi::c_int))
                        as isize,
                );
                source = source.offset(1);
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawAltTLPatch(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if x < 0 as ::core::ffi::c_int
        || x + (*patch).width as ::core::ffi::c_int > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + (*patch).height as ::core::ffi::c_int > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawAltTLPatch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column =
            (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh6 = count;
                count = count - 1;
                if !(fresh6 != 0) {
                    break;
                }
                let fresh7 = source;
                source = source.offset(1);
                *dest = *g.v_video.tinttable.offset(
                    (((*dest as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        + *fresh7 as ::core::ffi::c_int) as isize,
                );
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawShadowedPatch(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut patch: *mut patch_t,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut desttop2: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest2: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut w: ::core::ffi::c_int = 0;
    y -= (*patch).topoffset as ::core::ffi::c_int;
    x -= (*patch).leftoffset as ::core::ffi::c_int;
    if x < 0 as ::core::ffi::c_int
        || x + (*patch).width as ::core::ffi::c_int > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + (*patch).height as ::core::ffi::c_int > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawShadowedPatch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    col = 0 as ::core::ffi::c_int;
    desttop = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    desttop2 = g.v_video.dest_screen
        .offset(((y + 2 as ::core::ffi::c_int) * SCREENWIDTH) as isize)
        .offset(x as isize)
        .offset(2 as ::core::ffi::c_int as isize);
    w = (*patch).width as ::core::ffi::c_int;
    while col < w {
        column =
            (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
        while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dest =
                desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            dest2 =
                desttop2.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
            count = (*column).length as ::core::ffi::c_int;
            loop {
                let fresh8 = count;
                count = count - 1;
                if !(fresh8 != 0) {
                    break;
                }
                *dest2 = *g.v_video.tinttable
                    .offset(((*dest2 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as isize);
                dest2 = dest2.offset(SCREENWIDTH as isize);
                let fresh9 = source;
                source = source.offset(1);
                *dest = *fresh9;
                dest = dest.offset(SCREENWIDTH as isize);
            }
            column = (column as *mut byte)
                .offset((*column).length as ::core::ffi::c_int as isize)
                .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
        }
        x += 1;
        col += 1;
        desttop = desttop.offset(1);
        desttop2 = desttop2.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_LoadTintTable(g: &mut GameState) {
    g.v_video.tinttable = W_CacheLumpName(g, 
        b"TINTTAB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut byte;
}
#[no_mangle]
pub unsafe extern "C" fn V_LoadXlaTable(g: &mut GameState) {
    g.v_video.xlatab = W_CacheLumpName(g, 
        b"XLATAB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut byte;
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawBlock(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut src: *mut byte,
) {
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    if x < 0 as ::core::ffi::c_int
        || x + width > SCREENWIDTH
        || y < 0 as ::core::ffi::c_int
        || y + height > SCREENHEIGHT
    {
        I_Error(g, 
            b"Bad V_DrawBlock\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    V_MarkRect(g, x, y, width, height);
    dest = g.v_video.dest_screen
        .offset((y * SCREENWIDTH) as isize)
        .offset(x as isize);
    loop {
        let fresh11 = height;
        height = height - 1;
        if !(fresh11 != 0) {
            break;
        }
        memcpy(
            dest as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            width as size_t,
        );
        src = src.offset(width as isize);
        dest = dest.offset(SCREENWIDTH as isize);
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawFilledBox(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut w: ::core::ffi::c_int,
    mut h: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) {
    let mut buf: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut buf1: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut x1: ::core::ffi::c_int = 0;
    let mut y1: ::core::ffi::c_int = 0;
    buf = g.i_video.I_VideoBuffer
        .offset((SCREENWIDTH * y) as isize)
        .offset(x as isize) as *mut uint8_t;
    y1 = 0 as ::core::ffi::c_int;
    while y1 < h {
        buf1 = buf;
        x1 = 0 as ::core::ffi::c_int;
        while x1 < w {
            let fresh12 = buf1;
            buf1 = buf1.offset(1);
            *fresh12 = c as uint8_t;
            x1 += 1;
        }
        buf = buf.offset(SCREENWIDTH as isize);
        y1 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawHorizLine(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut w: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) {
    let mut buf: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut x1: ::core::ffi::c_int = 0;
    buf = g.i_video.I_VideoBuffer
        .offset((SCREENWIDTH * y) as isize)
        .offset(x as isize) as *mut uint8_t;
    x1 = 0 as ::core::ffi::c_int;
    while x1 < w {
        let fresh13 = buf;
        buf = buf.offset(1);
        *fresh13 = c as uint8_t;
        x1 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawVertLine(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut h: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) {
    let mut buf: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut y1: ::core::ffi::c_int = 0;
    buf = g.i_video.I_VideoBuffer
        .offset((SCREENWIDTH * y) as isize)
        .offset(x as isize) as *mut uint8_t;
    y1 = 0 as ::core::ffi::c_int;
    while y1 < h {
        *buf = c as uint8_t;
        buf = buf.offset(SCREENWIDTH as isize);
        y1 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawBox(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut w: ::core::ffi::c_int,
    mut h: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) {
    V_DrawHorizLine(g, x, y, w, c);
    V_DrawHorizLine(g, x, y + h - 1 as ::core::ffi::c_int, w, c);
    V_DrawVertLine(g, x, y, h, c);
    V_DrawVertLine(g, x + w - 1 as ::core::ffi::c_int, y, h, c);
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawRawScreen(g: &mut GameState, mut raw: *mut byte) {
    memcpy(
        g.v_video.dest_screen as *mut ::core::ffi::c_void,
        raw as *const ::core::ffi::c_void,
        (SCREENWIDTH * SCREENHEIGHT) as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn V_Init() {}
#[no_mangle]
pub unsafe extern "C" fn V_UseBuffer(g: &mut GameState, mut buffer: *mut byte) {
    g.v_video.dest_screen = buffer;
}
#[no_mangle]
pub unsafe extern "C" fn V_RestoreBuffer(g: &mut GameState) {
    g.v_video.dest_screen = g.i_video.I_VideoBuffer;
}
#[no_mangle]
pub unsafe extern "C" fn WritePCXfile(g: &mut GameState, 
    mut filename: *mut ::core::ffi::c_char,
    mut data: *mut byte,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut palette: *mut byte,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut pcx: *mut pcx_t = ::core::ptr::null_mut::<pcx_t>();
    let mut pack: *mut byte = ::core::ptr::null_mut::<byte>();
    pcx = Z_Malloc(g, 
        width * height * 2 as ::core::ffi::c_int + 1000 as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut pcx_t;
    (*pcx).manufacturer = 0xa as ::core::ffi::c_char;
    (*pcx).version = 5 as ::core::ffi::c_char;
    (*pcx).encoding = 1 as ::core::ffi::c_char;
    (*pcx).bits_per_pixel = 8 as ::core::ffi::c_char;
    (*pcx).xmin = 0 as ::core::ffi::c_ushort;
    (*pcx).ymin = 0 as ::core::ffi::c_ushort;
    (*pcx).xmax =
        (width - 1 as ::core::ffi::c_int) as ::core::ffi::c_short as ::core::ffi::c_ushort;
    (*pcx).ymax =
        (height - 1 as ::core::ffi::c_int) as ::core::ffi::c_short as ::core::ffi::c_ushort;
    (*pcx).hres = width as ::core::ffi::c_short as ::core::ffi::c_ushort;
    (*pcx).vres = height as ::core::ffi::c_short as ::core::ffi::c_ushort;
    memset(
        &raw mut (*pcx).palette as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 48]>() as size_t,
    );
    (*pcx).color_planes = 1 as ::core::ffi::c_char;
    (*pcx).bytes_per_line = width as ::core::ffi::c_short as ::core::ffi::c_ushort;
    (*pcx).palette_type = 2 as ::core::ffi::c_int as ::core::ffi::c_short as ::core::ffi::c_ushort;
    memset(
        &raw mut (*pcx).filler as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 58]>() as size_t,
    );
    pack = &raw mut (*pcx).data as *mut byte;
    i = 0 as ::core::ffi::c_int;
    while i < width * height {
        if *data as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int != 0xc0 as ::core::ffi::c_int {
            let fresh14 = data;
            data = data.offset(1);
            let fresh15 = pack;
            pack = pack.offset(1);
            *fresh15 = *fresh14;
        } else {
            let fresh16 = pack;
            pack = pack.offset(1);
            *fresh16 = 0xc1 as byte;
            let fresh17 = data;
            data = data.offset(1);
            let fresh18 = pack;
            pack = pack.offset(1);
            *fresh18 = *fresh17;
        }
        i += 1;
    }
    let fresh19 = pack;
    pack = pack.offset(1);
    *fresh19 = 0xc as byte;
    i = 0 as ::core::ffi::c_int;
    while i < 768 as ::core::ffi::c_int {
        let fresh20 = palette;
        palette = palette.offset(1);
        let fresh21 = pack;
        pack = pack.offset(1);
        *fresh21 = *fresh20;
        i += 1;
    }
    length = pack.offset_from(pcx as *mut byte) as ::core::ffi::c_long as ::core::ffi::c_int;
    M_WriteFile(filename, pcx as *mut ::core::ffi::c_void, length);
    Z_Free(g, pcx as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn V_ScreenShot(g: &mut GameState, mut format: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    let mut lbmname: [::core::ffi::c_char; 16] = [0; 16];
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    ext = b"pcx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i <= 99 as ::core::ffi::c_int {
        M_snprintf(
            &raw mut lbmname as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
            format,
            i,
            ext,
        );
        if M_FileExists(&raw mut lbmname as *mut ::core::ffi::c_char) == 0 {
            break;
        }
        i += 1;
    }
    if i == 100 as ::core::ffi::c_int {
        I_Error(g, 
            b"V_ScreenShot: Couldn't create a PCX\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    WritePCXfile(g.alias(), 
        &raw mut lbmname as *mut ::core::ffi::c_char,
        g.i_video.I_VideoBuffer,
        SCREENWIDTH,
        SCREENHEIGHT,
        W_CacheLumpName(g, 
            b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut byte,
    );
}
#[no_mangle]
pub unsafe extern "C" fn V_DrawMouseSpeedBox(g: &mut GameState, mut speed: ::core::ffi::c_int) {
    let mut bgcolor: ::core::ffi::c_int = 0;
    let mut bordercolor: ::core::ffi::c_int = 0;
    let mut red: ::core::ffi::c_int = 0;
    let mut black: ::core::ffi::c_int = 0;
    let mut white: ::core::ffi::c_int = 0;
    let mut yellow: ::core::ffi::c_int = 0;
    let mut box_x: ::core::ffi::c_int = 0;
    let mut box_y: ::core::ffi::c_int = 0;
    let mut original_speed: ::core::ffi::c_int = 0;
    let mut redline_x: ::core::ffi::c_int = 0;
    let mut linelen: ::core::ffi::c_int = 0;
    bgcolor = I_GetPaletteIndex(g,
        0x77 as ::core::ffi::c_int,
        0x77 as ::core::ffi::c_int,
        0x77 as ::core::ffi::c_int,
    );
    bordercolor = I_GetPaletteIndex(g,
        0x55 as ::core::ffi::c_int,
        0x55 as ::core::ffi::c_int,
        0x55 as ::core::ffi::c_int,
    );
    red = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    black = I_GetPaletteIndex(g,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    yellow = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    white = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
    );
    if g.i_video.usemouse == 0
        || fabs(
            (g.i_video.mouse_acceleration - 1 as ::core::ffi::c_int as ::core::ffi::c_float)
                as ::core::ffi::c_double,
        ) < 0.01f64
    {
        return;
    }
    box_x = SCREENWIDTH - MOUSE_SPEED_BOX_WIDTH - 10 as ::core::ffi::c_int;
    box_y = 15 as ::core::ffi::c_int;
    V_DrawFilledBox(g, 
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bgcolor,
    );
    V_DrawBox(g, 
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bordercolor,
    );
    redline_x = MOUSE_SPEED_BOX_WIDTH / 3 as ::core::ffi::c_int;
    if speed < g.i_video.mouse_threshold {
        original_speed = speed;
    } else {
        original_speed = speed - g.i_video.mouse_threshold;
        original_speed =
            (original_speed as ::core::ffi::c_float / g.i_video.mouse_acceleration) as ::core::ffi::c_int;
        original_speed += g.i_video.mouse_threshold;
    }
    linelen = original_speed * redline_x / g.i_video.mouse_threshold;
    if linelen > MOUSE_SPEED_BOX_WIDTH - 1 as ::core::ffi::c_int {
        linelen = MOUSE_SPEED_BOX_WIDTH - 1 as ::core::ffi::c_int;
    }
    V_DrawHorizLine(g, 
        box_x + 1 as ::core::ffi::c_int,
        box_y + 4 as ::core::ffi::c_int,
        MOUSE_SPEED_BOX_WIDTH - 2 as ::core::ffi::c_int,
        black,
    );
    if linelen < redline_x {
        V_DrawHorizLine(g, 
            box_x + 1 as ::core::ffi::c_int,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            linelen,
            white,
        );
    } else {
        V_DrawHorizLine(g, 
            box_x + 1 as ::core::ffi::c_int,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            redline_x,
            white,
        );
        V_DrawHorizLine(g, 
            box_x + redline_x,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            linelen - redline_x,
            yellow,
        );
    }
    V_DrawVertLine(g, 
        box_x + redline_x,
        box_y + 1 as ::core::ffi::c_int,
        MOUSE_SPEED_BOX_HEIGHT - 2 as ::core::ffi::c_int,
        red,
    );
}

pub struct VVideoState {
    pub tinttable: *mut byte,
    pub xlatab: *mut byte,
    pub dest_screen: *mut byte,
    pub dirtybox: [::core::ffi::c_int; 4],
    pub patchclip_callback: vpatchclipfunc_t,
}
impl VVideoState {
    pub const fn new() -> Self {
        Self {
            tinttable: ::core::ptr::null::<byte>() as *mut byte,
            xlatab: ::core::ptr::null::<byte>() as *mut byte,
            dest_screen: ::core::ptr::null::<byte>() as *mut byte,
            dirtybox: [0; 4],
            patchclip_callback: None,
        }
    }
}
