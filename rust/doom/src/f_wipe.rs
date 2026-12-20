use crate::types::*;
use crate::src::i_video::{I_ReadScreen};
use crate::src::m_random::{M_Random};
use crate::src::v_video::{V_DrawBlock, V_MarkRect};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_shittyColMajorXform(g: &mut GameState, 
    mut array: *mut ::core::ffi::c_short,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y_0: ::core::ffi::c_int = 0;
    let mut dest: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    dest = Z_Malloc(g, 
        width * height * 2 as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_short;
    y_0 = 0 as ::core::ffi::c_int;
    while y_0 < height {
        x = 0 as ::core::ffi::c_int;
        while x < width {
            *dest.offset((x * height + y_0) as isize) = *array.offset((y_0 * width + x) as isize);
            x += 1;
        }
        y_0 += 1;
    }
    memcpy(
        array as *mut ::core::ffi::c_void,
        dest as *const ::core::ffi::c_void,
        (width * height * 2 as ::core::ffi::c_int) as size_t,
    );
    Z_Free(g, dest as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn wipe_initColorXForm(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    memcpy(
        g.f_wipe.wipe_scr as *mut ::core::ffi::c_void,
        g.f_wipe.wipe_scr_start as *const ::core::ffi::c_void,
        (width * height) as size_t,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_doColorXForm(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut changed: boolean = 0;
    let mut w: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut e: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut newval: ::core::ffi::c_int = 0;
    changed = false_0 as boolean;
    w = g.f_wipe.wipe_scr;
    e = g.f_wipe.wipe_scr_end;
    while w != g.f_wipe.wipe_scr.offset((width * height) as isize) {
        if *w as ::core::ffi::c_int != *e as ::core::ffi::c_int {
            if *w as ::core::ffi::c_int > *e as ::core::ffi::c_int {
                newval = *w as ::core::ffi::c_int - ticks;
                if newval < *e as ::core::ffi::c_int {
                    *w = *e;
                } else {
                    *w = newval as byte;
                }
                changed = true_0 as boolean;
            } else if (*w as ::core::ffi::c_int) < *e as ::core::ffi::c_int {
                newval = *w as ::core::ffi::c_int + ticks;
                if newval > *e as ::core::ffi::c_int {
                    *w = *e;
                } else {
                    *w = newval as byte;
                }
                changed = true_0 as boolean;
            }
        }
        w = w.offset(1);
        e = e.offset(1);
    }
    return (changed == 0) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_exitColorXForm(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_initMelt(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_int = 0;
    memcpy(
        g.f_wipe.wipe_scr as *mut ::core::ffi::c_void,
        g.f_wipe.wipe_scr_start as *const ::core::ffi::c_void,
        (width * height) as size_t,
    );
    wipe_shittyColMajorXform(g.alias(), 
        g.f_wipe.wipe_scr_start as *mut ::core::ffi::c_short,
        width / 2 as ::core::ffi::c_int,
        height,
    );
    wipe_shittyColMajorXform(g.alias(), 
        g.f_wipe.wipe_scr_end as *mut ::core::ffi::c_short,
        width / 2 as ::core::ffi::c_int,
        height,
    );
    g.f_wipe.y = Z_Malloc(g, 
        (width as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_int;
    *g.f_wipe.y.offset(0 as ::core::ffi::c_int as isize) = -(M_Random(g) % 16 as ::core::ffi::c_int);
    i = 1 as ::core::ffi::c_int;
    while i < width {
        r = M_Random(g) % 3 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        *g.f_wipe.y.offset(i as isize) = *g.f_wipe.y.offset((i - 1 as ::core::ffi::c_int) as isize) + r;
        if *g.f_wipe.y.offset(i as isize) > 0 as ::core::ffi::c_int {
            *g.f_wipe.y.offset(i as isize) = 0 as ::core::ffi::c_int;
        } else if *g.f_wipe.y.offset(i as isize) == -(16 as ::core::ffi::c_int) {
            *g.f_wipe.y.offset(i as isize) = -(15 as ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_doMelt(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut s: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut d: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut done: boolean = true_0 as boolean;
    width /= 2 as ::core::ffi::c_int;
    loop {
        let fresh0 = ticks;
        ticks = ticks - 1;
        if !(fresh0 != 0) {
            break;
        }
        i = 0 as ::core::ffi::c_int;
        while i < width {
            if *g.f_wipe.y.offset(i as isize) < 0 as ::core::ffi::c_int {
                let ref mut fresh1 = *g.f_wipe.y.offset(i as isize);
                *fresh1 += 1;
                done = false_0 as boolean;
            } else if *g.f_wipe.y.offset(i as isize) < height {
                dy = if *g.f_wipe.y.offset(i as isize) < 16 as ::core::ffi::c_int {
                    *g.f_wipe.y.offset(i as isize) + 1 as ::core::ffi::c_int
                } else {
                    8 as ::core::ffi::c_int
                };
                if *g.f_wipe.y.offset(i as isize) + dy >= height {
                    dy = height - *g.f_wipe.y.offset(i as isize);
                }
                s = (g.f_wipe.wipe_scr_end as *mut ::core::ffi::c_short)
                    .offset((i * height + *g.f_wipe.y.offset(i as isize)) as isize)
                    as *mut ::core::ffi::c_short;
                d = (g.f_wipe.wipe_scr as *mut ::core::ffi::c_short)
                    .offset((*g.f_wipe.y.offset(i as isize) * width + i) as isize)
                    as *mut ::core::ffi::c_short;
                idx = 0 as ::core::ffi::c_int;
                j = dy;
                while j != 0 {
                    let fresh2 = s;
                    s = s.offset(1);
                    *d.offset(idx as isize) = *fresh2;
                    idx += width;
                    j -= 1;
                }
                *g.f_wipe.y.offset(i as isize) += dy;
                s = (g.f_wipe.wipe_scr_start as *mut ::core::ffi::c_short).offset((i * height) as isize)
                    as *mut ::core::ffi::c_short;
                d = (g.f_wipe.wipe_scr as *mut ::core::ffi::c_short)
                    .offset((*g.f_wipe.y.offset(i as isize) * width + i) as isize)
                    as *mut ::core::ffi::c_short;
                idx = 0 as ::core::ffi::c_int;
                j = height - *g.f_wipe.y.offset(i as isize);
                while j != 0 {
                    let fresh3 = s;
                    s = s.offset(1);
                    *d.offset(idx as isize) = *fresh3;
                    idx += width;
                    j -= 1;
                }
                done = false_0 as boolean;
            }
            i += 1;
        }
    }
    return done as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_exitMelt(g: &mut GameState, 
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    Z_Free(g.alias(), g.f_wipe.y as *mut ::core::ffi::c_void);
    Z_Free(g.alias(), g.f_wipe.wipe_scr_start as *mut ::core::ffi::c_void);
    Z_Free(g.alias(), g.f_wipe.wipe_scr_end as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_StartScreen(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y_0: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    g.f_wipe.wipe_scr_start = Z_Malloc(g, 
        SCREENWIDTH * SCREENHEIGHT,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut byte;
    I_ReadScreen(g.alias(), g.f_wipe.wipe_scr_start);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_EndScreen(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y_0: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    g.f_wipe.wipe_scr_end = Z_Malloc(g, 
        SCREENWIDTH * SCREENHEIGHT,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut byte;
    I_ReadScreen(g.alias(), g.f_wipe.wipe_scr_end);
    V_DrawBlock(g.alias(), x, y_0, width, height, g.f_wipe.wipe_scr_start);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn wipe_ScreenWipe(g: &mut GameState, 
    mut wipeno: ::core::ffi::c_int,
    mut x: ::core::ffi::c_int,
    mut y_0: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut ticks: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut rc: ::core::ffi::c_int = 0;
    static mut wipes: [Option<
        unsafe extern "C" fn(&mut GameState, 
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >; 6] = unsafe {
        [
            Some(
                wipe_initColorXForm
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            Some(
                wipe_doColorXForm
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            Some(
                wipe_exitColorXForm
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            Some(
                wipe_initMelt
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            Some(
                wipe_doMelt
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            Some(
                wipe_exitMelt
                    as unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
        ]
    };
    if g.f_wipe.go == 0 {
        g.f_wipe.go = 1 as boolean;
        g.f_wipe.wipe_scr = g.i_video.I_VideoBuffer;
        Some(
            (*(&raw mut wipes
                as *mut Option<
                    unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
                >)
                .offset((wipeno * 3 as ::core::ffi::c_int) as isize))
            .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(g, width, height, ticks);
    }
    V_MarkRect(g, 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        width,
        height,
    );
    rc = Some(
        (*(&raw mut wipes
            as *mut Option<
                unsafe extern "C" fn(&mut GameState, 
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >)
            .offset((wipeno * 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize))
        .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")(g, width, height, ticks);
    if rc != 0 {
        g.f_wipe.go = 0 as boolean;
        Some(
            (*(&raw mut wipes
                as *mut Option<
                    unsafe extern "C" fn(&mut GameState, 
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
                >)
                .offset((wipeno * 3 as ::core::ffi::c_int + 2 as ::core::ffi::c_int) as isize))
            .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(g, width, height, ticks);
    }
    return (g.f_wipe.go == 0) as ::core::ffi::c_int;
}

pub struct FWipeState {
    pub go: boolean,
    pub wipe_scr_start: *mut byte,
    pub wipe_scr_end: *mut byte,
    pub wipe_scr: *mut byte,
    pub y: *mut ::core::ffi::c_int,
}
impl FWipeState {
    pub const fn new() -> Self {
        Self {
            go: 0 as boolean,
            wipe_scr_start: ::core::ptr::null::<byte>() as *mut byte,
            wipe_scr_end: ::core::ptr::null::<byte>() as *mut byte,
            wipe_scr: ::core::ptr::null::<byte>() as *mut byte,
            y: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        }
    }
}
