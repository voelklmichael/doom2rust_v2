use crate::types::*;
use crate::src::i_system::{I_ConsoleStdout, I_Error};
use crate::src::m_misc::{M_StringCopy};
use crate::src::p_mobj::{P_MobjThinker};
use crate::src::w_wad::{W_CacheLumpName, W_CacheLumpNum, W_CheckNumForName, W_GetNumForName, W_LumpLength, W_LumpNameHash, W_ReleaseLumpName};
use crate::src::z_zone::{Z_ChangeTag2, Z_Free, Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawColumnInCache(
    mut patch: *mut column_t,
    mut cache: *mut byte,
    mut originy: ::core::ffi::c_int,
    mut cacheheight: ::core::ffi::c_int,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut position: ::core::ffi::c_int = 0;
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    while (*patch).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
        source = (patch as *mut byte).offset(3 as ::core::ffi::c_int as isize);
        count = (*patch).length as ::core::ffi::c_int;
        position = originy + (*patch).topdelta as ::core::ffi::c_int;
        if position < 0 as ::core::ffi::c_int {
            count += position;
            position = 0 as ::core::ffi::c_int;
        }
        if position + count > cacheheight {
            count = cacheheight - position;
        }
        if count > 0 as ::core::ffi::c_int {
            memcpy(
                cache.offset(position as isize) as *mut ::core::ffi::c_void,
                source as *const ::core::ffi::c_void,
                count as size_t,
            );
        }
        patch = (patch as *mut byte)
            .offset((*patch).length as ::core::ffi::c_int as isize)
            .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_GenerateComposite(g: &mut GameState, mut texnum: ::core::ffi::c_int) {
    let mut block: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut texture: *mut texture_t = ::core::ptr::null_mut::<texture_t>();
    let mut patch: *mut texpatch_t = ::core::ptr::null_mut::<texpatch_t>();
    let mut realpatch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    let mut x: ::core::ffi::c_int = 0;
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut patchcol: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut collump: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut colofs: *mut ::core::ffi::c_ushort = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    texture = *g.r_data.textures.offset(texnum as isize);
    block = Z_Malloc(g.alias(), 
        *g.r_data.texturecompositesize.offset(texnum as isize),
        PU_STATIC as ::core::ffi::c_int,
        g.r_data.texturecomposite.offset(texnum as isize) as *mut *mut byte as *mut ::core::ffi::c_void,
    ) as *mut byte;
    collump = *g.r_data.texturecolumnlump.offset(texnum as isize);
    colofs = *g.r_data.texturecolumnofs.offset(texnum as isize);
    patch = &raw mut (*texture).patches as *mut texpatch_t;
    i = 0 as ::core::ffi::c_int;
    patch = &raw mut (*texture).patches as *mut texpatch_t;
    while i < (*texture).patchcount as ::core::ffi::c_int {
        realpatch = W_CacheLumpNum(g, (*patch).patch, PU_CACHE as ::core::ffi::c_int) as *mut patch_t;
        x1 = (*patch).originx as ::core::ffi::c_int;
        x2 = x1 + (*realpatch).width as ::core::ffi::c_int;
        if x1 < 0 as ::core::ffi::c_int {
            x = 0 as ::core::ffi::c_int;
        } else {
            x = x1;
        }
        if x2 > (*texture).width as ::core::ffi::c_int {
            x2 = (*texture).width as ::core::ffi::c_int;
        }
        while x < x2 {
            if !(*collump.offset(x as isize) as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
                patchcol = (realpatch as *mut byte)
                    .offset((&raw const (*realpatch).columnofs as *const ::core::ffi::c_int).offset(((x - x1) as isize)).read_unaligned() as isize)
                    as *mut column_t;
                R_DrawColumnInCache(
                    patchcol,
                    block.offset(*colofs.offset(x as isize) as ::core::ffi::c_int as isize),
                    (*patch).originy as ::core::ffi::c_int,
                    (*texture).height as ::core::ffi::c_int,
                );
            }
            x += 1;
        }
        i += 1;
        patch = patch.offset(1);
    }
    Z_ChangeTag2(g, 
        block as *mut ::core::ffi::c_void,
        PU_CACHE as ::core::ffi::c_int,
        b"r_data.c\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        286 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn R_GenerateLookup(g: &mut GameState, mut texnum: ::core::ffi::c_int) {
    let mut texture: *mut texture_t = ::core::ptr::null_mut::<texture_t>();
    let mut patchcount: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut patch: *mut texpatch_t = ::core::ptr::null_mut::<texpatch_t>();
    let mut realpatch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    let mut x: ::core::ffi::c_int = 0;
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut collump: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut colofs: *mut ::core::ffi::c_ushort = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    texture = *g.r_data.textures.offset(texnum as isize);
    let ref mut fresh4 = *g.r_data.texturecomposite.offset(texnum as isize);
    *fresh4 = ::core::ptr::null_mut::<byte>();
    *g.r_data.texturecompositesize.offset(texnum as isize) = 0 as ::core::ffi::c_int;
    collump = *g.r_data.texturecolumnlump.offset(texnum as isize);
    colofs = *g.r_data.texturecolumnofs.offset(texnum as isize);
    patchcount = Z_Malloc(g, 
        (*texture).width as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        &raw mut patchcount as *mut ::core::ffi::c_void,
    ) as *mut byte;
    memset(
        patchcount as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (*texture).width as size_t,
    );
    patch = &raw mut (*texture).patches as *mut texpatch_t;
    i = 0 as ::core::ffi::c_int;
    patch = &raw mut (*texture).patches as *mut texpatch_t;
    while i < (*texture).patchcount as ::core::ffi::c_int {
        realpatch = W_CacheLumpNum(g, (*patch).patch, PU_CACHE as ::core::ffi::c_int) as *mut patch_t;
        x1 = (*patch).originx as ::core::ffi::c_int;
        x2 = x1 + (*realpatch).width as ::core::ffi::c_int;
        if x1 < 0 as ::core::ffi::c_int {
            x = 0 as ::core::ffi::c_int;
        } else {
            x = x1;
        }
        if x2 > (*texture).width as ::core::ffi::c_int {
            x2 = (*texture).width as ::core::ffi::c_int;
        }
        while x < x2 {
            let ref mut fresh5 = *patchcount.offset(x as isize);
            *fresh5 = (*fresh5).wrapping_add(1);
            *collump.offset(x as isize) = (*patch).patch as ::core::ffi::c_short;
            *colofs.offset(x as isize) = ((&raw const (*realpatch).columnofs as *const ::core::ffi::c_int).offset(((x - x1) as isize)).read_unaligned()
                + 3 as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
            x += 1;
        }
        i += 1;
        patch = patch.offset(1);
    }
    x = 0 as ::core::ffi::c_int;
    while x < (*texture).width as ::core::ffi::c_int {
        if *patchcount.offset(x as isize) == 0 {
            printf(
                b"R_GenerateLookup: column without a patch (%s)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*texture).name as *mut ::core::ffi::c_char,
            );
            return;
        }
        if *patchcount.offset(x as isize) as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
            *collump.offset(x as isize) = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            *colofs.offset(x as isize) =
                *g.r_data.texturecompositesize.offset(texnum as isize) as ::core::ffi::c_ushort;
            if *g.r_data.texturecompositesize.offset(texnum as isize)
                > 0x10000 as ::core::ffi::c_int - (*texture).height as ::core::ffi::c_int
            {
                I_Error(g, 
                    b"R_GenerateLookup: texture %i is >64k\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    texnum,
                );
            }
            *g.r_data.texturecompositesize.offset(texnum as isize) +=
                (*texture).height as ::core::ffi::c_int;
        }
        x += 1;
    }
    Z_Free(g, patchcount as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn R_GetColumn(g: &mut GameState, 
    mut tex: ::core::ffi::c_int,
    mut col: ::core::ffi::c_int,
) -> *mut byte {
    let mut lump: ::core::ffi::c_int = 0;
    let mut ofs: ::core::ffi::c_int = 0;
    col &= *g.r_data.texturewidthmask.offset(tex as isize);
    lump = *(*g.r_data.texturecolumnlump.offset(tex as isize)).offset(col as isize) as ::core::ffi::c_int;
    ofs = *(*g.r_data.texturecolumnofs.offset(tex as isize)).offset(col as isize) as ::core::ffi::c_int;
    if lump > 0 as ::core::ffi::c_int {
        return (W_CacheLumpNum(g, lump, PU_CACHE as ::core::ffi::c_int) as *mut byte)
            .offset(ofs as isize);
    }
    if (*g.r_data.texturecomposite.offset(tex as isize)).is_null() {
        R_GenerateComposite(g, tex);
    }
    return (*g.r_data.texturecomposite.offset(tex as isize)).offset(ofs as isize);
}
unsafe extern "C" fn GenerateTextureHashTable(g: &mut GameState) {
    let mut rover: *mut *mut texture_t = ::core::ptr::null_mut::<*mut texture_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut key: ::core::ffi::c_int = 0;
    g.r_data.textures_hashtable = Z_Malloc(g.alias(), 
        (::core::mem::size_of::<*mut texture_t>() as usize).wrapping_mul(g.r_data.numtextures as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut texture_t;
    memset(
        g.r_data.textures_hashtable as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<*mut texture_t>() as size_t).wrapping_mul(g.r_data.numtextures as size_t),
    );
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numtextures {
        (**g.r_data.textures.offset(i as isize)).index = i;
        key = W_LumpNameHash(
            &raw mut (**g.r_data.textures.offset(i as isize)).name as *mut ::core::ffi::c_char,
        )
        .wrapping_rem(g.r_data.numtextures as ::core::ffi::c_uint) as ::core::ffi::c_int;
        rover = g.r_data.textures_hashtable.offset(key as isize) as *mut *mut texture_t;
        while !(*rover).is_null() {
            rover = &raw mut (**rover).next;
        }
        let ref mut fresh3 = (**g.r_data.textures.offset(i as isize)).next;
        *fresh3 = ::core::ptr::null_mut::<texture_t>();
        *rover = *g.r_data.textures.offset(i as isize);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitTextures(g: &mut GameState) {
    let mut mtexture: *mut maptexture_t = ::core::ptr::null_mut::<maptexture_t>();
    let mut texture: *mut texture_t = ::core::ptr::null_mut::<texture_t>();
    let mut mpatch: *mut mappatch_t = ::core::ptr::null_mut::<mappatch_t>();
    let mut patch: *mut texpatch_t = ::core::ptr::null_mut::<texpatch_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut maptex: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut maptex2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut maptex1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut name: [::core::ffi::c_char; 9] = [0; 9];
    let mut names: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name_p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut patchlookup: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut totalwidth: ::core::ffi::c_int = 0;
    let mut nummappatches: ::core::ffi::c_int = 0;
    let mut offset: ::core::ffi::c_int = 0;
    let mut maxoff: ::core::ffi::c_int = 0;
    let mut maxoff2: ::core::ffi::c_int = 0;
    let mut numtextures1: ::core::ffi::c_int = 0;
    let mut numtextures2: ::core::ffi::c_int = 0;
    let mut directory: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut temp1: ::core::ffi::c_int = 0;
    let mut temp2: ::core::ffi::c_int = 0;
    let mut temp3: ::core::ffi::c_int = 0;
    name[8 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
    names = W_CacheLumpName(g, 
        b"PNAMES\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut ::core::ffi::c_char;
    nummappatches = *(names as *mut ::core::ffi::c_int);
    name_p = names.offset(4 as ::core::ffi::c_int as isize);
    patchlookup = Z_Malloc(g, 
        (nummappatches as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < nummappatches {
        M_StringCopy(
            &raw mut name as *mut ::core::ffi::c_char,
            name_p.offset((i * 8 as ::core::ffi::c_int) as isize),
            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
        );
        *patchlookup.offset(i as isize) =
            W_CheckNumForName(g, &raw mut name as *mut ::core::ffi::c_char);
        i += 1;
    }
    W_ReleaseLumpName(g, 
        b"PNAMES\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    maptex1 = W_CacheLumpName(g, 
        b"TEXTURE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut ::core::ffi::c_int;
    maptex = maptex1;
    numtextures1 = *maptex;
    maxoff = W_LumpLength(g.alias(), W_GetNumForName(g, 
        b"TEXTURE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_uint);
    directory = maptex.offset(1 as ::core::ffi::c_int as isize);
    if W_CheckNumForName(g, 
        b"TEXTURE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != -(1 as ::core::ffi::c_int)
    {
        maptex2 = W_CacheLumpName(g, 
            b"TEXTURE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_STATIC as ::core::ffi::c_int,
        ) as *mut ::core::ffi::c_int;
        numtextures2 = *maptex2;
        maxoff2 = W_LumpLength(g.alias(), W_GetNumForName(g, 
            b"TEXTURE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) as ::core::ffi::c_uint);
    } else {
        maptex2 = ::core::ptr::null_mut::<::core::ffi::c_int>();
        numtextures2 = 0 as ::core::ffi::c_int;
        maxoff2 = 0 as ::core::ffi::c_int;
    }
    g.r_data.numtextures = numtextures1 + numtextures2;
    g.r_data.textures = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize).wrapping_mul(::core::mem::size_of::<*mut texture_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut texture_t;
    g.r_data.texturecolumnlump = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_short>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut ::core::ffi::c_short;
    g.r_data.texturecolumnofs = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_ushort>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut ::core::ffi::c_ushort;
    g.r_data.texturecomposite = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize).wrapping_mul(::core::mem::size_of::<*mut byte>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut *mut byte;
    g.r_data.texturecompositesize = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_int;
    g.r_data.texturewidthmask = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_int;
    g.r_data.textureheight = Z_Malloc(g.alias(), 
        (g.r_data.numtextures as usize).wrapping_mul(::core::mem::size_of::<fixed_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fixed_t;
    totalwidth = 0 as ::core::ffi::c_int;
    temp1 = W_GetNumForName(g, 
        b"S_START\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    temp2 = W_GetNumForName(g, 
        b"S_END\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) - 1 as ::core::ffi::c_int;
    temp3 = (temp2 - temp1 + 63 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int
        + (g.r_data.numtextures + 63 as ::core::ffi::c_int) / 64 as ::core::ffi::c_int;
    if I_ConsoleStdout() != 0 {
        printf(b"[\0" as *const u8 as *const ::core::ffi::c_char);
        i = 0 as ::core::ffi::c_int;
        while i < temp3 + 9 as ::core::ffi::c_int {
            printf(b" \0" as *const u8 as *const ::core::ffi::c_char);
            i += 1;
        }
        printf(b"]\0" as *const u8 as *const ::core::ffi::c_char);
        i = 0 as ::core::ffi::c_int;
        while i < temp3 + 10 as ::core::ffi::c_int {
            printf(b"\x08\0" as *const u8 as *const ::core::ffi::c_char);
            i += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numtextures {
        if i & 63 as ::core::ffi::c_int == 0 {
            printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if i == numtextures1 {
            maptex = maptex2;
            maxoff = maxoff2;
            directory = maptex.offset(1 as ::core::ffi::c_int as isize);
        }
        offset = *directory;
        if offset > maxoff {
            I_Error(g, 
                b"R_InitTextures: bad texture directory\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        mtexture = (maptex as *mut byte).offset(offset as isize) as *mut maptexture_t;
        let ref mut fresh0 = *g.r_data.textures.offset(i as isize);
        *fresh0 = Z_Malloc(g, 
            (::core::mem::size_of::<texture_t>() as usize).wrapping_add(
                (::core::mem::size_of::<texpatch_t>() as usize).wrapping_mul(
                    ((*mtexture).patchcount as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        as usize,
                ),
            ) as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut texture_t;
        texture = *fresh0;
        (*texture).width = (*mtexture).width;
        (*texture).height = (*mtexture).height;
        (*texture).patchcount = (*mtexture).patchcount;
        memcpy(
            &raw mut (*texture).name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*mtexture).name as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
        );
        mpatch = (&raw mut (*mtexture).patches as *mut mappatch_t)
            .offset(0 as ::core::ffi::c_int as isize) as *mut mappatch_t;
        patch = (&raw mut (*texture).patches as *mut texpatch_t)
            .offset(0 as ::core::ffi::c_int as isize) as *mut texpatch_t;
        j = 0 as ::core::ffi::c_int;
        while j < (*texture).patchcount as ::core::ffi::c_int {
            (*patch).originx = (*mpatch).originx;
            (*patch).originy = (*mpatch).originy;
            (*patch).patch = *patchlookup.offset((*mpatch).patch as isize);
            if (*patch).patch == -(1 as ::core::ffi::c_int) {
                I_Error(g, 
                    b"R_InitTextures: Missing patch in texture %s\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut (*texture).name as *mut ::core::ffi::c_char,
                );
            }
            j += 1;
            mpatch = mpatch.offset(1);
            patch = patch.offset(1);
        }
        let ref mut fresh1 = *g.r_data.texturecolumnlump.offset(i as isize);
        *fresh1 = Z_Malloc(g, 
            ((*texture).width as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>() as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut ::core::ffi::c_short;
        let ref mut fresh2 = *g.r_data.texturecolumnofs.offset(i as isize);
        *fresh2 = Z_Malloc(g, 
            ((*texture).width as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut ::core::ffi::c_ushort;
        j = 1 as ::core::ffi::c_int;
        while j * 2 as ::core::ffi::c_int <= (*texture).width as ::core::ffi::c_int {
            j <<= 1 as ::core::ffi::c_int;
        }
        *g.r_data.texturewidthmask.offset(i as isize) = j - 1 as ::core::ffi::c_int;
        *g.r_data.textureheight.offset(i as isize) =
            (((*texture).height as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        totalwidth += (*texture).width as ::core::ffi::c_int;
        i += 1;
        directory = directory.offset(1);
    }
    Z_Free(g, patchlookup as *mut ::core::ffi::c_void);
    W_ReleaseLumpName(g, 
        b"TEXTURE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if !maptex2.is_null() {
        W_ReleaseLumpName(g, 
            b"TEXTURE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numtextures {
        R_GenerateLookup(g, i);
        i += 1;
    }
    g.r_data.texturetranslation = Z_Malloc(g.alias(), 
        ((g.r_data.numtextures + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numtextures {
        *g.r_data.texturetranslation.offset(i as isize) = i;
        i += 1;
    }
    GenerateTextureHashTable(g);
}
#[no_mangle]
pub unsafe extern "C" fn R_InitFlats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    g.r_data.firstflat = W_GetNumForName(g, 
        b"F_START\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) + 1 as ::core::ffi::c_int;
    g.r_data.lastflat = W_GetNumForName(g, 
        b"F_END\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) - 1 as ::core::ffi::c_int;
    g.r_data.numflats = g.r_data.lastflat - g.r_data.firstflat + 1 as ::core::ffi::c_int;
    g.r_data.flattranslation = Z_Malloc(g.alias(), 
        ((g.r_data.numflats + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numflats {
        *g.r_data.flattranslation.offset(i as isize) = i;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitSpriteLumps(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut patch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    g.r_data.firstspritelump = W_GetNumForName(g, 
        b"S_START\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) + 1 as ::core::ffi::c_int;
    g.r_data.lastspritelump = W_GetNumForName(g, 
        b"S_END\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) - 1 as ::core::ffi::c_int;
    g.r_data.numspritelumps = g.r_data.lastspritelump - g.r_data.firstspritelump + 1 as ::core::ffi::c_int;
    g.r_data.spritewidth = Z_Malloc(g.alias(), 
        (g.r_data.numspritelumps as usize).wrapping_mul(::core::mem::size_of::<fixed_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fixed_t;
    g.r_data.spriteoffset = Z_Malloc(g.alias(), 
        (g.r_data.numspritelumps as usize).wrapping_mul(::core::mem::size_of::<fixed_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fixed_t;
    g.r_data.spritetopoffset = Z_Malloc(g.alias(), 
        (g.r_data.numspritelumps as usize).wrapping_mul(::core::mem::size_of::<fixed_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numspritelumps {
        if i & 63 as ::core::ffi::c_int == 0 {
            printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
        }
        patch = W_CacheLumpNum(g.alias(), g.r_data.firstspritelump + i, PU_CACHE as ::core::ffi::c_int) as *mut patch_t;
        *g.r_data.spritewidth.offset(i as isize) =
            (((*patch).width as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        *g.r_data.spriteoffset.offset(i as isize) =
            (((*patch).leftoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        *g.r_data.spritetopoffset.offset(i as isize) =
            (((*patch).topoffset as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_InitColormaps(g: &mut GameState) {
    let mut lump: ::core::ffi::c_int = 0;
    lump = W_GetNumForName(g, 
        b"COLORMAP\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    g.r_data.colormaps = W_CacheLumpNum(g, lump, PU_STATIC as ::core::ffi::c_int) as *mut lighttable_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitData(g: &mut GameState) {
    R_InitTextures(g);
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitFlats(g);
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitSpriteLumps(g);
    printf(b".\0" as *const u8 as *const ::core::ffi::c_char);
    R_InitColormaps(g);
}
#[no_mangle]
pub unsafe extern "C" fn R_FlatNumForName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut namet: [::core::ffi::c_char; 9] = [0; 9];
    i = W_CheckNumForName(g, name);
    if i == -(1 as ::core::ffi::c_int) {
        namet[8 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
        memcpy(
            &raw mut namet as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            name as *const ::core::ffi::c_void,
            8 as size_t,
        );
        I_Error(g, 
            b"R_FlatNumForName: %s not found\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw mut namet as *mut ::core::ffi::c_char,
        );
    }
    return i - g.r_data.firstflat;
}
#[no_mangle]
pub unsafe extern "C" fn R_CheckTextureNumForName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut texture: *mut texture_t = ::core::ptr::null_mut::<texture_t>();
    let mut key: ::core::ffi::c_int = 0;
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '-' as i32 {
        return 0 as ::core::ffi::c_int;
    }
    key =
        W_LumpNameHash(name).wrapping_rem(g.r_data.numtextures as ::core::ffi::c_uint) as ::core::ffi::c_int;
    texture = *g.r_data.textures_hashtable.offset(key as isize);
    while !texture.is_null() {
        if strncasecmp(
            &raw mut (*texture).name as *mut ::core::ffi::c_char,
            name,
            8 as size_t,
        ) == 0
        {
            return (*texture).index;
        }
        texture = (*texture).next;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn R_TextureNumForName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = R_CheckTextureNumForName(g, name);
    if i == -(1 as ::core::ffi::c_int) {
        I_Error(g, 
            b"R_TextureNumForName: %s not found\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name,
        );
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn R_PrecacheLevel(g: &mut GameState) {
    let mut flatpresent: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut texturepresent: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut spritepresent: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut lump: ::core::ffi::c_int = 0;
    let mut texture: *mut texture_t = ::core::ptr::null_mut::<texture_t>();
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut sf: *mut spriteframe_t = ::core::ptr::null_mut::<spriteframe_t>();
    if g.g_game.demoplayback != 0 {
        return;
    }
    flatpresent =
        Z_Malloc(g.alias(), g.r_data.numflats, PU_STATIC as ::core::ffi::c_int, NULL) as *mut ::core::ffi::c_char;
    memset(
        flatpresent as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        g.r_data.numflats as size_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        *flatpresent.offset((*g.p_setup.sectors.offset(i as isize)).floorpic as isize) =
            1 as ::core::ffi::c_char;
        *flatpresent.offset((*g.p_setup.sectors.offset(i as isize)).ceilingpic as isize) =
            1 as ::core::ffi::c_char;
        i += 1;
    }
    g.r_data.flatmemory = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numflats {
        if *flatpresent.offset(i as isize) != 0 {
            lump = g.r_data.firstflat + i;
            g.r_data.flatmemory += (*g.w_wad.lumpinfo.offset(lump as isize)).size;
            W_CacheLumpNum(g, lump, PU_CACHE as ::core::ffi::c_int);
        }
        i += 1;
    }
    Z_Free(g, flatpresent as *mut ::core::ffi::c_void);
    texturepresent =
        Z_Malloc(g.alias(), g.r_data.numtextures, PU_STATIC as ::core::ffi::c_int, NULL) as *mut ::core::ffi::c_char;
    memset(
        texturepresent as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        g.r_data.numtextures as size_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsides {
        *texturepresent.offset((*g.p_setup.sides.offset(i as isize)).toptexture as isize) =
            1 as ::core::ffi::c_char;
        *texturepresent.offset((*g.p_setup.sides.offset(i as isize)).midtexture as isize) =
            1 as ::core::ffi::c_char;
        *texturepresent.offset((*g.p_setup.sides.offset(i as isize)).bottomtexture as isize) =
            1 as ::core::ffi::c_char;
        i += 1;
    }
    *texturepresent.offset(g.r_sky.skytexture as isize) = 1 as ::core::ffi::c_char;
    g.r_data.texturememory = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_data.numtextures {
        if !(*texturepresent.offset(i as isize) == 0) {
            texture = *g.r_data.textures.offset(i as isize);
            j = 0 as ::core::ffi::c_int;
            while j < (*texture).patchcount as ::core::ffi::c_int {
                lump = (*(&raw mut (*texture).patches as *mut texpatch_t).offset(j as isize)).patch;
                g.r_data.texturememory += (*g.w_wad.lumpinfo.offset(lump as isize)).size;
                W_CacheLumpNum(g, lump, PU_CACHE as ::core::ffi::c_int);
                j += 1;
            }
        }
        i += 1;
    }
    Z_Free(g, texturepresent as *mut ::core::ffi::c_void);
    spritepresent =
        Z_Malloc(g.alias(), g.r_things.numsprites, PU_STATIC as ::core::ffi::c_int, NULL) as *mut ::core::ffi::c_char;
    memset(
        spritepresent as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        g.r_things.numsprites as size_t,
    );
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinkers[ti_th];
        ti_th += 1;
        if th.is_null() {
            continue;
        }
        if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()),
            )
        {
            *spritepresent.offset((*(th as *mut mobj_t)).sprite as isize) =
                1 as ::core::ffi::c_char;
        }
    }
    g.r_data.spritememory = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_things.numsprites {
        if !(*spritepresent.offset(i as isize) == 0) {
            j = 0 as ::core::ffi::c_int;
            while j < (*g.r_things.sprites.offset(i as isize)).numframes {
                sf = (*g.r_things.sprites.offset(i as isize))
                    .spriteframes
                    .offset(j as isize) as *mut spriteframe_t;
                k = 0 as ::core::ffi::c_int;
                while k < 8 as ::core::ffi::c_int {
                    lump = g.r_data.firstspritelump + (*sf).lump[k as usize] as ::core::ffi::c_int;
                    g.r_data.spritememory += (*g.w_wad.lumpinfo.offset(lump as isize)).size;
                    W_CacheLumpNum(g, lump, PU_CACHE as ::core::ffi::c_int);
                    k += 1;
                }
                j += 1;
            }
        }
        i += 1;
    }
    Z_Free(g, spritepresent as *mut ::core::ffi::c_void);
}

pub struct RDataState {
    pub firstflat: ::core::ffi::c_int,
    pub lastflat: ::core::ffi::c_int,
    pub numflats: ::core::ffi::c_int,
    pub firstpatch: ::core::ffi::c_int,
    pub lastpatch: ::core::ffi::c_int,
    pub numpatches: ::core::ffi::c_int,
    pub firstspritelump: ::core::ffi::c_int,
    pub lastspritelump: ::core::ffi::c_int,
    pub numspritelumps: ::core::ffi::c_int,
    pub numtextures: ::core::ffi::c_int,
    pub textures: *mut *mut texture_t,
    pub textures_hashtable: *mut *mut texture_t,
    pub texturewidthmask: *mut ::core::ffi::c_int,
    pub textureheight: *mut fixed_t,
    pub texturecompositesize: *mut ::core::ffi::c_int,
    pub texturecolumnlump: *mut *mut ::core::ffi::c_short,
    pub texturecolumnofs: *mut *mut ::core::ffi::c_ushort,
    pub texturecomposite: *mut *mut byte,
    pub flattranslation: *mut ::core::ffi::c_int,
    pub texturetranslation: *mut ::core::ffi::c_int,
    pub spritewidth: *mut fixed_t,
    pub spriteoffset: *mut fixed_t,
    pub spritetopoffset: *mut fixed_t,
    pub colormaps: *mut lighttable_t,
    pub flatmemory: ::core::ffi::c_int,
    pub texturememory: ::core::ffi::c_int,
    pub spritememory: ::core::ffi::c_int,
}
impl RDataState {
    pub const fn new() -> Self {
        Self {
            firstflat: 0,
            lastflat: 0,
            numflats: 0,
            firstpatch: 0,
            lastpatch: 0,
            numpatches: 0,
            firstspritelump: 0,
            lastspritelump: 0,
            numspritelumps: 0,
            numtextures: 0,
            textures: ::core::ptr::null::<*mut texture_t>() as *mut *mut texture_t,
            textures_hashtable: ::core::ptr::null::<*mut texture_t>() as *mut *mut texture_t,
            texturewidthmask: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
            textureheight: ::core::ptr::null::<fixed_t>() as *mut fixed_t,
            texturecompositesize: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
            texturecolumnlump: ::core::ptr::null::<*mut ::core::ffi::c_short>() as *mut *mut ::core::ffi::c_short,
            texturecolumnofs: ::core::ptr::null::<*mut ::core::ffi::c_ushort>() as *mut *mut ::core::ffi::c_ushort,
            texturecomposite: ::core::ptr::null::<*mut byte>() as *mut *mut byte,
            flattranslation: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
            texturetranslation: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
            spritewidth: ::core::ptr::null::<fixed_t>() as *mut fixed_t,
            spriteoffset: ::core::ptr::null::<fixed_t>() as *mut fixed_t,
            spritetopoffset: ::core::ptr::null::<fixed_t>() as *mut fixed_t,
            colormaps: ::core::ptr::null::<lighttable_t>() as *mut lighttable_t,
            flatmemory: 0,
            texturememory: 0,
            spritememory: 0,
        }
    }
}
