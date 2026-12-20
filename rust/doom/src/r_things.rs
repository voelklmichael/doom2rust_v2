use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_main::{R_PointOnSegSide, R_PointToAngle};
use crate::src::r_segs::{R_RenderMaskedSegRange};
use crate::src::w_wad::{W_CacheLumpNum, W_GetNumForName};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn W_LumpLength(g: &mut GameState, lump: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn R_InstallSpriteLump(g: &mut GameState, 
    mut lump: ::core::ffi::c_int,
    mut frame: ::core::ffi::c_uint,
    mut rotation: ::core::ffi::c_uint,
    mut flipped: boolean,
) {
    let mut r: ::core::ffi::c_int = 0;
    if frame >= 29 as ::core::ffi::c_uint || rotation > 8 as ::core::ffi::c_uint {
        I_Error(g, 
            b"R_InstallSpriteLump: Bad frame characters in lump %i\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            lump,
        );
    }
    if frame as ::core::ffi::c_int > g.r_things.maxframe {
        g.r_things.maxframe = frame as ::core::ffi::c_int;
    }
    if rotation == 0 as ::core::ffi::c_uint {
        if g.r_things.sprtemp[frame as usize].rotate == false_0 as boolean {
            I_Error(g.alias(), 
                b"R_InitSprites: Sprite %s frame %c has multip rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                g.r_things.spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        if g.r_things.sprtemp[frame as usize].rotate == true_0 as boolean {
            I_Error(g.alias(), 
                b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                g.r_things.spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        g.r_things.sprtemp[frame as usize].rotate = false_0 as boolean;
        r = 0 as ::core::ffi::c_int;
        while r < 8 as ::core::ffi::c_int {
            g.r_things.sprtemp[frame as usize].lump[r as usize] =
                (lump - g.r_data.firstspritelump) as ::core::ffi::c_short;
            g.r_things.sprtemp[frame as usize].flip[r as usize] = flipped as byte;
            r += 1;
        }
        return;
    }
    if g.r_things.sprtemp[frame as usize].rotate == false_0 as boolean {
        I_Error(g.alias(), 
            b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            g.r_things.spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
        );
    }
    g.r_things.sprtemp[frame as usize].rotate = true_0 as boolean;
    rotation = rotation.wrapping_sub(1);
    if g.r_things.sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
        != -(1 as ::core::ffi::c_int)
    {
        I_Error(g.alias(), 
            b"R_InitSprites: Sprite %s : %c : %c has two lumps mapped to it\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            g.r_things.spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            ('1' as i32 as ::core::ffi::c_uint).wrapping_add(rotation),
        );
    }
    g.r_things.sprtemp[frame as usize].lump[rotation as usize] =
        (lump - g.r_data.firstspritelump) as ::core::ffi::c_short;
    g.r_things.sprtemp[frame as usize].flip[rotation as usize] = flipped as byte;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitSpriteDefs(g: &mut GameState, mut namelist: *mut *mut ::core::ffi::c_char) {
    let mut check: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut frame: ::core::ffi::c_int = 0;
    let mut rotation: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut patched: ::core::ffi::c_int = 0;
    check = namelist;
    while !(*check).is_null() {
        check = check.offset(1);
    }
    g.r_things.numsprites = check.offset_from(namelist) as ::core::ffi::c_long as ::core::ffi::c_int;
    if g.r_things.numsprites == 0 {
        return;
    }
    g.r_things.sprites = Z_Malloc(g.alias(), 
        (g.r_things.numsprites as usize).wrapping_mul(::core::mem::size_of::<spritedef_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut spritedef_t;
    start = g.r_data.firstspritelump - 1 as ::core::ffi::c_int;
    end = g.r_data.lastspritelump + 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_things.numsprites {
        g.r_things.spritename = *namelist.offset(i as isize);
        memset(
            &raw mut g.r_things.sprtemp as *mut spriteframe_t as *mut ::core::ffi::c_void,
            -(1 as ::core::ffi::c_int),
            ::core::mem::size_of::<[spriteframe_t; 29]>() as size_t,
        );
        g.r_things.maxframe = -(1 as ::core::ffi::c_int);
        l = start + 1 as ::core::ffi::c_int;
        while l < end {
            if strncasecmp(
                &raw mut (*g.w_wad.lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
                g.r_things.spritename,
                4 as size_t,
            ) == 0
            {
                frame = (*g.w_wad.lumpinfo.offset(l as isize)).name[4 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - 'A' as i32;
                rotation = (*g.w_wad.lumpinfo.offset(l as isize)).name[5 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - '0' as i32;
                if g.doomstat.modifiedgame != 0 {
                    patched = W_GetNumForName(g.alias(), 
                        &raw mut (*g.w_wad.lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
                    );
                } else {
                    patched = l;
                }
                R_InstallSpriteLump(g, 
                    patched,
                    frame as ::core::ffi::c_uint,
                    rotation as ::core::ffi::c_uint,
                    false_0 as boolean,
                );
                if (*g.w_wad.lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize] != 0 {
                    frame = (*g.w_wad.lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        - 'A' as i32;
                    rotation = (*g.w_wad.lumpinfo.offset(l as isize)).name[7 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        - '0' as i32;
                    R_InstallSpriteLump(g, 
                        l,
                        frame as ::core::ffi::c_uint,
                        rotation as ::core::ffi::c_uint,
                        true_0 as boolean,
                    );
                }
            }
            l += 1;
        }
        if g.r_things.maxframe == -(1 as ::core::ffi::c_int) {
            (*g.r_things.sprites.offset(i as isize)).numframes = 0 as ::core::ffi::c_int;
        } else {
            g.r_things.maxframe += 1;
            frame = 0 as ::core::ffi::c_int;
            while frame < g.r_things.maxframe {
                match g.r_things.sprtemp[frame as usize].rotate as ::core::ffi::c_int {
                    -1 => {
                        I_Error(g.alias(), 
                            b"R_InitSprites: No patches found for %s frame %c\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            g.r_things.spritename,
                            frame + 'A' as i32,
                        );
                    }
                    1 => {
                        rotation = 0 as ::core::ffi::c_int;
                        while rotation < 8 as ::core::ffi::c_int {
                            if g.r_things.sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
                                == -(1 as ::core::ffi::c_int)
                            {
                                I_Error(g.alias(), 
                                    b"R_InitSprites: Sprite %s frame %c is missing rotations\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    g.r_things.spritename,
                                    frame + 'A' as i32,
                                );
                            }
                            rotation += 1;
                        }
                    }
                    0 | _ => {}
                }
                frame += 1;
            }
            (*g.r_things.sprites.offset(i as isize)).numframes = g.r_things.maxframe;
            let ref mut fresh1 = (*g.r_things.sprites.offset(i as isize)).spriteframes;
            *fresh1 = Z_Malloc(g.alias(), 
                (g.r_things.maxframe as usize).wrapping_mul(::core::mem::size_of::<spriteframe_t>() as usize)
                    as ::core::ffi::c_int,
                PU_STATIC as ::core::ffi::c_int,
                NULL,
            ) as *mut spriteframe_t;
            memcpy(
                (*g.r_things.sprites.offset(i as isize)).spriteframes as *mut ::core::ffi::c_void,
                &raw mut g.r_things.sprtemp as *mut spriteframe_t as *const ::core::ffi::c_void,
                (g.r_things.maxframe as size_t)
                    .wrapping_mul(::core::mem::size_of::<spriteframe_t>() as size_t),
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitSprites(g: &mut GameState, mut namelist: *mut *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < SCREENWIDTH {
        g.r_things.negonearray[i as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        i += 1;
    }
    R_InitSpriteDefs(g, namelist);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearSprites(g: &mut GameState) {
    g.r_things.vissprite_p = &raw mut g.r_things.vissprites as *mut vissprite_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_NewVisSprite(g: &mut GameState) -> *mut vissprite_t {
    if g.r_things.vissprite_p
        == (&raw mut g.r_things.vissprites as *mut vissprite_t).offset(MAXVISSPRITES as isize)
            as *mut vissprite_t
    {
        return &raw mut g.r_things.overflowsprite;
    }
    g.r_things.vissprite_p = g.r_things.vissprite_p.offset(1);
    return g.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize));
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawMaskedColumn(g: &mut GameState, mut column: *mut column_t) {
    let mut topscreen: ::core::ffi::c_int = 0;
    let mut bottomscreen: ::core::ffi::c_int = 0;
    let mut basetexturemid: fixed_t = 0;
    basetexturemid = g.r_draw.dc_texturemid;
    while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
        topscreen = g.r_things.sprtopscreen as ::core::ffi::c_int
            + g.r_things.spryscale as ::core::ffi::c_int * (*column).topdelta as ::core::ffi::c_int;
        bottomscreen =
            topscreen + g.r_things.spryscale as ::core::ffi::c_int * (*column).length as ::core::ffi::c_int;
        g.r_draw.dc_yl = topscreen + FRACUNIT - 1 as ::core::ffi::c_int >> FRACBITS;
        g.r_draw.dc_yh = bottomscreen - 1 as ::core::ffi::c_int >> FRACBITS;
        if g.r_draw.dc_yh >= *g.r_things.mfloorclip.offset(g.r_draw.dc_x as isize) as ::core::ffi::c_int {
            g.r_draw.dc_yh =
                *g.r_things.mfloorclip.offset(g.r_draw.dc_x as isize) as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if g.r_draw.dc_yl <= *g.r_things.mceilingclip.offset(g.r_draw.dc_x as isize) as ::core::ffi::c_int {
            g.r_draw.dc_yl =
                *g.r_things.mceilingclip.offset(g.r_draw.dc_x as isize) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if g.r_draw.dc_yl <= g.r_draw.dc_yh {
            g.r_draw.dc_source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            g.r_draw.dc_texturemid = (basetexturemid as ::core::ffi::c_int
                - (((*column).topdelta as ::core::ffi::c_int) << FRACBITS))
                as fixed_t;
            g.r_main.colfunc.expect("non-null function pointer")(g);
        }
        column = (column as *mut byte)
            .offset((*column).length as ::core::ffi::c_int as isize)
            .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
    }
    g.r_draw.dc_texturemid = basetexturemid;
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawVisSprite(g: &mut GameState, 
    mut vis: *mut vissprite_t,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut texturecolumn: ::core::ffi::c_int = 0;
    let mut frac: fixed_t = 0;
    let mut patch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    patch = W_CacheLumpNum(g.alias(), 
        (*vis).patch + g.r_data.firstspritelump,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    g.r_draw.dc_srcend = (patch as *mut byte).offset(W_LumpLength(g.alias(), (*vis).patch + g.r_data.firstspritelump) as isize);
    g.r_draw.dc_colormap = (*vis).colormap;
    if g.r_draw.dc_colormap.is_null() {
        g.r_main.colfunc = g.r_main.fuzzcolfunc;
    } else if (*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int != 0 {
        g.r_main.colfunc = g.r_main.transcolfunc;
        g.r_draw.dc_translation = g.r_draw.translationtables
            .offset(-(256 as ::core::ffi::c_int as isize))
            .offset(
                (((*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int)
                    >> MF_TRANSSHIFT as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    as isize,
            );
    }
    g.r_draw.dc_iscale = (abs((*vis).xiscale as ::core::ffi::c_int) >> g.r_main.detailshift) as fixed_t;
    g.r_draw.dc_texturemid = (*vis).texturemid;
    frac = (*vis).startfrac;
    g.r_things.spryscale = (*vis).scale;
    g.r_things.sprtopscreen = g.r_main.centeryfrac - FixedMul(g.r_draw.dc_texturemid, g.r_things.spryscale);
    g.r_draw.dc_x = (*vis).x1;
    while g.r_draw.dc_x <= (*vis).x2 {
        texturecolumn = (frac >> FRACBITS) as ::core::ffi::c_int;
        if texturecolumn < 0 as ::core::ffi::c_int
            || texturecolumn >= (*patch).width as ::core::ffi::c_int
        {
            I_Error(g, 
                b"R_DrawSpriteRange: bad texturecolumn\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        column = (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((texturecolumn as isize)).read_unaligned() as isize)
            as *mut column_t;
        R_DrawMaskedColumn(g, column);
        g.r_draw.dc_x += 1;
        frac += (*vis).xiscale;
    }
    g.r_draw.dc_srcend = ::core::ptr::null_mut::<byte>();
    g.r_main.colfunc = g.r_main.basecolfunc;
}
#[no_mangle]
pub unsafe extern "C" fn R_ProjectSprite(g: &mut GameState, mut thing: *mut mobj_t) {
    let mut tr_x: fixed_t = 0;
    let mut tr_y: fixed_t = 0;
    let mut gxt: fixed_t = 0;
    let mut gyt: fixed_t = 0;
    let mut tx: fixed_t = 0;
    let mut tz: fixed_t = 0;
    let mut xscale: fixed_t = 0;
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut sprdef: *mut spritedef_t = ::core::ptr::null_mut::<spritedef_t>();
    let mut sprframe: *mut spriteframe_t = ::core::ptr::null_mut::<spriteframe_t>();
    let mut lump: ::core::ffi::c_int = 0;
    let mut rot: ::core::ffi::c_uint = 0;
    let mut flip: boolean = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut vis: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut ang: angle_t = 0;
    let mut iscale: fixed_t = 0;
    tr_x = (*thing).x - g.r_main.viewx;
    tr_y = (*thing).y - g.r_main.viewy;
    gxt = FixedMul(tr_x, g.r_main.viewcos);
    gyt = -FixedMul(tr_y, g.r_main.viewsin);
    tz = gxt - gyt;
    if tz < MINZ {
        return;
    }
    xscale = FixedDiv(g.r_main.projection, tz);
    gxt = -FixedMul(tr_x, g.r_main.viewsin);
    gyt = FixedMul(tr_y, g.r_main.viewcos);
    tx = -(gyt + gxt);
    if abs(tx as ::core::ffi::c_int) > tz << 2 as ::core::ffi::c_int {
        return;
    }
    if (*thing).sprite as ::core::ffi::c_uint >= g.r_things.numsprites as ::core::ffi::c_uint {
        I_Error(g, 
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*thing).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = g.r_things.sprites.offset((*thing).sprite as isize) as *mut spritedef_t;
    if (*thing).frame & FF_FRAMEMASK >= (*sprdef).numframes {
        I_Error(g, 
            b"R_ProjectSprite: invalid sprite frame %i : %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*thing).sprite as ::core::ffi::c_uint,
            (*thing).frame,
        );
    }
    sprframe = (*sprdef)
        .spriteframes
        .offset(((*thing).frame & FF_FRAMEMASK) as isize) as *mut spriteframe_t;
    if (*sprframe).rotate != 0 {
        ang = R_PointToAngle(g, (*thing).x, (*thing).y);
        rot = (ang as ::core::ffi::c_uint)
            .wrapping_sub((*thing).angle as ::core::ffi::c_uint)
            .wrapping_add(
                ((ANG45 / 2 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                    .wrapping_mul(9 as ::core::ffi::c_uint),
            )
            >> 29 as ::core::ffi::c_int;
        lump = (*sprframe).lump[rot as usize] as ::core::ffi::c_int;
        flip = (*sprframe).flip[rot as usize] as boolean;
    } else {
        lump = (*sprframe).lump[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        flip = (*sprframe).flip[0 as ::core::ffi::c_int as usize] as boolean;
    }
    tx -= *g.r_data.spriteoffset.offset(lump as isize);
    x1 = (g.r_main.centerxfrac + FixedMul(tx, xscale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > g.r_draw.viewwidth {
        return;
    }
    tx += *g.r_data.spritewidth.offset(lump as isize);
    x2 = (g.r_main.centerxfrac as ::core::ffi::c_int + FixedMul(tx, xscale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = R_NewVisSprite(g);
    (*vis).mobjflags = (*thing).flags;
    (*vis).scale = xscale << g.r_main.detailshift;
    (*vis).gx = (*thing).x;
    (*vis).gy = (*thing).y;
    (*vis).gz = (*thing).z;
    (*vis).gzt = (*thing).z + *g.r_data.spritetopoffset.offset(lump as isize);
    (*vis).texturemid = (*vis).gzt - g.r_main.viewz;
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= g.r_draw.viewwidth {
        g.r_draw.viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    iscale = FixedDiv(FRACUNIT, xscale);
    if flip != 0 {
        (*vis).startfrac = (*g.r_data.spritewidth.offset(lump as isize) as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as fixed_t;
        (*vis).xiscale = -iscale;
    } else {
        (*vis).startfrac = 0 as ::core::ffi::c_int as fixed_t;
        (*vis).xiscale = iscale;
    }
    if (*vis).x1 > x1 {
        (*vis).startfrac += (*vis).xiscale as ::core::ffi::c_int * ((*vis).x1 - x1);
    }
    (*vis).patch = lump;
    if (*thing).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        (*vis).colormap = ::core::ptr::null_mut::<lighttable_t>();
    } else if !g.r_main.fixedcolormap.is_null() {
        (*vis).colormap = g.r_main.fixedcolormap;
    } else if (*thing).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = g.r_data.colormaps;
    } else {
        index = (xscale >> LIGHTSCALESHIFT - g.r_main.detailshift) as ::core::ffi::c_int;
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1 as ::core::ffi::c_int;
        }
        (*vis).colormap = *g.r_things.spritelights.offset(index as isize);
    };
}
#[no_mangle]
pub unsafe extern "C" fn R_AddSprites(g: &mut GameState, mut sec: *mut sector_t) {
    let mut thing: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut lightnum: ::core::ffi::c_int = 0;
    if (*sec).validcount == g.r_main.validcount {
        return;
    }
    (*sec).validcount = g.r_main.validcount;
    lightnum = ((*sec).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + g.r_main.extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    thing = (*sec).thinglist;
    while !thing.is_null() {
        R_ProjectSprite(g, thing);
        thing = (*thing).snext as *mut mobj_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPSprite(g: &mut GameState, mut psp: *mut pspdef_t) {
    let mut tx: fixed_t = 0;
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut sprdef: *mut spritedef_t = ::core::ptr::null_mut::<spritedef_t>();
    let mut sprframe: *mut spriteframe_t = ::core::ptr::null_mut::<spriteframe_t>();
    let mut lump: ::core::ffi::c_int = 0;
    let mut flip: boolean = 0;
    let mut vis: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut avis: vissprite_t = vissprite_s {
        prev: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
        next: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
        x1: 0,
        x2: 0,
        gx: 0,
        gy: 0,
        gz: 0,
        gzt: 0,
        startfrac: 0,
        scale: 0,
        xiscale: 0,
        texturemid: 0,
        patch: 0,
        colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
        mobjflags: 0,
    };
    if (*(*psp).state).sprite as ::core::ffi::c_uint >= g.r_things.numsprites as ::core::ffi::c_uint {
        I_Error(g, 
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(*psp).state).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = g.r_things.sprites.offset((*(*psp).state).sprite as isize) as *mut spritedef_t;
    if (*(*psp).state).frame & FF_FRAMEMASK >= (*sprdef).numframes {
        I_Error(g, 
            b"R_ProjectSprite: invalid sprite frame %i : %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(*psp).state).sprite as ::core::ffi::c_uint,
            (*(*psp).state).frame,
        );
    }
    sprframe = (*sprdef)
        .spriteframes
        .offset(((*(*psp).state).frame & FF_FRAMEMASK) as isize)
        as *mut spriteframe_t;
    lump = (*sprframe).lump[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    flip = (*sprframe).flip[0 as ::core::ffi::c_int as usize] as boolean;
    tx = ((*psp).sx as ::core::ffi::c_int - 160 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    tx -= *g.r_data.spriteoffset.offset(lump as isize);
    x1 = (g.r_main.centerxfrac + FixedMul(tx, g.r_things.pspritescale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > g.r_draw.viewwidth {
        return;
    }
    tx += *g.r_data.spritewidth.offset(lump as isize);
    x2 = (g.r_main.centerxfrac as ::core::ffi::c_int + FixedMul(tx, g.r_things.pspritescale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = &raw mut avis;
    (*vis).mobjflags = 0 as ::core::ffi::c_int;
    (*vis).texturemid = (BASEYCENTER << FRACBITS) + FRACUNIT / 2 as fixed_t
        - ((*psp).sy - *g.r_data.spritetopoffset.offset(lump as isize));
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= g.r_draw.viewwidth {
        g.r_draw.viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    (*vis).scale = g.r_things.pspritescale << g.r_main.detailshift;
    if flip != 0 {
        (*vis).xiscale = -g.r_things.pspriteiscale;
        (*vis).startfrac = (*g.r_data.spritewidth.offset(lump as isize) as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as fixed_t;
    } else {
        (*vis).xiscale = g.r_things.pspriteiscale;
        (*vis).startfrac = 0 as ::core::ffi::c_int as fixed_t;
    }
    if (*vis).x1 > x1 {
        (*vis).startfrac += (*vis).xiscale as ::core::ffi::c_int * ((*vis).x1 - x1);
    }
    (*vis).patch = lump;
    if (*g.r_main.viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
        > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
        || (*g.r_main.viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
            & 8 as ::core::ffi::c_int
            != 0
    {
        (*vis).colormap = ::core::ptr::null_mut::<lighttable_t>();
    } else if !g.r_main.fixedcolormap.is_null() {
        (*vis).colormap = g.r_main.fixedcolormap;
    } else if (*(*psp).state).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = g.r_data.colormaps;
    } else {
        (*vis).colormap = *g.r_things.spritelights.offset((MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as isize);
    }
    R_DrawVisSprite(g, vis, (*vis).x1, (*vis).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPlayerSprites(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut lightnum: ::core::ffi::c_int = 0;
    let mut psp: *mut pspdef_t = ::core::ptr::null_mut::<pspdef_t>();
    lightnum = ((*(*(*(*g.r_main.viewplayer).mo).subsector).sector).lightlevel as ::core::ffi::c_int
        >> LIGHTSEGSHIFT)
        + g.r_main.extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        g.r_things.spritelights = &raw mut *(&raw mut g.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    g.r_things.mfloorclip = &raw mut g.r_things.screenheightarray as *mut ::core::ffi::c_short;
    g.r_things.mceilingclip = &raw mut g.r_things.negonearray as *mut ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    psp = &raw mut (*g.r_main.viewplayer).psprites as *mut pspdef_t;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        if !(*psp).state.is_null() {
            R_DrawPSprite(g, psp);
        }
        i += 1;
        psp = psp.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_SortVisSprites(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut ds: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut best: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut unsorted: vissprite_t = vissprite_s {
        prev: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
        next: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
        x1: 0,
        x2: 0,
        gx: 0,
        gy: 0,
        gz: 0,
        gzt: 0,
        startfrac: 0,
        scale: 0,
        xiscale: 0,
        texturemid: 0,
        patch: 0,
        colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
        mobjflags: 0,
    };
    let mut bestscale: fixed_t = 0;
    count = g.r_things.vissprite_p.offset_from(&raw mut g.r_things.vissprites as *mut vissprite_t) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    unsorted.prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = unsorted.prev;
    if count == 0 {
        return;
    }
    ds = &raw mut g.r_things.vissprites as *mut vissprite_t;
    while ds < g.r_things.vissprite_p {
        (*ds).next = ds.offset(1 as ::core::ffi::c_int as isize) as *mut vissprite_s;
        (*ds).prev = ds.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
        ds = ds.offset(1);
    }
    g.r_things.vissprites[0 as ::core::ffi::c_int as usize].prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = (&raw mut g.r_things.vissprites as *mut vissprite_t)
        .offset(0 as ::core::ffi::c_int as isize) as *mut vissprite_t
        as *mut vissprite_s;
    let ref mut fresh0 = (*g.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize))).next;
    *fresh0 = &raw mut unsorted as *mut vissprite_s;
    unsorted.prev = g.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
    g.r_things.vsprsortedhead.prev = &raw mut g.r_things.vsprsortedhead as *mut vissprite_s;
    g.r_things.vsprsortedhead.next = g.r_things.vsprsortedhead.prev;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        bestscale = INT_MAX as fixed_t;
        best = unsorted.next as *mut vissprite_t;
        ds = unsorted.next as *mut vissprite_t;
        while ds != &raw mut unsorted {
            if (*ds).scale < bestscale {
                bestscale = (*ds).scale;
                best = ds;
            }
            ds = (*ds).next as *mut vissprite_t;
        }
        (*(*best).next).prev = (*best).prev;
        (*(*best).prev).next = (*best).next;
        (*best).next = &raw mut g.r_things.vsprsortedhead as *mut vissprite_s;
        (*best).prev = g.r_things.vsprsortedhead.prev;
        (*g.r_things.vsprsortedhead.prev).next = best as *mut vissprite_s;
        g.r_things.vsprsortedhead.prev = best as *mut vissprite_s;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawSprite(g: &mut GameState, mut spr: *mut vissprite_t) {
    let mut ds: *mut drawseg_t = ::core::ptr::null_mut::<drawseg_t>();
    let mut x: ::core::ffi::c_int = 0;
    let mut r1: ::core::ffi::c_int = 0;
    let mut r2: ::core::ffi::c_int = 0;
    let mut scale: fixed_t = 0;
    let mut lowscale: fixed_t = 0;
    let mut silhouette: ::core::ffi::c_int = 0;
    x = (*spr).x1;
    while x <= (*spr).x2 {
        g.r_things.cliptop[x as usize] = -(2 as ::core::ffi::c_int) as ::core::ffi::c_short;
        g.r_things.clipbot[x as usize] = g.r_things.cliptop[x as usize];
        x += 1;
    }
    ds = g.r_bsp.ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut g.r_bsp.drawsegs as *mut drawseg_t {
        if !((*ds).x1 > (*spr).x2
            || (*ds).x2 < (*spr).x1
            || (*ds).silhouette == 0 && (*ds).maskedtexturecol.is_null())
        {
            r1 = if (*ds).x1 < (*spr).x1 {
                (*spr).x1
            } else {
                (*ds).x1
            };
            r2 = if (*ds).x2 > (*spr).x2 {
                (*spr).x2
            } else {
                (*ds).x2
            };
            if (*ds).scale1 > (*ds).scale2 {
                lowscale = (*ds).scale2;
                scale = (*ds).scale1;
            } else {
                lowscale = (*ds).scale1;
                scale = (*ds).scale2;
            }
            if scale < (*spr).scale
                || lowscale < (*spr).scale
                    && R_PointOnSegSide((*spr).gx, (*spr).gy, (*ds).curline) == 0
            {
                if !(*ds).maskedtexturecol.is_null() {
                    R_RenderMaskedSegRange(g, ds, r1, r2);
                }
            } else {
                silhouette = (*ds).silhouette;
                if (*spr).gz >= (*ds).bsilheight {
                    silhouette &= !SIL_BOTTOM;
                }
                if (*spr).gzt <= (*ds).tsilheight {
                    silhouette &= !SIL_TOP;
                }
                if silhouette == 1 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if g.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            g.r_things.clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 2 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if g.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            g.r_things.cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 3 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if g.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            g.r_things.clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        if g.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            g.r_things.cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
                        }
                        x += 1;
                    }
                }
            }
        }
        ds = ds.offset(-1);
    }
    x = (*spr).x1;
    while x <= (*spr).x2 {
        if g.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            g.r_things.clipbot[x as usize] = g.r_draw.viewheight as ::core::ffi::c_short;
        }
        if g.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            g.r_things.cliptop[x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        }
        x += 1;
    }
    g.r_things.mfloorclip = &raw mut g.r_things.clipbot as *mut ::core::ffi::c_short;
    g.r_things.mceilingclip = &raw mut g.r_things.cliptop as *mut ::core::ffi::c_short;
    R_DrawVisSprite(g, spr, (*spr).x1, (*spr).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawMasked(g: &mut GameState) {
    let mut spr: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut ds: *mut drawseg_t = ::core::ptr::null_mut::<drawseg_t>();
    R_SortVisSprites(g);
    if g.r_things.vissprite_p > &raw mut g.r_things.vissprites as *mut vissprite_t {
        spr = g.r_things.vsprsortedhead.next as *mut vissprite_t;
        while spr != &raw mut g.r_things.vsprsortedhead {
            R_DrawSprite(g, spr);
            spr = (*spr).next as *mut vissprite_t;
        }
    }
    ds = g.r_bsp.ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut g.r_bsp.drawsegs as *mut drawseg_t {
        if !(*ds).maskedtexturecol.is_null() {
            R_RenderMaskedSegRange(g, ds, (*ds).x1, (*ds).x2);
        }
        ds = ds.offset(-1);
    }
    if g.r_main.viewangleoffset == 0 {
        R_DrawPlayerSprites(g);
    }
}

pub struct RThingsState {
    pub pspritescale: fixed_t,
    pub pspriteiscale: fixed_t,
    pub spritelights: *mut *mut lighttable_t,
    pub negonearray: [::core::ffi::c_short; 320],
    pub screenheightarray: [::core::ffi::c_short; 320],
    pub sprites: *mut spritedef_t,
    pub numsprites: ::core::ffi::c_int,
    pub sprtemp: [spriteframe_t; 29],
    pub maxframe: ::core::ffi::c_int,
    pub spritename: *mut ::core::ffi::c_char,
    pub vissprites: [vissprite_t; 128],
    pub vissprite_p: *mut vissprite_t,
    pub newvissprite: ::core::ffi::c_int,
    pub overflowsprite: vissprite_t,
    pub mfloorclip: *mut ::core::ffi::c_short,
    pub mceilingclip: *mut ::core::ffi::c_short,
    pub spryscale: fixed_t,
    pub sprtopscreen: fixed_t,
    pub vsprsortedhead: vissprite_t,
    pub clipbot: [::core::ffi::c_short; 320],
    pub cliptop: [::core::ffi::c_short; 320],
}
impl RThingsState {
    pub const fn new() -> Self {
        Self {
            pspritescale: 0,
            pspriteiscale: 0,
            spritelights: ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t,
            negonearray: [0; 320],
            screenheightarray: [0; 320],
            sprites: ::core::ptr::null::<spritedef_t>() as *mut spritedef_t,
            numsprites: 0,
            sprtemp: [spriteframe_t {
    rotate: 0,
    lump: [0; 8],
    flip: [0; 8],
}; 29],
            maxframe: 0,
            spritename: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            vissprites: [vissprite_s {
    prev: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    next: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    x1: 0,
    x2: 0,
    gx: 0,
    gy: 0,
    gz: 0,
    gzt: 0,
    startfrac: 0,
    scale: 0,
    xiscale: 0,
    texturemid: 0,
    patch: 0,
    colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
    mobjflags: 0,
}; 128],
            vissprite_p: ::core::ptr::null::<vissprite_t>() as *mut vissprite_t,
            newvissprite: 0,
            overflowsprite: vissprite_s {
    prev: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    next: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    x1: 0,
    x2: 0,
    gx: 0,
    gy: 0,
    gz: 0,
    gzt: 0,
    startfrac: 0,
    scale: 0,
    xiscale: 0,
    texturemid: 0,
    patch: 0,
    colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
    mobjflags: 0,
},
            mfloorclip: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            mceilingclip: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            spryscale: 0,
            sprtopscreen: 0,
            vsprsortedhead: vissprite_s {
    prev: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    next: ::core::ptr::null::<vissprite_s>() as *mut vissprite_s,
    x1: 0,
    x2: 0,
    gx: 0,
    gy: 0,
    gz: 0,
    gzt: 0,
    startfrac: 0,
    scale: 0,
    xiscale: 0,
    texturemid: 0,
    patch: 0,
    colormap: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
    mobjflags: 0,
},
            clipbot: [0; 320],
            cliptop: [0; 320],
        }
    }
}
