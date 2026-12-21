#![forbid(unsafe_code)]
//! Sprite and player-weapon rendering (C: r_things.c).
use crate::src::game::GameState;
use crate::src::i_system::I_Error;
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_draw::{src_bytes, Src, CM_NULL};
use crate::src::r_main::{R_PointOnSegSide, R_PointToAngle};
use crate::src::r_plane::{CLIP_BOT, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, CLIP_TOP};
use crate::src::r_segs::R_RenderMaskedSegRange;
use crate::src::w_wad::W_GetNumForName;
use crate::src::w_wad::W_LumpData;
use crate::types::SectorRef;
use crate::types::*;
pub fn R_InstallSpriteLump(
    g: &mut GameState,
    lump: i32,
    frame: u32,
    mut rotation: u32,
    flipped: bool,
) {
    let mut r: i32 = 0;
    if frame >= 29_u32 || rotation > 8_u32 {
        I_Error(
            g,
            &::std::format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump),
        );
    }
    if frame as i32 > g.r_things.maxframe {
        g.r_things.maxframe = frame as i32;
    }
    if rotation == 0_u32 {
        if g.r_things.sprtemp[frame as usize].rotate == 0 {
            {
                let __a0 = &::std::format!(
                    "R_InitSprites: Sprite {} frame {} has multip rot=0 lump",
                    g.r_things.spritename,
                    ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
                );
                I_Error(g, __a0);
            };
        }
        if g.r_things.sprtemp[frame as usize].rotate == 1 {
            {
                let __a0 = &::std::format!(
                    "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
                    g.r_things.spritename,
                    ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
                );
                I_Error(g, __a0);
            };
        }
        g.r_things.sprtemp[frame as usize].rotate = 0;
        r = 0;
        while r < 8 {
            g.r_things.sprtemp[frame as usize].lump[r as usize] =
                (lump - g.r_data.firstspritelump) as i16;
            g.r_things.sprtemp[frame as usize].flip[r as usize] = flipped as byte;
            r += 1;
        }
        return;
    }
    if g.r_things.sprtemp[frame as usize].rotate == 0 {
        {
            let __a0 = &::std::format!(
                "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
                g.r_things.spritename,
                ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
            );
            I_Error(g, __a0);
        };
    }
    g.r_things.sprtemp[frame as usize].rotate = 1;
    rotation = rotation.wrapping_sub(1);
    if g.r_things.sprtemp[frame as usize].lump[rotation as usize] as i32 != -1 {
        {
            let __a0 = &::std::format!(
                "R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it",
                g.r_things.spritename,
                ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char),
                ((('1' as i32 as u32).wrapping_add(rotation)) as u8 as char)
            );
            I_Error(g, __a0);
        };
    }
    g.r_things.sprtemp[frame as usize].lump[rotation as usize] =
        (lump - g.r_data.firstspritelump) as i16;
    g.r_things.sprtemp[frame as usize].flip[rotation as usize] = flipped as byte;
}
pub fn R_InitSpriteDefs(g: &mut GameState, namelist: &[&'static str]) {
    let mut i: i32 = 0;
    let mut l: i32 = 0;
    let mut frame: i32 = 0;
    let mut rotation: i32 = 0;
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    let mut patched: i32 = 0;
    g.r_things.numsprites = namelist
        .iter()
        .position(|s| s.is_empty())
        .unwrap_or(namelist.len()) as i32;
    if g.r_things.numsprites == 0 {
        return;
    }
    g.r_things.sprites = vec![
        spritedef_t {
            numframes: 0,
            spriteframes: Vec::new()
        };
        g.r_things.numsprites as usize
    ];
    start = g.r_data.firstspritelump - 1;
    end = g.r_data.lastspritelump + 1;
    i = 0;
    while i < g.r_things.numsprites {
        g.r_things.spritename = namelist[i as usize];
        g.r_things.sprtemp = [spriteframe_t {
            rotate: u32::MAX,
            lump: [-1; 8],
            flip: [0xff; 8],
        }; 29];
        g.r_things.maxframe = -1;
        l = start + 1;
        while l < end {
            let lump_name4: [u8; 4] = {
                let n = &g.w_wad.lumps[l as usize].name;
                [n[0] as u8, n[1] as u8, n[2] as u8, n[3] as u8]
            };
            if lump_name4.eq_ignore_ascii_case(&g.r_things.spritename.as_bytes()[..4]) {
                frame = g.w_wad.lumps[l as usize].name[4_usize] as i32 - 'A' as i32;
                rotation = g.w_wad.lumps[l as usize].name[5_usize] as i32 - '0' as i32;
                if g.doomstat.modifiedgame {
                    patched = {
                        let __a0 =
                            crate::src::cstr::name8(&g.w_wad.lumps[l as usize].name).to_string();
                        W_GetNumForName(g, &__a0)
                    };
                } else {
                    patched = l;
                }
                R_InstallSpriteLump(g, patched, frame as u32, rotation as u32, false);
                if g.w_wad.lumps[l as usize].name[6_usize] != 0 {
                    frame = g.w_wad.lumps[l as usize].name[6_usize] as i32 - 'A' as i32;
                    rotation = g.w_wad.lumps[l as usize].name[7_usize] as i32 - '0' as i32;
                    R_InstallSpriteLump(g, l, frame as u32, rotation as u32, true);
                }
            }
            l += 1;
        }
        if g.r_things.maxframe == -1 {
            g.r_things.sprites[i as usize].numframes = 0;
        } else {
            g.r_things.maxframe += 1;
            frame = 0;
            while frame < g.r_things.maxframe {
                match g.r_things.sprtemp[frame as usize].rotate as i32 {
                    -1 => {
                        {
                            let __a0 = &::std::format!(
                                "R_InitSprites: No patches found for {} frame {}",
                                g.r_things.spritename,
                                ((frame + 'A' as i32) as u8 as char)
                            );
                            I_Error(g, __a0);
                        };
                    }
                    1 => {
                        rotation = 0;
                        while rotation < 8 {
                            if g.r_things.sprtemp[frame as usize].lump[rotation as usize] as i32
                                == -1
                            {
                                {
                                    let __a0 = &::std::format!(
                                        "R_InitSprites: Sprite {} frame {} is missing rotations",
                                        g.r_things.spritename,
                                        ((frame + 'A' as i32) as u8 as char)
                                    );
                                    I_Error(g, __a0);
                                };
                            }
                            rotation += 1;
                        }
                    }
                    0 | _ => {}
                }
                frame += 1;
            }
            g.r_things.sprites[i as usize].numframes = g.r_things.maxframe;
            g.r_things.sprites[i as usize].spriteframes =
                g.r_things.sprtemp[..g.r_things.maxframe as usize].to_vec();
        }
        i += 1;
    }
}
pub fn R_InitSprites(g: &mut GameState, namelist: &[&'static str]) {
    let mut i: i32 = 0;
    i = 0;
    while i < SCREENWIDTH {
        g.r_plane.clipmem[(CLIP_NEGONE + i as isize) as usize] = -1_i16;
        i += 1;
    }
    R_InitSpriteDefs(g, namelist);
}
pub fn R_ClearSprites(g: &mut GameState) {
    g.r_things.vissprite_p = 0;
}
/// Index of a new vissprite; at the limit the extra overflow slot (index MAXVISSPRITES) is reused.
pub fn R_NewVisSprite(g: &mut GameState) -> usize {
    if g.r_things.vissprite_p == MAXVISSPRITES as usize {
        return MAXVISSPRITES as usize;
    }
    g.r_things.vissprite_p += 1;
    g.r_things.vissprite_p - 1
}
/// Draws the posts of the patch column starting at `col_ofs` in `src`; bytes outside the
/// source read as 0xff (end of column).
pub fn R_DrawMaskedColumn(g: &mut GameState, src: Src, col_ofs: usize) {
    let basetexturemid = g.r_draw.dc_texturemid;
    let mut p = col_ofs;
    loop {
        let (topdelta, length) = {
            let d = src_bytes(&g.w_wad.lumps, &g.r_data.texturecomposite, src);
            (
                d.get(p).copied().unwrap_or(0xff) as i32,
                d.get(p.wrapping_add(1)).copied().unwrap_or(0) as i32,
            )
        };
        if topdelta == 0xff {
            break;
        }
        let topscreen = g
            .r_things
            .sprtopscreen
            .wrapping_add(g.r_things.spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(g.r_things.spryscale.wrapping_mul(length));
        g.r_draw.dc_yl = (topscreen + FRACUNIT - 1) >> FRACBITS;
        g.r_draw.dc_yh = (bottomscreen - 1) >> FRACBITS;
        let x = g.r_draw.dc_x as isize;
        if g.r_draw.dc_yh >= g.r_plane.clipmem[(g.r_things.mfloorclip + x) as usize] as i32 {
            g.r_draw.dc_yh = g.r_plane.clipmem[(g.r_things.mfloorclip + x) as usize] as i32 - 1;
        }
        if g.r_draw.dc_yl <= g.r_plane.clipmem[(g.r_things.mceilingclip + x) as usize] as i32 {
            g.r_draw.dc_yl = g.r_plane.clipmem[(g.r_things.mceilingclip + x) as usize] as i32 + 1;
        }
        if g.r_draw.dc_yl <= g.r_draw.dc_yh {
            g.r_draw.dc_source = src;
            g.r_draw.dc_source_ofs = p.wrapping_add(3);
            g.r_draw.dc_texturemid = basetexturemid - (topdelta << FRACBITS);
            g.r_main.colfunc.expect("non-null function pointer")(g);
        }
        p = p.wrapping_add(length as usize).wrapping_add(4);
    }
    g.r_draw.dc_texturemid = basetexturemid;
}
pub fn R_DrawVisSprite(g: &mut GameState, vis: vissprite_t, _x1: i32, _x2: i32) {
    let lump = (vis.patch + g.r_data.firstspritelump) as usize;
    W_LumpData(g, lump as u32);
    g.r_draw.dc_colormap = vis.colormap;
    if g.r_draw.dc_colormap == CM_NULL {
        g.r_main.colfunc = g.r_main.fuzzcolfunc;
    } else if vis.mobjflags & MF_TRANSLATION as i32 != 0 {
        g.r_main.colfunc = g.r_main.transcolfunc;
        g.r_draw.dc_translation = (((vis.mobjflags & MF_TRANSLATION as i32)
            >> (MF_TRANSSHIFT as i32 - 8)) as isize
            - 256) as usize;
    }
    g.r_draw.dc_iscale = vis.xiscale.wrapping_abs() >> g.r_main.detailshift;
    g.r_draw.dc_texturemid = vis.texturemid;
    let mut frac = vis.startfrac;
    g.r_things.spryscale = vis.scale;
    g.r_things.sprtopscreen =
        g.r_main.centeryfrac - FixedMul(g.r_draw.dc_texturemid, g.r_things.spryscale);
    g.r_draw.dc_x = vis.x1;
    while g.r_draw.dc_x <= vis.x2 {
        let texturecolumn = frac >> FRACBITS;
        let (width, colofs) = {
            let d = &g.w_wad.lumps[lump].data;
            (
                crate::src::r_data::rd_i16(d, 0) as i32,
                crate::src::r_data::rd_i32(
                    d,
                    8usize.wrapping_add((texturecolumn as isize as usize).wrapping_mul(4)),
                ) as usize,
            )
        };
        if texturecolumn < 0 || texturecolumn >= width {
            I_Error(g, "R_DrawSpriteRange: bad texturecolumn");
        }
        R_DrawMaskedColumn(g, Src::Lump(lump), colofs);
        g.r_draw.dc_x += 1;
        frac += vis.xiscale;
    }
    g.r_main.colfunc = g.r_main.basecolfunc;
}
pub fn R_ProjectSprite(g: &mut GameState, thing_ref: MobjRef) {
    let thing = *g.p_tick.mobj(thing_ref);
    let mut tr_x: fixed_t = 0;
    let mut tr_y: fixed_t = 0;
    let mut gxt: fixed_t = 0;
    let mut gyt: fixed_t = 0;
    let mut tx: fixed_t = 0;
    let mut tz: fixed_t = 0;
    let mut xscale: fixed_t = 0;
    let mut x1: i32 = 0;
    let mut x2: i32 = 0;
    let mut lump: i32 = 0;
    let mut rot: u32 = 0;
    let mut flip: bool = false;
    let mut index: i32 = 0;

    let mut ang: angle_t = 0;
    let mut iscale: fixed_t = 0;
    tr_x = thing.x - g.r_main.viewx;
    tr_y = thing.y - g.r_main.viewy;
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
    if (tx as i32).wrapping_abs() > tz << 2 {
        return;
    }
    if thing.sprite >= g.r_things.numsprites as u32 {
        I_Error(
            g,
            &::std::format!("R_ProjectSprite: invalid sprite number {} ", {
                thing.sprite
            }),
        );
    }
    let sprdef = &g.r_things.sprites[thing.sprite as usize];
    if thing.frame & FF_FRAMEMASK >= sprdef.numframes {
        I_Error(
            g,
            &::std::format!(
                "R_ProjectSprite: invalid sprite frame {} : {} ",
                { thing.sprite },
                thing.frame
            ),
        );
    }
    let sprframe = sprdef.spriteframes[(thing.frame & FF_FRAMEMASK) as usize];
    if sprframe.rotate != 0 {
        ang = R_PointToAngle(g, thing.x, thing.y);
        rot = (ang as u32)
            .wrapping_sub(thing.angle)
            .wrapping_add(((ANG45 / 2) as u32).wrapping_mul(9_u32))
            >> 29;
        lump = sprframe.lump[rot as usize] as i32;
        flip = (sprframe.flip[rot as usize]) != 0;
    } else {
        lump = sprframe.lump[0] as i32;
        flip = (sprframe.flip[0]) != 0;
    }
    tx -= g.r_data.spriteoffset[lump as usize];
    x1 = (g.r_main.centerxfrac + FixedMul(tx, xscale)) >> FRACBITS;
    if x1 > g.r_draw.viewwidth {
        return;
    }
    tx += g.r_data.spritewidth[lump as usize];
    x2 = ((g.r_main.centerxfrac + FixedMul(tx, xscale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    let vis: usize = R_NewVisSprite(g);
    g.r_things.vissprites[vis].mobjflags = thing.flags;
    g.r_things.vissprites[vis].scale = xscale << g.r_main.detailshift;
    g.r_things.vissprites[vis].gx = thing.x;
    g.r_things.vissprites[vis].gy = thing.y;
    g.r_things.vissprites[vis].gz = thing.z;
    g.r_things.vissprites[vis].gzt = thing.z + g.r_data.spritetopoffset[lump as usize];
    g.r_things.vissprites[vis].texturemid = g.r_things.vissprites[vis].gzt - g.r_main.viewz;
    g.r_things.vissprites[vis].x1 = if x1 < 0 { 0 } else { x1 };
    g.r_things.vissprites[vis].x2 = if x2 >= g.r_draw.viewwidth {
        g.r_draw.viewwidth - 1
    } else {
        x2
    };
    iscale = FixedDiv(FRACUNIT, xscale);
    if flip {
        g.r_things.vissprites[vis].startfrac = g.r_data.spritewidth[lump as usize] - 1;
        g.r_things.vissprites[vis].xiscale = -iscale;
    } else {
        g.r_things.vissprites[vis].startfrac = 0 as fixed_t;
        g.r_things.vissprites[vis].xiscale = iscale;
    }
    if g.r_things.vissprites[vis].x1 > x1 {
        g.r_things.vissprites[vis].startfrac +=
            g.r_things.vissprites[vis].xiscale * (g.r_things.vissprites[vis].x1 - x1);
    }
    g.r_things.vissprites[vis].patch = lump;
    if thing.flags & MF_SHADOW as i32 != 0 {
        g.r_things.vissprites[vis].colormap = CM_NULL;
    } else if g.r_main.fixedcolormap != CM_NULL {
        g.r_things.vissprites[vis].colormap = g.r_main.fixedcolormap;
    } else if thing.frame & FF_FULLBRIGHT != 0 {
        g.r_things.vissprites[vis].colormap = 0;
    } else {
        index = xscale >> (LIGHTSCALESHIFT - g.r_main.detailshift);
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1;
        }
        g.r_things.vissprites[vis].colormap = g.r_things.spritelights[index as usize];
    };
}
pub fn R_AddSprites(g: &mut GameState, sec: SectorRef) {
    let mut thing: MobjRef;
    let mut lightnum: i32 = 0;
    if sec.get(&g.p_setup).validcount == g.r_main.validcount {
        return;
    }
    sec.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
    lightnum = (sec.get(&g.p_setup).lightlevel as i32 >> LIGHTSEGSHIFT) + g.r_main.extralight;
    if lightnum < 0 {
        g.r_things.spritelights = g.r_main.scalelight[0_usize];
    } else if lightnum >= LIGHTLEVELS {
        g.r_things.spritelights = g.r_main.scalelight[(LIGHTLEVELS - 1) as usize];
    } else {
        g.r_things.spritelights = g.r_main.scalelight[(lightnum) as usize];
    }
    thing = sec.get(&g.p_setup).thinglist;
    while !thing.is_none() {
        R_ProjectSprite(g, thing);
        thing = g.p_tick.mobj(thing).snext;
    }
}
pub fn R_DrawPSprite(g: &mut GameState, psp_index: usize) {
    let psp = g.g_game.players[g.r_main.viewplayer].psprites[psp_index];
    let mut tx: fixed_t = 0;
    let mut x1: i32 = 0;
    let mut x2: i32 = 0;
    let mut lump: i32 = 0;
    let mut flip: bool = false;
    let mut vis: vissprite_t = vissprite_s {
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
        colormap: CM_NULL,
        mobjflags: 0,
    };
    if psp.state.get(&g.info).sprite >= g.r_things.numsprites as u32 {
        I_Error(
            g,
            &::std::format!("R_ProjectSprite: invalid sprite number {} ", {
                psp.state.get(&g.info).sprite
            }),
        );
    }
    let sprdef = &g.r_things.sprites[psp.state.get(&g.info).sprite as usize];
    if psp.state.get(&g.info).frame & FF_FRAMEMASK >= sprdef.numframes {
        I_Error(
            g,
            &::std::format!(
                "R_ProjectSprite: invalid sprite frame {} : {} ",
                { psp.state.get(&g.info).sprite },
                psp.state.get(&g.info).frame
            ),
        );
    }
    let sprframe = sprdef.spriteframes[(psp.state.get(&g.info).frame & FF_FRAMEMASK) as usize];
    lump = sprframe.lump[0] as i32;
    flip = (sprframe.flip[0]) != 0;
    tx = psp.sx - 160 * FRACUNIT;
    tx -= g.r_data.spriteoffset[lump as usize];
    x1 = (g.r_main.centerxfrac + FixedMul(tx, g.r_things.pspritescale)) >> FRACBITS;
    if x1 > g.r_draw.viewwidth {
        return;
    }
    tx += g.r_data.spritewidth[lump as usize];
    x2 = ((g.r_main.centerxfrac + FixedMul(tx, g.r_things.pspritescale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    vis.mobjflags = 0;
    vis.texturemid = (BASEYCENTER << FRACBITS) + FRACUNIT / 2 as fixed_t
        - (psp.sy - g.r_data.spritetopoffset[lump as usize]);
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= g.r_draw.viewwidth {
        g.r_draw.viewwidth - 1
    } else {
        x2
    };
    vis.scale = g.r_things.pspritescale << g.r_main.detailshift;
    if flip {
        vis.xiscale = -g.r_things.pspriteiscale;
        vis.startfrac = g.r_data.spritewidth[lump as usize] - 1;
    } else {
        vis.xiscale = g.r_things.pspriteiscale;
        vis.startfrac = 0 as fixed_t;
    }
    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;
    if g.g_game.players[g.r_main.viewplayer].powers[pw_invisibility as i32 as usize] > 4 * 32
        || g.g_game.players[g.r_main.viewplayer].powers[pw_invisibility as i32 as usize] & 8 != 0
    {
        vis.colormap = CM_NULL;
    } else if g.r_main.fixedcolormap != CM_NULL {
        vis.colormap = g.r_main.fixedcolormap;
    } else if psp.state.get(&g.info).frame & FF_FULLBRIGHT != 0 {
        vis.colormap = 0;
    } else {
        vis.colormap = g.r_things.spritelights[(MAXLIGHTSCALE - 1) as usize];
    }
    R_DrawVisSprite(g, vis, vis.x1, vis.x2);
}
pub fn R_DrawPlayerSprites(g: &mut GameState) {
    let mo = g.g_game.players[g.r_main.viewplayer].mo;
    let sub = g.p_tick.mobj(mo).subsector;
    let sector = sub.get(&g.p_setup).sector;
    let lightnum =
        (sector.get(&g.p_setup).lightlevel as i32 >> LIGHTSEGSHIFT) + g.r_main.extralight;
    if lightnum < 0 {
        g.r_things.spritelights = g.r_main.scalelight[0];
    } else if lightnum >= LIGHTLEVELS {
        g.r_things.spritelights = g.r_main.scalelight[(LIGHTLEVELS - 1) as usize];
    } else {
        g.r_things.spritelights = g.r_main.scalelight[lightnum as usize];
    }
    g.r_things.mfloorclip = CLIP_SCREENH;
    g.r_things.mceilingclip = CLIP_NEGONE;
    for i in 0..NUMPSPRITES as usize {
        if !g.g_game.players[g.r_main.viewplayer].psprites[i]
            .state
            .is_none()
        {
            R_DrawPSprite(g, i);
        }
    }
}
/// Sorts the vissprites back to front (ascending scale, stable like vanilla's list selection sort).
pub fn R_SortVisSprites(g: &mut GameState) {
    let count = g.r_things.vissprite_p;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| g.r_things.vissprites[i].scale);
    g.r_things.vsprsorted = order;
}
pub fn R_DrawSprite(g: &mut GameState, spri: usize) {
    let spr = &g.r_things.vissprites[spri].clone();
    let mut ds: isize;
    let mut x: i32 = 0;
    let mut r1: i32 = 0;
    let mut r2: i32 = 0;
    let mut scale: fixed_t = 0;
    let mut lowscale: fixed_t = 0;
    let mut silhouette: i32 = 0;
    x = spr.x1;
    while x <= spr.x2 {
        g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] = -2_i16;
        g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] =
            g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize];
        x += 1;
    }
    ds = g.r_bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if !(g.r_bsp.drawsegs[dsi].x1 > spr.x2
            || g.r_bsp.drawsegs[dsi].x2 < spr.x1
            || g.r_bsp.drawsegs[dsi].silhouette == 0
                && g.r_bsp.drawsegs[dsi].maskedtexturecol == CLIP_NULL)
        {
            r1 = if g.r_bsp.drawsegs[dsi].x1 < spr.x1 {
                spr.x1
            } else {
                g.r_bsp.drawsegs[dsi].x1
            };
            r2 = if g.r_bsp.drawsegs[dsi].x2 > spr.x2 {
                spr.x2
            } else {
                g.r_bsp.drawsegs[dsi].x2
            };
            if g.r_bsp.drawsegs[dsi].scale1 > g.r_bsp.drawsegs[dsi].scale2 {
                lowscale = g.r_bsp.drawsegs[dsi].scale2;
                scale = g.r_bsp.drawsegs[dsi].scale1;
            } else {
                lowscale = g.r_bsp.drawsegs[dsi].scale1;
                scale = g.r_bsp.drawsegs[dsi].scale2;
            }
            if scale < spr.scale
                || lowscale < spr.scale
                    && R_PointOnSegSide(&g.p_setup, spr.gx, spr.gy, g.r_bsp.drawsegs[dsi].curline)
                        == 0
            {
                if g.r_bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
                    R_RenderMaskedSegRange(g, dsi, r1, r2);
                }
            } else {
                silhouette = g.r_bsp.drawsegs[dsi].silhouette;
                if spr.gz >= g.r_bsp.drawsegs[dsi].bsilheight {
                    silhouette &= !SIL_BOTTOM;
                }
                if spr.gzt <= g.r_bsp.drawsegs[dsi].tsilheight {
                    silhouette &= !SIL_TOP;
                }
                if silhouette == 1 {
                    x = r1;
                    while x <= r2 {
                        if g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] = g.r_plane.clipmem
                                [(g.r_bsp.drawsegs[dsi].sprbottomclip + x as isize) as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 2 {
                    x = r1;
                    while x <= r2 {
                        if g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] = g.r_plane.clipmem
                                [(g.r_bsp.drawsegs[dsi].sprtopclip + x as isize) as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 3 {
                    x = r1;
                    while x <= r2 {
                        if g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] = g.r_plane.clipmem
                                [(g.r_bsp.drawsegs[dsi].sprbottomclip + x as isize) as usize];
                        }
                        if g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] = g.r_plane.clipmem
                                [(g.r_bsp.drawsegs[dsi].sprtopclip + x as isize) as usize];
                        }
                        x += 1;
                    }
                }
            }
        }
        ds -= 1;
    }
    x = spr.x1;
    while x <= spr.x2 {
        if g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
            g.r_plane.clipmem[(CLIP_BOT + x as isize) as usize] = g.r_draw.viewheight as i16;
        }
        if g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
            g.r_plane.clipmem[(CLIP_TOP + x as isize) as usize] = -1_i16;
        }
        x += 1;
    }
    g.r_things.mfloorclip = CLIP_BOT;
    g.r_things.mceilingclip = CLIP_TOP;
    R_DrawVisSprite(g, *spr, spr.x1, spr.x2);
}
pub fn R_DrawMasked(g: &mut GameState) {
    let mut ds: isize;
    R_SortVisSprites(g);
    for k in 0..g.r_things.vsprsorted.len() {
        let spr = g.r_things.vsprsorted[k];
        R_DrawSprite(g, spr);
    }
    ds = g.r_bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if g.r_bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
            let (dx1, dx2) = (g.r_bsp.drawsegs[dsi].x1, g.r_bsp.drawsegs[dsi].x2);
            R_RenderMaskedSegRange(g, dsi, dx1, dx2);
        }
        ds -= 1;
    }
    if g.r_main.viewangleoffset == 0 {
        R_DrawPlayerSprites(g);
    }
}

pub struct RThingsState {
    pub pspritescale: fixed_t,
    pub pspriteiscale: fixed_t,
    pub spritelights: [usize; 48],
    pub sprites: Vec<spritedef_t>,
    pub numsprites: i32,
    pub sprtemp: [spriteframe_t; 29],
    pub maxframe: i32,
    pub spritename: &'static str,
    pub vissprites: [vissprite_t; 129],
    pub vissprite_p: usize,
    pub newvissprite: i32,
    pub mfloorclip: isize,
    pub mceilingclip: isize,
    pub spryscale: fixed_t,
    pub sprtopscreen: fixed_t,
    pub vsprsorted: Vec<usize>,
}
impl RThingsState {
    pub const fn new() -> Self {
        Self {
            pspritescale: 0,
            pspriteiscale: 0,
            spritelights: [0; 48],
            sprites: Vec::new(),
            numsprites: 0,
            sprtemp: [spriteframe_t {
                rotate: 0,
                lump: [0; 8],
                flip: [0; 8],
            }; 29],
            maxframe: 0,
            spritename: "",
            vissprites: [vissprite_s {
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
                colormap: CM_NULL,
                mobjflags: 0,
            }; 129],
            vissprite_p: 0,
            newvissprite: 0,
            mfloorclip: CLIP_NULL,
            mceilingclip: CLIP_NULL,
            spryscale: 0,
            sprtopscreen: 0,
            vsprsorted: Vec::new(),
        }
    }
}
