use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_main::{R_PointOnSegSide, R_PointToAngle};
use crate::src::r_segs::{R_RenderMaskedSegRange};
use crate::src::w_wad::{W_CacheLumpNum, W_GetNumForName};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::{GAME, GameState};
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
pub unsafe extern "C" fn R_InstallSpriteLump(
    mut lump: ::core::ffi::c_int,
    mut frame: ::core::ffi::c_uint,
    mut rotation: ::core::ffi::c_uint,
    mut flipped: boolean,
) {
    let mut r: ::core::ffi::c_int = 0;
    if frame >= 29 as ::core::ffi::c_uint || rotation > 8 as ::core::ffi::c_uint {
        I_Error(
            b"R_InstallSpriteLump: Bad frame characters in lump %i\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            lump,
        );
    }
    if frame as ::core::ffi::c_int > GAME.r_things.maxframe {
        GAME.r_things.maxframe = frame as ::core::ffi::c_int;
    }
    if rotation == 0 as ::core::ffi::c_uint {
        if GAME.r_things.sprtemp[frame as usize].rotate == false_0 as boolean {
            I_Error(
                b"R_InitSprites: Sprite %s frame %c has multip rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                GAME.r_things.spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        if GAME.r_things.sprtemp[frame as usize].rotate == true_0 as boolean {
            I_Error(
                b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                GAME.r_things.spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        GAME.r_things.sprtemp[frame as usize].rotate = false_0 as boolean;
        r = 0 as ::core::ffi::c_int;
        while r < 8 as ::core::ffi::c_int {
            GAME.r_things.sprtemp[frame as usize].lump[r as usize] =
                (lump - GAME.r_data.firstspritelump) as ::core::ffi::c_short;
            GAME.r_things.sprtemp[frame as usize].flip[r as usize] = flipped as byte;
            r += 1;
        }
        return;
    }
    if GAME.r_things.sprtemp[frame as usize].rotate == false_0 as boolean {
        I_Error(
            b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GAME.r_things.spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
        );
    }
    GAME.r_things.sprtemp[frame as usize].rotate = true_0 as boolean;
    rotation = rotation.wrapping_sub(1);
    if GAME.r_things.sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
        != -(1 as ::core::ffi::c_int)
    {
        I_Error(
            b"R_InitSprites: Sprite %s : %c : %c has two lumps mapped to it\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GAME.r_things.spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            ('1' as i32 as ::core::ffi::c_uint).wrapping_add(rotation),
        );
    }
    GAME.r_things.sprtemp[frame as usize].lump[rotation as usize] =
        (lump - GAME.r_data.firstspritelump) as ::core::ffi::c_short;
    GAME.r_things.sprtemp[frame as usize].flip[rotation as usize] = flipped as byte;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitSpriteDefs(mut namelist: *mut *mut ::core::ffi::c_char) {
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
    GAME.r_things.numsprites = check.offset_from(namelist) as ::core::ffi::c_long as ::core::ffi::c_int;
    if GAME.r_things.numsprites == 0 {
        return;
    }
    GAME.r_things.sprites = Z_Malloc(GAME.alias(), 
        (GAME.r_things.numsprites as usize).wrapping_mul(::core::mem::size_of::<spritedef_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut spritedef_t;
    start = GAME.r_data.firstspritelump - 1 as ::core::ffi::c_int;
    end = GAME.r_data.lastspritelump + 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.r_things.numsprites {
        GAME.r_things.spritename = *namelist.offset(i as isize);
        memset(
            &raw mut GAME.r_things.sprtemp as *mut spriteframe_t as *mut ::core::ffi::c_void,
            -(1 as ::core::ffi::c_int),
            ::core::mem::size_of::<[spriteframe_t; 29]>() as size_t,
        );
        GAME.r_things.maxframe = -(1 as ::core::ffi::c_int);
        l = start + 1 as ::core::ffi::c_int;
        while l < end {
            if strncasecmp(
                &raw mut (*GAME.w_wad.lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
                GAME.r_things.spritename,
                4 as size_t,
            ) == 0
            {
                frame = (*GAME.w_wad.lumpinfo.offset(l as isize)).name[4 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - 'A' as i32;
                rotation = (*GAME.w_wad.lumpinfo.offset(l as isize)).name[5 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - '0' as i32;
                if GAME.doomstat.modifiedgame != 0 {
                    patched = W_GetNumForName(GAME.alias(), 
                        &raw mut (*GAME.w_wad.lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
                    );
                } else {
                    patched = l;
                }
                R_InstallSpriteLump(
                    patched,
                    frame as ::core::ffi::c_uint,
                    rotation as ::core::ffi::c_uint,
                    false_0 as boolean,
                );
                if (*GAME.w_wad.lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize] != 0 {
                    frame = (*GAME.w_wad.lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        - 'A' as i32;
                    rotation = (*GAME.w_wad.lumpinfo.offset(l as isize)).name[7 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        - '0' as i32;
                    R_InstallSpriteLump(
                        l,
                        frame as ::core::ffi::c_uint,
                        rotation as ::core::ffi::c_uint,
                        true_0 as boolean,
                    );
                }
            }
            l += 1;
        }
        if GAME.r_things.maxframe == -(1 as ::core::ffi::c_int) {
            (*GAME.r_things.sprites.offset(i as isize)).numframes = 0 as ::core::ffi::c_int;
        } else {
            GAME.r_things.maxframe += 1;
            frame = 0 as ::core::ffi::c_int;
            while frame < GAME.r_things.maxframe {
                match GAME.r_things.sprtemp[frame as usize].rotate as ::core::ffi::c_int {
                    -1 => {
                        I_Error(
                            b"R_InitSprites: No patches found for %s frame %c\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            GAME.r_things.spritename,
                            frame + 'A' as i32,
                        );
                    }
                    1 => {
                        rotation = 0 as ::core::ffi::c_int;
                        while rotation < 8 as ::core::ffi::c_int {
                            if GAME.r_things.sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
                                == -(1 as ::core::ffi::c_int)
                            {
                                I_Error(
                                    b"R_InitSprites: Sprite %s frame %c is missing rotations\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    GAME.r_things.spritename,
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
            (*GAME.r_things.sprites.offset(i as isize)).numframes = GAME.r_things.maxframe;
            let ref mut fresh1 = (*GAME.r_things.sprites.offset(i as isize)).spriteframes;
            *fresh1 = Z_Malloc(GAME.alias(), 
                (GAME.r_things.maxframe as usize).wrapping_mul(::core::mem::size_of::<spriteframe_t>() as usize)
                    as ::core::ffi::c_int,
                PU_STATIC as ::core::ffi::c_int,
                NULL,
            ) as *mut spriteframe_t;
            memcpy(
                (*GAME.r_things.sprites.offset(i as isize)).spriteframes as *mut ::core::ffi::c_void,
                &raw mut GAME.r_things.sprtemp as *mut spriteframe_t as *const ::core::ffi::c_void,
                (GAME.r_things.maxframe as size_t)
                    .wrapping_mul(::core::mem::size_of::<spriteframe_t>() as size_t),
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitSprites(mut namelist: *mut *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < SCREENWIDTH {
        GAME.r_things.negonearray[i as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        i += 1;
    }
    R_InitSpriteDefs(namelist);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearSprites() {
    GAME.r_things.vissprite_p = &raw mut GAME.r_things.vissprites as *mut vissprite_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_NewVisSprite() -> *mut vissprite_t {
    if GAME.r_things.vissprite_p
        == (&raw mut GAME.r_things.vissprites as *mut vissprite_t).offset(MAXVISSPRITES as isize)
            as *mut vissprite_t
    {
        return &raw mut GAME.r_things.overflowsprite;
    }
    GAME.r_things.vissprite_p = GAME.r_things.vissprite_p.offset(1);
    return GAME.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize));
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawMaskedColumn(mut column: *mut column_t) {
    let mut topscreen: ::core::ffi::c_int = 0;
    let mut bottomscreen: ::core::ffi::c_int = 0;
    let mut basetexturemid: fixed_t = 0;
    basetexturemid = GAME.r_draw.dc_texturemid;
    while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
        topscreen = GAME.r_things.sprtopscreen as ::core::ffi::c_int
            + GAME.r_things.spryscale as ::core::ffi::c_int * (*column).topdelta as ::core::ffi::c_int;
        bottomscreen =
            topscreen + GAME.r_things.spryscale as ::core::ffi::c_int * (*column).length as ::core::ffi::c_int;
        GAME.r_draw.dc_yl = topscreen + FRACUNIT - 1 as ::core::ffi::c_int >> FRACBITS;
        GAME.r_draw.dc_yh = bottomscreen - 1 as ::core::ffi::c_int >> FRACBITS;
        if GAME.r_draw.dc_yh >= *GAME.r_things.mfloorclip.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int {
            GAME.r_draw.dc_yh =
                *GAME.r_things.mfloorclip.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if GAME.r_draw.dc_yl <= *GAME.r_things.mceilingclip.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int {
            GAME.r_draw.dc_yl =
                *GAME.r_things.mceilingclip.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if GAME.r_draw.dc_yl <= GAME.r_draw.dc_yh {
            GAME.r_draw.dc_source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            GAME.r_draw.dc_texturemid = (basetexturemid as ::core::ffi::c_int
                - (((*column).topdelta as ::core::ffi::c_int) << FRACBITS))
                as fixed_t;
            GAME.r_main.colfunc.expect("non-null function pointer")();
        }
        column = (column as *mut byte)
            .offset((*column).length as ::core::ffi::c_int as isize)
            .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
    }
    GAME.r_draw.dc_texturemid = basetexturemid;
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawVisSprite(
    mut vis: *mut vissprite_t,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut texturecolumn: ::core::ffi::c_int = 0;
    let mut frac: fixed_t = 0;
    let mut patch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    patch = W_CacheLumpNum(GAME.alias(), 
        (*vis).patch + GAME.r_data.firstspritelump,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    GAME.r_draw.dc_srcend = (patch as *mut byte).offset(W_LumpLength(GAME.alias(), (*vis).patch + GAME.r_data.firstspritelump) as isize);
    GAME.r_draw.dc_colormap = (*vis).colormap;
    if GAME.r_draw.dc_colormap.is_null() {
        GAME.r_main.colfunc = GAME.r_main.fuzzcolfunc;
    } else if (*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int != 0 {
        GAME.r_main.colfunc = GAME.r_main.transcolfunc;
        GAME.r_draw.dc_translation = GAME.r_draw.translationtables
            .offset(-(256 as ::core::ffi::c_int as isize))
            .offset(
                (((*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int)
                    >> MF_TRANSSHIFT as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    as isize,
            );
    }
    GAME.r_draw.dc_iscale = (abs((*vis).xiscale as ::core::ffi::c_int) >> GAME.r_main.detailshift) as fixed_t;
    GAME.r_draw.dc_texturemid = (*vis).texturemid;
    frac = (*vis).startfrac;
    GAME.r_things.spryscale = (*vis).scale;
    GAME.r_things.sprtopscreen = GAME.r_main.centeryfrac - FixedMul(GAME.r_draw.dc_texturemid, GAME.r_things.spryscale);
    GAME.r_draw.dc_x = (*vis).x1;
    while GAME.r_draw.dc_x <= (*vis).x2 {
        texturecolumn = (frac >> FRACBITS) as ::core::ffi::c_int;
        if texturecolumn < 0 as ::core::ffi::c_int
            || texturecolumn >= (*patch).width as ::core::ffi::c_int
        {
            I_Error(
                b"R_DrawSpriteRange: bad texturecolumn\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        column = (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((texturecolumn as isize)).read_unaligned() as isize)
            as *mut column_t;
        R_DrawMaskedColumn(column);
        GAME.r_draw.dc_x += 1;
        frac += (*vis).xiscale;
    }
    GAME.r_draw.dc_srcend = ::core::ptr::null_mut::<byte>();
    GAME.r_main.colfunc = GAME.r_main.basecolfunc;
}
#[no_mangle]
pub unsafe extern "C" fn R_ProjectSprite(mut thing: *mut mobj_t) {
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
    tr_x = (*thing).x - GAME.r_main.viewx;
    tr_y = (*thing).y - GAME.r_main.viewy;
    gxt = FixedMul(tr_x, GAME.r_main.viewcos);
    gyt = -FixedMul(tr_y, GAME.r_main.viewsin);
    tz = gxt - gyt;
    if tz < MINZ {
        return;
    }
    xscale = FixedDiv(GAME.r_main.projection, tz);
    gxt = -FixedMul(tr_x, GAME.r_main.viewsin);
    gyt = FixedMul(tr_y, GAME.r_main.viewcos);
    tx = -(gyt + gxt);
    if abs(tx as ::core::ffi::c_int) > tz << 2 as ::core::ffi::c_int {
        return;
    }
    if (*thing).sprite as ::core::ffi::c_uint >= GAME.r_things.numsprites as ::core::ffi::c_uint {
        I_Error(
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*thing).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = GAME.r_things.sprites.offset((*thing).sprite as isize) as *mut spritedef_t;
    if (*thing).frame & FF_FRAMEMASK >= (*sprdef).numframes {
        I_Error(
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
        ang = R_PointToAngle((*thing).x, (*thing).y);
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
    tx -= *GAME.r_data.spriteoffset.offset(lump as isize);
    x1 = (GAME.r_main.centerxfrac + FixedMul(tx, xscale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > GAME.r_draw.viewwidth {
        return;
    }
    tx += *GAME.r_data.spritewidth.offset(lump as isize);
    x2 = (GAME.r_main.centerxfrac as ::core::ffi::c_int + FixedMul(tx, xscale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = R_NewVisSprite();
    (*vis).mobjflags = (*thing).flags;
    (*vis).scale = xscale << GAME.r_main.detailshift;
    (*vis).gx = (*thing).x;
    (*vis).gy = (*thing).y;
    (*vis).gz = (*thing).z;
    (*vis).gzt = (*thing).z + *GAME.r_data.spritetopoffset.offset(lump as isize);
    (*vis).texturemid = (*vis).gzt - GAME.r_main.viewz;
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= GAME.r_draw.viewwidth {
        GAME.r_draw.viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    iscale = FixedDiv(FRACUNIT, xscale);
    if flip != 0 {
        (*vis).startfrac = (*GAME.r_data.spritewidth.offset(lump as isize) as ::core::ffi::c_int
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
    } else if !GAME.r_main.fixedcolormap.is_null() {
        (*vis).colormap = GAME.r_main.fixedcolormap;
    } else if (*thing).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = GAME.r_data.colormaps;
    } else {
        index = (xscale >> LIGHTSCALESHIFT - GAME.r_main.detailshift) as ::core::ffi::c_int;
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1 as ::core::ffi::c_int;
        }
        (*vis).colormap = *GAME.r_things.spritelights.offset(index as isize);
    };
}
#[no_mangle]
pub unsafe extern "C" fn R_AddSprites(mut sec: *mut sector_t) {
    let mut thing: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut lightnum: ::core::ffi::c_int = 0;
    if (*sec).validcount == GAME.r_main.validcount {
        return;
    }
    (*sec).validcount = GAME.r_main.validcount;
    lightnum = ((*sec).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + GAME.r_main.extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    thing = (*sec).thinglist;
    while !thing.is_null() {
        R_ProjectSprite(thing);
        thing = (*thing).snext as *mut mobj_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPSprite(mut psp: *mut pspdef_t) {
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
    if (*(*psp).state).sprite as ::core::ffi::c_uint >= GAME.r_things.numsprites as ::core::ffi::c_uint {
        I_Error(
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(*psp).state).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = GAME.r_things.sprites.offset((*(*psp).state).sprite as isize) as *mut spritedef_t;
    if (*(*psp).state).frame & FF_FRAMEMASK >= (*sprdef).numframes {
        I_Error(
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
    tx -= *GAME.r_data.spriteoffset.offset(lump as isize);
    x1 = (GAME.r_main.centerxfrac + FixedMul(tx, GAME.r_things.pspritescale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > GAME.r_draw.viewwidth {
        return;
    }
    tx += *GAME.r_data.spritewidth.offset(lump as isize);
    x2 = (GAME.r_main.centerxfrac as ::core::ffi::c_int + FixedMul(tx, GAME.r_things.pspritescale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = &raw mut avis;
    (*vis).mobjflags = 0 as ::core::ffi::c_int;
    (*vis).texturemid = (BASEYCENTER << FRACBITS) + FRACUNIT / 2 as fixed_t
        - ((*psp).sy - *GAME.r_data.spritetopoffset.offset(lump as isize));
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= GAME.r_draw.viewwidth {
        GAME.r_draw.viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    (*vis).scale = GAME.r_things.pspritescale << GAME.r_main.detailshift;
    if flip != 0 {
        (*vis).xiscale = -GAME.r_things.pspriteiscale;
        (*vis).startfrac = (*GAME.r_data.spritewidth.offset(lump as isize) as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as fixed_t;
    } else {
        (*vis).xiscale = GAME.r_things.pspriteiscale;
        (*vis).startfrac = 0 as ::core::ffi::c_int as fixed_t;
    }
    if (*vis).x1 > x1 {
        (*vis).startfrac += (*vis).xiscale as ::core::ffi::c_int * ((*vis).x1 - x1);
    }
    (*vis).patch = lump;
    if (*GAME.r_main.viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
        > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
        || (*GAME.r_main.viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
            & 8 as ::core::ffi::c_int
            != 0
    {
        (*vis).colormap = ::core::ptr::null_mut::<lighttable_t>();
    } else if !GAME.r_main.fixedcolormap.is_null() {
        (*vis).colormap = GAME.r_main.fixedcolormap;
    } else if (*(*psp).state).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = GAME.r_data.colormaps;
    } else {
        (*vis).colormap = *GAME.r_things.spritelights.offset((MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as isize);
    }
    R_DrawVisSprite(vis, (*vis).x1, (*vis).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPlayerSprites() {
    let mut i: ::core::ffi::c_int = 0;
    let mut lightnum: ::core::ffi::c_int = 0;
    let mut psp: *mut pspdef_t = ::core::ptr::null_mut::<pspdef_t>();
    lightnum = ((*(*(*(*GAME.r_main.viewplayer).mo).subsector).sector).lightlevel as ::core::ffi::c_int
        >> LIGHTSEGSHIFT)
        + GAME.r_main.extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        GAME.r_things.spritelights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    GAME.r_things.mfloorclip = &raw mut GAME.r_things.screenheightarray as *mut ::core::ffi::c_short;
    GAME.r_things.mceilingclip = &raw mut GAME.r_things.negonearray as *mut ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    psp = &raw mut (*GAME.r_main.viewplayer).psprites as *mut pspdef_t;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        if !(*psp).state.is_null() {
            R_DrawPSprite(psp);
        }
        i += 1;
        psp = psp.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_SortVisSprites() {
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
    count = GAME.r_things.vissprite_p.offset_from(&raw mut GAME.r_things.vissprites as *mut vissprite_t) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    unsorted.prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = unsorted.prev;
    if count == 0 {
        return;
    }
    ds = &raw mut GAME.r_things.vissprites as *mut vissprite_t;
    while ds < GAME.r_things.vissprite_p {
        (*ds).next = ds.offset(1 as ::core::ffi::c_int as isize) as *mut vissprite_s;
        (*ds).prev = ds.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
        ds = ds.offset(1);
    }
    GAME.r_things.vissprites[0 as ::core::ffi::c_int as usize].prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = (&raw mut GAME.r_things.vissprites as *mut vissprite_t)
        .offset(0 as ::core::ffi::c_int as isize) as *mut vissprite_t
        as *mut vissprite_s;
    let ref mut fresh0 = (*GAME.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize))).next;
    *fresh0 = &raw mut unsorted as *mut vissprite_s;
    unsorted.prev = GAME.r_things.vissprite_p.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
    GAME.r_things.vsprsortedhead.prev = &raw mut GAME.r_things.vsprsortedhead as *mut vissprite_s;
    GAME.r_things.vsprsortedhead.next = GAME.r_things.vsprsortedhead.prev;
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
        (*best).next = &raw mut GAME.r_things.vsprsortedhead as *mut vissprite_s;
        (*best).prev = GAME.r_things.vsprsortedhead.prev;
        (*GAME.r_things.vsprsortedhead.prev).next = best as *mut vissprite_s;
        GAME.r_things.vsprsortedhead.prev = best as *mut vissprite_s;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawSprite(mut spr: *mut vissprite_t) {
    let mut ds: *mut drawseg_t = ::core::ptr::null_mut::<drawseg_t>();
    let mut x: ::core::ffi::c_int = 0;
    let mut r1: ::core::ffi::c_int = 0;
    let mut r2: ::core::ffi::c_int = 0;
    let mut scale: fixed_t = 0;
    let mut lowscale: fixed_t = 0;
    let mut silhouette: ::core::ffi::c_int = 0;
    x = (*spr).x1;
    while x <= (*spr).x2 {
        GAME.r_things.cliptop[x as usize] = -(2 as ::core::ffi::c_int) as ::core::ffi::c_short;
        GAME.r_things.clipbot[x as usize] = GAME.r_things.cliptop[x as usize];
        x += 1;
    }
    ds = GAME.r_bsp.ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut GAME.r_bsp.drawsegs as *mut drawseg_t {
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
                    R_RenderMaskedSegRange(ds, r1, r2);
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
                        if GAME.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            GAME.r_things.clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 2 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if GAME.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            GAME.r_things.cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 3 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if GAME.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            GAME.r_things.clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        if GAME.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            GAME.r_things.cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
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
        if GAME.r_things.clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            GAME.r_things.clipbot[x as usize] = GAME.r_draw.viewheight as ::core::ffi::c_short;
        }
        if GAME.r_things.cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            GAME.r_things.cliptop[x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        }
        x += 1;
    }
    GAME.r_things.mfloorclip = &raw mut GAME.r_things.clipbot as *mut ::core::ffi::c_short;
    GAME.r_things.mceilingclip = &raw mut GAME.r_things.cliptop as *mut ::core::ffi::c_short;
    R_DrawVisSprite(spr, (*spr).x1, (*spr).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawMasked() {
    let mut spr: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut ds: *mut drawseg_t = ::core::ptr::null_mut::<drawseg_t>();
    R_SortVisSprites();
    if GAME.r_things.vissprite_p > &raw mut GAME.r_things.vissprites as *mut vissprite_t {
        spr = GAME.r_things.vsprsortedhead.next as *mut vissprite_t;
        while spr != &raw mut GAME.r_things.vsprsortedhead {
            R_DrawSprite(spr);
            spr = (*spr).next as *mut vissprite_t;
        }
    }
    ds = GAME.r_bsp.ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut GAME.r_bsp.drawsegs as *mut drawseg_t {
        if !(*ds).maskedtexturecol.is_null() {
            R_RenderMaskedSegRange(ds, (*ds).x1, (*ds).x2);
        }
        ds = ds.offset(-1);
    }
    if GAME.r_main.viewangleoffset == 0 {
        R_DrawPlayerSprites();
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
