use crate::types::*;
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
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut lumpinfo: *mut lumpinfo_t;
    fn W_GetNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn W_CacheLumpNum(
        lump: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    static mut spritewidth: *mut fixed_t;
    static mut spriteoffset: *mut fixed_t;
    static mut spritetopoffset: *mut fixed_t;
    static mut colormaps: *mut lighttable_t;
    static mut viewwidth: ::core::ffi::c_int;
    static mut viewheight: ::core::ffi::c_int;
    static mut firstspritelump: ::core::ffi::c_int;
    static mut lastspritelump: ::core::ffi::c_int;
    static mut viewx: fixed_t;
    static mut viewy: fixed_t;
    static mut viewz: fixed_t;
    static mut viewplayer: *mut player_t;
    static mut viewcos: fixed_t;
    static mut viewsin: fixed_t;
    static mut centerxfrac: fixed_t;
    static mut centeryfrac: fixed_t;
    static mut projection: fixed_t;
    static mut validcount: ::core::ffi::c_int;
    static mut scalelight: [[*mut lighttable_t; 48]; 16];
    static mut extralight: ::core::ffi::c_int;
    static mut fixedcolormap: *mut lighttable_t;
    static mut detailshift: ::core::ffi::c_int;
    static mut colfunc: Option<unsafe extern "C" fn() -> ()>;
    static mut transcolfunc: Option<unsafe extern "C" fn() -> ()>;
    static mut basecolfunc: Option<unsafe extern "C" fn() -> ()>;
    static mut fuzzcolfunc: Option<unsafe extern "C" fn() -> ()>;
    fn R_PointOnSegSide(x: fixed_t, y: fixed_t, line: *mut seg_t) -> ::core::ffi::c_int;
    fn R_PointToAngle(x: fixed_t, y: fixed_t) -> angle_t;
    static mut drawsegs: [drawseg_t; 256];
    static mut ds_p: *mut drawseg_t;
    fn R_RenderMaskedSegRange(ds: *mut drawseg_t, x1: ::core::ffi::c_int, x2: ::core::ffi::c_int);
    static mut dc_colormap: *mut lighttable_t;
    static mut dc_x: ::core::ffi::c_int;
    static mut dc_yl: ::core::ffi::c_int;
    static mut dc_yh: ::core::ffi::c_int;
    static mut dc_iscale: fixed_t;
    static mut dc_texturemid: fixed_t;
    static mut dc_source: *mut byte;
    static mut dc_srcend: *mut byte;
    fn W_LumpLength(lump: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut translationtables: *mut byte;
    static mut dc_translation: *mut byte;
    static mut modifiedgame: boolean;
    static mut viewangleoffset: ::core::ffi::c_int;
}
#[no_mangle]
pub static mut pspritescale: fixed_t = 0;
#[no_mangle]
pub static mut pspriteiscale: fixed_t = 0;
#[no_mangle]
pub static mut spritelights: *mut *mut lighttable_t =
    ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t;
#[no_mangle]
pub static mut negonearray: [::core::ffi::c_short; 320] = [0; 320];
#[no_mangle]
pub static mut screenheightarray: [::core::ffi::c_short; 320] = [0; 320];
#[no_mangle]
pub static mut sprites: *mut spritedef_t = ::core::ptr::null::<spritedef_t>() as *mut spritedef_t;
#[no_mangle]
pub static mut numsprites: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut sprtemp: [spriteframe_t; 29] = [spriteframe_t {
    rotate: 0,
    lump: [0; 8],
    flip: [0; 8],
}; 29];
#[no_mangle]
pub static mut maxframe: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut spritename: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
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
    if frame as ::core::ffi::c_int > maxframe {
        maxframe = frame as ::core::ffi::c_int;
    }
    if rotation == 0 as ::core::ffi::c_uint {
        if sprtemp[frame as usize].rotate == false_0 as boolean {
            I_Error(
                b"R_InitSprites: Sprite %s frame %c has multip rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        if sprtemp[frame as usize].rotate == true_0 as boolean {
            I_Error(
                b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                spritename,
                ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            );
        }
        sprtemp[frame as usize].rotate = false_0 as boolean;
        r = 0 as ::core::ffi::c_int;
        while r < 8 as ::core::ffi::c_int {
            sprtemp[frame as usize].lump[r as usize] =
                (lump - firstspritelump) as ::core::ffi::c_short;
            sprtemp[frame as usize].flip[r as usize] = flipped as byte;
            r += 1;
        }
        return;
    }
    if sprtemp[frame as usize].rotate == false_0 as boolean {
        I_Error(
            b"R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
        );
    }
    sprtemp[frame as usize].rotate = true_0 as boolean;
    rotation = rotation.wrapping_sub(1);
    if sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
        != -(1 as ::core::ffi::c_int)
    {
        I_Error(
            b"R_InitSprites: Sprite %s : %c : %c has two lumps mapped to it\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            spritename,
            ('A' as i32 as ::core::ffi::c_uint).wrapping_add(frame),
            ('1' as i32 as ::core::ffi::c_uint).wrapping_add(rotation),
        );
    }
    sprtemp[frame as usize].lump[rotation as usize] =
        (lump - firstspritelump) as ::core::ffi::c_short;
    sprtemp[frame as usize].flip[rotation as usize] = flipped as byte;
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
    numsprites = check.offset_from(namelist) as ::core::ffi::c_long as ::core::ffi::c_int;
    if numsprites == 0 {
        return;
    }
    sprites = Z_Malloc(
        (numsprites as usize).wrapping_mul(::core::mem::size_of::<spritedef_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut spritedef_t;
    start = firstspritelump - 1 as ::core::ffi::c_int;
    end = lastspritelump + 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < numsprites {
        spritename = *namelist.offset(i as isize);
        memset(
            &raw mut sprtemp as *mut spriteframe_t as *mut ::core::ffi::c_void,
            -(1 as ::core::ffi::c_int),
            ::core::mem::size_of::<[spriteframe_t; 29]>() as size_t,
        );
        maxframe = -(1 as ::core::ffi::c_int);
        l = start + 1 as ::core::ffi::c_int;
        while l < end {
            if strncasecmp(
                &raw mut (*lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
                spritename,
                4 as size_t,
            ) == 0
            {
                frame = (*lumpinfo.offset(l as isize)).name[4 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - 'A' as i32;
                rotation = (*lumpinfo.offset(l as isize)).name[5 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    - '0' as i32;
                if modifiedgame != 0 {
                    patched = W_GetNumForName(
                        &raw mut (*lumpinfo.offset(l as isize)).name as *mut ::core::ffi::c_char,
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
                if (*lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize] != 0 {
                    frame = (*lumpinfo.offset(l as isize)).name[6 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int
                        - 'A' as i32;
                    rotation = (*lumpinfo.offset(l as isize)).name[7 as ::core::ffi::c_int as usize]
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
        if maxframe == -(1 as ::core::ffi::c_int) {
            (*sprites.offset(i as isize)).numframes = 0 as ::core::ffi::c_int;
        } else {
            maxframe += 1;
            frame = 0 as ::core::ffi::c_int;
            while frame < maxframe {
                match sprtemp[frame as usize].rotate as ::core::ffi::c_int {
                    -1 => {
                        I_Error(
                            b"R_InitSprites: No patches found for %s frame %c\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            spritename,
                            frame + 'A' as i32,
                        );
                    }
                    1 => {
                        rotation = 0 as ::core::ffi::c_int;
                        while rotation < 8 as ::core::ffi::c_int {
                            if sprtemp[frame as usize].lump[rotation as usize] as ::core::ffi::c_int
                                == -(1 as ::core::ffi::c_int)
                            {
                                I_Error(
                                    b"R_InitSprites: Sprite %s frame %c is missing rotations\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    spritename,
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
            (*sprites.offset(i as isize)).numframes = maxframe;
            let ref mut fresh1 = (*sprites.offset(i as isize)).spriteframes;
            *fresh1 = Z_Malloc(
                (maxframe as usize).wrapping_mul(::core::mem::size_of::<spriteframe_t>() as usize)
                    as ::core::ffi::c_int,
                PU_STATIC as ::core::ffi::c_int,
                NULL,
            ) as *mut spriteframe_t;
            memcpy(
                (*sprites.offset(i as isize)).spriteframes as *mut ::core::ffi::c_void,
                &raw mut sprtemp as *mut spriteframe_t as *const ::core::ffi::c_void,
                (maxframe as size_t)
                    .wrapping_mul(::core::mem::size_of::<spriteframe_t>() as size_t),
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub static mut vissprites: [vissprite_t; 128] = [vissprite_s {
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
}; 128];
#[no_mangle]
pub static mut vissprite_p: *mut vissprite_t =
    ::core::ptr::null::<vissprite_t>() as *mut vissprite_t;
#[no_mangle]
pub static mut newvissprite: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn R_InitSprites(mut namelist: *mut *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < SCREENWIDTH {
        negonearray[i as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        i += 1;
    }
    R_InitSpriteDefs(namelist);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearSprites() {
    vissprite_p = &raw mut vissprites as *mut vissprite_t;
}
#[no_mangle]
pub static mut overflowsprite: vissprite_t = vissprite_s {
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
#[no_mangle]
pub unsafe extern "C" fn R_NewVisSprite() -> *mut vissprite_t {
    if vissprite_p
        == (&raw mut vissprites as *mut vissprite_t).offset(MAXVISSPRITES as isize)
            as *mut vissprite_t
    {
        return &raw mut overflowsprite;
    }
    vissprite_p = vissprite_p.offset(1);
    return vissprite_p.offset(-(1 as ::core::ffi::c_int as isize));
}
#[no_mangle]
pub static mut mfloorclip: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub static mut mceilingclip: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub static mut spryscale: fixed_t = 0;
#[no_mangle]
pub static mut sprtopscreen: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn R_DrawMaskedColumn(mut column: *mut column_t) {
    let mut topscreen: ::core::ffi::c_int = 0;
    let mut bottomscreen: ::core::ffi::c_int = 0;
    let mut basetexturemid: fixed_t = 0;
    basetexturemid = dc_texturemid;
    while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
        topscreen = sprtopscreen as ::core::ffi::c_int
            + spryscale as ::core::ffi::c_int * (*column).topdelta as ::core::ffi::c_int;
        bottomscreen =
            topscreen + spryscale as ::core::ffi::c_int * (*column).length as ::core::ffi::c_int;
        dc_yl = topscreen + FRACUNIT - 1 as ::core::ffi::c_int >> FRACBITS;
        dc_yh = bottomscreen - 1 as ::core::ffi::c_int >> FRACBITS;
        if dc_yh >= *mfloorclip.offset(dc_x as isize) as ::core::ffi::c_int {
            dc_yh =
                *mfloorclip.offset(dc_x as isize) as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if dc_yl <= *mceilingclip.offset(dc_x as isize) as ::core::ffi::c_int {
            dc_yl =
                *mceilingclip.offset(dc_x as isize) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if dc_yl <= dc_yh {
            dc_source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
            dc_texturemid = (basetexturemid as ::core::ffi::c_int
                - (((*column).topdelta as ::core::ffi::c_int) << FRACBITS))
                as fixed_t;
            colfunc.expect("non-null function pointer")();
        }
        column = (column as *mut byte)
            .offset((*column).length as ::core::ffi::c_int as isize)
            .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
    }
    dc_texturemid = basetexturemid;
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
    patch = W_CacheLumpNum(
        (*vis).patch + firstspritelump,
        PU_CACHE as ::core::ffi::c_int,
    ) as *mut patch_t;
    dc_srcend = (patch as *mut byte).offset(W_LumpLength((*vis).patch + firstspritelump) as isize);
    dc_colormap = (*vis).colormap;
    if dc_colormap.is_null() {
        colfunc = fuzzcolfunc;
    } else if (*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int != 0 {
        colfunc = transcolfunc;
        dc_translation = translationtables
            .offset(-(256 as ::core::ffi::c_int as isize))
            .offset(
                (((*vis).mobjflags & MF_TRANSLATION as ::core::ffi::c_int)
                    >> MF_TRANSSHIFT as ::core::ffi::c_int - 8 as ::core::ffi::c_int)
                    as isize,
            );
    }
    dc_iscale = (abs((*vis).xiscale as ::core::ffi::c_int) >> detailshift) as fixed_t;
    dc_texturemid = (*vis).texturemid;
    frac = (*vis).startfrac;
    spryscale = (*vis).scale;
    sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale);
    dc_x = (*vis).x1;
    while dc_x <= (*vis).x2 {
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
        dc_x += 1;
        frac += (*vis).xiscale;
    }
    dc_srcend = ::core::ptr::null_mut::<byte>();
    colfunc = basecolfunc;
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
    tr_x = (*thing).x - viewx;
    tr_y = (*thing).y - viewy;
    gxt = FixedMul(tr_x, viewcos);
    gyt = -FixedMul(tr_y, viewsin);
    tz = gxt - gyt;
    if tz < MINZ {
        return;
    }
    xscale = FixedDiv(projection, tz);
    gxt = -FixedMul(tr_x, viewsin);
    gyt = FixedMul(tr_y, viewcos);
    tx = -(gyt + gxt);
    if abs(tx as ::core::ffi::c_int) > tz << 2 as ::core::ffi::c_int {
        return;
    }
    if (*thing).sprite as ::core::ffi::c_uint >= numsprites as ::core::ffi::c_uint {
        I_Error(
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*thing).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = sprites.offset((*thing).sprite as isize) as *mut spritedef_t;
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
    tx -= *spriteoffset.offset(lump as isize);
    x1 = (centerxfrac + FixedMul(tx, xscale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > viewwidth {
        return;
    }
    tx += *spritewidth.offset(lump as isize);
    x2 = (centerxfrac as ::core::ffi::c_int + FixedMul(tx, xscale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = R_NewVisSprite();
    (*vis).mobjflags = (*thing).flags;
    (*vis).scale = xscale << detailshift;
    (*vis).gx = (*thing).x;
    (*vis).gy = (*thing).y;
    (*vis).gz = (*thing).z;
    (*vis).gzt = (*thing).z + *spritetopoffset.offset(lump as isize);
    (*vis).texturemid = (*vis).gzt - viewz;
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= viewwidth {
        viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    iscale = FixedDiv(FRACUNIT, xscale);
    if flip != 0 {
        (*vis).startfrac = (*spritewidth.offset(lump as isize) as ::core::ffi::c_int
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
    } else if !fixedcolormap.is_null() {
        (*vis).colormap = fixedcolormap;
    } else if (*thing).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = colormaps;
    } else {
        index = (xscale >> LIGHTSCALESHIFT - detailshift) as ::core::ffi::c_int;
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1 as ::core::ffi::c_int;
        }
        (*vis).colormap = *spritelights.offset(index as isize);
    };
}
#[no_mangle]
pub unsafe extern "C" fn R_AddSprites(mut sec: *mut sector_t) {
    let mut thing: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut lightnum: ::core::ffi::c_int = 0;
    if (*sec).validcount == validcount {
        return;
    }
    (*sec).validcount = validcount;
    lightnum = ((*sec).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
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
    if (*(*psp).state).sprite as ::core::ffi::c_uint >= numsprites as ::core::ffi::c_uint {
        I_Error(
            b"R_ProjectSprite: invalid sprite number %i \0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(*psp).state).sprite as ::core::ffi::c_uint,
        );
    }
    sprdef = sprites.offset((*(*psp).state).sprite as isize) as *mut spritedef_t;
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
    tx -= *spriteoffset.offset(lump as isize);
    x1 = (centerxfrac + FixedMul(tx, pspritescale) >> FRACBITS) as ::core::ffi::c_int;
    if x1 > viewwidth {
        return;
    }
    tx += *spritewidth.offset(lump as isize);
    x2 = (centerxfrac as ::core::ffi::c_int + FixedMul(tx, pspritescale) as ::core::ffi::c_int
        >> FRACBITS)
        - 1 as ::core::ffi::c_int;
    if x2 < 0 as ::core::ffi::c_int {
        return;
    }
    vis = &raw mut avis;
    (*vis).mobjflags = 0 as ::core::ffi::c_int;
    (*vis).texturemid = (BASEYCENTER << FRACBITS) + FRACUNIT / 2 as fixed_t
        - ((*psp).sy - *spritetopoffset.offset(lump as isize));
    (*vis).x1 = if x1 < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        x1
    };
    (*vis).x2 = if x2 >= viewwidth {
        viewwidth - 1 as ::core::ffi::c_int
    } else {
        x2
    };
    (*vis).scale = pspritescale << detailshift;
    if flip != 0 {
        (*vis).xiscale = -pspriteiscale;
        (*vis).startfrac = (*spritewidth.offset(lump as isize) as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as fixed_t;
    } else {
        (*vis).xiscale = pspriteiscale;
        (*vis).startfrac = 0 as ::core::ffi::c_int as fixed_t;
    }
    if (*vis).x1 > x1 {
        (*vis).startfrac += (*vis).xiscale as ::core::ffi::c_int * ((*vis).x1 - x1);
    }
    (*vis).patch = lump;
    if (*viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
        > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
        || (*viewplayer).powers[pw_invisibility as ::core::ffi::c_int as usize]
            & 8 as ::core::ffi::c_int
            != 0
    {
        (*vis).colormap = ::core::ptr::null_mut::<lighttable_t>();
    } else if !fixedcolormap.is_null() {
        (*vis).colormap = fixedcolormap;
    } else if (*(*psp).state).frame & FF_FULLBRIGHT != 0 {
        (*vis).colormap = colormaps;
    } else {
        (*vis).colormap = *spritelights.offset((MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as isize);
    }
    R_DrawVisSprite(vis, (*vis).x1, (*vis).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPlayerSprites() {
    let mut i: ::core::ffi::c_int = 0;
    let mut lightnum: ::core::ffi::c_int = 0;
    let mut psp: *mut pspdef_t = ::core::ptr::null_mut::<pspdef_t>();
    lightnum = ((*(*(*(*viewplayer).mo).subsector).sector).lightlevel as ::core::ffi::c_int
        >> LIGHTSEGSHIFT)
        + extralight;
    if lightnum < 0 as ::core::ffi::c_int {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        spritelights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    mfloorclip = &raw mut screenheightarray as *mut ::core::ffi::c_short;
    mceilingclip = &raw mut negonearray as *mut ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    psp = &raw mut (*viewplayer).psprites as *mut pspdef_t;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        if !(*psp).state.is_null() {
            R_DrawPSprite(psp);
        }
        i += 1;
        psp = psp.offset(1);
    }
}
#[no_mangle]
pub static mut vsprsortedhead: vissprite_t = vissprite_s {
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
    count = vissprite_p.offset_from(&raw mut vissprites as *mut vissprite_t) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    unsorted.prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = unsorted.prev;
    if count == 0 {
        return;
    }
    ds = &raw mut vissprites as *mut vissprite_t;
    while ds < vissprite_p {
        (*ds).next = ds.offset(1 as ::core::ffi::c_int as isize) as *mut vissprite_s;
        (*ds).prev = ds.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
        ds = ds.offset(1);
    }
    vissprites[0 as ::core::ffi::c_int as usize].prev = &raw mut unsorted as *mut vissprite_s;
    unsorted.next = (&raw mut vissprites as *mut vissprite_t)
        .offset(0 as ::core::ffi::c_int as isize) as *mut vissprite_t
        as *mut vissprite_s;
    let ref mut fresh0 = (*vissprite_p.offset(-(1 as ::core::ffi::c_int as isize))).next;
    *fresh0 = &raw mut unsorted as *mut vissprite_s;
    unsorted.prev = vissprite_p.offset(-(1 as ::core::ffi::c_int as isize)) as *mut vissprite_s;
    vsprsortedhead.prev = &raw mut vsprsortedhead as *mut vissprite_s;
    vsprsortedhead.next = vsprsortedhead.prev;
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
        (*best).next = &raw mut vsprsortedhead as *mut vissprite_s;
        (*best).prev = vsprsortedhead.prev;
        (*vsprsortedhead.prev).next = best as *mut vissprite_s;
        vsprsortedhead.prev = best as *mut vissprite_s;
        i += 1;
    }
}
static mut clipbot: [::core::ffi::c_short; 320] = [0; 320];
static mut cliptop: [::core::ffi::c_short; 320] = [0; 320];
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
        cliptop[x as usize] = -(2 as ::core::ffi::c_int) as ::core::ffi::c_short;
        clipbot[x as usize] = cliptop[x as usize];
        x += 1;
    }
    ds = ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut drawsegs as *mut drawseg_t {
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
                        if clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 2 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
                        }
                        x += 1;
                    }
                } else if silhouette == 3 as ::core::ffi::c_int {
                    x = r1;
                    while x <= r2 {
                        if clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            clipbot[x as usize] = *(*ds).sprbottomclip.offset(x as isize);
                        }
                        if cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
                            cliptop[x as usize] = *(*ds).sprtopclip.offset(x as isize);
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
        if clipbot[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            clipbot[x as usize] = viewheight as ::core::ffi::c_short;
        }
        if cliptop[x as usize] as ::core::ffi::c_int == -(2 as ::core::ffi::c_int) {
            cliptop[x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        }
        x += 1;
    }
    mfloorclip = &raw mut clipbot as *mut ::core::ffi::c_short;
    mceilingclip = &raw mut cliptop as *mut ::core::ffi::c_short;
    R_DrawVisSprite(spr, (*spr).x1, (*spr).x2);
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawMasked() {
    let mut spr: *mut vissprite_t = ::core::ptr::null_mut::<vissprite_t>();
    let mut ds: *mut drawseg_t = ::core::ptr::null_mut::<drawseg_t>();
    R_SortVisSprites();
    if vissprite_p > &raw mut vissprites as *mut vissprite_t {
        spr = vsprsortedhead.next as *mut vissprite_t;
        while spr != &raw mut vsprsortedhead {
            R_DrawSprite(spr);
            spr = (*spr).next as *mut vissprite_t;
        }
    }
    ds = ds_p.offset(-(1 as ::core::ffi::c_int as isize));
    while ds >= &raw mut drawsegs as *mut drawseg_t {
        if !(*ds).maskedtexturecol.is_null() {
            R_RenderMaskedSegRange(ds, (*ds).x1, (*ds).x2);
        }
        ds = ds.offset(-1);
    }
    if viewangleoffset == 0 {
        R_DrawPlayerSprites();
    }
}
